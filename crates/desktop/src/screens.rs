//! Ministry screens: country, policies, society, treasury, government, chronicle, guide.
use super::*;

impl GameApp {
    pub(crate) fn overview(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("THE WORLD AT YOUR DESK").color(MUTED).small());
        let d = self
            .content
            .country(&self.selected)
            .expect("selection")
            .clone();
        ui.heading(&d.name);
        let report = self
            .world
            .as_ref()
            .and_then(|world| world.public_report(&self.content, &self.selected).ok());
        ui.label(format!(
            "{} · {} · {} {}",
            d.capital,
            report
                .as_ref()
                .map_or(&d.regime, |report| &report.regime)
                .label(),
            report
                .as_ref()
                .map_or(d.office.as_str(), |report| report.government_title.as_str()),
            report
                .as_ref()
                .map_or(d.executive.as_str(), |report| report.executive.as_str())
        ));

        if self.world.is_none() {
            ui.add_space(10.0);
            ui.heading("Your first mandate");
            ui.label(format!("Keep food and energy needs at 90%, approval at 50%, clear arrears and keep debt no greater than opening GDP by {}. Continue as the country after elections or leadership changes.", date(self.content.review_day().expect("validated bookmark"))));
            if self
                .content
                .finance
                .as_ref()
                .is_some_and(|rules| rules.maturity_days.is_some())
            {
                ui.label("The five-year review also requires no overdue loan principal. Check debt dates before committing cash.");
            }
            let columns = if ui.available_width() >= 900.0 {
                4
            } else if ui.available_width() >= 400.0 {
                2
            } else {
                1
            };
            ui.columns(columns, |cells| {
                for (index, (label, value)) in [
                    (
                        "Population",
                        format!("{:.1} million", d.population.0 as f64 / 1_000_000.0),
                    ),
                    ("Opening GDP", format!("{}m credits/year", d.gdp.units())),
                    (
                        "Energy / food",
                        format!("{}% / {}% domestic", d.energy, d.food),
                    ),
                    ("Collection capacity", format!("{}%", d.capacity)),
                ]
                .into_iter()
                .enumerate()
                {
                    metric(&mut cells[index % columns], label, value);
                }
            });
            ui.label(format!("Governing route: {}. Policy construction and fiscal constraints apply in every regime.",d.government.label()));
            egui::ComboBox::from_label("Scenario")
                .selected_text(self.scenario.id())
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.scenario, Scenario::Sandbox, "Sandbox");
                    ui.selectable_value(
                        &mut self.scenario,
                        Scenario::FiscalSupplyCrisis,
                        "Fiscal and supply crisis (authored)",
                    );
                });
            if self.scenario == Scenario::FiscalSupplyCrisis {
                ui.colored_label(Color32::LIGHT_YELLOW,"Authored crisis overrides: domestic food/energy 40%, tax 10%, services 18%, welfare 12%, administration 60%, approval 20%. GDP and population source observations are retained.");
            }
            ui.horizontal(|ui|{
                ui.label("World seed");ui.add(egui::DragValue::new(&mut self.seed));
                if ui.button(RichText::new(format!("Begin as {} >",d.name)).color(MINT)).clicked(){
                    match World::new_scenario(&self.content,d.id.clone(),self.seed,self.scenario){Ok(w)=>{self.world=Some(w);self.money=(d.gdp.units()/100).max(1);self.status="Mandate started, paused. Advance a day to collect the first fiscal and supply report.".into();},Err(e)=>self.status=e}
                }
            });
            if self.content.production.is_some() {
                ui.small("Population, overlapping social groups and infrastructure production use authored scenario assumptions. Funded construction needs actual materials; source details are available below.");
            }
        }

        self.map.show(
            ui,
            &self.content,
            self.world.as_ref(),
            &mut self.selected,
            (ui.available_height() * 0.48).clamp(200.0, 420.0),
        );
        if self.selected != d.id {
            return;
        }
        egui::CollapsingHeader::new("Opening data & provenance").show(ui,|ui|{
            let facts:Vec<_>=self.content.facts.iter().filter(|f|f.country==d.id).collect();
            for (field, value) in [("population", d.population.0 as i64), ("gdp", d.gdp.units())] {
                if !facts.iter().any(|fact| fact.field == field) { ui.label(format!("{field}: {value} · authored calibration; no observation record in this pack.")); }
            }
            for fact in facts {ui.label(format!("{}: {} {} ({} observation; source {}). Applied {}. {}",fact.field,fact.original_value,fact.original_units,fact.observation_period,fact.source,fact.applied_value,fact.transformation));ui.small(format!("Pinned mirror revision {}. Primary API not independently reconciled.",fact.source_version));}
            ui.small("Debt, capacities, household profiles, seats, preferences and political rules are authored. Identity names remain a starter curation; all simulated outcomes branch from the bookmark.");
        });
        sovereignty::show(ui, &self.content, &self.selected);
        let offices = self.content.bookmark_offices(&self.selected);
        if !offices.is_empty() {
            ui.collapsing(format!("Reference offices at {}", self.content.start), |ui| {
                ui.label("Reference terms initialize the bookmark. Campaign succession follows simulated institutions; future reference records do not force a change.");
                ui.label(format!("Primary currency identity: {}. Monetary values use game reporting credits; exchange rates are not modeled.", d.currency));
                for office in &offices {
                    ui.strong(format!("{} · {}: {}", office.role.label(), office.title, office.holder));
                    if let Some(term) = &office.term {
                        ui.small(format!("Reference from {} until {} (end excluded) · {:?} · source {}@{}", term.validity.valid_from,
                            term.validity.valid_to.map_or_else(|| "open-ended".into(), |date| date.to_string()), term.quality, term.source, term.source_version));
                    } else { ui.small("No incumbent record at the bookmark; this is unknown, not a recorded vacancy."); }
                }
            });
        }
        if self.foreign_report(ui) {
            return;
        }
        if let Some(w) = &self.world {
            let c = &w.countries[&self.selected];
            ui.horizontal_wrapped(|ui| {
                metric(ui, "Available cash", format!("{}m", c.available_cash().0));
                metric(
                    ui,
                    "Debt / opening GDP",
                    format!("{}%", c.debt.0 * 100 / d.gdp.units()),
                );
                metric(ui, "Approval", format!("{}%", c.approval));
                metric(
                    ui,
                    "Energy / food delivered",
                    if w.day == self.content.start_day().expect("validated bookmark") {
                        "Awaiting first settlement".into()
                    } else {
                        format!(
                            "{}% / {}%",
                            c.report.energy_coverage, c.report.food_coverage
                        )
                    },
                );
            });
            if w.day.units() > (self.content.start_day().expect("validated bookmark")).units() {
                ui.label(format!(
                    "Last day: output {}m · tax receipts {}m · payments {}m · unpaid {}m",
                    c.report.output.0,
                    c.report.revenue.0,
                    c.report.spending.0 + c.report.interest.0,
                    c.report.unpaid.0
                ));
                if c.report.food_coverage < 90 || c.report.energy_coverage < 90 {
                    ui.colored_label(Color32::LIGHT_YELLOW,"Supply gap: compare a capacity program with fiscal headroom under Policies.");
                }
                if c.arrears.0 > 0 {
                    ui.colored_label(
                        Color32::LIGHT_RED,
                        "Unpaid obligations: borrow or lower spending to restore funded delivery.",
                    );
                }
            }
            if !c.history.is_empty() {
                sparkline(ui, &c.history);
            }
            ui.label(format!(
                "{} pending commitments · {} · next election {}",
                c.projects.len(),
                c.executive,
                c.next_election
                    .map(date)
                    .unwrap_or_else(|| "Elite backing reviewed monthly".into())
            ));
            if let Some(event) = w.events.iter().rev().find(|e| e.country == self.selected) {
                ui.label(format!("{}  {}", date(event.day), event.text));
            }
            self.situation(ui);
        }
    }
    pub(crate) fn situation(&mut self, ui: &mut egui::Ui) {
        let Some(world) = &self.world else {
            return;
        };
        if self.selected != world.player
            || world.day == self.content.start_day().expect("validated bookmark")
        {
            return;
        }
        let c = world.player_country();
        let (energy, food, tax, available, gap) = (
            c.report.energy_coverage,
            c.report.food_coverage,
            c.tax,
            c.available_cash().0,
            c.report.spending.0 + c.report.interest.0 + c.report.unpaid.0 - c.report.revenue.0
                + c.subnational.as_ref().map_or(0, |state| {
                    state
                        .regions
                        .iter()
                        .filter_map(|region| region.last.as_ref())
                        .map(|last| last.tax_receipts.0 - last.paid_base.0 - last.paid_supplement.0)
                        .sum::<i64>()
                }),
        );
        let rules = world
            .governing_rules(&self.content, &world.player)
            .expect("government");
        let backing = if rules.route == DecisionRoute::Legislature {
            c.legislative_support
        } else {
            c.elite_support
        };
        let authority_blocked =
            backing < rules.threshold || c.council_support < rules.council_threshold;
        ui.separator();
        ui.heading("Cabinet situation brief");
        if let Some(request) = c
            .constitution
            .as_ref()
            .and_then(|state| state.pending.as_ref())
        {
            ui.label(format!("Pending {} constitutional decision: {}, due {}. Reserved administration {}m; approval is not guaranteed.", if request.contested { "CONTESTED" } else { "lawful" }, request.target.label(), date(request.decision_day), request.reserved.0));
            if ui.button("Review constitutional decision").clicked() {
                self.tab = Tab::Politics;
            }
        }
        if let Some(request) = c
            .financing
            .as_ref()
            .and_then(|state| state.pending.as_ref())
        {
            ui.label(format!(
                "Borrowing request #{}: {}m, decision {}. Pending funds are not treasury cash.",
                request.id.0,
                request.amount.0,
                date(request.decision_day)
            ));
            if ui.button("Review borrowing decision").clicked() {
                self.tab = Tab::Treasury;
            }
        }

        if let Some(financing) = &c.financing {
            let due = financing.principal_due_through(world.day).0;
            let upcoming = financing
                .principal_due_through(sim_core::CampaignDay::new(
                    world.day.units().saturating_add(30),
                ))
                .0
                - due;
            if due > 0 || upcoming > 0 {
                ui.label(format!("Debt principal: {due}m overdue/due; {upcoming}m additionally due within 30 days. Refinancing is not automatic."));
                if ui.button("Review principal repayment calendar").clicked() {
                    self.tab = Tab::Treasury;
                }
            }
        }
        if authority_blocked {
            ui.label("Governing support is below the threshold for ordinary policy decisions. Negotiate support before committing to a new program.");
            if ui.button("Draft governing support talks").clicked() {
                self.policy = "coalition".into();
                self.value = 1;
                self.tab = Tab::Policies;
            }
        }
        if gap > 0 {
            ui.label(format!("Funding pressure: last-day obligations exceeded receipts by {gap}m. Available cash {available}m covers about {} days at that rate; this is a run-rate estimate, not a guarantee.",available/gap));
            ui.horizontal(|ui| {
                if ui.button("Compare wage-tax reform").clicked() {
                    self.policy = "income_tax".into();
                    self.value = (tax + 3).min(45);
                    self.tab = Tab::Policies;
                }
                if ui.button("Review financing").clicked() {
                    self.tab = Tab::Treasury;
                }
            });
        }
        if energy < 90 {
            ui.label(format!("Energy delivery {energy}%: supply is limiting feasible production. Capacity takes time and capital; imports have a quantity limit."));
            if ui.button("Draft energy capacity").clicked() {
                self.policy = "energy".into();
                self.value = 1;
                self.tab = Tab::Policies;
            }
        }
        if food < 90 {
            ui.label(format!("Food delivery {food}%: inspect both physical supply and each household group's purchasing power."));
            ui.horizontal(|ui| {
                if ui.button("Draft food resilience").clicked() {
                    self.policy = "agriculture".into();
                    self.value = 1;
                    self.tab = Tab::Policies;
                }
                if ui.button("Inspect household needs").clicked() {
                    self.tab = Tab::Society;
                }
            });
        }
        if gap <= 0 && energy >= 90 && food >= 90 {
            ui.label("Current essential needs and cash flow are stable. Review debt, compare future commitments and keep capacity for supply shocks.");
        }
        ui.small("Drafts still require the normal feasibility preview, authority and funding checks. A brief describes current pressures; it does not promise an optimal strategy.");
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
        ui.heading(format!("{} · published country report", report.name));
        demographics::show(ui, &self.content, w, &self.selected, Viewer::Observer);
        social_memberships::show_public(ui, &self.content, w, &self.selected);
        production::show_public(ui, &self.content, w, &self.selected);
        ui.label(format!(
            "Executive: {} · population {:.1}m · opening GDP {}m/year",
            report.executive,
            report.population.0 as f64 / 1_000_000.0,
            report.opening_gdp.0
        ));
        ui.label(format!(
            "Current governing form {} · {} · {}",
            report.regime.label(),
            report.government_title,
            report.government.label()
        ));
        if let Some(authority) = &report.electoral_authority {
            ui.label(format!(
                "{} · next poll {}",
                authority.title,
                authority
                    .next_poll
                    .map_or_else(|| "None within the playable calendar".into(), date)
            ));
            if let Some(poll) = &authority.last_poll {
                ui.label(format!(
                    "Last modeled poll: {}. Allocation uses the scenario's 100-seat rule.",
                    date(poll.day)
                ));
            }
        }
        if let Some(plans) = &report.fiscal_plans {
            for (index, p) in plans.iter().enumerate().rev() {
                ui.label(format!("Fiscal plan {} · approved {}: {} {}%, services {}% GDP, welfare {}% GDP; first scheduled setting change {}.",p.year,date(p.enacted_day),if self.content.income_taxes.is_some(){"standard income-tax rate"}else{"tax"},p.targets.income_tax,p.targets.services,p.targets.welfare,date(p.first_scheduled_delivery)));
                fiscal_plans::published_delivery(
                    ui,
                    &self.content,
                    &report.country,
                    p,
                    index + 1 == plans.len(),
                );
            }
        }
        if let Some(undertakings) = &report.undertakings {
            ui.label(format!(
                "Public delivery credibility: {} / 100",
                undertakings.credibility
            ));
            for r in &undertakings.records {
                ui.label(format!(
                    "Undertaking #{} · {} by {} · {}",
                    r.id.0,
                    undertakings::goal_label(&self.content, &r.goal),
                    date(r.deadline_day),
                    r.status.label()
                ));
            }
        }
        if let Some(territory) = &report.territorial {
            ui.label(format!(
                "Current territorial settlement: {}",
                territory.form.label()
            ));
            if let Some(change) = &territory.last_change {
                ui.label(format!(
                    "Last charter change {} · contested {}",
                    date(change.day),
                    change.contested
                ));
            }
            if let Some(claim) = &territory.last_requisition {
                ui.label(format!(
                    "Last contested local-fund requisition {} · {} · {}m",
                    date(claim.day),
                    claim.region.0,
                    claim.amount.0
                ));
            }
        }
        if let Some(authorities) = &report.regional_authorities {
            for authority in authorities {
                ui.label(format!(
                    "{} · {} · base purchasing level {} · {}",
                    authority.name,
                    subnational::tier(&authority.tier),
                    authority.service_level,
                    if authority.autonomous_services {
                        "Autonomous service powers"
                    } else {
                        "Delegated service powers"
                    }
                ));
            }
        }
        if let Some(ministers) = &report.ministers {
            for minister in ministers {
                ui.label(format!(
                    "{}: {}",
                    minister.title,
                    minister
                        .holder
                        .as_deref()
                        .unwrap_or("Permanent civil service")
                ));
            }
        }
        if let Some(latest) = report.latest {
            ui.label(format!("Statistical release {} ({} days old): approval {}%, needs {}%, debt {}m, daily output {}m.",date(latest.day),w.day.units()-latest.day.units(),latest.approval,latest.needs,latest.debt.0,latest.daily_output.0));
        } else {
            ui.label("No statistical release yet. The first report is due at a political/statistical review; missing observations are not zero.");
        }
        ui.label("Foreign treasury accounts, household finances, council deliberations and AI decision logs are outside your government's information view.");
        ui.label("Current public legislative seats");
        let definition = self.content.country(&self.selected).expect("country");
        for party in &definition.parties {
            ui.label(format!("{}: {} seats", party.name, report.seats[&party.id]));
        }
        true
    }
    pub(crate) fn policies(&mut self, ui: &mut egui::Ui) {
        if self.foreign_report(ui) {
            return;
        }

        ui.heading("Policies & implementation");
        ui.label("Compare a commitment, check its route and cash cost, then approve. The effect starts after implementation completes.");
        egui::ComboBox::from_label("Program")
            .selected_text(&self.content.policy(&self.policy).expect("policy").name)
            .show_ui(ui, |ui| {
                for p in &self.content.policies {
                    if ui
                        .selectable_value(&mut self.policy, p.id.clone(), &p.name)
                        .changed()
                    {
                        self.value = p.min;
                    }
                }
            });
        let p = self.content.policy(&self.policy).expect("policy").clone();
        self.value = self.value.clamp(p.min, p.max);
        if p.min != p.max {
            ui.add(egui::Slider::new(&mut self.value, p.min..=p.max).text(
                if self.policy == "income_tax" {
                    if self.content.income_taxes.is_some() {
                        "standard marginal %"
                    } else {
                        "% of wages"
                    }
                } else {
                    "% of annual GDP"
                },
            ));
        }
        ui.label(&p.description);
        ui.small(format!("Affected groups: {}", p.groups));
        let Some(w) = &self.world else {
            ui.label("Begin a mandate to preview policy feasibility.");
            return;
        };
        let c = &w.countries[&self.selected];
        ui.label(format!(
            "Operating levels: {} {}% · services {}% GDP · welfare {}% GDP",
            if self.content.income_taxes.is_some() {
                "standard income-tax rate"
            } else {
                "income tax"
            },
            c.tax,
            c.services,
            c.welfare
        ));
        ui.label(format!(
            "Domestic capacity: energy {}% · food {}% · administration {}%",
            c.energy_capacity, c.food_capacity, c.administration
        ));
        if self.selected != w.player {
            ui.label("Foreign government: select your own country to issue commands.");
            return;
        }
        technologies::show(ui, &self.content, w, &self.policy);
        if let Some(law) = legislation::requirements(ui, &self.content, w, &self.policy, self.value)
        {
            self.inspect_required_law(law);
            return;
        }
        if self.policy == "income_tax" {
            income_taxes::show(ui, &self.content, w, Some(self.value));
        }
        let mut prepare_funding = false;
        match w.preview(&self.content, &self.selected, &self.policy, self.value) {
            Ok(preview) => {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.strong("Decision preview · forecast");
                    ui.label(format!(
                        "Total commitment cost: {}m · available national cash: {}m · delivery: {} days · annual consolidated net expenditure change: {:+}m",
                        preview.cost.0, c.available_cash().0, preview.delay.units(), preview.annual_budget_change.0
                    ));
                    if self.policy == "coalition" {
                        ui.label("Authority: Direct governing negotiation; backing changes after delivery.");
                    } else { ui.label(format!("Authority: {}", preview.route)); }
                    ui.label(format!("Paid upfront {}m; reserve {}m until consent in {} days. Reserved money cannot fund other obligations.",preview.upfront_payment.0,preview.cost.0-preview.upfront_payment.0,preview.consent_delay.units()));
                    ui.strong("Direct household income change after delivery · forecast m/day");
                    for impact in &preview.household_impacts {ui.label(format!("{}: {:+}m",impact.group,impact.daily_disposable_change.0));}
                    ui.label(preview.explanation);
                    if let Ok(Some(plan)) = w.construction_material_plan(&self.content, Viewer::Government(w.player.clone()), &self.selected, &self.policy) {
                        production::material_hint(ui, &plan);
                    }
                });
                if ui
                    .button(
                        RichText::new(if preview.consent_delay.units() == 0 {
                            "Authorize and fund commitment"
                        } else {
                            "Propose and reserve funds"
                        })
                        .color(MINT),
                    )
                    .clicked()
                {
                    self.issue(Action::Enact {
                        policy: self.policy.clone(),
                        value: self.value,
                    });
                }
            }
            Err(e) => {
                ui.colored_label(Color32::LIGHT_YELLOW, format!("Cannot approve: {e}"));
                let definition = self.content.country(&self.selected).expect("country");
                if w.governing_rules(&self.content, &self.selected)
                    .expect("government")
                    .check(c, self.policy.as_str(), self.value)
                    .is_err()
                    && self.content.policy(&"coalition".into()).is_some()
                    && ui.button("Review governing-support agreement").clicked()
                {
                    self.policy = "coalition".into();
                    self.value = self
                        .content
                        .policy(&"coalition".into())
                        .expect("policy")
                        .min;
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
                    self.tab = Tab::Treasury;
                }
            }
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
        ui.separator();
        if let Some(w) = &self.world
            && let Some(action) = self.undertaking_panel.show(ui, &self.content, w)
        {
            self.issue(action);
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
            return;
        }
        ui.heading("Committed programs");
        if let Some(w) = &self.world {
            let c = &w.countries[&self.selected];
            if c.projects.is_empty() {
                ui.label("No programs in implementation.");
            }
            for project in &c.projects {
                let progress = w.day.units().saturating_sub((project.start_day).units()) as f32
                    / ((project.due_day).units() - (project.start_day).units()) as f32;
                ui.label(format!(
                    "{} · level {} · committed {}m · due {}",
                    project.policy,
                    project.value,
                    project.cost.0,
                    date(project.due_day)
                ));
                ui.label(format!(
                    "Stage {:?} · reserved {}m · consent {}",
                    project.stage,
                    project.reserved.0,
                    date(project.consent_day)
                ));
                ui.add(egui::ProgressBar::new(progress).show_percentage());
            }
        }
    }
    pub(crate) fn society(&mut self, ui: &mut egui::Ui) {
        if self.foreign_report(ui) {
            return;
        }

        if let Some(world) = &self.world {
            consumption::show(ui, &self.content, world, &self.selected);
            self.social_panel
                .show(ui, &self.content, world, &self.selected);
            demographics::show(
                ui,
                &self.content,
                world,
                &self.selected,
                Viewer::Government(world.player.clone()),
            );
        }
        ui.heading("Households, employment & needs");
        ui.label("Groups partition population and household cash without duplication. Profiles, employment responses and baskets are authored gameplay assumptions; group totals reconcile to national accounts.");
        let Some(w) = &self.world else {
            ui.label("Begin a mandate and advance a day to inspect household outcomes.");
            return;
        };
        let c = &w.countries[&self.selected];
        let d = self.content.country(&self.selected).expect("country");
        if w.day == self.content.start_day().expect("validated bookmark") {
            ui.label("Opening state: advance one day for realized income, baskets and delivery.");
        } else {
            match living_standards(&c.households) {
                Ok(indicators) => {
                    ui.strong(format!(
                        "Realized household indicators · {} · daily flows",
                        date(w.day)
                    ));
                    let total = indicators.population.0.max(1) as f64;
                    ui.horizontal_wrapped(|ui| {
                        metric(
                            ui,
                            "Population in groups with income below basket",
                            format!(
                                "{:.1}%",
                                indicators.income_below_basket.0 as f64 * 100.0 / total
                            ),
                        );
                        metric(
                            ui,
                            "Population in groups with food below 90%",
                            format!(
                                "{:.1}%",
                                indicators.food_below_target.0 as f64 * 100.0 / total
                            ),
                        );
                        metric(
                            ui,
                            "Group-mean income Gini · 0–1",
                            indicators.group_mean_gini_bps.map_or_else(
                                || "Undefined".into(),
                                |gini| format!("{:.3}", f64::from(gini.units()) / 10000.0),
                            ),
                        );
                    });
                    ui.label(format!("Disposable income {}m/day · essential basket {}m/day · remaining household cash {}m.", indicators.disposable_income.0, indicators.essential_basket.0, indicators.cash.0));
                    ui.small("These are disjoint group means, not individual poverty estimates. Savings can fund a basket when daily income is low; sufficient income does not guarantee food supply. The Gini excludes inequality within groups and is undefined when total income is zero or group means cannot be represented.");
                    income_distribution::show(ui, &self.content, w, &self.selected);
                }
                Err(error) => {
                    ui.colored_label(Color32::LIGHT_YELLOW, error);
                }
            }
        }
        ui.scope(|ui| {
            ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
            egui::ScrollArea::horizontal()
                .id_salt(("household_table_scroll", self.selected.0.as_str()))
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
                            ui.strong(label);
                        }
                        ui.end_row();
                        for (h, definition) in c.households.iter().zip(&d.households) {
                            for value in [
                                definition.name.clone(),
                                h.population.0.to_string(),
                                format!("{} / {}", h.employed.0, h.working_age.0),
                                h.cash.0.to_string(),
                                (h.income.0 - h.tax.0).to_string(),
                                h.basket_cost.0.to_string(),
                                if h.basket_cost.0 > 0 {
                                    format!(
                                        "{:.0}",
                                        (h.income.0 - h.tax.0) as f64 * 100.0
                                            / h.basket_cost.0 as f64
                                    )
                                } else {
                                    "Unavailable".into()
                                },
                                if h.basket_cost.0 > 0 {
                                    format!("{:.1}", h.cash.0 as f64 / h.basket_cost.0 as f64)
                                } else {
                                    "Unavailable".into()
                                },
                                h.food_coverage.to_string(),
                                h.approval.to_string(),
                                h.arrears.0.to_string(),
                            ] {
                                ui.label(value);
                            }
                            ui.end_row();
                        }
                    });
                });
        });
        ui.small("Income/basket compares realized daily income after tax to the modeled essential basket. Cash/basket is the remaining cash buffer at today's basket cost, ignoring future income and price changes.");
        ui.separator();
        ui.label(format!(
            "Cash reconciliation: groups {}m = household sector {}m. Population: {} = national {}.",
            c.households.iter().map(|h| h.cash.0).sum::<i64>(),
            c.accounts.households.0,
            c.households.iter().map(|h| h.population.0).sum::<u64>(),
            c.population.0
        ));
        ui.label("Welfare targets transfer-dependent households (80%) and working households (20%). Service payments go to public-service households. Private income follows the country's authored profile. Taxes are paid from each group's cash; consumption is limited by affordability and food supply.");
        for (h, definition) in c.households.iter().zip(&d.households) {
            if h.food_coverage < 90 {
                ui.colored_label(Color32::LIGHT_YELLOW,format!("{}: food delivery {}%. Compare welfare, wage-tax changes and domestic food capacity; inspect cash and arrears.",definition.name,h.food_coverage));
            }
        }
    }
    pub(crate) fn treasury(&mut self, ui: &mut egui::Ui) {
        if self.foreign_report(ui) {
            return;
        }

        ui.heading("Treasury & accounts");
        ui.label("Money: millions of constant-2000 USD-equivalent game credits. Annual GDP is an opening calibration; receipts and payments below are realized daily flows.");
        let Some(w) = &self.world else {
            ui.label("Begin a mandate to inspect accounts.");
            return;
        };
        let c = &w.countries[&self.selected];
        ui.horizontal_wrapped(|ui| {
            metric(
                ui,
                "Available national cash",
                format!("{}m", c.available_cash().0),
            );
            metric(ui, "Public debt", format!("{}m", c.debt.0));
            metric(ui, "Unpaid public obligations", format!("{}m", c.arrears.0));
            metric(
                ui,
                "Last-day fiscal balance",
                format!(
                    "{:+}m",
                    c.report.revenue.0 - c.report.spending.0 - c.report.interest.0
                ),
            );
        });
        ui.small(format!("Public cash {}m includes reserved policy capital {}m, protected local funds {}m and retained cash {}m. Only available national cash can fund a new decision.",c.accounts.treasury.0,c.committed_cash.0,c.regional_protected_cash().0,c.retained_cash().0));
        let lending_action = financing::show(ui, &self.content, w, &mut self.money);
        let d = self
            .content
            .country(&self.selected)
            .expect("country")
            .clone();
        if funding::show(ui, &self.content, w, self.money, &mut self.funding_chart) {
            self.policy = "coalition".into();
            self.value = self
                .content
                .policy(&"coalition".into())
                .expect("coalition policy")
                .min;
            self.tab = Tab::Policies;
        }
        if income_taxes::show(ui, &self.content, w, None) {
            self.policy = "income_tax".into();
            self.value = c.tax;
            self.tab = Tab::Policies;
        }
        let mut compare = None;
        let cash_action = match self.cash_management.show(ui, &self.content, w) {
            Some(cash_management::Choice::Command(action)) => Some(action),
            Some(cash_management::Choice::Compare { policy, value }) => {
                compare = Some((policy, value));
                None
            }
            None => None,
        };
        let reserve_action = reserves::show(ui, &self.content, w);
        let budget_action = self.fiscal_panel.show(ui, &self.content, w);
        let mut finance_action = cash_action
            .or(reserve_action)
            .or(budget_action)
            .or(lending_action);
        if self.content.finance.is_none() {
            ui.horizontal_wrapped(|ui| {
                ui.label("Principal (m)");
                ui.add(
                    egui::DragValue::new(&mut self.money)
                        .range(1..=d.gdp.units() / 10)
                        .speed((d.gdp.units() / 10000).max(1) as f64),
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
        ui.separator();
        if c.subnational.is_some() {
            ui.label("Public cash and execution consolidate national and local accounts. National availability excludes regional entitlements, accepted local grants and pending grant escrow.");
            ui.small("Frozen forecasts project current purchasing rates; regional grant term records show their finite end dates separately. The funding outlook uses national cash flow after local tax entitlements.");
        }
        egui::Grid::new("accounts")
            .striped(true)
            .min_col_width(180.0)
            .show(ui, |ui| {
                for (name, value) in [
                    (
                        if c.subnational.is_some() {
                            "Consolidated public cash"
                        } else {
                            "Treasury cash"
                        },
                        c.accounts.treasury.0,
                    ),
                    ("Reserved policy capital", c.committed_cash.0),
                    ("Available treasury", c.available_cash().0),
                    ("Household cash", c.accounts.households.0),
                    ("Business cash", c.accounts.firms.0),
                    ("External counterpart cash", c.accounts.external.0),
                    ("Public debt principal", c.debt.0),
                    ("Accrued unpaid obligations", c.arrears.0),
                    ("Last-day tax receipts", c.report.revenue.0),
                    ("Last-day public payments", c.report.spending.0),
                    ("Last-day interest paid", c.report.interest.0),
                    (
                        "Daily fiscal balance",
                        c.report.revenue.0 - c.report.spending.0 - c.report.interest.0,
                    ),
                ] {
                    ui.label(name);
                    ui.monospace(format!("{value}m"));
                    ui.end_row();
                }
                if c.subnational.is_some() {
                    ui.label("Protected local funds / escrow");
                    ui.monospace(format!("{}m", c.regional_protected_cash().0));
                    ui.end_row();
                }
            });
        ui.separator();
        let plan = &c.budget;
        ui.strong(format!(
            "Fiscal period {} to {} · opening forecast vs execution",
            date(plan.start_day),
            date(plan.end_day)
        ));
        ui.label(format!("Revenue realized {}m / opening forecast {}m to date ({:+}m variance). Payments {}m · capital {}m · net financing {}m.",plan.revenue.0,plan.expected_revenue(w.day),plan.revenue.0-plan.expected_revenue(w.day),plan.payments.0,plan.capital.0,plan.borrowing.0-plan.principal_repaid.0));
        ui.label(format!(
            "Opening forecast closing cash {}m. Cash reconciliation now {}m = treasury {}m.",
            plan.forecast_closing_cash(),
            plan.expected_cash(),
            c.accounts.treasury.0
        ));
        if let Some(exports) = plan.industrial_exports {
            ui.label(format!("Industrial asset sale receipts: {}m, separate from tax revenue and forecast income.",exports.0));
        }
        let latest = c.forecast_for_content(&d, &self.content);
        let rate = latest.interest_accrual.as_ref().map_or_else(
            || format!("{}m/day", latest.daily_interest.0),
            |i| {
                format!(
                    "{:.4}m/day mean; {}m due tomorrow including carry",
                    i.average_per_day(),
                    latest.daily_interest.0
                )
            },
        );
        ui.label(format!("Current no-shock run rate: revenue {}m/day, spending {}m/day, interest {rate}. It excludes pending programs and new financing; forecasts are not spendable money.",latest.daily_revenue.0,latest.daily_spending.0));
        ui.small("Forecast differences reflect supply shocks, rounded tax collection, policy changes and cash-constrained private income. Arrears and capital payments are shown separately.");
        egui::CollapsingHeader::new("Closed fiscal periods").show(ui, |ui| {
            for review in c.budget_reviews.iter().rev() {
                if let Some(exports) = review.period.industrial_exports {
                    ui.label(format!(
                        "Industrial asset sale receipts {}m (separate from taxes)",
                        exports.0
                    ));
                }
                ui.label(format!(
                    "{}: revenue {}m, payments {}m, capital {}m, closing cash {}m, arrears {}m",
                    date(review.period.end_day),
                    review.period.revenue.0,
                    review.period.payments.0,
                    review.period.capital.0,
                    review.closing_cash.0,
                    review.arrears.0
                ));
            }
        });
        ui.small(format!("Reconciliation: sector cash {}m = opening {}m. External debt uses explicit principal records and 4% annual interest. Borrowing ceiling: {}m.",c.accounts.total(),c.opening_money.0,d.gdp.units()*3/2));
        ui.separator();
        ui.checkbox(
            &mut self.show_ledger,
            "Show recent ledger (30-day retention)",
        );
        let w = self.world.as_ref().expect("world");
        let c = &w.countries[&self.selected];
        ui.strong("Physical accounts · last day · modeled basket/energy units");
        ui.label(format!(
            "Energy: produced {} + imported {} → used {} + inventory {}",
            c.report.energy_produced,
            c.report.energy_imported,
            c.report.energy_used,
            c.energy_stock
        ));
        ui.label(format!(
            "Food: produced {} + imported {} → consumed {} + spoiled {} + inventory {}",
            c.report.food_produced,
            c.report.food_imported,
            c.report.food_consumed,
            c.report.food_lost,
            c.food_stock
        ));
        ui.small("Daily stock reconciliation also includes the previous day's inventory. Imports are limited to 25% of energy need and 35% of food need, and require business cash.");
        if self.show_ledger {
            for e in w
                .ledger
                .iter()
                .rev()
                .filter(|e| e.country == self.selected)
                .take(150)
            {
                ui.label(format!(
                    "{} · {:?} → {:?} · {}m · {}",
                    date(e.day),
                    e.from,
                    e.to,
                    e.amount.0,
                    e.reason
                ));
            }
        }
        let w = self.world.as_ref().expect("world");
        ui.separator();
        ui.heading("Businesses, industry & markets");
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
    pub(crate) fn politics(&mut self, ui: &mut egui::Ui) {
        party_preferences::show_reference(ui, &self.content, &self.selected);
        if self.foreign_report(ui) {
            return;
        }

        if let Some(world) = &self.world {
            governing_institutions::show(ui, &self.content, world);
            executive_identity::show(ui, &self.content, world);
        }
        if let Some(world) = &self.world
            && let Some(action) = self.legislation_panel.show(ui, &self.content, world)
        {
            self.issue(action);
        }
        let d = self
            .content
            .country(&self.selected)
            .expect("country")
            .clone();
        ui.heading("Institutions & political survival");
        let regime = self
            .world
            .as_ref()
            .and_then(|world| world.governing_regime(&self.content, &self.selected).ok())
            .unwrap_or(&d.regime);
        let government = self
            .world
            .as_ref()
            .and_then(|world| world.governing_rules(&self.content, &self.selected).ok())
            .unwrap_or(&d.government);
        ui.label(format!(
            "{} · {}\n{}",
            d.name,
            regime.label(),
            government.label()
        ));
        ui.label("All seats, political preferences and election cycles are scenario approximations. The 100-seat assembly is a game abstraction; it is not a historical parliament.");
        let c = self.world.as_ref().map(|w| &w.countries[&self.selected]);
        if let Some(c) = c {
            ui.label(format!(
                "Executive: {}\nApproval {}% · legislative support {} · elite backing {}",
                c.executive, c.approval, c.legislative_support, c.elite_support
            ));
            ui.label(format!(
                "Council/cadre backing {} · confidence warnings {} / 3 · leadership review {}",
                c.council_support,
                c.confidence_crises,
                c.next_leadership_review
                    .map(date)
                    .unwrap_or_else(|| "None scheduled".into())
            ));
            ui.label(format!(
                "Next election: {}",
                c.next_election.map(date).unwrap_or_else(|| {
                    "No competitive election; elite coalition reviewed monthly".into()
                })
            ));
        } else {
            ui.label(format!(
                "Bookmark executive: {} ({})",
                d.executive, d.office
            ));
        }
        ui.separator();
        egui::Grid::new("parties").striped(true).show(ui, |ui| {
            for label in [
                "Party / governing body",
                "Bookmark leader",
                "Authored ideology",
                "Seats",
            ] {
                ui.strong(label);
            }
            ui.end_row();
            for p in &d.parties {
                let ruling = c.map_or(p.id == d.ruling_party, |c| p.id == c.ruling_party);
                ui.label(format!(
                    "{}{}",
                    if ruling { "Governing: " } else { "" },
                    p.name
                ));
                ui.label(&p.leader);
                ui.label(&p.ideology);
                ui.monospace(c.map_or(p.seats, |c| c.seats[&p.id]).to_string());
                ui.end_row();
            }
        });
        if let Some(world) = &self.world {
            party_preferences::show_owned(ui, &self.content, world);
        }
        if c.is_some()
            && self.content.policy(&"coalition".into()).is_some()
            && ui.button("Review governing-support agreement").clicked()
        {
            self.policy = "coalition".into();
            self.value = self
                .content
                .policy(&"coalition".into())
                .expect("policy")
                .min;
            self.tab = Tab::Policies;
        }
        ui.separator();
        ui.label("Authority thresholds are content-defined. Parliamentary support can trigger an early confidence election after three weak monthly reviews. Party councils review cadre backing; royal councils can block a spending expansion above 4 GDP points without 65 backing. Consent is rechecked before construction. Country play continues after leadership changes.");
        ui.label("Cohort needs, disposable income, taxes, employment and funded services affect opinion. Parliamentary support, elite backing and council backing are distinct. Seat allocation, succession and preferences remain scenario approximations.");
        if let Some(world) = &self.world
            && let Some(action) = self.cabinet_panel.show(ui, &self.content, world)
        {
            self.issue(action);
        }
        if let Some(world) = &self.world
            && let Some(action) = self.subnational_panel.show(ui, &self.content, world)
        {
            self.issue(action);
        }
        if let Some(world) = &self.world
            && let Some(action) = elections::show(ui, &self.content, world)
        {
            self.issue(action);
        }
        if let Some(world) = &self.world
            && let Some(action) = self.constitution_panel.show(ui, &self.content, world)
        {
            self.issue(action);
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
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.help.reference, false, "First mandate walkthrough");
            ui.selectable_value(&mut self.help.reference, true, "Search game reference");
        });
        ui.separator();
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
            return;
        }
        ui.heading("Learn your first mandate");
        for (title, text) in [
            (
                "1. Read the situation",
                "Start paused. Advance one day, then inspect energy/food delivery and the daily fiscal balance. Countries with shortages need supply investment; cash-poor governments need a financing plan.",
            ),
            (
                "2. Fund a feasible decision",
                "Policies show the legal route, upfront payment and implementation delay. Energy and food programs expand supply; modernization improves collection and service delivery. Budget levels change annual spending obligations, with payment every day.",
            ),
            (
                "3. Watch delivery",
                "Advance time. A funded commitment takes 30–180 base days plus consent and administrative delays. Completion appears in the Chronicle. Supply shocks may still disrupt delivery. Imports are bounded and paid from business cash.",
            ),
            (
                "4. Balance competing needs",
                "Higher wage tax improves revenue but reduces household disposable income. Services and welfare support living standards but require cash. Loans supply real external funds at 4% interest; an exhausted treasury creates arrears and reduces delivery.",
            ),
            (
                "5. Maintain authority",
                "Competitive systems require legislative support; single-party, military, royal, personalist and religious governments require elite backing. Negotiate support during gridlock. Elections and leadership changes continue your country campaign.",
            ),
            (
                "6. Complete the review",
                "At the five-year review, meet food and energy needs at 90%, approval at 50%, zero arrears and debt no more than opening GDP. The sandbox continues whether the objective is met or missed.",
            ),
            (
                "Controls & recovery",
                "Default controls: Space pauses/plays, F5 saves, F9 loads, N advances to an important event and F1 opens rebindable controls/scaling. A monthly autosave is written inside saves with a country, scenario and content-specific filename. Use Inspect recovery snapshots to review and restore validated primary, pending or backup files while preserving originals. Map markers and the country directory select an inspection context. Only your own government's commands are authorized.",
            ),
            (
                "Content scope",
                "Inspect the loaded pack description and source records below. Historical facts and authored approximations are labeled separately. Land outlines show geography only. This initial game does not yet implement warfare, detailed diplomacy, full historical coverage or regional service networks.",
            ),
        ] {
            ui.strong(title);
            ui.label(text);
            ui.add_space(8.0);
        }
        ui.strong(format!(
            "{} · {} countries · bookmark {}",
            self.content.name,
            self.content.countries.len(),
            self.content.start
        ));
        ui.label(&self.content.description);
        ui.label(format!(
            "Content {} · hash {:016x} · rules {}",
            self.content.id,
            self.content.hash(),
            self.content.rules
        ));
    }
}
fn metric(ui: &mut egui::Ui, label: &str, value: String) {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_min_width(140.0);
        ui.label(RichText::new(label).color(MUTED).small());
        ui.label(RichText::new(value).size(19.0).strong());
    });
}
fn sparkline(ui: &mut egui::Ui, history: &[Observation]) {
    ui.small("Monthly approval trend · 0–100%");
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width().min(650.0), 60.0),
        egui::Sense::hover(),
    );
    let points: Vec<_> = history
        .iter()
        .enumerate()
        .map(|(i, o)| {
            egui::pos2(
                rect.left() + i as f32 / (history.len().max(2) - 1) as f32 * rect.width(),
                rect.bottom() - o.approval as f32 / 100.0 * rect.height(),
            )
        })
        .collect();
    ui.painter().line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(1.0_f32, MUTED),
    );
    if points.len() > 1 {
        ui.painter()
            .add(egui::Shape::line(points, Stroke::new(2.0_f32, MINT)));
    }
}
