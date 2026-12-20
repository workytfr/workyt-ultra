use super::*;
use egui::{Event, Modifiers, PointerButton, Pos2};

#[test]
fn sheet_tags_wrap_without_losing_status() {
    let ctx = egui::Context::default();
    crate::fonts::FontBook::install(&ctx);
    theme::apply(&ctx);
    let mut art = ArtCache::default();
    for width in [260., 620.] {
        let mut frame = ctx.run_ui(Default::default(), |ui| {
            ui.set_width(width);
            super::super::site::sheet_tags(
                ui,
                &mut art,
                "Sciences de la Vie et de la Terre (SVT)",
                "Terminale",
                Some(("valide", "Vérifiée", super::super::site::Status::Sky)),
            );
        });
        frame.textures_delta.clear();
        let labels: Vec<_> = frame
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => Some((
                    t.galley.job.text.as_str(),
                    Rect::from_min_size(t.pos, t.galley.size()),
                )),
                _ => None,
            })
            .collect();
        assert_eq!(labels.len(), 3);
        assert!(
            labels.iter().all(|(_, r)| r.right() <= width + 12.),
            "{labels:?}"
        );
        assert!(!labels[1].1.intersects(labels[2].1));
        assert_eq!(labels[2].0, "Vérifiée");
    }
}

#[test]
fn reader_keeps_compound_icons_and_math() {
    let doc = rich::parse("👩‍🔬 **Atome** ⚛️ $x^2$ 🔬");
    let plain = reader::plain(&doc);
    assert!(plain.contains("👩‍🔬") && plain.contains("⚛️") && plain.contains("🔬"));
    assert!(plain.contains("x^2"));
    assert!(matches!(
        rich::course("## 💡 Définition\n\nUn atome.").first(),
        Some(RBlock::Callout(rich::Callout::Definition, _))
    ));
}

// Le clic emprunte exactement les zones interactives du bureau et les vraies routes publiques.
#[test]
#[ignore = "API publique de Workyt"]
fn author_click_opens_profile_then_another_sheet() {
    let ctx = egui::Context::default();
    crate::fonts::FontBook::install(&ctx);
    theme::apply(&ctx);
    let mut hub = Hub::default();
    let mut art = ArtCache::default();
    let (cards, _) = wk::fiches("", false, 1).unwrap();
    let card = cards.into_iter().find(|f| !f.author.id.is_empty()).unwrap();
    let profile = wk::members::profile(&card.author.id).unwrap();
    let (target, title, _) = profile
        .sheets
        .iter()
        .find(|(id, _, _)| id != &card.id)
        .unwrap();
    let name = card.author.name.clone();
    hub.section = Section::Fiches;
    hub.fiches.loaded = true;
    hub.fiches.items = vec![card];
    hub.fiches.total = 1;
    let mut time = 0.;
    let mut frame = |hub: &mut Hub, events| {
        time += 0.1;
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1024., 700.))),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ui| show(ui, hub, &mut art, &[], false, &mut Vec::new()),
        );
        out.textures_delta.clear();
        out.shapes
    };
    let mut click = |hub: &mut Hub, label: &str| {
        let mut pos = None;
        for i in 0..180 {
            let shapes = frame(hub, vec![]);
            if i >= 3 {
                pos = shapes.iter().find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.job.text == label => {
                        Some(t.pos + t.galley.size() * 0.5)
                    }
                    _ => None,
                });
                if pos.is_some() {
                    break;
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(40));
        }
        let pos = pos.unwrap_or_else(|| panic!("Libellé absent {label}"));
        let mouse = |pressed| Event::PointerButton {
            pos,
            pressed,
            button: PointerButton::Primary,
            modifiers: Modifiers::NONE,
        };
        frame(hub, vec![Event::PointerMoved(pos), mouse(true)]);
        frame(hub, vec![mouse(false)]);
    };
    click(&mut hub, &name);
    assert!(hub.members.is_open());
    assert!(!hub.fiche.active());
    click(&mut hub, title);
    assert!(!hub.members.is_open());
    assert_eq!(&hub.fiche.id, target);
}
