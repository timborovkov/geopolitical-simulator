//! Read-only views of provinces for clients, orders and the AI.
use super::*;

impl World {
    /// Name of a province, or of the smaller state that is one.
    pub fn province_name(&self, content: &Content, id: &str) -> String {
        province_profile(id).map_or_else(
            || crate::strategy::views::target_name(content, id),
            |p| p.name.clone(),
        )
    }
    /// Where the mood of a province is heading, by cause.
    pub fn province_mood_parts(&self, id: &str, occupied: bool) -> Vec<(String, i32)> {
        let state = self.st();
        let (Some(p), Some(profile)) = (state.province(id), province_profile(id)) else {
            return vec![];
        };
        let holder = CountryId(p.holder.clone());
        let approval = self.countries.get(&holder).map_or(50, |c| c.approval);
        let mut out = vec![("Approval of the government".to_string(), approval)];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                out.push((label.into(), v));
            }
        };
        add("Old quarrel with the capital", -profile.restive);
        add("Roads, power and services", (p.infrastructure - 50) / 8);
        add(
            "Industrial jobs",
            ((p.industry() - p.founded) * 2).clamp(-8, 8),
        );
        add(
            "Under a new flag",
            if holder == profile.country { 0 } else { -10 },
        );
        add("Under enemy occupation", if occupied { -30 } else { 0 });
        let rebels = &state.rebels;
        add(
            "Home rule",
            if rebels.home_rule.contains_key(id) {
                6
            } else {
                0
            },
        );
        add(
            "Fighting in the province",
            if rebels.rising_in(id).is_some_and(RebelRising::armed) {
                -6
            } else {
                0
            },
        );
        out
    }
}
/// Rough squared distance between two places in tenths of a degree.
pub(in crate::strategy) fn province_distance(a: [i32; 2], b: [i32; 2]) -> i64 {
    let mut dx = i64::from((a[0] - b[0]).abs());
    if dx > 1800 {
        dx = 3600 - dx;
    }
    let dy = i64::from(a[1] - b[1]);
    // Degrees of longitude shrink towards the poles.
    let high = i64::from((a[1] + b[1]).abs() / 20).min(80);
    let dx = dx * (100 - high * high / 90) / 100;
    dx * dx + dy * dy
}
