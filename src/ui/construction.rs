//! Planche de construction hors ligne. Un seul changement dans l'historique de la fiche à la validation.
use super::widgets;
use crate::{
    editor::Editor,
    geom::PenPath,
    geometry::{self, Plane, Relation, SIZE},
    model::*,
    theme,
};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Stroke, Ui};
use egui_phosphor::regular as ph;

#[derive(Clone, PartialEq)]
enum Draft {
    Pen(PenPath, ShapeProps),
    Graph(Plane),
}

pub struct Studio {
    draft: Draft,
    target: Option<u64>,
    undo: Vec<Draft>,
    redo: Vec<Draft>,
    tool: Option<Relation>,
    selected: Option<usize>,
    pending: Option<usize>,
    drag: Option<(usize, i8)>,
    snap: bool,
    moving: bool,
    gesture: bool,
}

impl Studio {
    fn new(draft: Draft, target: Option<u64>) -> Self {
        Self {
            draft,
            target,
            undo: vec![],
            redo: vec![],
            tool: None,
            selected: None,
            pending: None,
            drag: None,
            snap: false,
            moving: false,
            gesture: false,
        }
    }
    pub fn pen(selected: Option<&Element>) -> Self {
        if let Some(Element {
            id,
            kind: Kind::Shape(s),
            ..
        }) = selected
        {
            if s.shape == ShapeKind::Pen {
                if let Some(p) = &s.options.path {
                    return Self::new(Draft::Pen(p.clone(), s.clone()), Some(*id));
                }
            }
        }
        let Kind::Shape(mut s) = super::presets::shape(ShapeKind::Pen).kind else {
            unreachable!()
        };
        s.fill = Some(Rgba::hex(0xefe6ff));
        s.stroke = Some(Rgba::hex(0x7c3aed));
        s.stroke_width = 3.;
        Self::new(Draft::Pen(PenPath::default(), s), None)
    }
    pub fn graph(selected: Option<&Element>) -> Self {
        if let Some(Element {
            id,
            kind: Kind::Geometry(g),
            ..
        }) = selected
        {
            return Self::new(Draft::Graph(g.clone()), Some(*id));
        }
        Self::new(Draft::Graph(Plane::example()), None)
    }
    pub fn demo(pen: bool) -> Self {
        if !pen {
            let mut s = Self::graph(None);
            if let Draft::Graph(g) = &mut s.draft {
                g.expression = "x^2/5-3".into();
            }
            return s;
        }
        let mut s = Self::pen(None);
        if let Draft::Pen(p, _) = &mut s.draft {
            p.nodes = vec![
                [0.19, 0.69, 0., 0.],
                [0.37, 0.23, 0.15, -0.12],
                [0.79, 0.19, 0., 0.],
                [0.64, 0.73, -0.14, 0.18],
                [0.36, 0.8, -0.08, -0.01],
            ];
            p.closed = true;
        }
        s.selected = Some(1);
        s
    }

    fn clear_selection(&mut self) {
        self.pending = None;
        self.selected = None;
        self.drag = None;
    }
    fn history(&mut self, redo: bool) {
        let (src, dst) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        if let Some(old) = src.pop() {
            dst.push(std::mem::replace(&mut self.draft, old));
            self.clear_selection();
        }
    }
    fn valid(&self) -> bool {
        match &self.draft {
            Draft::Pen(p, s) => {
                p.valid()
                    && (s.stroke.is_some() || p.closed && s.fill.is_some())
                    && (!p.closed || {
                        let mut pts = p.samples();
                        pts.pop();
                        crate::geom::triangulate(&pts).len() + 2 == pts.len()
                    })
            }
            Draft::Graph(g) => {
                g.valid()
                    && (!g.points.is_empty() || !g.expression.trim().is_empty())
                    && (g.expression.trim().is_empty()
                        || crate::plot::read(&g.expression).is_some())
            }
        }
    }
    fn insert(&self, ed: &mut Editor, now: f64) {
        if !self.valid() {
            return;
        }
        let (kind, w, h) = match &self.draft {
            Draft::Graph(g) => (Kind::Geometry(g.clone()), 600., 360.),
            Draft::Pen(path, s) => {
                let mut style = s.clone();
                style.options.path = Some(path.clone());
                let r = Rect::from_points(&path.samples());
                let ratio =
                    (r.width() * SIZE.x / (r.height() * SIZE.y).max(0.001)).clamp(0.05, 20.);
                (
                    Kind::Shape(style),
                    300. * ratio.min(1.),
                    300. / ratio.max(1.),
                )
            }
        };
        if let Some(id) = self.target {
            if !ed.doc.get(id).is_some_and(|e| !e.locked) {
                return;
            }
            ed.checkpoint();
            ed.doc.get_mut(id).unwrap().kind = kind;
            ed.sel = vec![id];
            ed.touched(now);
        } else {
            let k = (ed.doc.width * 0.9 / w)
                .min(ed.doc.height * 0.85 / h)
                .min(1.);
            ed.add(Element::new(0., 0., w * k, h * k, kind), now);
        }
    }

