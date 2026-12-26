//! What goes wrong around an embassy, as short decisions with prices, odds and results.
//!
//! Every case is invented. The texts speak of "a member of staff" or "a dissident",
//! never of a real person or a real affair.
use super::*;

simple_enum!(
    TroubleKind {
        Spies => "Spy scandal",
        Asylum => "Asylum seeker in the embassy",
        Crowd => "Protest at the gate",
        Accident => "A diplomat's car",
        Microphones => "Microphones in the embassy",
        Prisoner => "A citizen in prison",
        QuietWord => "Confidential information",
    }
);
/// Days before a matter settles itself.
pub const TROUBLE_DAYS: u32 = 30;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Trouble {
    pub id: u64,
    pub kind: TroubleKind,
    /// Whose embassy it is, and in whose capital.
    pub owner: CountryId,
    pub host: CountryId,
    pub since: CampaignDay,
    pub expires: CampaignDay,
}
/// What an answer changes for the government that gives it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub opinion: i32,
    /// Their trust in the player's word.
    pub trust: i32,
    pub prestige: i32,
    pub approval: i32,
    /// Strength of the player's own network in the other country.
    pub network: i32,
    /// Rounds of staff the embassy loses.
    pub staff: i32,
}
/// A price, what is certain, and what is left to chance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Answer {
    pub label: &'static str,
    pub influence: i32,
    /// Ten-thousandths of GDP.
    pub cash: i32,
    pub sure: Outcome,
    /// Percent chance of the first outcome, otherwise the second.
    pub gamble: Option<(i32, Outcome, Outcome)>,
}
const NONE: Outcome = Outcome {
    opinion: 0,
    trust: 0,
    prestige: 0,
    approval: 0,
    network: 0,
    staff: 0,
};
const fn sure(label: &'static str, influence: i32, cash: i32, sure: Outcome) -> Answer {
    Answer {
        label,
        influence,
        cash,
        sure,
        gamble: None,
    }
}
const fn chance(
    label: &'static str,
    influence: i32,
    percent: i32,
    good: Outcome,
    bad: Outcome,
) -> Answer {
    Answer {
        label,
        influence,
        cash: 0,
        sure: NONE,
        gamble: Some((percent, good, bad)),
    }
}
const fn opinion(opinion: i32) -> Outcome {
    Outcome { opinion, ..NONE }
}

