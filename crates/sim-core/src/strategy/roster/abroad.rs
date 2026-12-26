//! War, peace and union among full nations that keep a face among the smaller states.
//!
//! The older rules treat a smaller state as a place: it is invaded, handed over and
//! joined to a country. A full nation is attacked in a declared war, answers with its
//! friends, loses its land province by province and decides itself whom it follows.
//! Every function here does nothing for the countries of the earlier packs.
use super::super::views::{name, target_name};
use super::*;

/// Opinion from which a power that takes sides in a dispute is believed to defend a party.
const BACKED: i32 = 20;
/// Quarrels of the older powers with further countries that they fought over themselves:
/// American and British aircraft patrolled and bombed Iraq through 1999.
const OWN_QUARRELS: [(&str, &str); 2] = [("USA", "IRQ"), ("GBR", "IRQ")];
/// Weight of a reason, born in the campaign, that sends an army far away.
const HEAVY_GROUND: i32 = 40;
/// Strength of rebels at home that keeps the army there.
const HARD_PRESSED: i32 = 25;
/// Opinion from which a neighbour opens its roads to a foreign army.
const LETS_PASS: i32 = 50;
/// Share a country gives its patron when it becomes a client.
const CLIENT_SHARE: i32 = 70;
/// Share a patron keeps in a country that throws it off.
const FORMER_SHARE: i32 = 15;

impl World {
    // ---- Promises ---------------------------------------------------------------

