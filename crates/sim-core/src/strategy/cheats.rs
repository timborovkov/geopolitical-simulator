//! Cheats typed into the console: what each one does, and how a typed line is read.
//!
//! A cheat is an order like any other. It goes through the command journal, so a campaign
//! that used some still saves, loads and replays, and the Chronicle says what was done.
//! Only the player's government can give one; the computer never does.
use super::views::{name, target_name};
use super::*;

/// The most one line may add or take, so that no account can overflow.
const MOST_MONEY: i64 = 10_000_000;
const MOST_POINTS: i32 = 1000;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CheatOrder {
    /// Millions, into the Treasury or out of it.
    Money {
        millions: i64,
    },
    Influence {
        points: i32,
    },
    Prestige {
        points: i32,
    },
    Approval {
        points: i32,
    },
    /// Backing in the legislature and among the elite.
    Support {
        points: i32,
    },
    Tension {
        points: i32,
    },
    Infamy {
        points: i32,
    },
    /// Repay the whole public debt with money from nowhere.
    ClearDebt,
    Force {
        branch: Branch,
        points: i32,
    },
    /// Strength of the land missiles.
    Nukes {
        points: i32,
    },
    /// Full readiness and no war exhaustion.
    Rest,
    /// End every uprising against you and the anger behind it.
    Calm,
    /// Work under way ends with the next day.
    Finish {
        work: CheatWork,
    },
    /// Master one technology at once.
    Learn {
        tech: String,
    },
    Opinion {
        target: CountryId,
        points: i32,
    },
    Ally {
        target: CountryId,
    },
    /// End every war you fight, with or without victory.
    EndWars {
        win: bool,
    },
    /// A province, a smaller state, or all of a power but its capital.
    Annex {
        place: String,
    },
    /// Everyone you ask says yes.
    Yesmen {
        on: bool,
    },
}
simple_enum!(CheatWork { Focus => "National focus", Research => "Research", Building => "Building and training" });

/// Cheats that stay on.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct CheatState {
    #[serde(default)]
    pub yesmen: bool,
}
impl CheatState {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// One word the console knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheatCommand {
    pub name: &'static str,
    /// What to write after the name; brackets mark what may be left out.
    pub needs: &'static str,
    pub about: &'static str,
    pub example: &'static str,
}
const fn c(
    name: &'static str,
    needs: &'static str,
    about: &'static str,
    example: &'static str,
) -> CheatCommand {
    CheatCommand {
        name,
        needs,
        about,
        example,
    }
}
#[rustfmt::skip]
pub const CHEATS: &[CheatCommand] = &[
    c("help", "[command]", "List every command, or explain one", "help money"),
    c("find", "<text>", "Look up countries, provinces and technologies", "find bav"),
    c("money", "<billions>", "Add money to the Treasury; 500m and 2t also work", "money 50"),
    c("cleardebt", "", "Repay the whole public debt for free", "cleardebt"),
    c("influence", "<points>", "Add influence", "influence 100"),
    c("prestige", "<points>", "Add prestige", "prestige 20"),
    c("approval", "<points>", "Raise your approval", "approval 30"),
    c("support", "<points>", "Raise your backing in the legislature and the elite", "support 30"),
    c("tension", "<points>", "Change world tension", "tension -20"),
    c("infamy", "<points>", "Change your infamy", "infamy -50"),
    c("army", "<points>", "Add to the army", "army 25"),
    c("navy", "<points>", "Add to the navy", "navy 25"),
    c("air", "<points>", "Add to the air force", "air 25"),
    c("nukes", "<points>", "Add nuclear missiles, up to a strength of 100", "nukes 20"),
    c("rest", "", "Full readiness and no war exhaustion", "rest"),
    c("calm", "", "End every uprising against you", "calm"),
    c("focus", "", "Finish the current national focus tomorrow", "focus"),
    c("research", "[technology]", "Finish running research tomorrow, or learn one technology now", "research"),
    c("build", "", "Finish construction, projects and training tomorrow", "build"),
    c("opinion", "<country> <points>", "Change what a country thinks of you", "opinion France 50"),
    c("ally", "<country>", "Sign an alliance, whatever they think", "ally Germany"),
    c("peace", "", "End all your wars without a winner", "peace"),
    c("win", "", "Win every war you lead", "win"),
    c("annex", "<place>", "Take a province, a smaller state, or a country except its capital", "annex Austria"),
    c("yesmen", "[on or off]", "Everyone accepts what you propose", "yesmen"),
    c("tag", "<country>", "Lead another country from today", "tag Japan"),
];

