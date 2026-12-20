//! Courber un trajet sur la carte sans déplacer les lieux de départ et d’arrivée.
use super::*;
use crate::carte::{self, MapProps};

#[derive(Clone, Copy, Debug)]
pub(super) struct Bend {
    start: Pos2,
    index: usize,
    insert: bool,
    point: Option<[f32; 2]>,
}

impl Bend {
    fn valid(self, len: usize) -> bool {
        self.index > 0 && self.index < len && (self.insert || self.index + 1 < len)
    }

    fn apply(self, pts: &mut Vec<[f32; 2]>) {
        if let Some(point) = self.point.filter(|_| self.valid(pts.len())) {
            if self.insert {
                pts.insert(self.index, point);
            } else {
                pts[self.index] = point;
            }
        }
    }
}

fn path(points: &[Pos2], route: bool) -> Vec<Pos2> {
    let xy: Vec<_> = points.iter().map(|p| [p.x, p.y]).collect();
    carte::arrow_path(&xy, route)
        .into_iter()
        .map(|[x, y]| pos2(x, y))
        .collect()
}

/// Priorité aux étapes existantes. Ailleurs, tirer le trait crée une étape
/// dans le tronçon le plus proche, y compris après une rotation de la carte.
fn target(points: &[Pos2], pos: Pos2, route: bool) -> Option<(f32, Bend)> {
    if points.len() < 2 {
        return None;
    }
    let bend = |index, insert| Bend {
        start: pos,
        index,
        insert,
        point: None,
    };
    let interior = points
        .iter()
        .enumerate()
        .skip(1)
        .take(points.len() - 2)
        .map(|(i, p)| (p.distance(pos), i))
        .min_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((d, i)) = interior.filter(|(d, _)| *d <= 10.) {
        return Some((d, bend(i, false)));
    }
    // Laisser les extrémités libres pour tracer une autre flèche depuis le même lieu.
    if points.len() == 2 && points[0].lerp(points[1], 0.5).distance(pos) <= 7. {
        return Some((0., bend(1, true)));
    }
    if points[0].distance(pos).min(points.last()?.distance(pos)) < 5. {
        return None;
    }
    path(points, route)
        .windows(2)
        .enumerate()
        .map(|(i, p)| (dist_to_segment(pos, p[0], p[1]), i))
        .filter(|(d, _)| *d <= 9.)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(d, i)| (d, bend(i / carte::ARROW_STEPS + 1, true)))
}

impl Editor {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn bend_arrow(
        &mut self,
        ui: &Ui,
        me: &MapEdit,
        map: &MapProps,
        screen: impl Fn(&[f32; 2]) -> Pos2,
        pos: Pos2,
        ll: Option<[f32; 2]>,
        pressed: bool,
        now: f64,
    ) -> bool {
        if let (Some(i), Some(mut bend)) = (me.selected_arrow, me.bend) {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            let active = self.map_edit.as_mut().unwrap();
            if ui.input(|i| {
                i.key_pressed(Key::Escape) || (i.modifiers.command && i.key_pressed(Key::Z))
            }) {
                // Le raccourci sera traité par Editor::keyboard, sans toucher au document.
                return true;
            }
            bend.point = ll.filter(|_| pos.distance(bend.start) >= 3.);
            if ui.input(|i| i.pointer.primary_released()) {
                active.bend = None;
                if bend.point.is_some()
                    && map
                        .zones
                        .get(i)
                        .is_some_and(|z| z.arrow && bend.valid(z.pts.len()))
                {
                    self.checkpoint();
                    if let Some(Element {
                        kind: Kind::Map(m), ..
                    }) = self.doc.get_mut(me.id)
                    {
                        bend.apply(&mut m.zones[i].pts);
                    }
                    self.touched(now);
                }
                ui.ctx().request_repaint();
            } else if ui.input(|i| i.pointer.primary_down()) {
                active.bend = Some(bend);
            } else {
                active.bend = None;
            }
            return true;
        }
        if ll.is_none() || ui.input(|i| i.modifiers.shift) || me.drag_start.is_some() {
            return false;
        }
        let best = map
            .zones
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, z)| z.arrow)
            .filter_map(|(i, z)| {
                let pts: Vec<_> = z.pts.iter().map(&screen).collect();
                let (d, b) = target(&pts, pos, z.route)?;
                Some((i, d, b))
            })
            .min_by(|a, b| {
                let rank = |i| usize::from(Some(i) != me.selected_arrow);
                rank(a.0).cmp(&rank(b.0)).then_with(|| a.1.total_cmp(&b.1))
            });
        let Some((i, _, bend)) = best else {
            return false;
        };
        ui.ctx().set_cursor_icon(CursorIcon::Grab);
        if pressed {
            let active = self.map_edit.as_mut().unwrap();
            active.selected_arrow = Some(i);
            active.bend = Some(bend);
        }
        true
    }

    pub fn straighten_arrow(&mut self, id: u64, index: usize, now: f64) {
        let Some(Element {
            kind: Kind::Map(m),
            locked: false,
            ..
        }) = self.doc.get(id)
        else {
            return;
        };
        if !m
            .zones
            .get(index)
            .is_some_and(|z| z.arrow && z.pts.len() > 2)
        {
            return;
        }
        self.checkpoint();
        if let Some(Element {
            kind: Kind::Map(m), ..
        }) = self.doc.get_mut(id)
        {
            m.zones[index].route = false;
            let pts = &mut m.zones[index].pts;
            pts.drain(1..pts.len() - 1);
        }
        self.touched(now);
    }
}

