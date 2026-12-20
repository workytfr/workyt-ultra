//! Bibliothèque de blocs du mode Libre.
use super::widgets;
use crate::{
    art::ArtCache,
    composer::{Block, Style, BLOCKS, PALETTES},
    editor::Editor,
    model::*,
    render, theme,
};
use egui::{vec2, Align2, Color32, Id, Rect, RichText, Stroke, Ui};
use egui_phosphor::regular as ph;

pub struct State {
    pub notes: super::notes::State,
    pub palette: Style,
    pub tab: usize,
    hand: bool,
    rows: usize,
    cols: usize,
    data: String,
    hide: bool,
    samples: Vec<Vec<Element>>,
    table: Option<(u64, Vec<Element>)>,
    pub dragging: Option<Vec<Element>>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            notes: Default::default(),
            palette: PALETTES[0].1,
            tab: 0,
            hand: true,
            rows: 4,
            cols: 3,
            data: String::new(),
            hide: false,
            samples: vec![],
            table: None,
            dragging: None,
        }
    }
}

fn hint(ui: &mut Ui, s: &str) {
    ui.label(RichText::new(s).font(theme::body(12.)).color(theme::INK2));
}

pub fn panel(ui: &mut Ui, st: &mut State, ed: &mut Editor, art: &mut ArtCache, now: f64) {
    if ed.flow_mode() {
        hint(ui, "Passe en mode Libre pour composer ta page.");
        return;
    }
    ui.spacing_mut().item_spacing.y = 5.;
    ui.horizontal(|ui| {
        if widgets::primary(ui, ph::PLUS, "Avec mes notes")
            .on_hover_text("Créer une fiche avec mes notes")
            .clicked()
        {
            ed.finish_editing(now);
            ed.mask_tool = false;
            ed.ink.on = false;
            st.notes.start(ed, st.palette, st.hand);
        }
        if widgets::icon_btn(
            ui,
            ph::EYE_SLASH,
            "Cacher une zone à retrouver en révision",
            ed.mask_tool,
        )
        .clicked()
        {
            ed.finish_editing(now);
            ed.ink.on = false;
            ed.map_edit = None;
            ed.mask_tool = !ed.mask_tool;
        }
        if widgets::icon_btn(
            ui,
            ph::PALETTE,
            "Papier, couleur et format de la page",
            false,
        )
        .clicked()
        {
            ed.open_page_style = true;
        }
    });
    if ed.mask_tool {
        hint(
            ui,
            "Trace un rectangle. Maj pour enchaîner les caches, Échap pour arrêter.",
        );
    }
    ui.add_space(3.);
    let highlighted = ed
        .selected()
        .into_iter()
        .filter(|e| !e.locked && e.has_highlights())
        .collect::<Vec<_>>();
    if !highlighted.is_empty() {
        let enabled = highlighted.iter().all(|e| e.hides_highlights());
        if widgets::chip(ui, "Cacher les mots surlignés", enabled)
            .on_hover_text(
                "En révision, révèle ensemble les mots surlignés d’un bloc. Ctrl+H pour surligner.",
            )
            .clicked()
        {
            ed.edit_selected(now, |e| {
                if !e.locked && e.has_highlights() {
                    e.cloze = !enabled;
                    e.quiz = !enabled;
                }
            });
        }
    }
    let prev = (st.palette, st.hand);
    let tabs = [
        ("", "Blocs", "Titres, schémas et révision"),
        ("", "Tableau", "Créer ou coller un tableau"),
        ("", "Chimie", "Molécules et atome"),
    ];
    if let Some(i) = widgets::segmented(ui, "composer-tab", &tabs, st.tab) {
        st.tab = i;
    }
    ui.add_space(3.);
    super::colors::style_controls(ui, "composer", &mut st.palette, false);
    ui.add_space(6.);
    let style = st.palette;
    if ed.selected().iter().any(|e| {
        !e.locked && !e.mask && matches!(e.kind, Kind::Text(_) | Kind::Shape(_) | Kind::Line(_))
    }) {
        if widgets::ghost(ui, ph::PAINT_BRUSH, "Recolorer la sélection")
            .on_hover_text("Applique cette palette aux couleurs de Composer. Les couleurs personnalisées restent en place.").clicked() {
            ed.edit_selected(now, |e| crate::composer::recolor(e, style));
        }
    }
    if st.tab == 0 {
        widgets::toggle(ui, &mut st.hand, "Titres manuscrits");
    }
    if prev != (st.palette, st.hand) {
        st.samples.clear();
    }
    if st.tab == 1 {
        table_panel(ui, st, style, ed, art, now);
    } else {
        if st.samples.is_empty() {
            st.samples = BLOCKS
                .iter()
                .map(|(block, _)| style.build(*block, st.hand))
                .collect();
        }
        let blocks = if st.tab == 0 { 0..8 } else { 8..12 };
        let w = (ui.available_width() - 8.) * 0.5;
        for start in blocks.step_by(2) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.;
                for i in start..start + 2 {
                    let els = &st.samples[i];
                    let label = BLOCKS[i].1;
                    let resp = widgets::tile(
                        ui,
                        vec2(w, if st.tab == 0 { 59. } else { 94. }),
                        ("composer", i),
                        |p, r| {
                            let mut inner = r.shrink(8.);
                            inner.max.y -= 20.;
                            if st.tab == 0 {
                                symbol(p, inner, BLOCKS[i].0, style, st.hand);
                            } else {
                                preview(p, inner, art, &ed.doc, els);
                            }
                            p.text(
                                r.center_bottom() - vec2(0., 13.),
                                Align2::CENTER_CENTER,
                                label,
                                theme::semibold(11.),
                                theme::INK,
                            );
                        },
                    );
                    let resp =
                        resp.on_hover_text(format!("{label}  ·  Clique ou glisse sur la page"));
                    if resp.drag_started() {
                        st.dragging = Some(els.clone());
                    } else if resp.clicked() {
                        ed.add_composition(els.clone(), None, now);
                    }
                }
            });
        }
        if st.tab == 2 {
            hint(ui,"Un trait représente un doublet liant, deux points un doublet non liant. Alt+clic permet de déplacer un atome ou un trait seul.");
        }
    }
}

