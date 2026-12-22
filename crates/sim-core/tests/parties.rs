//! Parties, chambers, campaigns, elections and their closed-system counterparts.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str, seed: u64) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id(player), seed).unwrap();
    (content, world)
}

#[test]
fn every_country_opens_with_its_own_kind_of_assembly() {
    let (content, world) = campaign("GBR", 1);
    for d in &content.countries {
        let p = world.politics_of(&d.id).unwrap();
        for c in &p.chambers {
            assert_eq!(c.benches.iter().map(|b| b.seats).sum::<i32>(), c.seats);
            for b in &c.benches {
                assert!(!world.party_name(&content, &d.id, &b.party).is_empty());
                let v = world.party_stance(&d.id, &b.party, Statute::GreenTransition);
                assert!((-100..=100).contains(&v));
            }
        }
        if d.regime.competitive() {
            assert_eq!(p.chambers[0].kind, ChamberKind::Lower);
            let ruling: i32 = d.coalition.iter().map(|x| p.chambers[0].seats_of(x)).sum();
            assert!(ruling > 0, "{}", d.name);
        }
    }
    let of = |code: &str| &world.politics_of(&id(code)).unwrap().chambers;
    assert_eq!(of("GBR")[0].seats, 659);
    assert_eq!(of("SAU")[0].power, ChamberPower::Advisory);
    assert!(of("MMR").is_empty());
}
