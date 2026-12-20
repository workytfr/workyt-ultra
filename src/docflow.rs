//! Mode Document, façon traitement de texte. Les éléments « au fil du texte » (paragraphes,
//! titres, encadrés, formules, images) se suivent dans l'ordre et se répartissent seuls sur
//! les pages ; les autres (stickers, formes, flèches) flottent là où on les a posés.
//!
//! Le moteur est le même que celui du mode Libre : un paragraphe est un élément texte dont
//! `docflow` décide la place. On passe d'un mode à l'autre sans rien perdre, et l'export
//! (PDF, PNG) ne voit que des pages ordinaires.

use crate::editor::{Caret, Editor};
use crate::flow;
use crate::model::*;
use crate::ui::presets;
use std::hash::{Hash, Hasher};

const INK: Rgba = Rgba::hex(0x1A1512);
pub const BREAK: &str = "saut";
/// Écart entre deux blocs de texte côte à côte (px de page).
pub const ECART: f32 = 20.0;

/// Largeur de la colonne de texte d'un document.
pub fn colonne(doc: &Document) -> (f32, f32) {
    let m = doc.margin.clamp(24.0, doc.width * 0.3);
    (m, doc.width - 2.0 * m)
}

/// Largeur d'un bloc quand `n` blocs se partagent la colonne.
pub fn part(col: f32, n: usize) -> f32 {
    (col - ECART * (n as f32 - 1.0)) / n as f32
}

/// Styles de paragraphe proposés dans la galerie, dans l'ordre.
pub const STYLES: &[(&str, &str)] = &[
    ("normal", "Normal"),
    ("titre", "Titre"),
    ("titre1", "Titre 1"),
    ("titre2", "Titre 2"),
    ("liste", "Liste à puces"),
    ("citation", "Citation"),
];

pub fn style_label(key: &str) -> String {
    if let Some(b) = key.strip_prefix("box:") {
        return b.to_string();
    }
    if key == "encadre" {
        return "Encadré".into();
    }
    STYLES
        .iter()
        .find(|s| s.0 == key)
        .map(|s| s.1.to_string())
        .unwrap_or_else(|| "Normal".into())
}

fn is_heading(key: &str) -> bool {
    key.starts_with("titre")
}

fn strip_bullets(s: &str) -> String {
    s.lines()
        .map(|l| l.strip_prefix("- ").unwrap_or(l))
        .collect::<Vec<_>>()
        .join("\n")
}

