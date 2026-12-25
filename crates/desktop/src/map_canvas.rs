//! The strategic map surface: projection, colouring, lettering, overlays and controls.
use super::{
    cities, disputed, field, labels, life, motion,
    provinces::{self, ProvinceMap},
    tones, trade, *,
};
use crate::{
    grand::lens::{self, Lens, Shade},
    map_gpu::{Draw, Style, WATER},
    material,
    reference_atlas::{self, Atlas, City, TileKey},
    theme,
};
use eframe::egui::{Align2, Response, RichText, Shape, StrokeKind, Ui};
use life::Placed;
use sim_core::{Pact, StrategyState};
use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, OnceLock},
};

/// What the player clicked. Territories resolve to the government they are shown with.
#[derive(Clone, Debug, PartialEq)]
pub enum MapClick {
    None,
    Major(CountryId),
    Minor(String),
    /// A province of a power, once its borders are plain to see.
    Province(String),
    /// Atlas feature without a government in the current rules.
    Reference(String),
    City(CityRef),
    /// A named city of a province of a power.
    Town {
        province: String,
        city: sim_core::CityKind,
    },
    Ocean,
    /// A living mark: open this panel for this government or state.
    Mark {
        code: String,
        tab: crate::Tab,
    },
}
#[derive(Clone, Debug, PartialEq)]
#[allow(dead_code)]
pub struct CityRef {
    pub name: String,
    /// Government code the settlement is shown with.
    pub country: String,
    pub capital: bool,
    pub position: [f32; 2],
}

/// Transient presentation state; none of it is saved or part of navigation history.
#[derive(Clone, Default)]
pub(super) struct State {
    pub started: bool,
    id: Option<egui::Id>,
    flight: Option<Camera>,
    /// Points at the left edge hidden behind the rail and a docked panel.
    pub covered: f32,
    pub size: Option<Vec2>,
    /// Current colour of every atlas feature, for the small world map.
    pub fills: Vec<Color32>,
    pub miniature: super::miniature::Cached,
    pub field: Arc<OnceLock<field::Field>>,
    palette: Option<(String, Arc<Vec<[f32; 3]>>)>,
    lines: Option<Arc<Vec<usize>>>,
    water: Option<crate::hydrology::ReferenceMatch>,
    hovered: Option<u16>,
    provinces: super::provinces::Cache,
    /// Front lines traced from the atlas.
    fronts: super::war::Cache,
    pub comfort: Comfort,
    motion: motion::Motion,
    ambience: motion::Ambience,
    routes: trade::Cache,
    towns: cities::Cache,
    lanes: super::routes::Cache,
    /// Trade streams in every mode, not only in those about the economy.
    streams: bool,
    /// A mark on screen pulses.
    pulsing: bool,
    /// Living marks are on unless the player hides them.
    quiet: bool,
    /// Trouble to visit next, and whether the key was just pressed.
    trouble: usize,
    seek: bool,
    /// Second at which the clean view began.
    clean: Option<f64>,
}

impl State {
    /// A camera set from outside wins over any flight in progress.
    pub fn release(&mut self) {
        self.flight = None;
        self.motion.stop();
    }
    pub fn fresh(&self) -> Self {
        Self {
            field: self.field.clone(),
            lines: self.lines.clone(),
            palette: self.palette.clone(),
            fronts: self.fronts.clone(),
            comfort: self.comfort,
            ..Default::default()
        }
    }
}

const SOUTH: f32 = -62.0;
const NORTH: f32 = 111.0;
const MAX_ZOOM: f32 = 28.0;

/// One frame's mapping between geography and the screen (Miller cylindrical).
#[derive(Clone, Copy)]
pub(super) struct Frame {
    pub rect: Rect,
    pub center: [f32; 2],
    pub scale: f32,
}
impl Frame {
    fn base(size: Vec2) -> f32 {
        (size.x / 360.0).max(size.y / (NORTH - SOUTH)).max(0.001)
    }
    pub fn new(camera: Camera, rect: Rect) -> Self {
        let scale = Self::base(rect.size()) * camera.zoom.clamp(1.0, MAX_ZOOM);
        let half = rect.height() * 0.5 / scale;
        let y = field::miller(camera.latitude);
        Self {
            rect,
            center: [
                wrap_longitude(camera.longitude),
                if SOUTH + half < NORTH - half {
                    y.clamp(SOUTH + half, NORTH - half)
                } else {
                    (SOUTH + NORTH) * 0.5
                },
            ],
            scale,
        }
    }
    fn camera(&self) -> Camera {
        Camera {
            longitude: wrap_longitude(self.center[0]),
            latitude: field::unmiller(self.center[1]),
            zoom: (self.scale / Self::base(self.rect.size())).clamp(1.0, MAX_ZOOM),
        }
    }
    /// Longitude/Miller point, using the world copy nearest to `beside`.
    pub fn place(&self, p: [f32; 2], beside: f32) -> Pos2 {
        let shift = longitude_shift(beside, self.center[0]);
        self.rect.center()
            + Vec2::new(
                (p[0] + shift - self.center[0]) * self.scale,
                (self.center[1] - p[1]) * self.scale,
            )
    }
    pub fn project(&self, p: [f32; 2]) -> Pos2 {
        self.place([p[0], field::miller(p[1])], p[0])
    }
    pub fn unproject(&self, p: Pos2) -> [f32; 2] {
        let d = (p - self.rect.center()) / self.scale;
        [
            wrap_longitude(self.center[0] + d.x),
            field::unmiller(self.center[1] - d.y),
        ]
    }
    /// Unwrapped longitude/latitude window.
    fn window(&self) -> Rect {
        let half = self.rect.size() * 0.5 / self.scale;
        Rect::from_min_max(
            Pos2::new(
                self.center[0] - half.x,
                field::unmiller(self.center[1] - half.y),
            ),
            Pos2::new(
                self.center[0] + half.x,
                field::unmiller(self.center[1] + half.y),
            ),
        )
    }
    fn zoomed(mut self, cursor: Pos2, factor: f32) -> Self {
        let d = cursor - self.rect.center();
        let anchor = [
            self.center[0] + d.x / self.scale,
            self.center[1] - d.y / self.scale,
        ];
        let base = Self::base(self.rect.size());
        self.scale = (self.scale * factor).clamp(base, base * MAX_ZOOM);
        self.center = [anchor[0] - d.x / self.scale, anchor[1] + d.y / self.scale];
        self
    }
}
pub(super) fn wrap_longitude(lon: f32) -> f32 {
    (lon + 180.0).rem_euclid(360.0) - 180.0
}
fn longitude_shift(lon: f32, center: f32) -> f32 {
    ((center - lon) / 360.0).round() * 360.0
}
fn tile_visible(key: TileKey, view: Rect) -> bool {
    let [x0, y0, x1, y1] = key.bounds();
    let bounds = Rect::from_min_max(Pos2::new(x0, y0), Pos2::new(x1, y1));
    [-360.0, 0.0, 360.0]
        .into_iter()
        .any(|shift| bounds.translate(Vec2::new(shift, 0.0)).intersects(view))
}

type Rgb = [f32; 3];
fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}
fn rgb(c: Color32) -> Rgb {
    [c.r(), c.g(), c.b()].map(|v| f32::from(v) / 255.0)
}
pub(super) fn ink(c: Rgb) -> Color32 {
    let [r, g, b] = c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
    Color32::from_rgb(r, g, b)
}
fn with_alpha(c: Rgb, a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a]
}
const NEUTRAL: Rgb = [0.50, 0.53, 0.58];
const ALLY: Rgb = [0.27, 0.47, 0.74];
const HOSTILE: Rgb = [0.70, 0.12, 0.15];
const SUBJECT: Rgb = [0.20, 0.58, 0.55];
const OWN: Rgb = [0.83, 0.67, 0.35];
/// Tints for regional states: close in value, distinct in hue.
const MUTED: [Rgb; 12] = [
    [0.80, 0.63, 0.36],
    [0.42, 0.63, 0.48],
    [0.80, 0.50, 0.44],
    [0.38, 0.56, 0.74],
    [0.60, 0.51, 0.77],
    [0.31, 0.62, 0.61],
    [0.72, 0.41, 0.49],
    [0.82, 0.54, 0.34],
    [0.62, 0.64, 0.37],
    [0.74, 0.48, 0.67],
    [0.47, 0.59, 0.67],
    [0.45, 0.58, 0.36],
];
fn opinion_color(opinion: i32) -> Rgb {
    let t = opinion.clamp(-100, 100) as f32 / 100.0;
    let middle = [0.70, 0.64, 0.48];
    if t < 0.0 {
        mix(middle, [0.74, 0.27, 0.20], (-t).powf(0.7))
    } else {
        mix(middle, [0.33, 0.60, 0.33], t.powf(0.7))
    }
}
/// Published figures run red, amber, green; debt runs the other way.
pub(super) fn statistic_color(layer: Layer, value: Option<i32>) -> Rgb {
    let Some(value) = value else {
        return [0.42, 0.43, 0.44];
    };
    let t = if layer == Layer::Debt {
        1.0 - (value as f32 - 20.0) / 120.0
    } else {
        (value as f32 - 30.0) / 60.0
    }
    .clamp(0.0, 1.0);
    let (bad, fair, good) = ([0.72, 0.27, 0.22], [0.82, 0.65, 0.33], [0.36, 0.62, 0.38]);
    if t < 0.5 {
        mix(bad, fair, t * 2.0)
    } else {
        mix(fair, good, t * 2.0 - 1.0)
    }
}
/// Greedy colouring: neighbours must differ, nearby states should.
fn political_palette(atlas: &Atlas, content: &Content, neighbours: &[(u16, u16)]) -> Vec<Rgb> {
    let rules = content.strategy.as_ref();
    let owners = field::owners(atlas, rules.map(|r| &r.territories));
    let mut colors: Vec<Option<Rgb>> = atlas
        .countries
        .iter()
        .map(|c| {
            // The many countries from the tables share the muted tints below.
            rules?
                .nation(&CountryId(c.code.clone()))
                .filter(|n| !sim_core::is_world_power(&n.country.0))
                .map(|n| n.color.map(|v| f32::from(v) / 255.0))
        })
        .collect();
    let mut touching: BTreeMap<u16, BTreeSet<u16>> = BTreeMap::new();
    for (a, b) in neighbours {
        let (a, b) = (owners[*a as usize], owners[*b as usize]);
        if a != b {
            touching.entry(a).or_default().insert(b);
            touching.entry(b).or_default().insert(a);
        }
    }
    let mut order: Vec<usize> = (0..colors.len()).collect();
    order.sort_by(|a, b| {
        atlas.countries[*b]
            .area
            .total_cmp(&atlas.countries[*a].area)
            .then(a.cmp(b))
    });
    for i in order {
        if colors[i].is_some() || owners[i] != i as u16 {
            continue;
        }
        let c = &atlas.countries[i];
        if rules.is_some_and(|r| r.minor(&c.code).is_none()) {
            colors[i] = Some(NEUTRAL);
            continue;
        }
        let mut best = (f32::MAX, MUTED[0]);
        for (n, tint) in MUTED.iter().enumerate() {
            let mut cost = ((n * 7 + i * 5) % 12) as f32 * 0.004;
            for (j, other) in colors.iter().enumerate() {
                let Some(other) = other else { continue };
                let near = touching
                    .get(&(i as u16))
                    .is_some_and(|t| t.contains(&(j as u16)));
                let d = &atlas.countries[j].anchor;
                let distance = ((c.anchor[0] - d[0]) * 0.8).hypot(c.anchor[1] - d[1]);
                if !near && distance > 22.0 {
                    continue;
                }
                let gap: f32 = (0..3)
                    .map(|k| (tint[k] - other[k]).powi(2))
                    .sum::<f32>()
                    .sqrt();
                let closeness = (1.0 - gap / 0.30).max(0.0);
                cost += closeness
                    * if near {
                        6.0
                    } else {
                        1.8 * (1.0 - distance / 24.0)
                    };
            }
            if cost < best.0 {
                best = (cost, *tint);
            }
        }
        colors[i] = Some(best.1);
    }
    (0..colors.len())
        .map(|i| colors[owners[i] as usize].unwrap_or(NEUTRAL))
        .collect()
}

/// Everything a frame needs to know about who is who.
struct Cast<'a> {
    content: &'a Content,
    world: Option<&'a World>,
    state: Option<Cow<'a, StrategyState>>,
    owners: Vec<u16>,
}
impl<'a> Cast<'a> {
    fn new(atlas: &Atlas, content: &'a Content, world: Option<&'a World>) -> Self {
        Self {
            content,
            world,
            state: match world {
                Some(w) => w.strategy.as_deref().map(Cow::Borrowed),
                None => StrategyState::opening(content).map(Cow::Owned),
            },
            owners: field::owners(atlas, content.strategy.as_ref().map(|r| &r.territories)),
        }
    }
    fn player(&self) -> Option<&CountryId> {
        self.world.map(|w| &w.player)
    }
    fn name(&self, code: &str) -> String {
        self.content
            .country(&CountryId(code.into()))
            .map(|c| c.name.clone())
            .or_else(|| {
                let rules = self.content.strategy.as_ref()?;
                rules.minor(code).map(|m| m.name.clone())
            })
            .unwrap_or_else(|| code.into())
    }
    fn tint(&self, id: &CountryId) -> Rgb {
        self.content
            .strategy
            .as_ref()
            .and_then(|r| r.nation(id))
            .map_or(NEUTRAL, |n| n.color.map(|v| f32::from(v) / 255.0))
    }
    /// Fill and stripe for the sphere map.
    fn sphere(&self, code: &str) -> (Rgb, Option<Rgb>) {
        let grey = [0.50, 0.50, 0.49];
        let Some(minor) = self.state.as_ref().and_then(|s| s.minors.get(code)) else {
            return (grey, None);
        };
        let mut shares: Vec<_> = minor.influence.iter().map(|(id, v)| (*v, id)).collect();
        shares.sort_by(|a, b| b.cmp(a));
        if let Some(owner) = &minor.sphere {
            let share = minor.influence.get(owner).copied().unwrap_or(60);
            return (
                mix(grey, self.tint(owner), 0.62 + share as f32 / 260.0),
                None,
            );
        }
        let Some((top, first)) = shares.first().filter(|(v, _)| *v >= 10) else {
            return (grey, None);
        };
        let strength = |v: i32| 0.15 + v as f32 / 110.0;
        let rival = shares
            .get(1)
            .filter(|(v, _)| *v >= 12 && top - *v <= 15)
            .map(|(v, id)| mix(grey, self.tint(id), strength(*v)));
        (mix(grey, self.tint(first), strength(*top)), rival)
    }
    fn relation(&self, code: &str) -> (Rgb, Option<Rgb>) {
        let (Some(state), Some(player)) = (&self.state, self.player()) else {
            return (NEUTRAL, None);
        };
        let id = CountryId(code.into());
        if &id == player {
            return (OWN, None);
        }
        if state.nations.contains_key(&id) {
            return (
                if state.at_war(player, &id) {
                    HOSTILE
                } else if state.nations[&id].overlord.as_ref() == Some(player) {
                    SUBJECT
                } else if state.has_pact(player, &id, Pact::Alliance) {
                    ALLY
                } else {
                    opinion_color(state.opinion(player, &id))
                },
                None,
            );
        }
        let grey = [0.50, 0.50, 0.49];
        let Some(minor) = state.minors.get(code) else {
            return (grey, None);
        };
        match &minor.sphere {
            Some(owner) if owner == player => (SUBJECT, None),
            // Regional states follow their patron, but recede behind the powers.
            Some(owner) => (mix(grey, self.relation(&owner.0).0, 0.55), None),
            None => {
                let own = minor.influence.get(player).copied().unwrap_or(0);
                (mix(grey, SUBJECT, own as f32 / 90.0), None)
            }
        }
    }
}

