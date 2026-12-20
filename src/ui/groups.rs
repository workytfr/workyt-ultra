//! Modification d'un bloc groupé, en conservant les identifiants et le texte des éléments existants.
use super::widgets;
use crate::{editor::Editor, flow::measure, model::*};
use egui::{pos2, vec2, Painter, Rect, Ui};
use egui_phosphor::regular as ph;

#[derive(Clone, Copy)]
enum Block {
    Table(usize, usize),
    Mind(u64, usize),
}

#[derive(Clone, Copy)]
enum Change {
    Row,
    Column,
    Bubble,
    RemoveRow,
    RemoveColumn,
    RemoveBubble,
    Arrange,
}

fn detect(els: &[&Element]) -> Option<Block> {
    if els.is_empty() || els.iter().any(|e| e.rotation != 0. || e.flow) {
        return None;
    }
    if els
        .iter()
        .all(|e| e.table_row.is_some() && matches!(e.kind, Kind::Text(_)))
    {
        let rows = els.iter().map(|e| e.table_row.unwrap() as usize).max()? + 1;
        let cols = els.len() / rows;
        if cols > 0
            && (0..rows)
                .all(|r| els.iter().filter(|e| e.table_row == Some(r as u8)).count() == cols)
        {
            return Some(Block::Table(rows, cols));
        }
        return None;
    }
    // Les cartes du modèle et de Composer ont un trait par branche, issu du centre.
    let lines = els.iter().filter(|e| e.is_line()).collect::<Vec<_>>();
    let origin = pos2(lines.first()?.x, lines.first()?.y);
    if lines.len() < 2 || lines.iter().any(|e| pos2(e.x, e.y).distance(origin) > 1.) {
        return None;
    }
    let mut root = None;
    let mut count = 0;
    for e in els {
        match &e.kind {
            Kind::Text(_) => {
                count += 1;
                if e.rect().expand(3.).contains(origin) {
                    root = Some(e.id);
                }
            }
            Kind::Line(_) => {}
            Kind::Shape(s) if s.shape == ShapeKind::Ellipse && e.rect().contains(origin) => {}
            _ => return None,
        }
    }
    if count != lines.len() + 1 {
        return None;
    }
    Some(Block::Mind(root?, lines.len()))
}

pub fn controls(ui: &mut Ui, ed: &mut Editor, now: f64) -> bool {
    let Some(group) = ed.first_selected().and_then(|e| e.group) else {
        return false;
    };
    let els: Vec<_> = ed.doc.pages[ed.page]
        .elements
        .iter()
        .filter(|e| e.group == Some(group))
        .collect();
    let Some(block) = detect(&els) else {
        return false;
    };
    if els.len() != ed.sel.len() || ed.flow_mode() {
        return false;
    }
    let mut change = None;
    ui.add_enabled_ui(!els.iter().any(|e| e.locked), |ui| {
        let mut button = |ui: &mut Ui, text: &str, cmd, enabled| {
            ui.add_enabled_ui(enabled, |ui| {
                if widgets::secondary(ui, ph::PLUS, text, None).clicked() {
                    change = Some(cmd);
                }
            });
        };
        match block {
            Block::Mind(_, n) => button(ui, "Bulle", Change::Bubble, n < 16),
            Block::Table(rows, cols) => {
                button(ui, "Ligne", Change::Row, rows < super::composer::MAX_ROWS);
                button(
                    ui,
                    "Colonne",
                    Change::Column,
                    cols < super::composer::MAX_COLS,
                );
            }
        }
        ui.menu_button("Modifier", |ui| {
            let mut action = |name: &str, cmd, enabled| {
                if ui.add_enabled(enabled, egui::Button::new(name)).clicked() {
                    change = Some(cmd);
                    ui.close();
                }
            };
            match block {
                Block::Mind(_, n) => {
                    action("Réorganiser les bulles", Change::Arrange, true);
                    action("Retirer la dernière bulle", Change::RemoveBubble, n > 2);
                }
                Block::Table(r, c) => {
                    action("Égaliser les colonnes", Change::Arrange, true);
                    action("Retirer la dernière ligne", Change::RemoveRow, r > 2);
                    action("Retirer la dernière colonne", Change::RemoveColumn, c > 2);
                }
            }
        });
    });
    if let Some(change) = change {
        apply(ed, ui.painter(), group, block, change, now);
    }
    true
}

fn bounds(els: &[Element]) -> Rect {
    els.iter().map(Element::bounds).reduce(Rect::union).unwrap()
}

