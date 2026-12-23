//! Cards for invitations, demands for independence, secession and council votes.
use super::super::decisions::{banner, body_frame, later, modal, shelved, story};
use super::super::scenes::Scene;
use super::*;

fn next<'a>(ctx: &egui::Context, world: &'a World) -> Option<&'a UnionMatter> {
    world
        .unions_state()?
        .matters
        .iter()
        .filter(|m| !shelved(ctx, world, m.id))
        .min_by_key(|m| (m.expires, m.id))
}
pub(crate) fn matter_waiting(ctx: &egui::Context, world: &World) -> bool {
    next(ctx, world).is_some()
}
fn project(world: &World, id: u64) -> Option<&UnionProject> {
    world.unions_state()?.projects.iter().find(|p| p.id == id)
}
pub(super) fn title(content: &Content, world: &World, m: &UnionMatter) -> String {
    match &m.kind {
        UnionMatterKind::Invitation { project: id } => project(world, *id).map_or_else(
            || "A proposal of union".into(),
            |p| format!("{} proposes a union", name_of(content, &p.by.0)),
        ),
        UnionMatterKind::Independence { state } => {
            format!("{} demands independence", name_of(content, state))
        }
        UnionMatterKind::Approach { state, patron } => format!(
            "{} reaches for {}",
            name_of(content, &patron.0),
            name_of(content, state)
        ),
        UnionMatterKind::Secession { member, .. } => {
            format!("{} wants to leave", name_of(content, &member.0))
        }
        UnionMatterKind::Vote { federation, .. } => world.federation(*federation).map_or_else(
            || "A vote".into(),
            |f| format!("Council of the {}", f.title),
        ),
    }
}
fn flag(world: &World, m: &UnionMatter) -> Option<String> {
    Some(match &m.kind {
        UnionMatterKind::Invitation { project: id } => project(world, *id)?.by.0.clone(),
        UnionMatterKind::Independence { state } => state.clone(),
        UnionMatterKind::Approach { patron, .. } => patron.0.clone(),
        UnionMatterKind::Secession { member, .. } => member.0.clone(),
        UnionMatterKind::Vote { federation, .. } => {
            world.federation(*federation)?.vote.as_ref()?.by.0.clone()
        }
    })
}
fn text(content: &Content, world: &World, m: &UnionMatter) -> String {
    match &m.kind {
        UnionMatterKind::Invitation { project: id } => {
            let Some(p) = project(world, *id) else {
                return String::new();
            };
            let powers: Vec<String> = p
                .terms
                .powers
                .iter()
                .map(|x| x.label().to_lowercase())
                .collect();
            format!(
                "The {}: a {}. The seat would be in {}, and the government a {}. {}{}",
                p.terms.title,
                p.terms.form.label().to_lowercase(),
                name_of(content, &p.terms.seat.0),
                p.terms.rule.label().to_lowercase(),
                if powers.is_empty() {
                    "No power would leave your hands. ".to_owned()
                } else {
                    format!("You would share: {}. ", powers.join(", "))
                },
                if p.terms.exit_right {
                    "A member may leave again."
                } else {
                    "The treaty knows no way out."
                }
            )
        }
        UnionMatterKind::Independence { state } => format!(
            "Every square in {} is full. The crowd has one question for you, painted on a thousand banners: may we decide for ourselves?",
            name_of(content, state)
        ),
        UnionMatterKind::Approach { state, patron } => {
            let goal = world
                .state_bond(state)
                .and_then(|b| b.talks.as_ref())
                .map_or("a treaty".to_owned(), |t| {
                    format!("the {}", t.goal.treaty().to_lowercase())
                });
            format!(
                "Envoys of {} and {} have opened talks on {goal}. You have interests there. A word from you would be heard.",
                name_of(content, &patron.0),
                name_of(content, state)
            )
        }
        UnionMatterKind::Secession { federation, member } => format!(
            "\"We joined of our own will, and we will go the same way.\" The government of {} asks to leave the {}. The treaty has no answer. You must give one.",
            name_of(content, &member.0),
            world
                .federation(*federation)
                .map_or("union", |f| f.title.as_str())
        ),
        UnionMatterKind::Vote { federation, .. } => {
            let Some((f, v)) = world
                .federation(*federation)
                .and_then(|f| Some((f, f.vote.as_ref()?)))
            else {
                return String::new();
            };
            let (yes, no) = world.federal_count(content, f, v);
            let own = world
                .federal_weights(content, f)
                .get(&world.player.0)
                .copied()
                .unwrap_or(0);
            format!(
                "{} moves: {}. Without you, {}% of the votes are in favour and {}% against. You hold {}%. More than {}% of the votes cast must agree.",
                name_of(content, &v.by.0),
                v.motion.title(content),
                yes / 10,
                no / 10,
                own / 10,
                v.motion.need()
            )
        }
    }
}
pub(crate) fn matter_popup(
    ctx: &egui::Context,
    content: &Content,
    world: &World,
) -> Option<Outcome> {
    let m = next(ctx, world)?;
    modal(ctx, "union-matter", |ui| {
        let scene = match m.kind {
            UnionMatterKind::Independence { .. } => Scene::Square,
            UnionMatterKind::Secession { .. } => Scene::Bridge,
            UnionMatterKind::Approach { .. } => Scene::Desk,
            _ => Scene::Hall,
        };
        let rect = banner(
            ui,
            scene,
            &title(content, world, m),
            &theme::long_date(m.day),
        );
        if let Some(code) = flag(world, m) {
            paint_flag(
                ui.ctx(),
                ui.painter(),
                Rect::from_min_size(rect.min + Vec2::new(22.0, 20.0), Vec2::new(80.0, 60.0)),
                &code,
            );
        }
        body_frame(ui, |ui| {
            story(ui, &with_articles(&text(content, world, m)));
            let mut outcome = None;
            for (choice, about) in world.union_choices(content, m) {
                let action = act(UnionOrder::AnswerUnionMatter {
                    matter: m.id,
                    choice,
                });
                let war = choice == UnionChoice::Refuse
                    && matches!(m.kind, UnionMatterKind::Secession { .. });
                outcome = if war {
                    confirm_order_button(
                        ui,
                        content,
                        world,
                        action,
                        choice.label(),
                        "sword",
                        "This can end in war between members.",
                    )
                } else {
                    order_button(ui, content, world, action, choice.label(), "caret_right")
                }
                .or(outcome);
                note(ui, with_articles(&about));
            }
            later(ui, world, m.expires, m.id);
            outcome
        })
    })
}