/// À cette échelle, le texte du bloc ferait trois pixels de haut.
/// Un aperçu simplifié garde la structure et les couleurs lisibles.
fn symbol(p: &egui::Painter, r: Rect, block: Block, style: Style, hand: bool) {
    use Block::*;
    let a = style.accent.to_egui();
    let b = style.wash.to_egui();
    let c = r.center();
    let box_at = |x: f32, y: f32, w: f32, h: f32, color: Color32| {
        p.rect_filled(
            Rect::from_center_size(c + vec2(x, y), vec2(w, h)),
            3.,
            color,
        );
    };
    let label = |x: f32, y: f32, s: &str, f: egui::FontId, col: Color32| {
        p.text(c + vec2(x, y), Align2::CENTER_CENTER, s, f, col);
    };
    let strokes = |x: f32, y: f32, w: f32| {
        for (i, k) in [1., 0.78, 0.55].into_iter().enumerate() {
            box_at(
                x + w * k * 0.5,
                y + i as f32 * 5.,
                w * k,
                2.2,
                a.gamma_multiply(0.65),
            );
        }
    };
    match block {
        Heading | Section => {
            let main = block == Heading;
            let x = if main { 0. } else { 12. };
            if !main {
                box_at(-32., 0., 20., 20., a);
                label(-32., 0., "01", theme::semibold(10.), Color32::WHITE);
            }
            box_at(
                x,
                5.,
                if main { 70. } else { 56. },
                9.,
                style.mark.to_egui(),
            );
            let font = if hand {
                egui::FontId::new(
                    if main { 16. } else { 12. },
                    crate::fonts::family("Playwrite FR Moderne", false),
                )
            } else {
                theme::display_bold(if main { 20. } else { 15. })
            };
            label(x, -1., if main { "Titre" } else { "Partie" }, font, a);
        }
        Note => {
            box_at(0., 0., 85., 30., b);
            box_at(-40., 0., 3., 25., a);
            strokes(-31., -5., 63.);
        }
        Card | Compare => {
            for x in [-23., 23.] {
                box_at(x, 0., 42., 30., if x < 0. { theme::HOVER } else { b });
                if block == Card {
                    label(
                        x,
                        0.,
                        if x < 0. { "?" } else { ph::EYE_SLASH },
                        egui::FontId::proportional(16.),
                        a,
                    );
                } else {
                    strokes(x - 14., -5., 29.);
                }
            }
        }
        Practice => {
            for y in [-8., 8.] {
                box_at(0., y, 88., 13., if y < 0. { theme::HOVER } else { b });
                box_at(-33., y, 6., 6., a);
                box_at(1., y, 46., 2.5, a.gamma_multiply(0.65));
            }
        }
        Steps => {
            for (i, s) in ["1", "2", "3"].iter().enumerate() {
                let x = (i as f32 - 1.) * 36.;
                box_at(x, 0., 20., 21., b);
                label(x, 0., s, theme::semibold(11.), a);
                if i < 2 {
                    label(
                        x + 18.,
                        0.,
                        ph::ARROW_RIGHT,
                        egui::FontId::proportional(12.),
                        a,
                    );
                }
            }
        }
        Mind => {
            for x in [-35., 35.] {
                for y in [-10., 10.] {
                    p.line_segment([c, c + vec2(x, y)], Stroke::new(1.3, a));
                    box_at(x, y, 24., 12., b);
                }
            }
            box_at(0., 0., 27., 15., a);
        }
        _ => {}
    }
}