impl MapEdit {
    pub(super) fn preview_arrow(&self) -> Option<(u64, usize)> {
        self.bend?.point?;
        Some((self.id, self.selected_arrow?))
    }

    pub(super) fn paint_arrow_controls(
        &self,
        painter: &egui::Painter,
        map: &MapProps,
        screen: impl Fn(&[f32; 2]) -> Pos2,
    ) {
        let Some(z) = self
            .selected_arrow
            .and_then(|i| map.zones.get(i))
            .filter(|z| z.arrow && z.pts.len() >= 2)
        else {
            return;
        };
        let mut pts = z.pts.clone();
        if let Some(bend) = self.bend {
            bend.apply(&mut pts);
        }
        let points: Vec<_> = pts.iter().map(screen).collect();
        if self.preview_arrow().is_some() {
            preview(painter, &points, z.color.to_egui(), z.route);
        }
        let handle = |p| {
            painter.circle(p, 7., Color32::WHITE, Stroke::new(2., theme::ORANGE));
            painter.circle_filled(p, 3., theme::ORANGE);
        };
        if points.len() == 2 {
            handle(points[0].lerp(points[1], 0.5));
        } else {
            for &p in &points[1..points.len() - 1] {
                handle(p);
            }
        }
    }
}

pub(super) fn preview(painter: &egui::Painter, points: &[Pos2], color: Color32, route: bool) {
    let line = path(points, route);
    let Some(&tip) = line.last() else {
        return;
    };
    let Some(&from) = line.iter().rev().find(|p| p.distance(tip) > 6.) else {
        return;
    };
    let dir = (tip - from).normalized();
    let base = tip - dir * 12.;
    let side = dir.rot90() * 6.;
    painter.add(egui::Shape::line(
        line.clone(),
        Stroke::new(6., Color32::WHITE),
    ));
    painter.add(egui::Shape::line(line, Stroke::new(3., color)));
    painter.add(egui::Shape::convex_polygon(
        vec![tip, base + side, base - side],
        color,
        Stroke::NONE,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, PointerButton};

    #[test]
    fn plier_ajuster_annuler_et_redresser_sur_carte_tournee() {
        let mut map = crate::ui::carte::new_element(carte::Fond::Europe);
        map.w *= 0.75;
        map.h *= 0.75;
        map.rotation = 23.;
        map.x = 100.;
        map.y = 65.;
        let id = map.id;
        let mut doc = Document::new("", 794., 1123.);
        doc.pages[0].elements.push(map.clone());
        let mut ed = Editor::new(doc, None);
        ed.canvas_rect = Rect::from_min_size(Pos2::ZERO, vec2(1150., 1040.));
        ed.zoom = 1.25;
        ed.sel = vec![id];
        let mut tool = MapEdit::new(id, MapTool::Arrow, Rgba::hex(0xFF7700));
        tool.arrow_style = carte::ArrowStyle::Echange;
        tool.dashed = true;
        ed.map_edit = Some(tool);
        let ctx = egui::Context::default();
        let view = ed.page_view(0);
        let at = |x, y| render::local_to_screen(&map, view, pos2(x, y));
        let mut time = 0.;
        let mut frame = |ed: &mut Editor, pos, button: Option<bool>, escape| {
            time += 0.4;
            let mut events = vec![Event::PointerMoved(pos)];
            if let Some(pressed) = button {
                events.push(Event::PointerButton {
                    pos,
                    pressed,
                    button: PointerButton::Primary,
                    modifiers: Modifiers::NONE,
                });
            }
            if escape {
                events.push(Event::Key {
                    key: Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                });
            }
            ctx.run_ui(
                egui::RawInput {
                    time: Some(time),
                    events,
                    ..Default::default()
                },
                |ui| {
                    ed.map_pointer(ui, pos, true, button == Some(true), false, time);
                    ed.paint_map_edit(ui, ui.painter());
                    ed.keyboard(ui, time);
                },
            )
            .textures_delta
            .clear();
        };
        let route = |doc: &Document| {
            let Kind::Map(m) = &doc.get(id).unwrap().kind else {
                unreachable!()
            };
            assert_eq!(m.zones.len(), 1);
            m.zones[0].clone()
        };
        let (start, tip) = (at(75., 155.), at(368., 150.));
        frame(&mut ed, start, Some(true), false);
        frame(&mut ed, tip, Some(false), false);
        let straight = route(&ed.doc);
        assert_eq!(straight.pts.len(), 2);
        assert_eq!(ed.map_edit.as_ref().unwrap().selected_arrow, Some(0));
        let middle = start.lerp(tip, 0.5);
        let high = at(230., 55.);
        let low = at(223., 185.);
        frame(&mut ed, middle, Some(true), false);
        frame(&mut ed, high, None, false);
        assert_eq!(ed.map_edit.as_ref().unwrap().preview_arrow(), Some((id, 0)));
        assert_eq!(route(&ed.doc), straight);
        frame(&mut ed, high, Some(false), false);
        let bent = route(&ed.doc);
        assert_eq!(bent.pts.len(), 3);
        assert_eq!(
            [bent.pts[0], bent.pts[2]],
            [straight.pts[0], straight.pts[1]]
        );
        assert!(bent.dashed && bent.style == carte::ArrowStyle::Echange);
        let saved = Document::from_json(&ed.doc.to_json()).unwrap();
        assert_eq!(route(&saved), bent);
        let Kind::Map(m) = &saved.get(id).unwrap().kind else {
            unreachable!()
        };
        let proj = carte::Proj::new(m.view(), map.w, map.h);
        let project = |p: &[f32; 2]| {
            let [x, y] = proj.fwd(p[0], p[1]);
            at(x, y)
        };
        assert!(project(&bent.pts[1]).distance(high) < 0.01);

        // Attraper une courbe existante, même sans sélection, et réutiliser son point.
        ed.map_edit.as_mut().unwrap().selected_arrow = None;
        frame(&mut ed, high, Some(true), false);
        frame(&mut ed, low, None, false);
        frame(&mut ed, low, Some(false), false);
        let moved = route(&ed.doc);
        assert_eq!(moved.pts.len(), 3);
        assert!(project(&moved.pts[1]).distance(low) < 0.01);
        ed.undo(10.);
        assert_eq!(route(&ed.doc), bent);
        ed.redo(11.);
        assert_eq!(route(&ed.doc), moved);

        // Un second virage doit s’insérer dans le bon tronçon.
        let line = path(
            &moved.pts.iter().map(project).collect::<Vec<_>>(),
            moved.route,
        );
        let p = line[carte::ARROW_STEPS * 3 / 2];
        frame(&mut ed, p, Some(true), false);
        frame(&mut ed, high, None, false);
        frame(&mut ed, high, None, true);
        frame(&mut ed, high, Some(false), false);
        assert_eq!(route(&ed.doc), moved);
        let turn = at(310., 93.);
        frame(&mut ed, p, Some(true), false);
        frame(&mut ed, turn, Some(false), false);
        let multi = route(&ed.doc);
        assert_eq!(multi.pts.len(), 4);
        assert_eq!(multi.pts[1], moved.pts[1]);
        assert!(project(&multi.pts[2]).distance(turn) < 0.01);
        ed.straighten_arrow(id, 0, 13.);
        assert_eq!(route(&ed.doc), straight);
        ed.undo(14.);
        assert_eq!(route(&ed.doc), multi);
    }

    #[test]
    fn trajectoires_exportables_pour_tous_les_styles() {
        for style in carte::ArrowStyle::ALL {
            let mut svg = String::from(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="500" height="210">"#,
            );
            let points = [[10., 170.], [165., 38.], [290., 145.], [458., 62.]];
            carte::arrow_svg(&mut svg, &points, Rgba::hex(0xFF7700), style, false);
            svg.push_str("</svg>");
            let img = crate::art::rasterize(&svg, 500).unwrap();
            for [x, y] in points {
                assert!(
                    img.pixels().iter().enumerate().any(|(i, c)| {
                        (i % 500).abs_diff(x as usize) < 8
                            && (i / 500).abs_diff(y as usize) < 8
                            && c.a() > 100
                    }),
                    "{style:?} / {x}, {y}"
                );
            }
        }
    }

    #[test]
    fn courber_et_redresser_depuis_la_liste_des_fleches() {
        let ctx = egui::Context::default();
        crate::fonts::FontBook::install(&ctx);
        theme::apply(&ctx);
        let mut art = ArtCache::default();
        let mut panel = crate::ui::carte::State::default();
        let mut doc = Document::new("", 794., 1123.);
        let map = crate::ui::carte::demo("guerre");
        let id = map.id;
        doc.pages[0].elements.push(map);
        let mut ed = Editor::new(doc, None);
        ed.sel = vec![id];
        let before = ed.doc.to_json();
        let mut time = 0.;
        let mut frame = |ed: &mut Editor, events| {
            time += 0.12;
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800., 3200.))),
                    time: Some(time),
                    events,
                    ..Default::default()
                },
                |ui| {
                    ui.set_width(264.);
                    crate::ui::carte::panel(ui, &mut panel, ed, &mut art, time);
                },
            );
            output.textures_delta.clear();
            output.shapes
        };
        let mut click = |ed: &mut Editor, label: &str, occurrence| {
            for _ in 0..3 {
                frame(ed, vec![]);
            }
            let pos = frame(ed, vec![])
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.job.text == label => {
                        Some(t.pos + t.galley.size() * 0.5)
                    }
                    _ => None,
                })
                .nth(occurrence)
                .unwrap_or_else(|| panic!("Bouton absent {label}"));
            let mouse = |pressed| Event::PointerButton {
                pos,
                pressed,
                button: PointerButton::Primary,
                modifiers: Modifiers::NONE,
            };
            frame(ed, vec![Event::PointerMoved(pos), mouse(true)]);
            frame(ed, vec![mouse(false)]);
        };
        click(&mut ed, "Courber", 1);
        assert_eq!(ed.map_edit.as_ref().unwrap().selected_arrow, Some(1));
        assert_eq!(ed.doc.to_json(), before);
        click(&mut ed, "Redresser", 0);
        let Kind::Map(m) = &ed.doc.get(id).unwrap().kind else {
            unreachable!()
        };
        assert_eq!(m.zones[0].pts.len(), 3);
        assert_eq!(m.zones[1].pts.len(), 2);
        click(&mut ed, "Terminé", 0);
        assert_eq!(ed.map_edit.as_ref().unwrap().selected_arrow, None);
        ed.undo(8.);
        assert_eq!(ed.doc.to_json(), before);
    }
}