// The last answer in every list is free: it is what happens if nobody decides.
const SPIES_ABROAD: [Answer; 3] = [
    sure(
        "Admit it and bring the officer home",
        0,
        0,
        Outcome {
            opinion: -2,
            trust: 4,
            prestige: -2,
            network: -10,
            ..NONE
        },
    ),
    sure(
        "Trade the officer quietly for one of theirs",
        12,
        0,
        Outcome { opinion: 2, ..NONE },
    ),
    chance(
        "Deny everything",
        0,
        45,
        opinion(-4),
        Outcome {
            opinion: -10,
            staff: 1,
            network: -10,
            ..NONE
        },
    ),
];
const SPIES_AT_HOME: [Answer; 3] = [
    sure(
        "Put the officer on television and on a plane",
        3,
        0,
        Outcome {
            opinion: -10,
            approval: 1,
            staff: 1,
            ..NONE
        },
    ),
    chance(
        "Try to turn the officer",
        10,
        50,
        Outcome {
            network: 14,
            ..NONE
        },
        opinion(-8),
    ),
    sure(
        "Send the officer home without a word",
        0,
        0,
        Outcome {
            opinion: 2,
            trust: 3,
            ..NONE
        },
    ),
];
const ASYLUM_ABROAD: [Answer; 3] = [
    chance(
        "Smuggle the dissident out",
        10,
        60,
        Outcome {
            opinion: -8,
            prestige: 4,
            ..NONE
        },
        Outcome {
            opinion: -14,
            prestige: -1,
            staff: 1,
            ..NONE
        },
    ),
    sure(
        "Hand the dissident over",
        0,
        0,
        Outcome {
            opinion: 6,
            prestige: -3,
            ..NONE
        },
    ),
    sure(
        "Let the dissident stay in the guest room",
        0,
        0,
        Outcome {
            opinion: -5,
            prestige: 1,
            ..NONE
        },
    ),
];
const ASYLUM_AT_HOME: [Answer; 3] = [
    chance(
        "Press them to give the dissident up",
        8,
        45,
        Outcome {
            opinion: -2,
            prestige: 1,
            ..NONE
        },
        Outcome {
            opinion: -6,
            prestige: -2,
            ..NONE
        },
    ),
    sure(
        "Ring the compound with police",
        0,
        0,
        Outcome {
            opinion: -8,
            trust: -4,
            ..NONE
        },
    ),
    sure(
        "Let the dissident leave the country",
        0,
        0,
        Outcome {
            opinion: 5,
            prestige: -1,
            ..NONE
        },
    ),
];
const CROWD_ABROAD: [Answer; 3] = [
    sure("Pay for guards and a higher wall", 0, 1, NONE),
    chance(
        "Demand an apology in public",
        5,
        50,
        Outcome {
            opinion: -2,
            prestige: 3,
            ..NONE
        },
        Outcome {
            opinion: -6,
            prestige: -1,
            ..NONE
        },
    ),
    chance(
        "Close the shutters and wait",
        0,
        70,
        NONE,
        Outcome {
            opinion: -6,
            staff: 1,
            ..NONE
        },
    ),
];
const CROWD_AT_HOME: [Answer; 3] = [
    sure(
        "Send the police to protect the embassy",
        0,
        1,
        Outcome {
            opinion: 4,
            trust: 2,
            ..NONE
        },
    ),
    sure(
        "Praise the crowd's patriotism",
        3,
        0,
        Outcome {
            opinion: -9,
            trust: -4,
            approval: 1,
            ..NONE
        },
    ),
    chance(
        "Wait until the crowd leaves",
        0,
        65,
        opinion(-2),
        Outcome {
            opinion: -9,
            prestige: -2,
            staff: 1,
            ..NONE
        },
    ),
];
const ACCIDENT_ABROAD: [Answer; 3] = [
    sure(
        "Waive immunity and let the court decide",
        0,
        0,
        Outcome {
            opinion: 5,
            trust: 3,
            prestige: -1,
            ..NONE
        },
    ),
    sure(
        "Pay the family and fly the diplomat home",
        4,
        1,
        opinion(-1),
    ),
    sure(
        "Claim immunity",
        0,
        0,
        Outcome {
            opinion: -6,
            trust: -2,
            ..NONE
        },
    ),
];
const ACCIDENT_AT_HOME: [Answer; 3] = [
    chance(
        "Ask them to waive immunity",
        5,
        45,
        Outcome {
            opinion: 1,
            prestige: 2,
            ..NONE
        },
        opinion(-5),
    ),
    sure(
        "Expel the diplomat",
        3,
        0,
        Outcome {
            opinion: -8,
            approval: 1,
            staff: 1,
            ..NONE
        },
    ),
    sure(
        "Let the diplomat go",
        0,
        0,
        Outcome {
            opinion: 4,
            prestige: -1,
            ..NONE
        },
    ),
];
const MICROPHONES_ABROAD: [Answer; 3] = [
    chance(
        "Leave them in and feed them false information",
        8,
        55,
        Outcome {
            network: 12,
            ..NONE
        },
        Outcome {
            prestige: -1,
            ..NONE
        },
    ),
    sure(
        "Show them to the world's press",
        3,
        0,
        Outcome {
            opinion: -8,
            prestige: 3,
            ..NONE
        },
    ),
    sure(
        "Remove them and say nothing",
        0,
        0,
        Outcome { trust: 1, ..NONE },
    ),
];
const MICROPHONES_AT_HOME: [Answer; 3] = [
    sure(
        "Apologise and blame a junior officer",
        0,
        0,
        Outcome {
            opinion: -2,
            prestige: -2,
            trust: 2,
            ..NONE
        },
    ),
    sure(
        "Offer them a better building",
        3,
        1,
        Outcome { opinion: 3, ..NONE },
    ),
    sure(
        "Say you know nothing about it",
        0,
        0,
        Outcome {
            opinion: -6,
            trust: -3,
            ..NONE
        },
    ),
];
const PRISONER_ABROAD: [Answer; 3] = [
    chance(
        "Send the ambassador to the prison gate",
        6,
        60,
        Outcome {
            approval: 1,
            prestige: 1,
            ..NONE
        },
        opinion(-4),
    ),
    sure(
        "Buy the release with a quiet concession",
        12,
        0,
        Outcome {
            approval: 1,
            opinion: 1,
            ..NONE
        },
    ),
    sure(
        "Trust their courts",
        0,
        0,
        Outcome {
            opinion: 2,
            prestige: -1,
            ..NONE
        },
    ),
];
const PRISONER_AT_HOME: [Answer; 3] = [
    sure(
        "Pardon the visitor",
        0,
        0,
        Outcome {
            opinion: 5,
            trust: 2,
            prestige: -1,
            ..NONE
        },
    ),
    sure("Deport the visitor after a short trial", 3, 0, NONE),
    sure("Let the sentence stand", 0, 0, opinion(-6)),
];
const QUIET_WORD: [Answer; 2] = [
    sure(
        "Send the ambassador to propose a fresh start",
        8,
        0,
        Outcome {
            opinion: 7,
            trust: 3,
            ..NONE
        },
    ),
    sure("Thank them and change nothing", 0, 0, opinion(1)),
];