    /// Whether `ally` has guaranteed a nation in public or defends it as an associate.
    pub(in crate::strategy) fn vouches_for(&self, ally: &CountryId, friend: &CountryId) -> bool {
        self.is_dual(&friend.0)
            && (self.guarantor_of(&friend.0).any(|g| &g.guarantor == ally)
                || self.statehood_protectors(&friend.0).contains(ally))
    }
    /// Why a government cannot guarantee a full nation, beyond the rules for any state.
    pub(in crate::strategy) fn nation_guarantee_refusal(
        &self,
        content: &Content,
        actor: &CountryId,
        code: &str,
    ) -> Result<(), String> {
        if !self.is_dual(code) {
            return Ok(());
        }
        let (state, them) = (self.st(), CountryId(code.into()));
        let place = target_name(content, code);
        if actor == &them {
            return Err("This is your own country.".into());
        }
        if state.wars_of(&them).next().is_some() {
            return Err(format!("{place} is already at war."));
        }
        if state.has_pact(actor, &them, Pact::Alliance) {
            return Err(format!("{place} is already your ally."));
        }
        if state.nations[&them].overlord.is_some() || self.absorbed_into(code).is_some() {
            return Err(format!("{place} answers to another government."));
        }
        Ok(())
    }
    /// A cabinet only promises what the threatening power would believe.
    pub(in crate::strategy) fn guarantee_carries(
        &self,
        id: &CountryId,
        threat: &CountryId,
        code: &str,
    ) -> bool {
        !self.is_dual(code)
            || threat.0 != code
                && self.nation(id).total_force() * 3 >= self.nation(threat).total_force()
                && self.st().opinion(id, &CountryId(code.into())) >= 10
    }
    /// Whether a government would send its army to a country it has no border with. A small
    /// state may call a great power its enemy without being that to it.
    pub(in crate::strategy) fn worth_an_expedition(
        &self,
        content: &Content,
        id: &CountryId,
        other: &CountryId,
    ) -> bool {
        if !self.is_dual(&other.0) {
            return self.lasting_quarrel(id, other);
        }
        let fighting_at_home = self.polity(id).upheaval.is_some()
            || (self.rb().against(&id.0)).any(|r| r.armed() && r.strength >= HARD_PRESSED);
        if fighting_at_home || !self.has_a_way_in(content, id, other) {
            return false;
        }
        let matters = is_world_power(&id.0)
            || OWN_QUARRELS.contains(&(id.0.as_str(), other.0.as_str()))
            || interests_of(id).iter().any(|i| {
                i.weight >= 2
                    && i.places.contains(&other.0.as_str())
                    && i.kind != InterestKind::Partner
            })
            || (self.opposed_over(id, other).iter())
                .any(|(f, _, mine, theirs)| !f.is_settled() && *mine.min(theirs) >= 3);
        matters && self.lasting_quarrel(id, other)
            || self
                .war_grounds(content, id, other)
                .iter()
                .any(|g| g.until.is_some() && g.strength >= HEAVY_GROUND)
    }
    /// A country without a coast is reached only through a neighbour that lets an army pass.
    fn has_a_way_in(&self, content: &Content, id: &CountryId, other: &CountryId) -> bool {
        let state = self.st();
        if state
            .provinces_of(&other.0)
            .any(|(p, _)| province_has_coast(p))
        {
            return true;
        }
        let rules = content.strategy.as_ref().expect("strategy rules");
        rules.nation(other).is_some_and(|n| {
            n.neighbours.iter().any(|x| {
                state.has_pact(x, id, Pact::Alliance)
                    || state
                        .nations
                        .get(x)
                        .is_some_and(|x| x.overlord.as_ref() == Some(id))
                    || state.opinion(x, id) >= LETS_PASS
            })
        })
    }
    /// Powers with a known interest in a country under dispute, strong enough to count and
    /// able to get there. No treaty binds them, but an attacker has to reckon with them.
    pub(in crate::strategy) fn likely_protectors(
        &self,
        content: &Content,
        attacker: &CountryId,
        target: &CountryId,
    ) -> Vec<CountryId> {
        let mut list: Vec<CountryId> = vec![];
        for f in &self.sc().flashpoints {
            let d = f.id.info();
            let Some(side) = d.stake(target).and_then(|s| s.side) else {
                continue;
            };
            for s in self.stakes(d) {
                let p = CountryId(s.power.into());
                if s.side == Some(side)
                    && s.weight >= 2
                    && !list.contains(&p)
                    && self.st().opinion(&p, target) >= BACKED
                    && self.tips_the_scales(content, &p, attacker, target)
                {
                    list.push(p);
                }
            }
        }
        list
    }
    fn tips_the_scales(
        &self,
        content: &Content,
        p: &CountryId,
        attacker: &CountryId,
        target: &CountryId,
    ) -> bool {
        p != attacker
            && p != target
            && self.nation(p).total_force() * 10 >= self.nation(attacker).total_force() * 6
            && self.can_reach(content, p, target, attacker)
    }
    /// A friend strong enough and close enough to turn an attack into a war with itself.
    pub(in crate::strategy) fn too_well_guarded(
        &self,
        content: &Content,
        attacker: &CountryId,
        target: &CountryId,
    ) -> bool {
        if !self.is_dual(&target.0) {
            return false;
        }
        !self.likely_protectors(content, attacker, target).is_empty()
            || self.warned_off(attacker, &target.0)
            || self.countries.keys().any(|p| {
                self.tips_the_scales(content, p, attacker, target)
                    && (self.vouches_for(p, target)
                        || self.nation(target).overlord.as_ref() == Some(p))
            })
    }
    /// Alarm at an attack: the fall of a small country frightens fewer than that of a large one.
    pub(in crate::strategy) fn assault_alarm(
        &self,
        content: &Content,
        target: &CountryId,
        case: i32,
    ) -> i32 {
        let full = attack_alarm(case);
        if !self.is_dual(&target.0) {
            return full;
        }
        (full - 6 + self.minor_weight(content, &target.0)).clamp(2, full)
    }
    /// What the outbreak of a war does to promises and influence.
    pub(in crate::strategy) fn nation_attacked(
        &mut self,
        content: &Content,
        attacker: &CountryId,
        defender: &CountryId,
        calls: &[AllyCall],
    ) {
        if self.is_dual(&defender.0) {
            let patron = self.st().minors[&defender.0].sphere.clone();
            if let Some(p) = patron.filter(|p| p != attacker && !self.vouches_for(p, defender)) {
                let kind = GroundKind::AllyAttacked;
                self.add_ground(content, &p, attacker, kind, Some(&defender.0), 30);
                self.st_mut().shift_opinion(attacker, &p, -15);
            }
            self.guarantees_tested(content, attacker, &defender.0);
            // A guarantee that was not kept when it was needed is worth nothing any more.
            let broken = |by: &CountryId| {
                (calls.iter()).any(|c| &c.ally == by && c.answer == CallAnswer::StandsAside)
            };
            self.th_mut()
                .guarantees
                .retain(|g| g.state != defender.0 || !broken(&g.guarantor));
        }
        for (a, b) in [(attacker, defender), (defender, attacker)] {
            if !self.is_dual(&b.0) {
                continue;
            }
            let face = self.st_mut().minors.get_mut(&b.0).expect("face");
            face.influence.remove(a);
            face.sphere = face.sphere.take().filter(|s| s != a);
            self.un_mut()
                .bonds
                .retain(|code, bond| code != &b.0 || &bond.patron != a);
        }
    }
    /// What the face of a nation adds to the reasons for a war against it.
    pub(in crate::strategy) fn face_pretext(
        &self,
        actor: &CountryId,
        target: &str,
    ) -> Vec<(String, i32)> {
        if !self.is_dual(target) {
            return vec![];
        }
        let state = self.st();
        let face = &state.minors[target];
        let mut found = vec![];
        if face.stability < 30 && by_land(actor, target) {
            found.push(("A failing state on your border".into(), 14));
        }
        let rival = |s: &&CountryId| *s != actor && state.opinion(actor, s) <= -40;
        if face.sphere.as_ref().is_some_and(|s| rival(&s)) {
            found.push(("An outpost of your rival".into(), 12));
        }
        found
    }
    /// How much a side of a dispute is led by one of its supporters: a power that takes
    /// part comes before the party itself, and the strongest party before the others.
    pub(in crate::strategy) fn patron_rank(&self, s: &FlashpointStake) -> (i32, bool, i32) {
        if !is_world_power(s.power) {
            return (s.weight, true, 0);
        }
        let force = self.nation(&CountryId(s.power.into())).total_force();
        (s.weight, false, force)
    }

