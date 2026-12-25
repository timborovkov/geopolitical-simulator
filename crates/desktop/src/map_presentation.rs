use super::*;
use crate::reference_atlas;
impl WorldMap {
    pub fn reset_campaign_view(&mut self) {
        let reference = self.reference.take();
        let tiles = std::mem::take(&mut self.tile_keys);
        let diagnostic = self.diagnostic.clone();
        let gpu = self.gpu;
        let canvas = self.canvas.fresh();
        let benchmark = self.benchmark.take();
        *self = Self::new();
        self.benchmark = benchmark;
        self.canvas = canvas;
        self.reference = reference;
        self.tile_keys = tiles;
        self.diagnostic = diagnostic;
        self.gpu = gpu;
        if self.reference.is_some() {
            self.layer = Layer::Terrain;
        }
    }
    pub fn select_country(&mut self, id: &CountryId) {
        self.reference_selection = self
            .reference
            .as_ref()
            .and_then(|a| a.countries.iter().find(|c| c.code == id.0))
            .map(|c| ReferenceSelection::Country(c.id.clone()));
    }

    pub fn install_renderer(&mut self, cc: &eframe::CreationContext<'_>) {
        match reference_atlas::Atlas::load() {
            Ok((atlas, manifest, root)) => {
                self.tile_keys = manifest.tiles.clone();
                let slot = self.canvas.field.clone();
                let (shapes, files, base, ctx) = (
                    atlas.clone(),
                    manifest.clone(),
                    root.clone(),
                    cc.egui_ctx.clone(),
                );
                // Distance fields and name shapes take a moment; the map draws without them.
                std::thread::spawn(move || {
                    let Ok(content) = Content::grand_strategy_bundled() else {
                        return;
                    };
                    let names = labels::Names::new(&shapes, &content);
                    let field = field::Field::build(&shapes, &names, 4096);
                    // Missing averages only cost relief contrast.
                    let _ = field.sample_ground(&base, &files);
                    let _ = slot.set(field);
                    ctx.request_repaint();
                });
                if let Some(state) = &cc.wgpu_render_state {
                    self.diagnostic = crate::map_gpu::Renderer::install(
                        state,
                        cc.egui_ctx.clone(),
                        &atlas,
                        manifest,
                        root,
                        self.canvas.field.clone(),
                    );
                    self.gpu = true;
                }
                self.reference = Some(atlas);
                self.layer = Layer::Terrain;
                if std::env::var_os("STATECRAFT_MAP_BENCHMARK").is_some() {
                    self.benchmark = Some(Benchmark::default());
                }
            }
            Err(error) => {
                *self.diagnostic.lock().unwrap() = Some(format!("Simplified map: {error}"))
            }
        }
    }
    pub fn advance_benchmark(&mut self, ctx: &egui::Context) {
        if let Some(benchmark) = &mut self.benchmark {
            benchmark.advance(ctx, &mut self.camera);
        }
    }
    /// The earlier stand-alone screen, kept to exercise its controls in tests.
    #[cfg(test)]
    pub fn world_screen(
        &mut self,
        ui: &mut egui::Ui,
        content: &Content,
        world: Option<&World>,
        selected: &mut CountryId,
    ) -> bool {
        if let Some(error) = self.diagnostic.lock().unwrap().as_ref() {
            ui.colored_label(Color32::LIGHT_YELLOW, error);
        }
        let Some(atlas) = self.reference.clone() else {
            self.show(
                ui,
                content,
                world,
                selected,
                (ui.available_height() - 120.0).max(100.0),
            );
            return false;
        };
        let projection = world.map(|w| w.project(content, Viewer::Observer));
        let reports = projection.as_ref().and_then(|p| p.as_ref().ok());
        if let Some(Err(error)) = &projection {
            ui.colored_label(
                Color32::LIGHT_RED,
                format!("Public reports unavailable: {error}"),
            );
        }
        let statistical = self.layer.statistical();
        let dates = ReportTime::dates(reports);
        self.report_time.normalize(&dates);
        egui::TopBottomPanel::bottom("atlas_modes").show_inside(ui,|ui|{
            ui.horizontal_wrapped(|ui|{
                for layer in [Layer::Countries,Layer::Terrain,Layer::Approval,Layer::Needs,Layer::Debt] {
                    ui.selectable_value(&mut self.layer,layer,layer.title());
                }
                ui.separator();ui.checkbox(&mut self.cities,"Cities");
                ui.checkbox(&mut self.infrastructure,"Reference infrastructure").on_hover_text("Modern generalised roads, railways and urban areas. Not verified for 2000; no simulation effects.");
                crate::persistent_menu(ui, "Map",|ui|{
                    if ui.button("Fit world").clicked(){self.focus(0.0,20.0,1.0);ui.close();}
                    if ui.button(format!("Focus {}",selected.0)).clicked() {self.focus_code(&selected.0);ui.close();}
                    if ui.button("Zoom −").clicked(){self.zoom_by(1.0/1.4);}
                    if ui.button("Zoom +").clicked(){self.zoom_by(1.4);}
                    ui.checkbox(&mut self.lakes,"Lakes");ui.checkbox(&mut self.rivers,"Rivers");
                    ui.checkbox(&mut self.divisions,"Reference divisions");
                    if let Some(id)=self.administrative.picker(ui,content,&mut self.division_query) && let Some(d)=self.administrative.division(&id) {*selected=d.country.clone();let bounds=d.focus_bounds;self.frame_bounds(bounds);self.selected_division=Some(id);self.divisions=true;}
                    if let Some(water)=self.hydrology.picker(ui,&mut self.water_query){self.frame_bounds(water.bounds);}

                    ui.separator();ui.label("Made with Natural Earth · public domain");
                    ui.small("Modern reference geography; historical borders and infrastructure are not verified for 2000. Grey statistical fill means unknown. Search includes countries absent at this scale.");
                });
                crate::persistent_menu(ui,"Find place",|ui|{
                    self.place_search(ui,content,&atlas,selected);
                });
                if statistical{self.report_time.picker(ui,&dates);}
            });
            if statistical {let (good,bad)=self.layer.bands();ui.horizontal_wrapped(|ui|{ui.colored_label(canvas::ink(canvas::statistic_color(self.layer,Some(if self.layer==Layer::Debt{40}else{85}))),good);ui.colored_label(canvas::ink(canvas::statistic_color(self.layer,Some(if self.layer==Layer::Debt{100}else{40}))),bad);ui.colored_label(Color32::GRAY,"Unknown / outside scenario");});}
        });
        let rect = ui.available_rect_before_wrap();
        // The older screen keeps its own default layer.
        self.canvas.started = true;
        self.canvas(ui, content, world, selected);
        self.inspector(ui.ctx(), content, world, selected, rect)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compact_map_controls_accept_clicks_and_reference_visits_navigate() {
        let (atlas, _, _) = reference_atlas::Atlas::load().unwrap();
        let content = Content::bundled().unwrap();
        let world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
        let before = sim_core::persistence::encode(&world, &content).unwrap();
        for scale in [1.0, 1.4, 2.0] {
            let ctx = egui::Context::default();
            crate::theme::install(&ctx);
            ctx.set_zoom_factor(scale);
            let mut map = WorldMap::new();
            map.reference = Some(atlas.clone());
            map.layer = Layer::Terrain;
            let mut selected = world.player.clone();
            let mut render = |map: &mut WorldMap, events| {
                ctx.run(
                    egui::RawInput {
                        focused: true,
                        screen_rect: Some(Rect::from_min_size(
                            Pos2::ZERO,
                            Vec2::new(1280.0 / scale, 800.0 / scale),
                        )),
                        events,
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| {
                            map.world_screen(ui, &content, Some(&world), &mut selected);
                        });
                    },
                )
            };
            for label in ["Approval", "Terrain", "Cities", "Reference infrastructure"] {
                render(&mut map, vec![]);
                let output = render(&mut map, vec![]);
                let point = output
                    .shapes
                    .iter()
                    .find_map(|shape| match &shape.shape {
                        egui::Shape::Text(t) if t.galley.text() == label => {
                            Some(t.pos + t.galley.size() * 0.5)
                        }
                        _ => None,
                    })
                    .expect("Map control is visible");
                for pressed in [true, false] {
                    render(
                        &mut map,
                        vec![
                            egui::Event::PointerMoved(point),
                            egui::Event::PointerButton {
                                pos: point,
                                button: egui::PointerButton::Primary,
                                pressed,
                                modifiers: egui::Modifiers::NONE,
                            },
                        ],
                    );
                }
                match label {
                    "Approval" => assert!(map.layer == Layer::Approval),
                    "Terrain" => assert!(map.layer == Layer::Terrain),
                    "Cities" => assert!(!map.cities),
                    _ => assert!(map.infrastructure),
                }
            }
            let mut history = crate::navigation::History::default();
            let visit = |map: &WorldMap| crate::navigation::View {
                tab: crate::Tab::Overview,
                country: world.player.clone(),
                policy: "energy".into(),
                value: 90,
                reference: false,
                map: map.view(),
            };
            map.reference_selection =
                Some(ReferenceSelection::Country(atlas.countries[0].id.clone()));
            let first = visit(&map);
            history.observe(first.clone());
            map.reference_selection = Some(ReferenceSelection::City(atlas.cities[0].id.clone()));
            let second = visit(&map);
            history.observe(second.clone());
            assert!(history.travel(second, false).unwrap().map == first.map);
            assert!(history.can_forward());
        }
        assert_eq!(
            sim_core::persistence::encode(&world, &content).unwrap(),
            before
        );
    }

