//! Where every borrower stands on 1 January 2000.
//!
//! `debt` is public debt at the end of 1999 as a share of GDP. Entries with a source were
//! read from the named public dataset on 23 December 2026 and rounded to a whole percent;
//! entries marked `Authored` are chosen for play because no official figure could be
//! opened and read exactly. Russia's figure is for the end of 2000; a recovering economy
//! had already shrunk the 1999 share of 101 percent. Everything else in the table (who
//! holds the debt, what it costs, how lenders remember the state and the freedom of the
//! central bank) is authored.
//!
//! `inflation` is the average rise of consumer prices in 2000, rounded to a tenth of a
//! percent, from World Bank indicator FP.CPI.TOTL.ZG (read on 23 December 2026 at
//! <https://api.worldbank.org/v2/country/BRA/indicator/FP.CPI.TOTL.ZG?date=1999:2000> and
//! the same address for the others). Cuba and North Korea publish none there; their
//! figures are authored.
use super::*;

simple_enum!(
    /// Where an opening debt figure comes from.
    CreditSource {
        GeneralGovernment => "International Monetary Fund, Global Debt Database: general government debt, 1999",
        CentralGovernment => "International Monetary Fund, Global Debt Database: central government debt, 1999",
        WorldEconomicOutlook => "International Monetary Fund, World Economic Outlook: general government gross debt, 1999",
        WorldBank => "World Bank, GC.DOD.TOTL.GD.ZS: central government debt, end of 2000",
        ExternalOnly => "World Bank, International Debt Statistics: public debt owed abroad, 1999",
        Authored => "Game value: no official figure could be read for this state",
    }
);
impl CreditSource {
    /// The public page the figure was read from.
    pub fn url(self) -> Option<&'static str> {
        match self {
            Self::GeneralGovernment => {
                Some("https://www.imf.org/external/datamapper/api/v1/GG_DEBT_GDP")
            }
            Self::CentralGovernment => {
                Some("https://www.imf.org/external/datamapper/api/v1/CG_DEBT_GDP")
            }
            Self::WorldEconomicOutlook => {
                Some("https://www.imf.org/external/datamapper/api/v1/GGXWDG_NGDP")
            }
            Self::WorldBank => {
                Some("https://api.worldbank.org/v2/country/RUS/indicator/GC.DOD.TOTL.GD.ZS")
            }
            Self::ExternalOnly => Some("https://datatopics.worldbank.org/debt/ids/"),
            Self::Authored => None,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct CreditOpening {
    pub country: &'static str,
    /// Percent of GDP.
    pub debt: i64,
    pub source: CreditSource,
    /// Percent held abroad.
    pub foreign: i64,
    /// Percent of what is held abroad that is owed in foreign money.
    pub foreign_money: i64,
    /// Average rate on the old debt, in basis points.
    pub coupon: i32,
    /// Points of trust earned before the campaign.
    pub standing: i32,
    pub inflation: i32,
    pub mandate: BankMandate,
    /// Terms of the old debt abroad where they are known to differ from the market's.
    pub abroad: Option<OldLoans>,
}
/// Loans from other states and development banks: long, and often almost free.
#[derive(Clone, Copy, Debug)]
pub struct OldLoans {
    /// Interest really paid in a year, in basis points of what is owed.
    pub interest: i32,
    /// Principal repaid in a year, likewise.
    pub repaid: i32,
}
#[allow(clippy::too_many_arguments)]
pub(in crate::strategy) const fn credit_of(
    country: &'static str,
    debt: i64,
    source: CreditSource,
    foreign: i64,
    foreign_money: i64,
    coupon: i32,
    standing: i32,
    inflation: i32,
    mandate: BankMandate,
) -> CreditOpening {
    CreditOpening {
        country,
        debt,
        source,
        foreign,
        foreign_money,
        coupon,
        standing,
        inflation,
        mandate,
        abroad: None,
    }
}
use BankMandate as M;
use CreditSource as S;
#[rustfmt::skip]
pub const CREDIT_OPENINGS: [CreditOpening; 15] = [
    credit_of("BRA", 65, S::CentralGovernment, 45, 60, 300, 48, 700, M::Guided),
    credit_of("CHN", 22, S::WorldEconomicOutlook, 15, 50, 290, 66, 30, M::Controlled),
    credit_of("CUB", 45, S::Authored, 70, 100, 230, 26, 300, M::Controlled),
    credit_of("DEU", 60, S::GeneralGovernment, 35, 0, 270, 88, 140, M::Independent),
    credit_of("FRA", 61, S::GeneralGovernment, 30, 0, 275, 86, 170, M::Independent),
    credit_of("GBR", 40, S::GeneralGovernment, 20, 0, 290, 84, 120, M::Independent),
    credit_of("IND", 71, S::GeneralGovernment, 15, 90, 260, 56, 400, M::Guided),
    credit_of("IRN", 22, S::WorldEconomicOutlook, 35, 100, 330, 44, 1450, M::Controlled),
    credit_of("JPN", 81, S::CentralGovernment, 8, 0, 130, 92, -70, M::Independent),
    credit_of("MMR", 90, S::Authored, 55, 100, 120, 38, -10, M::Controlled),
    credit_of("PRK", 40, S::Authored, 80, 100, 130, 24, 400, M::Controlled),
    credit_of("RUS", 62, S::WorldBank, 70, 85, 260, 65, 2080, M::Guided),
    credit_of("SAU", 95, S::Authored, 5, 0, 170, 76, -110, M::Guided),
    credit_of("USA", 59, S::GeneralGovernment, 30, 0, 285, 92, 340, M::Independent),
    credit_of("ZAF", 41, S::CentralGovernment, 20, 25, 380, 58, 530, M::Independent),
];
/// Every opening debt, those of later countries last.
pub fn credit_openings() -> impl Iterator<Item = &'static CreditOpening> {
    static FIRST: &[CreditOpening] = &CREDIT_OPENINGS;
    FIRST.iter().chain(power_kits().iter().map(|k| &k.credit))
}
pub fn credit_opening(id: &CountryId) -> &'static CreditOpening {
    static OTHER: CreditOpening = credit_of("", 33, S::Authored, 50, 50, 300, 50, 300, M::Guided);
    credit_openings()
        .find(|o| o.country == id.0)
        .unwrap_or(&OTHER)
}
/// Months until each part of the old debt falls due, and its share in percent.
const LADDER: [(u32, i64); 7] = [
    (9, 9),
    (20, 10),
    (38, 14),
    (59, 15),
    (92, 17),
    (140, 17),
    (200, 18),
];
/// The old debt of one country as a ladder of bonds.
pub(super) fn opening_bonds(
    content: &Content,
    id: &CountryId,
    start: CampaignDay,
    next: &mut u64,
) -> Vec<DebtInstrument> {
    let o = credit_opening(id);
    let total = (gdp(content, id) * o.debt + 99) / 100;
    let mut out = vec![];
    let total = match o.abroad {
        Some(terms) => {
            let abroad = total * o.foreign / 100;
            old_loans(&mut out, next, id, abroad, terms, start);
            total - abroad
        }
        None => total,
    };
    let mut left = total;
    // Each state's calendar is its own: a few months apart from the next one.
    let shift = (id.0.bytes().map(u32::from).sum::<u32>() % 11) * 20;
    for (months, share) in LADDER {
        // The last step takes what rounding left over.
        let step = if months == LADDER[LADDER.len() - 1].0 {
            left
        } else {
            total * share / 100
        };
        left -= step;
        let abroad = if o.abroad.is_some() {
            0
        } else {
            step * o.foreign / 100
        };
        let in_foreign = abroad * o.foreign_money / 100;
        for (holder, foreign_money, amount) in [
            (CreditHolder::Domestic, false, step - abroad),
            (CreditHolder::Foreign, false, abroad - in_foreign),
            (CreditHolder::Foreign, true, in_foreign),
        ] {
            if amount <= 0 {
                continue;
            }
            let term = match months {
                ..=24 => BondTerm::Short,
                25..=96 => BondTerm::Medium,
                _ => BondTerm::Long,
            };
            // Longer paper was sold at a little more.
            let rate = o.coupon + [-20, 0, 25][term.index()];
            out.push(bond(
                next,
                id,
                holder,
                term,
                foreign_money,
                amount,
                rate,
                start,
                CampaignDay::new(start.units() + months * 30 + shift),
            ));
        }
    }
    out
}
/// Old loans from abroad: a slice falls due in each of the first five years, as fast as
/// the country really repaid, and the rest over the thirty years after.
fn old_loans(
    out: &mut Vec<DebtInstrument>,
    next: &mut u64,
    id: &CountryId,
    total: i64,
    terms: OldLoans,
    start: CampaignDay,
) {
    let yearly = i64::from(terms.repaid.clamp(0, 1800));
    let slices = [1, 2, 3, 4, 5].map(|year| (year, yearly));
    let rest = 10_000 - 5 * yearly;
    let later = [8, 12, 17, 23, 30].map(|year| (year, rest / 5));
    let shift = (id.0.bytes().map(u32::from).sum::<u32>() % 11) * 20;
    let (mut share, mut placed) = (0, 0);
    for (year, part) in slices.into_iter().chain(later) {
        share += part;
        let upto = if year == 30 {
            total
        } else {
            total * share / 10_000
        };
        if upto > placed {
            out.push(bond(
                next,
                id,
                CreditHolder::Foreign,
                BondTerm::Long,
                true,
                upto - placed,
                terms.interest,
                start,
                CampaignDay::new(start.units() + year * 360 + shift),
            ));
            placed = upto;
        }
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn bond(
    next: &mut u64,
    id: &CountryId,
    holder: CreditHolder,
    term: BondTerm,
    foreign_money: bool,
    amount: i64,
    rate: i32,
    issued: CampaignDay,
    due: CampaignDay,
) -> DebtInstrument {
    let number = *next;
    *next += 1;
    DebtInstrument {
        id: LoanId(number),
        creditor: CreditorId(match &holder {
            CreditHolder::Domestic => format!("domestic:{}", id.0),
            CreditHolder::Foreign => format!("external:{}", id.0),
            CreditHolder::State(c) => format!("state:{}", c.0),
            CreditHolder::Lender => "international-lender".into(),
        }),
        currency: ReportingCurrency::Constant2000Credit,
        original_principal: Money(amount),
        outstanding: Money(amount),
        issued_day: issued,
        annual_rate_bps: BasisPoints::new(rate.max(0) as u32),
        maturity_day: Some(due),
        maturity_repaid: Some(Money(0)),
        last_maturity_payment_day: None,
        origin: DebtOrigin::Bond {
            holder,
            term,
            foreign_money,
            stopped: false,
        },
    }
}