/// What a typed line means.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheatInput {
    /// Lines to show; nothing changes.
    Say(Vec<String>),
    Order(StrategyAction),
}

fn plain(text: &str) -> String {
    text.trim().to_lowercase()
}
fn whole(text: &str, usage: &str) -> Result<i32, String> {
    let v: i32 = text
        .trim_start_matches('+')
        .replace('−', "-")
        .parse()
        .map_err(|_| format!("\"{text}\" is not a whole number. {usage}"))?;
    if v == 0 || !(-MOST_POINTS..=MOST_POINTS).contains(&v) {
        return Err(format!("Use a number up to {MOST_POINTS}, but not 0."));
    }
    Ok(v)
}
/// "50", "1.5t", "500m" or "-20b", in millions. Billions without a letter.
fn sum(text: &str, usage: &str) -> Result<i64, String> {
    let bare = plain(text).replace('−', "-").replace(['$', '_', ','], "");
    let (digits, unit) = match bare.chars().last() {
        Some('m') => (&bare[..bare.len() - 1], 1.0),
        Some('b') => (&bare[..bare.len() - 1], 1000.0),
        Some('t') => (&bare[..bare.len() - 1], 1_000_000.0),
        _ => (&bare[..], 1000.0),
    };
    let v: f64 = digits
        .trim()
        .parse()
        .map_err(|_| format!("\"{text}\" is not a sum of money. {usage}"))?;
    let millions = (v * unit).round();
    if !millions.is_finite() || millions == 0.0 || millions.abs() > MOST_MONEY as f64 {
        return Err(format!("Use a sum up to {}.", money_text(MOST_MONEY)));
    }
    Ok(millions as i64)
}
/// The one entry a typed name means: its code, its full name, or the only one that begins so.
fn pick(kind: &str, typed: &str, all: &[(String, String)]) -> Result<String, String> {
    let wanted = plain(typed);
    if wanted.is_empty() {
        return Err(format!("Name a {kind}."));
    }
    if let Some((code, _)) = all
        .iter()
        .find(|(code, label)| plain(code) == wanted || plain(label) == wanted)
    {
        return Ok(code.clone());
    }
    let near: Vec<_> = all
        .iter()
        .filter(|(_, label)| plain(label).starts_with(&wanted))
        .collect();
    match near.as_slice() {
        [(code, _)] => Ok(code.clone()),
        [] => Err(format!(
            "No {kind} is called \"{typed}\". Try: find {typed}"
        )),
        many => {
            let names: Vec<&str> = many.iter().take(6).map(|(_, l)| l.as_str()).collect();
            Err(format!("Which {kind}? {}", names.join(", ")))
        }
    }
}
fn techs() -> Vec<(String, String)> {
    TECHS
        .iter()
        .map(|t| (t.key.to_owned(), t.name.to_owned()))
        .collect()
}
fn help(word: &str) -> Result<Vec<String>, String> {
    if word.is_empty() {
        let mut lines: Vec<String> = CHEATS
            .iter()
            .map(|c| format!("{:<28}{}", format!("{} {}", c.name, c.needs), c.about))
            .collect();
        lines.push("Take something away with a minus sign: money -10".into());
        return Ok(lines);
    }
    let c = known(word)?;
    Ok(vec![
        format!("{}.", c.about),
        usage(c),
        format!("Example: {}", c.example),
    ])
}
fn known(word: &str) -> Result<&'static CheatCommand, String> {
    CHEATS
        .iter()
        .find(|c| c.name == word)
        .ok_or_else(|| format!("Unknown command \"{word}\". Type help for the list."))
}
fn usage(c: &CheatCommand) -> String {
    format!("Usage: {} {}", c.name, c.needs).trim_end().into()
}