    fn controls(&mut self, ui: &mut Ui) {
        match &mut self.draft {
            Draft::Pen(p, s) => {
                ui.horizontal_wrapped(|ui| {
                    if widgets::chip(ui, "Plume", !self.moving).clicked() {
                        self.moving = false;
                    }
                    if widgets::chip(ui, "Déplacer", self.moving).clicked() {
                        self.moving = true;
                    }
                    if widgets::chip(ui, "Fermer", p.closed).clicked() && p.nodes.len() >= 3 {
                        p.closed = !p.closed;
                    }
                    if let Some(i) = self.selected.filter(|&i| i < p.nodes.len()) {
                        if widgets::chip(ui, "Angle vif", false).clicked() {
                            p.nodes[i][2] = 0.;
                            p.nodes[i][3] = 0.;
                        }
                        if widgets::chip(ui, "Lisser", false).clicked() && p.nodes.len() > 1 {
                            let n = p.nodes.len();
                            let a = p.nodes[if i == 0 && !p.closed {
                                i
                            } else {
                                (i + n - 1) % n
                            }];
                            let b = p.nodes[if i + 1 == n && !p.closed {
                                i
                            } else {
                                (i + 1) % n
                            }];
                            p.nodes[i][2] = (b[0] - a[0]) / 6.;
                            p.nodes[i][3] = (b[1] - a[1]) / 6.;
                        }
                        if widgets::icon_btn(ui, ph::TRASH, "Supprimer le point", false).clicked() {
                            p.nodes.remove(i);
                            if p.nodes.len() < 3 {
                                p.closed = false;
                            }
                            self.selected = None;
                        }
                    }
                    widgets::toggle(ui, &mut self.snap, "Grille aimantée");
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Fond");
                    if let Some(c) = widgets::color_button(
                        ui,
                        egui::Id::new("pen-fill"),
                        s.fill,
                        "Fond du tracé",
                        true,
                        None,
                    ) {
                        s.fill = c;
                    }
                    ui.label("Trait");
                    if let Some(c) = widgets::color_button(
                        ui,
                        egui::Id::new("pen-stroke"),
                        s.stroke,
                        "Contour du tracé",
                        p.closed,
                        None,
                    ) {
                        s.stroke = c;
                    }
                    ui.add(egui::Slider::new(&mut s.stroke_width, 0.5..=16.).suffix(" px"));
                    if widgets::ghost(ui, ph::ERASER, "Effacer").clicked() {
                        p.nodes.clear();
                        p.closed = false;
                        self.selected = None;
                    }
                });
            }
            Draft::Graph(g) => {
                ui.horizontal_wrapped(|ui| {
                    use Relation::*;
                    for (mode, label) in [
                        (None, "Point"),
                        (Some(Segment), "Segment"),
                        (Some(Line), "Droite"),
                        (Some(Circle), "Cercle"),
                        (Some(Midpoint), "Milieu"),
                        (Some(Bisector), "Médiatrice"),
                    ] {
                        if widgets::chip(ui, label, mode == self.tool).clicked() {
                            self.tool = mode;
                            self.pending = None;
                        }
                    }
                    if widgets::icon_btn(ui, ph::ERASER, "Vider le repère", false).clicked() {
                        *g = Plane::default();
                        self.pending = None;
                        self.selected = None;
                        self.tool = None;
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.strong("f(x) =");
                    ui.add(
                        egui::TextEdit::singleline(&mut g.expression)
                            .hint_text("x^2, sin(x), a*x+b…")
                            .char_limit(120)
                            .desired_width(160.),
                    );
                    if !g.expression.trim().is_empty() {
                        if let Some(f) = crate::plot::read(&g.expression) {
                            g.params.retain(|k, _| f.params.contains(k));
                            for k in f.params.iter().take(4) {
                                let v = g
                                    .params
                                    .entry(k.clone())
                                    .or_insert_with(|| crate::plot::default_param(k));
                                ui.add(egui::Slider::new(v, -5.0..=5.0).text(k).step_by(0.1));
                            }
                        } else {
                            ui.colored_label(theme::SPELL, "Expression à vérifier");
                        }
                    }
                    if widgets::icon_btn(ui, ph::MINUS, "Réduire", false).clicked() {
                        g.scale = (g.scale / 1.25).max(0.25);
                    }
                    if widgets::icon_btn(ui, ph::PLUS, "Agrandir", false).clicked() {
                        g.scale = (g.scale * 1.25).min(4.);
                    }
                    if widgets::icon_btn(ui, ph::CROSSHAIR, "Recentrer", false).clicked() {
                        g.center = [0., 0.];
                        g.scale = 1.;
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    widgets::toggle(ui, &mut g.grid, "Grille");
                    widgets::toggle(ui, &mut self.snap, "Aimant");
                    widgets::toggle(ui, &mut g.labels, "Noms");
                    widgets::toggle(ui, &mut g.measures, "Mesures");
                    if let Some(i) = self.selected.filter(|&i| i < g.points.len()) {
                        ui.strong(geometry::letter(i).to_string());
                        for val in &mut g.points[i] {
                            ui.add(
                                egui::DragValue::new(val)
                                    .speed(0.05)
                                    .range(-1000.0..=1000.0)
                                    .max_decimals(2),
                            );
                        }
                        if widgets::icon_btn(
                            ui,
                            ph::TRASH,
                            "Supprimer le point et ses constructions",
                            false,
                        )
                        .clicked()
                        {
                            g.points.remove(i);
                            g.objects.retain(|&(_, a, b)| a != i && b != i);
                            for (_, a, b) in &mut g.objects {
                                if *a > i {
                                    *a -= 1;
                                }
                                if *b > i {
                                    *b -= 1;
                                }
                            }
                            self.pending = None;
                            self.selected = None;
                        }
                    }
                });
            }
        }
    }

    fn canvas(&mut self, ui: &mut Ui, w: f32, available_height: f32) {
        let k = (w / SIZE.x).min(available_height.max(215.) / SIZE.y);
        let (outer, resp) =
            ui.allocate_exact_size(vec2(w, SIZE.y * k), egui::Sense::click_and_drag());
        let rect = Rect::from_center_size(outer.center(), SIZE * k);
        let p = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        p.rect_filled(rect, 8., Color32::WHITE);
        let screen = |q: Pos2| rect.min + q.to_vec2() * k;
        let pos = ui.input(|i| i.pointer.interact_pos()).unwrap_or(rect.min);
        let pt = ((pos.clamp(rect.min, rect.max) - rect.min) / k).to_pos2();
        let press =
            rect.contains(pos) && resp.hovered() && ui.input(|i| i.pointer.primary_pressed());
        let down = ui.input(|i| i.pointer.primary_down());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }
        if !down {
            self.drag = None;
        }
        match &mut self.draft {
            Draft::Graph(g) => {
                if press {
                    let hit = g
                        .points
                        .iter()
                        .position(|&v| screen(g.map(v)).distance(pos) < 12.);
                    let i = hit.or_else(|| {
                        if g.points.len() >= 26 {
                            return None;
                        }
                        g.points.push(g.unmap(pt, self.snap));
                        Some(g.points.len() - 1)
                    });
                    self.selected = i;
                    if let Some(i) = i {
                        if let Some(tool) = self.tool {
                            if let Some(a) = self.pending.take() {
                                if a != i
                                    && g.objects.len() < 128
                                    && !g.objects.contains(&(tool, a, i))
                                {
                                    g.objects.push((tool, a, i));
                                }
                            } else {
                                self.pending = Some(i);
                            }
                        } else {
                            self.drag = Some((i, 0));
                        }
                    }
                }
                if down && !press {
                    if let Some((i, _)) = self.drag {
                        let next = g.unmap(pt, self.snap);
                        if let Some(point) = g.points.get_mut(i) {
                            *point = next;
                        }
                    }
                }
                if resp.hovered() && ui.input(|i| i.pointer.secondary_down()) {
                    let d = ui.input(|i| i.pointer.delta()) / (36. * g.scale * k);
                    g.center[0] = (g.center[0] - d.x).clamp(-900., 900.);
                    g.center[1] = (g.center[1] + d.y).clamp(-900., 900.);
                }
                for mark in g.marks() {
                    use geometry::Mark::*;
                    match mark {
                        Path(pts, c, sz) => {
                            p.add(egui::Shape::line(
                                pts.into_iter().map(screen).collect(),
                                Stroke::new(sz * k, geometry::color(c)),
                            ));
                        }
                        Dot(q, r, c, fill) => {
                            p.circle(
                                screen(q),
                                r * k,
                                if fill {
                                    geometry::color(c)
                                } else {
                                    Color32::TRANSPARENT
                                },
                                Stroke::new(2. * k, geometry::color(c)),
                            );
                        }
                        Text(q, t, c) => {
                            if matches!(c, 0x2563eb | 0x7c3aed | 0x087967) {
                                let width = t.chars().count() as f32 * 8.5 + 6.;
                                p.rect_filled(
                                    Rect::from_center_size(screen(q), vec2(width, 17.) * k),
                                    3.,
                                    Color32::from_white_alpha(235),
                                );
                            }
                            p.text(
                                screen(q),
                                Align2::CENTER_CENTER,
                                t,
                                theme::semibold(14. * k),
                                geometry::color(c),
                            );
                        }
                    }
                }
                if let Some(&v) = self.pending.or(self.selected).and_then(|i| g.points.get(i)) {
                    p.circle_stroke(screen(g.map(v)), 10., Stroke::new(2., theme::ORANGE));
                    if self.pending.is_some() && resp.hovered() {
                        p.line_segment([screen(g.map(v)), pos], Stroke::new(1., theme::ORANGE));
                    }
                }
            }
            Draft::Pen(path, shape) => {
                for x in 1..30 {
                    for y in 1..18 {
                        p.circle_filled(
                            screen(pos2(24. * x as f32, 24. * y as f32)),
                            1.,
                            theme::BORDER_STRONG,
                        );
                    }
                }
                let xy = |q: Pos2| screen((q.to_vec2() * SIZE).to_pos2());
                let anchor = |n: [f32; 4]| xy(pos2(n[0], n[1]));
                let handle = |n: [f32; 4], sign: i8| {
                    xy(pos2(n[0] + n[2] * sign as f32, n[1] + n[3] * sign as f32))
                };
                let mut q = pt.to_vec2();
                if self.snap {
                    q.x = (q.x / 24.).round() * 24.;
                    q.y = (q.y / 24.).round() * 24.;
                }
                q = vec2(q.x / SIZE.x, q.y / SIZE.y);
                if press {
                    let tangent = self.selected.and_then(|i| {
                        let n = *path.nodes.get(i)?;
                        if (anchor(n) - handle(n, 1)).length() < 7. {
                            return None;
                        }
                        [-1, 1]
                            .into_iter()
                            .find(|&s| handle(n, s).distance(pos) < 9.)
                            .map(|sign| (i, sign))
                    });
                    if let Some(h) = tangent {
                        self.drag = Some(h);
                    } else if let Some(i) = path
                        .nodes
                        .iter()
                        .position(|&n| anchor(n).distance(pos) < 10.)
                    {
                        if i == 0 && !self.moving && !path.closed && path.nodes.len() >= 3 {
                            path.closed = true;
                        } else {
                            self.drag = Some((i, 0));
                        }
                        self.selected = Some(i);
                    } else if !self.moving && !path.closed && path.nodes.len() < 64 {
                        let i = path.nodes.len();
                        path.nodes.push([q.x, q.y, 0., 0.]);
                        self.selected = Some(i);
                        self.drag = Some((i, 1));
                    } else {
                        self.selected = None;
                    }
                }
                if down && !press {
                    if let Some((i, sign)) = self.drag {
                        if let Some(n) = path.nodes.get_mut(i) {
                            if sign == 0 {
                                n[0] = q.x;
                                n[1] = q.y;
                            } else {
                                n[2] = (q.x - n[0]) * sign as f32;
                                n[3] = (q.y - n[1]) * sign as f32;
                            }
                        }
                    }
                }
                let mut pts: Vec<_> = path.samples().into_iter().map(xy).collect();
                if path.closed && pts.len() >= 4 {
                    if let Some(fill) = shape.fill {
                        pts.pop();
                        let mut mesh = egui::Mesh::default();
                        for q in &pts {
                            mesh.colored_vertex(*q, fill.to_egui());
                        }
                        for [a, b, c] in crate::geom::triangulate(&pts) {
                            mesh.add_triangle(a, b, c);
                        }
                        p.add(egui::Shape::mesh(mesh));
                        pts.push(pts[0]);
                    }
                }
                if pts.len() > 1 {
                    let col = shape.stroke.map(Rgba::to_egui).unwrap_or(theme::MUTED);
                    p.add(egui::Shape::line(
                        pts,
                        Stroke::new(shape.stroke_width * k, col),
                    ));
                }
                if !path.closed && !self.moving && !down && resp.hovered() {
                    if let Some(&last) = path.nodes.last() {
                        p.line_segment([anchor(last), pos], Stroke::new(1., theme::MUTED));
                    }
                }
                for (i, &node) in path.nodes.iter().enumerate() {
                    let selected = Some(i) == self.selected;
                    if selected && handle(node, 1).distance(anchor(node)) > 5. {
                        p.line_segment(
                            [handle(node, -1), handle(node, 1)],
                            Stroke::new(1., theme::ORANGE),
                        );
                        for side in [-1, 1] {
                            p.circle_filled(handle(node, side), 5., theme::ORANGE);
                        }
                    }
                    p.circle(
                        anchor(node),
                        if i == 0 { 6. } else { 5. },
                        if selected {
                            theme::ORANGE
                        } else {
                            Color32::WHITE
                        },
                        Stroke::new(2., theme::ORANGE),
                    );
                }
            }
        }
        p.rect_stroke(
            rect,
            8.,
            Stroke::new(1., theme::BORDER),
            egui::StrokeKind::Inside,
        );
    }
}

pub fn show(ctx: &egui::Context, slot: &mut Option<Studio>, ed: &mut Editor, now: f64) {
    let Some(st) = slot else { return };
    let mut close = false;
    let mut save = false;
    let graph = matches!(st.draft, Draft::Graph(_));
    let area = ctx.content_rect().size();
    let w = (area.x - 64.)
        .min(930.)
        .min(((area.y - 245.) * SIZE.x / SIZE.y).max(490.))
        .max(260.);
    let modal = egui::Modal::new(egui::Id::new("workyt-studio")).frame(
        egui::Frame::popup(&ctx.global_style())
            .corner_radius(18)
            .inner_margin(18),
    );
    modal.show(ctx,|ui|{
        ui.set_width(w);
        ui.horizontal_wrapped(|ui|{
            ui.label(egui::RichText::new(if graph {"Géométrie dynamique"} else {"Plume vectorielle"}).font(theme::bold(20.)));
            if ui.add_enabled_ui(!st.undo.is_empty(),|ui|widgets::icon_btn(ui,ph::ARROW_COUNTER_CLOCKWISE,"Annuler",false)).inner.clicked() {st.history(false);}
            if ui.add_enabled_ui(!st.redo.is_empty(),|ui|widgets::icon_btn(ui,ph::ARROW_CLOCKWISE,"Rétablir",false)).inner.clicked() {st.history(true);}
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|close=widgets::icon_btn(ui,ph::X,"Fermer sans modifier",false).clicked());
        });
        if !ctx.egui_wants_keyboard_input() && ui.input_mut(|i|i.consume_key(egui::Modifiers::COMMAND,egui::Key::Z)){st.history(false);}
        let before=st.draft.clone();
        egui::ScrollArea::vertical().max_height((area.y-170.).max(100.)).auto_shrink([false,true]).show(ui, |ui| {
            ui.set_width(w);
            let top = ui.cursor().top();
            st.controls(ui);
            ui.add_space(6.);
            let help=match &st.draft {
                Draft::Pen(p,_) if p.closed=>"Déplace les points et les poignées orange. Désactive Fermer pour prolonger le tracé.",
                Draft::Pen(_,_)=>"Clique pour un angle, clique et glisse pour une courbe. Rejoins le premier point pour fermer.",
                Draft::Graph(_) if st.tool==Some(Relation::Circle)=>"Clique sur le centre, puis sur un point du cercle. Utilise Point pour les déplacer.",
                Draft::Graph(_) if st.tool.is_some()=>"Choisis deux points sur la grille. Repasse sur Point pour les déplacer.",
                Draft::Graph(_)=>"Clique pour placer un point. Glisse pour le déplacer. Clic droit maintenu pour déplacer le repère.",
            };
            ui.label(egui::RichText::new(help).size(12.).color(theme::INK2));
            ui.add_space(6.);
            let remaining=area.y-182.-(ui.cursor().top()-top);
            st.canvas(ui,w,remaining);
        });
        let down=ui.input(|i|i.pointer.primary_down()||i.pointer.secondary_down());
        if before!=st.draft {
            if !st.gesture {
                if st.undo.len()>=80 {st.undo.remove(0);}
                st.undo.push(before); st.redo.clear();
            }
            st.gesture=down;
        }
        if !down {st.gesture=false;}
        ui.add_space(8.);
        ui.horizontal_wrapped(|ui| {
            let valid=st.valid();
            let label=if st.target.is_some() {"Appliquer"} else {"Insérer dans la fiche"};
            save=ui.add_enabled_ui(valid,|ui|widgets::primary(ui,ph::CHECK,label)).inner.clicked();
            close|=widgets::ghost(ui,ph::X,"Annuler").clicked();
            if let Draft::Pen(p,_) = &st.draft {ui.label(format!("{} / 64 points",p.nodes.len()));}
        });
    });
    if save {
        st.insert(ed, now);
    }
    if save || close || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        *slot = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, PointerButton};

    #[test]
    fn pen_and_graph_are_editable_after_save_and_undo() {
        let ctx = egui::Context::default();
        let _fonts = crate::fonts::FontBook::install(&ctx);
        ctx.run_ui(Default::default(), |_| {})
            .textures_delta
            .clear();
        let painter = egui::Painter::new(ctx, egui::LayerId::background(), Rect::EVERYTHING);
        for pen in [true, false] {
            let mut ed = Editor::new(Document::new("", 794., 1123.), None);
            let st = Studio::demo(pen);
            assert!(st.valid());
            st.insert(&mut ed, 1.);
            assert_eq!(ed.doc.pages[0].elements.len(), 1);
            let json = ed.doc.to_json();
            let doc = Document::from_json(&json).unwrap();
            let e = &doc.pages[0].elements[0];
            let svg = crate::export::page_svg(&painter, &doc, &doc.pages[0], false);
            assert!(crate::art::rasterize_with_fonts(&svg, 800).is_some());
            let mut edit = if pen {
                assert!(svg.contains(" C"));
                Studio::pen(Some(e))
            } else {
                assert!(svg.contains("Milieu AB"));
                Studio::graph(Some(e))
            };
            match &mut edit.draft {
                Draft::Pen(path, _) => path.nodes[1][0] += 0.02,
                Draft::Graph(g) => g.points[0] = [0., 1.],
            }
            assert!(edit.valid());
            edit.insert(&mut ed, 2.);
            assert_eq!(ed.doc.pages[0].elements.len(), 1);
            assert_ne!(ed.doc.to_json(), json);
            ed.undo(3.);
            assert_eq!(ed.doc.to_json(), json);
        }
    }

    #[test]
    fn pointer_creates_a_curve_closes_it_and_moves_points() {
        let ctx = egui::Context::default();
        let mut time = 0.;
        let mut frame = |st: &mut Studio, events| {
            time += 0.1;
            let input = egui::RawInput {
                time: Some(time),
                events,
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900., 650.))),
                ..Default::default()
            };
            ctx.run_ui(input, |ui| st.canvas(ui, 720., 432.))
                .textures_delta
                .clear();
        };
        let mut st = Studio::pen(None);
        frame(&mut st, vec![]);
        let mut drag = |st: &mut Studio, a, b| {
            let click = |pos, pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            frame(st, vec![Event::PointerMoved(a)]);
            frame(st, vec![click(a, true)]);
            frame(st, vec![Event::PointerMoved(b)]);
            frame(st, vec![click(b, false)]);
        };
        let a = pos2(70., 300.);
        let b = pos2(310., 100.);
        let c = pos2(600., 300.);
        drag(&mut st, a, a);
        drag(&mut st, b, b + vec2(75., 0.));
        drag(&mut st, c, c);
        drag(&mut st, a, a);
        let Draft::Pen(path, _) = &st.draft else {
            panic!()
        };
        assert_eq!(path.nodes.len(), 3);
        assert!(path.closed && path.nodes[1][2] > 0.05 && st.valid());
        let mut st = Studio::graph(None);
        let point = Plane::example().map([-4., -2.]);
        drag(&mut st, point, point + vec2(36., 0.));
        let Draft::Graph(g) = &st.draft else { panic!() };
        assert_eq!(g.points.len(), 3);
        assert!((g.points[0][0] + 3.).abs() < 0.01);
    }
}