    // ---- Clients ------------------------------------------------------------------

    /// A new client turns to its patron and away from everybody else.
    pub(in crate::strategy) fn follows_patron(&mut self, patron: &CountryId, client: &CountryId) {
        if !self.is_dual(&client.0) {
            return;
        }
        let face = self.st_mut().minors.get_mut(&client.0).expect("face");
        for (c, v) in &mut face.influence {
            if c != patron {
                *v = (*v).min(20);
            }
        }
        let own = face.influence.entry(patron.clone()).or_insert(0);
        *own = (*own).max(CLIENT_SHARE);
        // Rivals give way until the shares fit.
        face.gain(patron, 0);
        face.sphere = Some(patron.clone());
        self.un_mut()
            .bonds
            .retain(|code, b| code != &client.0 || &b.patron == patron);
        self.th_mut().guarantees.retain(|g| g.state != client.0);
    }
    /// The end of tutelage, however it came.
    pub(in crate::strategy) fn leaves_patron(&mut self, client: &CountryId, patron: &CountryId) {
        if !self.is_dual(&client.0) {
            return;
        }
        let n = self.nation_mut(client);
        if n.overlord.as_ref() == Some(patron) {
            n.overlord = None;
            n.overlord_since = None;
        }
        let face = self.st_mut().minors.get_mut(&client.0).expect("face");
        if let Some(v) = face.influence.get_mut(patron) {
            *v = (*v).min(FORMER_SHARE);
        }
        face.sphere = face.sphere.take().filter(|s| s != patron);
        self.un_mut()
            .bonds
            .retain(|code, b| code != &client.0 || &b.patron != patron);
    }

    // ---- Coming together by consent -------------------------------------------------

