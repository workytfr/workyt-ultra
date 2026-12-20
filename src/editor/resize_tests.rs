use super::*;
use crate::{composer::PALETTES, ui};

fn painter() -> egui::Painter {
    let ctx = egui::Context::default();
    crate::fonts::FontBook::install(&ctx);
    ctx.run_ui(Default::default(), |_| {})
        .textures_delta
        .clear();
    egui::Painter::new(ctx, egui::LayerId::background(), Rect::EVERYTHING)
}

#[test]
fn diagrammes_reduits_identiques_a_resolution_egale() {
    let painter = painter();
    let mut map = ui::carte::new_element(crate::carte::Fond::Europe);
    let Kind::Map(m) = &mut map.kind else {
        unreachable!()
    };
    m.pins.push(crate::carte::Pin {
        name: "Rome".into(),
        lat: 41.9,
        lon: 12.5,
        color: Rgba::hex(0xFF7700),
        symbol: crate::carte::Symbol::Traite,
    });
    for original in [
        map,
        ui::frise::demo("xxe"),
        ui::frise::demo("verticale"),
        ui::circuit::demo("serie"),
        Element::new(
            0.,
            0.,
            720.,
            432.,
            Kind::Geometry(crate::geometry::Plane::example()),
        ),
        Element::new(
            0.,
            0.,
            300.,
            90.,
            Kind::Math(MathProps {
                src: "a+b".into(),
                size: 22.,
                color: Rgba::hex(0x101010),
            }),
        ),
    ] {
        let mut petit = original.clone();
        resize_one(
            &mut petit,
            &original,
            Handle::E,
            pos2(original.w * 0.5, original.h * 0.5),
            false,
        );
        assert!((petit.h - original.h * 0.5).abs() < 0.01);
        let rendu = |mut e: Element| {
            e.x = 0.;
            e.y = 0.;
            let mut doc = Document::new("", e.w, e.h);
            doc.pages[0].elements.push(e);
            let svg = crate::export::page_svg(&painter, &doc, &doc.pages[0], false);
            crate::art::rasterize_with_fonts(&svg, 680).unwrap()
        };
        let a = rendu(original.clone());
        let b = rendu(petit);
        assert_eq!(a.resolution(), b.resolution());
        let ecarts = a
            .pixels()
            .iter()
            .zip(b.pixels())
            .filter(|(a, b)| a != b)
            .count();
        assert!(
            ecarts < a.pixels().len() / 40,
            "{} : {ecarts} pixels différents",
            original.kind_label()
        );
    }
}

#[test]
fn les_clics_sur_la_frise_reduite_conservent_la_date() {
    for nom in ["xxe", "verticale"] {
        let mut e = ui::frise::demo(nom);
        e.w *= 0.4;
        e.h *= 0.4;
        let Kind::Frise(p) = &e.kind else {
            unreachable!()
        };
        let (m, k) = crate::frise::composition(p, e.w);
        let (x, y) = if m.vertical {
            (m.axe, m.pos(1950.))
        } else {
            (m.pos(1950.), m.axe)
        };
        let mut doc = Document::new("", 794., 1123.);
        let id = e.id;
        doc.pages[0].elements.push(e);
        let mut ed = Editor::new(doc, None);
        ed.canvas_rect = Rect::from_min_size(Pos2::ZERO, vec2(950., 1000.));
        ed.sel = vec![id];
        ed.frise_pick = Some(id);
        let pos = ed.page_view(0).to_screen(pos2(k * x, k * y));
        egui::Context::default()
            .run_ui(Default::default(), |ui| {
                assert!(ui::frise::pointer(&mut ed, ui, pos, true, true, 1.));
            })
            .textures_delta
            .clear();
        let Kind::Frise(p) = &ed.doc.get(id).unwrap().kind else {
            unreachable!()
        };
        assert_eq!(p.jalons.last().unwrap().date, 1950.);
    }
}