fn apply(ed: &mut Editor, p: &Painter, group: u64, block: Block, change: Change, now: f64) {
    let page = &ed.doc.pages[ed.page];
    let mut els: Vec<_> = page
        .elements
        .iter()
        .filter(|e| e.group == Some(group))
        .cloned()
        .collect();
    let old = bounds(&els);
    match block {
        Block::Table(rows, cols) => table(&mut els, p, old, rows, cols, change),
        Block::Mind(root, _) => mind(&mut els, p, old, root, change),
    }
    let new = bounds(&els);
    // Une extension ne doit pas recouvrir un autre bloc ni sortir de la feuille.
    let limit = ed.doc.height - 4. - new.height();
    let top = if limit >= 4. {
        let obstacles: Vec<_> = page
            .elements
            .iter()
            .filter(|e| e.group != Some(group))
            .map(Element::bounds)
            .filter(|b| !old.intersects(*b) && b.left() < new.right() && b.right() > new.left())
            .collect();
        std::iter::once(new.top().clamp(4., limit))
            .chain(
                obstacles
                    .iter()
                    .flat_map(|b| [b.bottom() + 8., b.top() - new.height() - 8.]),
            )
            .filter(|&y| {
                y >= 4.
                    && y <= limit
                    && !obstacles
                        .iter()
                        .any(|b| b.bottom() >= y && b.top() <= y + new.height())
            })
            .min_by(|a, b| (a - new.top()).abs().total_cmp(&(b - new.top()).abs()))
    } else {
        None
    };
    let Some(top) = top else {
        ed.toast = Some("Pas assez de place sur cette page. Réduis ou déplace le groupe.".into());
        return;
    };
    for e in &mut els {
        e.y += top - new.top();
    }
    ed.checkpoint();
    let page = &mut ed.doc.pages[ed.page];
    let at = page
        .elements
        .iter()
        .position(|e| e.group == Some(group))
        .unwrap();
    page.elements.retain(|e| e.group != Some(group));
    ed.sel = els.iter().map(|e| e.id).collect();
    page.elements.splice(at..at, els);
    ed.touched(now);
}

fn table(
    els: &mut Vec<Element>,
    painter: &Painter,
    old: Rect,
    rows: usize,
    cols: usize,
    change: Change,
) {
    els.sort_by(|a, b| {
        a.table_row
            .cmp(&b.table_row)
            .then_with(|| a.x.total_cmp(&b.x))
    });
    let nr = match change {
        Change::Row => rows + 1,
        Change::RemoveRow => rows - 1,
        _ => rows,
    };
    let nc = match change {
        Change::Column => cols + 1,
        Change::RemoveColumn => cols - 1,
        _ => cols,
    };
    let gap = match &els[0].kind {
        Kind::Text(t) => 2. * t.decor_scale,
        _ => 2.,
    };
    let width = ((old.width() + gap) / nc as f32 - gap).max(1.);
    let mut out = Vec::new();
    let mut y = old.top();
    for r in 0..nr {
        let mut h = 0.0_f32;
        for c in 0..nc {
            let mut e = els[r.min(rows - 1) * cols + c.min(cols - 1)].clone();
            if r >= rows || c >= cols {
                e.id = new_id();
                if let Kind::Text(t) = &mut e.kind {
                    t.text.clear();
                    if r >= rows && rows >= 3 {
                        if let Kind::Text(prev) = &els[(rows - 2) * cols + c].kind {
                            t.fill = prev.fill;
                        }
                    }
                    if r >= rows && rows == 2 {
                        t.fill = Some(Rgba::hex(0xf3f5f9));
                    }
                }
            }
            if cols != nc && r > 0 && els[r.min(rows - 1) * cols + cols - 1].quiz {
                e.quiz = c + 1 == nc || (c < cols - 1 && e.quiz);
            }
            e.table_row = Some(r as u8);
            e.x = old.left() + (width + gap) * c as f32;
            e.y = y;
            e.w = width;
            h = h.max(measure(painter, &e));
            out.push(e);
        }
        for cell in &mut out[r * nc..] {
            cell.h = h;
        }
        y += h + gap;
    }
    *els = out;
}

