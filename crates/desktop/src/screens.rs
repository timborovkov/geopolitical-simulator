//! Ministry screens: country, policies, society, treasury, government, chronicle, guide.
use super::*;
pub(crate) mod kit;
use kit::*;
use theme::{BAD, BRASS, BRASS_BRIGHT, GOOD, INFO, PARCHMENT, WARN};

/// Where a piece of advice takes the player.
enum Go {
    Tab(Tab),
    Draft(&'static str, i32),
}
struct Brief {
    color: Color32,
    icon: &'static str,
    title: String,
    text: String,
    actions: Vec<(&'static str, Go)>,
}

/// Receipts and every payment due on the last settled day.
fn last_day_flows(c: &Country) -> (i64, i64) {
    let local: i64 = c.subnational.as_ref().map_or(0, |state| {
        state
            .regions
            .iter()
            .filter_map(|region| region.last.as_ref())
            .map(|last| last.tax_receipts.0 - last.paid_base.0 - last.paid_supplement.0)
            .sum()
    });
    (
        c.report.revenue.0,
        c.report.spending.0 + c.report.interest.0 + c.report.unpaid.0 + local,
    )
}
/// Ledger reasons name the exact counterparty; the daily summary groups them.
fn flow_name(d: &CountryDefinition, reason: &str) -> String {
    if let Some((who, what)) = reason.split_once(": ") {
        if d.households.iter().any(|h| h.id.0 == who) {
            return what.split(" on ").next().unwrap_or(what).to_owned();
        }
        return who.to_owned();
    }
    reason.to_owned()
}
fn in_days(world: &World, day: CampaignDay) -> String {
    match day.units().saturating_sub(world.day.units()) {
        0 => "today".into(),
        1 => "tomorrow".into(),
        days => format!("in {days} days"),
    }
}
fn needs_color(value: i32) -> Color32 {
    theme::grade(value, 80, 90)
}

/// A ledger reason short enough for one line of the treasury.
fn bill(reason: &str) -> &str {
    match reason {
        "Public service household wages/procurement" => "Public service wages",
        "Tribute, sanctions and programme costs" => "Tribute and programmes",
        "Departmental purchases abroad from idle cash" => "Departments spend idle cash",
        "Regional public-service purchases" => "Regional purchases",
        other => other,
    }
}
impl GameApp {
    pub(crate) fn overview(&mut self, ui: &mut egui::Ui) {
        let d = self
            .content
            .country(&self.selected)
            .expect("selection")
            .clone();
        if self.world.is_none() {
            self.opening_dossier(ui, &d);
            if self.selected == d.id {
                self.sources_and_notes(ui, &d);
            }
            return;
        }
        if self.foreign_report(ui) {
            self.sources_and_notes(ui, &d);
            return;
        }
        self.country_header(ui, &d);
        let world = self.world.as_ref().expect("world");
        let c = world.player_country();
        let opening = world.day == self.content.start_day().expect("validated bookmark");
        let balance = world.average_daily_balance(&self.content);
        let debt = c.debt.0 * 100 / d.gdp.units();
        cells(ui, 6, 172.0, |ui, index| {
            match index {
            0 => figure(
                ui,
                "coins",
                &theme::money(c.available_cash().0),
                "Cash to spend",
                if c.arrears.0 > 0 { BAD } else { PARCHMENT },
            )
            .on_hover_text(format!(
                "{} is free for new decisions. The treasury holds {} in all; the rest is already reserved or belongs to local government.",
                exact(c.available_cash().0),
                exact(c.accounts.treasury.0)
            )),
            1 => figure(
                ui,
                if balance < 0 { "trend_down" } else { "trend_up" },
                &if opening { "—".into() } else { signed_money(balance) },
                "Daily balance",
                if opening { MUTED } else if balance < 0 { BAD } else { GOOD },
            )
            .on_hover_text("Average over the last month, without one-off costs."),
            2 => figure(
                ui,
                "smiley",
                &format!("{}%", c.approval),
                "Approval",
                theme::grade(c.approval, 40, 50),
            ),
            3 => figure(
                ui,
                "bank",
                &format!("{debt}%"),
                "Debt / GDP",
                theme::grade(-i32::try_from(debt).unwrap_or(i32::MAX), -110, -80),
            )
            .on_hover_text(format!("{} owed against opening GDP.", exact(c.debt.0))),
            index => {
                let (icon, value, caption) = if index == 4 {
                    ("lightning", c.report.energy_coverage, "Energy needs met")
                } else {
                    ("grains", c.report.food_coverage, "Food needs met")
                };
                figure(
                    ui,
                    icon,
                    &if opening { "—".into() } else { format!("{value}%") },
                    caption,
                    if opening { MUTED } else { needs_color(value) },
                )
            }
        }
        });
        self.situation(ui);

        let world = self.world.as_ref().expect("world");
        let c = world.player_country();
        heading(ui, "Public approval");
        let history: Vec<_> = c
            .history
            .iter()
            .map(|o| (o.day.units(), o.approval))
            .collect();
        score_trend(ui, &history, 50, INFO);
        ui.label(
            RichText::new(
                "Monthly polls. The dashed line is the 50% your five-year review asks for.",
            )
            .font(theme::body(12.5))
            .color(MUTED),
        );
        let mut open = None;
        if !c.projects.is_empty() {
            heading(ui, "Under way");
            for project in c.projects.iter().take(4) {
                project_progress(ui, &self.content, world, project);
            }
            if ui.button("See all programmes").clicked() {
                open = Some(Tab::Policies);
            }
        }
        if let Some(event) = world
            .events
            .iter()
            .rev()
            .find(|e| e.country == world.player && e.important)
        {
            heading(ui, "Latest news");
            theme::card(ui, |ui| {
                ui.label(
                    RichText::new(theme::long_date(event.day))
                        .font(theme::body(12.5))
                        .color(MUTED),
                );
                ui.line(event_text(&event.text));
                if ui.button("Read the chronicle").clicked() {
                    open = Some(Tab::Chronicle);
                }
            });
        }
        if let Some(tab) = open {
            self.tab = tab;
        }
        ui.add_space(6.0);
        self.sources_and_notes(ui, &d);
    }

