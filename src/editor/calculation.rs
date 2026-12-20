use super::*;
use crate::plot::calculation::{text_hint, Hint};

fn current(buf: &str, cursor: egui::text::CCursorRange) -> Option<(usize, usize, Hint)> {
    if !cursor.is_empty() {
        return None;
    }
    let end = buf
        .char_indices()
        .nth(cursor.primary.index.0)
        .map_or(buf.len(), |(b, _)| b);
    if !buf[end..].is_empty() && !buf[end..].starts_with('\n') {
        return None;
    }
    let start = buf[..end].rfind('\n').map_or(0, |i| i + 1);
    Some((start, end, text_hint(&buf[start..end])?))
}

// Tab est réservé uniquement quand une suite est effectivement proposée.
pub(super) fn accept(ui: &Ui, tid: Id, buf: &mut String) -> (bool, bool) {
    let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), tid) else {
        return (false, false);
    };
    let Some(range) = state.cursor.char_range() else {
        return (false, false);
    };
    let Some((
        start,
        end,
        Hint::Complete {
            suffix,
            approximate,
        },
    )) = current(buf, range)
    else {
        return (false, false);
    };
    if !ui.memory(|m| m.has_focus(tid))
        || !ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Tab))
    {
        return (true, false);
    }
    buf.insert_str(end, &suffix);
    if approximate {
        if let Some(i) = buf[start..end].find('=') {
            buf.replace_range(start + i..start + i + 1, "≈");
        }
    }
    let caret = egui::text::CCursor::new(range.primary.index.0 + suffix.chars().count());
    state
        .cursor
        .set_char_range(Some(egui::text::CCursorRange::one(caret)));
    state.store(ui.ctx(), tid);
    (false, true)
}

pub(super) fn draw(
    ui: &mut Ui,
    tid: Id,
    buf: &str,
    cursor: egui::text::CCursorRange,
    galley: &egui::Galley,
    pos: Pos2,
) {
    let Some((start, end, advice)) = current(buf, cursor) else {
        return;
    };
    let line = &buf[start..end];
    let ignore_id = tid.with(("ignore-calculation", start, line));
    if ui.data(|d| d.get_temp::<bool>(ignore_id).unwrap_or_default()) {
        return;
    }
    let caret = galley
        .pos_from_cursor(cursor.primary)
        .translate(pos.to_vec2());
    let p = ui.painter();
    let violet = Color32::from_rgb(117, 58, 180);
    let (label, ink, fill, wrong) = match advice {
        Hint::Complete {
            suffix,
            approximate,
        } => {
            let prefix = if approximate { "≈ " } else { "" };
            (
                format!("{prefix}{suffix}    Tab"),
                theme::INK2,
                theme::PAPER2,
                false,
            )
        }
        Hint::Incorrect { expected } => {
            let count = line.split_once('=').unwrap().1.trim_start().chars().count();
            let from = egui::text::CCursor::new(cursor.primary.index.0.saturating_sub(count));
            let left = galley.pos_from_cursor(from).translate(pos.to_vec2());
            if (left.top() - caret.top()).abs() < 1. {
                let highlight = left.union(caret);
                p.rect_filled(
                    highlight,
                    3.,
                    Color32::from_rgba_unmultiplied(188, 137, 255, 65),
                );
                p.hline(
                    highlight.x_range(),
                    highlight.bottom(),
                    Stroke::new(1.6, violet),
                );
            }
            (
                format!("Attendu  {expected}   ·   Ignorer"),
                violet,
                Color32::from_rgb(242, 231, 255),
                true,
            )
        }
    };
    let g = p.layout_no_wrap(label, theme::semibold(12.), ink);
    let size = g.size() + vec2(16., 8.);
    let mut at = caret.right_center() + vec2(6., -size.y / 2.);
    if at.x + size.x > ui.clip_rect().right() {
        at = pos2(ui.clip_rect().right() - size.x - 3., caret.bottom() + 3.);
    }
    let r = Rect::from_min_size(at, size);
    p.rect_filled(r, 7., fill);
    p.galley(r.min + vec2(8., 4.), g, ink);
    if wrong
        && ui
            .interact(r, ignore_id, Sense::click())
            .on_hover_text("Ignorer cet avertissement")
            .clicked()
    {
        ui.data_mut(|d| d.insert_temp(ignore_id, true));
        ui.memory_mut(|m| m.request_focus(tid));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, PointerButton};
    #[test]
    fn page_footer_inserts_after_target_and_opens_its_style() {
        let ctx = egui::Context::default();
        crate::fonts::FontBook::install(&ctx);
        theme::apply(&ctx);
        let mut ed = Editor::new(Document::new("Essai", 320., 360.), None);
        ed.doc.pages[0].paper = Paper::Dots;
        ed.add_page(0.);
        ed.doc.pages[1].paper = Paper::Grid;
        let last = ed.doc.pages[1].id;
        let mut art = ArtCache::default();
        let mut frame = |ed: &mut Editor, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1024., 700.))),
                    events,
                    ..Default::default()
                },
                |ui| ed.canvas(ui, &mut art),
            );
            output.textures_delta.clear();
        };
        let mut click = |ed: &mut Editor, dx| {
            ed.scroll_to_page(0);
            frame(ed, vec![]);
            frame(ed, vec![]);
            let pos = ed.page_rect(0).center_bottom() + vec2(dx, 21.);
            let mouse = |pressed| Event::PointerButton {
                pos,
                pressed,
                button: PointerButton::Primary,
                modifiers: Modifiers::NONE,
            };
            frame(ed, vec![Event::PointerMoved(pos), mouse(true)]);
            frame(ed, vec![mouse(false)]);
        };
        click(&mut ed, -19.);
        assert_eq!(ed.doc.pages.len(), 3);
        assert_eq!(ed.doc.pages[1].paper, Paper::Dots);
        assert_eq!(ed.doc.pages[2].id, last);
        click(&mut ed, 19.);
        assert_eq!(ed.page, 0);
        assert!(ed.open_page_style);
    }
}