pub(super) fn preview(
    p: &egui::Painter,
    r: Rect,
    art: &mut ArtCache,
    doc: &Document,
    els: &[Element],
) {
    if !r.intersects(p.clip_rect()) {
        return;
    }
    let Some(b) = els.iter().map(Element::bounds).reduce(Rect::union) else {
        return;
    };
    let zoom = (r.width() / b.width()).min(r.height() / b.height());
    let view = render::View {
        origin: r.center() - b.center().to_vec2() * zoom,
        zoom,
    };
    let clipped = p.with_clip_rect(r.intersect(p.clip_rect()));
    for e in els {
        render::element(&clipped, art, doc, e, view, &Default::default());
    }
}

pub fn drag(ui: &Ui, st: &mut State, ed: &mut Editor, art: &mut ArtCache, now: f64) {
    let Some(els) = st.dragging.as_ref() else {
        return;
    };
    let (pos, done, cancel) = ui.input(|i| {
        (
            i.pointer.interact_pos(),
            !i.pointer.primary_down(),
            i.key_pressed(egui::Key::Escape),
        )
    });
    if cancel {
        st.dragging = None;
        return;
    }
    if done {
        let els = st.dragging.take().unwrap();
        if let Some(p) = pos.filter(|p| ed.canvas_rect.contains(*p)) {
            ed.add_composition(els, Some(p), now);
        }
    } else if let Some(p) = pos {
        let mut painter = ui.ctx().layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            Id::unique("composition-glissee"),
        ));
        painter.set_opacity(0.82);
        if let Some(b) = els.iter().map(Element::bounds).reduce(Rect::union) {
            let r = Rect::from_center_size(p, b.size() * ed.zoom);
            painter.rect_filled(r.expand(4.), 6., Color32::from_white_alpha(205));
            preview(&painter, r, art, &ed.doc, els);
        }
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    }
}

pub(super) const MAX_ROWS: usize = 16;
pub(super) const MAX_COLS: usize = 6;

fn parse(data: &str) -> Result<(Vec<Vec<&str>>, usize), &'static str> {
    let sep = if data.contains('\t') {
        '\t'
    } else if data.contains('|') {
        '|'
    } else {
        ';'
    };
    let rows: Vec<Vec<_>> = data
        .lines()
        .take(MAX_ROWS + 1)
        .map(|s| s.split(sep).take(MAX_COLS + 1).map(str::trim).collect())
        .collect();
    let cols = rows.iter().map(Vec::len).max().unwrap_or(0);
    if rows.len() > MAX_ROWS || cols > MAX_COLS {
        return Err("Choisis jusqu’à 16 lignes et 6 colonnes par tableau.");
    }
    if rows.len() < 2 || cols < 2 {
        return Err("Prévois un en-tête et au moins une ligne de données, avec deux colonnes.");
    }
    Ok((rows, cols))
}