    /// Flag, name and leader. Only the player's own government or a new campaign.
    fn country_header(&self, ui: &mut egui::Ui, d: &CountryDefinition) {
        let report = self
            .world
            .as_ref()
            .and_then(|world| world.public_report(&self.content, &d.id).ok());
        let leader = report
            .as_ref()
            .map_or(d.executive.as_str(), |r| r.executive.as_str());
        let office = report
            .as_ref()
            .map_or(d.office.as_str(), |r| r.government_title.as_str());
        let regime = report.as_ref().map_or(&d.regime, |r| &r.regime);
        // Generated governments carry their office in the name already.
        let leader = if ["Cabinet of ", "Leadership of ", "Transitional rule of "]
            .iter()
            .any(|p| leader.starts_with(p))
        {
            leader.to_owned()
        } else {
            format!("{office} {leader}")
        };
        theme::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                theme::flag(ui, &d.id.0, 60.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(
                        RichText::new(&d.name)
                            .font(theme::display(28.0))
                            .color(BRASS_BRIGHT),
                    );
                    ui.label(
                        RichText::new(leader)
                            .font(theme::bold(15.0))
                            .color(PARCHMENT),
                    );
                    ui.label(
                        RichText::new(format!("{} · {}", regime.label(), d.capital)).color(MUTED),
                    );
                });
            });
        });
    }

    fn opening_dossier(&mut self, ui: &mut egui::Ui, d: &CountryDefinition) {
        self.country_header(ui, d);
        cells(ui, 4, 172.0, |ui, index| {
            let (icon, label, value) = match index {
                0 => ("people", "Population", people(d.population.0)),
                1 if output_is_estimated(&d.id.0) => (
                    "coins",
                    "Opening GDP, estimated",
                    theme::money(d.gdp.units()),
                ),
                1 => ("coins", "Opening GDP", theme::money(d.gdp.units())),
                2 => (
                    "lightning",
                    "Energy / food",
                    format!("{}% / {}%", d.energy, d.food),
                ),
                _ => ("bank", "Tax administration", format!("{}%", d.capacity)),
            };
            figure(ui, icon, &value, label, PARCHMENT);
        });
        heading(ui, "Your first mandate");
        ui.line(format!(
            "By {}, meet food and energy needs at 90%, hold approval at 50%, clear unpaid bills and keep debt below opening GDP{}. You play on as the country through every election and change of leader.",
            theme::long_date(self.content.review_day().expect("validated bookmark")),
            if self
                .content
                .finance
                .as_ref()
                .is_some_and(|rules| rules.maturity_days.is_some())
            {
                ", with no overdue loans"
            } else {
                ""
            }
        ));
        ui.fine(format!(
            "{} Every kind of government has to build and pay for its policies.",
            decision_rules(&d.government)
        ));
        egui::ComboBox::from_label("Scenario")
            .selected_text(match self.scenario {
                Scenario::Sandbox => "Sandbox",
                Scenario::FiscalSupplyCrisis => "Fiscal and supply crisis",
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.scenario, Scenario::Sandbox, "Sandbox");
                ui.selectable_value(
                    &mut self.scenario,
                    Scenario::FiscalSupplyCrisis,
                    "Fiscal and supply crisis (authored)",
                );
            });
        if self.scenario == Scenario::FiscalSupplyCrisis {
            callout(
                ui,
                WARN,
                "You start in trouble: food and energy at 40%, tax 10%, services 18%, welfare 12%, administration 60% and approval 20%. These figures are invented for the scenario.",
            );
        }
        ui.horizontal(|ui| {
            ui.label("World seed");
            ui.add(egui::DragValue::new(&mut self.seed));
        });
        if theme::primary_button(ui, true, &with_articles(&format!("Begin as {} >", d.name)))
            .clicked()
        {
            match World::new_scenario(&self.content, d.id.clone(), self.seed, self.scenario) {
                Ok(w) => {
                    self.world = Some(w);
                    self.money = (d.gdp.units() / 100).max(1);
                    self.status =
                        "Your mandate has begun. Advance a day for the first report.".into();
                }
                Err(e) => self.status = e,
            }
        }
        self.map.show(
            ui,
            &self.content,
            self.world.as_ref(),
            &mut self.selected,
            (ui.available_height() * 0.48).clamp(200.0, 420.0),
        );
    }

    /// Provenance and reference records, out of the way at the foot of a page.
    fn sources_and_notes(&self, ui: &mut egui::Ui, d: &CountryDefinition) {
        Drawer::new("Sources & notes").icon("book").show(ui, |ui| {
            ui.lead("Opening data & provenance");
            let facts: Vec<_> = self
                .content
                .facts
                .iter()
                .filter(|f| f.country == d.id)
                .collect();
            for (field, value) in [
                ("population", d.population.0 as i64),
                ("gdp", d.gdp.units()),
            ] {
                if !facts.iter().any(|fact| fact.field == field) {
                    ui.line(format!("{field}: {value} · set by the scenario; no recorded source."));
                }
            }
            for fact in facts {
                ui.line(format!(
                    "{}: {} {} ({} observation; source {}). Applied {}. {}",
                    fact.field,
                    fact.original_value,
                    fact.original_units,
                    fact.observation_period,
                    fact.source,
                    fact.applied_value,
                    fact.transformation
                ));
                ui.fine(format!(
                    "Pinned mirror revision {}. Not independently checked against the primary source.",
                    fact.source_version
                ));
            }
            ui.fine("Debt, capacities, household profiles, seats, preferences and political rules are scenario estimates. History after the start date is yours to make.");
            sovereignty::show(ui, &self.content, &self.selected);
            let offices = self.content.bookmark_offices(&self.selected);
            if !offices.is_empty() {
                Drawer::new(format!("Reference offices at {}", self.content.start)).show(ui, |ui| {
                    ui.line("Who held office on the start date. The campaign decides who comes next.");
                    ui.fine(if self.content.strategy.is_some() {
                        format!("Primary currency: {}. Accounts are kept in one shared credit; the exchange rate is on the Public finance page.", d.currency)
                    } else {
                        format!("Primary currency: {}. The game counts money in one shared credit and does not model exchange rates.", d.currency)
                    });
                    for office in &offices {
                        ui.lead(format!("{} · {}: {}", office.role.label(), office.title, office.holder));
                        if let Some(term) = &office.term {
                            ui.fine(format!(
                                "Reference from {} until {} (end excluded) · {:?} · source {}@{}",
                                term.validity.valid_from,
                                term.validity
                                    .valid_to
                                    .map_or_else(|| "open-ended".into(), |date| date.to_string()),
                                term.quality,
                                term.source,
                                term.source_version
                            ));
                        } else {
                            ui.fine("No record of who held this office; that is unknown, not vacant.");
                        }
                    }
                });
            }
        });
    }

    pub(crate) fn situation(&mut self, ui: &mut egui::Ui) {
        let Some(world) = &self.world else {
            return;
        };
        if self.selected != world.player {
            return;
        }
        heading(ui, "What needs your attention");
        if world.day == self.content.start_day().expect("validated bookmark") {
            if advice(
                ui,
                INFO,
                "clock",
                "Take office",
                "Advance one day to see real tax receipts, bills and supplies. Everything before that is an estimate.",
                &["Advance one day"],
            )
            .is_some()
            {
                self.speed = 0;
                self.start_advance(DaySpan::new(1), true);
            }
            return;
        }
        let briefs = self.briefs();
        let world = self.world.as_ref().expect("world");
        let c = world.player_country();
        let balance = world.average_daily_balance(&self.content);
        ui.label(
            RichText::new(diagnosis(c, balance, &briefs))
                .font(theme::bold(15.5))
                .color(PARCHMENT),
        );
        let mut go = None;
        for (index, brief) in briefs.iter().enumerate() {
            ui.push_id(("brief", index), |ui| {
                let labels: Vec<_> = brief.actions.iter().map(|(label, _)| *label).collect();
                if let Some(action) = advice(
                    ui,
                    brief.color,
                    brief.icon,
                    &brief.title,
                    &brief.text,
                    &labels,
                ) {
                    go = Some((index, action));
                }
            });
        }
        if let Some((brief, action)) = go {
            match &briefs[brief].actions[action].1 {
                Go::Tab(tab) => self.tab = *tab,
                Go::Draft(policy, value) => {
                    self.policy = (*policy).into();
                    self.value = *value;
                    self.tab = Tab::Policies;
                }
            }
        }
    }

    /// Current pressures, most urgent first.
    fn briefs(&self) -> Vec<Brief> {
        let world = self.world.as_ref().expect("world");
        let c = world.player_country();
        let mut out = Vec::new();
        let rules = world
            .governing_rules(&self.content, &world.player)
            .expect("government");
        let backing = if rules.route == DecisionRoute::Legislature {
            c.legislative_support
        } else {
            c.elite_support
        };
        let available = c.available_cash().0;
        let gap = -world.average_daily_balance(&self.content);
        if c.arrears.0 > 0 {
            out.push(Brief {
                color: BAD,
                icon: "warning",
                title: format!("{} in unpaid bills", theme::money(c.arrears.0)),
                text: "Wages, benefits or interest went unpaid. Borrow or cut spending before services suffer.".into(),
                actions: vec![("Open the treasury", Go::Tab(Tab::Treasury))],
            });
        }
        if backing < rules.threshold || c.council_support < rules.council_threshold {
            out.push(Brief {
                color: BAD,
                icon: "gavel",
                title: "You cannot pass new policy".into(),
                text: format!(
                    "Backing is {backing}; you need {}. Win support before you plan anything else.",
                    rules.threshold
                ),
                actions: vec![
                    ("Draft governing support talks", Go::Draft("coalition", 1)),
                    ("See who backs you", Go::Tab(Tab::Politics)),
                ],
            });
        }
        let strategic = world.strategy.is_some();
        if let Some(financing) = &c.financing {
            let due = financing.principal_due_through(world.day).0;
            let upcoming = financing
                .principal_due_through(CampaignDay::new(world.day.units().saturating_add(30)))
                .0
                - due;
            if due > 0 || upcoming > 0 {
                out.push(Brief {
                    color: if due > 0 { BAD } else { WARN },
                    icon: "calendar",
                    title: if due > 0 {
                        format!("{} of debt is overdue", theme::money(due))
                    } else {
                        format!("{} of debt falls due this month", theme::money(upcoming))
                    },
                    text: if strategic {
                        "The debt office swaps old bonds for new ones as long as lenders agree. The rest comes out of your cash."
                    } else {
                        "Loans are repaid from free cash when they mature. Nobody refinances them for you."
                    }
                    .into(),
                    actions: vec![(
                        "Review principal repayment calendar",
                        Go::Tab(if strategic { Tab::Finance } else { Tab::Treasury }),
                    )],
                });
            }
        }
        for (coverage, icon, title, text, draft) in [
            (
                c.report.energy_coverage,
                "lightning",
                "Energy shortage",
                "Factories slow down without power. New capacity takes months; imports only cover part of the gap.",
                ("Draft energy capacity", Go::Draft("energy", 1)),
            ),
            (
                c.report.food_coverage,
                "grains",
                "Food shortage",
                "Either there is too little food or some households cannot afford it. Check which before you spend.",
                ("Draft food resilience", Go::Draft("agriculture", 1)),
            ),
        ] {
            if coverage < 90 {
                let mut actions = vec![draft];
                if icon == "grains" {
                    actions.push(("Inspect household needs", Go::Tab(Tab::Society)));
                }
                out.push(Brief {
                    color: needs_color(coverage),
                    icon,
                    title: format!("{title}: {coverage}% of needs met"),
                    text: text.into(),
                    actions,
                });
            }
        }
        if gap > 0 {
            out.push(Brief {
                color: if available / gap < 60 { BAD } else { WARN },
                icon: "trend_down",
                title: format!("Spending {} a day more than you raise", theme::money(gap)),
                text: format!(
                    "At this rate your cash lasts about {} days. Raise revenue, cut spending or borrow.",
                    count(available / gap)
                ),
                actions: vec![
                    (
                        "Compare income tax",
                        Go::Draft("income_tax", (c.tax + 3).min(45)),
                    ),
                    (
                        "Review financing",
                        Go::Tab(if strategic { Tab::Finance } else { Tab::Treasury }),
                    ),
                ],
            });
        }
        if c.approval < 40 {
            out.push(Brief {
                color: BAD,
                icon: "sad",
                title: format!("Only {}% approve of you", c.approval),
                text: "Unpopular governments lose backing month by month. See which households are struggling.".into(),
                actions: vec![("Inspect household needs", Go::Tab(Tab::Society))],
            });
        }
        if let Some(request) = c
            .constitution
            .as_ref()
            .and_then(|state| state.pending.as_ref())
        {
            out.push(Brief {
                color: INFO,
                icon: "scroll",
                title: format!(
                    "{} constitution decided {}",
                    if request.contested {
                        "Contested"
                    } else {
                        "New"
                    },
                    in_days(world, request.decision_day)
                ),
                text: format!(
                    "{} is on the table, with {} set aside. It can still be refused.",
                    request.target.label(),
                    theme::money(request.reserved.0)
                ),
                actions: vec![("Review constitutional decision", Go::Tab(Tab::Politics))],
            });
        }
        if let Some(request) = c
            .financing
            .as_ref()
            .and_then(|state| state.pending.as_ref())
        {
            out.push(Brief {
                color: INFO,
                icon: "bank",
                title: format!(
                    "{} loan decided {}",
                    theme::money(request.amount.0),
                    in_days(world, request.decision_day)
                ),
                text: "You cannot spend this money until the loan is approved and paid out.".into(),
                actions: vec![("Review borrowing decision", Go::Tab(Tab::Treasury))],
            });
        }
        if out.is_empty() {
            out.push(Brief {
                color: GOOD,
                icon: "check",
                title: "The country is stable".into(),
                text: "Needs are met and the books balance. A good time to invest, or to pay down debt before the next shock.".into(),
                actions: vec![
                    ("Browse policies", Go::Tab(Tab::Policies)),
                    (
                        "Review debt",
                        Go::Tab(if strategic { Tab::Finance } else { Tab::Treasury }),
                    ),
                ],
            });
        }
        out
    }

    pub(crate) fn foreign_report(&self, ui: &mut egui::Ui) -> bool {
        let Some(w) = &self.world else {
            return false;
        };
        if self.selected == w.player {
            return false;
        }
        let report = w
            .public_report(&self.content, &self.selected)
            .expect("selected country");
        page(
            ui,
            "newspaper",
            &format!("{} · published country report", report.name),
            "",
        );
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            theme::flag(ui, &self.selected.0, 46.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(format!("{} {}", report.government_title, report.executive))
                        .font(theme::bold(16.0))
                        .color(PARCHMENT),
                );
                ui.label(RichText::new(decision_rules(&report.government)).color(MUTED));
            });
        });
        let latest = report.latest.as_ref();
        cells(ui, 6, 172.0, |ui, index| {
            let unknown = || "Unknown".to_owned();
            let (icon, value, caption, color) = match index {
                0 => (
                    "people",
                    people(report.population.0),
                    "Population",
                    PARCHMENT,
                ),
                1 => (
                    "coins",
                    theme::money(report.opening_gdp.0),
                    "Opening GDP",
                    PARCHMENT,
                ),
                2 => (
                    "smiley",
                    latest.map_or_else(unknown, |o| format!("{}%", o.approval)),
                    "Approval",
                    latest.map_or(MUTED, |o| theme::grade(o.approval, 40, 50)),
                ),
                3 => (
                    "house",
                    latest.map_or_else(unknown, |o| format!("{}%", o.needs)),
                    "Needs met",
                    latest.map_or(MUTED, |o| needs_color(o.needs)),
                ),
                4 => (
                    "bank",
                    latest.map_or_else(unknown, |o| theme::money(o.debt.0)),
                    "Public debt",
                    latest.map_or(MUTED, |_| PARCHMENT),
                ),
                _ => (
                    "factory",
                    latest.map_or_else(unknown, |o| theme::money(o.daily_output.0)),
                    "Daily output",
                    latest.map_or(MUTED, |_| PARCHMENT),
                ),
            };
            figure(ui, icon, &value, caption, color);
        });
        ui.fine(latest.map_or_else(
            || "No statistics published yet; the first release follows a monthly review. Unknown does not mean zero.".into(),
            |o| {
                format!(
                    "Published {}{}.",
                    theme::long_date(o.day),
                    match w.day.units() - o.day.units() {
                        0 => ", today".into(),
                        1 => ", yesterday".into(),
                        days => format!(", {days} days ago"),
                    }
                )
            },
        ));
        ui.fine("Their treasury, household finances, council talks and private decisions are hidden from your government.");
        let definition = self.content.country(&self.selected).expect("country");
        heading(ui, "Legislature");
        self.chamber(ui, definition, &report.seats, &[], None);
        if let Some(authority) = &report.electoral_authority {
            fact(
                ui,
                "Next election",
                authority
                    .next_poll
                    .map_or_else(|| "none in the campaign calendar".into(), theme::long_date),
            );
            if let Some(poll) = &authority.last_poll {
                fact(ui, "Last election", theme::long_date(poll.day));
            }
        }
        if let Some(ministers) = &report.ministers {
            Drawer::new("Ministers").icon("briefcase").show(ui, |ui| {
                for minister in ministers {
                    entry(
                        ui,
                        &minister.title,
                        minister.holder.as_deref().unwrap_or("Civil service"),
                        PARCHMENT,
                    );
                }
            });
        }
        if let Some(plans) = &report.fiscal_plans
            && !plans.is_empty()
        {
            Drawer::new("Published budgets")
                .icon("coins")
                .default_open(true)
                .show(ui, |ui| {
                    for (index, p) in plans.iter().enumerate().rev() {
                        ui.lead(format!(
                            "Fiscal plan {} · approved {}",
                            p.year,
                            theme::long_date(p.enacted_day)
                        ));
                        ui.line(format!(
                            "Income tax {}% · services {}% GDP · welfare {}% GDP, starting {}.",
                            p.targets.income_tax,
                            p.targets.services,
                            p.targets.welfare,
                            theme::long_date(p.first_scheduled_delivery)
                        ));
                        fiscal_plans::published_delivery(
                            ui,
                            &self.content,
                            &report.country,
                            p,
                            index + 1 == plans.len(),
                        );
                    }
                });
        }
        if let Some(undertakings) = &report.undertakings {
            Drawer::new("Public promises")
                .icon("megaphone")
                .aside(
                    format!("Credibility {}", undertakings.credibility),
                    PARCHMENT,
                )
                .show(ui, |ui| {
                    if undertakings.records.is_empty() {
                        ui.line("No public promises on record.");
                    }
                    for r in &undertakings.records {
                        ui.line(format!(
                            "{} by {} · {}",
                            undertakings::goal_label(&self.content, &r.goal),
                            theme::long_date(r.deadline_day),
                            r.status.label()
                        ));
                    }
                });
        }
        if report.territorial.is_some() || report.regional_authorities.is_some() {
            Drawer::new("Regions").icon("map").show(ui, |ui| {
                if let Some(territory) = &report.territorial {
                    ui.lead(territory.form.label());
                    if let Some(change) = &territory.last_change {
                        ui.line(format!(
                            "Charter changed {}{}.",
                            theme::long_date(change.day),
                            if change.contested {
                                " by a contested route"
                            } else {
                                ""
                            }
                        ));
                    }
                    if let Some(claim) = &territory.last_requisition {
                        ui.line(format!(
                            "{} · {} seized from {}.",
                            theme::long_date(claim.day),
                            theme::money(claim.amount.0),
                            claim.region.0
                        ));
                    }
                }
                for authority in report.regional_authorities.iter().flatten() {
                    entry(
                        ui,
                        &format!(
                            "{} · {}",
                            authority.name,
                            subnational::tier(&authority.tier)
                        ),
                        format!(
                            "level {} · {}",
                            authority.service_level,
                            if authority.autonomous_services {
                                "autonomous"
                            } else {
                                "delegated"
                            }
                        ),
                        PARCHMENT,
                    );
                }
            });
        }
        Drawer::new("Population records")
            .icon("people")
            .show(ui, |ui| {
                demographics::show(ui, &self.content, w, &self.selected, Viewer::Observer);
                social_memberships::show_public(ui, &self.content, w, &self.selected);
                production::show_public(ui, &self.content, w, &self.selected);
            });
        true
    }

    pub(crate) fn policies(&mut self, ui: &mut egui::Ui) {
        if self.foreign_report(ui) {
            return;
        }
        let subtitle = self.world.as_ref().map_or_else(
            || "Begin a campaign to enact policy".into(),
            |w| {
                let c = w.player_country();
                format!(
                    "Now: income tax {}% · services {}% of GDP · welfare {}% of GDP",
                    c.tax, c.services, c.welfare
                )
            },
        );
        page(ui, "scroll", "Policies & implementation", &subtitle);
        if let Some(w) = &self.world {
            let c = w.player_country();
            let coming = w.still_to_come(&self.content);
            if !coming.is_empty() {
                heading(ui, "Still to be felt");
                theme::card(ui, |ui| {
                    for line in &coming {
                        ui.line(line);
                    }
                });
            }
            if !c.projects.is_empty() {
                heading(ui, "Under way");
                theme::card(ui, |ui| {
                    for project in &c.projects {
                        project_progress(ui, &self.content, w, project);
                    }
                });
            }
        }
        let ids: Vec<PolicyId> = self.content.policies.iter().map(|p| p.id.clone()).collect();
        let group = |id: &PolicyId| match id.as_str() {
            "income_tax" | "services" | "welfare" => 0,
            id if id.starts_with("industry_") || id.starts_with("retire_") => 2,
            _ => 1,
        };
        let shown_key = egui::Id::new("policy_card_shown");
        let shown = ui.data(|d| d.get_temp::<PolicyId>(shown_key));
        // A draft prepared on another screen has to be on screen when it opens.
        let moved = shown.as_ref().is_some_and(|id| id != &self.policy);
        ui.data_mut(|d| d.insert_temp(shown_key, self.policy.clone()));
        for (index, title) in ["Taxes & spending", "National programmes"]
            .into_iter()
            .enumerate()
        {
            heading(ui, title);
            for id in ids.iter().filter(|id| group(id) == index) {
                self.policy_card(ui, id, moved);
            }
        }
        let industry: Vec<_> = ids.iter().filter(|id| group(id) == 2).collect();
        if !industry.is_empty() {
            let inside = group(&self.policy) == 2;
            Drawer::new("State industry")
                .icon("factory")
                .aside(format!("{} programmes", industry.len()), MUTED)
                .open((inside && moved).then_some(true))
                .default_open(inside)
                .show(ui, |ui| {
                    ui.line("Build or retire publicly owned workshops. They supply construction packages and materials, and cost upkeep every day.");
                    for id in industry {
                        self.policy_card(ui, id, moved);
                    }
                });
        }

        if let Some(w) = &self.world
            && self.content.commitments.is_some()
        {
            if let Some(action) = self.commitment_panel.show(ui, &self.content, w) {
                self.issue(action);
            }
            if let Some(law) = self.commitment_panel.take_law_request() {
                self.inspect_required_law(law);
            }
        }
        if let Some(w) = &self.world
            && let Some(credibility) = w
                .player_country()
                .undertakings
                .as_ref()
                .map(|u| u.credibility)
        {
            let action = Drawer::new("Public promises")
                .icon("megaphone")
                .aside(
                    format!("Credibility {credibility}"),
                    theme::grade(credibility, 35, 50),
                )
                .show(ui, |ui| self.undertaking_panel.show(ui, &self.content, w))
                .body_returned
                .flatten();
            if let Some(action) = action {
                self.issue(action);
            }
        }
    }

    fn policy_card(&mut self, ui: &mut egui::Ui, id: &PolicyId, moved: bool) {
        let p = self.content.policy(id).expect("policy").clone();
        let selected = &self.policy == id;
        if selected {
            self.value = self.value.clamp(p.min, p.max);
        }
        let closed_key = egui::Id::new("policy_card_closed");
        if moved {
            ui.data_mut(|d| d.insert_temp(closed_key, false));
        }
        let closed = ui.data(|d| d.get_temp::<bool>(closed_key).unwrap_or(false));
        let open = selected && !closed;
        let gdp = self
            .content
            .country(&self.selected)
            .expect("country")
            .gdp
            .units();
        let cost = (gdp * p.cost_bps.units_i64() / 10000).max(1);
        let mut toggled = false;
        ui.push_id(("policy", &id.0), |ui| {
            let frame = egui::Frame::new()
                .fill(if open {
                    Color32::from_rgb(24, 31, 45)
                } else {
                    Color32::from_rgb(19, 25, 37)
                })
                .stroke(Stroke::new(1.0_f32, if open { BRASS } else { theme::LINE }))
                .corner_radius(theme::R)
                .inner_margin(egui::Margin::symmetric(10, 7));
            let shown = frame.show(ui, |ui| {
                ui.set_width(ui.available_width());
                let c = self.world.as_ref().map(World::player_country);
                let header = policy_header(
                    ui,
                    id.as_str(),
                    &policy_name(&self.content, id),
                    &level(id, c, if selected { Some(self.value) } else { None }),
                    &policy_effect(&p),
                    cost,
                    c.map(|c| c.available_cash().0),
                    p.days.units(),
                    open,
                );
                toggled = header.clicked();
                if open {
                    ui.add_space(4.0);
                    self.policy_detail(ui, &p);
                }
            });
            if selected && moved {
                shown.response.scroll_to_me(Some(egui::Align::Min));
            }
        });
        if toggled {
            if selected {
                ui.data_mut(|d| d.insert_temp(closed_key, !closed));
            } else {
                self.policy = id.clone();
                self.value = match (id.as_str(), &self.world) {
                    ("income_tax", Some(w)) => w.player_country().tax,
                    ("services", Some(w)) => w.player_country().services,
                    ("welfare", Some(w)) => w.player_country().welfare,
                    _ => p.min,
                }
                .clamp(p.min, p.max);
                ui.data_mut(|d| {
                    d.insert_temp(closed_key, false);
                    d.insert_temp(egui::Id::new("policy_card_shown"), id.clone());
                });
            }
        }
    }

    fn policy_detail(&mut self, ui: &mut egui::Ui, p: &PolicyDefinition) {
        if p.min != p.max {
            let unit = if self.policy == "income_tax" {
                "%"
            } else {
                "% GDP"
            };
            ui.horizontal(|ui| {
                ui.spacing_mut().slider_width = (ui.available_width() - 220.0).clamp(120.0, 420.0);
                ui.label("New level");
                ui.add(egui::Slider::new(&mut self.value, p.min..=p.max).suffix(unit));
            });
        }
        let Some(w) = &self.world else {
            ui.line("Begin a campaign to see what this would cost and who it affects.");
            return;
        };
        let c = w.player_country();
        if let Some(law) = legislation::requirements(ui, &self.content, w, &self.policy, self.value)
        {
            self.inspect_required_law(law);
            return;
        }
        let (mut enact, mut talks, mut treasury, mut prepare_funding) =
            (false, false, false, false);
        match w.preview(&self.content, &self.selected, &self.policy, self.value) {
            Ok(preview) => {
                technologies::show(ui, &self.content, w, &self.policy);
                cells(ui, 2, 230.0, |ui, column| {
                    if column == 0 {
                        entry(
                            ui,
                            "Total commitment cost",
                            theme::money(preview.cost.0),
                            PARCHMENT,
                        )
                        .on_hover_text(exact(preview.cost.0));
                        entry(
                            ui,
                            "Available national cash",
                            theme::money(c.available_cash().0),
                            GOOD,
                        )
                        .on_hover_text(exact(c.available_cash().0));
                    } else {
                        entry(
                            ui,
                            "In force after",
                            format!("{} days", preview.delay.units()),
                            PARCHMENT,
                        )
                        .on_hover_text(theme::long_date(CampaignDay::new(
                            w.day.units().saturating_add(preview.delay.units()),
                        )));
                        let change = preview.annual_budget_change.0;
                        entry(
                            ui,
                            "Yearly cost to the budget",
                            signed_money(change),
                            match change {
                                1.. => WARN,
                                0 => MUTED,
                                _ => GOOD,
                            },
                        )
                        .on_hover_text("Extra yearly spending after any new revenue. Negative means the budget improves.");
                    }
                });
                let plan = w.policy_timeline(&self.content, self.policy.as_str(), self.value);
                if !plan.is_empty() {
                    ui.lead("What it brings, and when");
                    for (when, what, good) in plan {
                        let tone = match good {
                            1.. => GOOD,
                            0 => PARCHMENT,
                            _ => BAD,
                        };
                        ui.label(
                            RichText::new(when.label())
                                .font(theme::body(12.0))
                                .color(MUTED),
                        );
                        ui.label(RichText::new(what).font(theme::body(14.0)).color(tone));
                    }
                    ui.add_space(4.0);
                }
                let consent = preview.consent_delay.units();
                if self.policy == "coalition" {
                    ui.line("You negotiate this yourself. Backing changes when the talks finish.");
                } else {
                    ui.line(plain_rules(&preview.route));
                }
                if theme::primary_button(
                    ui,
                    true,
                    if consent == 0 {
                        "Authorise and fund"
                    } else {
                        "Propose and reserve funds"
                    },
                )
                .clicked()
                {
                    enact = true;
                }
                let held = preview.cost.0 - preview.upfront_payment.0;
                if held > 0 {
                    ui.label(
                        RichText::new(format!(
                            "Pay {} now. {} stays locked until the decision in {consent} days.",
                            theme::money(preview.upfront_payment.0),
                            theme::money(held)
                        ))
                        .font(theme::body(13.0))
                        .color(MUTED),
                    )
                    .on_hover_text(format!(
                        "{} now, {} held. Locked money cannot pay for anything else.",
                        exact(preview.upfront_payment.0),
                        exact(held)
                    ));
                }
                if preview
                    .household_impacts
                    .iter()
                    .any(|i| i.daily_disposable_change.0 != 0)
                {
                    ui.add_space(4.0);
                    ui.lead("Household income, per day");
                    for impact in &preview.household_impacts {
                        let change = impact.daily_disposable_change.0;
                        entry(
                            ui,
                            &impact.group,
                            signed_money(change),
                            match change {
                                1.. => GOOD,
                                0 => MUTED,
                                _ => BAD,
                            },
                        )
                        .on_hover_text(exact(change));
                    }
                } else {
                    ui.label(
                        RichText::new("No direct change to household income.")
                            .font(theme::body(13.0))
                            .color(MUTED),
                    );
                }
                if let Ok(Some(plan)) = w.construction_material_plan(
                    &self.content,
                    Viewer::Government(w.player.clone()),
                    &self.selected,
                    &self.policy,
                ) {
                    production::material_hint(ui, &plan);
                }
                ui.fine(preview.explanation);
            }
            Err(e) => {
                technologies::show(ui, &self.content, w, &self.policy);
                if e == "The proposed level is already in force" {
                    ui.line("This is the level in force. Move the slider to plan a change.");
                } else {
                    callout(ui, WARN, format!("Cannot approve: {}", plain_rules(&e)));
                }
                let definition = self.content.country(&self.selected).expect("country");
                ui.horizontal_wrapped(|ui| {
                    if w.governing_rules(&self.content, &self.selected)
                        .expect("government")
                        .check(c, self.policy.as_str(), self.value)
                        .is_err()
                        && self.content.policy(&"coalition".into()).is_some()
                        && ui.button("Win more support").clicked()
                    {
                        talks = true;
                    }
                    if self.content.cash_management.is_some()
                        && w.policy_funding_plan(&self.content, &self.policy, self.value)
                            .is_ok_and(|plan| plan.shortfall.0 > 0)
                        && ui.button("Plan cash retention for this decision").clicked()
                    {
                        prepare_funding = true;
                    }
                    if (definition.gdp.units() * p.cost_bps.units_i64() / 10000).max(1)
                        > c.available_cash().0
                        && ui.button("Review treasury and financing").clicked()
                    {
                        treasury = true;
                    }
                });
            }
        }
        ui.fine(format!(
            "Affects: {}. {}",
            p.groups.to_lowercase(),
            p.description
        ));
        if self.policy == "income_tax" {
            income_taxes::show(ui, &self.content, w, Some(self.value));
        }
        if enact {
            self.issue(Action::Enact {
                policy: self.policy.clone(),
                value: self.value,
            });
        }
        if talks {
            self.draft_support_talks();
        }
        if treasury {
            self.tab = Tab::Treasury;
        }
        if prepare_funding {
            match self.cash_management.prepare(
                &self.content,
                self.world.as_ref().expect("world"),
                &self.policy,
                self.value,
            ) {
                Ok(()) => {
                    self.pause();
                    self.tab = Tab::Treasury;
                }
                Err(reason) => self.status = reason,
            }
        }
    }
    fn draft_support_talks(&mut self) {
        self.policy = "coalition".into();
        self.value = self
            .content
            .policy(&"coalition".into())
            .expect("coalition policy")
            .min;
        self.tab = Tab::Policies;
    }

    pub(crate) fn society(&mut self, ui: &mut egui::Ui) {
        if self.foreign_report(ui) {
            return;
        }
        let d = self.content.country(&self.selected).expect("country");
        let Some(w) = &self.world else {
            page(ui, "people", "Society", &d.name);
            ui.line("Begin a campaign to see how households live.");
            return;
        };
        let c = w.player_country();
        let opening = w.day == self.content.start_day().expect("validated bookmark");
        page(
            ui,
            "people",
            "Society",
            &format!(
                "{} people · {}",
                people(c.population.0),
                theme::long_date(w.day)
            ),
        );
        let working: u64 = c.households.iter().map(|h| h.working_age.0).sum();
        let employed: u64 = c.households.iter().map(|h| h.employed.0).sum();
        match living_standards(&c.households) {
            Ok(indicators) => {
                let total = indicators.population.0.max(1) as f64;
                let below = indicators.income_below_basket.0 as f64 * 100.0 / total;
                let hungry = indicators.food_below_target.0 as f64 * 100.0 / total;
                let share = |value: f64| {
                    if value >= 25.0 {
                        BAD
                    } else if value > 0.0 {
                        WARN
                    } else {
                        GOOD
                    }
                };
                cells(ui, 6, 172.0, |ui, index| {
                    match index {
                    0 => figure(
                        ui,
                        "smiley",
                        &format!("{}%", c.approval),
                        "Approval",
                        theme::grade(c.approval, 40, 50),
                    ),
                    1 => figure(
                        ui,
                        "briefcase",
                        &format!("{:.0}%", employed as f64 * 100.0 / working.max(1) as f64),
                        "In work",
                        PARCHMENT,
                    )
                    .on_hover_text(format!(
                        "{} employed of {} people of working age.",
                        count(employed),
                        count(working)
                    )),
                    2 => figure(
                        ui,
                        "coins",
                        &if opening { "—".into() } else { theme::money(indicators.disposable_income.0) },
                        "Income after tax, per day",
                        PARCHMENT,
                    )
                    .on_hover_text(format!(
                        "{} a day against {} for essentials. Households hold {} in savings.",
                        exact(indicators.disposable_income.0),
                        exact(indicators.essential_basket.0),
                        exact(indicators.cash.0)
                    )),
                    3 => figure(
                        ui,
                        "house",
                        &if opening { "—".into() } else { format!("{below:.0}%") },
                        "Earn less than essentials",
                        if opening { MUTED } else { share(below) },
                    )
                    .on_hover_text("People in groups whose daily income after tax falls short of essentials. Savings may cover the gap; this is not a poverty count."),
                    4 => figure(
                        ui,
                        "grains",
                        &if opening { "—".into() } else { format!("{hungry:.0}%") },
                        "Short of food",
                        if opening { MUTED } else { share(hungry) },
                    )
                    .on_hover_text("People in groups getting under 90% of the food they need."),
                    _ => figure(
                        ui,
                        "scales",
                        &indicators.group_mean_gini_bps.map_or_else(
                            || "—".into(),
                            |gini| format!("{:.2}", f64::from(gini.units()) / 10000.0),
                        ),
                        "Inequality (0–1)",
                        PARCHMENT,
                    )
                    .on_hover_text("Gini index between the groups below. It ignores differences inside each group."),
                }
                });
            }
            Err(error) => {
                callout(ui, WARN, error);
            }
        }
        heading(ui, "How each group is doing");
        for (h, definition) in c.households.iter().zip(&d.households) {
            household_card(ui, &definition.name, h, c.population.0, opening);
        }
        if !opening {
            for (h, definition) in c.households.iter().zip(&d.households) {
                if h.food_coverage < 90 {
                    callout(
                        ui,
                        WARN,
                        format!(
                            "{} get only {}% of the food they need. Raise welfare, cut their tax or grow more food.",
                            definition.name, h.food_coverage
                        ),
                    );
                }
            }
        }
        heading(ui, "Look closer");
        self.social_panel.show(ui, &self.content, w, &self.selected);
        consumption::show(ui, &self.content, w, &self.selected);
        if !opening {
            income_distribution::show(ui, &self.content, w, &self.selected);
        }
        Drawer::new("Population change & census")
            .icon("calendar")
            .show(ui, |ui| {
                demographics::show(
                    ui,
                    &self.content,
                    w,
                    &self.selected,
                    Viewer::Government(w.player.clone()),
                );
            });
        Drawer::new("Household accounts").icon("list").show(ui, |ui| {
            household_table(ui, &self.selected, c, d);
            ui.fine("Income/basket compares realised daily income after tax with the cost of essentials. Cash/basket is how many days savings would last at today's prices.");
            ui.fine(format!(
                "The books balance: groups {}m = household sector {}m; {} people = {} in the national count.",
                c.households.iter().map(|h| h.cash.0).sum::<i64>(),
                c.accounts.households.0,
                c.households.iter().map(|h| h.population.0).sum::<u64>(),
                c.population.0
            ));
            ui.fine("Welfare goes 80% to transfer-dependent and 20% to working households. Public wages go to public-service households. Group profiles and essentials are scenario estimates.");
        });
    }

    pub(crate) fn treasury(&mut self, ui: &mut egui::Ui) {
        if self.foreign_report(ui) {
            return;
        }
        let Some(w) = &self.world else {
            page(ui, "vault", "Treasury & accounts", "");
            ui.line("Begin a campaign to open the books.");
            return;
        };
        page(
            ui,
            "vault",
            "Treasury & accounts",
            &format!("Books closed {}", theme::long_date(w.day)),
        );
        let c = w.player_country();
        let d = self
            .content
            .country(&self.selected)
            .expect("country")
            .clone();
        let opening = w.day == self.content.start_day().expect("validated bookmark");
        let (income, outgoings) = last_day_flows(c);
        let balance = w.average_daily_balance(&self.content);
        let outlook = w.funding_outlook(&self.content, 90, None).ok();
        let covered = outlook.as_ref().and_then(|o| o.covered_days);
        cells(ui, 4, 230.0, |ui, index| {
            match index {
            0 => figure(
                ui,
                "coins",
                &theme::money(c.available_cash().0),
                "Available national cash",
                PARCHMENT,
            )
            .on_hover_text(format!(
                "Exactly {}. The treasury holds {}: {} is reserved for policies, {} belongs to local government and {} is set aside.",
                exact(c.available_cash().0),
                exact(c.accounts.treasury.0),
                exact(c.committed_cash.0),
                exact(c.regional_protected_cash().0),
                exact(c.retained_cash().0)
            )),
            1 => figure(
                ui,
                if balance < 0 { "trend_down" } else { "trend_up" },
                &if opening { "—".into() } else { signed_money(balance) },
                "Daily balance",
                if opening { MUTED } else if balance < 0 { BAD } else { GOOD },
            )
            .on_hover_text(format!(
                "Average over the last month, without one-off costs. Much tax arrives in one monthly payment.\nYesterday alone: {}.",
                exact(income - outgoings)
            )),
            2 => figure(
                ui,
                "hourglass",
                &covered.map_or_else(|| "90+ days".into(), |days| format!("{} days", count(i128::from(days)))),
                "Cash lasts",
                covered.map_or(GOOD, |days| if days < 30 { BAD } else { WARN }),
            )
            .on_hover_text("How long free cash covers the current deficit and loans falling due, if nothing changes."),
            _ => figure(
                ui,
                "warning",
                &theme::money(c.arrears.0),
                "Unpaid bills",
                if c.arrears.0 > 0 { BAD } else { GOOD },
            )
            .on_hover_text(exact(c.arrears.0)),
        }
        });
        if !opening && !crate::grand::economy::runs(w) {
            versus(
                ui,
                &[("Raised", income, GOOD), ("Due to pay", outgoings, BAD)],
            );
        }
        let ceiling = d.gdp.units() * 3 / 2;
        let debt = c.debt.0 * 100 / d.gdp.units();
        theme::meter(
            ui,
            c.debt.0 as f32 / ceiling.max(1) as f32,
            theme::grade(-i32::try_from(debt).unwrap_or(i32::MAX), -110, -80),
            &format!(
                "Debt {} · {debt}% of GDP · limit {}",
                theme::money(c.debt.0),
                theme::money(ceiling)
            ),
        )
        .on_hover_text(if w.strategy.is_some() {
            format!(
                "{} owed at {} a year on average. No lender goes beyond {}.",
                exact(c.debt.0),
                rate_text(w.average_debt_rate(&w.player)),
                exact(ceiling)
            )
        } else {
            format!(
                "{} owed at 4% a year. Lenders stop at {}.",
                exact(c.debt.0),
                exact(ceiling)
            )
        });
        let mut open_finance = false;
        let mut review_support = false;
        let mut lending_action = None;
        if w.strategy.is_some() {
            open_finance = crate::grand::finance::doorway(ui, w);
        } else {
            review_support = funding::blocked(ui, &self.content, w);
            lending_action = financing::show(ui, &self.content, w, &mut self.money);
        }
        let mut finance_action = lending_action;
        if self.content.finance.is_none() {
            ui.horizontal_wrapped(|ui| {
                ui.label("Amount");
                ui.add(
                    egui::DragValue::new(&mut self.money)
                        .range(1..=d.gdp.units() / 10)
                        .speed((d.gdp.units() / 10000).max(1) as f64)
                        .suffix("M"),
                );
                if ui.button("Issue loan").clicked() {
                    finance_action = Some(Action::Borrow {
                        amount: Money(self.money),
                    });
                }
                if ui.button("Repay debt").clicked() {
                    finance_action = Some(Action::Repay {
                        amount: Money(self.money),
                    });
                }
            });
        }

        if crate::grand::economy::runs(w) {
            heading(ui, "The budget");
            crate::grand::economy::budget(ui, w);
        }
        // The budget above says the same and more.
        let older = !crate::grand::economy::runs(w);
        if older {
            heading(ui, "Yesterday's money");
        }
        if !older {
        } else if opening {
            ui.line("Advance one day to see what came in and what went out.");
        } else {
            let mut flows: [std::collections::BTreeMap<String, i64>; 2] = Default::default();
            for e in w
                .ledger
                .iter()
                .rev()
                .take_while(|e| e.day == w.day)
                .filter(|e| e.country == self.selected)
            {
                let side = if e.to == Account::Treasury {
                    0
                } else if e.from == Account::Treasury {
                    1
                } else {
                    continue;
                };
                *flows[side]
                    .entry(flow_name(&d, &e.reason.to_string()))
                    .or_default() += e.amount.0;
            }
            // Money owed but not paid from the treasury still weighs on the balance.
            for (name, amount) in [
                ("Left unpaid", c.report.unpaid.0),
                (
                    "Kept for local government",
                    outgoings - c.report.spending.0 - c.report.interest.0 - c.report.unpaid.0,
                ),
            ] {
                if amount > 0 {
                    flows[1].insert(name.into(), amount);
                }
            }
            cells(ui, 2, 240.0, |ui, side| {
                theme::card(ui, |ui| {
                    let mut rows: Vec<_> = flows[side].iter().collect();
                    rows.sort_by_key(|(_, amount)| std::cmp::Reverse(**amount));
                    let color = if side == 0 { GOOD } else { BAD };
                    ui.lead(if side == 0 { "Money in" } else { "Money out" });
                    if rows.is_empty() {
                        ui.label(RichText::new("Nothing recorded").color(MUTED));
                    }
                    for (reason, amount) in &rows {
                        entry(ui, bill(reason), theme::money(**amount), color)
                            .on_hover_text(format!("{reason} · {}", exact(**amount)));
                    }
                    let total: i64 = rows.iter().map(|(_, amount)| **amount).sum();
                    entry(ui, "Total", theme::money(total), PARCHMENT).on_hover_text(exact(total));
                });
            });
        }

        heading(ui, "Plan ahead");
        Drawer::new("Funding forecast")
            .icon("chart")
            .aside(
                covered.map_or_else(
                    || "no gap in 90 days".into(),
                    |days| format!("gap after {days} days"),
                ),
                covered.map_or(GOOD, |_| WARN),
            )
            .show(ui, |ui| {
                funding::show(ui, &self.content, w, self.money, &mut self.funding_chart);
            });
        let mut review_tax = income_taxes::show(ui, &self.content, w, None);
        let mut compare = None;
        let cash_action = if self.content.cash_management.is_some() {
            Drawer::new("Set cash aside")
                .icon("lock")
                .open(self.cash_management.revealing().then_some(true))
                .show(ui, |ui| self.cash_management.show(ui, &self.content, w))
                .body_returned
                .flatten()
        } else {
            None
        };
        let cash_action = match cash_action {
            Some(cash_management::Choice::Command(action)) => Some(action),
            Some(cash_management::Choice::Compare { policy, value }) => {
                compare = Some((policy, value));
                None
            }
            None => None,
        };
        let reserve_action = reserves::show(ui, &self.content, w);
        let budget_action = if self.content.fiscal_plans.is_some() {
            Drawer::new("Annual & supplementary budget")
                .icon("scroll")
                .show(ui, |ui| self.fiscal_panel.show(ui, &self.content, w))
                .body_returned
                .flatten()
        } else {
            None
        };
        finance_action = cash_action
            .or(reserve_action)
            .or(budget_action)
            .or(finance_action);

        heading(ui, "The books");
        Drawer::new("Balance sheet")
            .icon("list")
            .show(ui, |ui| balance_sheet(ui, c));
        Drawer::new("This year against forecast")
            .icon("calendar")
            .show(ui, |ui| {
                fiscal_period(ui, &self.content, w, c, &d);
            });
        Drawer::new("Food and energy stocks").icon("package").show(ui, |ui| {
            for (icon, name, rows) in [
                (
                    "lightning",
                    "Energy",
                    [
                        ("Produced", c.report.energy_produced.units(), GOOD),
                        ("Imported", c.report.energy_imported.units(), INFO),
                        ("Used", -c.report.energy_used.units(), WARN),
                        ("Lost", 0, MUTED),
                        ("In stock", c.energy_stock.units(), PARCHMENT),
                    ],
                ),
                (
                    "grains",
                    "Food",
                    [
                        ("Produced", c.report.food_produced.units(), GOOD),
                        ("Imported", c.report.food_imported.units(), INFO),
                        ("Eaten", -c.report.food_consumed.units(), WARN),
                        ("Spoiled", -c.report.food_lost.units(), BAD),
                        ("In stock", c.food_stock.units(), PARCHMENT),
                    ],
                ),
            ] {
                ui.horizontal(|ui| {
                    ui.label(theme::icon_text(icon, 16.0, BRASS));
                    ui.lead(name);
                });
                for (label, value, color) in rows.into_iter().filter(|(l, v, _)| *l != "Lost" || *v != 0) {
                    entry(ui, label, count(value), color);
                }
            }
            ui.fine("Last day, in game units. Stock also carries over from the day before. Imports cover at most 25% of energy and 35% of food needs, and businesses must pay for them.");
        });
        let ledger = Drawer::new("Recent ledger")
            .icon("book")
            .default_open(self.show_ledger)
            .aside("30 days", MUTED)
            .show(ui, |ui| {
                for e in w
                    .ledger
                    .iter()
                    .rev()
                    .filter(|e| e.country == self.selected)
                    .take(150)
                {
                    entry(
                        ui,
                        &format!("{} · {}", theme::long_date(e.day), e.reason),
                        exact(e.amount.0),
                        if e.to == Account::Treasury {
                            GOOD
                        } else if e.from == Account::Treasury {
                            BAD
                        } else {
                            MUTED
                        },
                    )
                    .on_hover_text(format!("{:?} to {:?} · {}", e.from, e.to, e.reason));
                }
                ui.fine("Green reaches the treasury, red leaves it, grey passes between others. The newest 150 entries.");
            });
        self.show_ledger = ledger.body_returned.is_some();

        heading(ui, "Businesses, industry & markets");
        private_payroll::show(ui, &self.content, w, &self.selected);
        private_investment::show(ui, &self.content, w, &self.selected);
        business_costs::show(ui, &self.content, w, &self.selected);
        business_statement::show(ui, &self.content, w, &self.selected);
        let industrial_trade_action = industrial_trade::show(ui, &self.content, w, &self.selected);
        production::show(ui, &self.content, w, &self.selected);
        self.cashflows.show(ui, &self.content, w, &self.selected);
        markets::show(ui, &self.content, w, &self.selected);
        if let Some(action) = industrial_trade_action {
            self.issue(action);
        }
        if let Some(action) = finance_action {
            self.issue(action);
        }
        if open_finance {
            self.tab = Tab::Finance;
        }
        if std::mem::take(&mut review_support) {
            self.draft_support_talks();
        }
        if std::mem::take(&mut review_tax) {
            self.value = self.world.as_ref().expect("world").player_country().tax;
            self.policy = "income_tax".into();
            self.tab = Tab::Policies;
        }
        if let Some(law) = self.fiscal_panel.take_law_request() {
            self.inspect_required_law(law);
        }
        if let Some((policy, value)) = compare {
            self.pause();
            self.policy = policy;
            self.value = value;
            self.tab = Tab::Policies;
        }
    }

    pub(crate) fn inspect_required_law(&mut self, law: LawId) {
        if self
            .world
            .as_ref()
            .is_some_and(|world| world.player == self.selected)
            && self
                .content
                .legislation
                .as_ref()
                .is_some_and(|rules| rules.law(&law).is_some())
        {
            self.pause();
            self.legislation_panel.focus(law);
            self.tab = Tab::Politics;
        }
    }

    /// Seats and legend. Governing parties are outlined and listed first.
    fn chamber(
        &self,
        ui: &mut egui::Ui,
        d: &CountryDefinition,
        seats: &std::collections::BTreeMap<PartyId, u16>,
        governing: &[PartyId],
        leading: Option<&PartyId>,
    ) {
        let ideologies: Vec<_> = d.parties.iter().map(|p| p.ideology.as_str()).collect();
        let colors = party_colors(&ideologies);
        let mut parties: Vec<_> = d.parties.iter().zip(colors).collect();
        parties.sort_by_key(|(p, _)| {
            (
                !governing.contains(&p.id),
                std::cmp::Reverse(seats.get(&p.id).copied().unwrap_or(0)),
            )
        });
        let benches: Vec<_> = parties
            .iter()
            .map(|(p, color)| kit::Bench {
                name: p.name.clone(),
                color: *color,
                seats: u32::from(seats.get(&p.id).copied().unwrap_or(0)),
                governing: governing.contains(&p.id),
            })
            .collect();
        let total: u32 = benches.iter().map(|b| b.seats).sum();
        hemicycle(ui, &benches, total / 2 + 1);
        for ((party, color), bench) in parties.iter().zip(&benches) {
            let row = ui
                .horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 7.0;
                    let (dot, _) = ui.allocate_exact_size(Vec2::splat(12.0), egui::Sense::hover());
                    ui.painter().circle_filled(dot.center(), 6.0, *color);
                    ui.label(
                        RichText::new(&party.name)
                            .font(theme::bold(14.5))
                            .color(PARCHMENT),
                    );
                    if leading == Some(&party.id) {
                        pill(ui, "Leads government", BRASS_BRIGHT);
                    } else if bench.governing {
                        pill(ui, "Coalition", BRASS);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(bench.seats.to_string())
                                .font(theme::bold(15.0))
                                .color(PARCHMENT),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!(
                                    "{} · {}",
                                    party.leader,
                                    party.ideology.replace('_', " ")
                                ))
                                .font(theme::body(12.5))
                                .color(MUTED),
                            )
                            .truncate(),
                        );
                    });
                })
                .response;
            row.on_hover_text(format!(
                "{} · led by {} at the start date · {}",
                party.name,
                party.leader,
                party.ideology.replace('_', " ")
            ));
        }
        ui.fine("Seats use a 100-seat model of the chamber. Party positions and election cycles are scenario estimates, not records.");
    }

    pub(crate) fn politics(&mut self, ui: &mut egui::Ui) {
        if self.foreign_report(ui) {
            party_preferences::show_reference(ui, &self.content, &self.selected);
            return;
        }
        let d = self
            .content
            .country(&self.selected)
            .expect("country")
            .clone();
        let Some(world) = &self.world else {
            page(ui, "bank", "Government", d.regime.label());
            fact(ui, &d.office, &d.executive);
            let seats = d.parties.iter().map(|p| (p.id.clone(), p.seats)).collect();
            self.chamber(ui, &d, &seats, &d.coalition, Some(&d.ruling_party));
            party_preferences::show_reference(ui, &self.content, &self.selected);
            return;
        };
        let c = world.player_country();
        // Parties founded in play sit in the chamber beside the ones the campaign opened with.
        let mut d = d;
        if let Some(p) = world.politics_of(&self.selected) {
            for x in &p.parties {
                if d.party(&x.id).is_none() {
                    d.parties.push(PartyDefinition {
                        id: x.id.clone(),
                        name: x.name.clone(),
                        leader: x.chair.clone(),
                        ideology: "new party".into(),
                        seats: 0,
                    });
                }
            }
        }
        let regime = world
            .governing_regime(&self.content, &self.selected)
            .unwrap_or(&d.regime);
        let government = world
            .governing_rules(&self.content, &self.selected)
            .unwrap_or(&d.government);
        page(
            ui,
            "bank",
            "Government",
            &format!("{} · {}", d.name, regime.label()),
        );

        let ruling = d.party(&c.ruling_party);
        let mut talks = false;
        theme::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 13.0;
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(54.0), egui::Sense::hover());
                theme::plate(ui.painter(), rect);
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    theme::icon("user"),
                    theme::icon_font(34.0),
                    BRASS,
                );
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(
                        RichText::new("Head of government")
                            .font(theme::body(12.5))
                            .color(MUTED),
                    );
                    ui.label(
                        RichText::new(&c.executive)
                            .font(theme::display(23.0))
                            .color(BRASS_BRIGHT),
                    );
                    ui.label(
                        RichText::new(format!(
                            "{} · {}",
                            d.office,
                            ruling.map_or("No party", |p| p.name.as_str())
                        ))
                        .color(PARCHMENT),
                    );
                });
            });
            executive_identity::show(ui, &self.content, world);
        });

        heading(ui, "Governing institutions");
        let legislature = government.route == DecisionRoute::Legislature;
        let mut council_shown = false;
        if self.content.governing_institutions.is_some() {
            council_shown = governing_institutions::show(ui, &self.content, world);
        } else {
            let (label, value) = if legislature {
                ("Legislature", c.legislative_support)
            } else {
                ("Governing elite", c.elite_support)
            };
            backing_gauge(ui, label, value, government.threshold)
                .on_hover_text("Budgets and programmes need this much backing. It follows legitimacy, which is explained on Politics.");
        }
        if !council_shown && government.council_threshold > 0 {
            backing_gauge(
                ui,
                "Council",
                c.council_support,
                government.council_threshold,
            );
        }
        for (label, value, shown) in [
            (
                "Support in the legislature",
                c.legislative_support,
                // An assembly the ruler appoints has no support to win.
                !legislature && !world.appointed_house(&world.player),
            ),
            ("Backing of the elite", c.elite_support, legislature),
        ] {
            if shown {
                gauge(ui, label, value, None, INFO)
                    .on_hover_text("Not needed for a decision under your system of government, but it moves with legitimacy.");
            }
        }
        gauge(
            ui,
            "Public approval",
            c.approval,
            None,
            theme::grade(c.approval, 40, 50),
        );
        if c.confidence_crises > 0 {
            callout(
                ui,
                BAD,
                if world.strategy.is_some() {
                    "No working majority: new policies will not pass until you win more support."
                        .into()
                } else {
                    format!(
                        "Confidence warning {} of 3. A third weak month forces an early vote.",
                        c.confidence_crises
                    )
                },
            );
        }
        if self.content.policy(&"coalition".into()).is_some()
            && ui.button("Win more support").clicked()
        {
            talks = true;
        }
        let wait = match government.consent_days.units() {
            0 => "Decisions are approved at once.".to_string(),
            1 => "Decisions take 1 day to approve.".to_string(),
            days => format!("Decisions take {days} days to approve."),
        };
        ui.fine(format!("{wait} Backing is checked when you propose and again before work starts. Three weak months in the legislature can trigger a confidence vote. Royal councils can block spending rises above 4 points of GDP unless their backing is 65."));

        // Campaigns with parties of their own keep the real chambers in Politics.
        let mut factions = false;
        if world.politics_of(&self.selected).is_some() {
            heading(ui, "Parties and elections");
            ui.line("Chambers, parties, polls and laws have a panel of their own.");
            factions = material::text_button(ui, true, "Open politics", 14.0).clicked();
        } else {
            heading(
                ui,
                if legislature {
                    "Legislature"
                } else {
                    "Assembly"
                },
            );
            self.chamber(ui, &d, &c.seats, &c.coalition, Some(&c.ruling_party));
        }

        heading(
            ui,
            if c.next_election.is_some() {
                "Next election"
            } else {
                "Staying in power"
            },
        );
        theme::card(ui, |ui| {
            let (icon, title, text) = match (c.next_election, c.next_leadership_review) {
                (Some(day), _) if day.units() <= MAX_DAY => (
                    "calendar",
                    format!(
                        "{} days to go",
                        count(i128::from(day.units().saturating_sub(world.day.units())))
                    ),
                    format!("Voters go to the polls on {}.", theme::long_date(day)),
                ),
                (_, Some(day)) => (
                    "hourglass",
                    format!("Leadership review {}", in_days(world, day)),
                    format!(
                        "The ruling circle judges you on {}. Keep its backing high.",
                        theme::long_date(day)
                    ),
                ),
                _ => (
                    "crown",
                    "No election scheduled".into(),
                    "The elite reviews its support for you every month.".into(),
                ),
            };
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                ui.label(theme::icon_text(icon, 28.0, BRASS));
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(
                        RichText::new(title)
                            .font(theme::bold(18.0))
                            .color(PARCHMENT),
                    );
                    ui.label(RichText::new(text).color(MUTED));
                });
            });
        });
        let mut actions = Vec::new();
        actions.push(self.cabinet_panel.show(ui, &self.content, world));

        heading(ui, "Law & constitution");
        if self.content.legislation.is_some() {
            let enacted = c.legislation.as_ref().map_or(0, |l| l.enacted.len());
            actions.push(
                Drawer::new("Laws")
                    .icon("gavel")
                    .aside(format!("{enacted} in force"), MUTED)
                    .open(self.legislation_panel.focused().then_some(true))
                    .show(ui, |ui| {
                        self.legislation_panel.show(ui, &self.content, world)
                    })
                    .body_returned
                    .flatten(),
            );
        }
        if self.content.elections.is_some() {
            actions.push(
                Drawer::new("Elections")
                    .icon("envelope")
                    .show(ui, |ui| elections::show(ui, &self.content, world))
                    .body_returned
                    .flatten(),
            );
        }
        if self.content.constitutions.is_some() {
            actions.push(
                Drawer::new("Constitution")
                    .icon("scroll")
                    .show(ui, |ui| {
                        self.constitution_panel.show(ui, &self.content, world)
                    })
                    .body_returned
                    .flatten(),
            );
        }
        if self.content.subnational.is_some() {
            actions.push(
                Drawer::new("Regions & local government")
                    .icon("map")
                    .show(ui, |ui| {
                        self.subnational_panel.show(ui, &self.content, world)
                    })
                    .body_returned
                    .flatten(),
            );
        }
        if self.content.party_preferences.is_some() {
            Drawer::new("What the parties want")
                .icon("handshake")
                .show(ui, |ui| {
                    party_preferences::show_owned(ui, &self.content, world);
                    party_preferences::show_reference(ui, &self.content, &self.selected);
                });
        }
        for action in actions.into_iter().flatten() {
            self.issue(action);
        }
        if factions {
            self.tab = Tab::Factions;
        }
        if talks {
            self.draft_support_talks();
        }
    }

    pub(crate) fn chronicle(&mut self, ui: &mut egui::Ui) {
        if self.foreign_report(ui) {
            return;
        }
        if let Some(request) = self
            .event_browser
            .show(ui, &self.content, self.world.as_ref())
        {
            self.commitment_panel.focus(request);
            self.tab = Tab::Policies;
        }
    }

    pub(crate) fn guide(&mut self, ui: &mut egui::Ui) {
        page(
            ui,
            "book",
            "Guide",
            "How to play, and a reference for every page",
        );
        ui.horizontal_wrapped(|ui| {
            for (reference, icon, label) in [
                (false, "compass", "How to play"),
                (true, "search", "Search game reference"),
            ] {
                if chip(ui, self.help.reference == reference, icon, label).clicked() {
                    self.help.reference = reference;
                }
            }
        });
        ui.add_space(4.0);
        if !self.help.reference {
            self.guide_intro(ui);
        }
        if self.help.reference {
            if let Some(destination) = self.help.show(ui, &self.content) {
                if let Some(country) = destination.country {
                    self.selected = country;
                }
                if let Some(policy) = destination.policy {
                    self.value = self.content.policy(&policy).expect("reference policy").min;
                    self.policy = policy;
                }
                self.tab = destination.tab;
                if self.tab == Tab::Settings {
                    self.pause();
                }
            }
            return;
        }
        if let Some(world) = &self.world {
            let navigation =
                self.walkthrough
                    .show(ui, &self.content, world, self.selected == world.player);
            if let Some(navigation) = navigation {
                self.selected = self.world.as_ref().unwrap().player.clone();
                match navigation {
                    walkthrough::Navigation::Open(tab) => {
                        self.pause();
                        self.tab = tab;
                    }
                    walkthrough::Navigation::Draft { policy, value } => {
                        self.pause();
                        self.policy = policy;
                        self.value = value;
                        self.tab = Tab::Policies;
                    }
                    walkthrough::Navigation::Advance(days) => {
                        self.speed = 0;
                        self.start_advance(days, true);
                    }
                }
            }
        }
        if self.content.strategy.is_some() {
            heading(ui, "How to play");
            for (icon, title, text) in [
                (
                    "trophy",
                    "Set your own course",
                    "The world has no finish line. Your ambition is a long-term aim that takes a decade or more to secure, and the campaign goes on after it. Standing shows its goals and ranks the powers.",
                ),
                (
                    "target",
                    "Follow your focus tree",
                    "Every country has a plan of its own. You work on one focus at a time and can put others in line. Some paths rule each other out, and a new system of rule redraws the tree. Missions cost nothing: claim them when the world is right.",
                ),
                (
                    "briefcase",
                    "Put your envoys to work",
                    "Each envoy slowly raises your share in a smaller state. Reach 60% with a clear lead and the state joins your sphere, which pays income and prestige. Shares fade once you leave, and rivals want the same states.",
                ),
                (
                    "suitcase",
                    "Look after your embassies",
                    "Envoys travel and work on one country at a time. An embassy is a house with an ambassador of your choice. It makes treaties easier, earns more from trade, hides agents and warns you early. It can also be emptied or closed when a quarrel grows.",
                ),
                (
                    "hexagon",
                    "Spend influence",
                    "Influence pays for national focuses, envoys, pacts, denunciations and covert action. Envoys and alliances cost some to keep, and a stock above 100 fades, so put it to use.",
                ),
                (
                    "shield",
                    "Keep a credible army",
                    "Weak neighbours of hostile powers get attacked. Train forces, stay ready and sign alliances, but remember that standing forces cost money every day.",
                ),
                (
                    "sword",
                    "Fight on the fronts",
                    "Each war opens up to four fronts. Give each one an order from Fall back to All-out, and hover the odds to see what they rest on. Watch equipment and fuel, then make peace while you are ahead.",
                ),
                (
                    "factory",
                    "Build an economy",
                    "Industry sells fourteen goods on one world market. Build where prices are high and inputs arrive, then upgrade methods as Research unlocks them. Tariffs, quotas and embargoes shape trade.",
                ),
                (
                    "scales",
                    "Govern with a coalition",
                    "Interest groups hold clout and want laws. A bill needs a sponsor in government and passes through stages. Ignore angry groups for long and protests turn into strikes, or worse.",
                ),
                (
                    "handshake",
                    "Bargain before you fight",
                    "Build a treaty article by article and watch the other cabinet's answer change. A demand opens a crisis: back down, compromise or go to the brink. Broken promises and surprise wars raise infamy.",
                ),
            ] {
                advice(ui, BRASS, icon, title, text, &[]);
            }
        }
        heading(ui, "How to govern");
        for (icon, title, text) in [
            (
                "eye",
                "Read the situation",
                "You start paused. Advance one day, then check food, energy and the daily balance. Short on supplies? Build. Short on cash? Fund first.",
            ),
            (
                "coins",
                "Fund a decision you can afford",
                "Each policy card shows its price, who must agree and how long it takes. Energy and food programmes add supply. Tax, services and welfare change what you raise and spend every day.",
            ),
            (
                "hourglass",
                "Watch it arrive",
                "Programmes take 30 to 180 days, plus time for consent. The chronicle tells you when they finish. Shocks can still disrupt supplies along the way.",
            ),
            (
                "scales",
                "Balance the books and the people",
                "Higher tax brings in more but leaves households with less. Services and welfare raise living standards but cost cash. Loans charge interest every day. Run out of money and bills go unpaid.",
            ),
            (
                "handshake",
                "Keep your backers",
                "Democracies need votes in the legislature. Single-party, military, royal, personalist and religious governments need the elite. Negotiate when support runs low. If you lose power, you play on as the country.",
            ),
            (
                "trophy",
                "Pass the five-year review",
                "Meet food and energy needs at 90%, hold approval at 50%, owe no unpaid bills and keep debt under opening GDP. You can keep playing either way.",
            ),
            (
                "gear",
                "Controls",
                "Open Keys at the top of this page for the full list, and Settings to change them. The game saves itself every month and keeps the last few saves.",
            ),
        ] {
            advice(ui, BRASS, icon, title, text, &[]);
        }
        Drawer::new("About this scenario").icon("info").show(ui, |ui| {
            ui.lead(format!(
                "{} · {} countries · starts {}",
                self.content.name,
                self.content.countries.len(),
                self.content.start
            ));
            ui.line(&self.content.description);
            ui.line("Historical facts and scenario estimates are labelled separately. Map outlines show geography, not claims.");
            ui.fine(format!(
                "Content {} · hash {:016x} · rules {}",
                self.content.id,
                self.content.hash(),
                self.content.rules
            ));
        });
    }
}

