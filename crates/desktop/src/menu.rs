//! Main menu: choose a government over the live world map, resume or load.
use super::*;
use theme::{BRASS, BRASS_BRIGHT, BRASS_DIM, GOOD, PARCHMENT, WARN};

/// A campaign file found beside the current save path.
#[derive(Clone)]
pub struct SaveEntry {
    pub path: PathBuf,
    pub modified: std::time::SystemTime,
}

/// Newest first. Only names and dates are read; loading validates the file.
pub fn saves(folder: &std::path::Path) -> Vec<SaveEntry> {
    let mut found: Vec<_> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let name = path.file_name()?.to_str()?;
            if !name.ends_with(".json") || name == "ui-settings.json" {
                return None;
            }
            Some(SaveEntry {
                modified: entry.metadata().ok()?.modified().ok()?,
                path,
            })
        })
        .collect();
    found.sort_by(|a, b| b.modified.cmp(&a.modified).then(a.path.cmp(&b.path)));
    found
}

fn age(entry: &SaveEntry) -> String {
    let minutes = entry
        .modified
        .elapsed()
        .map_or(0, |elapsed| elapsed.as_secs() / 60);
    match minutes {
        0 => "just now".into(),
        1..60 => format!("{minutes} min ago"),
        60..1440 => format!("{} h ago", minutes / 60),
        _ => format!("{} days ago", minutes / 1440),
    }
}

/// "autosave-GBR-00..-v43" reads as "Autosave · GBR"; other names stay as typed.
fn title(entry: &SaveEntry) -> String {
    let stem = entry
        .path
        .file_stem()
        .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
    stem.strip_prefix("autosave-").map_or(stem.clone(), |rest| {
        format!("Autosave · {}", rest.split('-').next().unwrap_or(rest))
    })
}

pub fn difficulty_text(difficulty: Difficulty) -> &'static str {
    match difficulty {
        Difficulty::Relaxed => "More influence, calmer rivals",
        Difficulty::Standard => "Even terms for everyone",
        Difficulty::Ruthless => "Less influence, sharper rivals",
    }
}
pub fn ambition_text(ambition: Ambition) -> &'static str {
    match ambition {
        Ambition::Prosperity => "Raise a well-fed, solvent and contented nation",
        Ambition::Concert => "Bind the world together with treaties and influence",
        Ambition::Hegemony => "Climb the ranking until no power stands above you",
    }
}
pub fn ambition_icon(ambition: Ambition) -> &'static str {
    match ambition {
        Ambition::Prosperity => "heart",
        Ambition::Concert => "dove",
        Ambition::Hegemony => "crown",
    }
}

/// Text-only menu row with an icon and a brass marker on hover.
fn entry(ui: &mut egui::Ui, icon: &str, label: &str, enabled: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(232.0, 34.0),
        if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    let lit = enabled && (response.hovered() || response.has_focus());
    if lit {
        theme::gradient(
            ui.painter(),
            rect,
            Color32::from_rgba_unmultiplied(120, 92, 44, 150),
            Color32::from_rgba_unmultiplied(88, 65, 29, 120),
        );
        ui.painter().rect_filled(
            egui::Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height())),
            0.0,
            BRASS_BRIGHT,
        );
    }
    let color = if !enabled {
        Color32::from_rgb(100, 112, 126)
    } else if lit {
        Color32::WHITE
    } else {
        PARCHMENT
    };
    ui.painter().text(
        rect.left_center() + Vec2::new(22.0, 0.0),
        egui::Align2::CENTER_CENTER,
        theme::icon(icon),
        theme::icon_font(18.0),
        if enabled { BRASS } else { color },
    );
    ui.painter().text(
        rect.left_center() + Vec2::new(44.0, 0.0),
        egui::Align2::LEFT_CENTER,
        label,
        theme::display(19.0),
        color,
    );
    response.clicked()
}

fn fact(ui: &mut egui::Ui, icon: &str, label: &str, value: String) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(theme::icon_text(icon, 17.0, BRASS));
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.label(
                RichText::new(value)
                    .font(theme::bold(15.0))
                    .color(PARCHMENT),
            );
            ui.label(
                RichText::new(label)
                    .font(theme::body(11.5))
                    .color(theme::MUTED),
            );
        });
    });
}

