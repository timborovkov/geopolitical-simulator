//! Persistent GPU geometry, the map field and bounded, asynchronously decoded terrain tiles.
use crate::map::field::{Borders, FIELD_SPAN, FIELD_TOP, Field, miller};
use crate::reference_atlas::{Atlas, Manifest, TileKey, checked_read};
use eframe::{egui, egui_wgpu};
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
    path::PathBuf,
    sync::{Arc, Mutex, OnceLock, mpsc},
};
use wgpu::util::DeviceExt;

/// Slot used by inland water in the country palette and line identities.
pub const WATER: u32 = 511;
/// The open sea, drawn below all land.
const SEA: u32 = 510;
/// Edge of the square wave texture.
const SWELL: usize = 256;
const SLOTS: usize = 512;

/// Presentation of one map feature. Colours are gamma-encoded, straight alpha.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Style {
    /// Alpha is how strongly the political colour covers terrain.
    pub fill: [f32; 4],
    /// Glow along the edge; alpha zero for none.
    pub edge: [f32; 4],
    /// Diagonal secondary colour.
    pub stripe: [f32; 4],
    /// Owner slot, edge priority, brightness lift, border weight from 0 to 1.
    pub meta: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    /// Longitude and Miller ordinate.
    position: [f32; 2],
    country: u32,
}
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Line {
    a: [f32; 2],
    b: [f32; 2],
    previous: [f32; 2],
    next: [f32; 2],
    ids: u32,
}
type Sections = Vec<(Range<u32>, [f32; 4])>;
struct Geometry {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    sections: Sections,
    lines: wgpu::Buffer,
    line_sections: Sections,
    lakes: Sections,
    lake_lines: Sections,
}
/// Longitude/latitude window in screen terms.
#[derive(Clone, Copy)]
struct Window {
    west: f32,
    east: f32,
    south: f32,
    north: f32,
    /// Smallest useful section extent in degrees.
    detail: f32,
}
impl Window {
    /// Contiguous visible ranges, so neighbouring sections share a draw call.
    fn ranges(&self, sections: &Sections, shift: f32) -> Vec<Range<u32>> {
        let mut out: Vec<Range<u32>> = Vec::new();
        for (range, b) in sections {
            if b[0] + shift > self.east
                || b[2] + shift < self.west
                || b[1] > self.north
                || b[3] < self.south
                || (b[2] - b[0]).max(b[3] - b[1]) < self.detail
            {
                continue;
            }
            match out.last_mut() {
                Some(last) if last.end == range.start => last.end = range.end,
                _ => out.push(range.clone()),
            }
        }
        out
    }
}
struct Tile {
    bind: wgpu::BindGroup,
    used: u64,
}
struct Decoded {
    key: TileKey,
    result: Result<Vec<image::RgbaImage>, String>,
}
pub struct Renderer {
    fill: wgpu::RenderPipeline,
    line: wgpu::RenderPipeline,
    hot: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    styles: wgpu::Buffer,
    layout: wgpu::BindGroupLayout,
    bind: wgpu::BindGroup,
    tile_layout: wgpu::BindGroupLayout,
    clamp: wgpu::Sampler,
    wrap: wgpu::Sampler,
    waves: wgpu::TextureView,
    repeat: wgpu::Sampler,
    blank: wgpu::BindGroup,
    quad: wgpu::Buffer,
    geometry: Vec<Geometry>,
    tiles: BTreeMap<TileKey, Tile>,
    pending: BTreeSet<TileKey>,
    failed: BTreeSet<TileKey>,
    requests: mpsc::SyncSender<TileKey>,
    decoded: Mutex<mpsc::Receiver<Decoded>>,
    field: Arc<OnceLock<Field>>,
    field_ready: bool,
    srgb: bool,
    tick: u64,
    pub diagnostic: Arc<Mutex<Option<String>>>,
}
fn upload(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    format: wgpu::TextureFormat,
    levels: &[(u32, u32, &[u8])],
) -> wgpu::TextureView {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Atlas texture"),
        size: wgpu::Extent3d {
            width: levels[0].0,
            height: levels[0].1,
            depth_or_array_layers: 1,
        },
        mip_level_count: levels.len() as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        // Colours stay gamma-encoded from file to screen, like the rest of egui.
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for (mip, (width, height, bytes)) in levels.iter().enumerate() {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: mip as u32,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: Some(*height),
            },
            wgpu::Extent3d {
                width: *width,
                height: *height,
                depth_or_array_layers: 1,
            },
        );
    }
    texture.create_view(&Default::default())
}
fn tile_bind(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    view: &wgpu::TextureView,
    window: [f32; 4],
) -> wgpu::BindGroup {
    let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Atlas tile window"),
        contents: bytemuck::cast_slice(&window),
        usage: wgpu::BufferUsages::UNIFORM,
    });
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("Atlas tile"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: buffer.as_entire_binding(),
            },
        ],
    })
}
/// Tileable long waves from whole-number sine trains: height, then slope east and north,
/// all centred on one half. The same on every machine and start.
fn swell() -> Vec<u8> {
    const TRAINS: [(f32, f32, f32); 11] = [
        (2.0, 1.0, 1.0),
        (3.0, 2.0, 0.9),
        (1.0, 3.0, 0.8),
        (4.0, -1.0, 0.8),
        (5.0, 3.0, 0.7),
        (3.0, -5.0, 0.6),
        (7.0, 2.0, 0.55),
        (6.0, 6.0, 0.45),
        (9.0, -4.0, 0.4),
        (4.0, 10.0, 0.35),
        (13.0, 5.0, 0.25),
    ];
    let mut out = Vec::with_capacity(SWELL * SWELL * 4);
    let turn = std::f32::consts::TAU / SWELL as f32;
    for y in 0..SWELL {
        for x in 0..SWELL {
            let (x, y) = (x as f32 * turn, y as f32 * turn);
            // Bent coordinates break up the regular interference of plain sines.
            let (u, v) = (
                x + 0.45 * (y * 2.0 + (x * 3.0).sin()).sin(),
                y + 0.45 * (x * 2.0 + (y * 3.0).cos()).sin(),
            );
            let mut sum = [0.0f32; 3];
            for (i, (a, b, size)) in TRAINS.iter().enumerate() {
                let phase = a * u + b * v + i as f32 * 1.7;
                sum[0] += size * phase.sin();
                sum[1] += size * a * phase.cos();
                sum[2] += size * b * phase.cos();
            }
            for (v, reach) in sum.into_iter().zip([4.6, 16.0, 16.0]) {
                out.push(((v / reach).clamp(-1.0, 1.0) * 127.0 + 128.0) as u8);
            }
            out.push(255);
        }
    }
    out
}
#[allow(clippy::too_many_arguments)]
fn shared_bind(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    uniform: &wgpu::Buffer,
    styles: &wgpu::Buffer,
    sampler: &wgpu::Sampler,
    field: &wgpu::TextureView,
    ground: &wgpu::TextureView,
    (swell, repeat): (&wgpu::TextureView, &wgpu::Sampler),
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("Atlas shared"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: styles.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(field),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(ground),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
            wgpu::BindGroupEntry {
                binding: 5,
                resource: wgpu::BindingResource::TextureView(swell),
            },
            wgpu::BindGroupEntry {
                binding: 6,
                resource: wgpu::BindingResource::Sampler(repeat),
            },
        ],
    })
}
fn uniform_entry(binding: u32, visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}
fn texture_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}
fn sampler_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
        count: None,
    }
}
fn geometry(device: &wgpu::Device, atlas: &Atlas, lod: usize) -> Geometry {
    let mut vertices = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let mut sections: Sections = Vec::new();
    for (i, c) in atlas.countries.iter().enumerate() {
        for mesh in &c.lods[lod] {
            let base = vertices.len() as u32;
            vertices.extend(mesh.points.iter().map(|p| Vertex {
                position: [p[0], miller(p[1])],
                country: i as u32,
            }));
            let start = indices.len() as u32;
            indices.extend(mesh.triangles.iter().map(|n| base + n));
            sections.push((start..indices.len() as u32, mesh.bounds));
        }
    }
    let borders = Borders::new(atlas, lod);
    let mut lines: Vec<Line> = borders
        .segments
        .iter()
        .map(|s| Line {
            a: s.a,
            b: s.b,
            previous: s.previous,
            next: s.next,
            ids: u32::from(s.left) | (u32::from(s.right) << 16),
        })
        .collect();
    let line_sections = borders.sections;
    let (mut lakes, mut lake_lines): (Sections, Sections) = (Vec::new(), Vec::new());
    // Lake outlines come as closed rings; thin them to the detail of this level.
    let tolerance = [0.05f32, 0.012, 0.0][lod];
    for lake in atlas.lines.iter().filter(|l| l.kind == "lakes") {
        let mut ring: Vec<[f32; 2]> = Vec::new();
        for p in &lake.points {
            if ring
                .last()
                .is_none_or(|q| (p[0] - q[0]).abs().max((p[1] - q[1]).abs()) > tolerance)
            {
                ring.push(*p);
            }
        }
        if ring.len() > 1 && ring.first() == ring.last() {
            ring.pop();
        }
        if ring.len() < 3 {
            continue;
        }
        let flat: Vec<f64> = ring
            .iter()
            .flat_map(|p| [f64::from(p[0]), f64::from(p[1])])
            .collect();
        let Ok(triangles) = earcutr::earcut(&flat, &[], 2) else {
            continue;
        };
        let base = vertices.len() as u32;
        vertices.extend(ring.iter().map(|p| Vertex {
            position: [p[0], miller(p[1])],
            country: WATER,
        }));
        let start = indices.len() as u32;
        indices.extend(triangles.iter().map(|n| base + *n as u32));
        lakes.push((start..indices.len() as u32, lake.bounds));
        let n = ring.len();
        let at = |i: usize| [ring[i % n][0], miller(ring[i % n][1])];
        let start = lines.len() as u32;
        lines.extend((0..n).map(|i| Line {
            a: at(i),
            b: at(i + 1),
            previous: at(i + n - 1),
            next: at(i + 2),
            ids: WATER | (WATER << 16),
        }));
        lake_lines.push((start..lines.len() as u32, lake.bounds));
    }
    let buffer = |label, contents: &[u8], usage| {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            contents,
            usage,
        })
    };
    Geometry {
        vertices: buffer(
            "Atlas vertices",
            bytemuck::cast_slice(&vertices),
            wgpu::BufferUsages::VERTEX,
        ),
        indices: buffer(
            "Atlas indices",
            bytemuck::cast_slice(&indices),
            wgpu::BufferUsages::INDEX,
        ),
        sections,
        lines: buffer(
            "Atlas borders",
            bytemuck::cast_slice(&lines),
            wgpu::BufferUsages::VERTEX,
        ),
        line_sections,
        lakes,
        lake_lines,
    }
}
impl Renderer {
    /// `field` is filled by a background thread and picked up on a later frame.
    pub fn install(
        state: &egui_wgpu::RenderState,
        ctx: egui::Context,
        atlas: &Atlas,
        manifest: Arc<Manifest>,
        root: PathBuf,
        field: Arc<OnceLock<Field>>,
    ) -> Arc<Mutex<Option<String>>> {
        let device = &state.device;
        if std::env::var_os("STATECRAFT_MAP_BENCHMARK").is_some() {
            eprintln!("MAP_ADAPTER {:?}", state.adapter.get_info());
        }
        let buffer = |label, size| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let uniform = buffer("Atlas camera", 64);
        let styles = buffer("Atlas styles", (SLOTS * size_of::<Style>()) as u64);
        let both = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                uniform_entry(0, both),
                uniform_entry(1, both),
                texture_entry(2),
                texture_entry(3),
                sampler_entry(4),
                texture_entry(5),
                sampler_entry(6),
            ],
        });
        let tile_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                texture_entry(0),
                sampler_entry(1),
                uniform_entry(2, wgpu::ShaderStages::FRAGMENT),
            ],
        });
        let sampler = |across, down| {
            device.create_sampler(&wgpu::SamplerDescriptor {
                address_mode_u: across,
                address_mode_v: down,
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            })
        };
        use wgpu::AddressMode::{ClampToEdge, Repeat};
        let clamp = sampler(ClampToEdge, ClampToEdge);
        let wrap = sampler(Repeat, ClampToEdge);
        let repeat = sampler(Repeat, Repeat);
        let edge = SWELL as u32;
        let waves = upload(
            device,
            &state.queue,
            wgpu::TextureFormat::Rgba8Unorm,
            &[(edge, edge, &swell())],
        );
        let pixel =
            |format, bytes: [u8; 4]| upload(device, &state.queue, format, &[(1, 1, &bytes)]);
        let grey = pixel(wgpu::TextureFormat::Rgba8Unorm, [118, 118, 118, 90]);
        let empty = pixel(wgpu::TextureFormat::Rg16Float, [0; 4]);
        let bind = shared_bind(
            device,
            &layout,
            &uniform,
            &styles,
            &wrap,
            &empty,
            &grey,
            (&waves, &repeat),
        );
        let blank = tile_bind(
            device,
            &tile_layout,
            &clamp,
            &grey,
            [-180., 90., 360., 180.],
        );
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Atlas shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("map_gpu.wgsl").into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&layout, &tile_layout],
            push_constant_ranges: &[],
        });
        let vertex = wgpu::VertexBufferLayout {
            array_stride: size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0=>Float32x2,1=>Uint32],
        };
        let instance = wgpu::VertexBufferLayout {
            array_stride: size_of::<Line>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![0=>Float32x2,1=>Float32x2,2=>Float32x2,3=>Float32x2,4=>Uint32],
        };
        let pipeline = |vs, fs, buffers: &[wgpu::VertexBufferLayout<'_>], blend| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(vs),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(vs),
                    compilation_options: Default::default(),
                    buffers,
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: state.target_format,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
                cache: None,
            })
        };
        let alpha = Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        let fill = pipeline("vs", "fs", std::slice::from_ref(&vertex), None);
        let line = pipeline("vs_line", "fs_line", std::slice::from_ref(&instance), alpha);
        let hot = pipeline("vs_hot", "fs_line", std::slice::from_ref(&instance), alpha);
        let quad = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Atlas sea"),
            contents: bytemuck::cast_slice(&[(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)].map(
                |(x, y)| Vertex {
                    position: [-180.0 + 360.0 * x as f32, -131.0 + 262.0 * y as f32],
                    country: SEA,
                },
            )),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let geometry = (0..3).map(|lod| geometry(device, atlas, lod)).collect();
        let (requests, rx) = mpsc::sync_channel::<TileKey>(64);
        let (tx, decoded) = mpsc::sync_channel(4);
        std::thread::spawn(move || {
            while let Ok(key) = rx.recv() {
                let result = checked_read(&root, &key.file(), &manifest)
                    .and_then(|b| {
                        image::load_from_memory_with_format(&b, image::ImageFormat::Jpeg)
                            .map_err(|e| e.to_string())
                    })
                    .and_then(|img| {
                        if img.width() != 514 || img.height() != 514 {
                            return Err("Invalid terrain tile size".into());
                        }
                        let mut levels = vec![img.into_rgba8()];
                        while levels.last().unwrap().width() > 1 {
                            let last = levels.last().unwrap();
                            levels.push(image::imageops::resize(
                                last,
                                (last.width() / 2).max(1),
                                (last.height() / 2).max(1),
                                image::imageops::FilterType::Triangle,
                            ));
                        }
                        Ok(levels)
                    });
                if tx.send(Decoded { key, result }).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
        });
        let diagnostic = Arc::new(Mutex::new(None));
        state.renderer.write().callback_resources.insert(Self {
            fill,
            line,
            hot,
            uniform,
            styles,
            layout,
            bind,
            tile_layout,
            clamp,
            wrap,
            waves,
            repeat,
            blank,
            quad,
            geometry,
            tiles: BTreeMap::new(),
            pending: BTreeSet::new(),
            failed: BTreeSet::new(),
            requests,
            decoded: Mutex::new(decoded),
            field,
            field_ready: false,
            srgb: state.target_format.is_srgb(),
            tick: 0,
            diagnostic: diagnostic.clone(),
        });
        diagnostic
    }
    /// Closest resident image covering a tile.
    fn resident(&self, mut key: TileKey) -> Option<&Tile> {
        loop {
            if let Some(tile) = self.tiles.get(&key) {
                return Some(tile);
            }
            key = parent(key)?;
        }
    }
}
fn parent(key: TileKey) -> Option<TileKey> {
    (key.level > 0).then(|| TileKey {
        level: key.level - 1,
        x: key.x / 2,
        y: key.y / 2,
    })
}
pub struct Draw {
    /// Longitude and Miller ordinate at the centre.
    pub center: [f32; 2],
    /// Physical pixels per degree.
    pub scale: f32,
    pub pixels_per_point: f32,
    /// Viewport in physical pixels.
    pub size: [f32; 2],
    /// Zero for flat political shading, one for natural terrain.
    pub terrain: f32,
    /// Dims rings, glow and vignette for calm backdrops; one is normal.
    pub vignette: f32,
    pub lakes: bool,
    /// Seconds within [`Draw::period`], for the slow movement of the sea.
    pub time: f32,
    pub period: f32,
    /// Fine relief, waves and surf.
    pub detail: bool,
    pub styles: Vec<Style>,
    pub lod: usize,
    /// Visible tiles of a single pyramid level.
    pub tiles: Vec<TileKey>,
}
impl egui_wgpu::CallbackTrait for Draw {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _: &egui_wgpu::ScreenDescriptor,
        _: &mut wgpu::CommandEncoder,
        resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let Some(r) = resources.get_mut::<Renderer>() else {
            return vec![];
        };
        r.tick += 1;
        if !r.field_ready
            && let Some(field) = r.field.get()
        {
            let distances = std::mem::take(&mut *field.distances.lock().unwrap());
            let mut ground = std::mem::take(&mut *field.ground.lock().unwrap());
            let mut size = (1024, 512);
            if ground.is_empty() {
                (ground, size) = (vec![118, 118, 118, 90], (1, 1));
            }
            let distances = upload(
                device,
                queue,
                wgpu::TextureFormat::Rg16Float,
                &[(
                    field.width as u32,
                    field.height as u32,
                    bytemuck::cast_slice(&distances),
                )],
            );
            let ground = upload(
                device,
                queue,
                wgpu::TextureFormat::Rgba8Unorm,
                &[(size.0, size.1, &ground)],
            );
            r.bind = shared_bind(
                device,
                &r.layout,
                &r.uniform,
                &r.styles,
                &r.wrap,
                &distances,
                &ground,
                (&r.waves, &r.repeat),
            );
            r.field_ready = true;
        }
        let flags = f32::from(u8::from(r.srgb)) + 2.0 * f32::from(u8::from(r.field_ready));
        let camera = [
            self.center[0],
            self.center[1],
            self.scale,
            self.pixels_per_point,
            FIELD_TOP,
            FIELD_SPAN,
            self.terrain,
            flags,
            self.vignette,
            2.0 / self.size[0],
            2.0 / self.size[1],
            0.0,
            self.time,
            self.period,
            f32::from(u8::from(self.detail)),
            0.0,
        ];
        queue.write_buffer(&r.uniform, 0, bytemuck::cast_slice(&camera));
        queue.write_buffer(&r.styles, 0, bytemuck::cast_slice(&self.styles));
        // 88 × 514² × 4 × 4/3 < 128 MiB. Bounded decoded channel + worker/upload < 10 MiB.
        while let Ok(decoded) = r.decoded.lock().unwrap().try_recv() {
            r.pending.remove(&decoded.key);
            match decoded.result {
                Ok(levels) => {
                    if r.tiles.len() >= 88
                        && let Some(key) = r
                            .tiles
                            .iter()
                            .filter(|(k, _)| k.level > 0)
                            .min_by_key(|(_, v)| v.used)
                            .map(|(k, _)| *k)
                    {
                        r.tiles.remove(&key);
                    }
                    let levels: Vec<_> = levels
                        .iter()
                        .map(|l| (l.width(), l.height(), l.as_raw().as_slice()))
                        .collect();
                    let view = upload(device, queue, wgpu::TextureFormat::Rgba8Unorm, &levels);
                    let [x0, y0, x1, y1] = decoded.key.bounds();
                    let bind = tile_bind(
                        device,
                        &r.tile_layout,
                        &r.clamp,
                        &view,
                        [x0, y1, x1 - x0, y1 - y0],
                    );
                    r.tiles.insert(decoded.key, Tile { bind, used: r.tick });
                }
                Err(e) => {
                    r.failed.insert(decoded.key);
                    *r.diagnostic.lock().unwrap() = Some(e);
                }
            }
        }
        // Coarse images first: they stand in for detail that is still decoding.
        let mut wanted: BTreeSet<TileKey> = (0..2).map(|x| TileKey { level: 0, x, y: 0 }).collect();
        wanted.extend(self.tiles.iter().filter_map(|k| parent(*k)));
        wanted.extend(&self.tiles);
        for key in &wanted {
            if let Some(tile) = r.tiles.get_mut(key) {
                tile.used = r.tick;
            } else if !r.pending.contains(key)
                && !r.failed.contains(key)
                && r.requests.try_send(*key).is_ok()
            {
                r.pending.insert(*key);
            }
        }
        if r.tick.is_multiple_of(60) && std::env::var_os("STATECRAFT_MAP_BENCHMARK").is_some() {
            eprintln!(
                "MAP_CACHE frame={} resident_tiles={} image_bytes_upper_bound={} pending={}",
                r.tick,
                r.tiles.len(),
                r.tiles.len() * 514 * 514 * 4 * 4 / 3,
                r.pending.len()
            );
        }
        vec![]
    }
    fn paint(
        &self,
        info: egui::PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &egui_wgpu::CallbackResources,
    ) {
        let Some(r) = resources.get::<Renderer>() else {
            return;
        };
        let view = info.viewport_in_pixels();
        let clip = info.clip_rect_in_pixels();
        let (left, top) = (view.left_px as f32, view.top_px as f32);
        let (width, height) = (view.width_px as f32, view.height_px as f32);
        let screen_x = |x: f32| left + width * 0.5 + (x - self.center[0]) * self.scale;
        let screen_y = |y: f32| top + height * 0.5 - (y - self.center[1]) * self.scale;
        let [screen_w, screen_h] = info.screen_size_px.map(|v| v as i32);
        let limits = [
            clip.left_px.clamp(0, screen_w),
            clip.top_px.clamp(0, screen_h),
            (clip.left_px + clip.width_px).clamp(0, screen_w),
            (clip.top_px + clip.height_px).clamp(0, screen_h),
        ]
        .map(|v| v as u32);
        // Integer edges are shared by neighbouring tiles, so no seam can open.
        let scissor = |x0: f32, y0: f32, x1: f32, y1: f32| {
            let a = [(x0, 0), (y0, 1), (x1, 0), (y1, 1)].map(|(v, axis)| {
                (v.round() as i64).clamp(i64::from(limits[axis]), i64::from(limits[axis + 2]))
                    as u32
            });
            (a[2] > a[0] && a[3] > a[1]).then(|| [a[0], a[1], a[2] - a[0], a[3] - a[1]])
        };
        let geometry = &r.geometry[self.lod];
        pass.set_bind_group(0, &r.bind, &[]);
        pass.set_pipeline(&r.fill);
        for key in &self.tiles {
            let [x0, y0, x1, y1] = key.bounds();
            pass.set_bind_group(1, r.resident(*key).map_or(&r.blank, |t| &t.bind), &[]);
            for copy in 0..3u32 {
                let shift = (copy as f32 - 1.0) * 360.0;
                let Some([x, y, w, h]) = scissor(
                    screen_x(x0 + shift),
                    screen_y(miller(y1)),
                    screen_x(x1 + shift),
                    screen_y(miller(y0)),
                ) else {
                    continue;
                };
                pass.set_scissor_rect(x, y, w, h);
                pass.set_vertex_buffer(0, r.quad.slice(..));
                pass.draw(0..6, copy..copy + 1);
                pass.set_vertex_buffer(0, geometry.vertices.slice(..));
                pass.set_index_buffer(geometry.indices.slice(..), wgpu::IndexFormat::Uint32);
                let window = Window {
                    west: x0,
                    east: x1,
                    south: y0,
                    north: y1,
                    detail: 1.2 / self.scale,
                };
                for range in window.ranges(&geometry.sections, 0.0) {
                    pass.draw_indexed(range, 0, copy..copy + 1);
                }
                if self.lakes {
                    // Ponds below a few pixels would only speckle the land.
                    let window = Window {
                        detail: 5.0 * self.pixels_per_point / self.scale,
                        ..window
                    };
                    for range in window.ranges(&geometry.lakes, 0.0) {
                        pass.draw_indexed(range, 0, copy..copy + 1);
                    }
                }
            }
        }
        pass.set_scissor_rect(
            limits[0],
            limits[1],
            limits[2] - limits[0],
            limits[3] - limits[1],
        );
        let half = [width * 0.5 / self.scale, height * 0.5 / self.scale];
        let mut lines = BTreeSet::new();
        for shift in [-360.0, 0.0, 360.0] {
            let window = Window {
                west: self.center[0] - half[0],
                east: self.center[0] + half[0],
                south: crate::map::field::unmiller(self.center[1] - half[1]),
                north: crate::map::field::unmiller(self.center[1] + half[1]),
                detail: 1.6 / self.scale,
            };
            for range in window.ranges(&geometry.line_sections, shift) {
                lines.insert((range.start, range.end));
            }
            if self.lakes {
                let window = Window {
                    detail: 5.0 * self.pixels_per_point / self.scale,
                    ..window
                };
                for range in window.ranges(&geometry.lake_lines, shift) {
                    lines.insert((range.start, range.end));
                }
            }
        }
        pass.set_vertex_buffer(0, geometry.lines.slice(..));
        for pipeline in [&r.line, &r.hot] {
            pass.set_pipeline(pipeline);
            for (from, to) in &lines {
                pass.draw(0..6, *from..*to);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_shader_is_valid_without_a_graphics_chip() {
        use wgpu::naga::{front::wgsl, valid};
        let module = wgsl::parse_str(include_str!("map_gpu.wgsl"))
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(include_str!("map_gpu.wgsl"))));
        valid::Validator::new(valid::ValidationFlags::all(), valid::Capabilities::empty())
            .validate(&module)
            .unwrap();
    }
    #[test]
    fn waves_use_the_whole_range_and_tile_without_a_seam() {
        let pixels = swell();
        assert_eq!(pixels.len(), SWELL * SWELL * 4);
        let at = |x: usize, y: usize, c: usize| i32::from(pixels[(y * SWELL + x) * 4 + c]);
        for channel in 0..3 {
            let values = || pixels.iter().skip(channel).step_by(4);
            assert!(*values().min().unwrap() < 60 && *values().max().unwrap() > 195);
            // The step across the edge is no larger than the steps between other columns.
            let step = |a: usize, b: usize, turned: bool| {
                let gap = |i| {
                    if turned {
                        at(i, a, channel) - at(i, b, channel)
                    } else {
                        at(a, i, channel) - at(b, i, channel)
                    }
                };
                (0..SWELL).map(|i| gap(i).abs()).max().unwrap()
            };
            for turned in [false, true] {
                let inside = (1..SWELL).map(|i| step(i - 1, i, turned)).max().unwrap();
                assert!(step(SWELL - 1, 0, turned) <= inside);
            }
        }
    }
    #[test]
    fn sections_batch_only_when_adjacent_and_visible() {
        let sections: Sections = vec![
            (0..3, [0.0, 0.0, 5.0, 5.0]),
            (3..9, [5.0, 0.0, 9.0, 5.0]),
            (9..12, [100.0, 0.0, 120.0, 5.0]),
            (12..15, [2.0, 1.0, 4.0, 3.0]),
            (15..18, [2.0, 1.0, 2.01, 1.01]),
        ];
        let window = Window {
            west: -10.0,
            east: 10.0,
            south: -10.0,
            north: 10.0,
            detail: 0.1,
        };
        assert_eq!(window.ranges(&sections, 0.0), vec![0..9, 12..15]);
        assert_eq!(window.ranges(&sections, -110.0), vec![9..12]);
        assert_eq!(size_of::<Style>() * SLOTS, 32768);
        let child = TileKey {
            level: 2,
            x: 5,
            y: 3,
        };
        assert_eq!(
            parent(child),
            Some(TileKey {
                level: 1,
                x: 2,
                y: 1
            })
        );
        assert_eq!(
            parent(TileKey {
                level: 0,
                x: 1,
                y: 0
            }),
            None
        );
    }
}