/// One plain sentence on the state of the country.
fn diagnosis(c: &Country, balance: i64, briefs: &[Brief]) -> String {
    let urgent = briefs.iter().filter(|b| b.color == BAD).count();
    let money = if balance >= 0 {
        "The budget is in surplus"
    } else if c.arrears.0 > 0 {
        "The state cannot pay its bills"
    } else {
        "The budget is in deficit"
    };
    let people = match (c.report.energy_coverage, c.report.food_coverage) {
        (90.., 90..) => "basic needs are met",
        (90.., _) => "food is running short",
        (_, 90..) => "energy is running short",
        _ => "food and energy are both running short",
    };
    let joiner = if (balance >= 0) == (people == "basic needs are met") {
        "and"
    } else {
        "but"
    };
    format!(
        "{money} {joiner} {people}.{}",
        match urgent {
            0 => String::new(),
            1 => " One problem is urgent.".into(),
            n => format!(" {n} problems are urgent."),
        }
    )
}

fn project_progress(ui: &mut egui::Ui, content: &Content, w: &World, p: &PolicyInstance) {
    let total = p.due_day.units().saturating_sub(p.start_day.units()).max(1);
    let done = w.day.units().saturating_sub(p.start_day.units());
    let waiting = p.stage == PolicyStage::AwaitingConsent;
    let budget = matches!(p.policy.as_str(), "income_tax" | "services" | "welfare");
    progress(
        ui,
        policy_icon(p.policy.as_str()),
        &format!(
            "{}{}",
            policy_name(content, &p.policy),
            if budget {
                format!(" to {}%", p.value)
            } else {
                String::new()
            }
        ),
        &if waiting {
            format!("decision {}", in_days(w, p.consent_day))
        } else {
            format!("ready {}", in_days(w, p.due_day))
        },
        done as f32 / total as f32,
        if waiting { WARN } else { GOOD },
    );
}

