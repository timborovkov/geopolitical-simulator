use super::super::tests::{context, expect, input, panel, press, texts};
use super::*;
use std::cell::RefCell;

/// A year in: Germany builds at home and abroad, has a stalled site and a foreign offer.
fn busy() -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id("DEU"), 3).unwrap();
    for action in [
        order(ProvinceOrder::Improve {
            province: "DEU.saxony".into(),
            work: ProvinceWork::Rail,
        }),
        StrategyAction::Economy(sim_core::EcoOrder::Build {
            place: "DEU.bavaria".into(),
            kind: "car_works".into(),
            levels: 1,
        }),
    ] {
        let action = sim_core::Action::Strategy { action };
        world.issue(&content, action).unwrap();
    }
    let day = world.day;
    let s = &mut world.strategy.as_mut().unwrap().provinces;
    s.projects[0].trouble = Some((ProvinceTrouble::Court, day));
    s.offers.push(ProvinceOffer {
        id: 9_999,
        from: id("JPN"),
        province: "DEU.hamburg".into(),
        work: ProvinceWork::Port,
        terms: ProvinceTerms::Loan,
        cost: 900,
        expires: sim_core::CampaignDay::new(day.units() + 60),
    });
    s.leases.push(ProvinceLease {
        project: 9_998,
        province: "CZE".into(),
        work: ProvinceWork::Rail,
        terms: ProvinceTerms::Loan,
        investor: id("DEU"),
        host: "CZE".into(),
        yearly: 70,
        starts: day,
        until: sim_core::CampaignDay::new(day.units() + 3650),
    });
    (content, world)
}
fn open(province: &str) -> Provinces {
    Provinces {
        selected: Some(province.into()),
        ..Default::default()
    }
}
#[test]
fn a_province_shows_what_stands_there_and_what_can_be_done() {
    let (content, world) = busy();
    let before = world.hash();
    for width in [360.0, 420.0, 620.0] {
        let words = panel(width, |ui| {
            open("DEU.bavaria").show(ui, &content, &world);
        });
        expect(
            &words,
            &[
                "Bavaria",
                "Your province",
                "Known for",
                "Industry here",
                "Build here",
                "Roads and railways",
                "Power grid",
                "Your provinces",
                "Saxony",
                "Japan offers to build in Hamburg",
                "Contracts",
            ],
        );
        // Bavaria has no coast.
        assert!(!words.iter().any(|w| w == "Port"), "{words:?}");
        let words = panel(width, |ui| {
            open("DEU.saxony").show(ui, &content, &world);
        });
        expect(
            &words,
            &["Saxony", "Work has stopped at 0%", "Under construction"],
        );
        for answer in ProvinceAnswer::ALL {
            expect(&words, &[answer.label()]);
        }
        let words = panel(width, |ui| {
            open("FRA.brittany").show(ui, &content, &world);
        });
        expect(
            &words,
            &[
                "Brittany",
                "Province of France",
                "Build abroad",
                "Diplomacy with France",
            ],
        );
        let words = panel(width, |ui| {
            regional::Regional::default().show(ui, &content, &world, Some("NOR"));
        });
        expect(&words, &["Build roads and ports", "Offer as a loan"]);
        let words = panel(width, |ui| {
            Provinces::default().show(ui, &content, &world);
        });
        expect(&words, &["Your provinces"]);
        assert!(!words.iter().any(|w| w == "Build here"));
    }
    assert_eq!(world.hash(), before);
}
#[test]
fn a_press_gives_the_order_for_that_province() {
    let (content, world) = busy();
    let press_on = |label: &str, province: &str| {
        let ctx = context();
        let result = RefCell::new(None);
        let run = |events| {
            ctx.run(input(580.0, 4000.0, events), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    if let Some(outcome) = open(province).show(ui, &content, &world) {
                        result.replace(Some(outcome));
                    }
                });
            })
        };
        run(vec![]);
        let at = texts(&run(vec![]))
            .into_iter()
            .find(|(t, _)| t == label)
            .unwrap_or_else(|| panic!("missing {label}"))
            .1
            .center();
        run(press(at, true));
        run(press(at, false));
        result.into_inner()
    };
    assert_eq!(
        press_on("Power grid", "DEU.bavaria"),
        Some(Outcome::Order(order(ProvinceOrder::Improve {
            province: "DEU.bavaria".into(),
            work: ProvinceWork::Grid,
        })))
    );
    assert_eq!(
        press_on("Accept", "DEU.bavaria"),
        Some(Outcome::Order(order(ProvinceOrder::Answer {
            offer: 9_999,
            accept: true,
        })))
    );
    assert_eq!(
        press_on("London", "GBR.london"),
        None,
        "the heading is no button"
    );
    assert_eq!(
        press_on("Hesse", "DEU.bavaria"),
        Some(Outcome::SelectProvince("DEU.hesse".into()))
    );
}
#[test]
fn stalled_work_and_offers_ask_for_attention() {
    let (content, world) = busy();
    let found = alerts(&content, &world);
    let titles: Vec<_> = found.iter().map(|a| a.title.as_str()).collect();
    assert_eq!(
        titles,
        ["Building work has stopped", "A foreign offer to build"]
    );
    let missing = theme::icon("no-such-icon");
    for name in found.iter().map(|a| a.icon).chain([
        "train",
        "anchor",
        "lightning",
        "path",
        "smiley",
        "factory",
        "map_pin",
        "star",
        "flag",
        "users",
        "coins",
        "heart",
        "bank",
        "key",
        "hard_hat",
        "minus",
        "clock",
        "buildings",
    ]) {
        assert_ne!(theme::icon(name), missing, "{name}");
    }
}
#[test]
fn map_modes_colour_every_province() {
    let (content, world) = busy();
    let here = || {
        let all = province_profiles().iter();
        all.filter(|p| world.countries.contains_key(&p.country))
    };
    for lens in [Lens::Roads, Lens::Factories, Lens::Mood] {
        assert!(lens.provincial());
        assert_eq!(fills(lens, &world).len(), here().count());
        assert!(legend(lens).len() >= 5);
        for code in ["GBR", "NOR"] {
            assert!(
                lens.shade(&content, &world, code).is_some(),
                "{lens:?} {code}"
            );
            assert!(lens.hint(&content, &world, code).is_some() || lens == Lens::Factories);
        }
    }
    for p in here() {
        assert!(map_notes(&content, &world, &p.id).len() >= 4, "{}", p.id);
    }
}
#[test]
fn a_province_lists_its_cities_and_only_its_owner_may_rename_them() {
    let (content, world) = busy();
    let show = |panel_state: &mut Provinces| {
        let shown = RefCell::new(panel_state);
        panel(420.0, |ui| {
            shown.borrow_mut().show(ui, &content, &world);
        })
    };
    let mut own = open("DEU.bavaria");
    own.naming.begin("DEU.bavaria", CityKind::Main, "München");
    let words = show(&mut own);
    expect(
        &words,
        &["Cities", "Munich", "Main city", "Rename", "Give this name"],
    );
    let mut foreign = open("FRA.normandy");
    let words = show(&mut foreign);
    expect(&words, &["Cities", "Rouen", "Le Havre", "Port"]);
    assert!(!words.iter().any(|w| w == "Rename"), "{words:?}");
}
