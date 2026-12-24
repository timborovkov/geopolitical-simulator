//! The shape of one added country. Every field is required: leave one out and the
//! country does not compile. Historical facts belong in the docs with their sources;
//! everything that measures play (forces, levels, opinions, weights) is authored.
use super::*;

pub(in crate::strategy) struct PowerKit {
    pub code: &'static str,
    /// Region it had as a smaller state; organisations and stories still ask for it.
    pub home: &'static str,
    /// A country of the base pack with the same system of rule, whose neutral entries
    /// (portfolios, electoral authority, institutions) are copied under the new code.
    pub template: &'static str,
    pub facts: PowerFacts,
    pub parties: &'static [KitParty],
    /// Parties without a place on 1 January 2000 because a coup suspended them, with
    /// their economic and social views. They return first when parties are allowed.
    pub suspended: &'static [(&'static str, (i32, i32))],
    /// Parties in government; the first one leads it.
    pub coalition: &'static [&'static str],
    pub profile: KitNation,
    /// Opinion and pacts with other powers. Pairs of two added countries are listed by
    /// the later one.
    pub relations: &'static [(&'static str, i32, &'static [Pact])],
    pub agendas: [KitAgenda; 3],
    /// Opening influence in smaller states.
    pub leanings: &'static [(&'static str, i32)],

    // Politics.
    pub politics: Opening,
    pub modern_laws: ModernLaws,
    pub society: SocialOpening,
    pub names: Names,
    pub regions: &'static [VoteRegion],
    pub terms: &'static [Term],
    /// Empty only for a country without an assembly.
    pub houses: &'static [House],
    pub ballot: BallotSystem,
    /// Tenths of a percent a party needs for its first seat.
    pub threshold: i32,
    pub turnout: i32,

    // Economy.
    pub industry: IndustryProfile,
    pub character: Character,
    pub habits: ResearchHabits,
    pub credit: CreditOpening,
    pub currency: CurrencyOpening,
    /// Thousandths of the smaller states' joint needs that left with this country.
    pub former_need: i64,
    pub sells_energy: bool,

    // Arms.
    pub forces: KitForces,
    pub nuclear: KitNuclear,

    // The world.
    pub interests: &'static [Interest],
    pub stakes: &'static [(FlashpointId, FlashpointStake)],
    pub ties: &'static [(&'static str, Ties, &'static str)],
    pub envoys: Pool,
    pub infamy: i32,
    /// Organisations are named after the city they were founded in.
    pub city: &'static str,

    pub provinces: &'static [KitProvince],
    pub brief: PowerBrief,
}
/// Facts and opening values of the country itself.
pub(in crate::strategy) struct PowerFacts {
    pub name: &'static str,
    pub capital: &'static str,
    pub regime: &'static str,
    /// Head of government, and the title of the office.
    pub executive: &'static str,
    pub office: &'static str,
    /// ISO code of the money in use on 1 January 2000.
    pub currency: &'static str,
    /// World Bank, year 2000.
    pub population: i64,
    /// World Bank, year 2000, million current US dollars, with the published figure.
    pub gdp: i64,
    pub gdp_published: &'static str,
    pub tax: i32,
    pub services: i32,
    pub welfare: i32,
    pub energy: i32,
    pub food: i32,
    pub capacity: i32,
    pub approval: i32,
    /// Longitude and latitude of the capital, whole degrees.
    pub at: [i32; 2],
    pub territorial_form: &'static str,
}
pub(in crate::strategy) struct KitParty {
    pub profile: Profile,
    pub name: &'static str,
    /// A person, or "Collective leadership".
    pub leader: &'static str,
    pub ideology: &'static str,
    /// Percent of the lower house.
    pub seats: i32,
    pub speaks_for: &'static [GroupKind],
    /// Wanted income tax, services and welfare: importance, least, most. `None` where
    /// a party's wishes are unknown.
    pub wants: Option<[(i32, i32, i32); 3]>,
}
pub(in crate::strategy) struct KitNation {
    pub color: [u8; 3],
    pub army: i32,
    pub navy: i32,
    pub air: i32,
    pub envoys: i32,
    pub prestige: i32,
    pub assertiveness: i32,
    /// Powers across a land border.
    pub neighbours: &'static [&'static str],
    pub trait_name: &'static str,
    pub trait_text: &'static str,
    pub trait_effects: &'static [(EffectKind, i32)],
}
pub(in crate::strategy) struct KitAgenda {
    pub name: &'static str,
    pub icon: &'static str,
    pub text: &'static str,
    /// The last entry names a power or region for effects that need one.
    pub effects: &'static [(EffectKind, i32, Option<&'static str>)],
}
/// Which way a computer government turns at the forks of research.
pub(in crate::strategy) struct ResearchHabits {
    pub carriers: bool,
    pub fast_trains: bool,
    pub engineered_crops: bool,
    pub new_reactors: bool,
}
pub(in crate::strategy) struct KitForces {
    pub officers: Officers,
    /// Formations and their share of the branch in percent.
    pub army: &'static [(FormationKind, i32)],
    pub navy: &'static [(FormationKind, i32)],
    pub air: &'static [(FormationKind, i32)],
    pub doctrine: Option<Doctrine>,
    pub steps: i32,
    /// Smaller states across a land border.
    pub borders: &'static [&'static str],
    /// Land fronts with neighbouring powers.
    pub fronts: &'static [(&'static str, Terrain, &'static str)],
    /// Troops trained for the cold.
    pub winter: bool,
}
pub(in crate::strategy) struct KitNuclear {
    /// Strength of land missiles, submarines and aircraft, then early warning.
    pub force: Option<([i32; 3], i32)>,
    pub civil: i32,
    /// Party to the non-proliferation treaty.
    pub treaty: bool,
    pub test_ban: AccordStage,
    /// Under the American umbrella through an alliance.
    pub sheltered: bool,
}
pub(in crate::strategy) struct KitProvince {
    pub key: &'static str,
    pub name: &'static str,
    /// Thousandths of the country's people and output.
    pub people: i32,
    pub economy: i32,
    pub infrastructure: i32,
    pub restive: i32,
    pub port: bool,
    pub at: [i32; 2],
    pub specialities: &'static [Good],
    pub divisions: &'static [&'static str],
}
/// The page a player reads before choosing a country.
pub struct PowerBrief {
    /// 0 gentle, 1 balanced, 2 demanding, 3 harsh.
    pub challenge: u8,
    pub appeal: &'static str,
    pub problems: [&'static str; 3],
    pub plan: [&'static str; 3],
}
pub(in crate::strategy) const fn stake_of(
    power: &'static str,
    side: Option<usize>,
    weight: i32,
) -> FlashpointStake {
    FlashpointStake {
        power,
        side,
        weight,
    }
}
#[allow(clippy::too_many_arguments)]
pub(in crate::strategy) const fn province(
    key: &'static str,
    name: &'static str,
    people: i32,
    economy: i32,
    infrastructure: i32,
    restive: i32,
    port: bool,
    at: [i32; 2],
    specialities: &'static [Good],
    divisions: &'static [&'static str],
) -> KitProvince {
    KitProvince {
        key,
        name,
        people,
        economy,
        infrastructure,
        restive,
        port,
        at,
        specialities,
        divisions,
    }
}