/// "28% to 31%" for a budget level, "90% to 105%" for capacity.
fn level(id: &PolicyId, c: Option<&Country>, draft: Option<i32>) -> String {
    let Some(c) = c else {
        return String::new();
    };
    let step = |now: i32, next: i32| {
        if now == next {
            format!("{now}%")
        } else {
            format!("{now}% to {next}%")
        }
    };
    match id.as_str() {
        "income_tax" => step(c.tax, draft.unwrap_or(c.tax)),
        "services" => step(c.services, draft.unwrap_or(c.services)),
        "welfare" => step(c.welfare, draft.unwrap_or(c.welfare)),
        "energy" => step(c.energy_capacity, c.energy_capacity + 15),
        "agriculture" => step(c.food_capacity, c.food_capacity + 15),
        "administration" => step(c.administration, (c.administration + 8).min(100)),
        "coalition" => "up to +12".into(),
        _ => String::new(),
    }
}
fn policy_effect(p: &PolicyDefinition) -> String {
    match p.id.as_str() {
        "income_tax" => "Raise or lower the main rate of income tax",
        "services" => "Yearly spending on schools, health and offices",
        "welfare" => "Yearly benefits for low-income households",
        "energy" => "Build power plants and grids",
        "agriculture" => "Grow more food at home",
        "administration" => "Collect more tax and run services better",
        "coalition" => "Win votes for your government",
        id if id.starts_with("industry_") => "Add equipment and packages; costs upkeep",
        id if id.starts_with("retire_") => "Close added equipment and save its upkeep",
        _ => &p.description,
    }
    .into()
}

