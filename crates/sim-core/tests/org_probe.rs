use sim_core::*;
#[test]
#[ignore]
fn probe() {
    let content = Content::grand_strategy_bundled().unwrap();
    let w = World::new(&content, CountryId("USA".into()), 2000).unwrap();
    let s = &w.strategy.as_ref().unwrap().statecraft.orgs;
    let codes: Vec<String> = w
        .countries
        .keys()
        .map(|c| c.0.clone())
        .chain(w.strategy.as_ref().unwrap().minors.keys().cloned())
        .collect();
    for o in &s.list {
        let goal: i32 = w.org_cohesion_parts(&content, o).iter().map(|p| p.1).sum();
        println!(
            "\n{} {} members {} cands {} coh {} goal {goal} depth {} months {} integ {} conditions {:?}",
            o.key,
            o.name,
            o.members.len(),
            o.candidates.len(),
            o.cohesion,
            o.depth(),
            o.talk_months(),
            o.integration(),
            o.conditions
        );
        for m in o.members.iter().filter(|m| {
            w.countries.contains_key(&CountryId(m.code.clone())) || o.members.len() < 22
        }) {
            let inc: i32 = w
                .org_member_effects(&content, o, &m.code)
                .iter()
                .filter(|e| e.1 == EffectKind::Income)
                .map(|e| e.2)
                .sum();
            print!(
                " {}:inc{}/app{}/eag{}/wt{}",
                m.code,
                inc,
                w.org_appeal(&content, o, &m.code).score(),
                w.org_eagerness(o, &m.code),
                w.org_weight(&content, &m.code)
            );
        }
        println!();
        for c in &o.candidates {
            let kind = match c.stage {
                OrgStage::Applied => OrgMotionKind::OpenTalks {
                    code: c.code.clone(),
                },
                _ => OrgMotionKind::Admit {
                    code: c.code.clone(),
                },
            };
            let t = w.org_trial_tally(&content, o, kind, None);
            let pace: i32 = w.org_talk_pace(&content, o, c).iter().map(|p| p.1).sum();
            let no: Vec<_> = t
                .seats
                .iter()
                .filter(|s| s.ballot == Ballot::No)
                .map(|s| format!("{}{:?}", s.code, s.reasons.reasons))
                .take(2)
                .collect();
            println!(
                "  cand {} {:?} {} pace {pace} tally {}/{}/{} {} {:?}",
                c.code, c.stage, c.progress, t.yes, t.no, t.abstain, t.passes, no
            );
        }
        let mut wants: Vec<(i32, String)> = codes
            .iter()
            .filter(|c| {
                !o.has_member(c)
                    && o.candidate(c).is_none()
                    && World::org_scope_covers(&content, o, c)
            })
            .map(|c| (w.org_appeal(&content, o, c).score(), c.clone()))
            .collect();
        wants.sort();
        wants.reverse();
        println!("  wants {:?}", wants.iter().take(14).collect::<Vec<_>>());
        for k in [
            OrgMotionKind::Dues {
                level: (o.dues + 1).min(3),
            },
            OrgMotionKind::Dissolve,
            OrgMotionKind::AddArticle {
                article: OrgArticle::Court,
            },
            OrgMotionKind::AddArticle {
                article: OrgArticle::HumanRights,
            },
            OrgMotionKind::Quota { cut: 1 },
        ] {
            let t = w.org_trial_tally(&content, o, k.clone(), None);
            print!(
                "  {}: {}/{}/{} {}",
                k.title(&content),
                t.yes,
                t.no,
                t.abstain,
                t.passes
            );
        }
        println!();
        let (step, bar) = w.org_next_step(&content, o);
        println!("  next {:?} {:?}", step, bar);
    }
}
#[test]
#[ignore]
fn long() {
    let content = Content::grand_strategy_bundled().unwrap();
    let years: u32 = std::env::var("YEARS")
        .ok()
        .and_then(|y| y.parse().ok())
        .unwrap_or(20);
    let who = std::env::var("WHO").unwrap_or("USA".into());
    let mut w = World::new(&content, CountryId(who), 2000).unwrap();
    let mut seen = std::collections::BTreeSet::new();
    let t = std::time::Instant::now();
    for y in 0..years {
        for _ in 0..12 {
            w.advance(&content, DaySpan::new(30)).unwrap();
            for o in &w.strategy.as_ref().unwrap().statecraft.orgs.list {
                for n in &o.log {
                    let l = format!("{} {} {}", n.day.units(), o.short, n.text);
                    if seen.insert(l.clone()) {
                        println!("{l}");
                    }
                }
            }
        }
        w.validate(&content).unwrap();
        println!("-- year {} ({}s)", 2001 + y, t.elapsed().as_secs());
    }
    for o in &w.strategy.as_ref().unwrap().statecraft.orgs.list {
        println!(
            "{} {}: {} members, {} cands, coh {}, integ {}, charter {:?}, opt {:?}",
            o.key,
            o.name,
            o.members.len(),
            o.candidates.len(),
            o.cohesion,
            o.integration(),
            o.charter
                .iter()
                .filter(|c| c.since.is_some())
                .map(|c| c.article)
                .collect::<Vec<_>>(),
            o.members
                .iter()
                .filter(|m| !m.opt_outs.is_empty())
                .map(|m| (m.code.clone(), m.opt_outs.len()))
                .collect::<Vec<_>>()
        );
    }
    for (c, x) in &w.countries {
        let n = &w.strategy.as_ref().unwrap().nations[c];
        println!(
            "{} appr {} debt% {} infl {}",
            c.0,
            x.approval,
            w.debt_share(&content, c) / 100,
            n.influence / 100
        );
    }
}