impl MapEdit {
    pub(super) fn add_vertex(&mut self, point: [f32; 2]) {
        if self.tool == MapTool::Arrow
            && self.arrow_path != ArrowPath::Route
            && self.draft.len() >= 2
        {
            self.draft.truncate(1);
        }
        self.draft.push(point);
    }

    pub(super) fn trajectory(
        &self,
        proj: &carte::Proj,
        w: f32,
        h: f32,
        next: Option<[f32; 2]>,
    ) -> Vec<[f32; 2]> {
        let mut pts = self.draft.clone();
        pts.extend(next);
        if self.tool == MapTool::Arrow && self.arrow_path == ArrowPath::Rounded && pts.len() == 2 {
            let [x, y] = proj.fwd(pts[0][0], pts[0][1]);
            let [u, v] = proj.fwd(pts[1][0], pts[1][1]);
            let mid = pos2((x + u) * 0.5, (y + v) * 0.5);
            let normal = vec2(v - y, x - u) * 0.23;
            let bounds = Rect::from_min_size(Pos2::ZERO, vec2(w, h));
            let handle = if bounds.contains(mid + normal) {
                mid + normal
            } else {
                bounds.clamp(mid - normal)
            };
            pts.insert(1, proj.inv(handle.x, handle.y));
        }
        pts
    }
}