#[allow(clippy::too_many_arguments)]
fn policy_header(
    ui: &mut egui::Ui,
    id: &str,
    name: &str,
    level: &str,
    effect: &str,
    cost: i64,
    cash: Option<i64>,
    days: u32,
    open: bool,
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), egui::Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::CollapsingHeader, true, open, name)
    });
    let lit = response.hovered() || response.has_focus();
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    painter.circle_filled(
        rect.left_center() + Vec2::new(20.0, 0.0),
        19.0,
        theme::CHOSEN,
    );
    painter.text(
        rect.left_center() + Vec2::new(20.0, 0.0),
        egui::Align2::CENTER_CENTER,
        theme::icon(policy_icon(id)),
        theme::icon_font(22.0),
        if open || lit { BRASS_BRIGHT } else { BRASS },
    );
    let left = rect.left() + 50.0;
    let affordable = cash.is_none_or(|cash| cash >= cost);
    let level = painter.text(
        egui::pos2(rect.right(), rect.top() + 12.0),
        egui::Align2::RIGHT_CENTER,
        level,
        theme::bold(16.0),
        PARCHMENT,
    );
    let price = painter.text(
        egui::pos2(rect.right(), rect.top() + 33.0),
        egui::Align2::RIGHT_CENTER,
        format!("{} · {days} days", theme::money(cost)),
        theme::bold(13.0),
        if affordable { MUTED } else { BAD },
    );
    for (y, text, font, color, limit) in [
        (
            12.0,
            name,
            theme::bold(16.5),
            if lit { BRASS_BRIGHT } else { PARCHMENT },
            level.left(),
        ),
        (33.0, effect, theme::body(13.0), MUTED, price.left()),
    ] {
        clipped(
            ui,
            egui::pos2(left, rect.top() + y),
            egui::Align2::LEFT_CENTER,
            text,
            font,
            color,
            limit - left - 12.0,
        );
    }
    response.on_hover_text(if affordable {
        format!(
            "{} up front and in reserve, then {days} days of work after consent.",
            exact(cost)
        )
    } else {
        format!("Costs {}; more than you have free.", exact(cost))
    })
}

