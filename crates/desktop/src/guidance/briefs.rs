//! What a newcomer should know about each country before choosing it.
use super::*;
use theme::{BAD, GOOD, MUTED, WARN};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Challenge {
    Gentle,
    Steady,
    Demanding,
    Harsh,
}
impl Challenge {
    pub fn label(self) -> &'static str {
        match self {
            Self::Gentle => "Gentle start",
            Self::Steady => "Steady start",
            Self::Demanding => "Demanding",
            Self::Harsh => "For experts",
        }
    }
    fn color(self) -> Color32 {
        match self {
            Self::Gentle => GOOD,
            Self::Steady => PARCHMENT,
            Self::Demanding => WARN,
            Self::Harsh => BAD,
        }
    }
}
#[derive(Clone, Copy)]
pub struct Brief {
    pub country: &'static str,
    pub challenge: Challenge,
    /// Why anybody would want to play it.
    pub appeal: &'static str,
    pub problems: [&'static str; 3],
    pub plan: [&'static str; 3],
}
/// Figures behind these notes are the opening values of the campaign data.
pub const BRIEFS: &[Brief] = &[
    Brief {
        country: "USA",
        challenge: Challenge::Gentle,
        appeal: "The strongest economy and the largest forces. Every quarrel in the world finds its way to your desk.",
        problems: [
            "Alliances and spheres cost influence every day",
            "Large forces are dear to keep",
            "Voters judge you at home, not abroad",
        ],
        plan: [
            "Open the focus tree and choose a road",
            "Hold your sphere before you widen it",
            "Add trade agreements while you are liked",
        ],
    },
    Brief {
        country: "JPN",
        challenge: Challenge::Steady,
        appeal: "A rich, orderly workshop that sells to the whole world and buys what it eats and burns.",
        problems: [
            "Only about half of its food is grown at home",
            "Energy also comes by sea",
            "Small forces in an armed neighbourhood",
        ],
        plan: [
            "Fund a food programme first",
            "Sign trade agreements to keep goods coming",
            "Put your laboratories to work",
        ],
    },
    Brief {
        country: "DEU",
        challenge: Challenge::Gentle,
        appeal: "A wealthy economy in the middle of Europe, with good offices and neighbours who listen.",
        problems: [
            "Voters expect a lot and tire of good news",
            "Modest forces between larger powers",
            "Idle money and influence gain you nothing",
        ],
        plan: [
            "Begin your first national focus",
            "Send envoys to neighbours in Central Europe",
            "Build factories while the budget is sound",
        ],
    },
    Brief {
        country: "GBR",
        challenge: Challenge::Gentle,
        appeal: "Old ties on every continent, a capable navy and the ear of Washington and Europe alike.",
        problems: [
            "A quarter of its food must be bought abroad",
            "Energy falls a little short",
            "Many friends, many obligations",
        ],
        plan: [
            "Fund food or energy early",
            "Use your four envoys from the first day",
            "Trade with everybody who will sign",
        ],
    },
    Brief {
        country: "FRA",
        challenge: Challenge::Gentle,
        appeal: "Food and power to spare, a strong army and influence across much of Africa.",
        problems: [
            "Rivals court the same African states",
            "Quick to strike and slow to reform",
            "Forces eat into the budget",
        ],
        plan: [
            "Guard the states already in your sphere",
            "Pick one reform and see it through",
            "Sell what you have in plenty",
        ],
    },
    Brief {
        country: "CHN",
        challenge: Challenge::Steady,
        appeal: "The fastest climb of the new century, led by one party and more than a billion people.",
        problems: [
            "Offices are thin, so tax is missed and works run late",
            "Income per head is still low",
            "Growth unsettles older powers",
        ],
        plan: [
            "Build industry early and often",
            "Keep the party's inner circle loyal",
            "Strengthen the civil service",
        ],
    },
    Brief {
        country: "BRA",
        challenge: Challenge::Steady,
        appeal: "Plenty of food and energy, no enemies next door and a whole continent to lead.",
        problems: [
            "Weak tax collection",
            "Wide gaps between rich and poor",
            "Far from the great markets",
        ],
        plan: [
            "Send envoys to South American neighbours",
            "Raise services as money allows",
            "Sell food and look for investors",
        ],
    },
    Brief {
        country: "IND",
        challenge: Challenge::Demanding,
        appeal: "The largest democracy, courted by everyone and bound to no one.",
        problems: [
            "Power cuts: a fifth of the energy is missing",
            "Weak offices and low incomes",
            "Disputed borders and armed neighbours",
        ],
        plan: [
            "Start an energy programme at once",
            "Stay on speaking terms with every camp",
            "Put research on farming and power",
        ],
    },
    Brief {
        country: "RUS",
        challenge: Challenge::Demanding,
        appeal: "Vast energy and a vast arsenal, with an economy far smaller than its reputation.",
        problems: [
            "Income leans on energy prices",
            "Forces larger than the budget likes",
            "Neighbours are wary of you",
        ],
        plan: [
            "Turn energy income into factories",
            "Mend relations before you test them",
            "Feed the country: food falls short",
        ],
    },
    Brief {
        country: "SAU",
        challenge: Challenge::Demanding,
        appeal: "Oil enough to move the world price, ruled by a royal house and watched by the clergy.",
        problems: [
            "Half of all food must be imported",
            "Nearly all income comes from oil",
            "No elections, so anger shows late",
        ],
        plan: [
            "Start a food programme on the first day",
            "Keep the royal house and the scholars content",
            "Use oil money to build other trades",
        ],
    },
    Brief {
        country: "ZAF",
        challenge: Challenge::Demanding,
        appeal: "A young democracy with moral weight and the busiest economy in its region.",
        problems: [
            "Many people are out of work",
            "Limited money for great hopes",
            "Small forces and few envoys",
        ],
        plan: [
            "Win your neighbours with envoys",
            "Spend on services with care",
            "Build industries that hire",
        ],
    },
    Brief {
        country: "IRN",
        challenge: Challenge::Harsh,
        appeal: "Clerics and an elected assembly share power over a proud country with energy to spare.",
        problems: [
            "Few friends and strong opponents",
            "Reformers and hardliners pull apart",
            "Unrest can grow into a revolution",
        ],
        plan: [
            "Watch unrest and loyalty every month",
            "Seek a pact with one large power",
            "Raise approval before you raise your voice",
        ],
    },
    Brief {
        country: "CUB",
        challenge: Challenge::Harsh,
        appeal: "A small island with a big voice, one party and a very large neighbour.",
        problems: [
            "Short of both energy and food",
            "Tiny income, few trading partners",
            "Left alone, it can slide into revolution",
        ],
        plan: [
            "Food and energy come before everything",
            "Find buyers and lenders abroad",
            "Keep the ruling circle loyal",
        ],
    },
    Brief {
        country: "PRK",
        challenge: Challenge::Harsh,
        appeal: "A closed state with an outsized army and almost nothing to feed it with.",
        problems: [
            "A third of food and energy is missing",
            "Offices barely work",
            "Nearly everyone distrusts you",
        ],
        plan: [
            "Feed people before soldiers",
            "Lean on the few friends you have",
            "Trade tension for aid",
        ],
    },
    Brief {
        country: "MMR",
        challenge: Challenge::Harsh,
        appeal: "Officers rule a fertile country that the world would rather not talk to.",
        problems: [
            "The weakest offices of all",
            "A quarter of the energy is missing",
            "Officers may turn on each other",
        ],
        plan: [
            "Start an energy programme",
            "Keep the security services content",
            "Mend ties with neighbours one at a time",
        ],
    },
];
pub fn of(country: &str) -> Option<Brief> {
    let first = BRIEFS.iter().copied().find(|b| b.country == country);
    first.or_else(|| {
        let (country, b) = sim_core::added_brief(country)?;
        let levels = [
            Challenge::Gentle,
            Challenge::Steady,
            Challenge::Demanding,
            Challenge::Harsh,
        ];
        Some(Brief {
            country,
            challenge: *levels.get(usize::from(b.challenge))?,
            appeal: b.appeal,
            problems: b.problems,
            plan: b.plan,
        })
    })
}
/// Name and challenge, for the row of flags.
pub fn hint(id: &CountryId, name: &str) -> String {
    of(&id.0).map_or_else(
        || name.to_owned(),
        |b| format!("{name} · {}", b.challenge.label()),
    )
}

fn list(ui: &mut egui::Ui, icon: &str, color: Color32, title: &str, lines: &[&str]) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.label(
            RichText::new(title)
                .font(theme::bold(13.5))
                .color(BRASS_BRIGHT),
        );
        for line in lines {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.label(theme::icon_text(icon, 12.5, color));
                ui.add(
                    egui::Label::new(
                        RichText::new(*line)
                            .font(theme::body(13.0))
                            .color(PARCHMENT),
                    )
                    .wrap(),
                );
            });
        }
    });
}
impl GameApp {
    /// A plate between the menu and the nation card, above the row of flags.
    pub(crate) fn country_brief(&mut self, ctx: &egui::Context, left: f32, right: f32, foot: f32) {
        let Some(brief) = of(&self.selected.0).filter(|_| self.content.strategy.is_some()) else {
            return;
        };
        let room = right - left - 24.0;
        if room < 230.0 {
            return;
        }
        let top = ctx.content_rect().top();
        let height = self
            .guidance
            .briefing_height
            .clamp(80.0, (foot - top - 24.0).max(80.0));
        let width = room.min(760.0);
        let rect = Rect::from_min_size(
            pos2((left + right - width) / 2.0, foot - height - 12.0),
            vec2(width, height),
        );
        let name = grand::name_of(&self.content, &self.selected.0);
        let used = board(ctx, "country_brief", rect, ("compass", &name), |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            // The challenge sits on the header, at its right end.
            let label = brief.challenge.label();
            let at = pos2(rect.right() - 12.0, rect.top() + 14.0);
            let drawn = ui.painter().text(
                at,
                egui::Align2::RIGHT_CENTER,
                label,
                theme::bold(13.5),
                brief.challenge.color(),
            );
            for step in 0..4 {
                let lit = step <= brief.challenge as i32;
                let x = drawn.left() - 12.0 - (3 - step) as f32 * 11.0;
                ui.painter().circle_filled(
                    pos2(x, at.y),
                    3.5,
                    if lit {
                        brief.challenge.color()
                    } else {
                        MUTED.gamma_multiply(0.35)
                    },
                );
            }
            ui.add(
                egui::Label::new(
                    RichText::new(brief.appeal)
                        .font(theme::body(14.0))
                        .italics()
                        .color(PARCHMENT),
                )
                .wrap(),
            );
            let problems = |ui: &mut egui::Ui| {
                list(ui, "warning", WARN, "What to worry about", &brief.problems);
            };
            let plan = |ui: &mut egui::Ui| {
                list(ui, "arrow_right", GOOD, "A first plan", &brief.plan);
            };
            if width > 440.0 {
                ui.columns(2, |cells| {
                    problems(&mut cells[0]);
                    plan(&mut cells[1]);
                });
            } else {
                problems(ui);
                plan(ui);
            }
        });
        if (used - self.guidance.briefing_height).abs() > 0.5 {
            self.guidance.briefing_height = used;
            ctx.request_repaint();
        }
    }
}
