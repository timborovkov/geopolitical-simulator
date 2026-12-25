//! Opening values as of 1 January 2000, from `data/constitutions-2000.json`, and the
//! articles that follow from a system of rule where nobody has written them down yet.
use super::*;
use std::sync::OnceLock;

#[derive(Deserialize)]
struct OpeningFile {
    countries: BTreeMap<String, OpeningCountry>,
    measured: BTreeMap<String, Measured>,
}
#[derive(Deserialize)]
struct OpeningCountry {
    provisions: BTreeMap<String, Provision>,
    entrenched: Vec<String>,
    source: String,
    note: String,
    estimates: Estimates,
}
#[derive(Deserialize)]
struct Estimates {
    crown: i32,
    autonomy: i32,
    authority_shift: i32,
}
/// Published series up to 1999, from 0 to 1000; gaps stay gaps.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
struct Measured {
    elections: i32,
    liberty: i32,
    faith: Option<i32>,
    faith_measured: bool,
    reach: Option<i32>,
    courts: Option<i32>,
    law: Option<i32>,
    honesty: Option<i32>,
}
fn file() -> &'static OpeningFile {
    static FILE: OnceLock<OpeningFile> = OnceLock::new();
    FILE.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../../data/constitutions-2000.json"))
            .expect("the bundled constitutions are valid")
    })
}
/// Where the opening articles of a country come from: a link and a remark.
pub fn constitution_source(id: &CountryId) -> Option<(&'static str, &'static str)> {
    file()
        .countries
        .get(&id.0)
        .map(|c| (c.source.as_str(), c.note.as_str()))
}
/// Whether a survey stands behind the opening value of an axis of culture.
pub fn culture_measured(id: &CountryId, axis: CultureAxis) -> bool {
    let m = file().measured.get(&id.0);
    match axis {
        CultureAxis::Elections | CultureAxis::Liberty => m.is_some(),
        CultureAxis::Faith => m.is_some_and(|m| m.faith_measured),
        _ => false,
    }
}
impl Provision {
    /// Whether this value can exist under a system of rule.
    pub fn suits(self, regime: &Regime) -> bool {
        use Provision as P;
        use Regime as R;
        let elected = regime.competitive();
        match self {
            P::Republic => elected || *regime == R::Personalist,
            P::ConstitutionalCrown => elected,
            P::RulingCrown | P::ToCrown => *regime == R::AbsoluteMonarchy,
            P::ReligiousState | P::ToClergy | P::ChosenByClergy => *regime == R::Theocracy,
            P::PartyState | P::ToParty => *regime == R::SingleParty,
            P::ArmyState | P::ToArmy => *regime == R::Military,
            P::ToParliament => *regime == R::Parliamentary,
            P::ToPresident => *regime == R::Presidential,
            P::ToBoth => *regime == R::SemiPresidential,
            P::ToLeader => *regime == R::Personalist,
            P::PopularVote | P::ChosenByAssembly => elected || *regime == R::Personalist,
            P::Hereditary => elected || *regime == R::AbsoluteMonarchy,
            P::ChosenByParty => matches!(regime, R::SingleParty | R::Personalist),
            P::SelfAppointed => matches!(regime, R::Military | R::Personalist),
            P::ByDecree | P::Unbound | P::TermOpen => !elected,
            P::Ceremonial | P::Arbiter => elected,
            _ => true,
        }
    }
    /// What a system of rule brings with it when nothing else is known.
    pub fn usual(article: Article, regime: &Regime) -> Self {
        use Article as A;
        use Provision as P;
        use Regime as R;
        let elected = regime.competitive();
        let rights = |good, bad| if elected { good } else { bad };
        match article {
            A::Form => match regime {
                R::AbsoluteMonarchy => P::RulingCrown,
                R::Theocracy => P::ReligiousState,
                R::SingleParty => P::PartyState,
                R::Military => P::ArmyState,
                _ => P::Republic,
            },
            A::Answers => match regime {
                R::Parliamentary => P::ToParliament,
                R::Presidential => P::ToPresident,
                R::SemiPresidential => P::ToBoth,
                R::SingleParty => P::ToParty,
                R::AbsoluteMonarchy => P::ToCrown,
                R::Theocracy => P::ToClergy,
                R::Military => P::ToArmy,
                R::Personalist => P::ToLeader,
            },
            A::HeadChoice => match regime {
                R::Parliamentary => P::ChosenByAssembly,
                R::AbsoluteMonarchy => P::Hereditary,
                R::Theocracy => P::ChosenByClergy,
                R::SingleParty => P::ChosenByParty,
                R::Military => P::SelfAppointed,
                _ => P::PopularVote,
            },
            A::HeadPowers => match regime {
                R::Parliamentary => P::Ceremonial,
                R::Presidential | R::SemiPresidential | R::SingleParty | R::Theocracy => {
                    P::Governing
                }
                _ => P::Unbound,
            },
            A::TermLength => match regime {
                R::AbsoluteMonarchy | R::Military | R::Personalist => P::TermOpen,
                R::SingleParty | R::Theocracy => P::TermFive,
                _ => P::TermFour,
            },
            A::TermLimit => match regime {
                R::Presidential | R::SemiPresidential => P::TwoInRow,
                _ => P::NoLimit,
            },
            A::Houses => match regime {
                R::AbsoluteMonarchy | R::Military => P::NoHouse,
                _ => P::OneHouse,
            },
            A::Review => rights(P::PartialReview, P::NoReview),
            A::Territory => P::UnitaryState,
            A::Religion => match regime {
                R::Theocracy => P::ReligiousLaw,
                R::SingleParty => P::ReligionControlled,
                _ => P::Secular,
            },
            A::Speech => rights(P::SpeechLimited, P::SpeechDenied),
            A::Assembly => rights(P::AssemblyProtected, P::AssemblyDenied),
            A::Belief => rights(P::BeliefProtected, P::BeliefLimited),
            A::Equality => rights(P::EqualityProtected, P::EqualityLimited),
            A::Property => match regime {
                R::SingleParty => P::PropertyDenied,
                _ => P::PropertyLimited,
            },
            A::Trial => rights(P::TrialLimited, P::TrialDenied),
            A::Privacy => rights(P::PrivacyLimited, P::PrivacyDenied),
            A::Death => P::DeathRetained,
            A::Emergency => rights(P::ExecutiveShort, P::ExecutiveFree),
            A::Citizenship => P::ByDescent,
            A::Secession => P::SecessionBarred,
            A::Amending => match regime {
                R::AbsoluteMonarchy | R::Military => P::ByDecree,
                _ => P::TwoThirds,
            },
        }
    }
}
impl BasicLaw {
    pub(in crate::strategy) fn opening(id: &CountryId, regime: &Regime) -> Self {
        let written = file().countries.get(&id.0);
        let mut provisions: BTreeMap<Article, Provision> = Article::ALL
            .iter()
            .map(|a| {
                let value = written
                    .and_then(|c| c.provisions.get(a.key()).copied())
                    .filter(|p| p.suits(regime))
                    .or_else(|| known_term(id, regime).filter(|_| *a == Article::TermLength))
                    .unwrap_or_else(|| Provision::usual(*a, regime));
                (*a, value)
            })
            .collect();
        settle_crown(&mut provisions, regime);
        let crowned = provisions[&Article::HeadChoice] == Provision::Hereditary;
        let entrenched = Article::ALL
            .iter()
            .copied()
            .filter(|a| written.is_some_and(|c| c.entrenched.iter().any(|k| k == a.key())))
            .collect();
        Self {
            provisions,
            origin: regime.clone(),
            entrenched,
            culture: opening_culture(id, regime),
            capacity: opening_capacity(id, regime),
            breaches: vec![],
            first_sway: None,
            programme: None,
            interim: None,
            amendment: None,
            overhaul: None,
            promised: vec![],
            crown: crowned.then(|| Crown::opening(id)),
            annals: vec![],
        }
    }
}
/// The term the electoral calendar of a country already follows.
fn known_term(id: &CountryId, regime: &Regime) -> Option<Provision> {
    let office = term_office(id, regime);
    let known = power_kit(&id.0)?.terms.iter().find(|t| t.office == office);
    known.map(|t| Provision::term_of(t.years))
}
/// A crown and an inherited office always go together.
pub(in crate::strategy) fn settle_crown(list: &mut BTreeMap<Article, Provision>, regime: &Regime) {
    let crowned = matches!(
        list[&Article::Form],
        Provision::ConstitutionalCrown | Provision::RulingCrown
    );
    if crowned {
        list.insert(Article::HeadChoice, Provision::Hereditary);
    } else if list[&Article::HeadChoice] == Provision::Hereditary {
        list.insert(
            Article::HeadChoice,
            Provision::usual(Article::HeadChoice, regime),
        );
    }
}
fn opening_culture(id: &CountryId, regime: &Regime) -> PoliticalCulture {
    let elected = regime.competitive();
    let m = file().measured.get(&id.0).copied().unwrap_or(Measured {
        elections: if elected { 450 } else { 180 },
        liberty: if elected { 500 } else { 250 },
        ..Measured::default()
    });
    let crowned = *regime == Regime::AbsoluteMonarchy;
    let (crown, autonomy, shift) =
        file()
            .countries
            .get(&id.0)
            .map_or((if crowned { 700 } else { 100 }, 350, 0), |c| {
                (
                    c.estimates.crown,
                    c.estimates.autonomy,
                    c.estimates.authority_shift,
                )
            });
    // The less a country is used to votes and open talk, the readier it is for a strong hand.
    let authority = 150 + (1000 - (m.elections + m.liberty) / 2) * 7 / 10 + shift;
    PoliticalCulture {
        values: [
            m.elections,
            m.liberty,
            m.faith.unwrap_or(if *regime == Regime::Theocracy {
                850
            } else {
                500
            }),
            authority.clamp(0, 1000),
            crown,
            autonomy,
        ],
    }
}
fn opening_capacity(id: &CountryId, regime: &Regime) -> StateCapacity {
    let m = file().measured.get(&id.0).copied().unwrap_or_default();
    let plain = if regime.competitive() { 500 } else { 400 };
    let reach = m.reach.unwrap_or(plain);
    let law = m.law.unwrap_or(plain);
    StateCapacity {
        reach,
        officials: (2 * reach + law) / 3,
        courts: (m.courts.unwrap_or(plain) + law) / 2,
        honesty: m.honesty.unwrap_or(plain),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_file_answers_every_question_and_nothing_else() {
        let f = file();
        assert_eq!(f.countries.len(), 24);
        assert!(f.measured.len() > 160);
        for (code, c) in &f.countries {
            assert_eq!(c.provisions.len(), Article::ALL.len(), "{code}");
            for (key, p) in &c.provisions {
                assert_eq!(p.article().key(), key, "{code}");
            }
            for key in &c.entrenched {
                assert!(Article::ALL.iter().any(|a| a.key() == key), "{code}: {key}");
            }
            assert!(c.source.starts_with("https://"), "{code}");
        }
    }
    #[test]
    fn every_system_of_rule_has_a_complete_basic_law() {
        for regime in [
            Regime::Parliamentary,
            Regime::Presidential,
            Regime::SemiPresidential,
            Regime::SingleParty,
            Regime::AbsoluteMonarchy,
            Regime::Theocracy,
            Regime::Personalist,
            Regime::Military,
        ] {
            let law = BasicLaw::opening(&CountryId("XXX".into()), &regime);
            law.valid(&regime, CampaignDay::new(0)).unwrap();
        }
    }
}