    /// The system of rule a state has today, or had at the start when it is only a place.
    pub(in crate::strategy) fn regime_abroad(&self, code: &str) -> Option<Regime> {
        if self.is_dual(code) {
            return Some(self.polity(&CountryId(code.into())).regime.clone());
        }
        regional_regime(code)
    }
    /// What relations between two governments add to trust in talks.
    pub(in crate::strategy) fn nation_warmth(&self, id: &CountryId, code: &str) -> i32 {
        if !self.is_dual(code) {
            return 0;
        }
        let opinion = self.st().opinion(id, &CountryId(code.into()));
        (opinion / 4).clamp(-15, 15)
    }
    /// Why a full nation would not even sit down to talk about closer ties.
    pub(in crate::strategy) fn nation_talks_refusal(
        &self,
        content: &Content,
        actor: &CountryId,
        code: &str,
        goal: StateStep,
    ) -> Result<(), String> {
        if !self.is_dual(code) {
            return Ok(());
        }
        let (state, them) = (self.st(), CountryId(code.into()));
        let place = target_name(content, code);
        if actor == &them {
            return Err("This is your own country.".into());
        }
        // Nobody votes a country away over the head of the player who governs it.
        if them == self.player {
            return Err(format!("{place} does not discuss its independence."));
        }
        if state.at_war(actor, &them) {
            return Err(format!("You are at war with {place}."));
        }
        if let Some(o) = state.nations[&them].overlord.as_ref()
            && o != actor
        {
            return Err(format!("{place} already answers to {}.", name(content, o)));
        }
        if let Some(f) = self.federation_of(&them) {
            return Err(format!("{place} belongs to the {}.", f.title));
        }
        if goal == StateStep::Protected && state.nations[&them].overlord.is_none() {
            self.client_legal(content, actor, &them)?;
        }
        if goal == StateStep::Integrating
            && let Some(f) = self.federation_of(actor).filter(|f| !f.merged)
        {
            return Err(format!(
                "New land would need the consent of the {}.",
                f.title
            ));
        }
        Ok(())
    }
    /// What a full nation asks for beyond the needs of every state.
    pub(in crate::strategy) fn nation_conditions(
        &self,
        id: &CountryId,
        code: &str,
        goal: StateStep,
        list: &mut Vec<UnionCondition>,
    ) {
        if !self.is_dual(code) {
            return;
        }
        let (state, them) = (self.st(), CountryId(code.into()));
        list.push(UnionCondition::yes(
            "It is at peace",
            state.wars_of(&them).next().is_none(),
            "A country at war has other things to decide.",
        ));
        if goal > StateStep::Associated {
            let signed = [Pact::Trade, Pact::Alliance]
                .iter()
                .any(|p| state.has_pact(id, &them, *p));
            list.push(UnionCondition::yes(
                "A treaty between you",
                signed,
                "A trade agreement or an alliance comes first.",
            ));
        }
    }
    /// A vote for closer ties has passed: what it changes between two nations.
    pub(in crate::strategy) fn nation_draws_closer(
        &mut self,
        patron: &CountryId,
        code: &str,
        step: StateStep,
    ) {
        if !self.is_dual(code) {
            return;
        }
        let them = CountryId(code.into());
        match step {
            StateStep::Associated if !self.st().has_pact(patron, &them, Pact::Trade) => {
                self.sign_pact(patron, &them, Pact::Trade);
            }
            StateStep::Protected => {
                let day = self.day;
                let state = self.st_mut();
                for n in state.nations.values_mut() {
                    if n.overlord.as_ref() == Some(&them) {
                        n.overlord = None;
                        n.overlord_since = None;
                    }
                }
                let n = state.nations.get_mut(&them).expect("nation");
                if n.overlord.is_none() {
                    n.overlord = Some(patron.clone());
                    n.overlord_since = Some(day);
                }
                self.follows_patron(patron, &them);
            }
            _ => {}
        }
    }
    /// An agreement that no longer describes anything: war, another patron, or tutelage
    /// that ended in some other way.
    pub(in crate::strategy) fn nation_has_left(&self, b: &StateBond, code: &str) -> bool {
        if !self.is_dual(code) {
            return false;
        }
        let them = CountryId(code.into());
        let overlord = self.nation(&them).overlord.as_ref();
        self.st().at_war(&b.patron, &them)
            || self.absorbed_into(code).is_some()
            || overlord.is_some_and(|o| o != &b.patron)
            || b.step >= Some(StateStep::Protected) && overlord.is_none()
    }

