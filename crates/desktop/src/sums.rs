//! Sums of money on screen: in the player's own currency or in US dollars.
//!
//! The rules count in dollars of January 2000. That is what makes incomes of different years
//! and countries comparable. A sum in the player's own money is the same dollars at the rate
//! of January 2000, so it is in constant units too: a currency that falls does not make a
//! country look richer. What the currency buys abroad today stands on the currency page.
//!
//! This is the only place where sums are converted. Whatever compares countries uses
//! [`dollars`].
use eframe::egui;
use sim_core::MoneyUnit;
use std::cell::RefCell;

/// Why a sum in the player's money does not move with the exchange rate.
pub const EXPLAINED: &str = "Sums are in money of January 2000, so inflation and a falling \
exchange rate never look like higher income. Comparisons between countries stay in US dollars.";

struct Unit {
    /// With its space where the sign is a word.
    sign: String,
    per_dollar: f64,
}
thread_local! {
    static UNIT: RefCell<Option<Unit>> = const { RefCell::new(None) };
}
/// The money that sums are shown in from now on. `None` for US dollars.
pub fn count_in(unit: Option<MoneyUnit>) {
    let unit = unit.filter(|u| u.code != "USD").map(|u| {
        let word = u.sign.ends_with(|c: char| c.is_alphabetic() || c == '.');
        Unit {
            sign: format!("{}{}", u.sign, if word { "\u{a0}" } else { "" }),
            per_dollar: u.per_dollar_millionths as f64 / 1e6,
        }
    });
    UNIT.with(|u| *u.borrow_mut() = unit);
}
fn with<T>(show: impl FnOnce(&Unit) -> T) -> Option<T> {
    UNIT.with(|u| u.borrow().as_ref().map(show))
}
/// How a chart writes sums up to `most` millions of dollars: what to multiply them by, and
/// the name of the step, such as "€ billion".
pub fn step(most: f64) -> (f64, String) {
    with(|u| {
        let units = most.abs() * 1e6 * u.per_dollar;
        let (size, word) = [
            (1e15, "quadrillion"),
            (1e12, "trillion"),
            (1e9, "billion"),
            (1e6, "million"),
        ]
        .into_iter()
        .find(|(size, _)| units >= *size * 10.0)
        .unwrap_or((1e3, "thousand"));
        let sign = u.sign.trim_end();
        (1e6 * u.per_dollar / size, format!("{sign} {word}"))
    })
    .unwrap_or_else(|| (1e-3, "$ billion".into()))
}
/// Dollars as the game has always written them: 83276 million -> "83B".
fn plain(millions: i64) -> String {
    let v = millions.abs() as f64;
    if v >= 1_000_000.0 {
        format!("{:.2}T", v / 1_000_000.0)
    } else if v >= 10_000.0 {
        format!("{:.0}B", v / 1000.0)
    } else if v >= 1000.0 {
        format!("{:.1}B", v / 1000.0)
    } else {
        format!("{v:.0}M")
    }
}
/// An amount of units to three figures: 545584 -> "546K".
fn short(units: f64) -> String {
    let steps = [
        (1e15, "Q"),
        (1e12, "T"),
        (1e9, "B"),
        (1e6, "M"),
        (1e3, "K"),
        (1.0, ""),
    ];
    if units < 0.005 {
        return "0".into();
    }
    let mut at = steps.iter().position(|(s, _)| units >= *s).unwrap_or(5);
    // 999.7 thousand reads as one million.
    if at > 0 && (units / steps[at].0).round() >= 1000.0 {
        at -= 1;
    }
    let (step, suffix) = steps[at];
    let v = units / step;
    let places = if v >= 99.95 {
        0
    } else if v >= 9.995 {
        1
    } else {
        2
    };
    let mut text = format!("{v:.places$}");
    if places > 0 && !suffix.is_empty() {
        text.truncate(text.trim_end_matches('0').trim_end_matches('.').len());
    }
    format!("{text}{suffix}")
}
fn sign_of(value: i64) -> &'static str {
    if value < 0 { "-" } else { "" }
}
/// A sum given in millions of dollars, in the chosen money: "€82B" or "$83B".
pub fn money(millions: i64) -> String {
    let sign = sign_of(millions);
    with(|u| {
        let units = millions.unsigned_abs() as f64 * 1e6 * u.per_dollar;
        format!("{sign}{}{}", u.sign, short(units))
    })
    .unwrap_or_else(|| format!("{sign}${}", plain(millions)))
}
/// A sum given in single dollars, such as a wage or the price of a building.
pub fn cash(dollars: i64) -> String {
    let sign = sign_of(dollars);
    with(|u| {
        let units = dollars.unsigned_abs() as f64 * u.per_dollar;
        format!("{sign}{}{}", u.sign, short(units))
    })
    .unwrap_or_else(|| {
        let text = sim_core::eco_money(dollars.abs());
        format!("{sign}{text}")
    })
}
/// The same for hundredths of a dollar.
pub fn cents(cents: i64) -> String {
    let sign = sign_of(cents);
    with(|u| {
        let units = cents.unsigned_abs() as f64 / 100.0 * u.per_dollar;
        format!("{sign}{}{}", u.sign, short(units))
    })
    .unwrap_or_else(|| format!("{sign}${}.{:02}", cents.abs() / 100, cents.abs() % 100))
}
/// What marks a sum as dollars where others are not: "US$", or nothing.
pub fn mark() -> &'static str {
    with(|_| "US$").unwrap_or_default()
}
/// A sum that is compared between countries: always US dollars, and marked as such when
/// other sums are not.
pub fn dollars(millions: i64) -> String {
    let mark = with(|_| "US$").unwrap_or("$");
    format!("{}{mark}{}", sign_of(millions), plain(millions))
}
/// The sums in a text, back in dollars, for its tooltip: "€82B" -> "About US$83B". `None`
/// when there are none, or when sums are in dollars anyway.
pub fn in_dollars(text: &str) -> Option<String> {
    let found = with(|u| {
        let mut found = vec![];
        let mut rest = text;
        while let Some(at) = rest.find(&*u.sign) {
            rest = &rest[at + u.sign.len()..];
            let digits = rest
                .find(|c: char| !c.is_ascii_digit() && c != '.')
                .unwrap_or(rest.len());
            let Ok(v) = rest[..digits].trim_end_matches('.').parse::<f64>() else {
                continue;
            };
            let by = match rest[digits..].chars().next() {
                Some('K') => 1e3,
                Some('M') => 1e6,
                Some('B') => 1e9,
                Some('T') => 1e12,
                Some('Q') => 1e15,
                _ => 1.0,
            };
            if v > 0.0 {
                found.push(format!("US${}", short(v * by / u.per_dollar)));
            }
        }
        found
    })?;
    (!found.is_empty()).then(|| {
        let list = found.join(" and ");
        format!("About {list} at the rate of January 2000.")
    })
}
/// Add the dollar value of what a line says to its tooltip.
pub fn with_dollars(response: egui::Response, text: &str) -> egui::Response {
    match in_dollars(text) {
        Some(value) => response.on_hover_text(value),
        None => response,
    }
}
/// Rules write sums as "$12.3B", "$450 thousand" or "$33". Put them into the chosen money.
/// "US$12B" and signs such as "A$" stay as they are.
pub fn told(text: &str) -> String {
    let converts = text.contains('$') && with(|_| ()).is_some();
    if !converts {
        return text.into();
    }
    let mut out = String::with_capacity(text.len() + 8);
    let mut rest = text;
    while let Some(at) = rest.find('$') {
        let (before, sum) = rest.split_at(at);
        out.push_str(before);
        let tail = &sum[1..];
        let named = out.ends_with(|c: char| c.is_alphabetic());
        let digits = tail
            .find(|c: char| !c.is_ascii_digit() && !matches!(c, ',' | '.'))
            .unwrap_or(tail.len());
        let figure = tail[..digits].trim_end_matches(['.', ',']);
        let parsed = figure.replace(',', "").parse::<f64>().ok();
        let Some(value) = parsed.filter(|_| !named) else {
            out.push('$');
            rest = tail;
            continue;
        };
        rest = &tail[figure.len()..];
        let scale = [
            ("T", 1e12),
            ("B", 1e9),
            ("M", 1e6),
            ("K", 1e3),
            (" trillion", 1e12),
            (" billion", 1e9),
            (" million", 1e6),
            (" thousand", 1e3),
        ]
        .into_iter()
        .find(|(word, _)| {
            rest.strip_prefix(word)
                .is_some_and(|after| !after.starts_with(|c: char| c.is_alphanumeric()))
        });
        let mut units = value;
        if let Some((word, by)) = scale {
            rest = &rest[word.len()..];
            units *= by;
        }
        with(|u| {
            out.push_str(&u.sign);
            out.push_str(&short(units * u.per_dollar));
        });
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn unit(code: &str) -> MoneyUnit {
        let c = sim_core::world_currency(code).unwrap();
        MoneyUnit {
            code: c.code.clone(),
            name: c.name.clone(),
            many: c.many.clone(),
            sign: c.sign.clone(),
            per_dollar_millionths: c.per_dollar_millionths,
        }
    }
    #[test]
    fn sums_read_well_from_the_dinar_to_the_lira() {
        assert_eq!(money(83276), "$83B");
        assert_eq!(money(-1500), "-$1.5B");
        assert_eq!(told("Costs $12.3B."), "Costs $12.3B.");
        assert!(in_dollars("$5B").is_none());
        count_in(Some(unit("KWD")));
        assert_eq!(money(37_700), "KD\u{a0}11.5B");
        assert_eq!(money(1), "KD\u{a0}304K");
        assert_eq!(money(0), "KD\u{a0}0");
        count_in(Some(unit("TRL")));
        assert_eq!(money(200_000), "TL\u{a0}109Q");
        assert_eq!(money(1), "TL\u{a0}546B");
        assert_eq!(cents(5_000), "TL\u{a0}27.3M");
        count_in(Some(unit("EUR")));
        assert_eq!(money(-1500), "-€1.48B");
        assert_eq!(dollars(-1500), "-US$1.5B");
        assert_eq!(cash(1000), "€986");
        let (by, word) = step(1_000_000.0);
        assert_eq!(
            (word.as_str(), (1_000_000.0 * by).round()),
            ("€ billion", 986.0)
        );
        let hint = in_dollars("€82.1B · 40%").unwrap();
        assert_eq!(hint, "About US$83.2B at the rate of January 2000.");
        assert!(in_dollars("40%").is_none());
        count_in(Some(unit("USD")));
        assert_eq!(money(5), "$5M");
        count_in(None);
    }
    #[test]
    fn sentences_from_the_rules_follow_the_setting() {
        count_in(Some(unit("GBP")));
        let told_ = told("Pay $12.3B now, −$450 thousand later; $33 a barrel. US$5B, A$7M, $.");
        assert!(told_.starts_with("Pay £7.4"), "{told_}");
        assert!(
            told_.contains("−£27") && told_.contains("K later; £20."),
            "{told_}"
        );
        assert!(told_.ends_with("US$5B, A$7M, $."), "{told_}");
        // Once told, a sentence stays the same.
        assert_eq!(told(&told_), told_);
        assert!(told("Saved: $4B").starts_with("Saved: £"));
        assert!(told("$5Bonds").starts_with("£3."));
        count_in(None);
    }
}