impl Editor {
    pub(super) fn arrow_popover(&mut self, ui: &Ui, now: f64) {
        use crate::ui::widgets;
        use egui_phosphor::regular as ph;
        let Some(me) = self
            .map_edit
            .as_mut()
            .filter(|me| me.tool == MapTool::Arrow)
        else {
            return;
        };
        let mut finish = false;
        let mut close = false;
        let selected = me.selected_arrow.is_some();
        let canvas = self.canvas_rect;
        egui::Area::new(Id::new(("map-route",me.id)))
            .order(egui::Order::Foreground)
            .default_pos(pos2((canvas.center().x-154.).max(canvas.left()),canvas.top()+10.))
            .constrain_to(canvas)
            .movable(true)
            .show(ui.ctx(), |ui|{
                egui::Frame::popup(ui.style()).corner_radius(14).inner_margin(12).show(ui,|ui|{
                    ui.set_width(298.);
                    ui.spacing_mut().item_spacing=vec2(5.,5.);
                    ui.horizontal(|ui|{
                        ui.label(egui::RichText::new(ph::DOTS_SIX_VERTICAL).color(theme::MUTED).size(17.));
                        ui.label(egui::RichText::new("Tracé de la flèche").font(theme::semibold(14.)).color(theme::INK));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                            close=widgets::icon_btn(ui,ph::X,"Quitter le tracé",false).clicked();
                        });
                    });
                    if selected {
                        ui.label("Déplace les points orange ou tire sur un segment pour ajouter une étape.");
                    } else {
                        ui.horizontal(|ui|{
                            for (mode,label,icon) in [
                                (ArrowPath::Simple,"Simple",ph::ARROW_UP_RIGHT),
                                (ArrowPath::Rounded,"Arrondie",ph::ARROW_BEND_UP_RIGHT),
                                (ArrowPath::Route,"Itinéraire",ph::PATH),
                            ] {
                                let active=mode==me.arrow_path;
                                let text=egui::RichText::new(format!("{icon}  {label}")).font(theme::semibold(12.)).color(if active{theme::ORANGE_DARK}else{theme::INK2});
                                let button=egui::Button::new(text).fill(if active{theme::ORANGE_WASH}else{theme::PAPER2}).corner_radius(9);
                                if ui.add_enabled_ui(me.draft.len()<=2||mode==ArrowPath::Route,|ui|ui.add_sized([95.,32.],button)).inner.clicked(){
                                    me.arrow_path=mode;
                                }
                            }
                        });
                        let hint=match me.arrow_path {
                            ArrowPath::Route=>"Clique à chaque changement de direction.",
                            ArrowPath::Rounded=>"Place les deux extrémités pour créer une courbe.",
                            ArrowPath::Simple=>"Clique au départ puis à l’arrivée, ou fais glisser.",
                        };
                        ui.label(egui::RichText::new(hint).font(theme::body(12.)).color(theme::INK2));
                    }
                    ui.horizontal(|ui|{
                        if !selected {
                            ui.add_enabled_ui(!me.draft.is_empty(),|ui|{
                                if widgets::icon_btn(ui,ph::ARROW_COUNTER_CLOCKWISE,"Retirer le dernier point",false).clicked(){me.draft.pop();}
                            });
                            let n=me.draft.len();
                            ui.label(format!("{n} point{}", if n>1{"s"}else{""}));
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                            ui.add_enabled_ui(selected||me.draft.len()>=2,|ui|{
                                finish=widgets::primary(ui,ph::CHECK,"Terminer la flèche").clicked();
                            });
                        });
                    });
                });
            });
        if finish && !selected {
            self.finish_map_path(now);
        }
        if close || finish {
            self.map_edit = None;
        }
    }
}