    // ---- One country out of two ------------------------------------------------------

    /// The state a nation has become part of.
    pub fn absorbed_into(&self, code: &str) -> Option<&Federation> {
        if !self.is_dual(code) {
            return None;
        }
        self.federation_of(&CountryId(code.into()))
            .filter(|f| f.merged && f.leader.0 != code)
    }
    /// Make a nation a constituent state. It keeps its people, its laws and its economy;
    /// army, treasury and foreign policy pass to the leading government.
    fn merge_nations(
        &mut self,
        content: &Content,
        leader: &CountryId,
        code: &str,
        support: i32,
        forced: bool,
    ) -> bool {
        let them = CountryId(code.into());
        if self.federation_of(&them).is_some() {
            return false;
        }
        let n = self.nation_mut(&them);
        n.overlord = None;
        n.overlord_since = None;
        match self.federation_of(leader).map(|f| (f.id, f.merged)) {
            Some((_, false)) => return false,
            Some((id, true)) => self.admit_power(content, id, &them, support, forced),
            None => {
                let title = crate::with_articles(&format!(
                    "Union of {} and {}",
                    name(content, leader),
                    name(content, &them)
                ));
                let title = if title.chars().count() > 40 {
                    "Union of States".into()
                } else {
                    title
                };
                let mut terms = UnionTerms::draft(UnionForm::Merger, leader, title);
                terms.rule = FederalRule::Party;
                terms.exit_right = !forced;
                let members = [
                    (leader.clone(), (70, false)),
                    (them.clone(), (support, forced)),
                ];
                self.erect_union(content, &terms.tidy(), &members.into(), &[]);
                if let Some(id) = self.federation_of(leader).map(|f| f.id) {
                    self.complete_merger(content, id);
                }
            }
        }
        self.un_mut().bonds.remove(code);
        self.th_mut().guarantees.retain(|g| g.state != code);
        let face = self.st_mut().minors.get_mut(code).expect("face");
        face.influence.clear();
        face.sphere = None;
        true
    }
    /// The four years after a treaty of union are over.
    pub(in crate::strategy) fn nation_joins(
        &mut self,
        content: &Content,
        patron: &CountryId,
        code: &str,
    ) {
        let bond = self.state_bond(code).cloned().expect("tie");
        let peace = [patron, &CountryId(code.into())]
            .iter()
            .all(|c| self.st().wars_of(c).next().is_none());
        if !peace || !self.merge_nations(content, patron, code, bond.support, bond.decreed) {
            // War or a union of the patron's own puts it off for another term.
            let day = self.day;
            self.un_mut().bonds.get_mut(code).expect("tie").since = day;
            return;
        }
        self.statehood_accounts(content, patron);
        self.nation_mut(patron).gain_prestige(6);
    }

    // ---- Conquest ----------------------------------------------------------------------

