//! Elections: the countdown, polls, the campaign, coalition talks and election night.
//! Closed systems see their own version: the congress, the council or the arranged vote.
//! A child of the politics panel, which lends its gauges and reason lists.
use super::*;

#[derive(Default)]
pub(super) struct Polls {
    /// Region picked on the map of battlegrounds.
    region: usize,
    /// Message being prepared.
    issue: Option<Issue>,
    attack: bool,
    /// The locked drawer of the interior ministry.
    dirty: bool,
    /// Promise being weighed.
    pub(super) promise: Option<LawCategory>,
    /// Which past result is on show, newest first.
    night: usize,
    /// Which chamber is on show.
    house: usize,
}
pub(super) fn order(order: PartyOrder) -> StrategyAction {
    act(PoliticsOrder::Party(order))
}
/// One colour per party, stable while the party lives and told apart from the others.
/// Colours that voters already know these parties by.
fn house_color(party: &str) -> Option<Color32> {
    let red = Color32::from_rgb(206, 72, 70);
    let blue = Color32::from_rgb(74, 124, 204);
    let green = Color32::from_rgb(92, 160, 84);
    let gold = Color32::from_rgb(222, 180, 74);
    Some(match party {
        "USA:republican" | "DEU:spd" | "GBR:labour" | "RUS:cprf" | "BRA:pt" | "ITA:ds"
        | "TUR:mhp" | "CAN:liberal" => red,
        "USA:democratic" | "GBR:conservative" | "FRA:rpr" | "BRA:psdb" | "ZAF:dp" | "ITA:fi"
        | "TUR:dsp" | "KOR:gnp" | "CAN:pc" => blue,
        "DEU:greens" | "ZAF:anc" | "ITA:lega" | "KOR:ncnp" | "CAN:reform" => green,
        "DEU:fdp" | "GBR:libdem" | "TUR:anap" | "KOR:uld" => gold,
        "DEU:cdu" => Color32::from_rgb(98, 98, 104),
        "FRA:ps" => Color32::from_rgb(214, 104, 128),
        "IND:bjp" | "CAN:ndp" => Color32::from_rgb(228, 142, 62),
        "IND:inc" | "CAN:bq" => Color32::from_rgb(88, 166, 200),
        _ => return None,
    })
}
pub(in crate::grand) fn party_color(p: &Polity, party: &PartyId) -> Color32 {
    const SPARE: [Color32; 7] = [
        Color32::from_rgb(143, 124, 196),
        Color32::from_rgb(92, 168, 160),
        Color32::from_rgb(196, 128, 84),
        Color32::from_rgb(190, 110, 150),
        Color32::from_rgb(128, 150, 92),
        Color32::from_rgb(120, 190, 214),
        Color32::from_rgb(206, 196, 120),
    ];
    // Founders choose first; everybody else is told apart from them.
    let picked = |x: &Party| x.color.map(|c| super::founding::SWATCHES[usize::from(c)]);
    if let Some(color) = p.party(party).and_then(picked) {
        return color;
    }
    let mut used: Vec<Color32> = p.parties.iter().filter_map(picked).collect();
    for x in p.parties.iter().filter(|x| x.color.is_none()) {
        let first = house_color(&x.id.0).unwrap_or(match (x.economy, x.society) {
            (..=-45, _) => Color32::from_rgb(176, 44, 44),
            (-44..=-12, _) => Color32::from_rgb(214, 86, 84),
            (-11..=14, ..=20) => Color32::from_rgb(222, 180, 74),
            (_, 55..) => Color32::from_rgb(120, 96, 164),
            _ => Color32::from_rgb(82, 132, 206),
        });
        let color = std::iter::once(first)
            .chain(SPARE)
            .find(|c| !used.contains(c))
            .unwrap_or(MUTED);
        if x.id == *party {
            return color;
        }
        used.push(color);
    }
    Color32::from_rgb(162, 160, 150)
}
fn office_icon(office: ElectedOffice) -> &'static str {
    match office {
        ElectedOffice::Presidency => "star",
        ElectedOffice::Lower => "bank",
        ElectedOffice::Upper => "scales",
        ElectedOffice::Circle => "users_four",
        ElectedOffice::Regional => "map_pin",
    }
}
fn issue_icon(issue: Issue) -> &'static str {
    match issue {
        Issue::Economy => "coins",
        Issue::Services => "first_aid",
        Issue::Order => "shield_star",
        Issue::Nation => "globe",
        Issue::Honesty => "scales",
        Issue::Change => "wind",
    }
}
fn share(v: i32) -> String {
    format!("{:.1}%", v as f32 / 10.0)
}
fn points(v: i32) -> String {
    if v == 0 {
        return "0.0".into();
    }
    format!("{:+.1}", v as f32 / 10.0).replace('-', "−")
}
/// What the vote is called here.
pub(super) fn contest_name(p: &Polity, office: ElectedOffice) -> String {
    let house = |kind| {
        p.chambers
            .iter()
            .find(|c| c.kind == kind)
            .map(|c| c.name.clone())
    };
    match office {
        ElectedOffice::Presidency => "Presidential election".into(),
        ElectedOffice::Lower => house(ChamberKind::Lower)
            .or_else(|| p.chambers.first().map(|c| c.name.clone()))
            .unwrap_or_else(|| office.label().into()),
        ElectedOffice::Upper => house(ChamberKind::Upper).unwrap_or_else(|| office.label().into()),
        ElectedOffice::Circle => gathering_name(&p.regime).into(),
        ElectedOffice::Regional => "Regional elections".into(),
    }
}
/// A signed list of reasons behind a percentage.
pub(super) fn odds_tip(ui: &mut Ui, title: &str, odds: i32, reasons: &Reasons) {
    let lines: Vec<(String, String, Color32)> = reasons
        .iter()
        .map(|(l, v)| {
            (
                l.clone(),
                theme::signed(i64::from(*v)),
                sign_color(i64::from(*v)),
            )
        })
        .collect();
    breakdown(ui, title, (format!("{odds}%"), grade(odds, 40, 55)), &lines);
}
/// Seats as dots around a half circle, from the left of the house to the right.
pub(super) fn house(ui: &mut Ui, content: &Content, world: &World, p: &Polity, c: &Chamber) {
    let me = &world.player;
    let governing = &world.player_country().coalition;
    let mut benches: Vec<&Bench> = c.benches.iter().filter(|b| b.seats > 0).collect();
    benches.sort_by_key(|b| {
        let x = p.party(&b.party);
        (
            x.map_or(1_000, |x| x.economy + x.society / 2),
            b.party.clone(),
        )
    });
    // Large houses share dots, at least one for every bench.
    let per = (c.seats + 219) / 220;
    let dots: Vec<(usize, i32)> = benches
        .iter()
        .enumerate()
        .map(|(i, b)| (i, ((b.seats + per / 2) / per).max(1)))
        .collect();
    let total: i32 = dots.iter().map(|(_, n)| n).sum();
    let width = ui.available_width().min(430.0);
    let height = width * 0.5 + 6.0;
    let (outer, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    let origin = Pos2::new(outer.center().x, outer.bottom() - 8.0);
    let radius = width / 2.0 - 8.0;
    let rows = ((total as f32 / 22.0).ceil() as usize).clamp(3, 8);
    let radii: Vec<f32> = (0..rows)
        .map(|r| radius * (0.48 + 0.52 * r as f32 / (rows - 1) as f32))
        .collect();
    let length: f32 = radii.iter().sum();
    let mut seats: Vec<(f32, Pos2)> = vec![];
    let mut left = total;
    for (i, r) in radii.iter().enumerate() {
        let n = if i + 1 == rows {
            left
        } else {
            ((total as f32 * r / length).round() as i32).min(left)
        };
        left -= n;
        for k in 0..n {
            let angle = PI * (1.0 - (k as f32 + 0.5) / n as f32);
            seats.push((angle, origin + Vec2::new(angle.cos(), -angle.sin()) * *r));
        }
    }
    seats.sort_by(|a, b| b.0.total_cmp(&a.0));
    let dot = (radius * 0.52 / (rows - 1) as f32 * 0.40).clamp(2.2, 8.0);
    let mut seat = seats.iter();
    let mut hovered = None;
    let pointer = response.hover_pos();
    for (i, n) in &dots {
        let b = benches[*i];
        let color = party_color(p, &b.party);
        let inside = governing.contains(&b.party);
        for _ in 0..*n {
            let Some((_, at)) = seat.next() else { break };
            if inside {
                ui.painter().circle_filled(*at, dot + 1.2, BRASS_BRIGHT);
                ui.painter().circle_filled(*at, dot + 0.4, INK);
            }
            ui.painter()
                .circle_filled(*at, if inside { dot - 0.4 } else { dot }, color);
            if pointer.is_some_and(|at2| at2.distance(*at) < dot + 2.0) {
                hovered = Some(b);
            }
        }
    }
    let held: i32 = governing.iter().map(|x| c.seats_of(x)).sum();
    let short = c.majority() - held;
    ui.painter().text(
        origin - Vec2::new(0.0, radius * 0.17),
        Align2::CENTER_CENTER,
        held,
        display(30.0),
        if short <= 0 { GOOD } else { BAD },
    );
    line(
        ui.painter(),
        origin,
        Align2::CENTER_CENTER,
        &if short <= 0 {
            format!("of {} · majority {}", c.seats, c.majority())
        } else {
            format!("of {} · {short} short", c.seats)
        },
        body(12.5),
        MUTED,
        radius * 0.92,
    );
    if let Some(b) = hovered {
        response.on_hover_text(format!(
            "{} · {} of {} seats",
            world.party_name(content, me, &b.party),
            b.seats,
            c.seats
        ));
    }
}
/// Benches as a list: colour, name, seats and any change since the last vote.
fn bench_rows(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    p: &Polity,
    benches: &[Bench],
    before: Option<&[Bench]>,
) {
    let me = &world.player;
    let coalition = &world.player_country().coalition;
    let mut list: Vec<(&PartyId, i32, i32)> = benches
        .iter()
        .map(|b| {
            let old = before
                .and_then(|list| list.iter().find(|x| x.party == b.party))
                .map_or(0, |x| x.seats);
            (&b.party, b.seats, b.seats - old)
        })
        .collect();
    for old in before.unwrap_or_default() {
        if !benches.iter().any(|b| b.party == old.party) {
            list.push((&old.party, 0, -old.seats));
        }
    }
    for (party, seats, change) in list {
        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 21.0), Sense::hover());
        let painter = ui.painter();
        let y = rect.center().y;
        painter.circle_filled(Pos2::new(rect.left() + 8.0, y), 5.5, party_color(p, party));
        let mut right = rect.right() - 2.0;
        if before.is_some() {
            painter.text(
                Pos2::new(right, y),
                Align2::RIGHT_CENTER,
                if change == 0 {
                    "=".into()
                } else {
                    theme::signed(i64::from(change))
                },
                bold(13.0),
                sign_color(i64::from(change)),
            );
            right -= 44.0;
        }
        let number = painter.text(
            Pos2::new(right, y),
            Align2::RIGHT_CENTER,
            seats,
            bold(14.0),
            PARCHMENT,
        );
        line(
            painter,
            Pos2::new(rect.left() + 20.0, y),
            Align2::LEFT_CENTER,
            &world.party_name(content, me, party),
            if coalition.contains(party) {
                bold(13.5)
            } else {
                body(13.5)
            },
            if world.player_country().ruling_party == *party {
                BRASS_BRIGHT
            } else {
                PARCHMENT
            },
            number.left() - rect.left() - 26.0,
        );
    }
}
impl Polls {
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        p: &Polity,
    ) -> Option<Outcome> {
        let mut outcome = None;
        countdown(ui, world, p);
        if p.regime.competitive() {
            outcome = talks(ui, content, world, p).or(outcome);
            outcome = dispute(ui, content, world, p).or(outcome);
            if let Some(c) = &p.elections.campaign {
                outcome = self.campaign(ui, content, world, p, c).or(outcome);
            }
            theme::section(ui, "Opinion polls");
            polls(ui, content, world, p);
            outcome = self.regions(ui, content, world, p).or(outcome);
            self.houses(ui, content, world, p);
            self.nights(ui, content, world, p);
            theme::section(ui, "Rules of the game");
            commission(ui, p);
            let mut tools = vec![(PartyOrder::Commission, "Fund the commission", "scales")];
            if world.deciding_office(&world.player) == Some(ElectedOffice::Lower) {
                tools.push((PartyOrder::Dissolve, "Call an early election", "calendar"));
            }
            if p.regime == Regime::Parliamentary {
                tools.push((
                    PartyOrder::Confidence,
                    "Ask for a vote of confidence",
                    "gavel",
                ));
            }
            outcome = buttons(ui, content, world, &tools).or(outcome);
        } else {
            outcome = gathering(ui, content, world, p).or(outcome);
            self.houses(ui, content, world, p);
            self.nights(ui, content, world, p);
        }
        outcome
    }

    // ---- The campaign ----------------------------------------------------------------

    fn campaign(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        p: &Polity,
        c: &ElectionCampaign,
    ) -> Option<Outcome> {
        let me = &world.player;
        let own = world.own_party(me)?;
        let team = c.team(&own.id)?;
        let mut outcome = None;
        theme::section(ui, "Your campaign");
        ui.columns(3, |cells| {
            plate(
                &mut cells[0],
                "War chest",
                &world.campaign_money(content, me, own.funds),
                if own.funds >= ADVERT_FUNDS {
                    GOOD
                } else {
                    WARN
                },
            )
            .on_hover_text(
                "Party money, separate from the treasury. It pays for adverts and congresses.",
            );
            plate(
                &mut cells[1],
                "Momentum",
                &points(team.momentum),
                sign_color(i64::from(team.momentum)),
            )
            .on_hover_text("Percent of the vote won or lost nationwide since the campaign began.");
            let lead = world.national_lead(me);
            plate(
                &mut cells[2],
                if lead >= 0 { "Real lead" } else { "Behind by" },
                &share(lead.abs()),
                sign_color(i64::from(lead)),
            )
            .on_hover_text("Your party's own canvassing against the strongest rival.");
        });
        ui.add_space(4.0);
        let issue = self.issue.unwrap_or(team.issue);
        note(ui, "What is this election about?");
        for i in Issue::ALL {
            let (rect, response) = row(ui, 34.0, i.label(), issue == *i);
            let painter = ui.painter();
            glyph(
                painter,
                rect.left_center() + Vec2::new(19.0, 0.0),
                issue_icon(*i),
                16.0,
                if team.issue == *i {
                    BRASS_BRIGHT
                } else {
                    MUTED
                },
            );
            let gain = world.message_gain(me, &own.id, *i, sim_core::Tone::Positive);
            let number = painter.text(
                rect.right_center() - Vec2::new(9.0, 0.0),
                Align2::RIGHT_CENTER,
                format!("{}% a week", points(gain)),
                bold(13.0),
                sign_color(i64::from(gain)),
            );
            let track = Rect::from_min_max(
                Pos2::new(rect.left() + 36.0, rect.bottom() - 9.0),
                Pos2::new(number.left() - 10.0, rect.bottom() - 6.0),
            );
            bar(painter, track, world.salience(me, *i) as f32 / 100.0, INFO);
            line(
                painter,
                Pos2::new(rect.left() + 36.0, rect.top() + 13.0),
                Align2::LEFT_CENTER,
                i.label(),
                bold(13.5),
                PARCHMENT,
                number.left() - rect.left() - 46.0,
            );
            if response
                .on_hover_ui(|ui| {
                    let strength = world.issue_strength(me, &own.id, *i);
                    odds_tip(
                        ui,
                        "How far voters believe you",
                        strength,
                        &world.issue_reasons(me, &own.id, *i),
                    );
                    note(
                        ui,
                        format!(
                            "Voters care about this: {} of 100, the blue bar.",
                            world.salience(me, *i)
                        ),
                    );
                    if let Some(rival) = c
                        .teams
                        .iter()
                        .filter(|t| t.party != own.id && t.issue == *i)
                        .map(|t| world.party_name(content, me, &t.party))
                        .next()
                    {
                        note(ui, format!("{rival} campaigns on it too."));
                    }
                })
                .clicked()
            {
                self.issue = Some(*i);
            }
        }
        tabs(
            ui,
            &mut self.attack,
            &[(false, "Positive tone"), (true, "Attack the leader")],
        );
        let tone = if self.attack {
            sim_core::Tone::Attack
        } else {
            sim_core::Tone::Positive
        };
        outcome = prime_order_button(
            ui,
            content,
            world,
            order(PartyOrder::Message { issue, tone }),
            &format!("Campaign on: {}", issue.label()),
            "megaphone",
        )
        .or(outcome);
        ui.add_space(4.0);
        note(ui, "Where do you campaign?");
        let areas: Vec<(usize, &str)> = world
            .vote_regions(me)
            .iter()
            .enumerate()
            .map(|(i, r)| (i, r.name))
            .collect();
        tabs(ui, &mut self.region, &areas);
        note(
            ui,
            format!(
                "The closest fight that matters: {}.",
                areas[world.battleground(me, &own.id)].1
            ),
        );
        outcome = self.work(ui, content, world).or(outcome);
        ui.add_space(4.0);
        if let Some((day, winner)) = &c.debate {
            note(
                ui,
                format!(
                    "The television debate on {} went to {}.",
                    short_date(*day),
                    world.party_name(content, me, winner)
                ),
            );
        } else {
            note(ui, "The television debate");
            let stances: Vec<_> = DebateStance::ALL
                .iter()
                .map(|s| {
                    (
                        PartyOrder::Debate { stance: *s },
                        s.label(),
                        match s {
                            DebateStance::Steady => "television",
                            DebateStance::Bold => "fire",
                            DebateStance::Skip => "door_open",
                        },
                    )
                })
                .collect();
            outcome = buttons(ui, content, world, &stances).or(outcome);
        }
        ui.add_space(4.0);
        note(
            ui,
            format!(
                "Promises: {} of {MAX_PLEDGES}. Voters check them once you govern.",
                own.pledges.len()
            ),
        );
        ui.horizontal_wrapped(|ui| {
            for g in &own.pledges {
                chip(ui, "signature", g.law.label(), GOOD).on_hover_text(g.law.definition().text);
            }
        });
        if own.pledges.len() < MAX_PLEDGES {
            outcome = self.promises(ui, content, world, p).or(outcome);
        }
        if !c.observers {
            outcome = order_button(
                ui,
                content,
                world,
                order(PartyOrder::Observers),
                "Invite foreign observers",
                "eye",
            )
            .or(outcome);
        } else {
            note(ui, "Foreign observers are watching this vote.");
        }
        self.drawer(ui, content, world, c).or(outcome)
    }
    fn promises(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        p: &Polity,
    ) -> Option<Outcome> {
        let me = &world.player;
        let mut outcome = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(4.0);
            for category in LawCategory::ALL {
                let chosen = self.promise == Some(*category);
                let color = if chosen { BRASS_BRIGHT } else { MUTED };
                if chip(ui, category_icon(*category), category.label(), color).clicked() {
                    self.promise = (!chosen).then_some(*category);
                }
            }
        });
        let Some(category) = self.promise else {
            note(ui, "Pick a field to make a promise.");
            return None;
        };
        for d in category.laws() {
            if p.law(category) == d.law {
                continue;
            }
            let gain = world.pledge_gain(me, d.law);
            outcome = order_button(
                ui,
                content,
                world,
                order(PartyOrder::Pledge { law: d.law }),
                &format!("Promise {} ({}%)", d.law.label(), points(gain)),
                "signature",
            )
            .or(outcome);
        }
        outcome
    }
    /// The dishonest options, out of sight until the player opens them.
    fn drawer(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        c: &ElectionCampaign,
    ) -> Option<Outcome> {
        let me = &world.player;
        let mut outcome = None;
        let (rect, response) = row(ui, 34.0, "Behind closed doors", self.dirty);
        glyph(
            ui.painter(),
            rect.left_center() + Vec2::new(19.0, 0.0),
            "eye_slash",
            16.0,
            BAD,
        );
        line(
            ui.painter(),
            rect.left_center() + Vec2::new(36.0, 0.0),
            Align2::LEFT_CENTER,
            &if c.fraud.is_empty() {
                "Behind closed doors".to_string()
            } else {
                format!("Behind closed doors: {} orders given", c.fraud.len())
            },
            bold(13.5),
            PARCHMENT,
            rect.width() - 46.0,
        );
        if response.clicked() {
            self.dirty = !self.dirty;
        }
        if !self.dirty {
            return None;
        }
        theme::card(ui, |ui| {
            note(
                ui,
                "The interior ministry offers to influence the result. Each order is tested separately after the vote, and exposure costs more than defeat.",
            );
            for m in FraudMethod::ALL {
                let risk = world.fraud_risk(me, *m);
                if c.fraud.contains(m) {
                    ui.horizontal_wrapped(|ui| {
                        chip(ui, "check", m.label(), BAD);
                        note(ui, format!("{risk}% chance of exposure"));
                    });
                    continue;
                }
                outcome = confirm_order_button(
                    ui,
                    content,
                    world,
                    order(PartyOrder::Rig { method: *m }),
                    &format!(
                        "{} ({}%, risk {risk}%)",
                        m.label(),
                        points(world.fraud_worth(me, *m))
                    ),
                    "warning",
                    m.text(),
                )
                .or(outcome.take());
            }
        });
        outcome
    }

    // ---- Where the vote is decided --------------------------------------------------------

    fn regions(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        p: &Polity,
    ) -> Option<Outcome> {
        let me = &world.player;
        let list = world.vote_regions(me);
        let own = world.own_party(me)?;
        if list.is_empty() {
            return None;
        }
        self.region = self.region.min(list.len() - 1);
        theme::section(ui, "Battlegrounds");
        note(
            ui,
            "Broad regions with the weight and temper this game gives them. Bars show the vote if it were held today.",
        );
        let close = world.battleground(me, &own.id);
        for (i, r) in list.iter().enumerate() {
            let (rect, response) = row(ui, 46.0, r.name, self.region == i);
            let painter = ui.painter();
            let votes = world.regional_vote(me, i);
            let lead = world.regional_lead(me, &own.id, i);
            let number = painter.text(
                Pos2::new(rect.right() - 9.0, rect.top() + 14.0),
                Align2::RIGHT_CENTER,
                format!("{}%", points(lead)),
                bold(14.0),
                sign_color(i64::from(lead)),
            );
            let mut room = number.left() - rect.left() - 18.0;
            if i == close {
                glyph(
                    painter,
                    Pos2::new(number.left() - 14.0, rect.top() + 14.0),
                    "target",
                    15.0,
                    WARN,
                );
                room -= 22.0;
            }
            line(
                painter,
                Pos2::new(rect.left() + 10.0, rect.top() + 14.0),
                Align2::LEFT_CENTER,
                &format!("{} · {}% of voters", r.name, r.weight),
                bold(13.5),
                PARCHMENT,
                room,
            );
            let parts: Vec<(f32, Color32)> = votes
                .iter()
                .map(|(party, v)| (*v as f32, party_color(p, party)))
                .collect();
            segments(
                painter,
                Rect::from_min_max(
                    Pos2::new(rect.left() + 10.0, rect.bottom() - 17.0),
                    Pos2::new(rect.right() - 9.0, rect.bottom() - 7.0),
                ),
                &parts,
                10_000.0,
            );
            if response
                .on_hover_ui(|ui| {
                    ui.set_max_width(280.0);
                    ui.label(
                        RichText::new(r.name)
                            .font(display(16.0))
                            .color(BRASS_BRIGHT),
                    );
                    let mut votes = votes.clone();
                    votes.sort_by_key(|(_, v)| std::cmp::Reverse(*v));
                    for (party, v) in votes.iter().take(5) {
                        ui.label(format!(
                            "{} {}",
                            share((*v / 10) as i32),
                            world.party_name(content, me, party)
                        ));
                    }
                    if i == close {
                        ui.colored_label(WARN, "The closest fight that matters.");
                    }
                })
                .clicked()
            {
                self.region = i;
            }
        }
        super::founding::governments(ui, content, world, p);
        p.elections.campaign.as_ref()?;
        self.work(ui, content, world)
    }
    /// A tour and adverts in the region picked.
    fn work(&self, ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
        let list = world.vote_regions(&world.player);
        let region = self.region.min(list.len().checked_sub(1)?);
        let name = list[region].name;
        let region = region as u8;
        let mut outcome = None;
        for (what, label, icon) in [
            (PartyOrder::Tour { region }, format!("Tour {name}"), "car"),
            (
                PartyOrder::Adverts { region },
                format!("Adverts in {name}"),
                "television",
            ),
        ] {
            outcome = order_button(ui, content, world, order(what), &label, icon).or(outcome);
        }
        outcome
    }

    // ---- Seats --------------------------------------------------------------------------

    fn houses(&mut self, ui: &mut Ui, content: &Content, world: &World, p: &Polity) {
        let me = &world.player;
        if p.chambers.is_empty() {
            theme::section(ui, "Assembly");
            empty(
                ui,
                "bank",
                "There is no assembly. Decrees come from the top.",
            );
            return;
        }
        theme::section(
            ui,
            if p.chambers.len() == 1 {
                "The chamber"
            } else {
                "The chambers"
            },
        );
        self.house = self.house.min(p.chambers.len() - 1);
        if p.chambers.len() > 1 {
            let options: Vec<(usize, &str)> = p
                .chambers
                .iter()
                .enumerate()
                .map(|(i, c)| (i, c.name.as_str()))
                .collect();
            tabs(ui, &mut self.house, &options);
        } else {
            ui.label(
                RichText::new(&p.chambers[0].name)
                    .font(bold(14.0))
                    .color(PARCHMENT),
            );
        }
        let c = &p.chambers[self.house];
        note(
            ui,
            match c.power {
                ChamberPower::Equal => "Laws need this house.",
                ChamberPower::Delay => "It can delay laws but not stop them.",
                ChamberPower::Advisory => "It advises. It does not decide.",
            },
        );
        house(ui, content, world, p, c);
        bench_rows(ui, content, world, p, &c.benches, None);
        if p.regime.competitive() && c.kind == ChamberKind::Lower {
            let projected = world.projected_seats(me);
            egui::CollapsingHeader::new("If the country voted today")
                .default_open(p.elections.campaign.is_some())
                .show(ui, |ui| {
                    bench_rows(ui, content, world, p, &projected, Some(&c.benches));
                });
        }
    }

    // ---- Election night --------------------------------------------------------------------

    fn nights(&mut self, ui: &mut Ui, content: &Content, world: &World, p: &Polity) {
        let me = &world.player;
        let results = &p.elections.results;
        theme::section(
            ui,
            if p.regime.competitive() {
                "Election night"
            } else {
                "Official results"
            },
        );
        if results.is_empty() {
            empty(
                ui,
                "check_circle",
                "No vote has been held in this campaign yet.",
            );
            return;
        }
        self.night = self.night.min(results.len() - 1);
        let r = &results[results.len() - 1 - self.night];
        ui.horizontal(|ui| {
            for (step, name, label, can) in [
                (
                    1_i32,
                    "caret_left",
                    "Earlier vote",
                    self.night + 1 < results.len(),
                ),
                (-1, "caret_right", "Later vote", self.night > 0),
            ] {
                let button = ui
                    .add_enabled(can, egui::Button::new(icon_text(name, 15.0, PARCHMENT)))
                    .on_hover_text(label);
                if button.clicked() {
                    self.night = (self.night as i32 + step).max(0) as usize;
                }
            }
            ui.add(
                egui::Label::new(
                    RichText::new(format!(
                        "{} · {}",
                        contest_name(p, r.office),
                        theme::long_date(r.day)
                    ))
                    .font(bold(14.0))
                    .color(PARCHMENT),
                )
                .truncate(),
            );
        });
        theme::card(ui, |ui| {
            ui.label(
                RichText::new(format!(
                    "{} comes first",
                    world.party_name(content, me, &r.winner)
                ))
                .font(display(18.0))
                .color(BRASS_BRIGHT),
            );
            if let Some((_, a, second, b)) = &r.decider {
                let rival = world.party_name(content, me, second);
                note(
                    ui,
                    if a + b == 1000 {
                        format!(
                            "Second round: {} against {} for {rival}.",
                            share(*a),
                            share(*b)
                        )
                    } else {
                        format!("Electoral college: {a} votes against {b} for {rival}.")
                    },
                );
            }
            for (party, v) in r.votes.iter().take(6) {
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::hover());
                let painter = ui.painter();
                let exit = r
                    .exit_poll
                    .iter()
                    .find(|(x, _)| x == party)
                    .map(|(_, v)| *v);
                let number = painter.text(
                    rect.right_top() + Vec2::new(0.0, 9.0),
                    Align2::RIGHT_CENTER,
                    share(*v),
                    bold(14.0),
                    PARCHMENT,
                );
                line(
                    painter,
                    rect.left_top() + Vec2::new(0.0, 9.0),
                    Align2::LEFT_CENTER,
                    &world.party_name(content, me, party),
                    body(13.5),
                    PARCHMENT,
                    number.left() - rect.left() - 8.0,
                );
                let track = Rect::from_min_max(
                    Pos2::new(rect.left(), rect.bottom() - 12.0),
                    Pos2::new(rect.right(), rect.bottom() - 5.0),
                );
                bar(painter, track, *v as f32 / 1000.0, party_color(p, party));
                if let Some(e) = exit {
                    painter.vline(
                        track.left() + track.width() * e as f32 / 1000.0,
                        (track.top() - 2.0)..=(track.bottom() + 2.0),
                        Stroke::new(2.0_f32, PARCHMENT),
                    );
                }
            }
            if !r.exit_poll.is_empty() {
                note(ui, "The white mark is the exit poll at ten in the evening.");
            }
            note(ui, format!("Turnout {}%.", r.turnout));
            if !r.trusted && !p.regime.competitive() {
                note(ui, "Announced by the interior ministry.");
            }
        });
        if !r.after.is_empty() && !r.before.is_empty() && p.regime.competitive() {
            note(ui, "Seats, and the change that night");
            bench_rows(ui, content, world, p, &r.after, Some(&r.before));
        }
        let areas = world.vote_regions(me);
        if r.regions.len() == areas.len() && !areas.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(4.0);
                for (area, (party, v)) in areas.iter().zip(&r.regions) {
                    chip(ui, "map_pin", area.name, party_color(p, party)).on_hover_text(format!(
                        "{} leads with {}",
                        world.party_name(content, me, party),
                        share(*v)
                    ));
                }
            });
        }
    }
}
/// A small labelled number.
pub(super) fn plate(ui: &mut Ui, label: &str, value: &str, color: Color32) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 1.0, ROW);
    for (y, text, font, color) in [
        (14.0, value, bold(15.5), color),
        (32.0, label, body(12.0), MUTED),
    ] {
        line(
            painter,
            Pos2::new(rect.center().x, rect.top() + y),
            Align2::CENTER_CENTER,
            text,
            font,
            color,
            rect.width() - 8.0,
        );
    }
    response
}
pub(super) fn buttons(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    list: &[(PartyOrder, &str, &str)],
) -> Option<Outcome> {
    let mut outcome = None;
    let columns = action_columns(ui);
    grid(ui, list, columns, |ui, (what, label, icon)| {
        outcome =
            order_button(ui, content, world, order(what.clone()), label, icon).or(outcome.take());
    });
    outcome
}
fn countdown(ui: &mut Ui, world: &World, p: &Polity) {
    let me = &world.player;
    let national = |c: &&Contest| c.office != ElectedOffice::Regional;
    let Some(next) = p.elections.calendar.iter().find(national) else {
        empty(ui, "calendar", "No vote is on the calendar.");
        return;
    };
    theme::card(ui, |ui| {
        let days = days_left(world, next.day);
        ui.horizontal(|ui| {
            ui.label(icon_text(office_icon(next.office), 26.0, BRASS_BRIGHT));
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.add(
                    egui::Label::new(
                        RichText::new(contest_name(p, next.office))
                            .font(display(18.0))
                            .color(BRASS_BRIGHT),
                    )
                    .wrap(),
                );
                ui.label(
                    RichText::new(format!(
                        "In {} · {}",
                        span(days),
                        theme::long_date(next.day)
                    ))
                    .font(bold(13.5))
                    .color(PARCHMENT),
                );
            });
        });
        if p.regime.competitive() {
            theme::meter(
                ui,
                1.0 - days.min(CAMPAIGN_DAYS) as f32 / CAMPAIGN_DAYS as f32,
                WARN,
                if days <= CAMPAIGN_DAYS {
                    "Campaign under way"
                } else {
                    "The campaign has not begun"
                },
            );
            note(
                ui,
                match world.ballot_system(me) {
                    BallotSystem::FirstPastThePost => "First past the post: the leader in each district takes the seat. Small leads become large majorities.".to_string(),
                    BallotSystem::Proportional => format!("Proportional: seats follow votes above {}%. Expect to need partners.", threshold(me) as f32 / 10.0),
                    BallotSystem::Mixed => format!("Mixed: districts and party lists, with a {}% bar.", threshold(me) as f32 / 10.0),
                    BallotSystem::TwoRound => "Two rounds: second choices decide.".to_string(),
                },
            );
        }
        for c in p.elections.calendar.iter().filter(|c| *c != next).take(3) {
            note(
                ui,
                format!("{}: {}", contest_name(p, c.office), theme::long_date(c.day)),
            );
        }
        if world.rival_president(me) {
            ui.colored_label(WARN, "The president and the cabinet come from rival camps.");
        }
    });
}
fn talks(ui: &mut Ui, content: &Content, world: &World, p: &Polity) -> Option<Outcome> {
    let me = &world.player;
    let f = p.elections.formation.as_ref()?;
    let mut outcome = None;
    let mut table = f.partners.clone();
    table.insert(0, f.lead.clone());
    let held = world.house_share(me, &table);
    banner(ui, "handshake", INFO, "Forming a government", |ui| {
        note(
            ui,
            format!(
                "{} leads the talks. {} left.",
                world.party_name(content, me, &f.lead),
                span(days_left(world, f.deadline))
            ),
        );
        theme::meter(
            ui,
            held as f32 / 100.0,
            if held > 50 { GOOD } else { WARN },
            &format!("{held}% of the house at the table"),
        );
        ui.horizontal_wrapped(|ui| {
            for x in &table {
                chip(
                    ui,
                    "check",
                    &world.party_name(content, me, x),
                    party_color(p, x),
                );
            }
            for x in &f.refused {
                chip(ui, "close", &world.party_name(content, me, x), MUTED);
            }
        });
        if f.lead != world.player_country().ruling_party {
            return;
        }
        for x in &p.parties {
            if table.contains(&x.id) || f.refused.contains(&x.id) {
                continue;
            }
            let bring = world.house_share(me, std::slice::from_ref(&x.id));
            if bring == 0 {
                continue;
            }
            let odds = world.partner_odds(me, &f.lead, &x.id);
            outcome = order_button(
                ui,
                content,
                world,
                order(PartyOrder::Approach {
                    party: x.id.clone(),
                }),
                &format!("Invite {} ({bring}%, {odds}% yes)", x.name),
                "chats",
            )
            .or(outcome.take());
        }
        outcome = buttons(
            ui,
            content,
            world,
            &[
                (PartyOrder::Settle, "Govern without a majority", "scales"),
                (PartyOrder::StandAside, "Let another party try", "door_open"),
            ],
        )
        .or(outcome.take());
    });
    outcome
}
fn dispute(ui: &mut Ui, content: &Content, world: &World, p: &Polity) -> Option<Outcome> {
    let d = p.elections.dispute.as_ref()?;
    let mut outcome = None;
    let odds = world.court_odds(&world.player);
    banner(ui, "gavel", BAD, "The result is in court", |ui| {
        note(
            ui,
            format!(
                "Fraud was exposed. Judges rule in {}.",
                span(days_left(world, d.deadline))
            ),
        );
        theme::meter(
            ui,
            odds as f32 / 100.0,
            grade(odds, 40, 60),
            &format!("{odds}% chance the result stands"),
        );
        outcome = order_button(
            ui,
            content,
            world,
            order(PartyOrder::AnswerDispute {
                answer: DisputeAnswer::Rerun,
            }),
            DisputeAnswer::Rerun.label(),
            "check_circle",
        );
        outcome = confirm_order_button(
            ui,
            content,
            world,
            order(PartyOrder::AnswerDispute {
                answer: DisputeAnswer::Defy,
            }),
            DisputeAnswer::Defy.label(),
            "hand_fist",
            "Use the crowds to demand a new result",
        )
        .or(outcome.take());
    });
    outcome
}
/// Every poll as a dot, the average as a line.
fn polls(ui: &mut Ui, content: &Content, world: &World, p: &Polity) {
    let me = &world.player;
    let polls = &p.elections.polls;
    if polls.is_empty() {
        empty(
            ui,
            "chart_line_up",
            "The first poll is published within a month.",
        );
        return;
    }
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 170.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 1.0, ROW);
    let plot = Rect::from_min_max(
        rect.left_top() + Vec2::new(34.0, 10.0),
        rect.right_bottom() - Vec2::new(12.0, 22.0),
    );
    let top = polls
        .iter()
        .flat_map(|q| q.shares.iter().map(|(_, v)| *v))
        .max()
        .unwrap_or(400);
    let top = ((top + 99) / 100 * 100).max(200) as f32;
    let first = polls[0].day.units() as f32;
    let last = (polls[polls.len() - 1].day.units() as f32).max(first + 1.0);
    let at = |day: CampaignDay, v: f32| {
        Pos2::new(
            plot.left() + plot.width() * (day.units() as f32 - first) / (last - first),
            plot.bottom() - plot.height() * v / top,
        )
    };
    let mut level = 0.0;
    while level <= top {
        let y = plot.bottom() - plot.height() * level / top;
        painter.hline(plot.x_range(), y, Stroke::new(1.0_f32, LINE));
        painter.text(
            Pos2::new(plot.left() - 5.0, y),
            Align2::RIGHT_CENTER,
            format!("{:.0}%", level / 10.0),
            body(11.0),
            MUTED,
        );
        level += if top > 400.0 { 200.0 } else { 100.0 };
    }
    for r in p
        .elections
        .results
        .iter()
        .filter(|r| r.day >= polls[0].day && Some(r.office) == world.deciding_office(me))
    {
        painter.vline(
            at(r.day, 0.0).x,
            plot.y_range(),
            Stroke::new(1.5_f32, BRASS),
        );
    }
    let own = &world.player_country().ruling_party;
    let mut parties: Vec<&Party> = p.parties.iter().collect();
    // The governing party is drawn last, on top.
    parties.sort_by_key(|x| x.id == *own);
    for x in parties {
        let color = party_color(p, &x.id);
        let seen: Vec<(CampaignDay, f32)> = polls
            .iter()
            .filter_map(|q| {
                q.shares
                    .iter()
                    .find(|(id, _)| *id == x.id)
                    .map(|(_, v)| (q.day, *v as f32))
            })
            .collect();
        for (day, v) in &seen {
            painter.circle_filled(at(*day, *v), 1.8, color.gamma_multiply(0.55));
        }
        let line: Vec<Pos2> = seen
            .iter()
            .enumerate()
            .map(|(i, (day, _))| {
                let near = &seen[i.saturating_sub(2)..=i];
                at(
                    *day,
                    near.iter().map(|(_, v)| v).sum::<f32>() / near.len() as f32,
                )
            })
            .collect();
        let width = if x.id == *own { 2.8_f32 } else { 1.6 };
        if line.len() > 1 {
            painter.add(Shape::line(line, Stroke::new(width, color)));
        }
    }
    for (x, anchor, day) in [
        (plot.left(), Align2::LEFT_CENTER, polls[0].day),
        (
            plot.right(),
            Align2::RIGHT_CENTER,
            polls[polls.len() - 1].day,
        ),
    ] {
        painter.text(
            Pos2::new(x, rect.bottom() - 11.0),
            anchor,
            short_date(day),
            body(11.0),
            MUTED,
        );
    }
    let latest = &polls[polls.len() - 1];
    response.on_hover_text(format!(
        "Latest: {}, {}. About a thousand people asked; every polling firm has a small bias and misses by up to 2%.",
        HOUSES[usize::from(latest.house)],
        short_date(latest.day)
    ));
    let mut average = world.poll_average(me);
    average.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(4.0);
        for (party, v) in &average {
            chip(
                ui,
                "users",
                &format!("{} {}", world.party_name(content, me, party), share(*v)),
                party_color(p, party),
            )
            .on_hover_ui(|ui| {
                let reasons: Reasons = world.support_reasons(me, party);
                let lines: Vec<(String, String, Color32)> = reasons
                    .iter()
                    .map(|(l, v)| (l.clone(), points(*v), sign_color(i64::from(*v))))
                    .collect();
                breakdown(
                    ui,
                    "Where support is heading",
                    (share(sum(&reasons).max(0)), PARCHMENT),
                    &lines,
                );
            });
        }
    });
    note(
        ui,
        format!(
            "Average of the last three polls. {}% of voters back someone else or nobody. Expected turnout {}%.",
            p.unaligned() / 10,
            world.expected_turnout(me)
        ),
    );
}
fn commission(ui: &mut Ui, p: &Polity) {
    let v = p.elections.commission;
    gauge(
        ui,
        "scales",
        "Electoral commission",
        v,
        grade(v, 35, 60),
    )
    .on_hover_ui(|ui| {
        ui.set_max_width(290.0);
        ui.label(
            RichText::new("Electoral commission")
                .font(display(16.0))
                .color(BRASS_BRIGHT),
        );
        note(ui, "How independent the people who count the votes are. A strong commission lends every result authority, makes fraud worth less and finds it more often, whoever governs.");
    });
}