#[test]
fn paths_keep_waypoints_after_save_and_undo() {
    let map = crate::ui::carte::new_element(carte::Fond::Europe);
    let id = map.id;
    let mut doc = Document::new("Carte", 794., 1123.);
    doc.pages[0].elements.push(map);
    let mut ed = Editor::new(doc, None);
    for (mode, count) in [
        (ArrowPath::Simple, 2),
        (ArrowPath::Rounded, 3),
        (ArrowPath::Route, 4),
    ] {
        let mut tool = MapEdit::new(id, MapTool::Arrow, Rgba::hex(0xff5500));
        tool.arrow_path = mode;
        for point in [[2., 46.], [3., 47.], [6., 46.], [10., 43.]] {
            tool.add_vertex(point);
        }
        ed.map_edit = Some(tool);
        ed.finish_map_path(1.);
        let saved = Document::from_json(&ed.doc.to_json()).unwrap();
        let Kind::Map(m) = &saved.get(id).unwrap().kind else {
            panic!()
        };
        let arrow = m.zones.last().unwrap();
        assert_eq!(arrow.pts.len(), count);
        assert_eq!(arrow.route, mode == ArrowPath::Route);
        assert_eq!(arrow.pts[0], [2., 46.]);
        assert_eq!(arrow.pts[count - 1], [10., 43.]);
        let points = carte::arrow_path(&arrow.pts, arrow.route);
        if arrow.route {
            assert_eq!(points[carte::ARROW_STEPS / 2], [2.5, 46.5]);
            assert_eq!(points[2 * carte::ARROW_STEPS], [6., 46.]);
        }
        ed.undo(2.);
        assert!(matches!(&ed.doc.get(id).unwrap().kind,Kind::Map(m) if m.zones.is_empty()));
    }
}

