//! Outils temporaires de la fiche. Aucune donnée de l'interface dans le .wkt.
use super::widgets;
use crate::{art::ArtCache, editor::Editor, model::*, theme};
use egui::{pos2, vec2, Align2, Color32, Key, Pos2, Rect, RichText, Sense, Stroke, Ui};
use egui_phosphor::regular as ph;
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub struct Tools {
    pub photo: Option<super::photo::Photo>,
    picker: Option<Picker>,
    slides: Option<Slides>,
}

struct Slides {
    index: usize,
    fullscreen: bool,
}
struct Picker {
    capture: Arc<Mutex<Option<Arc<egui::ColorImage>>>>,
    texture: Option<egui::TextureHandle>,
    start: f64,
}

pub fn can_pick(ed: &Editor) -> bool {
    ed.selected().iter().any(|e| {
        !e.mask
            && !e.locked
            && match &e.kind {
                Kind::Shape(_) | Kind::Text(_) | Kind::Line(_) | Kind::Math(_) => true,
                Kind::Art(a) => a.source == ArtSource::Workyt,
                _ => false,
            }
    })
}

pub fn pick(ed: &mut Editor, ctx: &egui::Context, now: f64) {
    ed.finish_editing(now);
    let capture = Arc::new(Mutex::new(None));
    let slot = capture.clone();
    ctx.request_screenshot(move |img| {
        *slot.lock().unwrap() = Some(img);
    });
    ed.tools.picker = Some(Picker {
        capture,
        texture: None,
        start: now,
    });
    ctx.request_repaint();
}

fn apply_color(ed: &mut Editor, c: Rgba, now: f64) {
    ed.edit_selected(now, |e| {
        if e.mask || e.locked {
            return;
        }
        match &mut e.kind {
            Kind::Shape(s) => {
                s.fill = Some(c);
                s.options.gradient = None;
            }
            Kind::Text(t) => t.color = c,
            Kind::Line(t) => t.color = c,
            Kind::Math(t) => t.color = c,
            Kind::Art(a) if a.source == ArtSource::Workyt => a.tint = Some(c),
            _ => {}
        }
    });
    ed.toast = Some(format!("Couleur appliquée  {}", c.to_hex()));
}

pub fn present(ed: &mut Editor, ctx: &egui::Context, now: f64) {
    ed.finish_editing(now);
    let fullscreen = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
    ed.tools.slides = Some(Slides {
        index: ed.page.min(ed.doc.pages.len() - 1),
        fullscreen,
    });
    if !fullscreen {
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
    }
    ctx.request_repaint();
}