fn household_card(ui: &mut egui::Ui, name: &str, h: &Household, population: u64, opening: bool) {
    theme::card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let (icon, _) = ui.allocate_exact_size(Vec2::splat(38.0), egui::Sense::hover());
            ui.painter()
                .circle_filled(icon.center(), 19.0, theme::CHOSEN);
            ui.painter().text(
                icon.center(),
                egui::Align2::CENTER_CENTER,
                theme::icon(group_icon(&h.id.0)),
                theme::icon_font(21.0),
                BRASS,
            );
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                let share = h.population.0 as f64 * 100.0 / population.max(1) as f64;
                ui.horizontal(|ui| {
                    ui.label(RichText::new(name).font(theme::bold(16.0)).color(PARCHMENT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{share:.0}% · {}", people(h.population.0)))
                                .font(theme::body(13.0))
                                .color(MUTED),
                        );
                    });
                });
                theme::meter(
                    ui,
                    h.approval as f32 / 100.0,
                    theme::grade(h.approval, 40, 50),
                    &format!("{}% approve", h.approval),
                );
                if opening {
                    ui.label(
                        RichText::new("Income and food figures arrive after the first day.")
                            .font(theme::body(12.5))
                            .color(MUTED),
                    );
                    return;
                }
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let after_tax = h.income.0 - h.tax.0;
                    if h.basket_cost.0 > 0 {
                        let ratio = after_tax * 100 / h.basket_cost.0;
                        pill(
                            ui,
                            &format!("Income {ratio}% of essentials"),
                            theme::grade(ratio.clamp(-999, 9999) as i32, 80, 100),
                        )
                        .on_hover_text(format!(
                            "{} a day after tax; essentials cost {}.",
                            exact(after_tax),
                            exact(h.basket_cost.0)
                        ));
                        let days = h.cash.0 / h.basket_cost.0;
                        pill(
                            ui,
                            &format!("Savings {} days", count(days)),
                            theme::grade(days.clamp(0, 9999) as i32, 7, 30),
                        )
                        .on_hover_text(format!("{} in savings.", exact(h.cash.0)));
                    }
                    pill(
                        ui,
                        &format!("Food {}%", h.food_coverage),
                        needs_color(h.food_coverage),
                    );
                    if h.arrears.0 > 0 {
                        pill(ui, &format!("Owed {}", theme::money(h.arrears.0)), BAD)
                            .on_hover_text("Wages or benefits the state has not paid them.");
                    }
                });
            });
        });
    });
}