impl WorldMap {
    fn highlight(&self, atlas: &Atlas, cast: &Cast, selected: &CountryId) -> Option<u16> {
        let index = match &self.reference_selection {
            Some(ReferenceSelection::Country(id)) => {
                atlas.countries.iter().position(|c| c.id == *id)
            }
            Some(ReferenceSelection::City(id)) => atlas
                .cities
                .iter()
                .find(|c| c.id == *id)
                .and_then(|city| atlas.countries.iter().position(|c| c.id == city.country)),
            // A menu backdrop has nothing selected.
            None if cast.world.is_none() => None,
            None => atlas.countries.iter().position(|c| c.code == selected.0),
        }?;
        Some(cast.owners[index])
    }
    fn styles(
        &mut self,
        atlas: &Atlas,
        cast: &Cast,
        highlight: Option<u16>,
        reports: Option<&PlayerView>,
    ) -> Vec<Style> {
        let content = cast.content;
        let palette = match &self.canvas.palette {
            Some((id, colors)) if *id == content.id => colors.clone(),
            _ => {
                let neighbours = field::Borders::new(atlas, 0).neighbours();
                let colors = Arc::new(political_palette(atlas, content, &neighbours));
                self.canvas.palette = Some((content.id.clone(), colors.clone()));
                colors
            }
        };
        let time = self.report_time.for_layer(self.layer);
        let mut styles: Vec<Style> = atlas
            .countries
            .iter()
            .enumerate()
            .map(|(i, _)| {
                let owner = cast.owners[i];
                let code = &atlas.countries[owner as usize].code;
                let id = CountryId(code.clone());
                let nation = cast.state.as_ref().and_then(|s| s.nations.get(&id));
                let (fill, stripe) = match self.layer {
                    Layer::Spheres if nation.is_none() => cast.sphere(code),
                    Layer::Relations => cast.relation(code),
                    Layer::Lens(lens) => {
                        let shade = cast
                            .world
                            .and_then(|w| lens.shade(content, w, code))
                            .unwrap_or(Shade::plain(lens::QUIET));
                        (rgb(shade.fill), shade.stripe.map(rgb))
                    }
                    layer if layer.statistical() => (
                        statistic_color(
                            layer,
                            layer_value(layer, reports.and_then(|r| r.reports.get(&id)), time),
                        ),
                        None,
                    ),
                    _ => (palette[i], None),
                };
                // A union with one foreign policy stands as one country.
                let fill = match cast.world.filter(|_| {
                    matches!(
                        self.layer,
                        Layer::Countries | Layer::Terrain | Layer::Spheres
                    )
                }) {
                    Some(w) => crate::grand::unions::map_seat(w, code)
                        .map_or(fill, |seat| cast.tint(&seat)),
                    None => fill,
                };
                // Occupied states are striped in their holder's colour, annexed ones filled.
                let held = matches!(self.layer, Layer::Countries | Layer::Spheres)
                    .then(|| super::war::holder(cast.state.as_deref()?, code))
                    .flatten();
                let (fill, stripe) = match held {
                    Some((holder, true)) => (cast.tint(&holder), None),
                    Some((holder, false)) => (fill, Some(cast.tint(&holder))),
                    None => (fill, stripe),
                };
                let tone = |c| tones::tone(self.canvas.comfort, self.layer, c);
                let (fill, stripe) = (tone(fill), stripe.map(tone));
                // Client governments carry their overlord's colour.
                let stripe = stripe.or_else(|| {
                    let overlord = nation?.overlord.as_ref()?;
                    matches!(self.layer, Layer::Countries | Layer::Spheres)
                        .then(|| cast.tint(overlord))
                });
                let mut style = Style {
                    fill: with_alpha(
                        fill,
                        if self.layer == Layer::Terrain {
                            0.20
                        } else {
                            0.90
                        },
                    ),
                    stripe: stripe.map_or([0.0; 4], |c| with_alpha(c, 0.80)),
                    meta: [
                        f32::from(owner),
                        0.0,
                        0.0,
                        f32::from(u8::from(content.country(&id).is_some())),
                    ],
                    ..Default::default()
                };
                if let Some(player) = cast.player() {
                    if &id == player {
                        style.edge = with_alpha([1.0, 0.62, 0.37], 0.34);
                        style.meta[1] = 1.0;
                    } else if cast.state.as_ref().is_some_and(|s| s.at_war(player, &id)) {
                        style.edge = with_alpha([0.86, 0.16, 0.16], 0.80);
                        style.meta[1] = 2.0;
                    }
                }
                if highlight == Some(owner) {
                    style.edge = with_alpha([1.0, 0.84, 0.48], 0.92);
                    style.meta[1] = 3.0;
                    style.meta[2] = 0.05;
                }
                if self.canvas.hovered == Some(owner) {
                    style.meta[2] += 0.13;
                }
                style
            })
            .collect();
        styles.resize(WATER as usize + 1, Style::default());
        styles
    }