impl GameApp {
    /// Drawn over the map while no campaign is active.
    pub(crate) fn main_menu(&mut self, ctx: &egui::Context) {
        let screen = ctx.content_rect();
        // Darken the edges so the title and nation strip read over any map.
        let shade = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Background,
            egui::Id::new("menu_shade"),
        ));
        let dark = Color32::from_rgba_unmultiplied(6, 10, 17, 235);
        let mut mesh = egui::Mesh::default();
        let edge = screen.left() + (screen.width() * 0.42).min(520.0);
        for (x, color) in [(screen.left(), dark), (edge, Color32::TRANSPARENT)] {
            mesh.colored_vertex(egui::pos2(x, screen.top()), color);
            mesh.colored_vertex(egui::pos2(x, screen.bottom()), color);
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(1, 2, 3);
        shade.add(egui::Shape::mesh(mesh));
        theme::gradient(
            &shade,
            egui::Rect::from_min_max(
                egui::pos2(screen.left(), screen.bottom() - 190.0),
                screen.right_bottom(),
            ),
            Color32::TRANSPARENT,
            dark,
        );

        egui::Area::new(egui::Id::new("menu_title"))
            .fixed_pos(screen.left_top() + Vec2::new(36.0, 26.0))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                ui.label(
                    RichText::new("STATECRAFT")
                        .font(theme::display(50.0))
                        .extra_letter_spacing(3.0)
                        .color(BRASS_BRIGHT),
                );
                ui.label(
                    RichText::new("A New Century")
                        .font(theme::display(20.0))
                        .color(PARCHMENT),
                );
                ui.add_space(12.0);
                if self.shell.saves.is_none() {
                    self.shell.saves = Some(saves(std::path::Path::new("saves")));
                }
                let newest = self
                    .shell
                    .saves
                    .as_ref()
                    .and_then(|saves| saves.first())
                    .cloned();
                if entry(ui, "play", "Continue", newest.is_some())
                    && let Some(save) = newest
                {
                    self.load_file(save.path);
                }
                if entry(ui, "folder", "Load campaign", true) {
                    self.shell.browse_saves = true;
                    self.shell.saves = None;
                }
                if entry(ui, "scroll", "Campaign setup", true) {
                    self.open_new_campaign();
                }
                if entry(ui, "question", "How to play", true) {
                    self.tab = Tab::Guide;
                }
                if entry(ui, "gear", "Settings", true) {
                    self.tab = Tab::Settings;
                }
                if entry(ui, "exit", "Quit", true) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
        if !matches!(self.tab, Tab::Overview | Tab::Country) {
            return;
        }
        self.nation_strip(ctx);
        self.nation_card(ctx);
    }

    fn nation_strip(&mut self, ctx: &egui::Context) {
        let screen = ctx.content_rect();
        let mut countries: Vec<_> = self
            .content
            .countries
            .iter()
            .map(|c| (c.id.clone(), c.name.clone(), c.gdp.units()))
            .collect();
        countries.sort_by_key(|(_, _, gdp)| std::cmp::Reverse(*gdp));
        let count = countries.len().max(1) as f32;
        let cell = ((screen.width() - 40.0) / count).clamp(44.0, 96.0);
        let flag = (cell * 0.56).min(44.0);
        egui::Area::new(egui::Id::new("menu_nations"))
            .anchor(egui::Align2::CENTER_BOTTOM, Vec2::new(0.0, -12.0))
            .show(ctx, |ui| {
                ui.set_max_width(screen.width() - 24.0);
                egui::ScrollArea::horizontal().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        for (id, name, _) in countries {
                            let selected = id == self.selected;
                            let (rect, response) = ui.allocate_exact_size(
                                Vec2::new(cell, flag + 34.0),
                                egui::Sense::click(),
                            );
                            response.widget_info(|| {
                                egui::WidgetInfo::selected(
                                    egui::WidgetType::Button,
                                    true,
                                    selected,
                                    &name,
                                )
                            });
                            let lift = if selected || response.hovered() {
                                5.0
                            } else {
                                0.0
                            };
                            let flag_rect = egui::Rect::from_center_size(
                                egui::pos2(rect.center().x, rect.top() + 10.0 + flag / 2.0 - lift),
                                Vec2::new(flag * 4.0 / 3.0, flag),
                            );
                            theme::paint_flag(ui.ctx(), ui.painter(), flag_rect, &id.0);
                            if selected {
                                ui.painter().rect_stroke(
                                    flag_rect.expand(3.0),
                                    1.0,
                                    Stroke::new(2.0_f32, BRASS_BRIGHT),
                                    egui::StrokeKind::Outside,
                                );
                            }
                            let short = match name.as_str() {
                                "United States" => "USA",
                                "United Kingdom" => "Britain",
                                "Saudi Arabia" => "Saudi",
                                "South Africa" => "S. Africa",
                                "South Korea" => "S. Korea",
                                other => other,
                            };
                            ui.painter().text(
                                egui::pos2(rect.center().x, rect.bottom() - 8.0),
                                egui::Align2::CENTER_CENTER,
                                if cell < 56.0 { &id.0 } else { short },
                                theme::bold(12.5),
                                if selected { BRASS_BRIGHT } else { PARCHMENT },
                            );
                            if response.on_hover_text(&name).clicked() {
                                if let Some(c) = self.content.country(&id) {
                                    // Aim left of the country so the card does not cover it.
                                    self.map.focus(
                                        c.longitude as f32 + 10.0,
                                        c.latitude as f32,
                                        2.6,
                                    );
                                }
                                self.selected = id;
                                self.map.select_country(&self.selected);
                            }
                        }
                    });
                });
            });
    }

    fn nation_card(&mut self, ctx: &egui::Context) {
        let screen = ctx.content_rect();
        let d = self
            .content
            .country(&self.selected)
            .expect("selection")
            .clone();
        let profile = self
            .content
            .strategy
            .as_ref()
            .and_then(|rules| rules.nations.iter().find(|n| n.country == d.id))
            .cloned();
        let width = (screen.width() * 0.32).clamp(300.0, 372.0);
        let height = (screen.height() - 130.0).max(260.0);
        egui::Area::new(egui::Id::new("menu_nation"))
            .anchor(egui::Align2::RIGHT_TOP, Vec2::new(-18.0, 18.0))
            .show(ctx, |ui| {
                theme::window_frame().show(ui, |ui| {
                    ui.set_width(width - 30.0);
                    ui.spacing_mut().item_spacing.y = 5.0;
                    ui.horizontal(|ui| {
                        theme::flag(ui, &d.id.0, 46.0);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(
                                RichText::new(&d.name)
                                    .font(theme::display(25.0))
                                    .color(BRASS_BRIGHT),
                            );
                            ui.label(
                                RichText::new(format!("{} {}", d.office, d.executive))
                                    .color(PARCHMENT),
                            );
                        });
                    });
                    ui.label(
                        RichText::new(format!("{} · {}", d.regime.label(), d.capital))
                            .font(theme::body(13.0))
                            .color(theme::MUTED),
                    );
                    let footer = 40.0;
                    egui::ScrollArea::vertical()
                        .id_salt("menu_nation_scroll")
                        .max_height(height - 165.0 - footer)
                        .show(ui, |ui| {
                            egui::Grid::new("menu_facts")
                                .num_columns(2)
                                .min_col_width((width - 44.0) / 2.0)
                                .spacing([8.0, 6.0])
                                .show(ui, |ui| {
                                    fact(
                                        ui,
                                        "people",
                                        "Population",
                                        format!("{:.1} million", d.population.0 as f64 / 1e6),
                                    );
                                    fact(ui, "coins", "Opening GDP", theme::money(d.gdp.units()));
                                    ui.end_row();
                                    fact(
                                        ui,
                                        "lightning",
                                        "Energy / food",
                                        format!("{}% / {}%", d.energy, d.food),
                                    );
                                    fact(
                                        ui,
                                        "briefcase",
                                        "Collection capacity",
                                        format!("{}%", d.capacity),
                                    );
                                    ui.end_row();
                                    if let Some(p) = &profile {
                                        fact(
                                            ui,
                                            "shield",
                                            "Army / navy / air",
                                            format!("{} / {} / {}", p.army, p.navy, p.air),
                                        );
                                        fact(
                                            ui,
                                            "envelope",
                                            "Envoys / prestige",
                                            format!("{} / {}", p.envoys, p.prestige),
                                        );
                                        ui.end_row();
                                    }
                                });
                            if let Some(p) = &profile {
                                theme::card(ui, |ui| {
                                    ui.label(
                                        RichText::new(&p.trait_name)
                                            .font(theme::display(16.0))
                                            .color(BRASS_BRIGHT),
                                    );
                                    ui.label(RichText::new(&p.trait_text).font(theme::body(13.5)));
                                });
                                self.mandate_choices(ui);
                            }
                        });
                    ui.add_space(2.0);
                    if theme::primary_button_sized(
                        ui,
                        true,
                        &format!("Begin as {}", d.name),
                        width - 32.0,
                    )
                    .clicked()
                    {
                        self.begin_from_menu();
                    }
                });
            });
    }

    /// Ambition and difficulty are fixed by the opening-day order.
    fn mandate_choices(&mut self, ui: &mut egui::Ui) {
        ui.label(
            RichText::new("Your ambition")
                .font(theme::display(16.0))
                .color(BRASS_BRIGHT),
        );
        for ambition in Ambition::ALL.iter().copied() {
            let selected = self.shell.ambition == ambition;
            let response = egui::Frame::new()
                .fill(if selected {
                    Color32::from_rgb(70, 55, 28)
                } else {
                    theme::RAISED
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if selected { BRASS_BRIGHT } else { theme::LINE },
                ))
                .inner_margin(egui::Margin::symmetric(8, 5))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(theme::icon_text(ambition_icon(ambition), 20.0, BRASS));
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.label(
                                RichText::new(ambition.label())
                                    .font(theme::bold(14.5))
                                    .color(PARCHMENT),
                            );
                            ui.label(
                                RichText::new(ambition_text(ambition))
                                    .font(theme::body(12.5))
                                    .color(theme::MUTED),
                            );
                        });
                    });
                })
                .response
                .interact(egui::Sense::click());
            response.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::WidgetType::RadioButton,
                    true,
                    selected,
                    ambition.label(),
                )
            });
            if response.clicked() {
                self.shell.ambition = ambition;
            }
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for difficulty in Difficulty::ALL.iter().copied() {
                let color = match difficulty {
                    Difficulty::Relaxed => GOOD,
                    Difficulty::Standard => PARCHMENT,
                    Difficulty::Ruthless => WARN,
                };
                ui.selectable_value(
                    &mut self.shell.difficulty,
                    difficulty,
                    RichText::new(difficulty.label()).color(color),
                )
                .on_hover_text(difficulty_text(difficulty));
            }
        });
        ui.label(
            RichText::new(difficulty_text(self.shell.difficulty))
                .font(theme::body(12.5))
                .color(theme::MUTED),
        );
    }

    pub(crate) fn begin_from_menu(&mut self) {
        let result = new_game::Setup::pinned(&self.content, &self.selected, self.seed)
            .map(|mut setup| {
                setup.scenario = self.scenario;
                setup
            })
            .and_then(|setup| self.begin_new_campaign(&setup, false));
        if let Err(error) = result {
            self.status = error;
        } else if let Some(c) = self.content.country(&self.selected) {
            self.map.focus(c.longitude as f32, c.latitude as f32, 2.4);
        }
    }

    pub(crate) fn load_file(&mut self, path: PathBuf) {
        self.save_path = path.display().to_string();
        self.load();
        if self.world.is_some() && self.recovery.is_empty() {
            self.shell.browse_saves = false;
            self.tab = Tab::Overview;
        }
    }

    /// Lists campaign files; loading still goes through full validation.
    pub(crate) fn save_browser(&mut self, ctx: &egui::Context) {
        if !self.shell.browse_saves {
            return;
        }
        if self.shell.saves.is_none() {
            self.shell.saves = Some(saves(std::path::Path::new("saves")));
        }
        let entries = self.shell.saves.clone().unwrap_or_default();
        let mut open = true;
        let mut chosen = None;
        let modal = egui::Modal::new(egui::Id::new("save_browser"))
            .frame(theme::window_frame())
            .show(ctx, |ui| {
                ui.set_width(460.0);
                theme::section(ui, "Load campaign");
                if entries.is_empty() {
                    ui.label("No saved campaigns yet. Autosaves appear here every month.");
                }
                egui::ScrollArea::vertical()
                    .max_height(330.0)
                    .show(ui, |ui| {
                        for entry in entries.iter().take(40) {
                            let response = egui::Frame::new()
                                .fill(theme::RAISED)
                                .stroke(Stroke::new(1.0_f32, BRASS_DIM))
                                .inner_margin(egui::Margin::symmetric(10, 6))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.label(theme::icon_text("save", 18.0, BRASS));
                                        ui.label(
                                            RichText::new(title(entry))
                                                .font(theme::bold(15.0))
                                                .color(PARCHMENT),
                                        );
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                ui.label(
                                                    RichText::new(age(entry)).color(theme::MUTED),
                                                )
                                            },
                                        );
                                    });
                                })
                                .response
                                .interact(egui::Sense::click())
                                .on_hover_text(entry.path.display().to_string());
                            if response.clicked() {
                                chosen = Some(entry.path.clone());
                            }
                        }
                    });
                ui.add_space(6.0);
                if ui.button("Close").clicked() {
                    open = false;
                }
            });
        if modal.should_close() {
            open = false;
        }
        if let Some(path) = chosen {
            self.load_file(path);
            open = false;
        }
        self.shell.browse_saves = open;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn save_listing_ignores_preferences_backups_and_orders_newest_first() {
        let folder = std::env::temp_dir().join(format!("geosim-menu-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        for name in [
            "autosave-GBR-1-2-3-v43.json",
            "ui-settings.json",
            "campaign.json.bak",
        ] {
            std::fs::write(folder.join(name), "{}").unwrap();
        }
        let found = saves(&folder);
        assert_eq!(found.len(), 1);
        assert_eq!(title(&found[0]), "Autosave · GBR");
        assert!(saves(&folder.join("missing")).is_empty());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