#[cfg(test)]
mod keyboard_tests {
    use super::*;
    use egui::Event;

    fn tab() -> Event {
        Event::Key {
            key: Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    #[test]
    fn tab_completes_only_current_line_and_can_be_undone() {
        let ctx = egui::Context::default();
        crate::fonts::FontBook::install(&ctx);
        theme::apply(&ctx);
        let mut ed = Editor::new(Document::new("Essai", 600., 600.), None);
        let original = "Un énoncé\n12 × 12 = 1\nSuite";
        let element = Element::new(
            20.,
            20.,
            450.,
            150.,
            Kind::Text(TextProps::new(
                original,
                "Montserrat",
                18.,
                Rgba::hex(0x123456),
            )),
        );
        let id = element.id;
        ed.doc.pages[0].elements.push(element);
        ed.start_editing(id);
        ed.pending_caret = Some(Caret::Index("Un énoncé\n12 × 12 = 1".chars().count()));
        let mut art = ArtCache::default();
        let mut frame = |ed: &mut Editor, events| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1024., 700.))),
                    events,
                    ..Default::default()
                },
                |ui| ed.canvas(ui, &mut art),
            );
            output.textures_delta.clear();
        };
        frame(&mut ed, vec![]);
        frame(&mut ed, vec![]);
        frame(&mut ed, vec![tab()]);
        let text = |ed: &Editor| match &ed.doc.get(id).unwrap().kind {
            Kind::Text(t) => t.text.clone(),
            _ => unreachable!(),
        };
        assert_eq!(text(&ed), "Un énoncé\n12 × 12 = 144\nSuite");
        ed.finish_editing(1.);
        ed.undo(2.);
        assert_eq!(text(&ed), original);
    }

    #[test]
    fn selects_math_among_text() {
        let line = "Voici $x+1$ et $x^2$.";
        assert_eq!(
            crate::ui::graph::formula_at(line, line.find('^').unwrap()).as_deref(),
            Some("x^2")
        );
        assert_eq!(crate::ui::graph::formula_at(line, 0), None);
        assert_eq!(
            crate::ui::graph::formula_at("y=3x-6", 2).as_deref(),
            Some("y=3x-6")
        );
    }
}