fn table_panel(
    ui: &mut Ui,
    st: &mut State,
    style: Style,
    ed: &mut Editor,
    art: &mut ArtCache,
    now: f64,
) {
    widgets::section(ui, "Tableau à remplir");
    let blank = st.data.trim().is_empty();
    ui.add_enabled_ui(blank, |ui| {
        ui.horizontal(|ui| {
            ui.add(
                egui::DragValue::new(&mut st.rows)
                    .range(2..=MAX_ROWS)
                    .suffix(" lignes"),
            );
            ui.add(
                egui::DragValue::new(&mut st.cols)
                    .range(2..=MAX_COLS)
                    .suffix(" colonnes"),
            );
        });
    });
    ui.add_space(5.);
    hint(
        ui,
        "Ou colle les cellules d’un tableur, avec les titres sur la première ligne. Tu peux aussi utiliser la barre verticale | ou le point-virgule.",
    );
    ui.add(
        egui::TextEdit::multiline(&mut st.data)
            .desired_rows(4)
            .desired_width(ui.available_width())
            .hint_text("Pays | Capitale\nItalie | Rome\nGrèce | Athènes"),
    );
    ui.horizontal(|ui| {
        if widgets::ghost(ui, ph::LIGHTBULB, "Exemple").clicked() {
            st.data = "Pays | Capitale | Continent\nItalie | Rome | Europe\nJapon | Tokyo | Asie\nMaroc | Rabat | Afrique".into();
        }
        if widgets::ghost(ui, ph::ERASER, "Effacer").clicked() {
            st.data.clear();
        }
    });
    widgets::toggle(ui, &mut st.hide, "Réviser la dernière colonne");
    let (rows, cols) = if st.data.trim().is_empty() {
        (vec![vec![""; st.cols]; st.rows], st.cols)
    } else {
        match parse(&st.data) {
            Ok(t) => t,
            Err(s) => {
                hint(ui, s);
                return;
            }
        }
    };
    widgets::section(ui, &format!("Aperçu   ·   {} × {cols}", rows.len()));
    use std::hash::{Hash, Hasher};
    let mut key = std::collections::hash_map::DefaultHasher::new();
    (
        &rows,
        cols,
        st.hide,
        st.palette,
        ui.ctx().pixels_per_point().to_bits(),
    )
        .hash(&mut key);
    let key = key.finish();
    if st.table.as_ref().is_none_or(|(id, _)| *id != key) {
        let mut sample = Document::new("", ed.doc.width, ed.doc.height);
        sample.pages[0].elements = style.table(&rows, cols, st.hide);
        render::sync_text_heights(ui.painter(), &mut sample, &mut Default::default());
        st.table = Some((key, std::mem::take(&mut sample.pages[0].elements)));
    }
    let els = &st.table.as_ref().unwrap().1;
    let h = els.last().map_or(0., |e| e.y + e.h);
    if h > ed.doc.height - 88. {
        hint(
            ui,
            "Ce tableau dépasse la page. Répartis les lignes sur plusieurs tableaux.",
        );
        return;
    }
    let resp = widgets::tile(
        ui,
        vec2(ui.available_width(), (h * 0.35 + 16.).clamp(54., 172.)),
        "table-preview",
        |p, r| preview(p, r.shrink(7.), art, &ed.doc, els),
    );
    if resp.drag_started() {
        st.dragging = Some(els.clone());
    }
    ui.add_space(5.);
    if widgets::primary(ui, ph::PLUS, "Ajouter le tableau").clicked() || resp.clicked() {
        ed.add_composition(els.clone(), None, now);
    }
    ui.add_space(6.);
    hint(
        ui,
        "Double-clique dans une cellule pour écrire. Les lignes s’adaptent au texte tant que le tableau reste groupé.",
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::composer::lewis;

    fn painter() -> egui::Painter {
        let ctx = egui::Context::default();
        ctx.run_ui(Default::default(), |_| {})
            .textures_delta
            .clear();
        crate::fonts::FontBook::install(&ctx);
        ctx.run_ui(Default::default(), |_| {})
            .textures_delta
            .clear();
        egui::Painter::new(ctx, egui::LayerId::background(), Rect::EVERYTHING)
    }

    #[test]
    fn paste_keeps_empty_cells_and_rejects_oversized_input() {
        let (rows, n) = parse("A\tB\tC\r\n1\t\t3\r\n4\t5\t").unwrap();
        assert_eq!(n, 3);
        assert_eq!(rows[1], ["1", "", "3"]);
        assert_eq!(rows[2], ["4", "5", ""]);
        assert_eq!(parse("A | B\n1|2").unwrap(), parse("A;B\n1;2").unwrap());
        assert!(parse("A;B;C;D;E;F;G\n1;2").is_err());
        assert!(parse(&"1\t2\n".repeat(MAX_ROWS + 1)).is_err());
    }

    #[test]
    fn taller_cell_moves_next_row_and_undo_restores_it() {
        let painter = painter();
        let mut ed = Editor::new(Document::new("", 794., 1123.), None);
        let mut cache = Default::default();
        let rows = [vec!["Mot", "Réponse"], vec!["A", "B"], vec!["C", "D"]];
        ed.add_composition(PALETTES[0].1.table(&rows, 2, true), None, 0.);
        render::sync_text_heights(&painter, &mut ed.doc, &mut cache);
        let y = ed.doc.pages[0].elements[4].y;
        let id = ed.sel[3];
        ed.start_editing(id);
        if let Kind::Text(t) = &mut ed.doc.get_mut(id).unwrap().kind {
            t.text = "Deux\nlignes".into();
        }
        ed.finish_editing(1.);
        render::sync_text_heights(&painter, &mut ed.doc, &mut cache);
        let els = &ed.doc.pages[0].elements;
        assert_eq!(els[2].h, els[3].h);
        assert!(els[4].y > y + 10.);
        assert_eq!(ed.quiz_total(), 2);
        ed.undo(2.);
        render::sync_text_heights(&painter, &mut ed.doc, &mut cache);
        assert_eq!(ed.doc.pages[0].elements[4].y, y);
        let svg = crate::export::page_svg(&painter, &ed.doc, &ed.doc.pages[0], true);
        assert_eq!(svg.matches("stroke-dasharray=\"6 5\"").count(), 2);
    }

    #[test]
    fn composition_is_atomic_even_when_page_full() {
        let mut ed = Editor::new(lewis(), None);
        ed.add_composition(PALETTES[0].1.build(Block::Mind, true), None, 0.);
        assert_eq!(ed.page, 1);
        assert_eq!(ed.doc.pages[1].paper, Paper::Grid);
        assert!(ed.is_group());
        ed.undo(1.);
        assert_eq!(ed.doc.pages.len(), 1);
        ed.redo(2.);
        let saved = Document::from_json(&ed.doc.to_json()).unwrap();
        let g = saved.pages[1].elements[0].group;
        assert!(g.is_some() && saved.pages[1].elements.iter().all(|e| e.group == g));
    }

    #[test]
    fn drag_group_then_edit_one_cell_on_canvas() {
        use egui::{Event, Modifiers, PointerButton};
        let ctx = egui::Context::default();
        let _fonts = crate::fonts::FontBook::install(&ctx);
        let mut ed = Editor::new(Document::new("", 794., 1123.), None);
        let mut art = ArtCache::default();
        let mut time = 0.;
        let mut frame = |ed: &mut Editor, events: Vec<Event>| {
            time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1200., 900.))),
                events,
                time: Some(time),
                ..Default::default()
            };
            ctx.run_ui(input, |ui| ed.canvas(ui, &mut art))
                .textures_delta
                .clear();
        };
        frame(&mut ed, vec![]);
        let center = ed.page_rect(0).center();
        ed.add_composition(
            PALETTES[0]
                .1
                .table(&[vec!["A", "B"], vec!["C", "D"]], 2, false),
            Some(center),
            0.,
        );
        ed.sel.clear();
        frame(&mut ed, vec![]);
        let id = ed.doc.pages[0].elements[3].id;
        let pos = ed.page_view(0).to_screen(ed.doc.get(id).unwrap().center());
        let target = pos + vec2(0., 60.);
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        frame(&mut ed, vec![Event::PointerMoved(pos), button(pos, true)]);
        assert_eq!(ed.sel.len(), 4);
        frame(&mut ed, vec![Event::PointerMoved(target)]);
        frame(&mut ed, vec![button(target, false)]);
        for _ in 0..12 {
            frame(&mut ed, vec![]);
        }
        let current = ed.page_view(0).to_screen(ed.doc.get(id).unwrap().center());
        assert!((current - target).length() < 2.);
        for _ in 0..2 {
            frame(&mut ed, vec![button(current, true)]);
            frame(&mut ed, vec![button(current, false)]);
        }
        assert_eq!(ed.editing, Some(id));
        frame(&mut ed, vec![Event::Text("Bonjour".into())]);
        assert!(ed.selection_text().contains("Bonjour"));
        assert_eq!(
            ed.doc.pages[0]
                .elements
                .iter()
                .filter(|e| e.group.is_some())
                .count(),
            4
        );
    }

    #[test]
    fn grouped_diagram_keeps_geometry_on_alignment_and_layout_change() {
        let mut ed = Editor::new(Document::new("", 794., 1123.), None);
        ed.add_composition(PALETTES[0].1.build(Block::Mind, true), None, 0.);
        let offsets = |ed: &Editor| {
            ed.selected()
                .iter()
                .map(|e| e.center() - ed.first_selected().unwrap().center())
                .collect::<Vec<_>>()
        };
        let before = offsets(&ed);
        ed.align("left", 1.);
        assert_eq!(before, offsets(&ed));
        crate::docflow::to_flow(&mut ed.doc);
        crate::docflow::reflow(&mut ed.doc, &painter());
        assert_eq!(before, offsets(&ed));
        let p = &ed.doc.pages[0];
        let bottom = p
            .elements
            .iter()
            .filter(|e| e.group.is_some())
            .map(|e| e.bounds().bottom())
            .fold(0., f32::max);
        assert!(p.elements.iter().any(|e| e.flow && e.y >= bottom));
    }

    #[test]
    fn handwritten_text_exports_without_duplicate_letters() {
        let painter = painter();
        let doc = lewis();
        let svg = crate::export::page_svg(&painter, &doc, &doc.pages[0], false);
        for title in [
            "Les schémas de Lewis",
            "Les doublets d’électrons",
            "Simple, double ou triple ?",
            "Compter autour de l’atome",
        ] {
            assert!(
                svg.contains(title),
                "{title} absent : {:?}",
                svg.split("</text>")
                    .filter(|s| s.contains("Playwrite"))
                    .map(|s| s.rsplit('>').next())
                    .collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn copies_and_paste_have_their_own_group() {
        let mut ed = Editor::new(Document::new("", 794., 1123.), None);
        ed.add_composition(PALETTES[0].1.build(Block::Water, true), None, 0.);
        let original = ed.first_selected().unwrap().group;
        ed.copy();
        ed.duplicate_selected(1.);
        let copy = ed.first_selected().unwrap().group;
        assert!(ed.is_group() && copy != original);
        ed.paste(2.);
        let pasted = ed.first_selected().unwrap().group;
        assert!(ed.is_group() && pasted != original && pasted != copy);
        ed.set_group(false, 3.);
        assert!(!ed.is_group());
        ed.set_group(true, 4.);
        assert!(ed.is_group());
    }

    #[test]
    fn all_blocks_fit_and_can_be_found_after_saving() {
        let painter = painter();
        for hand in [false, true] {
            let mut ed = Editor::new(Document::new("", 794., 1123.), None);
            for (block, _) in BLOCKS {
                let els = PALETTES[0].1.build(block, hand);
                for e in &els {
                    let h = crate::flow::measure(&painter, e);
                    assert!(h <= e.h + 1., "{block:?} : {h} > {}", e.h);
                }
                ed.add_composition(els, None, 0.);
            }
            let doc = Document::from_json(&ed.doc.to_json()).unwrap();
            assert!(doc.pages.len() > 1);
            assert!(doc
                .pages
                .iter()
                .flat_map(|p| &p.elements)
                .all(|e| e.bounds().bottom() <= doc.height));
            assert_eq!(crate::find::search(&doc, "dioxyde", false).len(), 1);
        }
    }
}