fn add_bullets(s: &str) -> String {
    let lines: Vec<&str> = s.lines().collect();
    if lines.is_empty() {
        return "- ".into();
    }
    lines
        .iter()
        .map(|l| {
            if l.starts_with("- ") {
                l.to_string()
            } else {
                format!("- {l}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Donne au texte l'apparence d'un style ; le contenu est gardé (puces ajoutées ou ôtées).
pub fn apply_style(e: &mut Element, key: &str) {
    let Kind::Text(t) = &mut e.kind else { return };
    let was_list = e.para.as_deref() == Some("liste");
    let text = if key == "liste" {
        add_bullets(&t.text)
    } else if was_list {
        strip_bullets(&t.text)
    } else {
        t.text.clone()
    };
    let mut n = TextProps::new(&text, "Montserrat", 15.0, INK);
    n.line_height = 1.6;
    n.align = if is_heading(key) || key == "normal" {
        t.align
    } else {
        Align::Left
    };
    n.mark = t.mark;
    e.quiz = false;
    match key {
        "titre" => {
            n.font = "Funnel Display".into();
            n.size = 36.0;
            n.line_height = 1.1;
        }
        "titre1" => {
            n.font = "Funnel Display".into();
            n.size = 26.0;
            n.line_height = 1.2;
        }
        "titre2" => {
            n.size = 18.0;
            n.bold = true;
            n.line_height = 1.35;
            n.color = Rgba::hex(0xC24A0A);
        }
        "citation" => {
            n.italic = true;
            n.color = Rgba::hex(0x6B625A);
            n.fill = Some(Rgba::hex(0xF5EFE3));
            n.accent = Some(Rgba::hex(0xFF6A1A));
            n.padding = 14.0;
            n.radius = 10.0;
        }
        k if k.starts_with("box:") => {
            let label = &k[4..];
            if let Some(p) = presets::BOXES.iter().find(|b| b.label == label) {
                let mut b = presets::boxed(p);
                if let Kind::Text(bt) = &mut b.kind {
                    bt.text = text.clone();
                    n = bt.clone();
                }
                e.quiz = b.quiz;
            }
        }
        _ => {}
    }
    *t = n;
    e.para = Some(key.to_string());
}

pub fn paragraph(key: &str, text: &str) -> Element {
    let mut e = presets::text_with(text);
    e.flow = true;
    apply_style(&mut e, key);
    e
}

pub fn page_break() -> Element {
    let mut e = presets::text_with("");
    e.flow = true;
    e.locked = true;
    e.para = Some(BREAK.into());
    e
}

/// Espace avant / après, en px de page.
fn spacing(e: &Element) -> (f32, f32) {
    match (e.para.as_deref(), &e.kind) {
        (Some("titre"), _) => (0.0, 14.0),
        (Some("titre1"), _) => (22.0, 8.0),
        (Some("titre2"), _) => (14.0, 6.0),
        (Some("citation"), _) => (6.0, 16.0),
        (Some(k), _) if k.starts_with("box:") => (8.0, 16.0),
        (_, Kind::Text(_)) => (0.0, 10.0),
        _ => (8.0, 14.0),
    }
}

/// Le paragraphe « normal » qui termine toujours un document : on peut toujours écrire après
/// un encadré ou une formule.
fn ends_with_paragraph(doc: &Document) -> bool {
    let last = doc
        .pages
        .iter()
        .flat_map(|p| p.elements.iter())
        .filter(|e| e.flow)
        .last();
    matches!(last, Some(e) if matches!(e.kind, Kind::Text(_)) && matches!(e.para.as_deref(), None | Some("normal") | Some("liste")))
}

/// Empreinte de tout ce qui change la mise en page.
fn signature(doc: &Document) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (
        doc.width.to_bits(),
        doc.height.to_bits(),
        doc.margin.to_bits(),
        doc.pages.len(),
    )
        .hash(&mut h);
    for p in &doc.pages {
        p.elements.len().hash(&mut h);
        for e in p.elements.iter().filter(|e| e.flow || e.group.is_some()) {
            (
                e.id,
                &e.para,
                e.w.to_bits(),
                e.h.to_bits(),
                e.x.to_bits(),
                e.y.to_bits(),
                e.largeur.map(f32::to_bits),
            )
                .hash(&mut h);
            match &e.kind {
                Kind::Text(t) => (
                    &t.text,
                    &t.font,
                    t.size.to_bits(),
                    t.bold,
                    t.line_height.to_bits(),
                    t.padding.to_bits(),
                    t.letter_spacing.to_bits(),
                    t.decor_scale.to_bits(),
                    t.label.is_some(),
                )
                    .hash(&mut h),
                Kind::Math(m) => (&m.src, m.size.to_bits()).hash(&mut h),
                _ => {}
            }
        }
    }
    h.finish()
}

/// Remet le texte en place si quelque chose a changé. Ne coûte presque rien sinon.
pub fn reflow_if_needed(doc: &mut Document, painter: &egui::Painter, key: &mut u64) {
    if doc.layout != Layout::Flow {
        return;
    }
    let sig = signature(doc);
    if sig == *key {
        return;
    }
    reflow(doc, painter);
    *key = signature(doc);
}

pub fn reflow(doc: &mut Document, painter: &egui::Painter) {
    if !ends_with_paragraph(doc) {
        let last = doc.pages.len() - 1;
        doc.pages[last].elements.push(paragraph("normal", ""));
    }
    let m = doc.margin.clamp(24.0, doc.width * 0.3);
    let col = doc.width - 2.0 * m;
    let (top, bottom) = (m, doc.height - m);
    // Sort le fil du texte, page par page, dans l'ordre ; les objets flottants restent.
    let mut items: Vec<Element> = Vec::new();
    for p in &mut doc.pages {
        let (fl, rest): (Vec<Element>, Vec<Element>) = std::mem::take(&mut p.elements)
            .into_iter()
            .partition(|e| e.flow);
        items.extend(fl);
        p.elements = rest;
    }
    // Un bandeau posé en haut d'une page (titre de modèle, frise…) : le texte commence dessous.
    let band = |pi: usize| -> f32 {
        doc.pages
            .get(pi)
            .map(|p| {
                p.elements
                    .iter()
                    .filter(|e| {
                        !e.mask
                            && (e.group.is_some()
                                || (e.w > doc.width * 0.6
                                    && e.y < doc.height * 0.3
                                    && !e.is_line()))
                    })
                    .map(|e| e.bounds().bottom() + 18.0)
                    .fold(top, f32::max)
            })
            .unwrap_or(top)
    };
    let mut placed: Vec<Vec<Element>> = vec![Vec::new()];
    let mut page_top = band(0);
    let top = page_top;
    let mut y = top;
    let mut force_new = false;
    // Rangée de blocs étroits en cours : (haut, x du suivant).
    let mut rangee: Option<(f32, f32)> = None;
    let n = items.len();
    for i in 0..n {
        let mut e = items[i].clone();
        e.rotation = 0.0;
        let etroit = matches!(e.kind, Kind::Text(_))
            && e.largeur.is_some_and(|w| w < col - 1.0)
            && e.para.as_deref() != Some(BREAK);
        match &e.kind {
            Kind::Text(_) => {
                e.w = if etroit {
                    e.largeur.unwrap_or(col).clamp(60.0_f32.min(col), col)
                } else {
                    col
                };
                e.x = m;
                e.h = flow::measure(painter, &e);
            }
            _ => {
                if e.w > col {
                    let k = col / e.w;
                    e.w = col;
                    e.h *= k;
                }
                e.x = m + (col - e.w) * 0.5;
            }
        }
        let (mut before, after) = spacing(&e);
        // Bloc étroit qui tient à droite du précédent, sur la même page : même rangée.
        if let (true, Some((haut, x))) = (etroit && !force_new, rangee) {
            if x + e.w <= m + col + 0.5 && haut + e.h <= bottom {
                e.x = x;
                e.y = haut;
                y = y.max(e.y + e.h + after);
                rangee = Some((haut, x + e.w + ECART));
                placed.last_mut().unwrap().push(e);
                continue;
            }
        }
        rangee = None;
        if y <= page_top + 0.5 {
            before = 0.0;
        }
        // Un titre ne reste pas seul en bas de page : il part avec le début de la suite.
        let need = before
            + e.h
            + if e.para.as_deref().is_some_and(is_heading) && i + 1 < n {
                60.0
            } else {
                0.0
            };
        // Une page entièrement occupée par un schéma reste intacte.
        while force_new || (y + need > bottom && (y > page_top + 0.5 || page_top > m + 0.5)) {
            force_new = false;
            placed.push(Vec::new());
            page_top = band(placed.len() - 1);
            y = page_top;
            before = 0.0;
        }
        force_new = false;
        e.y = y + before;
        y = e.y + e.h + after;
        if e.para.as_deref() == Some(BREAK) {
            e.h = 1.0;
            force_new = true;
        }
        if etroit {
            rangee = Some((e.y, e.x + e.w + ECART));
        }
        placed.last_mut().unwrap().push(e);
    }
    // Autant de pages que nécessaire ; une page en trop n'est gardée que si quelque chose y flotte.
    while doc.pages.len() < placed.len() {
        let last = doc.pages.last().unwrap();
        doc.pages.push(Page::new(last.background, last.paper));
    }
    while doc.pages.len() > placed.len() && doc.pages.last().is_some_and(|p| p.elements.is_empty())
    {
        doc.pages.pop();
    }
    for (i, els) in placed.into_iter().enumerate() {
        // Le texte dessous, les objets flottants par-dessus.
        let rest = std::mem::take(&mut doc.pages[i].elements);
        doc.pages[i].elements = els;
        doc.pages[i].elements.extend(rest);
    }
}

/// Ordre de lecture du fil : (page, index) de chaque élément suivi.
pub fn order(doc: &Document) -> Vec<(usize, usize)> {
    let mut v = Vec::new();
    for (pi, p) in doc.pages.iter().enumerate() {
        for (ei, e) in p.elements.iter().enumerate() {
            if e.flow {
                v.push((pi, ei));
            }
        }
    }
    v
}

fn neighbour(doc: &Document, id: u64, step: isize) -> Option<u64> {
    let o = order(doc);
    let at = o
        .iter()
        .position(|&(p, e)| doc.pages[p].elements[e].id == id)? as isize;
    let j = at + step;
    if j < 0 || j as usize >= o.len() {
        return None;
    }
    let (p, e) = o[j as usize];
    Some(doc.pages[p].elements[e].id)
}

/// Prochain (ou précédent) paragraphe où l'on peut écrire.
fn neighbour_text(doc: &Document, id: u64, step: isize) -> Option<u64> {
    let mut cur = id;
    loop {
        cur = neighbour(doc, cur, step)?;
        if matches!(doc.get(cur), Some(e) if matches!(e.kind, Kind::Text(_)) && !e.locked) {
            return Some(cur);
        }
    }
}

/// Insère `e` juste après `after` dans le fil (même page : la remise en page s'occupe du reste).
pub fn insert_after(doc: &mut Document, after: u64, e: Element) {
    match doc.locate(after) {
        Some((p, i)) => doc.pages[p].elements.insert(i + 1, e),
        None => {
            let last = doc.pages.len() - 1;
            let at = doc.pages[last]
                .elements
                .iter()
                .rposition(|x| x.flow)
                .map(|i| i + 1)
                .unwrap_or(0);
            doc.pages[last].elements.insert(at, e);
        }
    }
}

fn byte_of(s: &str, ci: usize) -> usize {
    s.char_indices().nth(ci).map(|(b, _)| b).unwrap_or(s.len())
}

fn text_of(doc: &Document, id: u64) -> Option<String> {
    match doc.get(id) {
        Some(Element {
            kind: Kind::Text(t),
            ..
        }) => Some(t.text.clone()),
        _ => None,
    }
}

fn set_text(doc: &mut Document, id: u64, s: String) {
    if let Some(Element {
        kind: Kind::Text(t),
        ..
    }) = doc.get_mut(id)
    {
        t.text = s;
    }
}

fn jump(ed: &mut Editor, ctx: &egui::Context, id: u64, caret: Caret) {
    ed.start_editing(id);
    ed.pending_caret = Some(caret);
    ctx.memory_mut(|m| m.request_focus(egui::Id::new(("edit", id))));
}

/// Touches de traitement de texte pendant la saisie. Vrai si la touche a changé de paragraphe
/// (le champ de saisie de cette image est alors abandonné).
pub fn keys(ed: &mut Editor, ctx: &egui::Context, id: u64, now: f64) -> bool {
    let tid = egui::Id::new(("edit", id));
    let Some(state) = egui::TextEdit::load_state(ctx, tid) else {
        return false;
    };
    let Some(range) = state.cursor.char_range() else {
        return false;
    };
    let (a, b) = (
        range.primary.index.0.min(range.secondary.index.0),
        range.primary.index.0.max(range.secondary.index.0),
    );
    let collapsed = a == b;
    let Some(text) = text_of(&ed.doc, id) else {
        return false;
    };
    let para = ed
        .doc
        .get(id)
        .and_then(|e| e.para.clone())
        .unwrap_or_else(|| "normal".into());
    let n_chars = text.chars().count();
    let (enter, shift, back, del, up, down) = ctx.input(|i| {
        let plain = !i.modifiers.ctrl && !i.modifiers.alt && !i.modifiers.command;
        (
            plain && i.key_pressed(egui::Key::Enter),
            i.modifiers.shift,
            plain && !i.modifiers.shift && i.key_pressed(egui::Key::Backspace),
            plain && !i.modifiers.shift && i.key_pressed(egui::Key::Delete),
            plain && !i.modifiers.shift && i.key_pressed(egui::Key::ArrowUp),
            plain && !i.modifiers.shift && i.key_pressed(egui::Key::ArrowDown),
        )
    });
    let consume = |key: egui::Key| ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key));

    if enter && !shift {
        let bi = byte_of(&text, a);
        let boxed = para.starts_with("box:") || para == "citation";
        if para == "liste" {
            // Puce vide en fin de liste : on sort de la liste (comme dans un traitement de texte).
            let line_start = text[..bi].rfind('\n').map(|i| i + 1).unwrap_or(0);
            let line_end = text[bi..].find('\n').map(|i| bi + i).unwrap_or(text.len());
            if text[line_start..line_end].trim() == "-" && line_end == text.len() {
                consume(egui::Key::Enter);
                ed.finish_editing(now);
                ed.checkpoint();
                let kept = text[..line_start].trim_end_matches('\n').to_string();
                set_text(&mut ed.doc, id, kept);
                let p = paragraph("normal", "");
                let nid = p.id;
                insert_after(&mut ed.doc, id, p);
                ed.touched(now);
                jump(ed, ctx, nid, Caret::Index(0));
                return true;
            }
            consume(egui::Key::Enter);
            let s = format!("{}\n- {}", &text[..bi], &text[byte_of(&text, b)..]);
            set_text(&mut ed.doc, id, s);
            ed.touched(now);
            ed.pending_caret = Some(Caret::Index(a + 3));
            return false;
        }
        if boxed {
            // Dans un encadré, Entrée va à la ligne ; une ligne vide à la fin fait sortir.
            if !(collapsed && a == n_chars && text.ends_with('\n')) {
                return false;
            }
            consume(egui::Key::Enter);
            ed.finish_editing(now);
            ed.checkpoint();
            set_text(&mut ed.doc, id, text.trim_end_matches('\n').to_string());
            let p = paragraph("normal", "");
            let nid = p.id;
            insert_after(&mut ed.doc, id, p);
            ed.touched(now);
            jump(ed, ctx, nid, Caret::Index(0));
            return true;
        }
        consume(egui::Key::Enter);
        ed.finish_editing(now);
        ed.checkpoint();
        let after = text[byte_of(&text, b)..].to_string();
        set_text(&mut ed.doc, id, text[..bi].to_string());
        // Après un titre, on revient au texte normal.
        let next_style = if is_heading(&para) {
            "normal".to_string()
        } else {
            para.clone()
        };
        let mut p = ed
            .doc
            .get(id)
            .cloned()
            .unwrap_or_else(|| paragraph("normal", ""));
        p.id = new_id();
        if next_style != para {
            apply_style(&mut p, &next_style);
        }
        set_text_el(&mut p, after);
        let nid = p.id;
        insert_after(&mut ed.doc, id, p);
        ed.touched(now);
        jump(ed, ctx, nid, Caret::Index(0));
        return true;
    }

    if back && collapsed && a == 0 {
        let Some(prev) = neighbour(&ed.doc, id, -1) else {
            return false;
        };
        consume(egui::Key::Backspace);
        let prev_el = ed.doc.get(prev).cloned();
        ed.finish_editing(now);
        ed.checkpoint();
        match prev_el {
            Some(p) if p.para.as_deref() == Some(BREAK) => {
                if let Some((pi, ei)) = ed.doc.locate(prev) {
                    ed.doc.pages[pi].elements.remove(ei);
                }
                ed.touched(now);
                jump(ed, ctx, id, Caret::Index(0));
            }
            Some(Element {
                kind: Kind::Text(pt),
                ..
            }) => {
                let at = pt.text.chars().count();
                let cur = text_of(&ed.doc, id).unwrap_or_default();
                set_text(&mut ed.doc, prev, format!("{}{}", pt.text, cur));
                if let Some((pi, ei)) = ed.doc.locate(id) {
                    ed.doc.pages[pi].elements.remove(ei);
                }
                ed.touched(now);
                jump(ed, ctx, prev, Caret::Index(at));
            }
            Some(_) => {
                // Formule ou image juste avant : on la sélectionne (Suppr pour l'enlever).
                if text.is_empty() {
                    if let Some((pi, ei)) = ed.doc.locate(id) {
                        ed.doc.pages[pi].elements.remove(ei);
                    }
                }
                ed.sel = vec![prev];
                ctx.memory_mut(|m| m.stop_text_input());
                ed.touched(now);
            }
            None => {}
        }
        return true;
    }

    if del && collapsed && a == n_chars {
        let Some(next) = neighbour(&ed.doc, id, 1) else {
            return false;
        };
        let Some(nt) = text_of(&ed.doc, next) else {
            return false;
        };
        if ed.doc.get(next).is_some_and(|e| e.locked) {
            return false;
        }
        consume(egui::Key::Delete);
        ed.finish_editing(now);
        ed.checkpoint();
        set_text(&mut ed.doc, id, format!("{text}{nt}"));
        if let Some((pi, ei)) = ed.doc.locate(next) {
            ed.doc.pages[pi].elements.remove(ei);
        }
        ed.touched(now);
        jump(ed, ctx, id, Caret::Index(a));
        return true;
    }

    let (row, rows) = ed.edit_rows;
    if up && collapsed && row == 0 {
        if let Some(prev) = neighbour_text(&ed.doc, id, -1) {
            consume(egui::Key::ArrowUp);
            ed.finish_editing(now);
            let at = text_of(&ed.doc, prev)
                .map(|s| s.chars().count())
                .unwrap_or(0);
            jump(ed, ctx, prev, Caret::Index(at));
            return true;
        }
    }
    if down && collapsed && row + 1 >= rows {
        if let Some(next) = neighbour_text(&ed.doc, id, 1) {
            consume(egui::Key::ArrowDown);
            ed.finish_editing(now);
            jump(ed, ctx, next, Caret::Index(0));
            return true;
        }
    }
    false
}

/// Saut de page après le paragraphe en cours, puis un paragraphe vide où continuer.
pub fn insert_break(ed: &mut Editor, ctx: &egui::Context, now: f64) {
    let anchor = ed
        .editing
        .or_else(|| {
            ed.sel
                .iter()
                .copied()
                .find(|id| ed.doc.get(*id).is_some_and(|x| x.flow))
        })
        .unwrap_or(u64::MAX);
    ed.finish_editing(now);
    ed.checkpoint();
    let br = page_break();
    let bid = br.id;
    insert_after(&mut ed.doc, anchor, br);
    let p = paragraph("normal", "");
    let pid = p.id;
    insert_after(&mut ed.doc, bid, p);
    ed.touched(now);
    jump(ed, ctx, pid, Caret::Index(0));
}

fn set_text_el(e: &mut Element, s: String) {
    if let Kind::Text(t) = &mut e.kind {
        t.text = s;
    }
}

/// Clic dans une page en mode Document : le paragraphe le plus proche au-dessus du clic.
pub fn paragraph_near(doc: &Document, page: usize, p: egui::Pos2) -> Option<u64> {
    let els = &doc.pages.get(page)?.elements;
    let texts: Vec<&Element> = els
        .iter()
        .filter(|e| e.flow && matches!(e.kind, Kind::Text(_)) && !e.locked)
        .collect();
    texts
        .iter()
        .filter(|e| e.y <= p.y)
        .max_by(|a, b| a.y.total_cmp(&b.y))
        .or_else(|| texts.first())
        .map(|e| e.id)
}

/// Passe une fiche en mode Document : le texte, les formules et les images rejoignent le fil,
/// dans l'ordre de lecture ; le reste flotte.
pub fn to_flow(doc: &mut Document) {
    doc.layout = Layout::Flow;
    if doc.pages.iter().any(|p| p.elements.iter().any(|e| e.flow)) {
        return;
    }
    for p in &mut doc.pages {
        let els = &p.elements;
        let on_decor = |e: &Element| {
            let c = e.center();
            els.iter().any(|s| {
                !s.mask && s.id != e.id && matches!(s.kind, Kind::Shape(_)) && s.rect().contains(c)
            })
        };
        let mut idx: Vec<usize> = (0..els.len())
            .filter(|&i| joins_flow(&els[i], doc.width) && !on_decor(&els[i]))
            .collect();
        idx.sort_by(|&a, &b| {
            let (ea, eb) = (&p.elements[a], &p.elements[b]);
            // Même ligne (à 12 px près) : de gauche à droite.
            if (ea.y - eb.y).abs() < 12.0 {
                ea.x.total_cmp(&eb.x)
            } else {
                ea.y.total_cmp(&eb.y)
            }
        });
        let mut fl: Vec<Element> = Vec::new();
        for &i in &idx {
            let mut e = p.elements[i].clone();
            e.flow = true;
            if let Kind::Text(t) = &e.kind {
                e.para = Some(guess_style(t).into());
            }
            fl.push(e);
        }
        let keep: Vec<Element> = p
            .elements
            .iter()
            .enumerate()
            .filter(|(i, _)| !idx.contains(i))
            .map(|(_, e)| e.clone())
            .collect();
        p.elements = fl;
        p.elements.extend(keep);
    }
}

fn joins_flow(e: &Element, page_w: f32) -> bool {
    // Une composition libre (schéma, tableau…) garde sa géométrie.
    if e.group.is_some() {
        return false;
    }
    match &e.kind {
        Kind::Text(t) => !t.text.trim().is_empty() || t.fill.is_some(),
        Kind::Math(_) => true,
        Kind::Image(_)
        | Kind::Map(_)
        | Kind::Geometry(_)
        | Kind::Circuit(_)
        | Kind::Code(_)
        | Kind::Frise(_)
        | Kind::Science(_) => e.w > page_w * 0.25,
        _ => false,
    }
}

pub fn guess_style(t: &TextProps) -> &'static str {
    if t.fill.is_some() || t.accent.is_some() {
        // Encadré existant : il garde son apparence (style « libre »).
        "encadre"
    } else if t.size >= 30.0 {
        "titre"
    } else if t.size >= 21.0 {
        "titre1"
    } else if t.text.lines().all(|l| l.starts_with("- ")) {
        "liste"
    } else if t.bold && t.size >= 17.0 {
        "titre2"
    } else {
        "normal"
    }
}

/// Nouveau document vierge en mode Document.
pub fn blank(title: &str) -> Document {
    let mut d = Document::new(title, 794.0, 1123.0);
    d.layout = Layout::Flow;
    d.pages[0].elements.push(paragraph("titre", ""));
    d.pages[0].elements.push(paragraph("normal", ""));
    d
}

/// Document d'exemple (captures d'écran, démonstration du mode Document).
pub fn demo(painter: &egui::Painter) -> Document {
    let mut d = blank("Le second degré");
    d.pages[0].elements.clear();
    let math = |l: &str| {
        let mut e = crate::ui::math::element_for(l, painter);
        e.flow = true;
        e
    };
    let els = vec![
        paragraph("titre", "Les fonctions du second degré"),
        paragraph("normal", "Une fonction polynôme du second degré s'écrit **f(x) = ax² + bx + c** avec a ≠ 0. Sa courbe représentative est une ==parabole==, tournée vers le haut si a > 0."),
        paragraph("titre1", "1. Le discriminant"),
        paragraph("box:Définition", "On appelle **discriminant** du trinôme le nombre Δ défini par :"),
        math("\\Delta=b^{2}-4ac"),
        paragraph("titre2", "Les trois cas à connaître"),
        paragraph("liste", "- Si Δ > 0 : l'équation a deux solutions\n- Si Δ = 0 : une seule solution\n- Si Δ < 0 : aucune solution réelle"),
        math("x_{1}=\\frac{-b-\\sqrt{\\Delta}}{2a}"),
        paragraph("box:À retenir", "Le signe de **a** donne le sens de la parabole, le signe de **Δ** le nombre de solutions."),
        paragraph("citation", "Astuce de Foxy : trace toujours l'allure de la parabole avant de calculer, tu vérifies ton résultat d'un coup d'œil."),
        paragraph("titre1", "2. À toi de jouer"),
        paragraph("box:Question", "Combien de solutions a l'équation 2x² − 3x + 1 = 0 ?"),
        paragraph("box:Réponse", "Δ = 9 − 8 = 1 > 0 : deux solutions, x = 1/2 et x = 1."),
        paragraph("normal", ""),
    ];
    d.pages[0].elements = els;
    let mut foxy = crate::templates::art_el(ArtSource::Foxy, "bonjour", 616.0, 28.0, 130.0, None);
    foxy.rotation = 6.0;
    d.pages[0].elements.push(foxy);
    d
}

/// Nombre de mots du document (balises ôtées).
pub fn word_count(doc: &Document) -> usize {
    doc.pages
        .iter()
        .flat_map(|p| p.elements.iter())
        .filter_map(|e| match &e.kind {
            Kind::Text(t) => Some(crate::text::display_text(&t.text).0),
            _ => None,
        })
        .map(|s| {
            s.split_whitespace()
                .filter(|w| w.chars().any(|c| c.is_alphanumeric()))
                .count()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn styles_keep_content_and_bullets() {
        let mut e = paragraph("normal", "un\ndeux");
        apply_style(&mut e, "liste");
        assert_eq!(text_of_el(&e), "- un\n- deux");
        apply_style(&mut e, "titre1");
        assert_eq!(text_of_el(&e), "un\ndeux");
        assert_eq!(e.para.as_deref(), Some("titre1"));
    }

    fn text_of_el(e: &Element) -> String {
        match &e.kind {
            Kind::Text(t) => t.text.clone(),
            _ => String::new(),
        }
    }

    #[test]
    fn reading_order_on_conversion() {
        let mut d = Document::new("t", 794.0, 1123.0);
        let mut low = presets::text_with("bas");
        low.y = 500.0;
        let mut high = presets::text_with("haut");
        high.y = 100.0;
        let star = presets::shape(ShapeKind::Star);
        d.pages[0].elements = vec![low, star, high];
        to_flow(&mut d);
        let o = order(&d);
        assert_eq!(o.len(), 2);
        assert_eq!(text_of_el(&d.pages[0].elements[o[0].1]), "haut");
        assert!(!d.pages[0].elements.last().unwrap().flow, "la forme flotte");
    }

    /// Vraie saisie au clavier, dans une fenêtre sans écran.
    mod typing {
        use super::*;
        use crate::art::ArtCache;
        use crate::editor::Editor;

        struct Rig {
            ctx: egui::Context,
            ed: Editor,
            art: ArtCache,
            t: f64,
        }

        impl Rig {
            fn new(paras: Vec<Element>) -> Self {
                let ctx = egui::Context::default();
                let _book = crate::fonts::FontBook::install(&ctx);
                let mut d = Document::new("t", 794.0, 1123.0);
                d.layout = Layout::Flow;
                d.pages[0].elements = paras;
                let mut r = Rig {
                    ctx,
                    ed: Editor::new(d, None),
                    art: ArtCache::default(),
                    t: 0.0,
                };
                r.frame(vec![]);
                r
            }
            fn frame(&mut self, events: Vec<egui::Event>) {
                self.t += 0.05;
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1200.0, 900.0),
                    )),
                    events,
                    time: Some(self.t),
                    ..Default::default()
                };
                let (ed, art) = (&mut self.ed, &mut self.art);
                // Sans fenêtre, personne n'envoie l'atlas des polices au GPU : on le jette.
                let mut out = self.ctx.run_ui(raw, |ui| ed.canvas(ui, art));
                out.textures_delta.clear();
            }
            fn key(&mut self, key: egui::Key) {
                let ev = |pressed| egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                };
                self.frame(vec![ev(true), ev(false)]);
                self.frame(vec![]);
                self.frame(vec![]);
            }
            fn edit(&mut self, i: usize, caret: usize) {
                let id = self.texts()[i].0;
                self.ed.start_editing(id);
                self.ed.pending_caret = Some(Caret::Index(caret));
                self.frame(vec![]);
                self.frame(vec![]);
            }
            fn texts(&self) -> Vec<(u64, String)> {
                order(&self.ed.doc)
                    .into_iter()
                    .filter_map(|(p, e)| {
                        let el = &self.ed.doc.pages[p].elements[e];
                        match &el.kind {
                            Kind::Text(t) => Some((el.id, t.text.clone())),
                            _ => None,
                        }
                    })
                    .collect()
            }
            fn strings(&self) -> Vec<String> {
                self.texts().into_iter().map(|t| t.1).collect()
            }
        }

        #[test]
        fn enter_splits_and_backspace_joins() {
            let mut r = Rig::new(vec![paragraph("normal", "Bonjour le monde")]);
            r.edit(0, 7);
            r.key(egui::Key::Enter);
            assert_eq!(r.strings(), vec!["Bonjour", " le monde"]);
            assert_eq!(
                r.ed.editing,
                Some(r.texts()[1].0),
                "on écrit dans le nouveau paragraphe"
            );
            r.key(egui::Key::Backspace);
            assert_eq!(r.strings(), vec!["Bonjour le monde"]);
            assert_eq!(r.ed.editing, Some(r.texts()[0].0));
            // Une seule étape d'annulation ramène les deux paragraphes.
            r.ed.undo(r.t);
            assert_eq!(r.strings(), vec!["Bonjour", " le monde"]);
        }

        #[test]
        fn after_a_heading_comes_normal_text() {
            let mut r = Rig::new(vec![paragraph("titre1", "Chapitre")]);
            r.edit(0, 8);
            r.key(egui::Key::Enter);
            let id = r.texts()[1].0;
            assert_eq!(
                r.ed.doc.get(id).and_then(|e| e.para.clone()).as_deref(),
                Some("normal")
            );
        }

        #[test]
        fn lists_grow_then_exit_on_empty_bullet() {
            let mut r = Rig::new(vec![paragraph("liste", "- un")]);
            r.edit(0, 4);
            r.key(egui::Key::Enter);
            assert_eq!(r.strings()[0], "- un\n- ");
            r.key(egui::Key::Enter);
            assert_eq!(r.strings(), vec!["- un", ""]);
            let id = r.texts()[1].0;
            assert_eq!(
                r.ed.doc.get(id).and_then(|e| e.para.clone()).as_deref(),
                Some("normal")
            );
        }

        #[test]
        fn arrows_cross_paragraphs() {
            let mut r = Rig::new(vec![
                paragraph("normal", "Premier"),
                paragraph("normal", "Second"),
            ]);
            r.edit(0, 3);
            r.key(egui::Key::ArrowDown);
            assert_eq!(r.ed.editing, Some(r.texts()[1].0));
            r.key(egui::Key::ArrowUp);
            assert_eq!(r.ed.editing, Some(r.texts()[0].0));
        }

        #[test]
        fn long_text_flows_onto_a_second_page() {
            let long = "Une phrase assez longue pour remplir la page. ".repeat(60);
            let mut r = Rig::new((0..6).map(|_| paragraph("normal", &long)).collect());
            r.frame(vec![]);
            assert!(
                r.ed.doc.pages.len() >= 2,
                "le texte passe à la page suivante"
            );
            for p in &r.ed.doc.pages {
                for e in p.elements.iter().filter(|e| e.flow) {
                    assert!(e.y >= r.ed.doc.margin - 0.5);
                }
            }
        }
    }
}