impl World {
    fn cheat_powers(&self, content: &Content) -> Vec<(String, String)> {
        (self.st().nations.keys())
            .map(|id| (id.0.clone(), name(content, id)))
            .collect()
    }
    /// Countries first: a country and its province can share a name.
    fn cheat_places(&self, content: &Content) -> Vec<(String, String)> {
        let state = self.st();
        let mut all = self.cheat_powers(content);
        all.extend((state.minors.keys()).map(|code| (code.clone(), target_name(content, code))));
        all.extend(
            (state.provinces.provinces.keys())
                .filter_map(|id| province_profile(id).map(|p| (id.clone(), p.name.clone()))),
        );
        all
    }
    /// Read a line typed into the console. Nothing changes until its order is issued.
    pub fn read_cheat(&self, content: &Content, line: &str) -> Result<CheatInput, String> {
        let line = line.trim();
        let (word, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let (word, rest) = (plain(word), rest.trim());
        if word == "help" || word == "?" {
            return help(&plain(rest)).map(CheatInput::Say);
        }
        let c = known(&word)?;
        if self.strategy.is_none() {
            return Err("Cheats work only in a grand-strategy campaign.".into());
        }
        let usage = usage(c);
        if rest.is_empty() && c.needs.starts_with('<') {
            return Err(usage);
        }
        if !rest.is_empty() && c.needs.is_empty() {
            return Err(format!("{} takes nothing more.", c.name));
        }
        let points = || whole(rest, &usage);
        let power =
            |typed: &str| pick("country", typed, &self.cheat_powers(content)).map(CountryId);
        use CheatOrder as O;
        let order = match c.name {
            "find" => return Ok(CheatInput::Say(self.cheat_find(content, rest))),
            "tag" => {
                return Ok(CheatInput::Order(StrategyAction::TakeOver {
                    country: power(rest)?,
                }));
            }
            "money" => O::Money {
                millions: sum(rest, &usage)?,
            },
            "cleardebt" => O::ClearDebt,
            "influence" => O::Influence { points: points()? },
            "prestige" => O::Prestige { points: points()? },
            "approval" => O::Approval { points: points()? },
            "support" => O::Support { points: points()? },
            "tension" => O::Tension { points: points()? },
            "infamy" => O::Infamy { points: points()? },
            "army" | "navy" | "air" => O::Force {
                branch: match c.name {
                    "army" => Branch::Army,
                    "navy" => Branch::Navy,
                    _ => Branch::Air,
                },
                points: points()?,
            },
            "nukes" => O::Nukes { points: points()? },
            "rest" => O::Rest,
            "calm" => O::Calm,
            "focus" => O::Finish {
                work: CheatWork::Focus,
            },
            "research" if rest.is_empty() => O::Finish {
                work: CheatWork::Research,
            },
            "research" => O::Learn {
                tech: pick("technology", rest, &techs())?,
            },
            "build" => O::Finish {
                work: CheatWork::Building,
            },
            "opinion" => {
                let (who, by) = rest
                    .rsplit_once(char::is_whitespace)
                    .ok_or_else(|| usage.clone())?;
                O::Opinion {
                    target: power(who)?,
                    points: whole(by, &usage)?,
                }
            }
            "ally" => O::Ally {
                target: power(rest)?,
            },
            "peace" => O::EndWars { win: false },
            "win" => O::EndWars { win: true },
            "annex" => O::Annex {
                place: pick("place", rest, &self.cheat_places(content))?,
            },
            "yesmen" => O::Yesmen {
                on: match plain(rest).as_str() {
                    "" => !self.st().cheats.yesmen,
                    "on" => true,
                    "off" => false,
                    _ => return Err(usage),
                },
            },
            _ => return Err(format!("Unknown command \"{word}\".")),
        };
        Ok(CheatInput::Order(StrategyAction::Cheat(order)))
    }
    fn cheat_find(&self, content: &Content, text: &str) -> Vec<String> {
        let wanted = plain(text);
        let mut found: Vec<String> = vec![];
        for (what, list) in [("", self.cheat_places(content)), (" (technology)", techs())] {
            found.extend(
                list.into_iter()
                    .filter(|(code, l)| plain(l).contains(&wanted) || plain(code) == wanted)
                    .map(|(code, l)| format!("{l}{what}, code {code}")),
            );
        }
        let more = found.len().saturating_sub(20);
        found.truncate(20);
        if more > 0 {
            found.push(format!("{more} more; type a longer part of the name."));
        }
        if found.is_empty() {
            found.push(format!("Nothing is called \"{text}\"."));
        }
        found
    }

    pub(super) fn cheat_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &CheatOrder,
    ) -> Result<Quote, String> {
        use CheatOrder as O;
        if actor != &self.player {
            return Err("Only the player can cheat.".into());
        }
        let state = self.st();
        let foreign = |target: &CountryId| {
            if target == actor {
                Err("Choose another country.".to_string())
            } else if !state.nations.contains_key(target) {
                Err("Unknown country.".to_string())
            } else {
                Ok(())
            }
        };
        match order {
            O::Money { millions }
                if *millions == 0 || !(-MOST_MONEY..=MOST_MONEY).contains(millions) =>
            {
                return Err("That sum is out of range.".into());
            }
            O::Influence { points }
            | O::Prestige { points }
            | O::Approval { points }
            | O::Support { points }
            | O::Tension { points }
            | O::Infamy { points }
            | O::Force { points, .. }
            | O::Nukes { points }
            | O::Opinion { points, .. }
                if *points == 0 || !(-MOST_POINTS..=MOST_POINTS).contains(points) =>
            {
                return Err("That number is out of range.".into());
            }
            O::ClearDebt if self.countries[actor].debt.0 <= 0 => {
                return Err("You have no public debt.".into());
            }
            O::Nukes { points } => {
                if state.nuclear.nations.is_empty() {
                    return Err("Let one day pass first.".into());
                }
                if *points < 0 && self.nuclear_nation(actor).leg(NuclearLeg::Land).strength == 0 {
                    return Err("You have no land missiles to give up.".into());
                }
            }
            O::Calm if state.rebels.against(&actor.0).next().is_none() => {
                return Err("Nobody is rising against you.".into());
            }
            O::Finish { work } if !self.cheat_work_waits(actor, *work) => {
                return Err(match work {
                    CheatWork::Focus => "No national focus is under way.",
                    CheatWork::Research => "No research is under way.",
                    CheatWork::Building => "Nothing is being built or trained.",
                }
                .into());
            }
            O::Learn { tech: key } => {
                let t = tech(key).ok_or("Unknown technology.")?;
                match self.tech_status(actor, t) {
                    TechStatus::Known => return Err(format!("You already know {}.", t.name)),
                    TechStatus::Closed(why) => return Err(why),
                    _ => {}
                }
            }
            O::Opinion { target, .. } => foreign(target)?,
            O::Ally { target } => {
                foreign(target)?;
                if state.has_pact(actor, target, Pact::Alliance) {
                    return Err("You are already allies.".into());
                }
                if state.at_war(actor, target) {
                    return Err("You are at war. Type peace first.".into());
                }
            }
            O::EndWars { win } => {
                let mut wars = state.wars_of(actor).filter(|w| !win || w.leads(actor));
                if wars.next().is_none() {
                    return Err(if *win {
                        "You lead no war.".into()
                    } else {
                        "You are not at war.".into()
                    });
                }
            }
            O::Annex { place } => {
                if state.minors.contains_key(place) {
                    if (state.theatre.holdings.get(place))
                        .is_some_and(|h| &h.owner == actor && h.annexed)
                    {
                        return Err("That is already yours.".into());
                    }
                } else if self.cheat_ground(actor, place).is_empty() {
                    return Err(self.cheat_no_ground(content, actor, place));
                }
            }
            _ => {}
        }
        Ok(Quote::default())
    }
    /// Provinces an annexation would take. A power keeps its capital and is never deleted.
    fn cheat_ground(&self, actor: &CountryId, place: &str) -> Vec<(CountryId, String)> {
        let state = self.st();
        let whole = CountryId(place.into());
        state
            .provinces
            .provinces
            .iter()
            .filter(|(id, p)| *id == place || p.holder == whole.0)
            .map(|(id, p)| (CountryId(p.holder.clone()), id.clone()))
            .filter(|(holder, id)| {
                holder != actor
                    && state.nations.contains_key(holder)
                    && seat_province(holder) != Some(id.as_str())
                    && state.provinces_of(&holder.0).count() > 1
            })
            .collect()
    }
    fn cheat_no_ground(&self, content: &Content, actor: &CountryId, place: &str) -> String {
        match self.st().province_holder(place) {
            Some(h) if h == actor.0 => "That is already yours.".into(),
            Some(h) if self.st().nations.contains_key(&CountryId(h.into())) => format!(
                "That is the capital of {}, which it always keeps.",
                target_name(content, h)
            ),
            Some(_) => "That province governs itself and cannot be taken this way.".into(),
            None if place == actor.0 => "That is your own country.".into(),
            None => "Only the capital is left there, and a country always keeps it.".into(),
        }
    }
    fn cheat_work_waits(&self, id: &CountryId, work: CheatWork) -> bool {
        let state = self.st();
        let nation = &state.nations[id];
        let industry = &state.industry.nations[id];
        match work {
            CheatWork::Focus => nation.agenda.is_some(),
            CheatWork::Research => !industry.research.active.is_empty(),
            CheatWork::Building => {
                !nation.recruits.is_empty()
                    || state
                        .economy
                        .lands
                        .get(&id.0)
                        .is_some_and(|l| l.queue.iter().any(|q| q.ordered))
                    || !industry.research.projects.is_empty()
                    || state.provinces.projects.iter().any(|p| &p.payer == id)
                    || (state.nuclear.nations.get(id)).is_some_and(|n| !n.works.is_empty())
            }
        }
    }

