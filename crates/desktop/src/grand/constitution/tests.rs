use super::*;

/// Draw one page and return its words, checking that nothing leaves the panel.
fn words(world: &World, content: &Content, page: &mut Charter, width: f32) -> Vec<String> {
    fn collect(shape: &Shape, found: &mut Vec<(String, Rect)>) {
        match shape {
            Shape::Text(t) => found.push((t.galley.text().to_owned(), t.visual_bounding_rect())),
            Shape::Vec(v) => v.iter().for_each(|s| collect(s, found)),
            _ => {}
        }
    }
    let ctx = egui::Context::default();
    theme::install(&ctx);
    let mut found = vec![];
    for _ in 0..2 {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(width, 9000.0))),
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                page.show(ui, content, world);
            });
        });
        found.clear();
        for s in &output.shapes {
            collect(&s.shape, &mut found);
        }
    }
    for (text, rect) in &found {
        assert!(
            rect.left() >= -1.0 && rect.right() <= width + 1.0,
            "{text:?} leaves a {width}px panel at {rect:?}"
        );
    }
    found.into_iter().map(|(t, _)| t).collect()
}
fn world(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id(player), 7).unwrap();
    (content, world)
}
#[test]
fn every_page_fits_narrow_and_wide_panels() {
    for player in ["GBR", "SAU", "PAK", "USA"] {
        let (content, mut w) = world(player);
        w.advance(&content, DaySpan::new(31)).unwrap();
        for width in [360.0, 460.0, 620.0] {
            for leaf in [Leaf::Articles, Leaf::NewOrder, Leaf::Crown, Leaf::State] {
                let mut page = Charter {
                    leaf,
                    article: Some(Article::Speech),
                    to: Some(Provision::SpeechDenied),
                    aim: Some(Overhaul::Federation),
                };
                assert!(words(&w, &content, &mut page, width).len() > 8);
            }
        }
    }
}
#[test]
fn the_pages_say_what_matters() {
    let (content, w) = world("GBR");
    let mut page = Charter::default();
    let text = words(&w, &content, &mut page, 520.0).join("\n");
    assert!(text.contains("Constitutional monarchy"), "{text}");
    page.leaf = Leaf::Crown;
    let text = words(&w, &content, &mut page, 520.0).join("\n");
    assert!(
        text.contains("House of Windsor") && text.contains("1st in line"),
        "{text}"
    );
    page.leaf = Leaf::NewOrder;
    page.aim = Some(Overhaul::CrownRule);
    let text = words(&w, &content, &mut page, 520.0).join("\n");
    assert!(
        text.contains("By force") && text.contains("% today"),
        "{text}"
    );
    let (content, mut pakistan) = world("PAK");
    pakistan.advance(&content, DaySpan::new(31)).unwrap();
    let text = words(&pakistan, &content, &mut Charter::default(), 520.0).join("\n");
    assert!(text.contains("No elected parliament"), "{text}");
    let titles: Vec<_> = (alerts(&content, &pakistan).into_iter())
        .map(|a| a.title)
        .collect();
    assert!(titles.contains(&"No elected parliament".to_string()));
}