    /// Every province of a nation is in the hands of one enemy.
    pub(in crate::strategy) fn wholly_occupied(&self, nation: &CountryId, by: &CountryId) -> bool {
        let ground = &self.th().ground;
        let held = |id: &str| ground.get(id).is_some_and(|h| &h.by == by);
        self.is_dual(&nation.0)
            && self.st().provinces_of(&nation.0).next().is_some()
            && self.st().provinces_of(&nation.0).all(|(id, _)| held(id))
    }
    /// Taking this province ends the independence of the nation that holds it.
    pub(in crate::strategy) fn last_province_of_all(&self, province: &str) -> bool {
        let state = self.st();
        state
            .province_holder(province)
            .is_some_and(|h| self.is_dual(h) && state.provinces_of(h).count() == 1)
    }
    /// What a victor who holds a whole country may take of it: any province, and the
    /// capital only when nothing else is left.
    pub(in crate::strategy) fn annexation_legal(
        &self,
        content: &Content,
        taker: &CountryId,
        giver: &CountryId,
        province: &str,
    ) -> Result<(), String> {
        let state = self.st();
        let them = name(content, giver);
        if !self.last_province_of_all(province) {
            return if seat_province(giver) == Some(province) {
                Err(format!(
                    "The capital of {them} can only be taken after its other provinces."
                ))
            } else {
                Ok(())
            };
        }
        if state.wars_of(giver).count() > 1 {
            return Err(format!("{them} is still fighting somebody else."));
        }
        if state.nations[taker].overlord.is_some() {
            return Err("A client annexes nobody.".into());
        }
        if let Some(f) = self.federation_of(giver) {
            return Err(format!("{them} belongs to the {}.", f.title));
        }
        if let Some(f) = self.federation_of(taker).filter(|f| !f.merged) {
            return Err(format!(
                "New land would need the consent of the {}.",
                f.title
            ));
        }
        Ok(())
    }
    /// The last province is taken: the nation becomes part of the victor's state, against
    /// its will and without a right to leave.
    pub(in crate::strategy) fn annex_nation(
        &mut self,
        content: &Content,
        taker: &CountryId,
        giver: &CountryId,
        province: &str,
    ) -> String {
        if !self.merge_nations(content, taker, &giver.0, 5, true) {
            return String::new();
        }
        self.th_mut().ground.remove(province);
        let (us, them) = (name(content, taker), name(content, giver));
        let weight = self.minor_weight(content, &giver.0);
        let title = format!("Annexation of {them}");
        self.add_infamy(taker, annexation_infamy(weight), &title);
        let alarm = annexation_alarm(weight);
        self.raise_alarm(content, taker, &giver.0, alarm, &title);
        for id in [taker, giver] {
            self.ground_accounts(content, id);
        }
        format!("{them} is annexed by {us}.")
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn id(code: &str) -> CountryId {
        CountryId(code.into())
    }
    fn world(player: &str) -> (Content, World) {
        let content = Content::grand_strategy_world().unwrap();
        let world = World::new(&content, id(player), 7).unwrap();
        (content, world)
    }
    fn at_war(w: &World, a: &str, b: &str) -> bool {
        w.st().at_war(&id(a), &id(b))
    }

    #[test]
    fn a_guarantee_is_called_when_a_nation_is_attacked() {
        let (content, mut w) = world("BRA");
        let (iraq, kuwait, usa) = (id("IRQ"), id("KWT"), id("USA"));
        assert!(w.guarantee_legal(&content, &kuwait, "KWT").is_err());
        assert!(w.too_well_guarded(&content, &iraq, &kuwait));
        let until = CampaignDay::new(w.day.units() + 900);
        w.th_mut().guarantees.push(Guarantee {
            guarantor: usa.clone(),
            state: "KWT".into(),
            until,
        });
        assert!(w.promised_defence(&usa, &kuwait) && w.nuclear_shield(&content, &iraq, &kuwait));
        let calls = w.allied_answers(&content, &kuwait, &iraq, true);
        let call = calls.iter().find(|c| c.ally == usa).unwrap();
        assert!(call.promised && call.answer == CallAnswer::Comes);
        w.start_war(&content, &iraq, &kuwait, WarGoal::Humiliate);
        assert!(at_war(&w, "USA", "IRQ"));
        let grounds = w.war_grounds(&content, &usa, &iraq);
        assert!(grounds.iter().any(|g| g.kind == GroundKind::AllyAttacked));
        w.validate(&content).unwrap();
    }
    #[test]
    fn an_invasion_across_the_water_needs_ships_aircraft_and_an_absent_patron() {
        let (content, mut w) = world("BRA");
        let (china, taiwan) = (id("CHN"), id("TWN"));
        let odds = |w: &World| {
            let f = w.war_forecast(&content, &china, &taiwan).unwrap();
            World::believed_ratio(&f)
        };
        assert!(odds(&w) < 60, "{}", odds(&w));
        assert_eq!(
            w.likely_protectors(&content, &china, &taiwan),
            vec![id("USA")]
        );
        let mut crisis = w.draft_crisis(&content, &china, &taiwan, &CrisisDemand::OpenMarket);
        crisis.claimant_nerve = 100;
        assert!(!w.claimant_fights(&content, &crisis));
        // Years of building a fleet change the odds; an American withdrawal the rest.
        let n = w.nation_mut(&china);
        (n.navy, n.air) = (170, 130);
        assert!(odds(&w) > 100, "{}", odds(&w));
        assert!(w.too_well_guarded(&content, &china, &taiwan));
        w.st_mut().shift_opinion(&id("USA"), &taiwan, -60);
        assert!(!w.too_well_guarded(&content, &china, &taiwan));
    }
    #[test]
    fn a_small_enemy_far_away_is_no_reason_for_a_great_power_to_march() {
        let (content, w) = world("BRA");
        let marches = |a: &str, b: &str| w.worth_an_expedition(&content, &id(a), &id(b));
        for (a, b) in [
            ("RUS", "AFG"),
            ("USA", "SDN"),
            ("GBR", "LBY"),
            ("DEU", "SRB"),
        ] {
            assert!(!marches(a, b), "{a} {b}");
        }
        assert!(marches("USA", "IRQ"));
        assert!(!w.has_a_way_in(&content, &id("USA"), &id("AFG")));
        assert!(w.has_a_way_in(&content, &id("USA"), &id("IRQ")));
    }
    #[test]
    fn a_member_of_an_alliance_is_not_alone() {
        let (content, w) = world("BRA");
        // Norway is a full nation and belongs to the Atlantic alliance.
        let calls = w.allied_answers(&content, &id("NOR"), &id("RUS"), true);
        let comes = |c: &str| {
            calls
                .iter()
                .any(|x| x.ally.0 == c && x.answer <= CallAnswer::Comes)
        };
        assert!(comes("USA") && comes("GBR"));
        assert!(w.nuclear_shield(&content, &id("RUS"), &id("NOR")));
    }
    #[test]
    fn a_client_follows_its_patron_and_can_be_lost_again() {
        let (content, mut w) = world("BRA");
        let (syria, lebanon) = (id("SYR"), id("LBN"));
        w.enforce(&content, &syria, &lebanon, WarGoal::Client);
        assert_eq!(w.nation(&lebanon).overlord.as_ref(), Some(&syria));
        assert_eq!(w.st().minors["LBN"].sphere.as_ref(), Some(&syria));
        assert!(w.st().minors["LBN"].influence.values().sum::<i32>() <= 100);
        w.fulfil(
            &content,
            &id("ISR"),
            &syria,
            &Demand::ReleaseClient {
                country: lebanon.clone(),
            },
        );
        assert!(w.nation(&lebanon).overlord.is_none());
        assert_ne!(w.st().minors["LBN"].sphere.as_ref(), Some(&syria));
        w.validate(&content).unwrap();
    }
    #[test]
    fn land_of_a_nation_changes_hands_only_by_provinces() {
        let (content, w) = world("BRA");
        let demand = |d: Demand| w.peace_demand_legal(&content, &id("RUS"), &id("USA"), &d);
        let why = demand(Demand::Cede {
            state: "KWT".into(),
        })
        .unwrap_err();
        assert!(why.contains("full nation"), "{why}");
        assert!(w.occupied_refusal(&content, "KWT").is_ok());
    }
    #[test]
    fn a_nation_is_annexed_with_its_last_province_and_may_break_away() {
        let (content, mut w) = world("BRA");
        let (iraq, kuwait) = (id("IRQ"), id("KWT"));
        w.start_war(&content, &iraq, &kuwait, WarGoal::Humiliate);
        // The wars of January 2000 stand before it.
        let war = w.st().wars.last().unwrap().id;
        let land: Vec<String> = (w.st().provinces_of("KWT"))
            .map(|(p, _)| p.to_string())
            .collect();
        let capital = seat_province(&kuwait).unwrap().to_string();
        let ask = |w: &World, p: &str| w.cede_province_legal(&content, &iraq, &kuwait, p);
        assert!(ask(&w, &capital).is_err());
        let since = w.day;
        for p in &land {
            w.th_mut().ground.insert(
                p.clone(),
                HeldGround {
                    by: iraq.clone(),
                    war,
                    since,
                    resistance: 30,
                },
            );
        }
        for p in land.iter().filter(|p| **p != capital) {
            let why = ask(&w, &capital).unwrap_err();
            assert!(why.contains("after its other provinces"), "{why}");
            ask(&w, p).unwrap();
            w.cede_province(&content, &iraq, &kuwait, p);
        }
        ask(&w, &capital).unwrap();
        w.settle_war(
            &content,
            war,
            &Verdict {
                winner: Some(iraq.clone()),
                terms: vec![(
                    iraq.clone(),
                    kuwait.clone(),
                    Demand::CedeProvince { province: capital },
                )],
            },
            "Capitulation",
        );
        assert!(w.constituent_state(&kuwait));
        assert_eq!(w.absorbed_into("KWT").map(|f| &f.leader), Some(&iraq));
        assert!(w.occupied_refusal(&content, "KWT").is_err());
        assert_eq!(w.nation(&kuwait).total_force(), 0);
        assert!(w.infamy(&iraq) >= 40);
        w.validate(&content).unwrap();
        w.advance(&content, DaySpan::new(90)).unwrap();
        w.validate(&content).unwrap();
        let union = w.federation_of(&kuwait).unwrap().id;
        w.leave_union(&content, union, &kuwait, false);
        assert!(w.absorbed_into("KWT").is_none() && w.nation(&kuwait).total_force() > 0);
        w.validate(&content).unwrap();
    }
    #[test]
    fn closer_ties_end_in_one_country_by_consent() {
        let (content, mut w) = world("BRA");
        let (russia, belarus) = (id("RUS"), id("BLR"));
        let refused = |w: &World, who: &CountryId, goal| {
            w.nation_talks_refusal(&content, who, "BLR", goal).is_err()
        };
        assert!(!refused(&w, &russia, StateStep::Associated));
        assert!(refused(&w, &belarus, StateStep::Associated));
        let day = w.day;
        let bond = StateBond::fresh(russia.clone(), day);
        w.un_mut().bonds.insert("BLR".into(), bond);
        let step = |w: &mut World, s| w.un_mut().bonds.get_mut("BLR").unwrap().step = Some(s);
        step(&mut w, StateStep::Associated);
        w.nation_draws_closer(&russia, "BLR", StateStep::Associated);
        assert!(w.vouches_for(&russia, &belarus));
        step(&mut w, StateStep::Protected);
        w.nation_draws_closer(&russia, "BLR", StateStep::Protected);
        assert_eq!(w.nation(&belarus).overlord.as_ref(), Some(&russia));
        step(&mut w, StateStep::Integrating);
        w.nation_joins(&content, &russia, "BLR");
        assert!(w.constituent_state(&belarus) && w.state_bond("BLR").is_none());
        assert!(w.federation_of(&belarus).unwrap().exit_right);
        w.advance(&content, DaySpan::new(60)).unwrap();
        w.validate(&content).unwrap();
    }
    #[test]
    fn nobody_votes_away_the_country_of_the_player() {
        let (content, w) = world("BLR");
        let why = w.nation_talks_refusal(&content, &id("RUS"), "BLR", StateStep::Associated);
        assert!(why.unwrap_err().contains("independence"));
    }
    #[test]
    fn parties_to_a_dispute_have_governments_of_their_own() {
        let (_, w) = world("BRA");
        let foes = |a: &str, b: &str| w.lasting_quarrel(&id(a), &id(b));
        assert!(foes("ETH", "ERI") && foes("COD", "RWA") && foes("ARM", "AZE"));
        assert!(!foes("NOR", "SWE"));
        let ethiopia = FlashpointId::Horn.info().stake(&id("ETH")).unwrap();
        assert_eq!((ethiopia.side, ethiopia.weight), (Some(0), 3));
        // Between them stand only those who chose neither side.
        assert!(FlashpointId::Horn.info().stake(&id("DJI")).is_none());
        // The first campaigns know nothing of these parties.
        let content = Content::grand_strategy_bundled().unwrap();
        let old = World::new(&content, id("BRA"), 7).unwrap();
        let stakes = old.stakes(FlashpointId::Horn.info());
        assert!(stakes.iter().all(|s| !is_world_power(s.power)));
    }
}