    pub(super) fn cheat_apply(&mut self, content: &Content, id: &CountryId, order: &CheatOrder) {
        use CheatOrder as O;
        const REASON: &str = "Cheat";
        let gained = |what: &str, points: i32| format!("{what} {points:+}");
        let done = match order {
            O::Money { millions } => {
                if *millions > 0 {
                    self.strategy_receive(id, *millions, REASON);
                    format!("{} added to the Treasury", money_text(*millions))
                } else {
                    let paid = self.strategy_spend(id, Account::External, -millions, REASON, false);
                    format!("{} taken from the Treasury", money_text(paid))
                }
            }
            O::ClearDebt => {
                let country = &self.countries[id];
                let (debt, cash) = (country.debt.0, country.available_cash().0);
                // Money already promised elsewhere must not be used for this.
                self.strategy_receive(id, debt + (-cash).max(0), REASON);
                self.redeem_public_debt(content, id, debt);
                let left = self.countries[id].debt.0;
                if left > 0 {
                    format!("public debt repaid, except {}", money_text(left))
                } else {
                    format!("public debt of {} repaid", money_text(debt))
                }
            }
            O::Influence { points } => {
                self.nation_mut(id).gain_influence(points * 100);
                gained("influence", *points)
            }
            O::Prestige { points } => {
                self.nation_mut(id).gain_prestige(*points);
                gained("prestige", *points)
            }
            O::Approval { points } => {
                self.shift_approval(id, *points);
                gained("approval", *points)
            }
            O::Support { points } => {
                let c = &mut **self.countries.get_mut(id).expect("country");
                for v in [&mut c.legislative_support, &mut c.elite_support] {
                    *v = (*v + points).clamp(0, 100);
                }
                gained("legislature and elite support", *points)
            }
            O::Tension { points } => {
                let state = self.st_mut();
                state.tension = (state.tension + points).clamp(0, 100);
                gained("world tension", *points)
            }
            O::Infamy { points } => {
                self.add_infamy(id, *points, REASON);
                gained("infamy", *points)
            }
            O::Force { branch, points } => {
                let force = self.nation_mut(id).force_mut(*branch);
                *force = (*force + points).clamp(0, 999);
                gained(&branch.label().to_lowercase(), *points)
            }
            O::Nukes { points } => {
                self.cheat_nukes(content, id, *points);
                gained("nuclear missiles", *points)
            }
            O::Rest => {
                let n = self.nation_mut(id);
                n.readiness = 100;
                n.exhaustion = 0;
                "forces at full readiness, no war exhaustion".into()
            }
            O::Calm => {
                self.quell_risings(content, id);
                "every uprising against you is over".into()
            }
            O::Finish { work } => {
                self.cheat_finish(id, *work);
                format!("{} ends tomorrow", work.label().to_lowercase())
            }
            O::Learn { tech: key } => {
                let t = tech(key).expect("checked technology");
                self.focus_learn(content, id, t);
                format!("you now know {}", t.name)
            }
            O::Opinion { target, points } => {
                self.st_mut().shift_opinion(id, target, *points);
                gained(
                    &format!("opinion between you and {}", name(content, target)),
                    *points,
                )
            }
            O::Ally { target } => {
                if self.st().has_pact(id, target, Pact::Sanctions) {
                    self.lift_sanctions(content, id, target);
                    self.lift_sanctions(content, target, id);
                }
                self.sign_pact(id, target, Pact::Alliance);
                format!("alliance with {}", name(content, target))
            }
            O::EndWars { win } => {
                let wars: Vec<(u64, Option<bool>)> = self
                    .st()
                    .wars_of(id)
                    .filter(|w| !win || w.leads(id))
                    .map(|w| (w.id, if *win { w.side(id) } else { None }))
                    .collect();
                for (war, victory) in wars {
                    let manner = if *win { "Capitulation" } else { "Sudden peace" };
                    self.conclude_war(content, war, victory, manner);
                }
                if *win {
                    "your wars are won".into()
                } else {
                    "your wars are over".into()
                }
            }
            O::Annex { place } => {
                // The ordinary transfer rules shock the world; a cheat does not.
                let calm = self.st().statecraft.infamy.get(id).cloned();
                if self.st().minors.contains_key(place) {
                    self.occupy(content, id, place, 0);
                    if let Some(h) = self.th_mut().holdings.get_mut(place) {
                        h.recognised = true;
                        h.annexed = true;
                    }
                    self.territory_accounts(content, id);
                } else {
                    for (holder, province) in self.cheat_ground(id, place) {
                        self.cede_province(content, id, &holder, &province);
                    }
                }
                let infamy = &mut self.st_mut().statecraft.infamy;
                match calm {
                    Some(calm) => infamy.insert(id.clone(), calm),
                    None => infamy.remove(id),
                };
                format!("{} is yours", self.province_name(content, place))
            }
            O::Yesmen { on } => {
                self.st_mut().cheats.yesmen = *on;
                if *on {
                    "everyone accepts what you propose".into()
                } else {
                    "others decide for themselves again".into()
                }
            }
        };
        // Last, so that the client shows this and not a side effect.
        self.event(id, false, format!("Cheat: {done}."));
    }
    /// Leave one day of work, so that the ordinary rules complete it.
    fn cheat_finish(&mut self, id: &CountryId, work: CheatWork) {
        let tomorrow = CampaignDay::new(self.day.units() + 1);
        match work {
            CheatWork::Focus => {
                if let Some(a) = &mut self.nation_mut(id).agenda {
                    a.ready = tomorrow;
                }
            }
            CheatWork::Research => {
                let needs: Vec<i64> = (self.st().industry.nations[id].research.active.iter())
                    .map(|a| tech(&a.tech).map_or(a.done, |t| self.research_cost(id, t).0))
                    .collect();
                let industry = self.st_mut().industry.nations.get_mut(id).expect("nation");
                for (a, need) in industry.research.active.iter_mut().zip(needs) {
                    a.done = a.done.max(need);
                }
            }
            CheatWork::Building => {
                let state = self.st_mut();
                let nation = state.nations.get_mut(id).expect("nation");
                nation.recruits.iter_mut().for_each(|r| r.ready = tomorrow);
                let industry = state.industry.nations.get_mut(id).expect("nation");
                for p in &mut industry.research.projects {
                    p.done = p.done.max(p.need);
                }
                for p in state
                    .provinces
                    .projects
                    .iter_mut()
                    .filter(|p| &p.payer == id)
                {
                    p.done = p.days.saturating_sub(1).max(p.done);
                    p.trouble = None;
                    p.tested = true;
                }
                if let Some(l) = state.economy.lands.get_mut(&id.0) {
                    for q in l.queue.iter_mut().filter(|q| !q.private) {
                        q.done = q.points;
                    }
                    state.economy.open_ready();
                }
                if let Some(n) = state.nuclear.nations.get_mut(id) {
                    n.works.iter_mut().for_each(|w| w.ready = tomorrow);
                }
            }
        }
    }
}
