//! Carrying out political orders once they are quoted and paid.
use super::views::lower;
use super::*;

impl World {
    /// Influence in the quote is already charged; cash is not.
    pub(in crate::strategy) fn politics_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &PoliticsOrder,
        quote: &Quote,
    ) -> Result<(), String> {
        use MemoryTopic as Topic;
        if quote.cash.0 > 0 {
            self.strategy_spend(id, Account::Firms, quote.cash.0, "Domestic politics", false);
        }
        let day = self.day;
        let elected = self.polity(id).regime.competitive();
        let after = |days: u32| CampaignDay::new(day.units() + days);
        let text = match order {
            PoliticsOrder::Include { group } | PoliticsOrder::Exclude { group } => {
                let add = matches!(order, PoliticsOrder::Include { .. });
                let coalition = self.with_group(id, *group, add);
                let p = self.polity_mut(id);
                p.coalition = coalition;
                p.next_reshuffle = after(RESHUFFLE_DAYS);
                if !add {
                    self.group_remember(
                        id,
                        Topic::Group(*group),
                        -12,
                        365,
                        "Dropped from government",
                    );
                }
                format!(
                    "{}: {} the government.",
                    self.group_name(id, *group),
                    if add { "joined" } else { "left" }
                )
            }
            PoliticsOrder::Court { group } => {
                let favour = self.favour(id, *group);
                self.group_remember(
                    id,
                    Topic::Group(*group),
                    favour,
                    365,
                    if elected { "Party deal" } else { "Patronage" },
                );
                if elected {
                    let c = self.countries.get_mut(id).expect("country");
                    c.legislative_support = (c.legislative_support + 3).min(100);
                } else {
                    self.group_remember(id, Topic::Loyalty, 6, 365, "Patronage");
                }
                self.set_politics_cooldown(id, format!("court:{}", group.label()), 365);
                format!(
                    "Your {1} is accepted: {0}.",
                    self.group_name(id, *group),
                    if elected { "deal" } else { "patronage" }
                )
            }
            PoliticsOrder::Purge { group } => {
                self.group_remember(id, Topic::Group(*group), -20, 730, "The purge");
                self.group_remember(id, Topic::Loyalty, 12, 365, "Fear after the purge");
                self.group_remember(id, Topic::Legitimacy, -6, 365, "The purge");
                self.replace_leader(id, *group, "is appointed");
                let c = self.countries.get_mut(id).expect("country");
                c.elite_support = (c.elite_support - 6).max(0);
                let p = self.polity_mut(id);
                let g = p.group_mut(*group);
                g.power = (g.power * 3 / 4).max(1);
                if *group == GroupKind::Security && p.loyalty >= 35 {
                    p.plot_since = None;
                }
                self.set_politics_cooldown(id, "purge".into(), 540);
                format!("Arrests at dawn. Purged: {}.", self.group_name(id, *group))
            }
            PoliticsOrder::Propose { law, decree } => {
                let executive = *decree && elected && !self.polity(id).emergency();
                self.open_bill(id, *law, *decree, false);
                if executive {
                    self.set_politics_cooldown(id, "executive order".into(), EXECUTIVE_REST_DAYS);
                    if let Some(b) = &mut self.polity_mut(id).bill {
                        b.clauses.push(BillClause::Executive);
                    }
                }
                if executive {
                    format!("{} is signed as an executive order.", law.label())
                } else if *decree {
                    format!("{} is ordered by decree.", law.label())
                } else {
                    format!("{} goes to drafting.", law.label())
                }
            }
            PoliticsOrder::Push => {
                let b = self.polity_mut(id).bill.as_mut().ok_or("No bill")?;
                b.momentum = (b.momentum + 15).min(80);
                b.pushed = true;
                format!("You call in favours for {}.", lower(b.law.label()))
            }
            PoliticsOrder::Compromise => {
                let b = self.polity_mut(id).bill.as_mut().ok_or("No bill")?;
                b.compromise = true;
                let law = b.law;
                for l in self.law_leanings(id, law) {
                    if l.lean > 0 {
                        self.group_remember(
                            id,
                            Topic::Group(l.group),
                            -5,
                            365,
                            "A watered-down law",
                        );
                    }
                }
                format!("{} is softened to win over its critics.", law.label())
            }
            PoliticsOrder::Withdraw => {
                self.group_remember(id, Topic::Legitimacy, -3, 180, "A bill withdrawn");
                self.fail_bill(id, "The bill is withdrawn.");
                return Ok(());
            }
            PoliticsOrder::Referendum => {
                self.set_politics_cooldown(id, "referendum".into(), 730);
                let b = self.polity_mut(id).bill.as_mut().ok_or("No bill")?;
                b.referendum = Some(after(45));
                // The chamber waits for the voters.
                b.next_review = after(60);
                format!(
                    "A referendum on {} is called for {}.",
                    lower(b.law.label()),
                    spelled(after(45))
                )
            }
            PoliticsOrder::Concede { movement } => {
                let m = self.movement(id, *movement)?.clone();
                if m.defending {
                    self.group_remember(id, Topic::Legitimacy, -5, 180, "Bowed to pressure");
                    self.group_remember(id, Topic::Group(m.leader), 6, 365, "We were heard");
                    self.fail_bill(id, "The bill is withdrawn under pressure.");
                    return Ok(());
                }
                self.open_bill(id, m.law, false, true);
                let p = self.polity_mut(id);
                p.bill.as_mut().expect("bill").momentum = 15;
                let m = p
                    .movements
                    .iter_mut()
                    .find(|x| x.id == *movement)
                    .ok_or("No movement")?;
                m.radicalism = (m.radicalism - 25).max(0);
                format!(
                    "The government takes up the demand: {}.",
                    lower(m.law.label())
                )
            }
            PoliticsOrder::Negotiate { movement } => {
                let m = self
                    .polity_mut(id)
                    .movements
                    .iter_mut()
                    .find(|m| m.id == *movement)
                    .ok_or("No movement")?;
                m.radicalism = (m.radicalism - 15).max(0);
                m.talks_until = Some(after(120));
                m.next_answer = after(120);
                let title = lower(&movement_title(m));
                format!("Talks open with the movement: {title}.")
            }
            PoliticsOrder::Repress { movement } => {
                let force = self.force_on(id, *movement);
                self.drive_underground(id, *movement);
                let (anger, authority) = self.repression_cost(id);
                let m = self
                    .polity_mut(id)
                    .movements
                    .iter_mut()
                    .find(|m| m.id == *movement)
                    .ok_or("No movement")?;
                m.support = (m.support - force).max(0);
                m.radicalism = (m.radicalism + 12).min(100);
                m.talks_until = None;
                m.next_answer = after(75);
                let leader = m.leader;
                let title = lower(&movement_title(m));
                self.group_remember(id, Topic::Group(leader), -anger, 365, "Repression");
                if leader != GroupKind::Civic {
                    self.group_remember(
                        id,
                        Topic::Group(GroupKind::Civic),
                        -anger,
                        365,
                        "Repression",
                    );
                }
                self.group_remember(id, Topic::Legitimacy, -authority, 365, "Repression");
                self.world_opinion(id, -2);
                format!("Police break up the movement: {title}.")
            }
            PoliticsOrder::Broadcast => {
                let gain = self.broadcast_gain(id);
                self.group_remember(
                    id,
                    Topic::Legitimacy,
                    gain,
                    180,
                    if elected {
                        "Public campaign"
                    } else {
                        "Propaganda"
                    },
                );
                if elected {
                    if let Some(b) = &mut self.polity_mut(id).bill {
                        b.momentum = (b.momentum + 8).min(80);
                    }
                } else {
                    self.group_remember(id, Topic::Unrest, -4, 180, "Propaganda");
                }
                self.set_politics_cooldown(id, "broadcast".into(), 270);
                if elected {
                    "Ministers take the case to the country.".into()
                } else {
                    "Every channel carries the same good news.".into()
                }
            }
            PoliticsOrder::Inquiry => {
                self.group_remember(id, Topic::Unrest, -8, 240, "Public inquiry");
                self.group_remember(id, Topic::Legitimacy, 3, 240, "Public inquiry");
                self.group_remember(id, Topic::Group(GroupKind::Civic), 8, 365, "Public inquiry");
                self.group_remember(
                    id,
                    Topic::Group(GroupKind::CivilService),
                    -8,
                    365,
                    "Public inquiry",
                );
                let c = self.countries.get_mut(id).expect("country");
                c.legislative_support = (c.legislative_support - 3).max(0);
                self.set_politics_cooldown(id, "inquiry".into(), 540);
                "A judge opens a public inquiry.".into()
            }
            PoliticsOrder::SackMinisters => {
                self.group_remember(id, Topic::Unrest, -8, 240, "Ministers sacked");
                for k in self.polity(id).coalition.clone() {
                    self.group_remember(id, Topic::Group(k), -5, 365, "Our minister was sacked");
                }
                let c = self.countries.get_mut(id).expect("country");
                c.elite_support = (c.elite_support - 4).max(0);
                self.set_politics_cooldown(id, "sack".into(), 540);
                "Three ministers discover a sudden wish to see their families.".into()
            }
            PoliticsOrder::Succession => {
                let p = self.polity_mut(id);
                p.succession = (p.succession + 25).min(90);
                self.group_remember(id, Topic::Loyalty, -6, 365, "Rivals passed over");
                self.set_politics_cooldown(id, "succession".into(), 365);
                "An heir appears at the leader's side in every photograph.".into()
            }
            PoliticsOrder::Emergency { declare } => {
                self.polity_mut(id).emergency_until = declare.then(|| after(EMERGENCY_DAYS));
                self.set_politics_cooldown(id, "emergency".into(), EMERGENCY_DAYS + 365);
                let place = super::super::views::name(content, id);
                if *declare {
                    self.world_politics(id, &format!("{place} declares a state of emergency."));
                    "A state of emergency is declared.".into()
                } else {
                    self.group_remember(id, Topic::Legitimacy, 3, 180, "Normal rule restored");
                    "The state of emergency is lifted.".into()
                }
            }
            PoliticsOrder::Society(order) => self.society_apply(content, id, order)?,
            PoliticsOrder::Party(order) => return self.party_apply(content, id, order),
            PoliticsOrder::AnswerUpheaval { answer } => {
                if *answer == UpheavalAnswer::Yield {
                    self.fall(content, id, true);
                    return Ok(());
                }
                if let Some(u) = &mut self.polity_mut(id).upheaval {
                    u.answers.push(*answer);
                    u.answers.sort_unstable();
                }
                if *answer == UpheavalAnswer::Negotiate {
                    self.group_remember(id, Topic::Unrest, -6, 180, "Talks at the palace");
                    "Envoys carry offers across the barricades.".into()
                } else {
                    "Loyal units take up positions around the ministries.".into()
                }
            }
            PoliticsOrder::Law(order) => self.law_order_apply(content, id, order)?,
        };
        self.record_politics(id, false, text);
        self.refresh_effects(content, id);
        Ok(())
    }
    fn open_bill(&mut self, id: &CountryId, law: Statute, decree: bool, conceded: bool) {
        let days = if decree { 12 } else { self.review_days(id) };
        let day = self.day;
        let mut bill = Bill::new(law, day, CampaignDay::new(day.units() + days));
        bill.decree = decree;
        bill.conceded = conceded;
        self.polity_mut(id).bill = Some(bill);
    }
}