pub fn overlay(ui: &mut Ui, ed: &mut Editor, art: &mut ArtCache, now: f64) -> bool {
    let screen = ui.max_rect();
    if let Some(pick) = &mut ed.tools.picker {
        let cancel = ui.input(|i| i.key_pressed(Key::Escape) || i.pointer.secondary_clicked());
        let image = pick.capture.lock().unwrap().clone();
        if cancel || image.is_none() && now - pick.start > 3. {
            if !cancel {
                ed.toast = Some("Capture indisponible. Réessaie la pipette.".into());
            }
            ed.tools.picker = None;
            ui.ctx().request_repaint();
            return true;
        }
        let Some(img) = image else {
            ui.ctx().request_repaint();
            return false;
        };
        let tex = pick.texture.get_or_insert_with(|| {
            ui.ctx()
                .load_texture("pipette", img.clone(), egui::TextureOptions::NEAREST)
        });
        let painter = ui.painter();
        painter.image(
            tex.id(),
            screen,
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            Color32::WHITE,
        );
        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        if let Some(pos) = ui
            .input(|i| i.pointer.hover_pos())
            .filter(|p| screen.contains(*p))
        {
            let rel = (pos - screen.min) / screen.size();
            let x = ((rel.x * img.width() as f32) as usize).min(img.width() - 1);
            let y = ((rel.y * img.height() as f32) as usize).min(img.height() - 1);
            let color = img.pixels()[y * img.width() + x];
            let c = Rgba::from_egui(color);
            let at = screen.shrink2(vec2(94., 23.)).clamp(pos + vec2(110., 33.));
            let r = Rect::from_center_size(at, vec2(186., 38.));
            painter.rect_filled(r, 10., theme::INK);
            painter.circle(
                r.left_center() + vec2(20., 0.),
                10.,
                color,
                Stroke::new(1., Color32::WHITE),
            );
            painter.text(
                r.left_center() + vec2(37., 0.),
                Align2::LEFT_CENTER,
                format!("{}  ·  Échap", c.to_hex()),
                theme::semibold(12.),
                Color32::WHITE,
            );
            if ui.input(|i| i.pointer.primary_clicked()) {
                ed.tools.picker = None;
                apply_color(ed, c, now);
                ui.ctx().request_repaint();
            }
        }
        return true;
    }
    let Some(slides) = &mut ed.tools.slides else {
        return false;
    };
    let count = ed.doc.pages.len();
    let mut quit = ui.input(|i| i.key_pressed(Key::Escape) || i.key_pressed(Key::F5));
    let mut prev = ui.input(|i| {
        i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::PageUp) || i.key_pressed(Key::ArrowUp)
    });
    let mut next = ui.input(|i| {
        i.key_pressed(Key::ArrowRight)
            || i.key_pressed(Key::PageDown)
            || i.key_pressed(Key::Space)
            || i.key_pressed(Key::ArrowDown)
    });
    if ui.input(|i| i.key_pressed(Key::Home)) {
        slides.index = 0;
    }
    if ui.input(|i| i.key_pressed(Key::End)) {
        slides.index = count - 1;
    }
    ui.painter()
        .rect_filled(screen, 0., Color32::from_rgb(24, 23, 29));
    let mut page = screen.shrink(12.);
    page.max.y -= 50.;
    let click = ui.interact(page, ui.scope_id().with("slide"), Sense::click());
    if click.clicked() {
        if click
            .interact_pointer_pos()
            .is_some_and(|p| p.x < page.left() + 0.25 * page.width())
        {
            prev = true;
        } else {
            next = true;
        }
    }
    let controls = Rect::from_center_size(screen.center_bottom() - vec2(0., 30.), vec2(318., 42.));
    ui.painter().rect_filled(controls, 18., theme::SURFACE);
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(controls.shrink2(vec2(8., 4.)))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
        |ui| {
            prev |= ui
                .add_enabled_ui(slides.index > 0, |ui| {
                    widgets::icon_btn(ui, ph::CARET_LEFT, "Précédente", false)
                })
                .inner
                .clicked();
            ui.add_sized(
                [70., 30.],
                egui::Label::new(
                    RichText::new(format!("{} / {count}", slides.index + 1))
                        .font(theme::semibold(14.)),
                ),
            );
            next |= ui
                .add_enabled_ui(slides.index + 1 < count, |ui| {
                    widgets::icon_btn(ui, ph::CARET_RIGHT, "Suivante", false)
                })
                .inner
                .clicked();
            ui.separator();
            quit |= widgets::ghost(ui, ph::X, "Quitter  ·  Échap").clicked();
        },
    );
    if prev {
        slides.index = slides.index.saturating_sub(1);
    }
    if next {
        slides.index = (slides.index + 1).min(count - 1);
    }
    super::side::paint_page(ui.painter(), art, &ed.doc, slides.index, page);
    if quit {
        if !slides.fullscreen {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        }
        ed.tools.slides = None;
        ui.ctx().request_repaint();
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers};
    #[test]
    fn slides_follow_keyboard_without_editing_pages() {
        let t = crate::templates::TEMPLATES
            .iter()
            .find(|t| t.id == "expose-1789")
            .unwrap();
        let mut ed = Editor::new((t.build)(), None);
        let ctx = egui::Context::default();
        crate::fonts::FontBook::install(&ctx);
        theme::apply(&ctx);
        let mut art = ArtCache::default();
        let mut frame = |ed: &mut Editor, key: Option<Key>| {
            let events = key
                .into_iter()
                .flat_map(|key| {
                    [true, false].map(|pressed| Event::Key {
                        key,
                        pressed,
                        physical_key: None,
                        repeat: false,
                        modifiers: Modifiers::NONE,
                    })
                })
                .collect();
            let mut out = ctx.run_ui(
                egui::RawInput {
                    events,
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 720.))),
                    ..Default::default()
                },
                |ui| {
                    if key.is_none() {
                        present(ed, ui.ctx(), 0.);
                    }
                    overlay(ui, ed, &mut art, 0.);
                },
            );
            out.textures_delta.clear();
        };
        frame(&mut ed, None);
        assert_eq!(ed.tools.slides.as_ref().unwrap().index, 0);
        frame(&mut ed, Some(Key::ArrowRight));
        assert_eq!(ed.tools.slides.as_ref().unwrap().index, 1);
        frame(&mut ed, Some(Key::End));
        assert_eq!(ed.tools.slides.as_ref().unwrap().index, 2);
        frame(&mut ed, Some(Key::Escape));
        assert!(ed.tools.slides.is_none());
        assert!(!ed.dirty);
        assert_eq!(ed.page, 0);
    }

    #[test]
    fn spacing_color_and_style_keep_text_and_undo() {
        let mut doc = Document::new("Style", 600., 600.);
        for (x, w) in [(20., 70.), (140., 100.), (350., 50.)] {
            doc.pages[0].elements.push(Element::new(
                x,
                10.,
                w,
                60.,
                Kind::Text(TextProps::new(
                    "Cible",
                    "Montserrat",
                    18.,
                    Rgba::hex(0x123456),
                )),
            ));
        }
        let ids: Vec<_> = doc.pages[0].elements.iter().map(|e| e.id).collect();
        let mut ed = Editor::new(doc, None);
        ed.sel = ids.clone();
        ed.distribute(true, 1.);
        assert_eq!(ed.doc.get(ids[1]).unwrap().x, 170.);
        ed.sel = vec![ids[0]];
        let c = Rgba::hex(0xff4422);
        apply_color(&mut ed, c, 2.);
        ed.copy_style();
        ed.sel = vec![ids[1]];
        ed.paste_style(3.);
        assert!(
            matches!(&ed.doc.get(ids[1]).unwrap().kind,Kind::Text(p) if p.color==c && p.text=="Cible")
        );
        ed.undo(4.);
        assert!(matches!(&ed.doc.get(ids[1]).unwrap().kind,Kind::Text(p) if p.color!=c));
    }
}

