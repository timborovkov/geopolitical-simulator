//! Plain answers for the interface.
use super::*;

/// One line of what membership means for a country.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrgMeaning {
    pub article: OrgArticle,
    pub kind: EffectKind,
    /// At full strength.
    pub full: i32,
    /// Percent of it felt today.
    pub settled: i32,
}
impl World {
    /// What a charter does for a member, or would do for somebody who joined.
    pub fn org_meaning(
        &self,
        content: &Content,
        org: &Organisation,
        code: &str,
    ) -> Vec<OrgMeaning> {
        let inside;
        let member = org.has_member(code);
        let o = if member {
            org
        } else {
            let mut o = org.clone();
            o.members.push(OrgMember {
                code: code.into(),
                joined: Some(self.day),
                standing: OrgStanding::Full,
                opt_outs: vec![],
            });
            inside = o;
            &inside
        };
        self.org_member_effects(content, o, code)
            .into_iter()
            .map(|(article, kind, full)| OrgMeaning {
                article,
                kind,
                full,
                settled: if full < 0 {
                    100
                } else {
                    self.org_settled(o, code, article)
                },
            })
            .collect()
    }
    /// Votes and decisions waiting for the player.
    pub fn org_player_votes(&self) -> Vec<(&Organisation, &OrgMotion)> {
        let me = &self.player.0;
        self.st()
            .statecraft
            .orgs
            .list
            .iter()
            .filter(|o| o.member(me).is_some_and(OrgMember::full))
            .flat_map(|o| o.motions.iter().map(move |m| (o, m)))
            .filter(|(_, m)| {
                m.ballot.is_none()
                    && m.sponsor.as_ref() != Some(me)
                    && (m.kind.subject() != Some(me)
                        || matches!(m.kind, OrgMotionKind::Chair { .. }))
            })
            .collect()
    }
    /// Whether a country could be a founder of what is on the drawing board.
    pub fn org_scope_covers_draft(content: &Content, draft: &OrgDraft, code: &str) -> bool {
        data::in_scope(content, draft.scope, code) || draft.scope == OrgScope::Invited
    }
    pub fn org_scope_covers(content: &Content, org: &Organisation, code: &str) -> bool {
        data::in_scope(content, org.scope, code)
    }
}