#[test]
fn popup_route_clicks_keep_draft_until_validation() {
    use egui::{Event, PointerButton};
    let ctx = egui::Context::default();
    crate::fonts::FontBook::install(&ctx);
    theme::apply(&ctx);
    let mut doc = Document::new("Itinéraire", 800., 800.);
    let mut element = crate::ui::carte::new_element(carte::Fond::Europe);
    element.x = 100.;
    element.y = 340.;
    element.w = 600.;
    element.h = 365.;
    let id = element.id;
    doc.pages[0].elements.push(element.clone());
    let mut ed = Editor::new(doc, None);
    ed.sel = vec![id];
    ed.map_edit = Some(MapEdit::new(id, MapTool::Arrow, Rgba::hex(0xff6600)));
    let mut art = ArtCache::default();
    let mut time = 0.;
    let mut frame = |ed: &mut Editor, events| {
        time += 0.24;
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1050., 950.))),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ui| ed.canvas(ui, &mut art),
        );
        out.textures_delta.clear();
        out.shapes
    };
    let mut click = |ed: &mut Editor, label: &str, pt: Pos2| {
        for _ in 0..3 {
            frame(ed, vec![]);
        }
        let pos = if label.is_empty() {
            render::local_to_screen(&element, ed.page_view(0), pt)
        } else {
            frame(ed, vec![])
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.job.text.contains(label) => {
                        Some(t.pos + t.galley.size() * 0.5)
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("Bouton absent {label}"))
        };
        let mouse = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            modifiers: Modifiers::NONE,
            pressed,
        };
        frame(ed, vec![Event::PointerMoved(pos), mouse(true)]);
        frame(ed, vec![mouse(false)]);
    };
    click(&mut ed, "Itinéraire", Pos2::ZERO);
    assert_eq!(ed.map_edit.as_ref().unwrap().arrow_path, ArrowPath::Route);
    for pt in [
        pos2(20., 40.),
        pos2(150., 130.),
        pos2(310., 110.),
        pos2(385., 290.),
    ] {
        click(&mut ed, "", pt);
    }
    assert_eq!(ed.map_edit.as_ref().unwrap().draft.len(), 4);
    assert!(matches!(&ed.doc.get(id).unwrap().kind,Kind::Map(m) if m.zones.is_empty()));
    click(&mut ed, "Terminer la flèche", Pos2::ZERO);
    assert!(ed.map_edit.is_none());
    assert!(
        matches!(&ed.doc.get(id).unwrap().kind,Kind::Map(m) if m.zones.len()==1 && m.zones[0].route && m.zones[0].pts.len()==4)
    );
}