impl Trouble {
    pub fn involves(&self, id: &CountryId) -> bool {
        &self.owner == id || &self.host == id
    }
    pub fn other(&self, id: &CountryId) -> &CountryId {
        if &self.owner == id {
            &self.host
        } else {
            &self.owner
        }
    }
    /// The answers open to `me`; the last one is free and applies if nobody decides.
    pub fn answers(&self, me: &CountryId) -> &'static [Answer] {
        use TroubleKind as K;
        let abroad = &self.owner == me;
        match (self.kind, abroad) {
            (K::Spies, true) => &SPIES_ABROAD,
            (K::Spies, false) => &SPIES_AT_HOME,
            (K::Asylum, true) => &ASYLUM_ABROAD,
            (K::Asylum, false) => &ASYLUM_AT_HOME,
            (K::Crowd, true) => &CROWD_ABROAD,
            (K::Crowd, false) => &CROWD_AT_HOME,
            (K::Accident, true) => &ACCIDENT_ABROAD,
            (K::Accident, false) => &ACCIDENT_AT_HOME,
            (K::Microphones, true) => &MICROPHONES_ABROAD,
            (K::Microphones, false) => &MICROPHONES_AT_HOME,
            (K::Prisoner, true) => &PRISONER_ABROAD,
            (K::Prisoner, false) => &PRISONER_AT_HOME,
            (K::QuietWord, _) => &QUIET_WORD,
        }
    }
    /// What happened, as told to `me`.
    pub fn story(&self, content: &Content, me: &CountryId) -> String {
        use TroubleKind as K;
        let them = name(content, self.other(me));
        let text = match (self.kind, &self.owner == me) {
            (K::Spies, true) => format!(
                "{them} has caught a member of your embassy staff with cash and a list of names. The arrest is on their evening news."
            ),
            (K::Spies, false) => format!(
                "Your security service has caught a member of the embassy staff of {them} paying a clerk for papers. Nobody else knows yet."
            ),
            (K::Asylum, true) => format!(
                "A dissident has climbed the wall of your embassy in {them} and asks for asylum. Their police are parked outside."
            ),
            (K::Asylum, false) => format!(
                "A dissident you were looking for has walked into the embassy of {them} and will not come out."
            ),
            (K::Crowd, true) => format!(
                "Several thousand people are protesting at the gate of your embassy in {them}. The local police are slow to act."
            ),
            (K::Crowd, false) => format!(
                "Several thousand of your people are protesting at the gate of the embassy of {them}. The ambassador asks for protection."
            ),
            (K::Accident, true) => format!(
                "One of your diplomats in {them} has run down a cyclist after a reception. The family wants a trial."
            ),
            (K::Accident, false) => format!(
                "A diplomat of {them} has run down a cyclist in your capital after a reception. The papers want a trial."
            ),
            (K::Microphones, true) => format!(
                "Builders repairing your embassy in {them} have found microphones in the walls of the conference room."
            ),
            (K::Microphones, false) => format!(
                "The embassy of {them} has found microphones in its walls and blames your government."
            ),
            (K::Prisoner, true) => format!(
                "One of your citizens has been sentenced in {them} for taking photographs near a naval base. The case is widely reported at home."
            ),
            (K::Prisoner, false) => format!(
                "A visitor from {them} has been sentenced for taking photographs near one of your naval bases. Their government asks for mercy."
            ),
            (K::QuietWord, true) => format!(
                "A deputy minister of {them} has told your ambassador in private that better relations would serve both countries."
            ),
            (K::QuietWord, false) => format!(
                "The ambassador of {them} says in private that better relations would serve both countries."
            ),
        };
        crate::strategy::with_articles(&text)
    }
}
impl Outcome {
    /// Plain lines with numbers. `mine` says whether the embassy is the player's.
    fn lines(&self, them: &str, mine: bool) -> Vec<String> {
        let mut list = vec![];
        let mut add = |v: i32, what: &str| {
            if v != 0 {
                list.push(format!("{v:+} {what}").replace('-', "−"));
            }
        };
        add(self.opinion, &format!("opinion with {them}"));
        add(self.trust, &format!("trust from {them}"));
        add(self.prestige, "prestige");
        add(self.approval, "approval");
        add(
            self.network,
            "strength for your network there, if you run one",
        );
        if self.staff > 0 {
            list.push(if mine {
                "Your embassy loses part of its staff for about half a year".into()
            } else {
                "Their embassy loses part of its staff for about half a year".into()
            });
        }
        if list.is_empty() {
            list.push("Nothing more comes of it".into());
        }
        list
    }
}
impl World {
    /// The chance that a risky answer goes well. A career diplomat is worth ten points.
    pub fn trouble_odds(&self, trouble: &Trouble, me: &CountryId, option: usize) -> Option<i32> {
        let (percent, ..) = trouble.answers(me).get(option)?.gamble?;
        let steady = self
            .ambassador(me, trouble.other(me))
            .is_some_and(|a| a.calling == Calling::Career);
        Some(percent + if steady { 10 } else { 0 })
    }
    pub(super) fn trouble_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        id: u64,
        option: usize,
    ) -> Result<Quote, String> {
        let t = self
            .em()
            .troubles
            .iter()
            .find(|t| t.id == id && actor == &self.player)
            .ok_or("That matter is already settled.")?;
        let answer = t.answers(actor).get(option).ok_or("Unknown answer.")?;
        let them = name(content, t.other(actor));
        let mine = &t.owner == actor;
        let mut q = Quote {
            influence: answer.influence,
            cash: Money(self.bps(content, actor, answer.cash)),
            ..Default::default()
        };
        if answer.sure != NONE || answer.gamble.is_none() {
            q.lines = answer.sure.lines(&them, mine);
        }
        if let (Some(percent), Some((_, good, bad))) =
            (self.trouble_odds(t, actor, option), answer.gamble)
        {
            q.lines.push(format!(
                "{percent}% chance: {}",
                good.lines(&them, mine).join("; ")
            ));
            q.lines.push(format!(
                "{}% chance: {}",
                100 - percent,
                bad.lines(&them, mine).join("; ")
            ));
        }
        Ok(q)
    }
    pub(super) fn settle_trouble(&mut self, content: &Content, id: u64, option: usize) {
        let Some(index) = self.em().troubles.iter().position(|t| t.id == id) else {
            return;
        };
        let me = self.player.clone();
        let odds = self.trouble_odds(&self.em().troubles[index], &me, option);
        let t = self.em_mut().troubles.remove(index);
        let Some(answer) = t.answers(&me).get(option) else {
            return;
        };
        let them = t.other(&me).clone();
        let cost = self.bps(content, &me, answer.cash);
        if cost > 0 {
            self.strategy_spend(&me, Account::Firms, cost, t.kind.label(), false);
        }
        let mut results = vec![answer.sure];
        let mut verdict = "";
        if let (Some(percent), Some((_, good, bad))) = (odds, answer.gamble) {
            let well = self.roll(&format!("trouble:{id}"), 100) < percent;
            verdict = if well {
                " It works."
            } else {
                " It goes wrong."
            };
            results.push(if well { good } else { bad });
        }
        let mut lines = vec![];
        for r in results.into_iter().filter(|r| *r != NONE) {
            self.incident(&me, &them, t.kind.label(), r.opinion);
            self.shift_trust(&them, &me, r.trust);
            self.nation_mut(&me).gain_prestige(r.prestige);
            self.shift_approval(&me, r.approval);
            if r.network != 0
                && let Some(x) = self
                    .sc_mut()
                    .networks
                    .iter_mut()
                    .find(|x| x.owner == me && x.target == them)
            {
                nudge(&mut x.strength, r.network, 1, 100);
            }
            for _ in 0..r.staff {
                self.lose_staff(content, &t.owner, &t.host);
            }
            lines.extend(r.lines(&name(content, &them), t.owner == me));
        }
        if lines.is_empty() {
            lines.push("Nothing more comes of it".into());
        }
        self.event(
            &me,
            false,
            format!(
                "{} in the matter with {}: {}.{verdict} {}.",
                t.kind.label(),
                name(content, &them),
                answer.label,
                lines.join("; ")
            ),
        );
    }
    pub(super) fn open_trouble(
        &mut self,
        content: &Content,
        kind: TroubleKind,
        owner: &CountryId,
        host: &CountryId,
    ) {
        let me = self.player.clone();
        if owner != &me && host != &me
            || self.ties(owner, host) == Ties::Severed
            || self.em().troubles.len() >= 3
        {
            return;
        }
        let day = self.day;
        let id = self.st_mut().allocate();
        let trouble = Trouble {
            id,
            kind,
            owner: owner.clone(),
            host: host.clone(),
            since: day,
            expires: CampaignDay::new(day.units() + TROUBLE_DAYS),
        };
        self.event(&me, true, trouble.story(content, &me));
        let state = self.em_mut();
        state.troubles.push(trouble);
        state.last_trouble = Some(day);
    }
    /// Agents were caught. The embassy they worked from pays for it.
    pub(in crate::strategy::statecraft) fn embassy_exposed(
        &mut self,
        content: &Content,
        owner: &CountryId,
        host: &CountryId,
    ) {
        if self.ties(owner, host) <= Ties::Interests {
            return;
        }
        if owner == &self.player || host == &self.player {
            self.open_trouble(content, TroubleKind::Spies, owner, host);
        } else if self.roll(&format!("exposed:{}:{}", owner.0, host.0), 100) < 60 {
            self.plan_reprisal(host, owner);
        }
    }
}