fn household_table(ui: &mut egui::Ui, selected: &CountryId, c: &Country, d: &CountryDefinition) {
    ui.scope(|ui| {
        ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
        egui::ScrollArea::horizontal()
            .id_salt(("household_table_scroll", selected.0.as_str()))
            .show(ui, |ui| {
                egui::Grid::new("households").striped(true).show(ui, |ui| {
                    for label in [
                        "Group",
                        "Population",
                        "Employed / working age",
                        "Cash m",
                        "Disposable m/day",
                        "Basket m/day",
                        "Income / basket %",
                        "Cash / basket days",
                        "Food %",
                        "Approval %",
                        "Arrears m",
                    ] {
                        ui.lead(label);
                    }
                    ui.end_row();
                    for (h, definition) in c.households.iter().zip(&d.households) {
                        let ratio = |value: f64, digits: usize| {
                            if h.basket_cost.0 > 0 {
                                format!("{value:.digits$}")
                            } else {
                                "Unavailable".into()
                            }
                        };
                        let basket = h.basket_cost.0.max(1) as f64;
                        for value in [
                            definition.name.clone(),
                            count(h.population.0),
                            format!("{} / {}", count(h.employed.0), count(h.working_age.0)),
                            count(h.cash.0),
                            count(h.income.0 - h.tax.0),
                            count(h.basket_cost.0),
                            ratio((h.income.0 - h.tax.0) as f64 * 100.0 / basket, 0),
                            ratio(h.cash.0 as f64 / basket, 1),
                            h.food_coverage.to_string(),
                            h.approval.to_string(),
                            count(h.arrears.0),
                        ] {
                            ui.label(value);
                        }
                        ui.end_row();
                    }
                });
            });
    });
}

