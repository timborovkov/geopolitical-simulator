//! How governments the player does not control choose their path.
use super::*;

impl World {
    /// A taste that stays the same for a whole campaign and differs between campaigns.
    fn focus_whim(&self, id: &CountryId, focus: &str) -> i32 {
        let h = crate::stable_hash(format!("{}:focus-path:{}:{focus}", self.seed, id.0).as_bytes());
        let mixed = (h ^ (h >> 29)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        ((mixed >> 33) % 46) as i32
    }
    /// How well a focus suits the government and the hour.
    fn focus_taste(&self, content: &Content, id: &CountryId, f: &NationalFocus) -> i32 {
        use FocusLimb as L;
        let state = self.st();
        let politics = self.polity(id);
        let bold = self.assertiveness(content, id);
        let threatened = state.tension >= 40 || state.wars_of(id).next().is_some();
        let poor = self.cash_reserve(content, id, 200) < 0;
        let weighs = is_world_power(&id.0);
        let mut taste = f.lean;
        taste += match f.limb {
            L::Economy if poor => 25,
            L::Economy => 10,
            L::Arms if threatened => 25,
            L::Arms => bold / 4 - 6,
            L::State if politics.unrest >= 30 || politics.legitimacy < 45 => 22,
            L::Society if self.countries[id].approval < 50 => 22,
            L::Society | L::State => 6,
            L::World => 8,
        };
        for reward in f.rewards() {
            taste += match reward {
                // Bold governments enjoy what careful ones avoid.
                FocusReward::Claim(_) | FocusReward::Rivalry(_) => (bold - 32) / 2,
                FocusReward::Heat(_, v) => v * (bold - 32) / 60,
                FocusReward::Infamy(v) => -v * (60 - bold).max(5) / 25,
                FocusReward::Offer(code, Pact::Alliance) => {
                    state.opinion(id, &CountryId((*code).into())) / 5
                }
                FocusReward::Law(law) => {
                    // A bill the ruling groups dislike is a poor plan.
                    let lean: i32 = politics
                        .coalition
                        .iter()
                        .map(|k| self.law_lean(id, *k, *law))
                        .sum();
                    lean * 2
                }
                // The plans of the world pack also weigh who gains, the streets and the purse,
                // so that a fork without a bill depends on the state of the country too.
                FocusReward::Group(kind, v) if weighs && politics.governs(*kind) => v / 2,
                FocusReward::Unrest(v) if weighs && politics.unrest >= 30 => -v / 2,
                FocusReward::Gain(EffectKind::Cash, v) if weighs && poor => v / 5,
                _ => 0,
            };
        }
        taste
    }
    /// Governments take breath between great undertakings: some twenty a decade, a few
    /// more for the restless and fewer for the sluggish.
    fn focus_resting(&self, id: &CountryId) -> bool {
        let years = self.day.units() as i32 / 73;
        let pace = 34 + (self.focus_whim(id, "pace") - 22) / 4;
        self.nation(id).completed.len() as i32 * 100 > 300 + years * pace
    }
    pub(in crate::strategy) fn focus_ai(&mut self, content: &Content, id: &CountryId) {
        let Some(plan) = focus_plan(id) else {
            return;
        };
        let missions: Vec<&str> = plan
            .focuses
            .iter()
            .filter(|f| f.is_mission() && self.focus_status(content, id, f.id) == FocusStatus::Open)
            .map(|f| f.id)
            .collect();
        for focus in missions {
            let focus = focus.into();
            self.ai_order(
                content,
                id,
                StrategyAction::Focus(FocusOrder::Claim { focus }),
            );
        }
        if self.nation(id).agenda.is_some() || self.focus_resting(id) {
            return;
        }
        let pull = |f: &NationalFocus| self.focus_taste(content, id, f) + self.focus_whim(id, f.id);
        let choice = plan
            .focuses
            .iter()
            .filter(|f| {
                !f.is_mission() && self.focus_status(content, id, f.id) == FocusStatus::Open
            })
            .filter(|f| {
                // At a fork, wait for the road this government would rather take.
                plan.rivals(f.id)
                    .iter()
                    .filter_map(|r| plan.focus(r))
                    .all(|r| {
                        matches!(
                            self.focus_status(content, id, r.id),
                            FocusStatus::Closed(_) | FocusStatus::Done(_)
                        ) || (pull(f), f.id) >= (pull(r), r.id)
                    })
            })
            .max_by_key(|f| {
                let mood = self.roll(&format!("focus:{}:{}", id.0, f.id), 30);
                (pull(f) + mood - plan.depth(f.id) as i32 * 2, f.id)
            })
            .map(|f| f.id);
        if let Some(focus) = choice {
            let focus = focus.into();
            self.ai_order(
                content,
                id,
                StrategyAction::Focus(FocusOrder::Start { focus }),
            );
        }
    }
}