#[test]
fn encadre_et_tableau_avec_enregistrement() {
    let painter = painter();
    let mut doc = Document::new("", 794., 1123.);
    let mut card = ui::presets::boxed(&ui::presets::BOXES[0]);
    let Kind::Text(before) = &mut card.kind else {
        unreachable!()
    };
    before.letter_spacing = 1.;
    before.text = "Une courte définition".into();
    card.h = crate::flow::measure(&painter, &card);
    let mut small = card.clone();
    resize_one(&mut small, &card, Handle::E, pos2(card.w / 2., 0.), false);
    doc.pages[0].elements.push(small);
    let table = PALETTES[0]
        .1
        .table(&[vec!["Nom", "Ville"], vec!["A", "Rome"]], 2, true);
    for mut e in table {
        e.group = Some(98);
        let original = e.clone();
        scale_about(&mut e, &original, Pos2::ZERO, 0.5);
        doc.pages[0].elements.push(e);
    }
    let mut loaded = Document::from_json(&doc.to_json()).unwrap();
    render::sync_text_heights(&painter, &mut loaded, &mut Default::default());
    let els = &loaded.pages[0].elements;
    let Kind::Text(t) = &els[0].kind else {
        unreachable!()
    };
    assert_eq!(
        (
            t.label_height(),
            t.letter_spacing,
            t.radius,
            t.padding,
            t.inner_left()
        ),
        (11., 0.5, 7., 8., 11.)
    );
    assert!((els[0].h - card.h * 0.5).abs() < 1.1);
    assert!((els[3].y - els[1].rect().bottom() - 1.).abs() < 0.01);
    assert!((els[2].x - els[1].rect().right() - 1.).abs() < 0.01);
    let svg = crate::export::page_svg(&painter, &loaded, &loaded.pages[0], false);
    assert!(svg.contains("font-size=\"5.25\""));
    let mut restored = els[0].clone();
    resize_one(&mut restored, &els[0], Handle::E, pos2(card.w, 0.), false);
    let Kind::Text(t) = &restored.kind else {
        unreachable!()
    };
    assert_eq!(
        (t.label_height(), t.letter_spacing, t.radius, t.padding),
        (22., 1., 14., 16.)
    );
}

#[test]
fn poignees_du_paragraphe_pendant_la_saisie_et_annulation() {
    use egui::{Event, PointerButton};
    for handle in [Handle::E, Handle::SE] {
        let ctx = egui::Context::default();
        crate::fonts::FontBook::install(&ctx);
        let mut art = ArtCache::default();
        let mut doc = crate::docflow::blank("");
        let e = crate::docflow::paragraph("normal", "Paragraphe à réduire");
        let id = e.id;
        doc.pages[0].elements = vec![e];
        let mut ed = Editor::new(doc, None);
        ed.start_editing(id);
        let mut time = 0.;
        let mut frame = |ed: &mut Editor, events| {
            time += 0.1;
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1120., 840.))),
                events,
                time: Some(time),
                ..Default::default()
            };
            ctx.run_ui(input, |ui| ed.canvas(ui, &mut art))
                .textures_delta
                .clear();
        };
        for _ in 0..3 {
            frame(&mut ed, vec![]);
        }
        let start = ed
            .handles()
            .into_iter()
            .find(|(h, _)| *h == handle)
            .unwrap()
            .1;
        let old = ed.doc.get(id).unwrap().clone();
        let Kind::Text(t) = &old.kind else {
            unreachable!()
        };
        let dest = start - vec2(old.w * ed.zoom * 0.5, 0.);
        let click = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        frame(
            &mut ed,
            vec![Event::PointerMoved(start), click(start, true)],
        );
        frame(&mut ed, vec![Event::PointerMoved(dest)]);
        frame(&mut ed, vec![click(dest, false)]);
        frame(&mut ed, vec![]);
        let new = ed.doc.get(id).unwrap();
        let Kind::Text(resized) = &new.kind else {
            unreachable!()
        };
        let k = new.w / old.w;
        assert!((0.45..0.55).contains(&k), "{handle:?} / {k}");
        let expected = if handle.corner() { t.size * k } else { t.size };
        assert!((resized.size - expected).abs() < 0.01);
        ed.undo(2.);
        let back = ed.doc.get(id).unwrap();
        assert_eq!(back.w, old.w);
        assert!(matches!(&back.kind,Kind::Text(restored) if restored.size == t.size));
    }
}

