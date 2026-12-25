//! Laws against the constitution: which article each breaks, what courts do about it, and
//! what it costs a government to go on.
use super::*;

impl Provision {
    /// Whether an article leaves no room for a law.
    pub fn forbids(self, law: Statute) -> bool {
        use Statute as S;
        match self {
            Self::SpeechProtected => matches!(law, S::StatePress | S::LicensedPress),
            Self::SpeechLimited => law == S::StatePress,
            Self::AssemblyProtected => matches!(
                law,
                S::UnionsBanned | S::OfficialUnions | S::ApprovedLists | S::NoBallot
            ),
            Self::AssemblyLimited => law == S::UnionsBanned,
            Self::TrialProtected => {
                matches!(law, S::SecretPolice | S::LoyalCourts | S::PrisonLabour)
            }
            Self::PrivacyProtected => matches!(law, S::BulkCollection | S::SecretPolice),
            Self::FullReview => matches!(law, S::LoyalCourts | S::LimitedReview),
            Self::PartialReview => law == S::LoyalCourts,
            Self::EqualityProtected => {
                matches!(law, S::Guardianship | S::BondedLabour | S::Serfdom)
            }
            Self::PropertyProtected => matches!(law, S::CommandEconomy | S::StateLand),
            Self::PropertyDenied => matches!(law, S::FreeMarket | S::LandMarket | S::GreatEstates),
            Self::ReligionControlled => law == S::FaithSchools,
            Self::FederalState => matches!(law, S::CentralRule | S::AppointedGovernors),
            Self::DevolvedState => law == S::CentralRule,
            Self::ToParliament | Self::ToPresident | Self::ToBoth => {
                matches!(law, S::NoBallot | S::ApprovedLists)
            }
            _ => false,
        }
    }
}
impl BasicLaw {
    /// The article a law would break, if any.
    pub fn conflict(&self, law: Statute) -> Option<Provision> {
        self.provisions.values().copied().find(|p| p.forbids(law))
    }
}
impl World {
    pub fn law_conflict(&self, id: &CountryId, law: Statute) -> Option<Provision> {
        self.basic_law(id)?.conflict(law)
    }
    /// How likely judges are to take up a law that breaks the constitution, in percent.
    pub fn court_reach(&self, id: &CountryId) -> Reasons {
        let b = self.charter(id);
        let p = self.polity(id);
        let mut out: Reasons = vec![
            match b.provision(Article::Review) {
                Provision::FullReview => ("Courts may strike down laws".into(), 55),
                Provision::PartialReview => ("Courts may examine some laws".into(), 25),
                _ => return vec![],
            },
            (
                "Strength of the courts".into(),
                (b.capacity.courts - 500) / 20,
            ),
            match p.law(LawCategory::Courts) {
                Statute::ConstitutionalCourt => ("A constitutional court".into(), 15),
                Statute::IndependentCourts => ("Independent judges".into(), 8),
                Statute::LoyalCourts => ("Judges loyal to the government".into(), -45),
                _ => ("Judges who defer to lawmakers".into(), -10),
            },
        ];
        if !p.regime.competitive() {
            out.push(("Nobody can dismiss the government".into(), -20));
        }
        out.retain(|(_, v)| *v != 0);
        out
    }
    /// Added risk that a law is contested because it breaks the constitution.
    pub(in crate::strategy) fn conflict_risk(&self, id: &CountryId, law: Statute) -> i32 {
        if self.law_conflict(id, law).is_none() {
            return 0;
        }
        let sum: i32 = self.court_reach(id).iter().map(|(_, v)| v).sum();
        sum.clamp(0, 90)
    }
    /// Once a month: note new breaches, close healed ones and let the rest cost something.
    pub(in crate::strategy) fn review_breaches(&mut self, id: &CountryId) {
        let day = self.day;
        let p = self.polity(id);
        let now: Vec<(Statute, Article)> = p
            .statutes()
            .filter(|l| p.challenge.as_ref().is_none_or(|c| c.law != *l))
            .filter(|l| p.rollouts.get(&l.category()).is_some_and(|r| r.law == *l))
            .filter_map(|l| self.law_conflict(id, l).map(|a| (l, a.article())))
            .collect();
        let known = self.charter(id).breaches.clone();
        self.charter_mut(id)
            .breaches
            .retain(|b| now.iter().any(|(l, a)| *l == b.law && *a == b.article));
        for (law, article) in now {
            if known.iter().any(|b| b.law == law && b.article == article)
                || self.charter(id).breaches.len() >= BREACHES
            {
                continue;
            }
            self.charter_mut(id).breaches.push(Breach {
                law,
                article,
                since: day,
            });
            let text = format!(
                "{} stands against the constitution: {}.",
                law.label(),
                article.label().to_lowercase()
            );
            self.group_remember(
                id,
                MemoryTopic::Legitimacy,
                -6,
                1095,
                "Government against the constitution",
            );
            let why = "They ignore the constitution";
            for (kind, by) in [
                (GroupKind::Civic, -10),
                (GroupKind::Professionals, -7),
                (GroupKind::CivilService, -4),
            ] {
                self.group_remember(id, MemoryTopic::Group(kind), by, 1095, why);
            }
            self.world_opinion(id, -2);
            self.note_constitution(id, text.clone());
            self.record_politics(id, true, text);
        }
    }
    /// Bring the articles into line with a new system of rule.
    pub(in crate::strategy) fn conform_basic_law(
        &mut self,
        id: &CountryId,
        cause: Option<TransitionCause>,
    ) {
        if self.basic_law(id).is_none() {
            return;
        }
        let regime = self.polity(id).regime.clone();
        let opened = regime.competitive();
        let forced = cause != Some(TransitionCause::Settlement);
        let b = self.charter_mut(id);
        let crowned = b.crowned();
        let before = b.provisions.clone();
        for (article, value) in &mut b.provisions {
            let usual = Provision::usual(*article, &regime);
            let next = match (*article, *value) {
                // A crown can outlive its power if nobody overthrew it.
                (Article::Form, _) if crowned && opened && !forced => {
                    Provision::ConstitutionalCrown
                }
                (Article::HeadPowers, Provision::Governing | Provision::Unbound)
                    if crowned && regime == Regime::Parliamentary =>
                {
                    Provision::Ceremonial
                }
                (Article::HeadPowers | Article::TermLength | Article::TermLimit, _)
                    if !opened && forced =>
                {
                    usual
                }
                (Article::Speech, Provision::SpeechDenied) if opened => Provision::SpeechLimited,
                (Article::Speech, Provision::SpeechProtected) if !opened => {
                    Provision::SpeechLimited
                }
                (Article::Assembly, Provision::AssemblyDenied) if opened => {
                    Provision::AssemblyProtected
                }
                (Article::Assembly, _) if !opened => Provision::AssemblyDenied,
                (Article::Trial, Provision::TrialDenied) if opened => Provision::TrialLimited,
                (Article::Trial, Provision::TrialProtected) if !opened => Provision::TrialLimited,
                (Article::Privacy, Provision::PrivacyDenied) if opened => Provision::PrivacyLimited,
                (Article::Privacy, Provision::PrivacyProtected) if !opened => {
                    Provision::PrivacyLimited
                }
                (Article::Review, Provision::NoReview) if opened => Provision::PartialReview,
                (Article::Review, Provision::FullReview) if !opened => Provision::PartialReview,
                (Article::Emergency, Provision::ExecutiveFree) if opened => {
                    Provision::ExecutiveShort
                }
                (Article::Emergency, _) if !opened => Provision::ExecutiveFree,
                (Article::Houses, Provision::NoHouse) if opened => Provision::OneHouse,
                (Article::Houses, _) if regime == Regime::Military => Provision::NoHouse,
                (Article::Property, Provision::PropertyDenied) if opened => {
                    Provision::PropertyLimited
                }
                (Article::Religion, _) if regime == Regime::Theocracy => Provision::ReligiousLaw,
                (Article::Religion, Provision::ReligionControlled) if opened => Provision::Secular,
                (Article::Amending, Provision::ByDecree) if opened => Provision::TwoThirds,
                (_, v) if v.suits(&regime) => v,
                _ => usual,
            };
            *value = next;
        }
        // What the makers of the new order agreed on goes before what is usual.
        for x in std::mem::take(&mut b.promised) {
            if x.suits(&regime) {
                b.provisions.insert(x.article(), x);
            }
        }
        b.amendment = None;
        b.overhaul = None;
        settle_crown(&mut b.provisions, &regime);
        // A new order writes its own rules about what may never change.
        b.entrenched.clear();
        self.refresh_crown(id);
        let b = self.charter(id);
        let changed = before
            .iter()
            .filter(|(a, v)| b.provisions[a] != **v)
            .count();
        if changed > 0 {
            self.note_constitution(
                id,
                format!(
                    "A new constitution for {}: {changed} articles change.",
                    regime.label().to_lowercase()
                ),
            );
        }
    }
}
