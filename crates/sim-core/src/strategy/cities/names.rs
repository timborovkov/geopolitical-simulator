//! What cities are called: the default from data, or what their government decided.
use super::*;

pub const CITY_NAME_LENGTH: usize = 32;

/// A usable name without surrounding spaces, or the reason why it is none.
pub fn checked_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    let n = name.chars().count();
    if n == 0 {
        return Err("Enter a name.".into());
    }
    if n > CITY_NAME_LENGTH {
        return Err(format!(
            "{n} characters. A name can have {CITY_NAME_LENGTH}."
        ));
    }
    if let Some(c) = name
        .chars()
        .find(|c| !(c.is_alphanumeric() || matches!(c, ' ' | '-' | '\'' | '.' | '’')))
    {
        return Err(if c.is_control() {
            "A name is a single line of text.".into()
        } else {
            format!("“{c}” cannot be part of a name.")
        });
    }
    if !name.chars().any(char::is_alphabetic) {
        return Err("A name needs at least one letter.".into());
    }
    if name.contains("  ") {
        return Err("Use single spaces.".into());
    }
    Ok(name.into())
}
impl World {
    /// What a city is called today. Empty when there is no such city.
    pub fn city_name(&self, province: &str, kind: CityKind) -> &str {
        self.strategy
            .as_ref()
            .and_then(|s| s.cities.change(province, kind)?.name.as_deref())
            .or_else(|| city_profile(province, kind).map(|c| c.name.as_str()))
            .unwrap_or_default()
    }
    /// The checked new name; `None` brings the old one back.
    pub(in crate::strategy) fn city_rename_terms(
        &self,
        province: &str,
        kind: CityKind,
        name: Option<&str>,
    ) -> Result<Option<String>, String> {
        let default = &city_profile(province, kind)
            .ok_or("There is no such city.")?
            .name;
        if self.st().theatre.ground.contains_key(province) {
            return Err("The province is under enemy occupation.".into());
        }
        let name = name.map(checked_name).transpose()?;
        let wanted = name.as_ref().unwrap_or(default);
        if wanted == self.city_name(province, kind) {
            return Err("That is its name already.".into());
        }
        let taken = city_group(province).is_some_and(|g| {
            g.hubs
                .iter()
                .any(|h| h.kind != kind && self.city_name(province, h.kind) == wanted)
        });
        if taken {
            return Err(format!("Another city here is called {wanted}."));
        }
        Ok(name.filter(|n| n != default))
    }
    pub(in crate::strategy) fn city_rename(
        &mut self,
        id: &CountryId,
        province: &str,
        kind: CityKind,
        name: Option<&str>,
    ) -> Result<(), String> {
        let name = self.city_rename_terms(province, kind, name)?;
        let before = self.city_name(province, kind).to_owned();
        let cities = &mut self.st_mut().cities;
        let mut change = cities.change(province, kind).cloned().unwrap_or_default();
        change.name = name;
        cities.keep(province, kind, change);
        let text = format!("{before} is now called {}.", self.city_name(province, kind));
        self.event(id, false, text);
        Ok(())
    }
}