fn mind(els: &mut Vec<Element>, painter: &Painter, old: Rect, root: u64, change: Change) {
    let mut lines = Vec::new();
    let mut center = Vec::new();
    let mut nodes = Vec::new();
    for e in els.drain(..) {
        if e.is_line() {
            lines.push(e);
        } else if e.id == root || matches!(e.kind, Kind::Shape(_)) {
            center.push(e);
        } else {
            nodes.push(e);
        }
    }
    match change {
        Change::Bubble => {
            let mut node = nodes.last().unwrap().clone();
            node.id = new_id();
            if let Kind::Text(t) = &mut node.kind {
                t.text = "Nouvelle idée".into();
                if t.label.is_some() {
                    t.label = Some("Idée".into());
                }
            }
            let mut line = lines.last().unwrap().clone();
            line.id = new_id();
            lines.push(line);
            nodes.push(node);
        }
        Change::RemoveBubble => {
            nodes.pop();
            lines.pop();
        }
        _ => {}
    }
    // Conserver le côté de chaque idée existante et ajouter la nouvelle du côté le moins fourni.
    let mut sides: Vec<_> = nodes
        .iter()
        .map(|e| usize::from(e.center().x >= old.center().x))
        .collect();
    if matches!(change, Change::Bubble) {
        let previous = &sides[..sides.len() - 1];
        let left = previous.iter().filter(|&&s| s == 0).count();
        *sides.last_mut().unwrap() = usize::from(left * 2 > previous.len());
    }
    let gap = nodes
        .iter()
        .find_map(|e| match &e.kind {
            Kind::Text(t) => Some(16. * t.decor_scale),
            _ => None,
        })
        .unwrap_or(16.);
    let mut height = [0_f32; 2];
    for (i, e) in nodes.iter_mut().enumerate() {
        e.h = measure(painter, e);
        height[sides[i]] += e.h + gap;
    }
    let c = pos2(
        old.center().x,
        old.top() + (height[0].max(height[1]) - gap).max(bounds(&center).height()) / 2.,
    );
    let mut y = height.map(|h| c.y - (h - gap) / 2.);
    for (i, (node, line)) in nodes.iter_mut().zip(&mut lines).enumerate() {
        let side = sides[i];
        node.x = if side == 0 {
            old.left()
        } else {
            old.right() - node.w
        };
        node.y = y[side];
        y[side] += node.h + gap;
        let delta = node.center() - c;
        (line.x, line.y, line.w, line.h) = (c.x, c.y, delta.x, delta.y);
    }
    for e in &mut center {
        let origin = c - vec2(e.w, e.h) * 0.5;
        (e.x, e.y) = (origin.x, origin.y);
    }
    els.extend(lines);
    els.extend(nodes);
    els.extend(center);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::composer::{Block as Kit, PALETTES};

    fn painter() -> Painter {
        let ctx = egui::Context::default();
        let _fonts = crate::fonts::FontBook::install(&ctx);
        ctx.run_ui(Default::default(), |_| {})
            .textures_delta
            .clear();
        Painter::new(ctx, egui::LayerId::background(), Rect::EVERYTHING)
    }

    fn change(ed: &mut Editor, cmd: Change) {
        let group = ed.first_selected().unwrap().group.unwrap();
        let kind = detect(&ed.selected()).expect("groupe reconnu");
        apply(ed, &painter(), group, kind, cmd, 1.);
    }

    #[test]
    fn extend_table_preserves_cell_ids_text_and_review_column() {
        let mut ed = Editor::new(Document::new("", 794., 1123.), None);
        ed.add_composition(
            PALETTES[0]
                .1
                .table(&[vec!["Nom", "Ville"], vec!["A", "Rome"]], 2, true),
            None,
            0.,
        );
        let initial = ed.doc.to_json();
        let id = ed.sel[3];
        change(&mut ed, Change::Column);
        change(&mut ed, Change::Row);
        assert_eq!(ed.sel.len(), 9);
        let doc = Document::from_json(&ed.doc.to_json()).unwrap();
        assert!(matches!(&doc.get(id).unwrap().kind, Kind::Text(t) if t.text == "Rome"));
        for (i, e) in doc.pages[0].elements.iter().enumerate() {
            assert_eq!(e.quiz, i == 5 || i == 8);
            assert_eq!(e.table_row, Some((i / 3) as u8));
        }
        change(&mut ed, Change::RemoveRow);
        change(&mut ed, Change::RemoveColumn);
        assert!(ed.doc.get(id).unwrap().quiz);
        for _ in 0..4 {
            ed.undo(2.);
        }
        assert_eq!(initial, ed.doc.to_json());
    }

    #[test]
    fn map_bubbles_stay_linked_after_save_and_undo() {
        let mut ed = Editor::new(Document::new("", 794., 1123.), None);
        ed.add_composition(PALETTES[0].1.build(Kit::Mind, false), None, 0.);
        let initial = ed.doc.to_json();
        change(&mut ed, Change::Bubble);
        let saved = Document::from_json(&ed.doc.to_json()).unwrap();
        let els = &saved.pages[0].elements;
        assert_eq!(els.len(), 11);
        for (edge, node) in els[..5].iter().zip(&els[5..10]) {
            assert!(pos2(edge.x + edge.w, edge.y + edge.h).distance(node.center()) < 0.01);
        }
        assert!(matches!(detect(&ed.selected()), Some(Block::Mind(_, 5))));
        change(&mut ed, Change::RemoveBubble);
        assert_eq!(ed.sel.len(), 9);
        ed.undo(2.);
        ed.undo(3.);
        assert_eq!(initial, ed.doc.to_json());
    }

    #[test]
    fn water_template_supports_adding_bubbles() {
        let doc = (crate::templates::TEMPLATES
            .iter()
            .find(|t| t.id == "carte")
            .unwrap()
            .build)();
        let mut ed = Editor::new(doc, None);
        ed.sel = ed.doc.pages[0]
            .elements
            .iter()
            .filter(|e| e.group.is_some())
            .map(|e| e.id)
            .collect();
        change(&mut ed, Change::Bubble);
        assert!(
            matches!(detect(&ed.selected()), Some(Block::Mind(_, 7))),
            "{:?}",
            ed.toast
        );
    }
}