fn balance_sheet(ui: &mut egui::Ui, c: &Country) {
    ui.lead("The state");
    for (name, value, color) in [
        (
            if c.subnational.is_some() {
                "All public cash"
            } else {
                "Treasury cash"
            },
            c.accounts.treasury.0,
            PARCHMENT,
        ),
        ("Reserved for policies", c.committed_cash.0, MUTED),
        (
            "Held for local government",
            c.regional_protected_cash().0,
            MUTED,
        ),
        ("Set aside", c.retained_cash().0, MUTED),
        ("Free to spend", c.available_cash().0, GOOD),
        ("Public debt", c.debt.0, WARN),
        (
            "Unpaid bills",
            c.arrears.0,
            if c.arrears.0 > 0 { BAD } else { MUTED },
        ),
    ] {
        entry(ui, name, exact(value), color);
    }
    ui.lead("Last day");
    for (name, value, color) in [
        ("Tax receipts", c.report.revenue.0, GOOD),
        ("Public payments", -c.report.spending.0, BAD),
        ("Interest paid", -c.report.interest.0, BAD),
        (
            "Balance",
            c.report.revenue.0 - c.report.spending.0 - c.report.interest.0,
            PARCHMENT,
        ),
    ] {
        entry(ui, name, exact(value), color);
    }
    ui.lead("Everyone else's cash");
    for (name, value) in [
        ("Households", c.accounts.households.0),
        ("Businesses", c.accounts.firms.0),
        ("Foreign counterpart", c.accounts.external.0),
    ] {
        entry(ui, name, exact(value), PARCHMENT);
    }
    ui.fine(format!(
        "All cash adds up: {}m now, {}m at the start. Amounts are millions of constant-2000 US dollar equivalents.",
        c.accounts.total(),
        c.opening_money.0
    ));
}

fn fiscal_period(
    ui: &mut egui::Ui,
    content: &Content,
    w: &World,
    c: &Country,
    d: &CountryDefinition,
) {
    let plan = &c.budget;
    ui.lead(format!(
        "{} to {}",
        theme::long_date(plan.start_day),
        theme::long_date(plan.end_day)
    ));
    let expected = plan.expected_revenue(w.day);
    let variance = plan.revenue.0 - expected;
    for (name, value, color) in [
        ("Revenue so far", exact(plan.revenue.0), GOOD),
        ("Forecast by now", exact(expected), MUTED),
        (
            "Difference",
            exact(variance),
            if variance < 0 { BAD } else { GOOD },
        ),
        ("Payments", exact(plan.payments.0), BAD),
        ("Investment", exact(plan.capital.0), BAD),
        (
            "Net borrowing",
            exact(plan.borrowing.0 - plan.principal_repaid.0),
            WARN,
        ),
        (
            "Forecast closing cash",
            exact(plan.forecast_closing_cash()),
            PARCHMENT,
        ),
    ] {
        entry(ui, name, value, color);
    }
    if let Some(exports) = plan.industrial_exports {
        entry(ui, "State industry exports", exact(exports.0), GOOD);
    }
    let latest = c.forecast_for_content(d, content);
    ui.lead("At today's settings, per day");
    entry(ui, "Revenue", exact(latest.daily_revenue.0), GOOD);
    entry(ui, "Spending", exact(latest.daily_spending.0), BAD);
    entry(
        ui,
        "Interest",
        latest.interest_accrual.as_ref().map_or_else(
            || exact(latest.daily_interest.0),
            |i| format!("{:.4}M average", i.average_per_day()),
        ),
        BAD,
    )
    .on_hover_text(format!("{} due tomorrow", exact(latest.daily_interest.0)));
    ui.fine(format!(
        "Cash check: {}m expected, {}m in the treasury. Forecasts leave out pending programmes and new loans, and shocks can push results either way.",
        plan.expected_cash(),
        c.accounts.treasury.0
    ));
    Drawer::new("Closed fiscal periods").show(ui, |ui| {
        if c.budget_reviews.is_empty() {
            ui.line("The first year has not closed yet.");
        }
        for review in c.budget_reviews.iter().rev() {
            ui.lead(format!(
                "Year to {}",
                theme::long_date(review.period.end_day)
            ));
            ui.line(format!(
                "Revenue {}m · payments {}m · investment {}m · closing cash {}m · unpaid {}m{}",
                review.period.revenue.0,
                review.period.payments.0,
                review.period.capital.0,
                review.closing_cash.0,
                review.arrears.0,
                review
                    .period
                    .industrial_exports
                    .map_or_else(String::new, |e| format!(" · industry exports {}m", e.0))
            ));
        }
    });
}
