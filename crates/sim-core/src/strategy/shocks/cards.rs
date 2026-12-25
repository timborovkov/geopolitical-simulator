//! Decision cards about disasters and epidemics. They lie on the same desk as stories.
use super::super::views::{money_text, target_name};
use super::*;

const DISASTER: &str = "shock:";
const FEVER: &str = "fever:";
pub(in crate::strategy) fn is_shock_card(event: &str) -> bool {
    event.starts_with(DISASTER) || event.starts_with(FEVER)
}
enum Call {
    Disaster(u64),
    /// The first patients, then full hospitals.
    Fever(u64, bool),
}
fn read_call(event: &str) -> Option<Call> {
    if let Some(id) = event.strip_prefix(DISASTER) {
        return id.parse().ok().map(Call::Disaster);
    }
    let (id, stage) = event.strip_prefix(FEVER)?.split_once(':')?;
    Some(Call::Fever(id.parse().ok()?, stage == "full"))
}
fn tag(icon: &'static str, tone: i32, text: String) -> StoryTag {
    StoryTag { text, icon, tone }
}
/// Answers to a card about an epidemic: rules, and whether the world is told.
fn fever_choice(full: bool, option: usize) -> Option<(Curb, bool)> {
    let curb = match (full, option) {
        (false, 3) => return Some((Curb::None, true)),
        (_, 0) => Curb::Advice,
        (_, 1) => Curb::Restrict,
        (_, 2) => Curb::Lockdown,
        (true, 3) => Curb::None,
        _ => return None,
    };
    Some((curb, false))
}
impl World {
    /// Put a card on the player's desk, once for each occasion.
    pub(super) fn shock_calls(&mut self, content: &Content, event: &str) {
        if self.st().decisions.iter().any(|d| d.event == event) {
            return;
        }
        let Some(card) = self.shock_card(content, event) else {
            return;
        };
        let day = self.day;
        let me = self.player.clone();
        let state = self.st_mut();
        let id = state.allocate();
        state.decisions.push(PendingDecision {
            id,
            event: event.into(),
            day,
            expires: CampaignDay::new(day.units() + 30),
        });
        self.note_card();
        self.event(&me, true, format!("Decision needed: {}.", card.title));
    }
    /// Disasters that a card on the desk asks about.
    pub(super) fn disasters_asked(&self) -> Vec<u64> {
        (self.st().decisions.iter())
            .filter_map(|d| match read_call(&d.event)? {
                Call::Disaster(id) => Some(id),
                Call::Fever(..) => None,
            })
            .collect()
    }
    pub(in crate::strategy) fn shock_card(
        &self,
        content: &Content,
        event: &str,
    ) -> Option<StoryCard> {
        match read_call(event)? {
            Call::Disaster(id) => self.disaster_card(content, id),
            Call::Fever(id, full) => self.fever_card(content, id, full),
        }
    }
    fn disaster_card(&self, content: &Content, id: u64) -> Option<StoryCard> {
        let me = &self.player;
        let d = self.st().shocks.disaster(id)?;
        let place = self.disaster_place(content, d);
        let dry = d.hazard == Hazard::Drought;
        let what = main_safeguard(d.hazard);
        let grip = self.protection_grip(me);
        let ready = match d.ready {
            ..=250 => "There was hardly any",
            251..=600 => "There was some",
            _ => "There was good",
        };
        let mut text = format!(
            "{} {ready} protection of the kind that counts here ({}).",
            disaster_words(d, &place),
            what.label().to_lowercase()
        );
        if grip < 60 {
            text.push_str(
                " Many officials are poorly paid or corrupt, so part of any help will not arrive.",
            );
        }
        let options = (ReliefAnswer::ALL.iter().enumerate())
            .filter(|(_, a)| **a != ReliefAnswer::Hush || self.may_hush(me))
            .map(|(index, a)| {
                let mut tags = vec![];
                let price = self.relief_price(content, d, *a);
                if price > 0 {
                    tags.push(tag("coins", -1, format!("−{} cash", money_text(price))));
                }
                let (approval, legit) = self.relief_trust(me, d, *a);
                let sign = |v: i32| {
                    if v < 0 {
                        format!("−{}", -v)
                    } else {
                        format!("+{v}")
                    }
                };
                if approval != 0 {
                    tags.push(tag(
                        "smiley",
                        approval,
                        format!("{} approval", sign(approval)),
                    ));
                }
                if legit != 0 {
                    tags.push(tag("scales", legit, format!("{} legitimacy", sign(legit))));
                }
                match a {
                    ReliefAnswer::Local if !dry => {
                        tags.push(tag("house", -1, "Slow repairs".into()))
                    }
                    ReliefAnswer::Full => tags.push(tag("house", 1, "Faster repairs".into())),
                    ReliefAnswer::Abroad => {
                        tags.push(tag(
                            "handshake",
                            1,
                            "Money and teams from friendly governments".into(),
                        ));
                        tags.push(tag("star", -1, "−1 prestige".into()));
                    }
                    ReliefAnswer::Hush => tags.push(tag(
                        "warning",
                        -1,
                        format!("Risk of −{} legitimacy if it comes out", d.size * 2),
                    )),
                    ReliefAnswer::Local => {}
                }
                StoryOption {
                    index,
                    label: a.label().into(),
                    text: a.about().into(),
                    tags,
                    odds: None,
                    silent: *a == ReliefAnswer::Local,
                    returns: false,
                }
            })
            .collect();
        Some(StoryCard {
            title: format!("{} in {place}", d.hazard.label()),
            caption: String::new(),
            icon: d.hazard.icon().into(),
            text,
            options,
        })
    }
    fn fever_card(&self, content: &Content, id: u64, full: bool) -> Option<StoryCard> {
        let me = &self.player;
        let o = self.st().shocks.outbreak(id)?;
        let l = o.lands.get(&me.0)?;
        let elsewhere = o.known_in().saturating_sub(1);
        let mut text = if full {
            format!(
                "Hospitals are filling up. About {} people died of {} last week, {} so far.",
                count_text(l.week),
                o.name,
                count_text(l.dead)
            )
        } else {
            format!(
                "Doctors have found patients with {} in {}. {}. {}. It passes {}.",
                o.name,
                target_name(content, &me.0),
                o.catching_word(),
                o.deadly_word(),
                o.way.label().to_lowercase()
            )
        };
        if elsewhere > 0 {
            text.push_str(&format!(
                " {elsewhere} other {} reported it.",
                if elsewhere == 1 {
                    "country has"
                } else {
                    "countries have"
                }
            ));
        }
        if !full {
            let tracing = self.protection_of(&me.0, Safeguard::Clinics);
            text.push_str(match tracing {
                ..=300 => " There are few laboratories, and contacts are hard to trace.",
                301..=650 => " Laboratories can test some of the contacts.",
                _ => " Laboratories and contact tracers are ready.",
            });
        }
        let quiet = !full && o.told.is_none() && self.may_hide_fever(me);
        let now = self.protection(me).curb;
        let options = (0..4)
            .filter_map(|index| Some((index, fever_choice(full, index)?)))
            .filter(|(_, (_, hide))| !hide || quiet)
            .map(|(index, (curb, hide))| {
                let mut tags = vec![];
                if hide {
                    tags.push(tag("coins", 1, "Trade goes on".into()));
                    tags.push(tag("warning", -1, "Other countries are not warned".into()));
                } else {
                    let (income, production) = curb.price();
                    let cut = 100 - curb.contacts() - self.curb_leak(me, curb);
                    if cut > 0 {
                        tags.push(tag("users", 1, format!("People meet {cut}% less")));
                    }
                    if income != 0 {
                        let sum = super::super::views::bps(content, me, -income);
                        tags.push(tag("coins", -1, format!("−{} income a year", money_text(sum))));
                    }
                    if production != 0 {
                        tags.push(tag("factory", -1, format!("−{}% production", -production)));
                    }
                }
                StoryOption {
                    index,
                    label: if hide { "Say nothing".into() } else { curb.label().into() },
                    text: if hide {
                        "Doctors are told to keep quiet. The disease spreads without anybody looking for it.".into()
                    } else {
                        format!("{} You can change the rules at any time.", curb.about())
                    },
                    tags,
                    odds: None,
                    silent: if full { curb == now || now == Curb::None && index == 0 } else { index == 0 },
                    returns: false,
                }
            })
            .collect();
        Some(StoryCard {
            title: if full {
                format!("{}: hospitals are full", capital(&o.name))
            } else {
                format!("{} reaches the country", capital(&o.name))
            },
            caption: o.reach().into(),
            icon: "medic".into(),
            text,
            options,
        })
    }
    pub(in crate::strategy) fn shock_card_terms(
        &self,
        content: &Content,
        event: &str,
        option: usize,
    ) -> Result<Quote, String> {
        let card = self.shock_card(content, event).ok_or("Unknown option.")?;
        let shown = (card.options.iter())
            .find(|o| o.index == option)
            .ok_or("Your laws do not allow this answer.")?;
        let mut q = Quote::default();
        if let Some(Call::Disaster(id)) = read_call(event)
            && let Some(d) = self.st().shocks.disaster(id)
        {
            q.cash.0 = self.relief_price(content, d, ReliefAnswer::ALL[option]);
        }
        q.lines.extend(shown.tags.iter().map(|t| t.text.clone()));
        Ok(q)
    }
    pub(in crate::strategy) fn resolve_shock(
        &mut self,
        content: &Content,
        event: &str,
        option: usize,
        lapsed: bool,
    ) {
        let me = self.player.clone();
        let option = if lapsed {
            (self.shock_card(content, event))
                .and_then(|c| c.options.iter().find(|o| o.silent).map(|o| o.index))
                .unwrap_or(0)
        } else {
            option
        };
        match read_call(event) {
            Some(Call::Disaster(id)) => {
                self.answer_disaster(content, &me, id, ReliefAnswer::ALL[option.min(3)]);
            }
            Some(Call::Fever(id, full)) => {
                let Some((curb, hide)) = fever_choice(full, option) else {
                    return;
                };
                if !full {
                    self.fever_answer(content, id, hide);
                }
                if curb != self.protection(&me).curb {
                    self.set_curb(&me, curb);
                } else {
                    let text = if hide {
                        "Doctors are told to keep quiet about the outbreak."
                    } else {
                        "The rules against the epidemic stay as they are."
                    };
                    self.event(&me, false, text);
                }
            }
            None => {}
        }
    }
}
fn capital(text: &str) -> String {
    let mut out = text.to_string();
    if let Some(first) = out.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    out
}