    #[test]
    fn reference_inspection_layers_and_history_preserve_campaign_bytes() {
        let (atlas, _, _) = reference_atlas::Atlas::load().unwrap();
        let content = Content::bundled().unwrap();
        let world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
        let before = sim_core::persistence::encode(&world, &content).unwrap();
        let city = atlas
            .cities
            .iter()
            .find(|c| c.name == "London")
            .unwrap()
            .id
            .clone();
        let italy = atlas
            .countries
            .iter()
            .find(|c| c.code == "ITA")
            .unwrap()
            .id
            .clone();
        for scale in [1.0, 1.4] {
            let ctx = egui::Context::default();
            crate::theme::install(&ctx);
            ctx.set_zoom_factor(scale);
            let mut map = WorldMap::new();
            map.reference = Some(atlas.clone());
            map.camera = Camera {
                longitude: 8.0,
                latitude: 48.0,
                zoom: 6.0,
            };
            let mut selected = world.player.clone();
            for selection in [
                ReferenceSelection::Country(italy.clone()),
                ReferenceSelection::City(city.clone()),
            ] {
                map.reference_selection = Some(selection.clone());
                map.infrastructure = true;
                map.cities = true;
                for layer in [
                    Layer::Terrain,
                    Layer::Countries,
                    Layer::Approval,
                    Layer::Needs,
                    Layer::Debt,
                ] {
                    map.layer = layer;
                    let view = map.view();
                    let output = ctx.run(
                        egui::RawInput {
                            screen_rect: Some(Rect::from_min_size(
                                Pos2::ZERO,
                                Vec2::new(1280.0 / scale, 800.0 / scale),
                            )),
                            ..Default::default()
                        },
                        |ctx| {
                            egui::CentralPanel::default().show(ctx, |ui| {
                                assert!(!map.world_screen(
                                    ui,
                                    &content,
                                    Some(&world),
                                    &mut selected
                                ));
                            });
                        },
                    );
                    assert!(!output.shapes.is_empty());
                    map.cities = false;
                    map.infrastructure = false;
                    map.reference_selection = None;
                    map.restore_view(view.clone());
                    assert!(map.view() == view);
                    assert_eq!(selected, world.player);
                }
            }
        }
        let mut map = WorldMap::new();
        map.reference = Some(atlas.clone());
        map.infrastructure = true;
        map.reset_campaign_view();
        assert!(std::sync::Arc::ptr_eq(
            map.reference.as_ref().unwrap(),
            &atlas
        ));
        assert!(!map.infrastructure);
        assert_eq!(
            sim_core::persistence::encode(&world, &content).unwrap(),
            before
        );
    }
}