#[test]
fn pipette_uses_physical_pixels_and_ignores_locked_targets() {
    use egui::{Event, Modifiers, PointerButton};
    let ctx = egui::Context::default();
    crate::fonts::FontBook::install(&ctx);
    theme::apply(&ctx);
    let mut d = Document::new("Couleurs", 500., 500.);
    for locked in [false, true] {
        let mut e = Element::new(
            5.,
            5.,
            100.,
            50.,
            Kind::Math(MathProps {
                src: "x^2".into(),
                size: 16.,
                color: Rgba::hex(0x222222),
            }),
        );
        e.locked = locked;
        d.pages[0].elements.push(e);
    }
    let mut ed = Editor::new(d, None);
    ed.sel = ed.doc.pages[0].elements.iter().map(|e| e.id).collect();
    let chosen = Color32::from_rgb(131, 7, 223);
    let mut pixels = egui::ColorImage::filled([1600, 1000], Color32::WHITE);
    pixels[(600, 450)] = chosen;
    ed.tools.picker = Some(Picker {
        capture: Arc::new(Mutex::new(Some(Arc::new(pixels)))),
        texture: None,
        start: 0.,
    });
    let pos = pos2(300., 225.);
    let mut art = ArtCache::default();
    for pressed in [true, false] {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800., 500.))),
                events: vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
                ..Default::default()
            },
            |ui| {
                overlay(ui, &mut ed, &mut art, 0.);
            },
        );
        out.textures_delta.clear();
    }
    assert!(ed.tools.picker.is_none());
    assert!(
        matches!(&ed.doc.pages[0].elements[0].kind,Kind::Math(m) if m.color==Rgba::from_egui(chosen))
    );
    assert!(
        matches!(&ed.doc.pages[0].elements[1].kind,Kind::Math(m) if m.color==Rgba::hex(0x222222))
    );
}