    /// The map alone, filling `ui`. Windows, panels and buttons belong to the caller.
    pub fn canvas(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: Option<&World>,
        selected: &mut CountryId,
    ) -> MapClick {
        let since = std::time::Instant::now();
        let (rect, response) = ui.allocate_exact_size(
            ui.available_size().max(Vec2::splat(1.0)),
            Sense::click_and_drag(),
        );
        self.canvas.size = Some(rect.size());
        self.canvas.id = Some(response.id);
        if !self.canvas.started {
            self.canvas.started = true;
            if content.strategy.is_some() && self.reference.is_some() {
                self.layer = Layer::Countries;
            }
        }
        self.steer(ui, rect, &response);
        let frame = Frame::new(self.camera, rect);
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, Color32::from_rgb(14, 23, 35));
        let click = match self.reference.clone() {
            Some(atlas) => self.paint_atlas(
                ui, &painter, &response, frame, &atlas, content, world, selected,
            ),
            None => self.paint_simple(&painter, &response, frame, content, selected),
        };
        if response.clicked() {
            response.request_focus();
        }
        if let Some(benchmark) = &mut self.benchmark {
            benchmark.painted(since);
        }
        click
    }

    /// Drag, wheel, arrows and animated flights. An untouched camera is never rewritten.
    fn steer(&mut self, ui: &Ui, rect: Rect, response: &Response) {
        let frame = Frame::new(self.camera, rect);
        let mut manual = None;
        if response.dragged() && response.drag_delta() != Vec2::ZERO {
            let d = response.drag_delta() / frame.scale;
            let mut moved = frame;
            moved.center = [frame.center[0] - d.x, frame.center[1] + d.y];
            manual = Some(moved);
        }
        let still = self.canvas.comfort.still;
        if response.drag_stopped() && !still {
            self.canvas.motion.throw(ui.input(|i| i.pointer.velocity()));
        } else if response.is_pointer_button_down_on() {
            self.canvas.motion.stop();
        }
        if response.hovered() {
            let (scroll, pinch) = ui.ctx().input_mut(|i| {
                let s = i.smooth_scroll_delta.y;
                i.smooth_scroll_delta = Vec2::ZERO;
                i.raw_scroll_delta = Vec2::ZERO;
                (s, i.zoom_delta())
            });
            let factor = (scroll * 0.0035).exp() * pinch;
            if factor != 1.0 {
                let cursor = response.hover_pos().unwrap_or(rect.center());
                manual = Some(manual.unwrap_or(frame).zoomed(cursor, factor));
            }
        }
        if let Some(moved) = manual {
            self.canvas.release();
            self.camera = Frame::new(moved.camera(), rect).camera();
        } else if self.canvas.flight.is_some() {
            self.canvas.motion.stop();
        } else if let Some(next) = self.canvas.motion.step(frame, ui.input(|i| i.stable_dt)) {
            self.camera = Frame::new(next.camera(), rect).camera();
            ui.ctx().request_repaint();
        }
        if response.has_focus() {
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    response.id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        ..Default::default()
                    },
                );
            });
            let (step, home, factor) = ui.input(|i| {
                let key = |k| f32::from(u8::from(i.key_pressed(k)));
                (
                    Vec2::new(
                        key(egui::Key::ArrowRight) - key(egui::Key::ArrowLeft),
                        key(egui::Key::ArrowUp) - key(egui::Key::ArrowDown),
                    ),
                    i.key_pressed(egui::Key::Home),
                    1.4f32.powf(
                        key(egui::Key::Plus) + key(egui::Key::Equals) - key(egui::Key::Minus),
                    ),
                )
            });
            if step != Vec2::ZERO || factor != 1.0 {
                let mut target = Frame::new(self.canvas.flight.unwrap_or(self.camera), rect);
                target.scale *= factor;
                target.center[0] += step.x * 110.0 / target.scale;
                target.center[1] += step.y * 110.0 / target.scale;
                self.canvas.flight = Some(Frame::new(target.camera(), rect).camera());
            }
            if home {
                self.canvas.flight = Some(Camera::default());
            }
        }
        if let Some(target) = self.canvas.flight {
            let to = Frame::new(target, rect);
            let t = 1.0 - (-ui.input(|i| i.stable_dt).min(0.05) * 7.5).exp();
            let dx = wrap_longitude(to.center[0] - frame.center[0]);
            let dy = to.center[1] - frame.center[1];
            let ratio = to.scale / frame.scale;
            if still || dx.hypot(dy) * frame.scale < 0.4 && (ratio - 1.0).abs() < 0.002 {
                self.camera = to.camera();
                self.canvas.flight = None;
            } else {
                let mut next = frame;
                next.center = [frame.center[0] + dx * t, frame.center[1] + dy * t];
                next.scale = frame.scale * ratio.powf(t);
                self.camera = Frame::new(next.camera(), rect).camera();
            }
            ui.ctx().request_repaint();
        }
    }
    /// Glide to a place. `zoom` 1 shows the world, 16 a province, 28 its cities.
    pub fn focus(&mut self, longitude: f32, latitude: f32, zoom: f32) {
        self.canvas.flight = Some(Camera {
            longitude: wrap_longitude(longitude),
            latitude: latitude.clamp(-85.0, 85.0),
            zoom: zoom.clamp(1.0, MAX_ZOOM),
        });
    }
    /// Tell the camera how much of the left edge other panels hide.
    pub fn set_covered(&mut self, points: f32) {
        self.canvas.covered = points.max(0.0);
    }
    /// Outline the province whose panel is open.
    pub fn mark_province(&mut self, id: Option<String>) {
        self.canvas.provinces.selected = id;
    }
    /// Frame a country, regional state or territory by atlas code, or a province.
    #[allow(dead_code)]
    pub fn focus_code(&mut self, code: &str) {
        if sim_core::province_profile(code).is_some() {
            if let Some(bounds) = provinces::province_bounds(code) {
                let size = self.canvas.size.unwrap_or(Vec2::new(1600.0, 1000.0));
                let base = Frame::base(size);
                let span = bounds.width().max(bounds.height() * 1.5).max(0.5);
                let open = (size.x - self.canvas.covered).max(size.x * 0.25);
                let zoom = (open.min(size.y * 1.4) * 0.42 / span / base).clamp(2.0, 12.0);
                let shift = (size.x - open) * 0.5 / (base * zoom);
                self.focus(bounds.center().x - shift, bounds.center().y, zoom);
            }
            return;
        }
        let Some(atlas) = self.reference.clone() else {
            return;
        };
        let Some(index) = atlas.countries.iter().position(|c| c.code == code) else {
            return;
        };
        let country = &atlas.countries[index];
        // The lettered landmass describes the part worth looking at.
        let fit = self
            .canvas
            .field
            .get()
            .and_then(|f| f.labels.iter().find(|l| l.owner == index as u16));
        let (center, extent) = match fit {
            Some(fit) if fit.size > 0.0 => {
                let (p, _) = fit.at((fit.from + fit.to) * 0.5);
                (
                    [p[0], field::unmiller(p[1])],
                    fit.extent.max((fit.to - fit.from).abs()),
                )
            }
            _ => (country.anchor, (country.area.max(0.01) * 2.0).sqrt()),
        };
        let size = self.canvas.size.unwrap_or(Vec2::new(1600.0, 1000.0));
        let open = (size.x - self.canvas.covered).max(size.x * 0.25);
        let zoom = open.min(size.y * 1.4) * 0.30 / extent.max(0.5) / Frame::base(size);
        let zoom = zoom.clamp(1.6, 9.0);
        // Centre on the part of the map that panels leave visible.
        let shift = (size.x - open) * 0.5 / (Frame::base(size) * zoom);
        self.focus(center[0] - shift, center[1], zoom);
    }
    /// Immediate framing for searched features; the exact centre is part of the contract.
    pub(super) fn frame_bounds(&mut self, bounds: Rect) {
        let size = self.canvas.size.unwrap_or(Vec2::new(1600.0, 1000.0));
        let span = bounds.size().max(Vec2::splat(0.25));
        self.canvas.flight = None;
        self.camera = Camera {
            longitude: bounds.center().x,
            latitude: bounds.center().y,
            zoom: ((size.x * 0.7 / span.x).min(size.y * 0.55 / span.y) / Frame::base(size))
                .clamp(1.0, MAX_ZOOM),
        };
    }
    pub(super) fn zoom_by(&mut self, factor: f32) {
        let mut target = self.canvas.flight.unwrap_or(self.camera);
        target.zoom = (target.zoom * factor).clamp(1.0, MAX_ZOOM);
        self.canvas.flight = Some(target);
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_atlas(
        &mut self,
        ui: &Ui,
        painter: &egui::Painter,
        response: &Response,
        frame: Frame,
        atlas: &Arc<Atlas>,
        content: &Content,
        world: Option<&World>,
        selected: &mut CountryId,
    ) -> MapClick {
        let cast = Cast::new(atlas, content, world);
        let scale = frame.scale;
        let lod = reference_atlas::lod(scale);
        let projection = self
            .layer
            .statistical()
            .then(|| world.map(|w| w.project(content, Viewer::Observer)))
            .flatten();
        let reports = projection.as_ref().and_then(|p| p.as_ref().ok());
        if self.layer.statistical() {
            self.report_time.normalize(&ReportTime::dates(reports));
        }
        let under = |p: Pos2| {
            let [x, y] = frame.unproject(p);
            atlas
                .countries
                .iter()
                .position(|c| c.lods[lod].iter().any(|m| m.contains([x, y])))
        };
        let pointer = response
            .hover_pos()
            .filter(|_| response.hovered() && !response.dragged());
        let hovered = pointer.and_then(under);
        self.canvas.hovered = hovered.map(|i| cast.owners[i]);
        let highlight = self.highlight(atlas, &cast, selected);
        let styles = self.styles(atlas, &cast, highlight, reports);
        self.canvas.fills = styles
            .iter()
            .map(|s| ink([s.fill[0], s.fill[1], s.fill[2]]))
            .collect();
        let window = frame.window();
        let comfort = self.canvas.comfort;
        let urgent = self.canvas.pulsing;
        let time =
            self.canvas
                .ambience
                .tick(ui.ctx(), comfort, urgent || self.gpu && !comfort.light);
        if self.gpu {
            let ppp = ui.ctx().pixels_per_point();
            let level = ((scale * ppp * 360.0 / 1024.0).log2().ceil() as i32).clamp(0, 4) as u8;
            painter.add(Shape::Callback(
                eframe::egui_wgpu::Callback::new_paint_callback(
                    frame.rect,
                    Draw {
                        center: frame.center,
                        scale: scale * ppp,
                        pixels_per_point: ppp,
                        size: [frame.rect.width() * ppp, frame.rect.height() * ppp],
                        terrain: f32::from(u8::from(self.layer == Layer::Terrain)),
                        vignette: 0.50,
                        lakes: self.lakes,
                        time,
                        period: motion::PERIOD as f32,
                        detail: !comfort.light,
                        styles,
                        lod,
                        tiles: self
                            .tile_keys
                            .iter()
                            .filter(|k| k.level == level && tile_visible(**k, window))
                            .copied()
                            .collect(),
                    },
                ),
            ));
        } else {
            for (c, style) in atlas.countries.iter().zip(&styles) {
                let color = ink([style.fill[0], style.fill[1], style.fill[2]]);
                for m in &c.lods[lod] {
                    let beside = (m.bounds[0] + m.bounds[2]) * 0.5;
                    let place = |p: &[f32; 2]| frame.place([p[0], field::miller(p[1])], beside);
                    let mut mesh = egui::Mesh::default();
                    for p in &m.points {
                        mesh.colored_vertex(place(p), color);
                    }
                    mesh.indices = m.triangles.clone();
                    painter.add(Shape::mesh(mesh));
                    for ring in &m.rings {
                        painter.add(Shape::line(
                            ring.iter().map(place).collect(),
                            Stroke::new(0.8_f32, Color32::from_black_alpha(150)),
                        ));
                    }
                }
            }
        }
        self.paint_lines(painter, frame, atlas, window);
        let lands = world
            .filter(|w| w.strategy.is_some())
            .and_then(|w| Some((w, ProvinceMap::ready(ui.ctx(), w)?)));
        let local = matches!(self.layer, Layer::Lens(l) if l.provincial());
        self.canvas.provinces.hovered = pointer.zip(lands).and_then(|(p, (_, map))| {
            provinces::province_under(map, frame.unproject(p), scale, local)
        });
        if let Some((w, map)) = lands {
            let fills = match self.layer {
                Layer::Lens(l) if local => (crate::grand::provinces::fills(l, w).into_iter())
                    .map(|(id, c)| (id, rgb(c)))
                    .collect(),
                // Land that has changed hands for good carries its new owner's colour.
                Layer::Countries => provinces::ceded(w)
                    .map(|(id, holder)| (id, cast.tint(&holder)))
                    .collect(),
                _ => BTreeMap::new(),
            }
            .into_iter()
            .map(|(id, c)| {
                let color = ink(tones::tone(comfort, self.layer, c)).gamma_multiply(0.88);
                (id, color)
            })
            .collect();
            let tint = |id: &CountryId| ink(cast.tint(id));
            let shown = &mut self.canvas.provinces;
            shown.paint(painter, map, &frame, &fills, local);
            shown.paint_occupation(painter, map, &frame, w, &tint);
            shown.paint_rebels(painter, map, &frame, w);
        }
        if self.divisions {
            self.administrative.paint(
                painter,
                selected,
                self.selected_division.as_ref(),
                window,
                |p| frame.project(p),
            );
        }
        // Models of cities stand on the land and under everything written on it.
        let mut towns = match lands.filter(|_| self.cities && !comfort.light) {
            Some((w, _)) => {
                let shown = &mut self.canvas.towns;
                shown.paint(ui, painter, &frame, content, w, comfort.still)
            }
            None => vec![],
        };
        // Seats of the simulated governments follow the scenario, not the modern atlas.
        let capitals: BTreeMap<&str, &City> = content
            .countries
            .iter()
            .filter_map(|c| {
                let feature = atlas.countries.iter().find(|f| f.code == c.id.0)?;
                let initial = |name: &str| name.split([',', ' ']).next().map(str::to_lowercase);
                let mut own = atlas
                    .cities
                    .iter()
                    .filter(|city| city.country == feature.id);
                own.clone()
                    .find(|city| initial(&city.name) == initial(&c.capital))
                    .or_else(|| own.find(|city| city.capital))
                    .map(|city| (feature.code.as_str(), city))
            })
            .collect();
        let mut notes: Vec<disputed::Note> = disputed::paint(painter, &frame, window, pointer)
            .into_iter()
            .collect();
        let seat = |code: &str| {
            capitals.get(code).map(|c| c.position).or_else(|| {
                let feature = atlas.countries.iter().find(|c| c.code == code)?;
                let mut own = atlas.cities.iter().filter(|c| c.country == feature.id);
                own.find(|c| c.capital)
                    .map_or(Some(feature.anchor), |c| Some(c.position))
            })
        };
        if let Some(world) = world.filter(|_| self.layer == Layer::Lens(Lens::Routes)) {
            let load = super::routes::traffic(&mut self.canvas.lanes, content, world);
            let time = (!comfort.still).then_some(time);
            let note = super::routes::paint(painter, &frame, content, world, &load, pointer, time);
            notes.extend(note);
        }
        if let Some(world) = world.filter(|_| self.shows_trade()) {
            let of = if world
                .strategy
                .as_ref()
                .is_some_and(|s| s.nations.contains_key(selected))
            {
                &*selected
            } else {
                &world.player
            };
            let routes = trade::routes(&mut self.canvas.routes, content, world, of);
            let time = (!comfort.still).then_some(time);
            notes.extend(trade::paint(
                painter, &frame, content, &routes, &seat, pointer, time,
            ));
        }
        let mut occupied = self.paint_names(
            ui, painter, frame, atlas, &cast, highlight, reports, &capitals,
        );
        cities::labels(painter, frame.rect, &mut towns, &mut occupied);
        if let Some((_, map)) = lands {
            self.canvas
                .provinces
                .paint_names(ui, painter, map, &frame, &mut occupied);
        }
        let names = occupied.len();
        let badges = self.paint_conflicts(painter, frame, atlas, &cast, &capitals, &mut occupied);
        occupied.extend(&badges);
        let marks = self.place_marks(atlas, &cast, frame, &seat, &mut occupied, names);
        let cities = self.paint_cities(
            painter,
            frame,
            atlas,
            &capitals,
            &cities::replaced(&towns),
            &world
                .and_then(|w| w.strategy.as_ref())
                .map_or_else(BTreeMap::new, |s| cities::renamed(s)),
            &mut occupied,
        );
        self.paint_badges(painter, &cast, &badges);
        let on_mark = life::paint(
            painter,
            &marks,
            pointer,
            &|p| frame.project(p),
            (!comfort.still).then_some(time),
        );
        let city = pointer.and_then(|cursor| {
            cities
                .iter()
                .filter(|(_, p)| p.distance(cursor) < 8.0)
                .min_by(|a, b| a.1.distance_sq(cursor).total_cmp(&b.1.distance_sq(cursor)))
                .map(|(c, _)| *c)
        });
        let town = pointer.and_then(|p| cities::under(&towns, p));
        if pointer.is_some() {
            if let Some(index) = on_mark {
                hint(ui, response, |ui| life::explain(ui, &marks[index].mark));
            } else if let Some(town) = town {
                hint(ui, response, |ui| cities::explain(ui, &town.view));
            } else if let Some(index) = hovered {
                self.tooltip(ui, response, atlas, &cast, index, city, reports, &notes);
            } else if !notes.is_empty() {
                hint(ui, response, |ui| notes.iter().for_each(|n| n.show(ui)));
            }
            ui.ctx().set_cursor_icon(if hovered.or(on_mark).is_some() {
                egui::CursorIcon::PointingHand
            } else {
                egui::CursorIcon::Default
            });
        }
        if response.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        }
        if !response.clicked() {
            return MapClick::None;
        }
        let Some(cursor) = response.interact_pointer_pos() else {
            return MapClick::None;
        };
        if let Some(Placed { mark, .. }) = marks.iter().find(|m| m.rect.contains(cursor)) {
            return MapClick::Mark {
                code: mark.code.clone(),
                tab: mark.tab,
            };
        }
        self.canvas.water = None;
        if let Some(town) = cities::under(&towns, cursor)
            && sim_core::province_profile(town.view.province).is_some()
        {
            return MapClick::Town {
                province: town.view.province.into(),
                city: town.view.kind(),
            };
        }
        if self.divisions
            && let Some(d) = self
                .administrative
                .at(content, selected, frame.unproject(cursor))
        {
            self.selected_division = Some(d.id.clone());
        }
        let Some(index) = under(cursor) else {
            self.reference_selection = None;
            return MapClick::Ocean;
        };
        let owner = &atlas.countries[cast.owners[index] as usize];
        let id = CountryId(owner.code.clone());
        if let Some(city) = city {
            self.reference_selection = Some(ReferenceSelection::City(city.id.clone()));
            return MapClick::City(CityRef {
                name: city.name.clone(),
                country: owner.code.clone(),
                capital: city.capital,
                position: city.position,
            });
        }
        self.reference_selection = Some(ReferenceSelection::Country(owner.id.clone()));
        if let Some((_, map)) = lands
            && let Some(province) =
                provinces::province_under(map, frame.unproject(cursor), scale, local)
        {
            *selected = id;
            return MapClick::Province(province.to_owned());
        }
        if content.country(&id).is_some() {
            *selected = id.clone();
            MapClick::Major(id)
        } else if content
            .strategy
            .as_ref()
            .is_some_and(|r| r.minor(&owner.code).is_some())
        {
            MapClick::Minor(owner.code.clone())
        } else {
            MapClick::Reference(atlas.countries[index].code.clone())
        }
    }

    fn shows_trade(&self) -> bool {
        self.canvas.streams
            || matches!(
                self.layer,
                Layer::Lens(Lens::Industry | Lens::Resources | Lens::Supply)
            )
    }
    /// Find the living marks of this moment and give each its place on screen.
    fn place_marks(
        &mut self,
        atlas: &Atlas,
        cast: &Cast,
        frame: Frame,
        seat: &dyn Fn(&str) -> Option<[f32; 2]>,
        occupied: &mut Vec<Rect>,
        names: usize,
    ) -> Vec<Placed> {
        self.canvas.pulsing = false;
        let seek = std::mem::take(&mut self.canvas.seek);
        let (Some(world), Some(state)) = (cast.world, cast.state.as_deref()) else {
            return vec![];
        };
        let towns = |code: &str| {
            let Some(feature) = atlas.countries.iter().find(|c| c.code == code) else {
                return vec![];
            };
            let mut own: Vec<&City> = atlas
                .cities
                .iter()
                .filter(|c| c.country == feature.id && !c.capital)
                .collect();
            own.sort_by_key(|c| c.rank);
            own.iter().map(|c| (c.position, c.name.clone())).collect()
        };
        let region = |region: &str| {
            let rules = cast.content.strategy.as_ref()?;
            atlas
                .countries
                .iter()
                .filter(|c| rules.minor(&c.code).is_some_and(|m| m.region == region))
                .max_by(|a, b| a.area.total_cmp(&b.area))
                .map(|c| c.anchor)
        };
        let scene = life::Scene {
            content: cast.content,
            world,
            state,
            layer: self.layer,
            scale: frame.scale,
            seat,
            towns: &towns,
            region: &region,
        };
        if seek {
            let troubles = life::troubles(&scene);
            if let Some(next) = troubles.get(self.canvas.trouble % troubles.len().max(1)) {
                self.canvas.trouble += 1;
                let zoom = self.camera.zoom.max(4.0);
                self.focus(next.at[0], next.at[1], zoom);
            }
        }
        if self.canvas.quiet {
            return vec![];
        }
        let mut taken = occupied.split_off(names);
        let marks = life::arrange(
            life::gather(&scene),
            frame.scale,
            frame.rect,
            &|p| frame.project(p),
            occupied,
            &mut taken,
        );
        occupied.append(&mut taken);
        self.canvas.pulsing = marks.iter().any(Placed::urgent);
        marks
    }

    /// Rivers and optional reference infrastructure.
    fn paint_lines(&mut self, painter: &egui::Painter, frame: Frame, atlas: &Atlas, window: Rect) {
        let scale = frame.scale;
        let rivers = self.rivers && scale >= 7.0;
        let network = self.infrastructure && scale >= 22.0;
        if !rivers && !network {
            return;
        }
        let order = self
            .canvas
            .lines
            .get_or_insert_with(|| {
                let mut order: Vec<usize> = (0..atlas.lines.len())
                    .filter(|i| atlas.lines[*i].kind != "lakes")
                    .collect();
                order.sort_by_key(|i| match atlas.lines[*i].kind.as_str() {
                    "rivers" => 0,
                    "urban" => 1,
                    "roads" => 2,
                    _ => 3,
                });
                Arc::new(order)
            })
            .clone();
        let fade = ((scale - 7.0) / 9.0).clamp(0.25, 1.0);
        for line in order.iter().map(|i| &atlas.lines[*i]) {
            let river = line.kind == "rivers";
            if !(if river { rivers } else { network }) {
                if !river && !network {
                    break;
                }
                continue;
            }
            let extent = (line.bounds[2] - line.bounds[0]).max(line.bounds[3] - line.bounds[1]);
            if extent * scale < if river { 26.0 } else { 3.0 } {
                continue;
            }
            let beside = (line.bounds[0] + line.bounds[2]) * 0.5;
            let shift = longitude_shift(beside, frame.center[0]);
            if !line.visible(window.translate(Vec2::new(-shift, 0.0))) {
                continue;
            }
            let (width, color) = match line.kind.as_str() {
                "rivers" => (
                    0.7 + 0.5 * fade,
                    Color32::from_rgb(48, 84, 108).gamma_multiply(0.75 * fade),
                ),
                "rail" => (0.8, Color32::from_rgb(38, 32, 30).gamma_multiply(0.6)),
                "urban" => (1.2, Color32::from_rgb(58, 46, 40).gamma_multiply(0.55)),
                _ => (0.7, Color32::from_rgb(226, 204, 158).gamma_multiply(0.45)),
            };
            let mut points: Vec<Pos2> = Vec::with_capacity(line.points.len());
            for p in &line.points {
                let p = frame.place([p[0], field::miller(p[1])], beside);
                if points.last().is_none_or(|q| q.distance_sq(p) > 1.4) {
                    points.push(p);
                }
            }
            painter.add(Shape::line(points, Stroke::new(width, color)));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_names(
        &self,
        ui: &Ui,
        painter: &egui::Painter,
        frame: Frame,
        atlas: &Atlas,
        cast: &Cast,
        highlight: Option<u16>,
        reports: Option<&PlayerView>,
        capitals: &BTreeMap<&str, &City>,
    ) -> Vec<Rect> {
        let scale = frame.scale;
        let mut occupied: Vec<Rect> = Vec::new();
        let mut lettering = labels::Lettering::new(ui.ctx());
        let color = |owner: u16| {
            if highlight == Some(owner) {
                Color32::from_rgb(255, 214, 178)
            } else {
                Color32::from_rgb(244, 247, 252)
            }
        };
        if let Some(field) = self.canvas.field.get() {
            let major = |owner: u16| {
                cast.content
                    .country(&CountryId(atlas.countries[owner as usize].code.clone()))
                    .is_some()
            };
            let lands = cast
                .world
                .filter(|w| w.strategy.is_some())
                .and_then(|w| ProvinceMap::ready(ui.ctx(), w));
            let mut small = Vec::new();
            let titles: Vec<labels::Fit> = field
                .labels
                .iter()
                .filter_map(|fit| {
                    let code = &atlas.countries[fit.owner as usize].code;
                    let title = crate::grand::unions::map_title(cast.world?, code)?;
                    Some(fit.renamed(&title.to_uppercase()))
                })
                .collect();
            for fit in &field.labels {
                let fit = titles.iter().find(|t| t.owner == fit.owner).unwrap_or(fit);
                let beside = fit.origin[0];
                let size = fit.size * scale;
                let center = frame.place(fit.at((fit.from + fit.to) * 0.5).0, beside);
                let reach = (fit.to - fit.from).max(fit.extent) * scale;
                if !frame.rect.expand(reach * 0.6).contains(center) {
                    continue;
                }
                if size < 9.0 {
                    small.push((fit, center));
                    continue;
                }
                // Names dissolve once they would dominate the view.
                let alpha = if size < 60.0 {
                    0.94
                } else {
                    0.94 - ((size - 60.0) / 130.0).min(1.0) * 0.54
                } * (1.0 - (size - 230.0) / 90.0).clamp(0.0, 1.0);
                // They stand back where the names of provinces take over.
                let local = lands.map_or(0.0, |map| {
                    map.presence(&atlas.countries[fit.owner as usize].code, scale)
                });
                // Nor do they cover the cities of a smaller state.
                let local = local.max(((scale - 34.0) / 24.0).clamp(0.0, 1.0));
                let alpha = alpha * (1.0 - 0.62 * local);
                if alpha <= 0.12 {
                    continue;
                }
                let boxes = lettering.name(
                    painter,
                    fit,
                    &|p| frame.place(p, beside),
                    scale,
                    color(fit.owner),
                    alpha,
                );
                if alpha > 0.55 {
                    occupied.extend(boxes.into_iter().map(|r| r.shrink2(r.size() * 0.12)));
                }
            }
            small.sort_by_key(|(fit, _)| (highlight != Some(fit.owner), !major(fit.owner)));
            for (fit, center) in small {
                let extent = fit.extent * scale;
                let size = (extent / (fit.name.chars().count() as f32 * 0.62)).clamp(9.5, 11.5);
                let active = highlight == Some(fit.owner) || major(fit.owner);
                if extent < if active { 12.0 } else { 34.0 } {
                    continue;
                }
                let clear = |r: Rect| {
                    (active || r.width() < extent * 2.1 + 14.0)
                        && !occupied.iter().any(|o| o.intersects(r.expand(1.0)))
                };
                let boxes = lettering.compact(
                    painter,
                    &fit.name,
                    center,
                    size,
                    color(fit.owner),
                    0.88,
                    clear,
                );
                occupied.extend(boxes);
            }
        } else {
            // Before the field is ready, plain names at the reference anchors.
            for (i, c) in atlas.countries.iter().enumerate() {
                if cast.owners[i] != i as u16 || c.area * scale * scale < 2600.0 {
                    continue;
                }
                let clear = |r: Rect| !occupied.iter().any(|o| o.intersects(r));
                let boxes = lettering.compact(
                    painter,
                    &cast.name(&c.code).to_uppercase(),
                    frame.project(c.anchor),
                    12.0,
                    color(i as u16),
                    0.9,
                    clear,
                );
                occupied.extend(boxes);
            }
        }
        lettering.finish(painter);
        occupied.extend(
            capitals
                .values()
                .map(|c| Rect::from_center_size(frame.project(c.position), Vec2::splat(13.0))),
        );
        if self.layer.statistical() {
            let time = self.report_time.for_layer(self.layer);
            for report in reports.iter().flat_map(|r| r.reports.values()) {
                let Some(value) = layer_value(self.layer, Some(report), time) else {
                    continue;
                };
                let Some(c) = atlas.countries.iter().find(|c| c.code == report.country.0) else {
                    continue;
                };
                let anchor = frame.project(c.anchor);
                let galley = painter.layout_no_wrap(
                    format!("{value}%"),
                    theme::bold(13.0),
                    theme::PARCHMENT,
                );
                let size = galley.size() + Vec2::new(10.0, 2.0);
                let at = |dy: f32| Rect::from_center_size(anchor + Vec2::new(0.0, dy), size);
                let plate = [14.0, 26.0, 38.0, -16.0, -30.0, 52.0]
                    .map(at)
                    .into_iter()
                    .find(|r| !occupied.iter().any(|o| o.intersects(*r)))
                    .unwrap_or(at(26.0));
                painter.rect_filled(plate, 7.0, Color32::from_rgba_unmultiplied(9, 14, 22, 205));
                painter.galley(plate.center() - galley.size() * 0.5, galley, Color32::WHITE);
                occupied.push(plate);
            }
        }
        occupied
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_cities<'a>(
        &self,
        painter: &egui::Painter,
        frame: Frame,
        atlas: &'a Atlas,
        capitals: &BTreeMap<&str, &City>,
        replaced: &BTreeSet<&'static str>,
        renamed: &BTreeMap<&'static str, &str>,
        occupied: &mut Vec<Rect>,
    ) -> Vec<(&'a City, Pos2)> {
        let scale = frame.scale;
        let chosen = match &self.reference_selection {
            Some(ReferenceSelection::City(id)) => Some(id),
            _ => None,
        };
        let mut visible: Vec<(bool, bool, &City, Pos2, f32)> = Vec::new();
        for city in &atlas.cities {
            if replaced.contains(city.id.0.as_str()) {
                continue;
            }
            let own = chosen == Some(&city.id);
            let threshold = if own {
                0.0
            } else if city.capital {
                let small = atlas
                    .countries
                    .iter()
                    .any(|c| c.id == city.country && c.area < 0.08);
                if small { 34.0 } else { 9.0 }
            } else {
                15.0 + f32::from(city.rank) * 5.5
            };
            let seat = capitals.values().any(|c| c.id == city.id);
            if !own && !seat && (scale < threshold + 1.0 || !self.cities) {
                continue;
            }
            let p = frame.project(city.position);
            if !frame.rect.shrink(6.0).contains(p) {
                continue;
            }
            let alpha = if own || seat {
                1.0
            } else {
                ((scale - threshold) / 3.0).clamp(0.0, 1.0)
            };
            visible.push((own, seat, city, p, alpha));
        }
        visible.sort_by_key(|(own, major, city, ..)| (!own, !major, !city.capital, city.rank));
        let mut out = Vec::new();
        for (own, major, city, p, alpha) in visible {
            let strong = major || own;
            let font = if strong {
                theme::place(12.5, true)
            } else {
                theme::place(if city.capital { 12.5 } else { 11.5 }, false)
            };
            let color = if major {
                Color32::from_rgb(250, 226, 170)
            } else {
                Color32::from_rgb(236, 231, 217)
            }
            .gamma_multiply(alpha);
            let galley = painter.layout_no_wrap(
                renamed
                    .get(city.id.0.as_str())
                    .map_or(city.name.as_str(), |n| *n)
                    .to_owned(),
                font,
                color,
            );
            let gap = if major { 9.0 } else { 6.0 };
            let size = galley.size();
            let options = [
                Rect::from_min_size(p + Vec2::new(gap, -size.y * 0.5), size),
                Rect::from_min_size(p + Vec2::new(-gap - size.x, -size.y * 0.5), size),
                Rect::from_center_size(p + Vec2::new(0.0, size.y * 0.5 + gap - 2.0), size),
                Rect::from_center_size(p - Vec2::new(0.0, size.y * 0.5 + gap - 2.0), size),
            ];
            let room = options.into_iter().find(|r| {
                frame.rect.contains_rect(*r)
                    && !occupied
                        .iter()
                        .any(|o| o.intersects(r.expand2(Vec2::new(2.0, -1.0))))
            });
            let dot = Rect::from_center_size(p, Vec2::splat(4.0));
            // Unlabelled minor dots only add noise.
            if room.is_none() && !strong {
                continue;
            }
            let dark = Color32::from_rgb(10, 12, 16);
            if major {
                painter.circle_filled(p, 7.0, dark.gamma_multiply(0.55));
                painter.text(
                    p,
                    Align2::CENTER_CENTER,
                    theme::icon("star"),
                    theme::icon_font(11.5),
                    Color32::from_rgb(252, 220, 142),
                );
            } else {
                let radius = if city.capital { 2.7 } else { 1.9 };
                painter.circle_filled(p, radius + 1.1, dark.gamma_multiply(0.8 * alpha));
                painter.circle_filled(p, radius, color);
                if city.capital {
                    painter.circle_filled(p, 1.1, dark.gamma_multiply(alpha));
                }
            }
            occupied.push(dot);
            if let Some(r) = room {
                for offset in [
                    Vec2::new(1.0, 0.0),
                    Vec2::new(-1.0, 0.0),
                    Vec2::new(0.0, 1.0),
                    Vec2::new(0.0, -1.0),
                    Vec2::new(0.8, 1.2),
                ] {
                    painter.galley_with_override_text_color(
                        r.min + offset,
                        galley.clone(),
                        dark.gamma_multiply(0.42 * alpha),
                    );
                }
                painter.galley(r.min, galley, color);
                occupied.push(r);
            }
            out.push((city, p));
        }
        out
    }

    /// Dashed arcs between belligerents; returns the badge boxes.
    fn paint_conflicts(
        &mut self,
        painter: &egui::Painter,
        frame: Frame,
        atlas: &Atlas,
        cast: &Cast,
        capitals: &BTreeMap<&str, &City>,
        taken: &mut Vec<Rect>,
    ) -> Vec<Rect> {
        let (Some(state), Some(world)) = (&cast.state, cast.world) else {
            return vec![];
        };
        let place = |code: &str| {
            capitals.get(code).map(|c| c.position).or_else(|| {
                atlas
                    .countries
                    .iter()
                    .find(|c| c.code == code)
                    .map(|c| c.anchor)
            })
        };
        let arc = |from: [f32; 2], to: [f32; 2], color: Color32, width: f32| {
            let a = frame.project(from);
            // Take the short way round, relative to the first capital's copy.
            let dx = wrap_longitude(to[0] - from[0]) * frame.scale;
            let b = Pos2::new(a.x + dx, frame.project(to).y);
            let lift = (a.distance(b) * 0.22).clamp(14.0, 170.0);
            let top = a.lerp(b, 0.5) - Vec2::new(0.0, lift * 2.0);
            let points: Vec<Pos2> = (0..=48)
                .map(|i| {
                    let t = i as f32 / 48.0;
                    a.lerp(top, t).lerp(top.lerp(b, t), t)
                })
                .collect();
            painter.add(Shape::line(
                points.clone(),
                Stroke::new(width + 2.4, Color32::from_rgba_unmultiplied(12, 6, 8, 120)),
            ));
            painter.extend(Shape::dashed_line(
                &points,
                Stroke::new(width, color),
                10.0,
                5.0,
            ));
            for end in [a, b] {
                painter.circle_filled(end, width + 1.6, Color32::from_black_alpha(150));
                painter.circle_filled(end, width + 0.4, color);
            }
            Rect::from_center_size(points[24], Vec2::new(62.0, 24.0))
        };
        for (code, ruin, fallout) in crate::grand::nuclear::scars(world) {
            if let Some(at) = place(&code) {
                scar_mark(painter, frame.project(at), ruin, fallout);
            }
        }
        let fronts = super::war::paint(
            painter,
            painter.ctx(),
            &mut self.canvas.fronts,
            &super::war::Scene {
                frame,
                atlas,
                owners: &cast.owners,
                content: cast.content,
                world,
                state,
                seats: &place,
                provinces: ProvinceMap::ready(painter.ctx(), world),
                still: self.canvas.comfort.still,
            },
        );
        taken.extend(&fronts.taken);
        let crimson = Color32::from_rgb(222, 52, 54);
        let mut badges = Vec::new();
        for war in &state.wars {
            // A drawn front says where the war is; only its score is still missing.
            if let Some(at) = fronts.badges.get(&war.id) {
                badges.push(Rect::from_center_size(
                    *at - Vec2::new(0.0, 62.0),
                    Vec2::new(62.0, 24.0),
                ));
                continue;
            }
            if state.theatre.fronts_of(war.id).next().is_some() {
                badges.push(Rect::NOTHING);
                continue;
            }
            for (side, leader) in [
                (&war.attackers, &war.defender),
                (&war.defenders, &war.attacker),
            ] {
                for ally in side
                    .iter()
                    .filter(|c| *c != &war.attacker && *c != &war.defender)
                {
                    if let (Some(a), Some(b)) = (place(&ally.0), place(&leader.0)) {
                        arc(a, b, crimson.gamma_multiply(0.6), 1.3);
                    }
                }
            }
            badges.push(match (place(&war.attacker.0), place(&war.defender.0)) {
                (Some(a), Some(b)) => arc(a, b, crimson, 2.4),
                _ => Rect::NOTHING,
            });
        }
        for i in &state.interventions {
            badges.push(match (place(&i.actor.0), place(&i.target)) {
                (Some(a), Some(b)) => arc(a, b, theme::WARN, 1.8),
                _ => Rect::NOTHING,
            });
        }
        badges
    }
    fn paint_badges(&self, painter: &egui::Painter, cast: &Cast, badges: &[Rect]) {
        let Some(state) = &cast.state else { return };
        let player = cast.player();
        let wars = state.wars.iter().map(|w| {
            // Score from the player's side, or the attacker's when neutral.
            let score = player.map_or(w.score, |p| w.score_for(p));
            (Color32::from_rgb(222, 52, 54), theme::signed(score.into()))
        });
        let actions = state
            .interventions
            .iter()
            .map(|i| (theme::WARN, format!("{}%", i.chance)));
        for (rect, (color, text)) in badges.iter().zip(wars.chain(actions)) {
            if !rect.is_finite() || !painter.clip_rect().intersects(*rect) {
                continue;
            }
            painter.rect_filled(
                rect.translate(Vec2::new(0.0, 2.0)).expand(1.0),
                0.0,
                Color32::from_black_alpha(120),
            );
            painter.rect_filled(*rect, 0.0, theme::INK);
            theme::gradient(
                painter,
                Rect::from_min_size(rect.min, Vec2::new(26.0, rect.height())).shrink(1.0),
                color.gamma_multiply(0.85),
                color.gamma_multiply(0.45),
            );
            painter.rect_stroke(*rect, 0.0, Stroke::new(1.2_f32, color), StrokeKind::Inside);
            crossed_swords(painter, rect.min + Vec2::new(13.0, 12.0), 15.0);
            painter.text(
                rect.min + Vec2::new(44.0, 12.0),
                Align2::CENTER_CENTER,
                text,
                theme::bold(13.0),
                theme::PARCHMENT,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn tooltip(
        &self,
        ui: &Ui,
        response: &Response,
        atlas: &Atlas,
        cast: &Cast,
        index: usize,
        city: Option<&City>,
        reports: Option<&PlayerView>,
        notes: &[disputed::Note],
    ) {
        let feature = &atlas.countries[index];
        let owner = &atlas.countries[cast.owners[index] as usize];
        let id = CountryId(owner.code.clone());
        hint(ui, response, |ui| {
            ui.horizontal(|ui| {
                theme::flag(ui, &owner.code, 21.0);
                ui.label(
                    RichText::new(cast.name(&owner.code))
                        .font(theme::display(18.0))
                        .color(theme::BRASS_BRIGHT),
                );
            });
            let muted = |ui: &mut Ui, text: String| {
                ui.label(
                    RichText::new(text)
                        .font(theme::body(13.0))
                        .color(theme::MUTED),
                )
            };
            let fact = |ui: &mut Ui, name: &str, text: String, color: Color32| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(theme::icon_text(name, 14.0, theme::BRASS));
                    ui.label(RichText::new(text).font(theme::body(13.5)).color(color));
                });
            };
            if let (Some(province), Some(world)) = (self.canvas.provinces.hovered, cast.world) {
                ui.label(
                    RichText::new(world.province_name(cast.content, province))
                        .font(theme::bold(15.0))
                        .color(theme::PARCHMENT),
                );
                for (icon, text, color) in
                    crate::grand::provinces::map_notes(cast.content, world, province)
                {
                    fact(ui, icon, text, color);
                }
                if let Some(by) = world.occupied_provinces().get(province) {
                    let by = sim_core::with_articles(&cast.name(&by.0));
                    let text = format!("Occupied by {by}");
                    fact(ui, "sword", text, theme::BAD);
                }
            }
            if let Some(city) = city {
                let role = if city.capital { "Capital" } else { "City" };
                fact(
                    ui,
                    if city.capital { "star" } else { "buildings" },
                    format!("{} · {role}", city.name),
                    theme::PARCHMENT,
                );
            }
            if feature.code != owner.code {
                fact(
                    ui,
                    "flag",
                    format!("{} · territory", feature.name),
                    theme::PARCHMENT,
                );
            }
            notes.iter().for_each(|n| n.show(ui));
            if let Some(report) = reports.and_then(|r| r.reports.get(&id)) {
                let value = layer_value(self.layer, Some(report), self.report_time);
                fact(
                    ui,
                    self.layer.icon(),
                    format!(
                        "{}: {}",
                        self.layer.title(),
                        value.map_or("no release yet".into(), |v| format!("{v}%"))
                    ),
                    theme::PARCHMENT,
                );
            }
            // The people of a province differ from those of its country.
            let place = match self.layer {
                Layer::Lens(
                    Lens::Living | Lens::Peoples | Lens::Moves | Lens::Hazards | Lens::Outbreak,
                ) => self.canvas.provinces.hovered.unwrap_or(&owner.code),
                _ => &owner.code,
            };
            if let Layer::Lens(lens) = self.layer
                && let Some(text) = cast.world.and_then(|w| lens.hint(cast.content, w, place))
            {
                fact(ui, lens.icon(), text, theme::PARCHMENT);
            }
            let Some(rules) = &cast.content.strategy else {
                if cast.content.country(&id).is_none() {
                    muted(ui, "Not part of this campaign".into());
                }
                return;
            };
            let state = cast.state.as_deref();
            if let Some(profile) = rules.nation(&id) {
                match (state, cast.player()) {
                    (_, Some(player)) if *player == id => {
                        fact(ui, "crown", "Your government".into(), theme::BRASS_BRIGHT);
                    }
                    (Some(state), Some(player)) => {
                        let opinion = state.opinion(player, &id);
                        fact(
                            ui,
                            "handshake",
                            format!("Opinion of you {}", theme::signed(opinion.into())),
                            theme::grade(opinion, -15, 15),
                        );
                        if state.at_war(player, &id) {
                            fact(ui, "sword", "At war with you".into(), theme::BAD);
                        }
                        let pacts: Vec<_> = state
                            .relation(player, &id)
                            .iter()
                            .flat_map(|r| r.pacts.iter().map(|p| p.label()))
                            .collect();
                        if !pacts.is_empty() {
                            fact(ui, "scroll", pacts.join(", "), theme::PARCHMENT);
                        }
                    }
                    _ => {
                        muted(ui, profile.trait_name.clone());
                    }
                }
                if let Some(lord) = state
                    .and_then(|s| s.nations.get(&id))
                    .and_then(|n| n.overlord.as_ref())
                {
                    fact(
                        ui,
                        "crown",
                        format!("Client of {}", cast.name(&lord.0)),
                        theme::WARN,
                    );
                }
            } else if let Some(profile) = rules.minor(&owner.code) {
                muted(
                    ui,
                    rules
                        .regions
                        .get(&profile.region)
                        .cloned()
                        .unwrap_or_default(),
                );
                let Some(minor) = state.and_then(|s| s.minors.get(&owner.code)) else {
                    return;
                };
                match &minor.sphere {
                    Some(lord) => fact(
                        ui,
                        "globe",
                        format!("In the sphere of {}", cast.name(&lord.0)),
                        theme::PARCHMENT,
                    ),
                    None => fact(ui, "globe", "Unaligned".into(), theme::PARCHMENT),
                }
                let mut shares: Vec<_> = minor.influence.iter().map(|(c, v)| (*v, c)).collect();
                shares.sort_by(|a, b| b.cmp(a));
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for (share, code) in shares.iter().take(3) {
                        theme::flag(ui, &code.0, 13.0);
                        ui.label(
                            RichText::new(format!("{share}%"))
                                .font(theme::bold(13.0))
                                .color(theme::PARCHMENT),
                        );
                    }
                });
            } else {
                muted(ui, "No government in this campaign".into());
            }
        });
    }

    /// Fallback without packaged map assets: simple bundled outlines.
    fn paint_simple(
        &mut self,
        painter: &egui::Painter,
        response: &Response,
        frame: Frame,
        content: &Content,
        selected: &mut CountryId,
    ) -> MapClick {
        let mut mesh = egui::Mesh::default();
        for (points, triangles) in &self.land {
            let base = mesh.vertices.len() as u32;
            let beside = points[0][0];
            for p in points {
                mesh.colored_vertex(
                    frame.place([p[0], field::miller(p[1])], beside),
                    Color32::from_rgb(62, 70, 66),
                );
            }
            mesh.indices
                .extend(triangles.iter().map(|i| base + *i as u32));
        }
        painter.add(Shape::mesh(mesh));
        for (id, polygons) in &self.atlas.countries {
            if content.country(id).is_none() {
                continue;
            }
            let active = id == selected;
            let tint = content
                .strategy
                .as_ref()
                .and_then(|r| r.nation(id))
                .map_or([0.72, 0.66, 0.50], |n| {
                    n.color.map(|v| f32::from(v) / 255.0)
                });
            for polygon in polygons {
                let beside = polygon.points[0][0];
                let place = |p: &[f32; 2]| frame.place([p[0], field::miller(p[1])], beside);
                let mut mesh = egui::Mesh::default();
                for p in &polygon.points {
                    mesh.colored_vertex(place(p), ink(tint));
                }
                mesh.indices
                    .extend(polygon.triangles.iter().map(|i| *i as u32));
                painter.add(Shape::mesh(mesh));
                for ring in &polygon.rings {
                    painter.add(Shape::line(
                        ring.iter().map(place).collect(),
                        Stroke::new(
                            if active { 2.0_f32 } else { 0.8_f32 },
                            if active {
                                theme::BRASS_BRIGHT
                            } else {
                                Color32::from_black_alpha(160)
                            },
                        ),
                    ));
                }
            }
        }
        if self.divisions {
            self.administrative.paint(
                painter,
                selected,
                self.selected_division.as_ref(),
                frame.window(),
                |p| frame.project(p),
            );
        }
        self.hydrology
            .paint(painter, |p| frame.project(p), self.lakes, self.rivers);
        for c in &content.countries {
            let p = frame.project([c.longitude as f32, c.latitude as f32]);
            painter.circle_filled(p, 3.0, theme::BRASS_BRIGHT);
            painter.text(
                p + Vec2::new(6.0, 0.0),
                Align2::LEFT_CENTER,
                &c.name,
                theme::body(12.0),
                theme::PARCHMENT,
            );
        }
        let Some(cursor) = response
            .interact_pointer_pos()
            .filter(|_| response.clicked())
        else {
            return MapClick::None;
        };
        let point = frame.unproject(cursor);
        if self.divisions
            && let Some(d) = self.administrative.at(content, selected, point)
        {
            self.selected_division = Some(d.id.clone());
        }
        let near = content.countries.iter().find(|c| {
            frame
                .project([c.longitude as f32, c.latitude as f32])
                .distance(cursor)
                < 10.0
        });
        match near
            .map(|c| c.id.clone())
            .or_else(|| self.atlas.country_at(content, point))
        {
            Some(id) => {
                *selected = id.clone();
                MapClick::Major(id)
            }
            None => MapClick::Ocean,
        }
    }

    /// Compact map-mode and layer buttons.
    /// The current mode as a button that opens the full, grouped choice.
    pub fn mode_bar(&mut self, ui: &mut Ui, content: &Content) {
        let groups: &[(&str, Color32, &[Layer])] = if content.strategy.is_some() {
            &[
                (
                    "Map",
                    theme::NATION,
                    &[
                        Layer::Countries,
                        Layer::Terrain,
                        Layer::Lens(Lens::Regime),
                        Layer::Lens(Lens::Hazards),
                    ],
                ),
                (
                    "Diplomacy",
                    theme::DIPLOMACY,
                    &[
                        Layer::Relations,
                        Layer::Spheres,
                        Layer::Lens(Lens::Orgs),
                        Layer::Lens(Lens::Crises),
                        Layer::Lens(Lens::Alliances),
                        Layer::Lens(Lens::Unions),
                        Layer::Lens(Lens::Flashpoints),
                        Layer::Lens(Lens::Infamy),
                        Layer::Lens(Lens::Alarm),
                        Layer::Lens(Lens::Embassies),
                        Layer::Lens(Lens::Coverage),
                    ],
                ),
                (
                    "Economy",
                    theme::ECONOMY,
                    &[
                        Layer::Lens(Lens::Industry),
                        Layer::Lens(Lens::Factories),
                        Layer::Lens(Lens::Roads),
                        Layer::Lens(Lens::Routes),
                        Layer::Lens(Lens::Market),
                        Layer::Lens(Lens::Resources),
                        Layer::Lens(Lens::Research),
                        Layer::Lens(Lens::Credit),
                        Layer::Lens(Lens::Currencies),
                        Layer::Debt,
                    ],
                ),
                (
                    "War",
                    theme::MILITARY,
                    &[
                        Layer::Lens(Lens::Front),
                        Layer::Lens(Lens::Supply),
                        Layer::Lens(Lens::Nuclear),
                    ],
                ),
                (
                    "People",
                    theme::POLITICS,
                    &[
                        Layer::Lens(Lens::Freedom),
                        Layer::Lens(Lens::Unrest),
                        Layer::Lens(Lens::Mood),
                        Layer::Lens(Lens::Uprisings),
                        Layer::Lens(Lens::Movements),
                        Layer::Lens(Lens::Living),
                        Layer::Lens(Lens::Peoples),
                        Layer::Lens(Lens::Moves),
                        Layer::Lens(Lens::Outbreak),
                        Layer::Approval,
                        Layer::Needs,
                    ],
                ),
            ]
        } else {
            &[
                ("Map", theme::NATION, &[Layer::Countries, Layer::Terrain]),
                (
                    "Published figures",
                    theme::ECONOMY,
                    &[Layer::Approval, Layer::Needs, Layer::Debt],
                ),
            ]
        };
        let hue = groups
            .iter()
            .find(|g| g.2.contains(&self.layer))
            .map_or(theme::BRASS, |g| g.1);
        const CELL: f32 = 28.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            let width = (ui.available_width() - 2.0 * (CELL + 3.0)).clamp(150.0, 260.0);
            let chooser = mode_chip(ui, self.layer, hue, width, false, "Map mode");
            for (icon, name, factor) in [("minus", "Zoom out", 1.0 / 1.6), ("plus", "Zoom in", 1.6)]
            {
                if icon_button(ui, icon, false, name, "").clicked() {
                    self.zoom_by(factor);
                }
            }
            egui::Popup::from_toggle_button_response(&chooser)
                .align(egui::RectAlign::TOP_END)
                .gap(10.0)
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                .frame(theme::window_frame())
                .show(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                    for (name, color, layers) in groups {
                        ui.label(
                            RichText::new(*name)
                                .font(theme::bold(12.0))
                                .color(color.lerp_to_gamma(theme::MUTED, 0.4)),
                        );
                        for row in layers.chunks(3) {
                            ui.horizontal(|ui| {
                                for layer in row {
                                    let chosen = self.layer == *layer;
                                    if mode_chip(ui, *layer, *color, 172.0, chosen, layer.title())
                                        .on_hover_text(layer.about())
                                        .clicked()
                                    {
                                        self.layer = *layer;
                                        ui.close();
                                    }
                                }
                            });
                        }
                        ui.add_space(4.0);
                    }
                });
        });
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            if content.strategy.is_some() {
                for (i, layer) in QUICK.into_iter().enumerate() {
                    if icon_button(
                        ui,
                        layer.icon(),
                        self.layer == layer,
                        layer.title(),
                        &format!("{} Alt+{}.", layer.about(), i + 1),
                    )
                    .clicked()
                    {
                        self.layer = layer;
                    }
                }
            }
            divider(ui);
            let mut marks = !self.canvas.quiet;
            for (icon, name, about, on) in [
                (
                    "buildings",
                    "Cities",
                    "Show settlements when zoomed in.",
                    &mut self.cities,
                ),
                (
                    "swap",
                    "Trade streams",
                    "The largest trade of the selected power, in every map mode.",
                    &mut self.canvas.streams,
                ),
                (
                    "warning",
                    "Living marks",
                    "Unrest, crises, sanctions, envoys, building sites and more. Zoom in to see more of them. The full stop key visits the worst in turn.",
                    &mut marks,
                ),
            ] {
                if icon_button(ui, icon, *on, name, about).clicked() {
                    *on = !*on;
                }
            }
            self.canvas.quiet = !marks;
        });
    }
    /// Key to the current map mode. Draws nothing where the map explains itself.
    pub fn legend(&self, ui: &mut Ui, content: &Content, world: Option<&World>) {
        let swatches: Vec<(Rgb, String)> = match self.layer {
            Layer::Countries | Layer::Terrain if !self.canvas.streams => return,
            Layer::Countries | Layer::Terrain => vec![],
            Layer::Spheres => {
                let opening;
                let state = match world.map(|w| w.strategy.as_deref()) {
                    Some(state) => state,
                    None => {
                        opening = StrategyState::opening(content);
                        opening.as_ref()
                    }
                };
                let (Some(state), Some(rules)) = (state, &content.strategy) else {
                    return;
                };
                let mut counts: Vec<_> = rules
                    .nations
                    .iter()
                    .map(|n| (state.sphere_members(&n.country).count(), n))
                    .filter(|(count, _)| *count > 0)
                    .collect();
                counts.sort_by_key(|(count, _)| std::cmp::Reverse(*count));
                let mut rows: Vec<_> = counts
                    .iter()
                    .take(6)
                    .map(|(count, n)| {
                        let name = content
                            .country(&n.country)
                            .map_or(n.country.0.as_str(), |c| c.name.as_str());
                        (
                            n.color.map(|v| f32::from(v) / 255.0),
                            format!("{name} · {count}"),
                        )
                    })
                    .collect();
                rows.push(([0.50, 0.50, 0.49], "Unaligned".into()));
                rows
            }
            Layer::Lens(lens) => world.map_or(vec![], |w| {
                lens.legend(content, w)
                    .into_iter()
                    .map(|(color, text)| (rgb(color), text))
                    .collect()
            }),
            Layer::Relations => vec![
                (OWN, "Your nation".into()),
                (ALLY, "Ally".into()),
                (SUBJECT, "Client or sphere".into()),
                (HOSTILE, "At war".into()),
            ],
            layer => vec![(statistic_color(layer, None), "No published figure".into())],
        };
        let tone = |c| tones::tone(self.canvas.comfort, self.layer, c);
        egui::Frame::new()
            .fill(theme::PANEL)
            .stroke(Stroke::new(1.0_f32, theme::BRASS_DIM))
            .inner_margin(egui::Margin::symmetric(11, 8))
            .show(ui, |ui| {
                ui.set_max_width(190.0);
                ui.spacing_mut().item_spacing = Vec2::new(7.0, 3.0);
                ui.label(
                    RichText::new(self.layer.title())
                        .font(theme::display(16.0))
                        .color(theme::BRASS_BRIGHT),
                );
                let ramp: Option<(Vec<Rgb>, &str, &str)> = match self.layer {
                    Layer::Relations => Some((
                        [-100, -50, 0, 50, 100].map(opinion_color).to_vec(),
                        "Hostile",
                        "Friendly",
                    )),
                    Layer::Approval | Layer::Needs => Some((
                        [30, 45, 60, 75, 90]
                            .map(|v| statistic_color(self.layer, Some(v)))
                            .to_vec(),
                        "30%",
                        "90%",
                    )),
                    Layer::Debt => Some((
                        [20, 50, 80, 110, 140]
                            .map(|v| statistic_color(Layer::Debt, Some(v)))
                            .to_vec(),
                        "20%",
                        "140%",
                    )),
                    _ => None,
                };
                if let Some((stops, low, high)) = ramp {
                    let (bar, _) = ui.allocate_exact_size(Vec2::new(168.0, 9.0), Sense::hover());
                    let mut mesh = egui::Mesh::default();
                    for (i, stop) in stops.iter().enumerate() {
                        let x = bar.left() + bar.width() * i as f32 / (stops.len() - 1) as f32;
                        let color = ink(tone(*stop));
                        mesh.colored_vertex(Pos2::new(x, bar.top()), color);
                        mesh.colored_vertex(Pos2::new(x, bar.bottom()), color);
                        if i > 0 {
                            let n = i as u32 * 2;
                            mesh.add_triangle(n - 2, n - 1, n);
                            mesh.add_triangle(n - 1, n, n + 1);
                        }
                    }
                    ui.painter().add(Shape::mesh(mesh));
                    ui.painter().rect_stroke(
                        bar,
                        0.0,
                        Stroke::new(1.0_f32, Color32::BLACK),
                        StrokeKind::Outside,
                    );
                    ui.horizontal(|ui| {
                        let small =
                            |t: &str| RichText::new(t).font(theme::body(12.0)).color(theme::MUTED);
                        ui.set_width(168.0);
                        ui.label(small(low));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(small(high));
                        });
                    });
                }
                for (color, text) in swatches {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                        ui.painter().rect_filled(r, 0.0, ink(tone(color)));
                        ui.painter().rect_stroke(
                            r,
                            0.0,
                            Stroke::new(1.0_f32, Color32::BLACK),
                            StrokeKind::Outside,
                        );
                        ui.label(
                            RichText::new(text)
                                .font(theme::body(13.0))
                                .color(theme::PARCHMENT),
                        );
                    });
                }
                if let (Layer::Lens(Lens::Orgs), Some(w)) = (self.layer, world) {
                    crate::grand::council::orgs::map_choice(ui, w);
                }
                if self.layer == Layer::Lens(Lens::Routes) {
                    for (color, text) in super::routes::legend() {
                        line_key(ui, color, text);
                    }
                }
                if world.is_some() && self.shows_trade() {
                    ui.label(
                        RichText::new("Largest trade")
                            .font(theme::bold(12.0))
                            .color(theme::MUTED),
                    );
                    for (color, text) in trade::legend() {
                        line_key(ui, color, text);
                    }
                }
            });
    }

    /// Search and layer menus, for placing beside [`WorldMap::mode_bar`].
    pub fn tools(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: Option<&World>,
        selected: &mut CountryId,
    ) {
        let dates = if self.layer.statistical() {
            let view = world.and_then(|w| w.project(content, Viewer::Observer).ok());
            ReportTime::dates(view.as_ref())
        } else {
            vec![]
        };
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(3.0, 4.0);
            ui.spacing_mut().button_padding = Vec2::new(5.0, 2.0);
            ui.style_mut()
                .text_styles
                .insert(egui::TextStyle::Button, theme::body(12.5));
            let atlas = self.reference.clone();
            crate::persistent_menu(ui, "Map", |ui| {
                if ui.button("Show the whole world").clicked() {
                    self.focus(0.0, 20.0, 1.0);
                    ui.close();
                }
                let name = content
                    .country(selected)
                    .map_or(selected.0.as_str(), |c| c.name.as_str());
                let label = sim_core::with_articles(&format!("Go to {name}"));
                if ui.button(label).clicked() {
                    if atlas.is_some() {
                        self.focus_code(&selected.0);
                    } else if let Some(c) = content.country(selected) {
                        self.focus(c.longitude as f32, c.latitude as f32, 4.0);
                    }
                    ui.close();
                }
                ui.checkbox(&mut self.lakes, "Lakes");
                ui.checkbox(&mut self.rivers, "Rivers");
                ui.checkbox(&mut self.cities, "Cities");
                ui.checkbox(&mut self.infrastructure, "Roads and railways");
                ui.checkbox(&mut self.divisions, "Regions");
                ui.separator();
                ui.small("Made with Natural Earth · public domain");
                ui.small(
                    "Modern geography. Regions, roads and railways are not checked against 2000.",
                );
            });
            if let Some(atlas) = &atlas {
                crate::persistent_menu(ui, "Find place", |ui| {
                    self.place_search(ui, content, atlas, selected);
                });
            }
            if let Some(id) = self
                .administrative
                .picker(ui, content, &mut self.division_query)
                && let Some(d) = self.administrative.division(&id)
            {
                *selected = d.country.clone();
                let bounds = d.focus_bounds;
                self.frame_bounds(bounds);
                self.select_country(selected);
                self.selected_division = Some(id);
                self.divisions = true;
                self.canvas.water = None;
            }
            if let Some(water) = self.hydrology.picker(ui, &mut self.water_query) {
                self.frame_bounds(water.bounds);
                match water.kind {
                    crate::hydrology::WaterKind::Lake => self.lakes = true,
                    crate::hydrology::WaterKind::River => self.rivers = true,
                }
                self.canvas.water = Some(water);
            }
            if self.layer.statistical() {
                self.report_time.picker(ui, &dates);
            }
        });
    }
    pub(super) fn place_search(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        atlas: &Atlas,
        selected: &mut CountryId,
    ) {
        use crate::names_2000::answers_to;
        ui.add(egui::TextEdit::singleline(&mut self.reference_query).hint_text("Country or city"));
        let query = self.reference_query.trim().to_lowercase();
        egui::ScrollArea::vertical()
            .max_height(240.0)
            .show(ui, |ui| {
                ui.set_min_width(220.0);
                let mut found: Vec<_> = atlas
                    .countries
                    .iter()
                    .filter(|c| {
                        answers_to(&c.name, &c.later, &query) || c.code.to_lowercase() == query
                    })
                    .collect();
                found.sort_by(|a, b| a.name.cmp(&b.name));
                for c in found.into_iter().take(20) {
                    if ui.button(&c.name).clicked() {
                        self.reference_selection = Some(ReferenceSelection::Country(c.id.clone()));
                        self.focus_code(&c.code);
                        let id = CountryId(c.code.clone());
                        if content.country(&id).is_some() {
                            *selected = id;
                        }
                        ui.close();
                    }
                }
                if query.len() >= 2 {
                    for city in atlas
                        .cities
                        .iter()
                        .filter(|c| answers_to(&c.name, &c.later, &query))
                        .take(30)
                    {
                        let country = atlas
                            .countries
                            .iter()
                            .find(|c| c.id == city.country)
                            .map_or("", |c| c.name.as_str());
                        if ui.button(format!("{} · {}", city.name, country)).clicked() {
                            self.reference_selection =
                                Some(ReferenceSelection::City(city.id.clone()));
                            self.focus(city.position[0], city.position[1], 10.0);
                            self.cities = true;
                            ui.close();
                        }
                    }
                }
            });
    }

    /// Reference details for a chosen city, division or water feature, or a place without a
    /// government. Returns true when the player asks for the country's full details.
    pub fn inspection_window(
        &mut self,
        ctx: &egui::Context,
        content: &Content,
        world: Option<&World>,
        selected: &mut CountryId,
        bounds: Rect,
    ) -> bool {
        let governed = |code: &str| {
            content.country(&CountryId(code.into())).is_some()
                || content
                    .strategy
                    .as_ref()
                    .is_some_and(|r| r.minor(code).is_some() || r.territories.contains_key(code))
        };
        // Governments have their own panels.
        if self.canvas.water.is_none()
            && self.selected_division.is_none()
            && let Some(ReferenceSelection::Country(id)) = &self.reference_selection
            && self
                .reference
                .as_ref()
                .and_then(|a| a.countries.iter().find(|c| c.id == *id))
                .is_none_or(|c| governed(&c.code))
        {
            return false;
        }
        self.inspector(ctx, content, world, selected, bounds)
    }
    pub(super) fn inspector(
        &mut self,
        ctx: &egui::Context,
        content: &Content,
        world: Option<&World>,
        selected: &mut CountryId,
        bounds: Rect,
    ) -> bool {
        let atlas = self.reference.clone();
        let division = self
            .selected_division
            .as_ref()
            .and_then(|id| self.administrative.division(id))
            .filter(|d| d.country == *selected);
        let division = division.map(|d| {
            (
                d.display_name().to_owned(),
                d.description(content),
                d.country.0.clone(),
                d.focus_bounds,
            )
        });
        if self.reference_selection.is_none() && self.canvas.water.is_none() && division.is_none() {
            return false;
        }
        let city = match (&self.reference_selection, &atlas) {
            (Some(ReferenceSelection::City(id)), Some(a)) => a.cities.iter().find(|c| c.id == *id),
            _ => None,
        };
        let country = match (&self.reference_selection, &atlas) {
            (Some(ReferenceSelection::Country(id)), Some(a)) => {
                a.countries.iter().find(|c| c.id == *id)
            }
            (Some(ReferenceSelection::City(_)), Some(a)) => {
                city.and_then(|city| a.countries.iter().find(|c| c.id == city.country))
            }
            _ => None,
        };
        let projection = world.map(|w| w.project(content, Viewer::Observer));
        let reports = projection.as_ref().and_then(|p| p.as_ref().ok());
        let time = self.report_time.for_layer(self.layer);
        let water = self.canvas.water.clone();
        let (mut open, mut details, mut focus) = (true, false, None);
        let width = 290.0_f32.min(bounds.width() - 24.0).max(160.0);
        let window = egui::Window::new("Map inspection")
            .id(egui::Id::new("atlas_inspector"))
            .default_pos(bounds.left_bottom() + Vec2::new(12.0, -260.0))
            .default_width(width)
            .resizable(false)
            .constrain_to(bounds);
        theme::framed(window, ctx, "Map inspection", &mut open, |ui| {
            egui::ScrollArea::vertical()
                    .max_height((bounds.height() - 80.0).max(60.0))
                    .show(ui, |ui| {
                        if let Some(water) = &water {
                            ui.strong(&water.name);
                            ui.small(match water.kind {
                                crate::hydrology::WaterKind::Lake => "Lake",
                                crate::hydrology::WaterKind::River => "River",
                            });
                            if !water.alternate_name.is_empty() {
                                ui.small(format!("Also {}", water.alternate_name));
                            }
                        } else if let Some((name, about, code, area)) = &division {
                            ui.horizontal(|ui| {
                                theme::flag(ui, code, 18.0);
                                ui.strong(name);
                            });
                            ui.small(about);
                            ui.horizontal(|ui| {
                                if ui.button("Show on map").clicked() {
                                    focus = Some(Some(*area));
                                }
                                if ui.button("Deselect").clicked() {
                                    focus = Some(None);
                                }
                            });
                            if ui.button("Country details →").clicked() {
                                details = true;
                            }
                        } else {
                            if let Some(city) = city {
                                ui.strong(&city.name);
                                ui.small(if city.capital {
                                    "Capital"
                                } else {
                                    "City"
                                });
                            }
                            if let Some(c) = country {
                                ui.horizontal(|ui| {
                                    theme::flag(ui, &c.code, 18.0);
                                    ui.strong(&c.name);
                                });
                                let id = CountryId(c.code.clone());
                                if let Some(d) = content.country(&id) {
                                    ui.label(&d.capital);
                                    if let Some(report) = reports.and_then(|r| r.reports.get(&id)) {
                                        ui.label(report.regime.label());
                                        if let Some(release) = time.release(report) {
                                            ui.label(format!(
                                                "Approval {}% · needs {}%",
                                                release.approval, release.needs
                                            ));
                                            ui.small(format!(
                                                "Published {}",
                                                theme::long_date(release.day)
                                            ));
                                        } else {
                                            ui.small("Nothing published yet");
                                        }
                                    }
                                    if ui.button("Country details →").clicked() {
                                        *selected = id;
                                        details = true;
                                    }
                                } else if content.strategy.as_ref().and_then(|r| r.minor(&c.code)).is_none() {
                                    ui.label("Not part of this campaign");
                                }
                            }
                        }
                        ui.separator();
                        ui.small("Natural Earth, modern geography, not checked against 2000. Cities, roads and railways are for orientation only.");
                    });
        });
        match focus {
            Some(Some(area)) => self.frame_bounds(area),
            Some(None) => self.selected_division = None,
            None => {}
        }
        if !open {
            self.reference_selection = None;
            self.selected_division = None;
            self.canvas.water = None;
        }
        details
    }
}
/// The box that follows the pointer over the map.
fn hint(ui: &Ui, response: &Response, content: impl FnOnce(&mut Ui)) {
    egui::Tooltip::always_open(
        ui.ctx().clone(),
        ui.layer_id(),
        response.id.with("map-tooltip"),
        egui::PopupAnchor::Pointer,
    )
    .gap(16.0)
    .show(|ui| {
        ui.set_max_width(300.0);
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 3.0);
        content(ui);
    });
}
/// Modes one key away, in the order of their buttons.
const QUICK: [Layer; 6] = [
    Layer::Countries,
    Layer::Relations,
    Layer::Lens(Lens::Regime),
    Layer::Lens(Lens::Industry),
    Layer::Lens(Lens::Orgs),
    Layer::Lens(Lens::Front),
];
impl WorldMap {
    pub fn set_comfort(&mut self, comfort: Comfort) {
        self.canvas.comfort = comfort;
    }
    /// The map itself holds the focus after a click.
    pub fn has_keys(&self, ctx: &egui::Context) -> bool {
        self.canvas.id.is_some() && ctx.memory(|m| m.focused()) == self.canvas.id
    }
    /// Colour the map by one of the strategy layers.
    pub fn show_lens(&mut self, lens: Lens) {
        self.layer = Layer::Lens(lens);
    }
    /// Alt and a digit pick a mode, a full stop visits the next trouble spot. `taken` are
    /// keys the player gave another meaning.
    pub fn shortcuts(&mut self, ctx: &egui::Context, taken: &[egui::Key]) {
        const DIGITS: [egui::Key; 6] = [
            egui::Key::Num1,
            egui::Key::Num2,
            egui::Key::Num3,
            egui::Key::Num4,
            egui::Key::Num5,
            egui::Key::Num6,
        ];
        let taken_by_other = ctx.wants_keyboard_input() && !self.has_keys(ctx);
        let modal = ctx.memory(|m| m.top_modal_layer().is_some());
        if taken_by_other || modal || egui::Popup::is_any_open(ctx) {
            return;
        }
        for (key, layer) in DIGITS.into_iter().zip(QUICK) {
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::ALT, key)) {
                self.layer = layer;
            }
        }
        if !taken.contains(&egui::Key::Period)
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Period))
        {
            self.canvas.seek = true;
        }
    }
    pub fn is_clean(&self) -> bool {
        self.canvas.clean.is_some()
    }
    /// Only the map, for a photo or a quiet look. The same key or Escape brings the
    /// interface back. `free` is false while the player uses the key for something else.
    pub fn clean_view(&mut self, ctx: &egui::Context, free: bool) -> bool {
        let pressed = |key| ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key));
        let now = ctx.input(|i| i.time);
        match self.canvas.clean {
            None if free && pressed(egui::Key::F10) => self.canvas.clean = Some(now),
            Some(_) if pressed(egui::Key::F10) || pressed(egui::Key::Escape) => {
                self.canvas.clean = None;
            }
            _ => {}
        }
        let Some(since) = self.canvas.clean else {
            return false;
        };
        if now - since < 3.0 {
            egui::Area::new(egui::Id::new("clean_view_hint"))
                .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -28.0))
                .interactable(false)
                .show(ctx, |ui| {
                    theme::window_frame().show(ui, |ui| {
                        ui.label("F10 or Esc brings the interface back");
                    });
                });
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
        true
    }
}
/// Two blades with guards, drawn as strokes so the badge stays crisp at any scale.
fn crossed_swords(painter: &egui::Painter, center: Pos2, size: f32) {
    let r = size * 0.5;
    for side in [-1.0f32, 1.0] {
        let along = Vec2::new(side, -1.0) * std::f32::consts::FRAC_1_SQRT_2;
        let across = Vec2::new(along.y, -along.x);
        let steel = Stroke::new(1.7_f32, theme::PARCHMENT);
        painter.line_segment([center - along * r, center + along * r], steel);
        let guard = center - along * r * 0.45;
        painter.line_segment(
            [guard - across * r * 0.36, guard + across * r * 0.36],
            steel,
        );
    }
}
fn divider(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(7.0, 28.0), Sense::hover());
    ui.painter().vline(
        r.center().x,
        r.shrink(4.0).y_range(),
        Stroke::new(1.0_f32, theme::BRASS_DIM),
    );
}
/// A map mode with its name; the sign keeps the hue of its group.
fn mode_chip(
    ui: &mut Ui,
    layer: Layer,
    color: Color32,
    width: f32,
    on: bool,
    name: &str,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 28.0), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, name)
    });
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let state = material::State::of(&response, true).on(on);
        let (words, _) = material::button(p, rect, material::Tone::Plain, state);
        p.text(
            rect.left_center() + Vec2::new(17.0, 0.0),
            Align2::CENTER_CENTER,
            theme::icon(layer.icon()),
            theme::icon_font(15.0),
            color,
        );
        p.text(
            rect.left_center() + Vec2::new(32.0, 0.0),
            Align2::LEFT_CENTER,
            layer.title(),
            theme::bold(13.0),
            words,
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
fn icon_button(ui: &mut Ui, icon: &str, on: bool, name: &str, about: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, name)
    });
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let state = material::State::of(&response, true).on(on);
        let (words, accent) = material::button(p, rect, material::Tone::Plain, state);
        p.text(
            rect.center(),
            Align2::CENTER_CENTER,
            theme::icon(icon),
            theme::icon_font(15.0),
            if on { accent } else { words },
        );
    }
    response.on_hover_ui(|ui| {
        ui.label(
            RichText::new(name)
                .font(theme::bold(14.5))
                .color(theme::BRASS_BRIGHT),
        );
        if !about.is_empty() {
            ui.label(
                RichText::new(about)
                    .font(theme::body(13.0))
                    .color(theme::MUTED),
            );
        }
    })
}