/// Opt-in repeatable presentation-only route. Timings include frame scheduling;
/// software Vulkan measurements are not a hardware 60 FPS certification.
#[derive(Default)]
pub(super) struct Benchmark {
    frame: u32,
    last: Option<std::time::Instant>,
    samples: Vec<f64>,
    /// Time spent describing the map on the processor, without the graphics driver.
    canvas: Vec<f64>,
}
impl Benchmark {
    pub(super) fn painted(&mut self, since: std::time::Instant) {
        if (60..420).contains(&self.frame) {
            self.canvas.push(since.elapsed().as_secs_f64() * 1000.0);
        }
    }
    pub(super) fn advance(&mut self, ctx: &egui::Context, camera: &mut Camera) {
        if self.frame >= 420 {
            return;
        }
        let now = std::time::Instant::now();
        if let Some(last) = self.last
            && self.frame >= 60
        {
            self.samples
                .push(now.duration_since(last).as_secs_f64() * 1000.0);
        }
        self.last = Some(now);
        let route = self.frame.saturating_sub(60);
        let scene = (route / 90).min(3) as usize;
        let fraction = (route % 90) as f32 / 90.0;
        let (lon, lat) = [(8.0, 48.0), (116.0, 34.0), (-98.0, 38.0), (178.0, -18.0)][scene];
        *camera = Camera {
            longitude: (lon + 2.0 * fraction).min(180.0),
            latitude: lat,
            zoom: 3.0 + fraction * 3.0,
        };
        self.frame += 1;
        if self.frame == 420 {
            self.samples.sort_by(f64::total_cmp);
            eprintln!(
                "MAP_BENCHMARK frames={} p50_ms={:.2} p95_ms={:.2} max_ms={:.2}",
                self.samples.len(),
                self.samples[self.samples.len() / 2],
                self.samples[self.samples.len() * 95 / 100],
                self.samples.last().unwrap()
            );
            self.canvas.sort_by(f64::total_cmp);
            eprintln!(
                "MAP_CANVAS frames={} p50_ms={:.2} p95_ms={:.2}",
                self.canvas.len(),
                self.canvas[self.canvas.len() / 2],
                self.canvas[self.canvas.len() * 95 / 100],
            );
        } else {
            ctx.request_repaint();
        }
    }
}
