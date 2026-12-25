//! Opening values as of 1 January 2000, from `data/constitutions-2000.json`, and the
//! articles that follow from a system of rule where nobody has written them down yet.
use super::*;
use std::sync::OnceLock;

#[derive(Deserialize)]
struct OpeningFile {
    countries: BTreeMap<String, OpeningCountry>,
    /// Plain facts of the countries without a full row, by article.
    plain: BTreeMap<String, PlainFacts>,
    /// Personal rulers whose written term is that of a president.
    president_terms: Vec<String>,
    judged: Judgements,
}
#[derive(Deserialize)]
struct PlainFacts {
    #[cfg(test)]
    source: String,
    values: BTreeMap<Provision, Vec<String>>,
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
/// Judgements of this project in five steps; see `data/README.md`.
#[derive(Deserialize)]
struct Judgements {
    elections: Vec<Judged>,
    liberty: Vec<Judged>,
    faith: Vec<Judged>,
    reach: Vec<Judged>,
    courts: Vec<Judged>,
    honesty: Vec<Judged>,
}
/// One step, shared by the countries it names.
#[derive(Deserialize)]
struct Judged {
    step: i32,
    countries: Vec<String>,
}
/// The judged value of a country from 0 to 1000: 100 for the lowest step, 900 for the highest.
fn judged(list: &[Judged], id: &CountryId) -> Option<i32> {
    let found = list.iter().find(|j| j.countries.contains(&id.0))?;
    Some(found.step * 200 - 100)
}
fn file() -> &'static OpeningFile {
    static FILE: OnceLock<OpeningFile> = OnceLock::new();
    FILE.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../../data/constitutions-2000.json"))
            .expect("the bundled constitutions are valid")
    })
}
/// What the data file says about an article of a country that opens under this rule.
pub(in crate::strategy) fn written_article(
    id: &CountryId,
    article: Article,
    regime: &Regime,
) -> Option<Provision> {
    let f = file();
    let full = f.countries.get(&id.0);
    let value = match full {
        Some(c) => c.provisions.get(article.key()).copied(),
        None => f.plain.get(article.key()).and_then(|facts| {
            let mut all = facts.values.iter();
            all.find(|(_, named)| named.contains(&id.0)).map(|v| *v.0)
        }),
    };
    value.filter(|p| p.suits(regime))
}
/// Whether the written term of a personal ruler is that of a president, so that parliament
/// keeps its own.
pub(in crate::strategy) fn term_of_a_president(id: &CountryId) -> bool {
    file().president_terms.contains(&id.0)
}
/// Where the opening articles of a country come from: a link and a remark.
pub fn constitution_source(id: &CountryId) -> Option<(&'static str, &'static str)> {
    file()
        .countries
        .get(&id.0)
        .map(|c| (c.source.as_str(), c.note.as_str()))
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
                let value = written_article(id, *a, regime)
                    .or_else(|| known_term(id, regime).filter(|_| *a == Article::TermLength))
                    .or_else(|| reigning(id, regime).filter(|p| p.article() == *a))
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
/// An elected government under a monarch; ruling monarchs follow from the regime.
fn reigning(id: &CountryId, regime: &Regime) -> Option<Provision> {
    (table_monarchy(id) && regime.competitive()).then_some(Provision::ConstitutionalCrown)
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
pub(in crate::strategy) fn opening_culture(id: &CountryId, regime: &Regime) -> PoliticalCulture {
    let elected = regime.competitive();
    let j = &file().judged;
    let elections = judged(&j.elections, id).unwrap_or(if elected { 500 } else { 100 });
    let liberty = judged(&j.liberty, id).unwrap_or(if elected { 500 } else { 300 });
    let attached = match known_crown(id) {
        _ if *regime == Regime::AbsoluteMonarchy => 700,
        // Respect for the monarch says how firmly the crown stands.
        Some(c) => c.respect * 10,
        None => 100,
    };
    let (crown, autonomy, shift) = file().countries.get(&id.0).map_or((attached, 350, 0), |c| {
        (
            c.estimates.crown,
            c.estimates.autonomy,
            c.estimates.authority_shift,
        )
    });
    // The less a country is used to votes and open talk, the readier it is for a strong hand.
    let authority = 150 + (1000 - (elections + liberty) / 2) * 7 / 10 + shift;
    PoliticalCulture {
        values: [
            elections,
            liberty,
            judged(&j.faith, id).unwrap_or(if *regime == Regime::Theocracy {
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
    let j = &file().judged;
    let plain = if regime.competitive() { 500 } else { 400 };
    let value = |list| judged(list, id).unwrap_or(plain);
    let (reach, courts) = (value(&j.reach), value(&j.courts));
    StateCapacity {
        reach,
        officials: (2 * reach + courts) / 3,
        courts,
        honesty: value(&j.honesty),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_file_answers_every_question_and_nothing_else() {
        let f = file();
        assert_eq!(f.countries.len(), 55);
        let j = &f.judged;
        for list in [
            &j.elections,
            &j.liberty,
            &j.faith,
            &j.reach,
            &j.courts,
            &j.honesty,
        ] {
            let all: Vec<&String> = list.iter().flat_map(|j| &j.countries).collect();
            assert!(all.len() > 160);
            assert!(list.iter().all(|j| (1..=5).contains(&j.step)));
            for code in f.countries.keys() {
                assert!(all.contains(&code), "{code}");
            }
        }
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
    /// The system of rule a country of the tables opens with.
    fn opening_regime(code: &str) -> Regime {
        let known = power_kit(code)
            .and_then(|k| serde_json::from_value(serde_json::json!(k.facts.regime)).ok());
        known
            .or_else(|| regional_regime(code))
            .expect("a government")
    }
    #[test]
    fn plain_facts_hold_for_every_country_without_a_full_row() {
        let f = file();
        let mut named = std::collections::BTreeSet::new();
        for (key, facts) in &f.plain {
            assert!(facts.source.starts_with("https://"), "{key}");
            for (value, codes) in &facts.values {
                assert_eq!(value.article().key(), key);
                for code in codes {
                    assert!(!f.countries.contains_key(code), "{code} has a full row");
                    let regime = opening_regime(code);
                    let law = BasicLaw::opening(&CountryId(code.clone()), &regime);
                    law.valid(&regime, CampaignDay::new(0)).unwrap();
                    assert!(law.has(*value), "{code}: {value:?} under {regime:?}");
                    named.insert(code.clone());
                }
            }
        }
        assert_eq!(named.len(), 119);
        let all = named.iter().chain(f.countries.keys());
        assert_eq!(all.count(), 174);
    }
    #[test]
    fn the_further_countries_keep_every_written_article() {
        let full = "GBR USA FRA DEU RUS CHN IND JPN BRA ZAF SAU IRN CUB PRK MMR ITA TUR PAK POL UKR FIN KOR CAN EGY";
        for (code, c) in &file().countries {
            if full.contains(code.as_str()) {
                continue;
            }
            let regime = opening_regime(code);
            for p in c.provisions.values() {
                assert!(p.suits(&regime), "{code}: {p:?} under {regime:?}");
            }
            let law = BasicLaw::opening(&CountryId(code.clone()), &regime);
            law.valid(&regime, CampaignDay::new(0)).unwrap();
            assert!(c.provisions.values().all(|p| law.has(*p)), "{code}");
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