/// A place that was struck, or land where the dust came down.
fn scar_mark(painter: &egui::Painter, at: Pos2, ruin: i32, fallout: i32) {
    let struck = ruin > 0;
    let color = if struck {
        Color32::from_rgb(226, 96, 62)
    } else {
        Color32::from_rgb(196, 182, 74)
    };
    let radius = if struck { 11.0 } else { 7.5 };
    let haze = radius + 4.0 + (ruin.max(fallout) as f32) * 0.12;
    painter.circle_filled(at, haze, color.gamma_multiply(0.14));
    painter.circle_filled(at, radius, Color32::from_black_alpha(200));
    painter.circle_stroke(at, radius, Stroke::new(1.2_f32, color));
    painter.text(
        at,
        egui::Align2::CENTER_CENTER,
        theme::icon("radioactive"),
        theme::icon_font(radius * 1.4),
        color,
    );
}
/// A short stroke and its meaning, for the legend.
fn line_key(ui: &mut Ui, color: Color32, text: &str) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
        let line = Stroke::new(3.0_f32, color);
        ui.painter().hline(r.x_range(), r.center().y, line);
        ui.label(
            RichText::new(text)
                .font(theme::body(13.0))
                .color(theme::PARCHMENT),
        );
    });
}
/// Developer view for map work: `STATECRAFT_MAP_PREVIEW="mode,lon,lat,zoom[,select][,war][,fronts][,streams][,safe][,still][,light][,bare][,days:N]"`.
pub struct Preview {
    map: WorldMap,
    content: Content,
    world: Option<World>,
    selected: CountryId,
}
impl Preview {
    pub fn requested() -> Option<String> {
        std::env::var("STATECRAFT_MAP_PREVIEW").ok()
    }
    pub fn new(cc: &eframe::CreationContext<'_>, request: &str) -> Result<Self, String> {
        theme::install(&cc.egui_ctx);
        let content = Content::grand_strategy_bundled()?;
        let parts: Vec<&str> = request.split(',').map(str::trim).collect();
        let number = |i: usize, or: f32| parts.get(i).and_then(|v| v.parse().ok()).unwrap_or(or);
        let mut map = WorldMap::new();
        map.install_renderer(cc);
        map.canvas.started = true;
        map.layer = match parts.first().copied().unwrap_or("political") {
            "terrain" => Layer::Terrain,
            "spheres" => Layer::Spheres,
            "relations" => Layer::Relations,
            other
                if Lens::ALL
                    .iter()
                    .any(|l| l.title().eq_ignore_ascii_case(other)) =>
            {
                Layer::Lens(
                    *Lens::ALL
                        .iter()
                        .find(|l| l.title().eq_ignore_ascii_case(other))
                        .expect("checked"),
                )
            }
            "approval" => Layer::Approval,
            "needs" => Layer::Needs,
            "debt" => Layer::Debt,
            _ => Layer::Countries,
        };
        map.camera = Camera {
            longitude: number(1, 10.0),
            latitude: number(2, 30.0),
            zoom: number(3, 1.0),
        };
        let player = CountryId("GBR".into());
        let mut world = World::new(&content, player, 17)?;
        if parts.contains(&"war")
            && let Some(state) = &mut world.strategy
        {
            let id = |code: &str| CountryId(code.into());
            state.wars.push(sim_core::War {
                id: 900,
                attacker: id("GBR"),
                defender: id("RUS"),
                attackers: vec![id("GBR"), id("USA")],
                defenders: vec![id("RUS")],
                goal: sim_core::WarGoal::Humiliate,
                started: world.day,
                score: 24,
                battles: vec![],
                attacker_losses: 0,
                defender_losses: 0,
                offensives: vec![],
            });
            state.interventions.push(sim_core::Intervention {
                actor: id("FRA"),
                target: "DZA".into(),
                started: world.day,
                ready: world.day,
                chance: 55,
            });
        }
        if parts.contains(&"fronts") {
            world = Self::fronts(&content)?;
        }
        if parts.contains(&"reports") {
            world
                .advance(&content, sim_core::DaySpan::new(31))
                .map_err(|e| format!("{e:?}"))?;
        }
        for days in parts
            .iter()
            .filter_map(|p| p.strip_prefix("days:")?.parse().ok())
        {
            world
                .advance(&content, sim_core::DaySpan::new(days))
                .map_err(|e| format!("{e:?}"))?;
        }
        map.canvas.streams = parts.contains(&"streams");
        map.canvas.clean = parts.contains(&"bare").then_some(0.0);
        map.set_comfort(Comfort {
            still: parts.contains(&"still"),
            light: parts.contains(&"light"),
            distinct: parts.contains(&"safe"),
        });
        let selected = parts
            .get(4)
            .filter(|c| c.len() == 3 && **c != "war")
            .map_or(world.player.clone(), |c| CountryId((*c).into()));
        map.select_country(&selected);
        Ok(Self {
            map,
            content,
            world: Some(world),
            selected,
        })
    }
    /// India on two borders and at sea, and an American landing in Cuba.
    fn fronts(content: &Content) -> Result<World, String> {
        use sim_core::{Action, FrontOrder, StrategyAction, TheatreOrder, WarGoal};
        let id = |code: &str| CountryId(code.into());
        let mut world = World::new(content, id("IND"), 17)?;
        let act = |world: &mut World, action| {
            let me = world.player.clone();
            if let Some(state) = &mut world.strategy
                && let Some(n) = state.nations.get_mut(&me)
            {
                n.influence = sim_core::INFLUENCE_CAP;
            }
            world.issue(content, Action::Strategy { action })
        };
        let target = "NPL".into();
        act(
            &mut world,
            StrategyAction::Theatre(TheatreOrder::Invade { target }),
        )?;
        let (target, goal) = (id("MMR"), WarGoal::Humiliate);
        act(&mut world, StrategyAction::DeclareWar { target, goal })?;
        let pushed: Vec<u64> = world.strategy.iter_mut().fold(vec![], |_, state| {
            state.wars.push(sim_core::War {
                id: 900,
                attacker: id("USA"),
                defender: id("CUB"),
                attackers: vec![id("USA")],
                defenders: vec![id("CUB")],
                goal,
                started: world.day,
                score: 0,
                battles: vec![],
                attacker_losses: 0,
                defender_losses: 0,
                offensives: vec![],
            });
            state.theatre.fronts.iter().map(|f| f.id).collect()
        });
        world
            .advance(content, sim_core::DaySpan::new(25))
            .map_err(|e| format!("{e:?}"))?;
        for front in pushed {
            let order = Some(FrontOrder::Push);
            let order = TheatreOrder::SetFrontOrder { front, order };
            if let Err(e) = act(&mut world, StrategyAction::Theatre(order)) {
                eprintln!("{e}");
            }
        }
        Ok(world)
    }
}
impl eframe::App for Preview {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let screen = ctx.content_rect();
        self.map.advance_benchmark(ctx);
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                let click =
                    self.map
                        .canvas(ui, &self.content, self.world.as_ref(), &mut self.selected);
                if click != MapClick::None {
                    eprintln!("{click:?}");
                }
            });
        self.map.shortcuts(ctx, &[]);
        if self.map.clean_view(ctx, true) {
            return;
        }
        egui::Area::new("preview_modes".into())
            .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -12.0))
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(theme::PANEL)
                    .inner_margin(6)
                    .show(ui, |ui| {
                        ui.set_max_width(560.0);
                        ui.vertical(|ui| {
                            self.map.mode_bar(ui, &self.content);
                            self.map.tools(
                                ui,
                                &self.content,
                                self.world.as_ref(),
                                &mut self.selected,
                            );
                        });
                    });
            });
        egui::Area::new("preview_legend".into())
            .anchor(Align2::RIGHT_BOTTOM, Vec2::new(-12.0, -12.0))
            .show(ctx, |ui| {
                self.map.legend(ui, &self.content, self.world.as_ref())
            });
        self.map.inspection_window(
            ctx,
            &self.content,
            self.world.as_ref(),
            &mut self.selected,
            screen,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn screen() -> Rect {
        Rect::from_min_size(Pos2::ZERO, Vec2::new(1600.0, 1000.0))
    }
    fn run(
        map: &mut WorldMap,
        content: &Content,
        world: Option<&World>,
        selected: &mut CountryId,
        ctx: &egui::Context,
        events: Vec<egui::Event>,
    ) -> MapClick {
        let mut click = MapClick::None;
        let _ = ctx.run(
            egui::RawInput {
                focused: true,
                screen_rect: Some(screen()),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| click = map.canvas(ui, content, world, selected));
            },
        );
        click
    }
    #[test]
    fn map_view_always_fills_the_window_and_pacific_zoom_keeps_its_anchor() {
        for size in [(1600.0, 1000.0), (2560.0, 1000.0), (900.0, 1400.0)] {
            let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(size.0, size.1));
            for latitude in [-89.0, 0.0, 89.0] {
                let frame = Frame::new(
                    Camera {
                        longitude: 179.0,
                        latitude,
                        zoom: 0.2,
                    },
                    rect,
                );
                assert!(frame.scale * 360.0 >= size.0 - 0.1);
                let half = size.1 * 0.5 / frame.scale;
                assert!(frame.center[1] + half <= NORTH + 0.01);
                assert!(frame.center[1] - half >= SOUTH - 0.01);
            }
        }
        let frame = Frame::new(
            Camera {
                longitude: 179.0,
                latitude: -18.0,
                zoom: 6.0,
            },
            screen(),
        );
        let cursor = Pos2::new(1200.0, 400.0);
        let (a, b) = (
            frame.unproject(cursor),
            frame.zoomed(cursor, 1.4).unproject(cursor),
        );
        assert!((a[0] - b[0]).abs() < 0.001 && (a[1] - b[1]).abs() < 0.001);
        let west = TileKey {
            level: 4,
            x: 0,
            y: 9,
        };
        let east = TileKey {
            level: 4,
            x: 31,
            y: 9,
        };
        assert!(tile_visible(west, frame.window()) && tile_visible(east, frame.window()));
        assert_eq!(wrap_longitude(181.0), -179.0);
    }
    #[test]
    fn map_palette_separates_neighbours_and_keeps_authored_colours() {
        let (atlas, _, _) = Atlas::load().unwrap();
        let content = Content::grand_strategy_bundled().unwrap();
        let neighbours = field::Borders::new(&atlas, 0).neighbours();
        let palette = political_palette(&atlas, &content, &neighbours);
        let owners = field::owners(&atlas, content.strategy.as_ref().map(|r| &r.territories));
        let rules = content.strategy.as_ref().unwrap();
        for (a, b) in neighbours {
            let (a, b) = (owners[a as usize] as usize, owners[b as usize] as usize);
            let governed = |i: usize| rules.minor(&atlas.countries[i].code).is_some();
            if a != b && governed(a) && governed(b) {
                assert_ne!(
                    palette[a], palette[b],
                    "{} and {}",
                    atlas.countries[a].name, atlas.countries[b].name
                );
            }
        }
        let find = |code: &str| atlas.countries.iter().position(|c| c.code == code).unwrap();
        assert_eq!(palette[find("GRL")], palette[find("DNK")]);
        assert_eq!(palette[find("HKG")], palette[find("CHN")]);
        assert_eq!(
            palette[find("FRA")],
            rules
                .nation(&CountryId("FRA".into()))
                .unwrap()
                .color
                .map(|v| f32::from(v) / 255.0)
        );
    }
    #[test]
    fn living_marks_open_their_panel_and_keys_steer_the_map() {
        let (atlas, _, _) = Atlas::load().unwrap();
        let content = Content::grand_strategy_bundled().unwrap();
        let mut world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
        let france = CountryId("FRA".into());
        let state = &mut **world.strategy.as_mut().unwrap();
        state.politics.countries.get_mut(&france).unwrap().stage = sim_core::UnrestStage::Uprising;
        let before = world.hash();
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let mut map = WorldMap::new();
        map.reference = Some(atlas);
        map.set_comfort(Comfort {
            still: true,
            ..Default::default()
        });
        let mut selected = world.player.clone();
        let mut frame = |map: &mut WorldMap, events| {
            run(map, &content, Some(&world), &mut selected, &ctx, events)
        };
        let key = |key, modifiers| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        // The shell reads keys at the start of a frame; here a frame of their own will do.
        let press = |map: &mut WorldMap, event: egui::Event, taken: &[egui::Key]| {
            let input = egui::RawInput {
                events: vec![event],
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                map.shortcuts(ctx, taken);
                map.clean_view(ctx, true);
            });
        };
        frame(&mut map, vec![]);
        let stop = key(egui::Key::Period, egui::Modifiers::NONE);
        press(&mut map, stop.clone(), &[egui::Key::Period]);
        assert!(!map.canvas.seek, "a key with another meaning is left alone");
        press(&mut map, stop, &[]);
        // Reduced motion arrives at once: the uprising is the worst trouble of all.
        frame(&mut map, vec![]);
        frame(&mut map, vec![]);
        assert!((map.camera.longitude - 2.3).abs() < 0.5 && map.camera.zoom >= 4.0);
        let paris = Frame::new(map.camera, screen()).project([2.35, 48.86]);
        let pos = paris - Vec2::new(0.0, 23.0);
        frame(&mut map, vec![egui::Event::PointerMoved(pos)]);
        let mut click = MapClick::None;
        for pressed in [true, false] {
            let event = egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            click = frame(&mut map, vec![event]);
        }
        let expected = MapClick::Mark {
            code: "FRA".into(),
            tab: crate::Tab::Diplomacy,
        };
        assert_eq!(click, expected);
        // Hidden marks leave the country below them to the click.
        map.canvas.quiet = true;
        frame(&mut map, vec![]);
        assert!(!map.canvas.pulsing);
        press(&mut map, key(egui::Key::Num2, egui::Modifiers::ALT), &[]);
        assert!(map.layer == Layer::Relations);
        press(&mut map, key(egui::Key::F10, egui::Modifiers::NONE), &[]);
        assert!(map.is_clean());
        press(&mut map, key(egui::Key::Escape, egui::Modifiers::NONE), &[]);
        assert!(!map.is_clean());
        assert_eq!(world.hash(), before);
    }
    #[test]
    fn map_canvas_reports_clicks_by_government_and_settles_after_focus() {
        let (atlas, _, _) = Atlas::load().unwrap();
        let content = Content::grand_strategy_bundled().unwrap();
        let world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
        let before = world.hash();
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let mut map = WorldMap::new();
        map.reference = Some(atlas);
        map.cities = false;
        let mut selected = world.player.clone();
        run(
            &mut map,
            &content,
            Some(&world),
            &mut selected,
            &ctx,
            vec![],
        );
        assert!(map.layer == Layer::Countries);
        for (place, expected) in [
            ([2.6, 46.6], MapClick::Major(CountryId("FRA".into()))),
            ([-3.8, 40.0], MapClick::Minor("ESP".into())),
            ([-42.0, 72.0], MapClick::Minor("DNK".into())),
            ([125.8, -8.8], MapClick::Reference("TLS".into())),
            ([-35.0, 35.0], MapClick::Ocean),
        ] {
            let frame = Frame::new(map.camera, screen());
            let pos = frame.project(place);
            run(
                &mut map,
                &content,
                Some(&world),
                &mut selected,
                &ctx,
                vec![egui::Event::PointerMoved(pos)],
            );
            let mut click = MapClick::None;
            for pressed in [true, false] {
                let event = egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                };
                click = run(
                    &mut map,
                    &content,
                    Some(&world),
                    &mut selected,
                    &ctx,
                    vec![event],
                );
            }
            assert_eq!(click, expected);
        }
        assert_eq!(selected.0, "FRA");
        map.focus_code("JPN");
        for _ in 0..400 {
            run(
                &mut map,
                &content,
                Some(&world),
                &mut selected,
                &ctx,
                vec![],
            );
        }
        assert!(map.canvas.flight.is_none(), "focus must settle");
        assert!(
            (map.camera.longitude - 138.0).abs() < 4.0,
            "{:?}",
            map.camera
        );
        assert!(map.camera.zoom > 2.0);
        // Every mode and the menu backdrop draw without a campaign or a GPU.
        for layer in [
            Layer::Terrain,
            Layer::Spheres,
            Layer::Relations,
            Layer::Approval,
        ] {
            map.layer = layer;
            run(
                &mut map,
                &content,
                Some(&world),
                &mut selected,
                &ctx,
                vec![],
            );
            run(&mut map, &content, None, &mut selected, &ctx, vec![]);
        }
        assert_eq!(world.hash(), before);
    }
}
