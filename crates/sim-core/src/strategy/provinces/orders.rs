//! Orders about provinces: where to build, what to connect, and foreign offers.
use super::*;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProvinceOrder {
    /// Expand an industry in a chosen province rather than the planners' favourite.
    Build { province: String, good: Good },
    /// Start the next stage of roads, a port or the grid.
    Improve {
        province: String,
        work: ProvinceWork,
    },
    /// Stop a project; half of what is left unspent comes back.
    Abandon { project: u64 },
    /// Answer a setback on a building site.
    Settle {
        project: u64,
        answer: ProvinceAnswer,
    },
    /// Build in somebody else's province.
    Offer {
        province: String,
        work: ProvinceWork,
        terms: ProvinceTerms,
    },
    /// Answer a foreign offer.
    Answer { offer: u64, accept: bool },
    /// Give a city another name; without one it gets its old name back.
    NameCity {
        province: String,
        city: CityKind,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
}
impl World {
    fn province_project(&self, id: u64) -> Result<&ProvinceProject, String> {
        self.st()
            .provinces
            .projects
            .iter()
            .find(|w| w.id == id)
            .ok_or_else(|| "That project is no longer under way.".into())
    }
    fn province_refund(w: &ProvinceProject) -> i64 {
        w.paid * i64::from(w.days - w.done) / i64::from(w.days.max(1)) / 2
    }
    pub(in crate::strategy) fn province_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &ProvinceOrder,
    ) -> Result<Quote, String> {
        let state = self.st();
        let mut q = Quote::default();
        let own = |id: &str| -> Result<String, String> {
            let place = self.province_name(content, id);
            match state.province_holder(id) {
                None => Err("Unknown province.".into()),
                Some(h) if h == actor.0 => Ok(place),
                Some(_) => Err(format!("{place} is not yours.")),
            }
        };
        match order {
            ProvinceOrder::Build { province, good } => {
                let place = own(province)?;
                let profile = province_profile(province)
                    .ok_or("Industry in smaller states is run by their own companies.")?;
                if good.info().extracted
                    && !profile.special(*good)
                    && state
                        .provinces_of(&actor.0)
                        .any(|(id, _)| province_profile(id).is_some_and(|p| p.special(*good)))
                {
                    return Err(format!("No {} worth digging for in {place}.", good.lower()));
                }
                if state.provinces.room(province) <= 0 {
                    return Err(format!(
                        "{place} is full at {} levels. Better roads or a stronger grid make room.",
                        state.provinces.capacity(province)
                    ));
                }
                if let Some(enemy) = self.occupied_provinces().get(province) {
                    return Err(format!(
                        "{place} is occupied by {}.",
                        crate::strategy::views::name(content, enemy)
                    ));
                }
                q = self.industry_terms(content, actor, &IndustryOrder::Expand { good: *good })?;
                let choices = self.province_choices(actor, *good);
                let best = choices.first().map_or(0, |c| c.score);
                let here = choices
                    .iter()
                    .find(|c| &c.province == province)
                    .map_or(0, |c| c.score);
                let behind = (best - here).clamp(0, 40);
                if behind > 0 {
                    q.days = q.days.map(|d| d * (100 + behind as u32) / 100);
                    q.lines.push(format!(
                        "{behind}% slower than at the best site, {}",
                        self.province_name(content, &choices[0].province)
                    ));
                }
                if let Some(c) = choices.iter().find(|c| &c.province == province) {
                    for (label, v) in &c.reasons {
                        q.lines.push(format!(
                            "{label}: {}{}",
                            if *v < 0 { "−" } else { "+" },
                            v.abs()
                        ));
                    }
                }
            }
            ProvinceOrder::NameCity {
                province,
                city,
                name,
            } => {
                own(province)?;
                self.city_rename_terms(province, *city, name.as_deref())?;
            }
            ProvinceOrder::Improve { province, work } => {
                own(province)?;
                self.province_work_refusal(content, province, *work)?;
                q.cash = Money(self.province_work_cost(content, province, *work));
                q.days = Some(self.province_work_days(content, province, *work));
                q.lines = self.province_work_lines(content, province, *work);
            }
            ProvinceOrder::Abandon { project } => {
                let w = self.province_project(*project)?;
                if &w.payer != actor {
                    return Err("Only the government that pays can stop this.".into());
                }
                q.lines.push(if w.terms.is_some() {
                    "Nothing comes back; what is built stays unfinished".into()
                } else {
                    format!(
                        "{} returns to the Treasury",
                        crate::strategy::money_text(Self::province_refund(w))
                    )
                });
            }
            ProvinceOrder::Settle { project, answer } => {
                let w = self.province_project(*project)?;
                if &w.payer != actor {
                    return Err("Only the government that pays can decide this.".into());
                }
                if w.trouble.is_none() {
                    return Err("The work is going to plan.".into());
                }
                match answer {
                    ProvinceAnswer::Pay => {
                        q.cash = Money((w.paid * 15 / 100).max(1));
                        q.lines.push("Work goes on at once".into());
                    }
                    ProvinceAnswer::Wait => {
                        q.lines.push("Opens 120 days later".into());
                    }
                    ProvinceAnswer::Cut => {
                        q.lines.push(format!(
                            "+{} infrastructure instead of +{}",
                            w.work.gain() / 2,
                            w.work.gain()
                        ));
                        q.lines.push("−4 mood in the province".into());
                    }
                }
            }
            ProvinceOrder::Offer {
                province,
                work,
                terms,
            } => return self.province_offer_terms(content, actor, province, *work, *terms),
            ProvinceOrder::Answer { offer, accept } => {
                let o = state
                    .provinces
                    .offers
                    .iter()
                    .find(|o| o.id == *offer)
                    .filter(|o| state.province_holder(&o.province) == Some(actor.0.as_str()))
                    .ok_or("That offer is no longer open.")?;
                if *accept {
                    self.province_work_refusal(content, &o.province, o.work)?;
                    q.days = Some(self.province_work_days(content, &o.province, o.work));
                    q.lines = self.province_host_lines(content, o);
                } else {
                    q.lines.push("−3 opinion: a polite refusal".into());
                }
            }
        }
        Ok(q)
    }
    pub(in crate::strategy) fn province_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &ProvinceOrder,
        quote: &Quote,
    ) -> Result<(), String> {
        match order {
            ProvinceOrder::Build { province, good } => {
                self.industry_apply(content, id, &IndustryOrder::Expand { good: *good }, quote)?;
                let works = self.st().industry.nations[id]
                    .works
                    .last()
                    .ok_or("The project was not queued.")?
                    .id;
                self.st_mut().provinces.sites.insert(
                    works,
                    ProvinceSite {
                        province: province.clone(),
                        good: *good,
                    },
                );
            }
            ProvinceOrder::Improve { province, work } => {
                let paid = self.strategy_spend(
                    id,
                    Account::Firms,
                    quote.cash.0,
                    "Provincial infrastructure",
                    true,
                );
                self.start_province_work(content, id, province, *work, None, paid);
                let place = self.province_name(content, province);
                self.event(
                    id,
                    false,
                    format!("Work begins on {} in {place}.", work.label().to_lowercase()),
                );
            }
            ProvinceOrder::Abandon { project } => {
                let w = self.province_project(*project)?.clone();
                self.st_mut()
                    .provinces
                    .projects
                    .retain(|x| x.id != *project);
                if w.terms.is_none() {
                    self.strategy_receive(id, Self::province_refund(&w), "Cancelled construction");
                } else {
                    self.st_mut()
                        .provinces
                        .leases
                        .retain(|l| l.project != *project);
                    let host = CountryId(w.host.clone());
                    if self.st().nations.contains_key(&host) {
                        self.st_mut().shift_opinion(id, &host, -10);
                    }
                }
                let place = self.province_name(content, &w.province);
                self.event(
                    id,
                    false,
                    format!("{} in {place} abandoned.", w.work.label()),
                );
            }
            ProvinceOrder::Settle { project, answer } => {
                if *answer == ProvinceAnswer::Pay {
                    self.strategy_spend(
                        id,
                        Account::Firms,
                        quote.cash.0,
                        "Provincial infrastructure",
                        true,
                    );
                }
                let s = &mut self.st_mut().provinces;
                let w = s
                    .projects
                    .iter_mut()
                    .find(|w| w.id == *project)
                    .ok_or("That project is no longer under way.")?;
                w.trouble = None;
                let (work, province) = (w.work, w.province.clone());
                match answer {
                    ProvinceAnswer::Pay => {}
                    ProvinceAnswer::Wait => w.days += 120,
                    ProvinceAnswer::Cut => {
                        w.smaller = true;
                        let p = s.provinces.get_mut(&w.province).expect("province");
                        p.mood = (p.mood - 4).max(0);
                    }
                }
                let text = format!(
                    "{} in {}: work goes on, {}.",
                    work.label(),
                    self.province_name(content, &province),
                    match answer {
                        ProvinceAnswer::Pay => "at a higher price",
                        ProvinceAnswer::Wait => "120 days late",
                        ProvinceAnswer::Cut => "on a smaller plan",
                    }
                );
                self.event(id, false, text);
            }
            ProvinceOrder::Offer {
                province,
                work,
                terms,
            } => self.province_offer_apply(content, id, province, *work, *terms, quote),
            ProvinceOrder::NameCity {
                province,
                city,
                name,
            } => self.city_rename(id, province, *city, name.as_deref())?,
            ProvinceOrder::Answer { offer, accept } => {
                self.province_offer_answer(content, *offer, *accept)
            }
        }
        Ok(())
    }
    pub(super) fn start_province_work(
        &mut self,
        content: &Content,
        payer: &CountryId,
        province: &str,
        work: ProvinceWork,
        terms: Option<ProvinceTerms>,
        paid: i64,
    ) -> u64 {
        let days = self.province_work_days(content, province, work);
        let host = self
            .st()
            .province_holder(province)
            .unwrap_or(province)
            .to_string();
        let id = self.st_mut().allocate();
        self.st_mut().provinces.projects.push(ProvinceProject {
            id,
            province: province.into(),
            work,
            host,
            payer: payer.clone(),
            terms,
            done: 0,
            days,
            paid,
            trouble: None,
            tested: false,
            smaller: false,
        });
        id
    }
}