// ---- Closed systems ---------------------------------------------------------------------------

fn gathering(ui: &mut Ui, content: &Content, world: &World, p: &Polity) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    let set = p.elections.gathering.clone().unwrap_or_default();
    theme::section(ui, gathering_name(&p.regime));
    let odds = world.circle_odds(me);
    theme::meter(
        ui,
        odds as f32 / 100.0,
        grade(odds, 50, 70),
        &format!("{odds}% chance the leadership is confirmed"),
    )
    .on_hover_ui(|ui| {
        odds_tip(ui, "Confirmed in office", odds, &world.circle_reasons(me));
    });
    note(
        ui,
        "If the meeting turns, a new leader is presented and you govern through them.",
    );
    let ready = p
        .elections
        .calendar
        .first()
        .is_some_and(|c| days_left(world, c.day) <= GATHERING_DAYS);
    if !ready {
        note(
            ui,
            format!("Preparations open {GATHERING_DAYS} days before each date."),
        );
    }
    if let Some(x) = world.own_party(me) {
        circle(ui, p, x);
        for f in &x.factions {
            let name = wing_name(&p.regime, f.wing);
            if set.elevated == Some(f.wing) {
                ui.horizontal_wrapped(|ui| {
                    chip(ui, "check", &format!("Seats promised to: {name}"), GOOD);
                });
                continue;
            }
            outcome = order_button(
                ui,
                content,
                world,
                order(PartyOrder::Elevate { wing: f.wing }),
                &format!("Promise seats to: {name}"),
                "caret_double_up",
            )
            .or(outcome);
        }
    }
    let vote = p
        .elections
        .calendar
        .iter()
        .find(|c| c.office != ElectedOffice::Circle);
    let Some(vote) = vote else { return outcome };
    theme::section(ui, &contest_name(p, vote.office));
    if world.appointed_house(me) {
        note(
            ui,
            format!(
                "The ruler appoints the members; there is no vote. New appointments on {}.",
                theme::long_date(vote.day)
            ),
        );
        return outcome;
    }
    note(
        ui,
        format!(
            "Voting day: {}, in {}.",
            theme::long_date(vote.day),
            span(days_left(world, vote.day))
        ),
    );
    if world.vetted_vote(me) {
        note(
            ui,
            "Voters choose, but only from a list the guardians approve. Who may stand?",
        );
        for v in Vetting::ALL {
            let (left, turnout, mood) = World::vetting_effects(*v);
            if set.vetting == Some(*v) {
                ui.horizontal_wrapped(|ui| {
                    chip(ui, "check", &format!("Orders given: {}", v.label()), GOOD);
                });
                continue;
            }
            outcome = order_button(
                ui,
                content,
                world,
                order(PartyOrder::Vet { vetting: *v }),
                v.label(),
                "file_text",
            )
            .or(outcome);
            note(
                ui,
                format!(
                    "{} · turnout {turnout}% · {}",
                    if left > 100 {
                        format!("Rivals do {}% better", left - 100)
                    } else {
                        format!("Rivals keep {left}% of their vote")
                    },
                    effects(&[("legitimacy", mood)])
                ),
            );
        }
    } else {
        note(
            ui,
            "You decide the result before the vote. Choose the figures you announce, but people may not believe them.",
        );
        for s in Script::ALL {
            let (turnout, share) = s.figures();
            let (authority, loyalty, unrest) = world.script_effects(me, *s);
            if set.script == Some(*s) {
                ui.horizontal_wrapped(|ui| {
                    chip(ui, "check", &format!("Orders given: {}", s.label()), GOOD);
                });
                continue;
            }
            outcome = order_button(
                ui,
                content,
                world,
                order(PartyOrder::Script { script: *s }),
                s.label(),
                "file_text",
            )
            .or(outcome);
            note(
                ui,
                format!(
                    "{share}% on a turnout of {turnout}% · {}",
                    effects(&[
                        ("legitimacy", authority),
                        ("loyalty", loyalty),
                        ("unrest", unrest),
                    ])
                ),
            );
        }
    }
    outcome
}
/// Consequences in one line, without the ones that do not change.
fn effects(list: &[(&str, i32)]) -> String {
    let parts: Vec<String> = list
        .iter()
        .filter(|(_, v)| *v != 0)
        .map(|(l, v)| format!("{l} {}", theme::signed(i64::from(*v))))
        .collect();
    if parts.is_empty() {
        "no further effect".into()
    } else {
        parts.join(" · ")
    }
}
pub(super) fn wing_color(wing: Wing) -> Color32 {
    match wing {
        Wing::Reform => Color32::from_rgb(92, 168, 160),
        Wing::Centre => Color32::from_rgb(222, 180, 74),
        Wing::OldGuard => Color32::from_rgb(176, 92, 84),
    }
}
/// Twenty-five seats at the table that really decides, by wing.
pub(super) fn circle(ui: &mut Ui, p: &Polity, x: &Party) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 54.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 1.0, ROW);
    let step = (rect.width() - 16.0) / 25.0;
    let mut i = 0;
    let mut given = 0;
    for f in &x.factions {
        given += f.weight;
        while i < 25 && (i * 100 + 50) / 25 < given {
            let at = Pos2::new(
                rect.left() + 8.0 + step * (i as f32 + 0.5),
                rect.top() + 18.0,
            );
            painter.circle_filled(at, (step * 0.42).min(8.0), wing_color(f.wing));
            i += 1;
        }
    }
    line(
        painter,
        Pos2::new(rect.center().x, rect.bottom() - 13.0),
        Align2::CENTER_CENTER,
        &format!("{}: 25 seats that matter", circle_name(&p.regime)),
        body(12.5),
        MUTED,
        rect.width() - 16.0,
    );
    response.on_hover_ui(|ui| {
        for f in &x.factions {
            ui.label(format!("{}: {}%", wing_name(&p.regime, f.wing), f.weight));
        }
    });
}
/// Elections and party business that belong on the alert bar.
pub(super) fn notices(world: &World, p: &Polity) -> Vec<(&'static str, Color32, String, String)> {
    let mut found = vec![];
    let e = &p.elections;
    if let Some(d) = &e.dispute {
        found.push((
            "gavel",
            BAD,
            "The election is in court".into(),
            format!("Judges rule in {}.", span(days_left(world, d.deadline))),
        ));
    }
    if let Some(f) = &e.formation
        && f.lead == world.player_country().ruling_party
    {
        found.push((
            "handshake",
            WARN,
            "Form a government".into(),
            format!(
                "Find partners within {}.",
                span(days_left(world, f.deadline))
            ),
        ));
    }
    if let Some(c) = &e.challenge {
        found.push((
            "users_three",
            WARN,
            "Your party chair is challenged".into(),
            format!(
                "{} wants the job. The vote is in {}.",
                c.challenger,
                span(days_left(world, c.deadline))
            ),
        ));
    }
    if let Some(plan) = &e.founding {
        found.push((
            "signature",
            BRASS_BRIGHT,
            "Your new party".into(),
            format!(
                "The founding congress meets in {}.",
                span(days_left(world, plan.day))
            ),
        ));
    }
    if let Some(c) = &e.campaign {
        found.push((
            "megaphone",
            BRASS_BRIGHT,
            "Election campaign".into(),
            format!("The country votes in {}.", span(days_left(world, c.day))),
        ));
    } else if !p.regime.competitive()
        && let Some(c) = e.calendar.first()
        && days_left(world, c.day) <= GATHERING_DAYS
        // Appointments to an assembly nobody votes for need no preparation.
        && (c.office == ElectedOffice::Circle || !world.appointed_house(&world.player))
    {
        found.push((
            "users_four",
            BRASS_BRIGHT,
            format!("{} ahead", contest_name(p, c.office)),
            format!("Prepare it within {}.", span(days_left(world, c.day))),
        ));
    }
    found
}