#[test]
fn une_ancienne_frise_garde_sa_largeur_de_composition() {
    let mut doc = Document::new("", 1123., 794.);
    let mut e = ui::frise::demo("xxe");
    let Kind::Frise(p) = &mut e.kind else {
        unreachable!()
    };
    e.w = 1000.;
    e.h = crate::frise::mise_en_page(p, e.w).h;
    doc.pages[0].elements.push(e.clone());
    let legacy = doc.to_json().replace("\"largeur_reference\":680.0,", "");
    assert!(!legacy.contains("largeur_reference"));
    let mut restored = Document::from_json(&legacy).unwrap();
    render::sync_block_heights(&mut restored, None);
    let el = restored.get(e.id).unwrap();
    assert_eq!(el.h, e.h);
    let mut small = el.clone();
    resize_one(&mut small, el, Handle::E, pos2(500., el.h / 2.), false);
    assert_eq!(small.h, e.h / 2.);
}

#[test]
fn les_bulles_et_les_branches_suivent_le_groupe_sans_cumul() {
    let mut ed = Editor::new(Document::new("", 794., 1123.), None);
    ed.add_composition(
        PALETTES[0].1.build(crate::composer::Block::Mind, false),
        None,
        0.,
    );
    ed.canvas_rect = Rect::from_min_size(Pos2::ZERO, vec2(1240., 900.));
    let before = ed.doc.to_json();
    let handles = ed.handles();
    let coin = |handle| handles.iter().find(|(h, _)| *h == handle).unwrap().1;
    let start = coin(Handle::SE);
    let anchor = coin(Handle::NW);
    ed.begin_handle_drag(Handle::SE, start);
    for k in [0.9, 0.6, 0.5] {
        ed.update_drag(anchor + (start - anchor) * k, Modifiers::NONE, 1.);
    }
    ed.end_drag();
    let restored = Document::from_json(&ed.doc.to_json()).unwrap();
    let els = &restored.pages[0].elements;
    for pair in els[..8].chunks_exact(2) {
        let Kind::Line(l) = &pair[0].kind else {
            unreachable!()
        };
        let Kind::Text(t) = &pair[1].kind else {
            unreachable!()
        };
        assert!((l.width - 1.25).abs() < 0.01);
        assert!((t.size - 9.).abs() < 0.01);
        assert!((t.padding - 6.5).abs() < 0.01);
        assert!((pair[1].w - 90.).abs() < 0.01);
    }
    ed.undo(2.);
    assert_eq!(ed.doc.to_json(), before);
}

#[test]
fn le_contour_suit_la_forme_sauf_si_le_reglage_est_desactive() {
    for fixe in [false, true] {
        let mut e = ui::presets::shape(ShapeKind::Bubble);
        let Kind::Shape(s) = &mut e.kind else {
            unreachable!()
        };
        if fixe {
            s.options.scale_style = false;
        }
        let mut doc = Document::new("", 794., 1123.);
        doc.pages[0].elements.push(e);
        let saved = Document::from_json(&doc.to_json()).unwrap();
        let before = &saved.pages[0].elements[0];
        let mut after = before.clone();
        resize_one(&mut after, before, Handle::SE, before.center(), false);
        let Kind::Shape(s) = &after.kind else {
            unreachable!()
        };
        let k = if fixe { 1. } else { 0.5 };
        assert_eq!(s.stroke_width, 2.5 * k);
        assert_eq!(s.radius, 18. * k);
    }
}
