//! L'éditeur : document, historique, sélection et toile interactive.

mod calculation;
mod map_arrows;

use crate::art::ArtCache;
use crate::lang::{self, Issue};
use crate::model::*;
use crate::motion;
use crate::render::{self, Opts, View};
use crate::text::{self, Mode};
use crate::theme;
use egui::emath::Rot2;
use egui::{
    pos2, vec2, Align2, Color32, CursorIcon, Id, Key, Modifiers, Pos2, Rect, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::Arc;

const GAP: f32 = 64.0;
const PAD: f32 = 56.0;
const HANDLE: f32 = 9.0;
const SNAP_PX: f32 = 6.0;
const MAX_HISTORY: usize = 120;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Handle {
    N,
    S,
    E,
    W,
    NE,
    NW,
    SE,
    SW,
    Rotate,
    LineA,
    LineB,
}

impl Handle {
    fn signs(self) -> (f32, f32) {
        match self {
            Handle::N => (0.0, -1.0),
            Handle::S => (0.0, 1.0),
            Handle::E => (1.0, 0.0),
            Handle::W => (-1.0, 0.0),
            Handle::NE => (1.0, -1.0),
            Handle::NW => (-1.0, -1.0),
            Handle::SE => (1.0, 1.0),
            Handle::SW => (-1.0, 1.0),
            _ => (0.0, 0.0),
        }
    }
    fn corner(self) -> bool {
        matches!(self, Handle::NE | Handle::NW | Handle::SE | Handle::SW)
    }
    fn cursor(self, rotation: f32) -> CursorIcon {
        if self == Handle::Rotate {
            return CursorIcon::Grab;
        }
        if matches!(self, Handle::LineA | Handle::LineB) {
            return CursorIcon::Crosshair;
        }
        let (sx, sy) = self.signs();
        let a = (sy.atan2(sx).to_degrees() + rotation).rem_euclid(180.0);
        if !(22.5..157.5).contains(&a) {
            CursorIcon::ResizeHorizontal
        } else if a < 67.5 {
            CursorIcon::ResizeNwSe
        } else if a < 112.5 {
            CursorIcon::ResizeVertical
        } else {
            CursorIcon::ResizeNeSw
        }
    }
}

enum Drag {
    Move {
        start: Pos2,
        orig: Vec<(u64, f32, f32)>,
        page: usize,
        moved: bool,
    },
    Resize {
        handle: Handle,
        orig: Vec<Element>,
        group: Rect,
        page: usize,
    },
    Rotate {
        id: u64,
        center: Pos2,
        start_angle: f32,
        orig: f32,
        page: usize,
    },
    LineEnd {
        id: u64,
        end_b: bool,
        page: usize,
    },
    Marquee {
        page: usize,
        start: Pos2,
        cur: Pos2,
    },
    Pan {
        last: Pos2,
    },
    /// Mode Document : un bloc du fil glissé vers une autre place (`grab` : prise dans le bloc,
    /// en px de page).
    Reorder {
        id: u64,
        grab: Vec2,
        start: Pos2,
        cur: Pos2,
        moved: bool,
    },
}

/// Où tombe un bloc glissé dans le fil : page, hauteur du trait d'insertion, et le bloc devant
/// lequel il se range (`None` : tout à la fin).
struct DropSlot {
    page: usize,
    y: f32,
    before: Option<u64>,
    /// Entre deux blocs côte à côte : trait vertical (x, haut, bas) au lieu d'horizontal.
    colonne: Option<(f32, f32, f32)>,
}

#[derive(Clone, Copy)]
enum Guide {
    V(f32),
    H(f32),
}

#[derive(Default)]
pub struct Review {
    /// Élément révélé → instant de la révélation (pour l'animation).
    pub revealed: HashMap<u64, f64>,
    pub practice: Option<Practice>,
}

#[derive(Default)]
pub struct Practice {
    pub ids: Vec<u64>,
    pub index: usize,
    pub missed: Vec<u64>,
}

impl Review {
    pub fn current(&self) -> Option<u64> {
        let s = self.practice.as_ref()?;
        s.ids.get(s.index).copied()
    }

    pub fn grade(&mut self, known: bool) -> Option<u64> {
        let id = self.current()?;
        if self.revealed.remove(&id).is_none() {
            return Some(id);
        }
        let s = self.practice.as_mut()?;
        if !known {
            s.missed.push(id);
        }
        s.index += 1;
        self.current()
    }

    pub fn retry(&mut self) -> Option<u64> {
        let s = self.practice.as_mut()?;
        if !s.missed.is_empty() {
            s.ids = std::mem::take(&mut s.missed);
        }
        s.index = 0;
        self.revealed.clear();
        self.current()
    }
}

pub struct ContextTarget {
    pub id: u64,
    pub issue: Option<Issue>,
    pub formula: Option<String>,
    /// Nom de lieu sous le clic droit (« Paris », « Empire romain ») : propose sa carte.
    pub place: Option<String>,
}

/// Où placer le curseur quand un paragraphe prend la main (mode Document).
#[derive(Clone, Copy, Debug)]
pub enum Caret {
    Index(usize),
    /// Point de l'écran (clic) : le caractère le plus proche.
    Pos(Pos2),
}

pub struct Editor {
    pub doc: Document,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    pub last_change: f64,
    undo: Vec<Document>,
    redo: Vec<Document>,
    pub sel: Vec<u64>,
    pub page: usize,
    pub zoom: f32,
    pub scroll: Vec2,
    pub fit_pending: bool,
    fitted_zoom: Option<f32>,
    height_keys: HashMap<u64, (u64, f32)>,
    drag: Option<Drag>,
    pub editing: Option<u64>,
    edit_before: Option<String>,
    guides: Vec<(usize, Guide)>,
    clipboard: Vec<Element>,
    pub style_clip: Option<Element>,
    pub tools: crate::ui::atelier::Tools,
    pub issues: HashMap<u64, Arc<Vec<Issue>>>,
    issue_keys: HashMap<u64, (u64, u64, bool, bool)>,
    pub review: Option<Review>,
    pub mask_tool: bool,
    mask_start: Option<(usize, Pos2)>,
    pub context: Option<ContextTarget>,
    pub spell: bool,
    pub grammar: bool,
    pub canvas_rect: Rect,
    pub scroll_to: Option<u64>,
    pub toast: Option<String>,
    /// Double-clic sur une formule : l'application ouvre l'éditeur de formules.
    pub math_request: Option<u64>,
    /// Une fenêtre (éditeur de formules…) a la main sur le clavier.
    pub keyboard_blocked: bool,
    /// Mode Document : empreinte de la dernière remise en page.
    pub flow_key: u64,
    pub pending_caret: Option<Caret>,
    /// Ligne du curseur et nombre de lignes du paragraphe en cours (flèches haut / bas).
    pub edit_rows: (usize, usize),
    /// Image à insérer (graphique d'une formule…) : l'application la reçoit et la place.
    pub insert_image: Option<Vec<u8>>,
    pub open_page_style: bool,
    /// Carte en cours de modification à la souris (placer, colorier, dessiner une zone).
    pub map_edit: Option<MapEdit>,
    /// Mode Stylet (tablette graphique) : outil, couleur, trait en cours.
    pub ink: InkMode,
    /// Circuit sélectionné en cours de modification (outil, pièce choisie, fil en cours).
    pub circuit_edit: Option<crate::ui::circuit::Edit>,
    /// Poignée d'un outil de sciences en cours de glissement.
    pub science_drag: Option<crate::ui::sciences::Glisse>,
    /// Programme dont le code est en cours de saisie, et la fiche avant la frappe (historique).
    pub code_editing: Option<u64>,
    pub code_before: Option<Document>,
    /// Frise où un clic ajoute un jalon (outil « Jalon au clic »).
    pub frise_pick: Option<u64>,
    /// Captures : bloc n° k du fil glissé devant le bloc n° `to` (lâché si `true`).
    pub demo_glisser: Option<(usize, usize, bool)>,
    /// Barre « Rechercher dans la fiche » (Ctrl+F), ouverte.
    pub find: Option<crate::ui::find::Bar>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InkTool {
    Pen,
    Highlighter,
    Eraser,
}

pub struct InkMode {
    pub on: bool,
    pub tool: InkTool,
    pub pen_color: Rgba,
    pub pen_width: f32,
    pub hl_color: Rgba,
    pub hl_width: f32,
    /// Dernière pression lue sur le stylet (0..1), `None` à la souris.
    pub pressure: Option<f32>,
    /// Un stylet a déjà été vu (on le propose une fois).
    pub pen_seen: bool,
    live: Option<LiveStroke>,
}

struct LiveStroke {
    page: usize,
    pts: Vec<[f32; 3]>,
    last: (Pos2, f64),
    /// Pression simulée (souris) : suit la vitesse, lissée.
    sim: f32,
    erased: bool,
}

impl Default for InkMode {
    fn default() -> Self {
        Self {
            on: false,
            tool: InkTool::Pen,
            pen_color: Rgba::hex(0x1A1512),
            pen_width: 3.0,
            hl_color: Rgba::hex(0xFFE14D),
            hl_width: 18.0,
            pressure: None,
            pen_seen: false,
            live: None,
        }
    }
}

impl InkMode {
    pub fn drawing(&self) -> bool {
        self.live.is_some()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MapTool {
    Point,
    Colour,
    Zone,
    /// Flèche de déplacement (invasion, migration, route).
    Arrow,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ArrowPath {
    #[default]
    Simple,
    Rounded,
    Route,
}

#[derive(Clone, Debug)]
pub struct MapEdit {
    pub id: u64,
    pub tool: MapTool,
    pub color: Rgba,
    /// Zone en cours : sommets (longitude, latitude).
    pub draft: Vec<[f32; 2]>,
    drag_start: Option<Pos2>,
    pub selected_arrow: Option<usize>,
    bend: Option<map_arrows::Bend>,
    pub symbol: crate::carte::Symbol,
    pub pattern: crate::carte::Pattern,
    pub dashed: bool,
    pub arrow_style: crate::carte::ArrowStyle,
    pub arrow_path: ArrowPath,
}

impl MapEdit {
    pub fn new(id: u64, tool: MapTool, color: Rgba) -> Self {
        Self {
            id,
            tool,
            color,
            draft: Vec::new(),
            drag_start: None,
            selected_arrow: None,
            bend: None,
            symbol: Default::default(),
            pattern: Default::default(),
            dashed: false,
            arrow_style: Default::default(),
            arrow_path: ArrowPath::Simple,
        }
    }
}

fn hash_str(s: &str) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

impl Editor {
    pub fn new(doc: Document, path: Option<PathBuf>) -> Self {
        Self {
            doc,
            path,
            dirty: false,
            last_change: 0.0,
            undo: Vec::new(),
            redo: Vec::new(),
            sel: Vec::new(),
            page: 0,
            zoom: 1.0,
            scroll: Vec2::ZERO,
            fit_pending: true,
            fitted_zoom: None,
            height_keys: HashMap::new(),
            drag: None,
            editing: None,
            edit_before: None,
            guides: Vec::new(),
            clipboard: Vec::new(),
            style_clip: None,
            tools: Default::default(),
            issues: HashMap::new(),
            issue_keys: HashMap::new(),
            review: None,
            mask_tool: false,
            mask_start: None,
            context: None,
            spell: true,
            grammar: true,
            canvas_rect: Rect::NOTHING,
            scroll_to: None,
            toast: None,
            math_request: None,
            insert_image: None,
            open_page_style: false,
            map_edit: None,
            circuit_edit: None,
            science_drag: None,
            code_editing: None,
            code_before: None,
            frise_pick: None,
            demo_glisser: None,
            ink: InkMode::default(),
            keyboard_blocked: false,
            flow_key: 0,
            pending_caret: None,
            edit_rows: (0, 1),
            find: None,
        }
    }

    // ---------- Historique ----------

    /// À appeler juste avant une modification.
    pub fn checkpoint(&mut self) {
        self.undo.push(self.doc.clone());
        if self.undo.len() > MAX_HISTORY {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    /// Range dans l'historique un état pris avant une longue modification (frappe de code…).
    pub fn push_undo(&mut self, before: Document) {
        self.undo.push(before);
        if self.undo.len() > MAX_HISTORY {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    pub fn touched(&mut self, now: f64) {
        self.dirty = true;
        self.last_change = now;
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty() || self.editing.is_some()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo(&mut self, now: f64) {
        self.finish_editing(now);
        crate::ui::code::finish(self, now);
        if let Some(prev) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.doc, prev));
            self.after_history(now);
        }
    }
    pub fn redo(&mut self, now: f64) {
        self.finish_editing(now);
        crate::ui::code::finish(self, now);
        if let Some(next) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.doc, next));
            self.after_history(now);
        }
    }
    fn after_history(&mut self, now: f64) {
        if let Some(me) = &mut self.map_edit {
            me.bend = None;
            me.drag_start = None;
            if let Some(i) = me.selected_arrow {
                if !matches!(self.doc.get(me.id).map(|e| &e.kind), Some(Kind::Map(m)) if m.zones.get(i).is_some_and(|z| z.arrow))
                {
                    me.selected_arrow = None;
                }
            }
        }
        self.sel.retain(|id| self.doc.locate(*id).is_some());
        self.page = self.page.min(self.doc.pages.len().saturating_sub(1));
        self.touched(now);
    }

    // ---------- Sélection ----------

    pub fn selected(&self) -> Vec<&Element> {
        self.sel.iter().filter_map(|id| self.doc.get(*id)).collect()
    }

    pub fn first_selected(&self) -> Option<&Element> {
        self.sel.first().and_then(|id| self.doc.get(*id))
    }

    /// Applique une modification à tous les éléments sélectionnés (avec historique).
    pub fn edit_selected(&mut self, now: f64, mut f: impl FnMut(&mut Element)) {
        if self.sel.is_empty() {
            return;
        }
        if self.editing.is_none() {
            self.checkpoint();
        }
        for id in self.sel.clone() {
            if let Some(e) = self.doc.get_mut(id) {
                f(e);
            }
        }
        self.touched(now);
    }

    /// Mode Document : un texte, une formule ou une image s'insère dans le fil, après le
    /// paragraphe en cours (ou à l'endroit du lâcher). Rend l'élément s'il doit flotter.
    fn flow_insert(&mut self, mut e: Element, at: Option<Pos2>, now: f64) -> Option<Element> {
        if !self.flow_mode()
            || !matches!(
                e.kind,
                Kind::Text(_)
                    | Kind::Math(_)
                    | Kind::Image(_)
                    | Kind::Map(_)
                    | Kind::Geometry(_)
                    | Kind::Circuit(_)
                    | Kind::Code(_)
                    | Kind::Frise(_)
                    | Kind::Science(_)
            )
        {
            return Some(e);
        }
        // Avant tout, où va-t-il ? (la fin de saisie oublierait le paragraphe en cours)
        let mut before: Option<u64> = None;
        let anchor = match at.and_then(|p| {
            self.page_at(p)
                .map(|pi| (pi, self.page_view(pi).to_page(p)))
        }) {
            Some((pi, pp)) => {
                let flow: Vec<&Element> = self.doc.pages[pi]
                    .elements
                    .iter()
                    .filter(|x| x.flow)
                    .collect();
                match flow
                    .iter()
                    .filter(|x| x.y + x.h * 0.5 <= pp.y)
                    .max_by(|a, b| a.y.total_cmp(&b.y))
                {
                    Some(x) => Some(x.id),
                    None => {
                        before = flow.first().map(|x| x.id);
                        None
                    }
                }
            }
            None => self
                .editing
                .or_else(|| {
                    self.sel
                        .iter()
                        .copied()
                        .find(|id| self.doc.get(*id).is_some_and(|x| x.flow))
                })
                .or_else(|| {
                    self.doc
                        .pages
                        .iter()
                        .flat_map(|p| p.elements.iter())
                        .filter(|x| x.flow)
                        .last()
                        .map(|x| x.id)
                }),
        };
        self.finish_editing(now);
        self.checkpoint();
        e.flow = true;
        e.rotation = 0.0;
        if let Kind::Text(t) = &e.kind {
            let key = match &t.label {
                Some(l) if crate::ui::presets::BOXES.iter().any(|b| &b.label == l) => {
                    format!("box:{l}")
                }
                _ => crate::docflow::guess_style(t).to_string(),
            };
            if key != "encadre" && !key.starts_with("box:") {
                crate::docflow::apply_style(&mut e, &key);
            } else {
                e.para = Some(key);
            }
        }
        let id = e.id;
        let text_len = match &e.kind {
            Kind::Text(t) => Some(t.text.chars().count()),
            _ => None,
        };
        match (anchor, before) {
            (Some(a), _) => crate::docflow::insert_after(&mut self.doc, a, e),
            (None, Some(b)) => {
                if let Some((pi, ei)) = self.doc.locate(b) {
                    self.doc.pages[pi].elements.insert(ei, e);
                }
            }
            (None, None) => crate::docflow::insert_after(&mut self.doc, u64::MAX, e),
        }
        self.sel = vec![id];
        self.touched(now);
        if let Some(n) = text_len {
            self.start_editing(id);
            self.pending_caret = Some(Caret::Index(n));
        }
        None
    }

    /// Ajoute un élément au centre de la vue, sur la page active.
    pub fn add(&mut self, e: Element, now: f64) {
        let Some(mut e) = self.flow_insert(e, None, now) else {
            return;
        };
        self.finish_editing(now);
        self.checkpoint();
        let mut c = if self.canvas_rect.is_positive() {
            let view = self.page_view(self.page);
            let pr = self.page_rect(self.page).intersect(self.canvas_rect);
            view.to_page(if pr.is_positive() {
                pr.center()
            } else {
                self.canvas_rect.center()
            })
        } else {
            pos2(self.doc.width * 0.5, self.doc.height * 0.4)
        };
        c.x = c.x.clamp(
            e.w.abs() * 0.5,
            (self.doc.width - e.w.abs() * 0.5).max(e.w.abs() * 0.5),
        );
        c.y = c.y.clamp(
            e.h.abs() * 0.5 + 20.0,
            (self.doc.height - e.h.abs() * 0.5 - 20.0).max(e.h.abs() * 0.5 + 20.0),
        );
        // Décale légèrement les ajouts successifs pour ne pas les empiler.
        let n = self.doc.pages[self.page]
            .elements
            .iter()
            .filter(|o| (o.center() - c).length() < 40.0)
            .count();
        e.x = c.x - e.w * 0.5 + n as f32 * 18.0;
        e.y = c.y - e.h * 0.5 + n as f32 * 18.0;
        let id = e.id;
        let is_plain_text = matches!(&e.kind, Kind::Text(t) if t.text.is_empty());
        self.doc.pages[self.page].elements.push(e);
        self.sel = vec![id];
        self.touched(now);
        if is_plain_text {
            self.start_editing(id);
        }
    }

    /// Une composition se place d'un seul geste, même si elle nécessite une nouvelle page.
    pub fn add_composition(&mut self, mut elements: Vec<Element>, at: Option<Pos2>, now: f64) {
        if self.flow_mode() || elements.is_empty() {
            return;
        }
        let target = match at {
            Some(p) => {
                let Some(i) = self.page_at(p) else { return };
                Some((i, self.page_view(i).to_page(p)))
            }
            None => None,
        };
        let bounds = |els: &[Element]| els.iter().map(Element::bounds).reduce(Rect::union).unwrap();
        let size = bounds(&elements).size();
        let w = self.doc.width;
        let h = self.doc.height;
        let margin = 44.0_f32.min(w.min(h) * 0.1);
        let k = ((w - 2.0 * margin) / size.x)
            .min((h - 2.0 * margin) / size.y)
            .min(1.0);
        if k < 1.0 {
            for e in &mut elements {
                scale_about(e, &e.clone(), Pos2::ZERO, k);
            }
        }
        let rect = bounds(&elements);
        self.finish_editing(now);
        self.checkpoint();
        let origin = if let Some((i, p)) = target {
            self.page = i;
            let max = pos2(
                (w - rect.width() - 5.0).max(5.0),
                (h - rect.height() - 5.0).max(5.0),
            );
            (p - rect.size() * 0.5).clamp(pos2(5.0, 5.0), max)
        } else {
            let page = &self.doc.pages[self.page];
            let mut y = page
                .elements
                .iter()
                .map(|e| e.bounds().bottom() + 22.0)
                .fold(margin, f32::max);
            if y + rect.height() > h - margin + 1.0 && !page.elements.is_empty() {
                let next = Page::new(page.background, page.paper);
                self.page += 1;
                self.doc.pages.insert(self.page, next);
                self.toast = Some("Page pleine · bloc ajouté sur la page suivante".into());
                y = margin;
            }
            pos2((w - rect.width()) * 0.5, y)
        };
        let d = origin - rect.min;
        let group = (elements.len() > 1).then(new_id);
        for e in &mut elements {
            e.x += d.x;
            e.y += d.y;
            e.id = new_id();
            e.group = group;
        }
        self.sel = elements.iter().map(|e| e.id).collect();
        if at.is_none() {
            self.scroll_to = self.sel.first().copied();
        }
        self.doc.pages[self.page].elements.extend(elements);
        self.touched(now);
    }

    /// Pose un élément glissé depuis la bibliothèque à l'endroit du lâcher.
    pub fn add_at(&mut self, e: Element, screen: Pos2, now: f64) {
        let Some(mut e) = self.flow_insert(e, Some(screen), now) else {
            return;
        };
        let Some(pi) = self.page_at(screen) else {
            self.add(e, now);
            return;
        };
        self.page = pi;
        let p = self.page_view(pi).to_page(screen);
        self.finish_editing(now);
        self.checkpoint();
        e.x = p.x - e.w * 0.5;
        e.y = p.y - e.h * 0.5;
        let id = e.id;
        self.doc.pages[pi].elements.push(e);
        self.sel = vec![id];
        self.touched(now);
    }

    pub fn delete_selected(&mut self, now: f64) {
        if self.sel.is_empty() {
            return;
        }
        self.finish_editing(now);
        let ids: HashSet<u64> = self.sel.iter().copied().collect();
        if !self
            .doc
            .pages
            .iter()
            .flat_map(|p| &p.elements)
            .any(|e| ids.contains(&e.id) && !e.locked)
        {
            self.toast =
                Some("Cet élément est verrouillé : déverrouille-le pour le supprimer.".into());
            return;
        }
        self.checkpoint();
        self.sel.clear();
        for p in &mut self.doc.pages {
            p.elements.retain(|e| !ids.contains(&e.id) || e.locked);
        }
        self.doc.gc_images();
        self.touched(now);
    }

    fn members(&self, pi: usize, id: u64) -> Vec<u64> {
        let page = &self.doc.pages[pi];
        match page.find(id).and_then(|e| e.group) {
            Some(g) => page
                .elements
                .iter()
                .filter(|e| e.group == Some(g))
                .map(|e| e.id)
                .collect(),
            None => vec![id],
        }
    }

    pub fn is_group(&self) -> bool {
        self.sel.len() > 1
            && self
                .first_selected()
                .and_then(|e| e.group)
                .is_some_and(|g| self.selected().iter().all(|e| e.group == Some(g)))
    }

    pub fn set_group(&mut self, group: bool, now: f64) {
        if self.flow_mode()
            || self.editing.is_some()
            || self.sel.len() < 2
            || self.selected().iter().any(|e| e.locked)
        {
            return;
        }
        if self.is_group() == group {
            return;
        }
        let id = group.then(new_id);
        self.edit_selected(now, |e| {
            e.group = id;
            e.table_row = None;
            e.flow = false;
        });
    }

    pub fn duplicate_selected(&mut self, now: f64) {
        if self.sel.is_empty() {
            return;
        }
        self.finish_editing(now);
        self.checkpoint();
        let mut new_sel = Vec::new();
        let mut groups = HashMap::new();
        for id in self.sel.clone() {
            if let Some((pi, ei)) = self.doc.locate(id) {
                let mut c = self.doc.pages[pi].elements[ei].clone();
                renew_ids(&mut c, &mut groups);
                c.x += 20.0;
                c.y += 20.0;
                c.locked = false;
                new_sel.push(c.id);
                self.doc.pages[pi].elements.push(c);
            }
        }
        self.sel = new_sel;
        self.touched(now);
    }

    pub fn copy(&mut self) {
        self.clipboard = self.selected().into_iter().cloned().collect();
    }

    pub fn has_clipboard(&self) -> bool {
        !self.clipboard.is_empty()
    }

    pub fn paste(&mut self, now: f64) -> bool {
        if self.clipboard.is_empty() {
            return false;
        }
        self.finish_editing(now);
        self.checkpoint();
        let mut ids = Vec::new();
        let mut groups = HashMap::new();
        for e in self.clipboard.clone() {
            let mut c = e;
            renew_ids(&mut c, &mut groups);
            c.x += 24.0;
            c.y += 24.0;
            ids.push(c.id);
            self.doc.pages[self.page].elements.push(c);
        }
        // Les collages suivants se décalent encore.
        for e in &mut self.clipboard {
            e.x += 24.0;
            e.y += 24.0;
        }
        self.sel = ids;
        self.touched(now);
        true
    }

    /// Ordre d'empilement : 1 monte d'un cran, 2 tout devant, -1 / -2 l'inverse.
    pub fn reorder(&mut self, how: i32, now: f64) {
        if self.sel.is_empty() {
            return;
        }
        self.checkpoint();
        let mut ids = self.sel.clone();
        ids.sort_by_key(|id| self.doc.locate(*id));
        if how == 1 || how == -2 {
            ids.reverse();
        }
        let selected: HashSet<_> = ids.iter().copied().collect();
        for id in ids {
            let Some((pi, ei)) = self.doc.locate(id) else {
                continue;
            };
            let list = &mut self.doc.pages[pi].elements;
            if how.abs() == 1
                && list
                    .get(ei.wrapping_add_signed(how as isize))
                    .is_none_or(|e| selected.contains(&e.id))
            {
                continue;
            }
            let e = list.remove(ei);
            let n = list.len();
            let to = match how {
                2 => n,
                -2 => 0,
                1 => (ei + 1).min(n),
                _ => ei.saturating_sub(1),
            };
            list.insert(to, e);
        }
        self.touched(now);
    }

    /// Aligne la sélection sur la page (un élément) ou sur le groupe (plusieurs).
    pub fn align(&mut self, how: &str, now: f64) {
        let els = self.selected();
        if els.is_empty() {
            return;
        }
        // Les membres d’un groupe se déplacent du même vecteur.
        let mut groups = HashMap::<u64, Rect>::new();
        for e in &els {
            if let Some(g) = e.group {
                let b = e.bounds();
                groups.entry(g).and_modify(|r| *r = r.union(b)).or_insert(b);
            }
        }
        let target = if els.len() == 1 || self.is_group() {
            Rect::from_min_size(Pos2::ZERO, vec2(self.doc.width, self.doc.height))
        } else {
            els.iter()
                .map(|e| e.bounds())
                .reduce(|a, b| a.union(b))
                .unwrap()
        };
        let how = how.to_string();
        self.edit_selected(now, |e| {
            if e.locked {
                return;
            }
            let b = e
                .group
                .and_then(|g| groups.get(&g).copied())
                .unwrap_or_else(|| e.bounds());
            let d = match how.as_str() {
                "left" => vec2(target.left() - b.left(), 0.0),
                "hcenter" => vec2(target.center().x - b.center().x, 0.0),
                "right" => vec2(target.right() - b.right(), 0.0),
                "top" => vec2(0.0, target.top() - b.top()),
                "vcenter" => vec2(0.0, target.center().y - b.center().y),
                _ => vec2(0.0, target.bottom() - b.bottom()),
            };
            e.x += d.x;
            e.y += d.y;
        });
    }

    pub fn distribute(&mut self, horizontal: bool, now: f64) {
        if self.flow_mode() {
            return;
        }
        let mut blocks = HashMap::<(bool, u64), Rect>::new();
        let key = |e: &Element| (e.group.is_some(), e.group.unwrap_or(e.id));
        let mut locked = HashSet::new();
        for e in self.selected() {
            if e.locked {
                locked.insert(key(e));
            }
            let r = e.bounds();
            blocks
                .entry(key(e))
                .and_modify(|b| *b = b.union(r))
                .or_insert(r);
        }
        let mut blocks: Vec<_> = blocks
            .into_iter()
            .filter(|(k, _)| !locked.contains(k))
            .collect();
        if blocks.len() < 3 {
            self.toast =
                Some("Sélectionne au moins trois éléments ou groupes déverrouillés.".into());
            return;
        }
        let axis = usize::from(!horizontal);
        blocks.sort_by(|a, b| a.1.min[axis].total_cmp(&b.1.min[axis]).then(a.0.cmp(&b.0)));
        let first = blocks.first().unwrap().1.min[axis];
        let last = blocks.last().unwrap().1.max[axis];
        let span: f32 = blocks.iter().map(|(_, r)| r.size()[axis]).sum();
        let gap = (last - first - span) / (blocks.len() - 1) as f32;
        let mut pos = first;
        let mut deltas = HashMap::new();
        for (k, b) in blocks {
            deltas.insert(k, pos - b.min[axis]);
            pos += b.size()[axis] + gap;
        }
        self.edit_selected(now, |e| {
            if let Some(&d) = deltas.get(&key(e)) {
                if horizontal {
                    e.x += d;
                } else {
                    e.y += d;
                }
            }
        });
    }

    pub fn copy_style(&mut self) {
        self.style_clip = self.first_selected().cloned();
        self.toast =
            Some("Style copié. Sélectionne un autre élément, puis « Coller le style ».".into());
    }

    pub fn paste_style(&mut self, now: f64) {
        let Some(src) = self.style_clip.clone() else {
            return;
        };
        self.edit_selected(now, |e| {
            if e.locked || e.mask {
                return;
            }
            e.opacity = src.opacity;
            match (&mut e.kind, &src.kind) {
                (Kind::Text(t), Kind::Text(s)) => {
                    let text = std::mem::take(&mut t.text);
                    let label = t.label.take();
                    *t = s.clone();
                    t.text = text;
                    t.label = label;
                }
                (Kind::Shape(t), Kind::Shape(s)) => {
                    t.fill = s.fill;
                    t.stroke = s.stroke;
                    t.stroke_width = s.stroke_width;
                    t.radius = s.radius;
                    t.dashed = s.dashed;
                    t.options.gradient = s.options.gradient;
                    t.options.angle = s.options.angle;
                    t.options.dash = s.options.dash;
                    t.options.shadow = s.options.shadow;
                    t.options.corners = s.options.corners;
                }
                (Kind::Line(t), Kind::Line(s)) => *t = s.clone(),
                (Kind::Math(t), Kind::Math(s)) => {
                    t.color = s.color;
                    t.size = s.size;
                }
                (Kind::Image(t), Kind::Image(s)) => t.radius = s.radius,
                (Kind::Art(t), Kind::Art(s)) => t.tint = s.tint,
                (Kind::Shape(t), Kind::Text(s)) => t.fill = s.fill,
                (Kind::Text(t), Kind::Shape(s)) => t.fill = s.fill,
                _ => {}
            }
        });
    }

    // ---------- Pages ----------

    pub fn add_page(&mut self, now: f64) {
        self.finish_editing(now);
        self.checkpoint();
        let cur = &self.doc.pages[self.page];
        let p = Page::new(cur.background, cur.paper);
        self.doc.pages.insert(self.page + 1, p);
        self.page += 1;
        self.sel.clear();
        self.touched(now);
        self.scroll_to_page(self.page);
    }

    pub fn duplicate_page(&mut self, i: usize, now: f64) {
        self.finish_editing(now);
        self.checkpoint();
        let mut p = self.doc.pages[i].clone();
        p.id = new_id();
        let mut groups = HashMap::new();
        for e in &mut p.elements {
            renew_ids(e, &mut groups);
        }
        self.doc.pages.insert(i + 1, p);
        self.page = i + 1;
        self.touched(now);
    }

    pub fn delete_page(&mut self, i: usize, now: f64) {
        if self.doc.pages.len() <= 1 {
            return;
        }
        self.finish_editing(now);
        self.checkpoint();
        self.doc.pages.remove(i);
        self.page = self.page.min(self.doc.pages.len() - 1);
        self.sel.clear();
        self.doc.gc_images();
        self.touched(now);
    }

    pub fn move_page(&mut self, i: usize, up: bool, now: f64) {
        let j = if up { i.wrapping_sub(1) } else { i + 1 };
        if j >= self.doc.pages.len() {
            return;
        }
        self.checkpoint();
        self.doc.pages.swap(i, j);
        self.page = j;
        self.touched(now);
    }

    // ---------- Texte ----------

    pub fn start_editing(&mut self, id: u64) {
        if let Some(Element {
            kind: Kind::Text(t),
            locked: false,
            ..
        }) = self.doc.get(id)
        {
            self.edit_before = Some(t.text.clone());
            self.editing = Some(id);
            self.sel = vec![id];
        }
    }

    pub fn finish_editing(&mut self, now: f64) {
        let Some(id) = self.editing.take() else {
            return;
        };
        let before = self.edit_before.take();
        let after = match self.doc.get(id) {
            Some(Element {
                kind: Kind::Text(t),
                ..
            }) => Some(t.text.clone()),
            _ => None,
        };
        if let (Some(b), Some(a)) = (&before, &after) {
            if b != a {
                // Historique : un seul pas pour toute la frappe.
                let mut snapshot = self.doc.clone();
                if let Some(Element {
                    kind: Kind::Text(t),
                    ..
                }) = snapshot.get_mut(id)
                {
                    t.text = b.clone();
                }
                self.undo.push(snapshot);
                self.redo.clear();
                self.touched(now);
            }
        }
        // Un texte nu laissé vide disparaît.
        if after.as_deref().is_some_and(|a| a.trim().is_empty()) {
            if let Some((pi, ei)) = self.doc.locate(id) {
                let e = &self.doc.pages[pi].elements[ei];
                if !e.flow
                    && matches!(&e.kind, Kind::Text(t) if t.fill.is_none() && t.accent.is_none() && t.stroke.is_none())
                {
                    self.doc.pages[pi].elements.remove(ei);
                    self.sel.retain(|s| *s != id);
                }
            }
        }
    }

    /// Met à jour le cache des fautes pour les textes modifiés.
    pub fn refresh_issues(&mut self) {
        let gen = lang::generation();
        let mut seen = HashSet::new();
        for p in &self.doc.pages {
            for e in &p.elements {
                if let Kind::Text(t) = &e.kind {
                    seen.insert(e.id);
                    let key = (hash_str(&t.text), gen, self.spell, self.grammar);
                    if self.issue_keys.get(&e.id) == Some(&key) {
                        continue;
                    }
                    let mut list = lang::check(&t.text);
                    let (spell, grammar) = (self.spell, self.grammar);
                    list.retain(|i| match i.kind {
                        lang::IssueKind::Spelling => spell,
                        _ => grammar,
                    });
                    self.issues.insert(e.id, Arc::new(list));
                    self.issue_keys.insert(e.id, key);
                }
            }
        }
        self.issues.retain(|k, _| seen.contains(k));
        self.issue_keys.retain(|k, _| seen.contains(k));
    }

    pub fn issue_count(&self) -> usize {
        self.issues.values().map(|v| v.len()).sum()
    }

    /// Remplace une plage du texte d'un élément (correction).
    pub fn apply_fix(&mut self, id: u64, issue: &Issue, replacement: &str, now: f64) {
        if self.editing != Some(id) {
            self.checkpoint();
        }
        if let Some(Element {
            kind: Kind::Text(t),
            ..
        }) = self.doc.get_mut(id)
        {
            if t.text.get(issue.range.clone()).is_some() {
                t.text = lang::apply(&t.text, &issue.range, replacement);
            }
        }
        self.touched(now);
    }

    // ---------- Vue ----------

    fn content_size(&self) -> Vec2 {
        let n = self.doc.pages.len() as f32;
        vec2(
            self.doc.width * self.zoom + PAD * 2.0,
            PAD * 2.0 + n * self.doc.height * self.zoom + (n - 1.0).max(0.0) * GAP,
        )
    }

    pub fn page_view(&self, i: usize) -> View {
        let c = self.canvas_rect;
        let content = self.content_size();
        let x = if content.x < c.width() {
            c.left() + (c.width() - self.doc.width * self.zoom) * 0.5
        } else {
            c.left() + PAD - self.scroll.x
        };
        let y = c.top() + PAD + i as f32 * (self.doc.height * self.zoom + GAP) - self.scroll.y;
        View {
            origin: pos2(x, y),
            zoom: self.zoom,
        }
    }

    pub fn page_rect(&self, i: usize) -> Rect {
        let v = self.page_view(i);
        Rect::from_min_size(v.origin, vec2(self.doc.width, self.doc.height) * self.zoom)
    }

    pub fn fit(&mut self) {
        let c = self.canvas_rect;
        if !c.is_positive() {
            return;
        }
        let zw = (c.width() - 2.0 * PAD) / self.doc.width;
        let zh = (c.height() - 2.0 * PAD) / self.doc.height;
        // Mode Document : on lit et on écrit à pleine largeur, comme dans un traitement de texte.
        self.zoom = if self.flow_mode() {
            zw.min(1.2)
        } else {
            zw.min(zh)
        }
        .clamp(0.1, 4.0);
        self.fitted_zoom = Some(self.zoom);
        self.scroll = vec2(0.0, self.page as f32 * (self.doc.height * self.zoom + GAP));
        self.clamp_scroll();
        self.fit_pending = false;
    }

    pub fn fit_width(&mut self) {
        let c = self.canvas_rect;
        self.zoom = ((c.width() - 2.0 * PAD) / self.doc.width).clamp(0.1, 4.0);
        self.scroll.x = 0.0;
        self.clamp_scroll();
    }

    pub fn set_zoom_at(&mut self, new_zoom: f32, anchor: Pos2) {
        let new_zoom = new_zoom.clamp(0.1, 5.0);
        // Garde le point sous la souris immobile.
        let before = self.page_view(0).to_page(anchor);
        self.zoom = new_zoom;
        let after = self.page_view(0).to_screen(before);
        self.scroll += after - anchor;
        self.clamp_scroll();
    }

    fn clamp_scroll(&mut self) {
        let c = self.canvas_rect;
        let content = self.content_size();
        let max_x = (content.x - c.width()).max(0.0);
        let max_y = (content.y - c.height() * 0.5).max(0.0);
        self.scroll.x = if content.x < c.width() {
            0.0
        } else {
            self.scroll.x.clamp(0.0, max_x)
        };
        self.scroll.y = self.scroll.y.clamp(0.0, max_y);
    }

    /// Fait défiler la vue pour que `r` (écran) soit bien visible, centré s'il ne l'était pas.
    pub fn reveal(&mut self, r: Rect) {
        let c = self.canvas_rect;
        if !c.is_positive() || c.shrink2(vec2(24.0, 48.0)).contains_rect(r) {
            return;
        }
        self.scroll += r.center() - c.center();
        self.clamp_scroll();
    }

    pub fn scroll_to_page(&mut self, i: usize) {
        self.scroll.y = i as f32 * (self.doc.height * self.zoom + GAP);
        self.clamp_scroll();
    }

    fn page_at(&self, p: Pos2) -> Option<usize> {
        (0..self.doc.pages.len()).find(|&i| self.page_rect(i).expand(GAP * 0.4).contains(p))
    }

    fn element_at(&self, page: usize, screen: Pos2) -> Option<u64> {
        let v = self.page_view(page);
        let p = v.to_page(screen);
        self.doc.pages[page]
            .elements
            .iter()
            .rev()
            .find(|e| e.hit(p, 3.0 / self.zoom))
            .map(|e| e.id)
    }

    pub fn flow_mode(&self) -> bool {
        self.doc.layout == Layout::Flow
    }

    /// Mode Document : un clic place le curseur dans le texte, comme dans un traitement de texte.
    /// Vrai si le clic a été pris en charge.
    /// Outil de carte actif : un clic sur la carte place un point, colorie une région ou
    /// ajoute un sommet de zone. Rend `true` quand l'événement est pris.
    pub fn finish_map_path(&mut self, now: f64) {
        let Some(me) = self.map_edit.clone() else {
            return;
        };
        let arrow = me.tool == MapTool::Arrow;
        if !matches!(me.tool, MapTool::Zone | MapTool::Arrow) {
            return;
        }
        if me.draft.len() < if arrow { 2 } else { 3 } {
            self.toast = Some(
                if arrow {
                    "Place au moins deux points."
                } else {
                    "Place au moins trois sommets."
                }
                .into(),
            );
            return;
        }
        let Some(e) = self.doc.get(me.id).filter(|e| !e.locked) else {
            return;
        };
        let Kind::Map(m) = &e.kind else { return };
        let proj = crate::carte::Proj::new(m.view(), e.w, e.h);
        let pts = me.trajectory(&proj, e.w, e.h, None);
        self.checkpoint();
        if let Some(Element {
            kind: Kind::Map(m), ..
        }) = self.doc.get_mut(me.id)
        {
            let n = m.zones.iter().filter(|z| z.arrow == arrow).count() + 1;
            let name = if arrow {
                format!("Flèche {n}")
            } else {
                format!("Zone {n}")
            };
            if arrow {
                self.map_edit.as_mut().unwrap().selected_arrow = Some(m.zones.len());
            }
            m.zones.push(crate::carte::Zone {
                name,
                pts,
                color: me.color,
                pattern: me.pattern,
                dashed: me.dashed,
                arrow,
                route: arrow && me.arrow_path == ArrowPath::Route,
                style: me.arrow_style,
            });
        }
        let active = self.map_edit.as_mut().unwrap();
        active.draft.clear();
        active.drag_start = None;
        self.touched(now);
    }

    fn map_pointer(
        &mut self,
        ui: &Ui,
        pos: Pos2,
        ok: bool,
        pressed: bool,
        double: bool,
        now: f64,
    ) -> bool {
        let Some(me) = self.map_edit.clone() else {
            return false;
        };
        let Some((pi, _)) = self.doc.locate(me.id) else {
            self.map_edit = None;
            return false;
        };
        let Some(Element {
            kind: Kind::Map(m), ..
        }) = self.doc.get(me.id)
        else {
            self.map_edit = None;
            return false;
        };
        let e = self.doc.get(me.id).unwrap().clone();
        let m = m.clone();
        let view = self.page_view(pi);
        if e.locked {
            self.map_edit = None;
            return false;
        }
        let proj = crate::carte::Proj::new(m.view(), e.w, e.h);
        let local = e.center()
            + egui::emath::Rot2::from_angle(-e.rotation.to_radians())
                * (view.to_page(pos) - e.center());
        let hit = ok && e.rect().contains(local);
        let ll = proj.inv(local.x - e.x, local.y - e.y);
        let screen = |pt: &[f32; 2]| {
            let [x, y] = proj.fwd(pt[0], pt[1]);
            crate::render::local_to_screen(&e, view, pos2(x, y))
        };
        let multi = matches!(me.tool, MapTool::Zone | MapTool::Arrow);
        if hit {
            ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
        }
        if me.tool == MapTool::Arrow && me.draft.is_empty() {
            if self.bend_arrow(ui, &me, &m, screen, pos, hit.then_some(ll), pressed, now) {
                return true;
            }
        }
        if let Some(active) = self.map_edit.as_mut() {
            if pressed && hit {
                active.selected_arrow = None;
            }
            if pressed {
                active.drag_start = hit.then_some(pos);
            }
            if ui.input(|i| i.pointer.primary_released()) {
                active.drag_start = None;
            }
        }
        if !hit {
            return false;
        }
        if multi {
            let near_last = me
                .draft
                .last()
                .is_some_and(|last| screen(last).distance(pos) <= 5.);
            let close = me.tool == MapTool::Zone
                && me.draft.len() >= 3
                && screen(&me.draft[0]).distance(pos) <= 10.;
            if pressed && close {
                self.finish_map_path(now);
            } else if pressed && !near_last {
                self.map_edit.as_mut().unwrap().add_vertex(ll);
            }
            if double && !close && !self.map_edit.as_ref().unwrap().draft.is_empty() {
                self.finish_map_path(now);
            } else if me.tool == MapTool::Arrow
                && ui.input(|i| {
                    i.pointer.primary_released()
                        && me.drag_start.is_some_and(|p| {
                            p.distance(pos) > 8.
                                && me
                                    .draft
                                    .last()
                                    .is_some_and(|last| screen(last).distance(p) <= 5.)
                        })
                })
                && !near_last
            {
                self.map_edit.as_mut().unwrap().add_vertex(ll);
                if me.arrow_path != ArrowPath::Route {
                    self.finish_map_path(now);
                }
            }
            return true;
        }
        if !pressed {
            return true;
        }
        match me.tool {
            MapTool::Zone | MapTool::Arrow => unreachable!(),
            MapTool::Point => {
                let tol = 14.0 / proj.scale();
                let rank = if proj.scale() < 3.0 {
                    2
                } else if proj.scale() < 12.0 {
                    5
                } else {
                    9
                };
                let near = crate::carte::nearest_place(ll, tol, rank);
                let (name, lon, lat) = match near {
                    Some(p) => (p.name, p.lon, p.lat),
                    None => ("Lieu".to_string(), ll[0], ll[1]),
                };
                self.checkpoint();
                if let Some(Element {
                    kind: Kind::Map(m), ..
                }) = self.doc.get_mut(me.id)
                {
                    m.pins.push(crate::carte::Pin {
                        name,
                        lat,
                        lon,
                        color: me.color,
                        symbol: me.symbol,
                    });
                }
                self.touched(now);
            }
            MapTool::Colour => {
                if let Some(area) = crate::carte::area_at(&m, ll) {
                    self.checkpoint();
                    if let Some(Element {
                        kind: Kind::Map(m), ..
                    }) = self.doc.get_mut(me.id)
                    {
                        match m.fills.iter().position(|f| f.code == area.code) {
                            Some(k)
                                if m.fills[k].color == me.color
                                    && m.fills[k].pattern == me.pattern =>
                            {
                                m.fills.remove(k);
                            }
                            Some(k) => {
                                m.fills[k].color = me.color;
                                m.fills[k].pattern = me.pattern;
                            }
                            None => m.fills.push(crate::carte::AreaFill {
                                code: area.code.clone(),
                                color: me.color,
                                label: String::new(),
                                pattern: me.pattern,
                            }),
                        }
                    }
                    self.touched(now);
                }
            }
        }
        true
    }

    /// Lit la pression du stylet dans les événements tactiles de l'image.
    fn read_pen(&mut self, ui: &Ui) {
        let force = ui.input(|i| {
            i.events.iter().rev().find_map(|e| match e {
                egui::Event::Touch {
                    force: Some(f),
                    phase,
                    ..
                } if *phase != egui::TouchPhase::End && *phase != egui::TouchPhase::Cancel => {
                    Some(*f)
                }
                _ => None,
            })
        });
        if let Some(f) = force {
            self.ink.pressure = Some(f.clamp(0.0, 1.0));
            if !self.ink.pen_seen {
                self.ink.pen_seen = true;
                if !self.ink.on {
                    self.toast = Some("Stylet détecté : appuie sur P (ou « Stylet » en haut) pour écrire à la main.".into());
                }
            }
        }
    }

    /// Mode Stylet : écrire, surligner, gommer. Rend `true` quand l'événement est pris.
    #[allow(clippy::too_many_arguments)]
    fn ink_pointer(
        &mut self,
        ui: &Ui,
        pos: Pos2,
        ok: bool,
        pressed: bool,
        down: bool,
        released: bool,
        now: f64,
    ) -> bool {
        self.read_pen(ui);
        if !self.ink.on {
            return false;
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) && self.ink.live.is_none()
        {
            self.ink.on = false;
            return true;
        }
        let zoom = self.zoom;
        if let Some(mut live) = self.ink.live.take() {
            let view = self.page_view(live.page);
            let pp = view.to_page(pos);
            if self.ink.tool == InkTool::Eraser {
                if down {
                    self.erase_at(live.page, pp, 9.0 / zoom, &mut live.erased, now);
                    self.ink.live = Some(live);
                }
                return true;
            }
            let t = ui.input(|i| i.time);
            if down {
                let d = pos.distance(live.last.0);
                if d > 0.75 {
                    let dt = (t - live.last.1).max(1e-3) as f32;
                    let speed = d / dt; // pixels d'écran par seconde
                    let target = (1.15 - speed / 2200.0).clamp(0.3, 1.0);
                    live.sim = live.sim * 0.75 + target * 0.25;
                    let p = self.ink.pressure.unwrap_or(live.sim);
                    live.pts.push([pp.x, pp.y, p]);
                    live.last = (pos, t);
                }
                ui.ctx().request_repaint();
                self.ink.live = Some(live);
                return true;
            }
            // Fin du trait.
            let _ = released;
            let (pen, color, width) = match self.ink.tool {
                InkTool::Highlighter => (
                    crate::ink::Pen::Highlighter,
                    self.ink.hl_color,
                    self.ink.hl_width,
                ),
                _ => (crate::ink::Pen::Pen, self.ink.pen_color, self.ink.pen_width),
            };
            if let Some((x, y, w, h, props)) = crate::ink::finish(&live.pts, pen, color, width) {
                self.checkpoint();
                let e = Element::new(x, y, w, h, Kind::Ink(props));
                let page = &mut self.doc.pages[live.page].elements;
                // Le surligneur passe sous le texte.
                if pen == crate::ink::Pen::Highlighter {
                    page.insert(0, e);
                } else {
                    page.push(e);
                }
                self.touched(now);
            }
            self.ink.pressure = None;
            return true;
        }
        if !ok {
            return false;
        }
        let Some(pi) = self.page_at(pos) else {
            return false;
        };
        ui.ctx().set_cursor_icon(CursorIcon::None);
        if pressed {
            if self.editing.is_some() {
                self.finish_editing(now);
                ui.ctx().memory_mut(|m| m.stop_text_input());
            }
            self.sel.clear();
            self.page = pi;
            let pp = self.page_view(pi).to_page(pos);
            let t = ui.input(|i| i.time);
            let p = self.ink.pressure.unwrap_or(0.8);
            let mut live = LiveStroke {
                page: pi,
                pts: vec![[pp.x, pp.y, p]],
                last: (pos, t),
                sim: 0.8,
                erased: false,
            };
            if self.ink.tool == InkTool::Eraser {
                live.pts.clear();
                self.erase_at(pi, pp, 9.0 / zoom, &mut live.erased, now);
            }
            self.ink.live = Some(live);
        }
        true
    }

    /// Gomme : retire les traits à main levée touchés (un seul retour en arrière par geste).
    fn erase_at(&mut self, pi: usize, at: Pos2, r: f32, erased: &mut bool, now: f64) {
        let hit: Vec<u64> = self.doc.pages[pi]
            .elements
            .iter()
            .filter(|e| !e.locked && matches!(&e.kind, Kind::Ink(k) if e.rect().expand(r + 20.0).contains(at) && crate::ink::touches(k, e.x, e.y, e.w, e.h, at, r)))
            .map(|e| e.id)
            .collect();
        if hit.is_empty() {
            return;
        }
        if !*erased {
            self.checkpoint();
            *erased = true;
        }
        self.doc.pages[pi].elements.retain(|e| !hit.contains(&e.id));
        self.touched(now);
    }

    fn paint_ink(&self, ui: &Ui, painter: &egui::Painter) {
        if !self.ink.on {
            return;
        }
        let z = self.zoom;
        if let Some(live) = &self.ink.live {
            if self.ink.tool != InkTool::Eraser && !live.pts.is_empty() {
                let view = self.page_view(live.page);
                let (pen, color, width) = match self.ink.tool {
                    InkTool::Highlighter => (
                        crate::ink::Pen::Highlighter,
                        self.ink.hl_color,
                        self.ink.hl_width,
                    ),
                    _ => (crate::ink::Pen::Pen, self.ink.pen_color, self.ink.pen_width),
                };
                let props = crate::ink::InkProps {
                    pen,
                    color,
                    width,
                    pts: Vec::new(),
                    base: [1.0, 1.0],
                };
                let pts: Vec<(Pos2, f32)> = live
                    .pts
                    .iter()
                    .map(|p| (view.to_screen(pos2(p[0], p[1])), p[2]))
                    .collect();
                crate::ink::paint_points(painter, &props, &pts, z, 1.0);
            }
        }
        // Aperçu de la pointe sous le stylet.
        if let Some(h) = ui
            .input(|i| i.pointer.hover_pos())
            .filter(|h| self.canvas_rect.contains(*h) && self.page_at(*h).is_some())
        {
            if ui
                .ctx()
                .layer_id_at(h)
                .is_some_and(|l| l != painter.layer_id())
            {
                return;
            }
            match self.ink.tool {
                InkTool::Eraser => {
                    painter.circle(
                        h,
                        9.0,
                        Color32::WHITE.gamma_multiply(0.6),
                        Stroke::new(1.5, theme::INK2),
                    );
                }
                InkTool::Pen => {
                    painter.circle_filled(
                        h,
                        (self.ink.pen_width * 0.5 * z).max(1.5),
                        self.ink.pen_color.to_egui(),
                    );
                }
                InkTool::Highlighter => {
                    let c = self.ink.hl_color.to_egui();
                    painter.circle_filled(
                        h,
                        self.ink.hl_width * 0.5 * z,
                        Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 110),
                    );
                }
            }
        }
    }

    fn paint_map_edit(&self, ui: &Ui, painter: &egui::Painter) {
        let Some(me) = &self.map_edit else { return };
        let Some((pi, _)) = self.doc.locate(me.id) else {
            return;
        };
        let Some(e) = self.doc.get(me.id) else { return };
        let Kind::Map(m) = &e.kind else { return };
        let view = self.page_view(pi);
        let corners = [pos2(0., 0.), pos2(e.w, 0.), pos2(e.w, e.h), pos2(0., e.h)];
        painter.add(egui::Shape::closed_line(
            corners
                .map(|p| render::local_to_screen(e, view, p))
                .to_vec(),
            Stroke::new(2., theme::ORANGE),
        ));
        let proj = crate::carte::Proj::new(m.view(), e.w, e.h);
        if me.draft.is_empty() {
            if me.tool == MapTool::Arrow {
                me.paint_arrow_controls(painter, m, |p| {
                    let [x, y] = proj.fwd(p[0], p[1]);
                    render::local_to_screen(e, view, pos2(x, y))
                });
            }
            return;
        }
        let pts: Vec<Pos2> = me
            .draft
            .iter()
            .map(|p| {
                let q = proj.fwd(p[0], p[1]);
                render::local_to_screen(e, view, pos2(q[0], q[1]))
            })
            .collect();
        let col = me.color.to_egui();
        let mut line = pts.clone();
        let hover = ui.input(|i| i.pointer.hover_pos()).filter(|h| {
            let local = e.center()
                + egui::emath::Rot2::from_angle(-e.rotation.to_radians())
                    * (view.to_page(*h) - e.center());
            e.rect().contains(local)
                && ui
                    .ctx()
                    .layer_id_at(*h)
                    .is_none_or(|layer| layer == ui.layer_id())
        });
        if let Some(h) = hover {
            line.push(h);
        }
        if me.tool == MapTool::Zone && line.len() >= 3 {
            painter.line_segment(
                [*line.last().unwrap(), line[0]],
                Stroke::new(1.5, col.gamma_multiply(0.6)),
            );
            painter.circle_stroke(line[0], 9., Stroke::new(1.5, col));
        }
        if me.tool == MapTool::Arrow {
            let next = hover
                .filter(|_| me.draft.len() < 2 || me.arrow_path == ArrowPath::Route)
                .filter(|h| pts.last().is_none_or(|last| last.distance(*h) > 5.))
                .map(|h| {
                    let local = e.center()
                        + Rot2::from_angle(-e.rotation.to_radians())
                            * (view.to_page(h) - e.center());
                    proj.inv(local.x - e.x, local.y - e.y)
                });
            let trajectory = me.trajectory(&proj, e.w, e.h, next);
            let projected: Vec<_> = trajectory
                .iter()
                .map(|p| {
                    let [x, y] = proj.fwd(p[0], p[1]);
                    render::local_to_screen(e, view, pos2(x, y))
                })
                .collect();
            map_arrows::preview(painter, &projected, col, me.arrow_path == ArrowPath::Route);
        } else if line.len() >= 2 {
            painter.add(egui::Shape::line(line, Stroke::new(2.0, col)));
        }
        for p in &pts {
            painter.circle(*p, 4.0, Color32::WHITE, Stroke::new(2.0, col));
        }
    }

    fn flow_press(&mut self, ui: &Ui, pi: usize, pos: Pos2, now: f64) -> bool {
        let pp = self.page_view(pi).to_page(pos);
        let target = match self.element_at(pi, pos) {
            Some(id) => match self.doc.get(id) {
                Some(e) if !e.flow => return false,
                Some(e) if matches!(e.kind, Kind::Text(_)) && !e.locked => Some(id),
                Some(e) => {
                    // Formule, image, carte… du fil : sélection ; en glissant, il change de place.
                    let grab = pp - e.rect().min;
                    let locked = e.locked;
                    self.finish_editing(now);
                    ui.ctx().memory_mut(|m| m.stop_text_input());
                    self.sel = vec![id];
                    if !locked {
                        self.drag = Some(Drag::Reorder {
                            id,
                            grab,
                            start: pos,
                            cur: pos,
                            moved: false,
                        });
                    }
                    return true;
                }
                None => None,
            },
            None => crate::docflow::paragraph_near(&self.doc, pi, pp),
        };
        let Some(id) = target else { return false };
        if self.editing != Some(id) {
            self.finish_editing(now);
            self.start_editing(id);
        }
        self.pending_caret = Some(Caret::Pos(pos));
        ui.ctx()
            .memory_mut(|m| m.request_focus(Id::new(("edit", id))));
        true
    }

    // ---------- Poignées ----------

    fn handles(&self) -> Vec<(Handle, Pos2)> {
        // Deux cibles distinctes, même si le paragraphe tient sur une seule ligne.
        let paragraph_handles = |r: Rect| {
            let apart = (16.0 - r.height() * 0.5).max(0.0) * 0.5;
            vec![
                (Handle::E, r.right_center() - vec2(0.0, apart)),
                (Handle::SE, r.right_bottom() + vec2(0.0, apart)),
            ]
        };
        // Garder les deux poignées du paragraphe pendant la saisie.
        if let (true, Some(id), None) = (self.flow_mode(), self.editing, &self.review) {
            if let (Some(e), Some((pi, _))) = (self.doc.get(id), self.doc.locate(id)) {
                let ok = e.flow
                    && !e.locked
                    && matches!(e.kind, Kind::Text(_))
                    && e.para.as_deref() != Some(crate::docflow::BREAK);
                if ok && !matches!(self.drag, Some(Drag::Reorder { .. })) {
                    return paragraph_handles(self.page_view(pi).rect(e.rect()));
                }
            }
        }
        if self.sel.is_empty() || self.editing.is_some() || self.review.is_some() {
            return Vec::new();
        }
        let els = self.selected();
        if els.is_empty() || els.iter().any(|e| e.locked) {
            return Vec::new();
        }
        if self.flow_mode() && els.iter().any(|e| e.flow) {
            // Bloc du fil (image, carte, formule…) : il garde sa place, on règle sa taille par
            // les coins ; un paragraphe prend toute la colonne.
            let e = els[0];
            if els.len() > 1
                || e.locked
                || matches!(self.drag, Some(Drag::Reorder { .. }))
                || e.para.as_deref() == Some(crate::docflow::BREAK)
            {
                return Vec::new();
            }
            let Some((pi, _)) = self.doc.locate(e.id) else {
                return Vec::new();
            };
            let r = self.page_view(pi).rect(e.rect());
            if matches!(e.kind, Kind::Text(_)) {
                // Bord droit pour la colonne, coin inférieur pour le contenu entier.
                return paragraph_handles(r);
            }
            return vec![
                (Handle::NW, r.left_top()),
                (Handle::NE, r.right_top()),
                (Handle::SE, r.right_bottom()),
                (Handle::SW, r.left_bottom()),
            ];
        }
        let Some((pi, _)) = self.doc.locate(self.sel[0]) else {
            return Vec::new();
        };
        let v = self.page_view(pi);
        if els.len() == 1 {
            let e = els[0];
            if e.is_line() {
                return vec![
                    (Handle::LineA, v.to_screen(pos2(e.x, e.y))),
                    (Handle::LineB, v.to_screen(pos2(e.x + e.w, e.y + e.h))),
                ];
            }
            // Texte, circuit, code, frise : la hauteur suit le contenu.
            let is_text = matches!(
                e.kind,
                Kind::Text(_)
                    | Kind::Circuit(_)
                    | Kind::Code(_)
                    | Kind::Frise(_)
                    | Kind::Science(_)
            );
            let mut hs = vec![Handle::NW, Handle::NE, Handle::SE, Handle::SW];
            let small_shape = matches!(e.kind, Kind::Shape(_));
            if small_shape {
                // À fort dézoom, conserver un coin accessible sans empiler les poignées.
                if e.w * self.zoom < 14. {
                    hs.retain(|h| matches!(h, Handle::NE | Handle::SE));
                }
                if e.h * self.zoom < 14. {
                    hs.retain(|h| matches!(h, Handle::SW | Handle::SE));
                }
            }
            if !small_shape || (e.h * self.zoom >= 40. && e.w * self.zoom >= 14.) {
                hs.extend([Handle::E, Handle::W]);
            }
            if !is_text && (!small_shape || (e.w * self.zoom >= 40. && e.h * self.zoom >= 14.)) {
                hs.extend([Handle::N, Handle::S]);
            }
            let mut out: Vec<(Handle, Pos2)> = hs
                .into_iter()
                .map(|h| {
                    let (sx, sy) = h.signs();
                    let local = pos2(e.w * (0.5 + sx * 0.5), e.h * (0.5 + sy * 0.5));
                    (h, render::local_to_screen(e, v, local))
                })
                .collect();
            let top = render::local_to_screen(e, v, pos2(e.w * 0.5, 0.0));
            let up = Rot2::from_angle(e.rotation.to_radians()) * vec2(0.0, -1.0);
            out.push((Handle::Rotate, top + up * 28.0));
            return out;
        }
        let group = els
            .iter()
            .map(|e| e.bounds())
            .reduce(|a, b| a.union(b))
            .unwrap();
        let r = v.rect(group);
        vec![
            (Handle::NW, r.left_top()),
            (Handle::NE, r.right_top()),
            (Handle::SE, r.right_bottom()),
            (Handle::SW, r.left_bottom()),
        ]
    }

    fn handle_at(&self, p: Pos2) -> Option<Handle> {
        let radius = self
            .first_selected()
            .filter(|e| matches!(e.kind, Kind::Shape(_)) && self.sel.len() == 1)
            .map_or(HANDLE + 3., |e| {
                (e.w.min(e.h) * self.zoom * 0.3).clamp(2., HANDLE + 3.)
            });
        self.handles()
            .into_iter()
            .map(|(h, hp)| (h, hp.distance(p)))
            .filter(|(h, d)| {
                *d <= if *h == Handle::Rotate {
                    HANDLE + 3.
                } else {
                    radius
                }
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(h, _)| h)
    }

    // ---------- Toile ----------

    pub fn canvas(&mut self, ui: &mut Ui, art: &mut ArtCache) {
        let rect = ui.available_rect_before_wrap();
        // Zoom « ajusté » conservé quand la fenêtre ou les panneaux changent de taille.
        let resized = (self.canvas_rect.size() - rect.size()).length() > 0.5;
        self.canvas_rect = rect;
        if resized
            && self
                .fitted_zoom
                .is_some_and(|z| (z - self.zoom).abs() < 1e-4)
        {
            self.fit_pending = true;
        }
        if self.fit_pending {
            self.fit();
        }
        let now = ui.input(|i| i.time);
        let resp = ui.allocate_rect(rect, Sense::click_and_drag());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, theme::CANVAS);

        crate::docflow::reflow_if_needed(&mut self.doc, &painter, &mut self.flow_key);
        render::sync_text_heights(&painter, &mut self.doc, &mut self.height_keys);
        render::sync_block_heights(&mut self.doc, self.code_editing);
        if self.editing.is_some() {
            self.sync_editing_height(&painter);
        }
        self.refresh_issues();

        if let Some(id) = self.scroll_to.take() {
            if let Some((pi, _)) = self.doc.locate(id) {
                let (c, top) = self
                    .doc
                    .get(id)
                    .map(|e| (e.center(), pos2(e.center().x, e.y)))
                    .unwrap_or_default();
                let pv = self.page_view(pi);
                let target = pv.to_screen(c);
                if self.review.is_some() && self.page_rect(pi).height() < rect.height() - 32. {
                    self.scroll.y += self.page_rect(pi).center().y - rect.center().y;
                    if self.page_rect(pi).width() > rect.width() {
                        self.scroll.x += target.x - rect.center().x;
                    }
                } else {
                    self.scroll += target - rect.center();
                }
                // Plus haut que la vue : on montre son début plutôt que son milieu.
                let haut = 2.0 * (target.y - pv.to_screen(top).y);
                if haut > rect.height() - 48.0 {
                    self.scroll.y +=
                        pv.to_screen(top).y - (rect.top() + 24.0) - (target.y - rect.center().y);
                }
                self.clamp_scroll();
                self.page = pi;
            }
        }

        self.input_navigation(ui, &resp);

        for i in 0..self.doc.pages.len() {
            let pr = self.page_rect(i);
            if !pr.expand(40.0).intersects(rect) {
                continue;
            }
            let before = self.doc.pages.len();
            self.page_header(ui, i, pr);
            if self.doc.pages.len() != before {
                ui.ctx().request_repaint();
                return;
            }
            let view = self.page_view(i);
            let review = self.review.as_ref();
            let reveal_fn = |id: u64| -> f32 {
                match review.and_then(|r| r.revealed.get(&id)) {
                    Some(t0) => motion::ease_out((((now - t0) as f32) / 0.24).clamp(0.0, 1.0)),
                    None => 0.0,
                }
            };
            let opts = Opts {
                editing: self.editing,
                issues: if review.is_some() {
                    None
                } else {
                    Some(&self.issues)
                },
                reveal: if review.is_some() {
                    Some(&reveal_fn)
                } else {
                    None
                },
                shadow: true,
                code_editing: self.code_editing,
            };
            let page = &self.doc.pages[i];
            // Pendant la courbure, le fond sans la flèche reste en cache. Seul
            // l’aperçu vectoriel suit le pointeur jusqu’au relâchement.
            let hidden = self
                .map_edit
                .as_ref()
                .and_then(MapEdit::preview_arrow)
                .filter(|(id, _)| review.is_none() && page.find(*id).is_some());
            if hidden.is_some()
                || self
                    .editing
                    .is_some_and(|id| page.find(id).is_some_and(|e| e.rotation != 0.0))
            {
                // Le texte en cours d'édition est redressé le temps de la saisie.
                let mut p2 = page.clone();
                if let Some(e) = p2.elements.iter_mut().find(|e| Some(e.id) == self.editing) {
                    e.rotation = 0.0;
                }
                if let Some((id, index)) = hidden {
                    if let Some(Element {
                        kind: Kind::Map(m), ..
                    }) = p2.elements.iter_mut().find(|e| e.id == id)
                    {
                        if let Some(z) = m.zones.get_mut(index).filter(|z| z.arrow) {
                            z.pts.clear();
                        }
                    }
                }
                render::page(&painter, art, &self.doc, &p2, view, &opts);
            } else {
                render::page(&painter, art, &self.doc, page, view, &opts);
            }
            if let Some(review) = review {
                if let Some(e) = review.current().and_then(|id| page.find(id)) {
                    painter.rect_stroke(
                        view.rect(e.bounds()).expand(1.),
                        3.,
                        Stroke::new(2., theme::ORANGE_DARK),
                        StrokeKind::Inside,
                    );
                }
            } else {
                for el in page.elements.iter().filter(|e| e.mask) {
                    let r = view.rect(el.bounds());
                    let color = if el.quiz { theme::ORANGE } else { theme::MUTED };
                    painter.rect_filled(r, 0., color.gamma_multiply(0.12));
                    painter.rect_stroke(r, 0., Stroke::new(1.2, color), StrokeKind::Inside);
                }
            }
            if self.flow_mode() && self.review.is_none() {
                // Sauts de page : visibles à l'écran seulement.
                for e in self.doc.pages[i]
                    .elements
                    .iter()
                    .filter(|e| e.para.as_deref() == Some(crate::docflow::BREAK))
                {
                    let a = view.to_screen(pos2(e.x, e.y + 6.0));
                    let w = e.w * self.zoom;
                    let mut x = a.x;
                    while x < a.x + w {
                        painter.hline(
                            x..=(x + 6.0).min(a.x + w),
                            a.y,
                            Stroke::new(1.0, theme::MUTED),
                        );
                        x += 11.0;
                    }
                    let g = painter.layout_no_wrap(
                        "Saut de page".into(),
                        theme::semibold(10.5),
                        theme::MUTED,
                    );
                    let r = Rect::from_center_size(
                        pos2(a.x + w * 0.5, a.y),
                        g.size() + vec2(16.0, 6.0),
                    );
                    painter.rect_filled(r, 4.0, self.doc.pages[i].background.to_egui());
                    painter.galley(r.min + vec2(8.0, 3.0), g, theme::MUTED);
                }
            }
            if self.review.is_none()
                && !self.flow_mode()
                && i == self.page
                && self.doc.pages.len() > 1
            {
                painter.rect_stroke(
                    pr.expand(3.0),
                    6.0,
                    Stroke::new(2.0, theme::ORANGE.gamma_multiply(0.35)),
                    StrokeKind::Outside,
                );
            }
        }
        if self.review.is_none() && self.page_footer(ui, now) {
            ui.ctx().request_repaint();
            return;
        }
        if self
            .review
            .as_ref()
            .is_some_and(|r| r.revealed.values().any(|t0| now - t0 < 0.3))
        {
            ui.ctx().request_repaint();
        }

        if self.review.is_some() || self.ink.on || self.flow_mode() || self.map_edit.is_some() {
            self.mask_tool = false;
        }
        if !self.mask_tool {
            self.mask_start = None;
        }
        if self.review.is_some() {
            self.review_input(ui, &resp, now);
            return;
        }

        if let Some((k, to, lacher)) = self.demo_glisser {
            let ids: Vec<u64> = crate::docflow::order(&self.doc)
                .into_iter()
                .map(|(p, i)| self.doc.pages[p].elements[i].id)
                .collect();
            if let (Some(&src), Some(&dst)) = (ids.get(k), ids.get(to)) {
                if let (Some((dp, _)), Some(d)) = (self.doc.locate(dst), self.doc.get(dst)) {
                    let m = self.doc.margin.clamp(24.0, self.doc.width * 0.3);
                    let pos = self.page_view(dp).to_screen(pos2(m + 60.0, d.y + 6.0));
                    self.finish_editing(now);
                    if lacher {
                        self.drop_block(src, pos, now);
                        self.demo_glisser = None;
                    } else {
                        self.sel = vec![src];
                        self.drag = Some(Drag::Reorder {
                            id: src,
                            grab: vec2(60.0, 14.0),
                            start: pos,
                            cur: pos,
                            moved: true,
                        });
                    }
                }
            }
        }
        if self.mask_tool {
            self.mask_input(ui, &resp, &painter, now);
            return;
        }
        self.pointer(ui, &resp, now);
        self.paint_text_blocks(&painter);
        crate::ui::find::paint(self, ui, &painter);
        self.paint_selection(&painter);
        self.paint_flow_drag(ui, &painter, art);
        self.paint_map_edit(ui, &painter);
        self.arrow_popover(ui, now);
        crate::ui::circuit::paint(self, ui, &painter);
        crate::ui::sciences::paint(self, ui, &painter);
        crate::ui::frise::paint(self, ui, &painter);
        self.paint_ink(ui, &painter);
        self.text_editing(ui, now);
        crate::ui::code::overlay(self, ui, now);
        crate::ui::circuit::keys(self, ui, now);
        self.keyboard(ui, now);
        self.context_menu(ui, &resp, now);
    }

    fn page_footer(&mut self, ui: &mut Ui, now: f64) -> bool {
        use egui_phosphor::regular as ph;
        for i in 0..self.doc.pages.len() {
            let pr = self.page_rect(i);
            let visible = pr.intersect(self.canvas_rect);
            if visible.width() < 1.0 {
                continue;
            }
            let center = pos2(visible.center().x, pr.bottom() + 21.);
            if !self.canvas_rect.expand(16.).contains(center) {
                continue;
            }
            for (style, icon, tip, dx) in [
                (false, ph::PLUS, "Ajouter une page ici", -19.0),
                (true, ph::PALETTE, "Personnaliser cette page", 19.0),
            ] {
                let rect = Rect::from_center_size(center + vec2(dx, 0.), vec2(32., 30.));
                let resp = ui
                    .interact(
                        rect,
                        Id::new(("page-footer", self.doc.pages[i].id, style)),
                        Sense::click(),
                    )
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text(tip);
                let (bg, ink) = if style {
                    (
                        if resp.hovered() {
                            theme::ORANGE_WASH
                        } else {
                            theme::SURFACE
                        },
                        theme::ORANGE_DARK,
                    )
                } else {
                    (
                        if resp.hovered() {
                            theme::ORANGE_DARK
                        } else {
                            theme::ORANGE
                        },
                        Color32::WHITE,
                    )
                };
                ui.painter().rect(
                    rect,
                    10.,
                    bg,
                    Stroke::new(1., theme::BORDER),
                    StrokeKind::Outside,
                );
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    icon,
                    egui::FontId::proportional(18.),
                    ink,
                );
                if resp.clicked() {
                    self.finish_editing(now);
                    self.sel.clear();
                    self.page = i;
                    if style {
                        self.open_page_style = true;
                    } else if self.flow_mode() {
                        if let Some(e) = self.doc.pages[i].elements.iter().rev().find(|e| e.flow) {
                            self.sel.push(e.id);
                        }
                        crate::docflow::insert_break(self, ui.ctx(), now);
                    } else {
                        self.add_page(now);
                    }
                    return true;
                }
            }
        }
        false
    }

    fn page_header(&mut self, ui: &mut Ui, i: usize, pr: Rect) {
        let y = pr.top() - 22.0;
        let n = self.doc.pages.len();
        ui.painter().text(
            pos2(pr.left(), y),
            Align2::LEFT_CENTER,
            format!("Page {} / {}", i + 1, n),
            theme::semibold(12.0),
            theme::INK2,
        );
        if self.review.is_some() {
            return;
        }
        let mut x = pr.right();
        let buttons: [(&str, &str, u8); 4] = [
            (egui_phosphor::regular::TRASH, "Supprimer la page", 0),
            (egui_phosphor::regular::COPY, "Dupliquer la page", 1),
            (egui_phosphor::regular::ARROW_DOWN, "Descendre la page", 2),
            (egui_phosphor::regular::ARROW_UP, "Monter la page", 3),
        ];
        let now = ui.input(|inp| inp.time);
        for (icon, tip, action) in buttons {
            let r = Rect::from_center_size(pos2(x - 12.0, y), vec2(24.0, 24.0));
            x -= 28.0;
            let disabled =
                (action == 0 && n <= 1) || (action == 3 && i == 0) || (action == 2 && i + 1 == n);
            let resp = ui.interact(
                r,
                Id::new(("page-btn", i, action)),
                if disabled {
                    Sense::hover()
                } else {
                    Sense::click()
                },
            );
            let color = if disabled {
                theme::MUTED.gamma_multiply(0.5)
            } else if resp.hovered() {
                theme::INK
            } else {
                theme::INK2
            };
            if resp.hovered() && !disabled {
                ui.painter().rect_filled(r, 6.0, theme::PAPER2);
            }
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                icon,
                egui::FontId::proportional(14.0),
                color,
            );
            let clicked = resp.clicked();
            resp.on_hover_text(tip);
            if clicked {
                match action {
                    0 => self.delete_page(i, now),
                    1 => self.duplicate_page(i, now),
                    2 => self.move_page(i, false, now),
                    _ => self.move_page(i, true, now),
                }
            }
        }
    }

    fn sync_editing_height(&mut self, painter: &egui::Painter) {
        let Some(id) = self.editing else { return };
        if let Some(e) = self.doc.get_mut(id) {
            if let Kind::Text(t) = &e.kind {
                let lay = text::layout(painter, t, e.w, 1.0, Mode::Edit);
                let h = text::block_height(t, lay.galley.rect.height(), 1.0);
                e.h = if e.table_row.is_some() { h.max(e.h) } else { h };
            }
        }
    }

    fn input_navigation(&mut self, ui: &mut Ui, resp: &egui::Response) {
        let (scroll, zoom_delta, pointer, mods) = ui.input(|i| {
            (
                i.smooth_scroll_delta,
                i.zoom_delta(),
                i.pointer.hover_pos(),
                i.modifiers,
            )
        });
        if resp.contains_pointer() {
            if zoom_delta != 1.0 {
                if let Some(p) = pointer {
                    self.set_zoom_at(self.zoom * zoom_delta, p);
                }
            } else if scroll != Vec2::ZERO {
                let d = if mods.shift && scroll.x == 0.0 {
                    vec2(scroll.y, 0.0)
                } else {
                    scroll
                };
                self.scroll -= d;
                self.clamp_scroll();
            }
        }
        // Barre d'espace ou clic molette : déplacer la feuille.
        let space = ui.input(|i| i.key_down(Key::Space))
            && self.editing.is_none()
            && ui.ctx().memory(|m| m.focused().is_none());
        if space && resp.contains_pointer() && self.drag.is_none() {
            ui.ctx().set_cursor_icon(CursorIcon::Grab);
        }
        if let Some(Drag::Pan { last }) = &mut self.drag {
            if let Some(p) = pointer {
                let d = p - *last;
                *last = p;
                self.scroll -= d;
                self.clamp_scroll();
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            }
            if !ui.input(|i| i.pointer.any_down()) {
                self.drag = None;
            }
        } else if (space && ui.input(|i| i.pointer.primary_pressed()))
            || ui.input(|i| i.pointer.button_pressed(egui::PointerButton::Middle))
        {
            if let Some(p) = pointer.filter(|p| resp.rect.contains(*p)) {
                self.drag = Some(Drag::Pan { last: p });
            }
        }
    }

    fn pointer(&mut self, ui: &mut Ui, resp: &egui::Response, now: f64) {
        if matches!(self.drag, Some(Drag::Pan { .. })) {
            return;
        }
        let (pos, pressed, down, released, mods, double) = ui.input(|i| {
            (
                i.pointer.interact_pos(),
                i.pointer.primary_pressed(),
                i.pointer.primary_down(),
                i.pointer.primary_released(),
                i.modifiers,
                i.pointer
                    .button_double_clicked(egui::PointerButton::Primary),
            )
        });
        let Some(pos) = pos else { return };
        let inside = resp.rect.contains(pos);
        // Un panneau ou une fenêtre au-dessus de la toile capte le clic.
        let over_other = ui
            .ctx()
            .layer_id_at(pos)
            .is_some_and(|l| l != ui.layer_id());
        if self.map_pointer(ui, pos, inside && !over_other, pressed, double, now) {
            return;
        }
        // Circuits, programmes, frises : leurs clics à eux (pièces, bouton Exécuter, jalons).
        let ok = inside && !over_other;
        if crate::ui::code::pointer(self, ui, pos, ok, pressed, double, now)
            || crate::ui::circuit::pointer(self, ui, pos, ok, pressed, down, released, now)
            || crate::ui::sciences::pointer(self, ui, pos, ok, pressed, down, released, now)
            || crate::ui::frise::pointer(self, ui, pos, ok, pressed, now)
        {
            self.drag = None;
            return;
        }
        if self.ink_pointer(ui, pos, inside && !over_other, pressed, down, released, now) {
            return;
        }

        let grip = if ok && self.drag.is_none() {
            self.flow_grip(pos)
        } else {
            None
        };
        if self.drag.is_none()
            && inside
            && !over_other
            && grip.is_some()
            && self.handle_at(pos).is_none()
        {
            ui.ctx().set_cursor_icon(CursorIcon::Grab);
        } else if self.drag.is_none() && inside && !over_other {
            if let Some(h) = self.handle_at(pos) {
                let rot = self.first_selected().map(|e| e.rotation).unwrap_or(0.0);
                ui.ctx().set_cursor_icon(h.cursor(rot));
            } else if let Some(pi) = self.page_at(pos) {
                let hit = self.element_at(pi, pos);
                let flow_text = self.flow_mode()
                    && hit
                        .and_then(|id| self.doc.get(id))
                        .is_none_or(|e| e.flow && matches!(e.kind, Kind::Text(_)));
                if flow_text {
                    ui.ctx().set_cursor_icon(CursorIcon::Text);
                } else if let Some(id) = hit {
                    let locked = self.doc.get(id).is_some_and(|e| e.locked);
                    if self.editing != Some(id) {
                        ui.ctx().set_cursor_icon(if locked {
                            CursorIcon::Default
                        } else {
                            CursorIcon::Move
                        });
                    }
                }
            }
        }

        if double && inside && !over_other {
            if let Some(pi) = self.page_at(pos) {
                if let Some(id) = self.element_at(pi, pos) {
                    if matches!(
                        self.doc.get(id),
                        Some(Element {
                            kind: Kind::Math(_),
                            locked: false,
                            ..
                        })
                    ) {
                        self.drag = None;
                        self.math_request = Some(id);
                        return;
                    }
                    if matches!(self.doc.get(id).map(|e| &e.kind), Some(Kind::Text(_)))
                        && self.editing != Some(id)
                    {
                        self.drag = None;
                        self.start_editing(id);
                        ui.ctx()
                            .memory_mut(|m| m.request_focus(Id::new(("edit", id))));
                        return;
                    }
                }
            }
        }

        if pressed && inside && !over_other {
            // Poignée de largeur du paragraphe en cours d'écriture (mode Document).
            if let (Some(eid), Some(h)) = (
                self.editing.filter(|_| self.flow_mode()),
                self.handle_at(pos),
            ) {
                self.sel = vec![eid];
                self.begin_handle_drag(h, pos);
                return;
            }
            // Clic dans le texte en cours d'édition : le champ de saisie s'en occupe.
            if let Some(eid) = self.editing {
                if let Some((pi, _)) = self.doc.locate(eid) {
                    if self.element_at(pi, pos) == Some(eid) {
                        return;
                    }
                }
                self.finish_editing(now);
                ui.ctx().memory_mut(|m| m.stop_text_input());
            }
            self.context = None;
            // Poignée ⋮⋮ dans la marge : on prend le bloc pour le ranger ailleurs.
            if let (Some((id, _)), None) = (grip, self.handle_at(pos)) {
                if let (Some((pi, _)), Some(e)) = (self.doc.locate(id), self.doc.get(id)) {
                    let grab = self.page_view(pi).to_page(pos) - e.rect().min;
                    self.page = pi;
                    self.sel = vec![id];
                    self.drag = Some(Drag::Reorder {
                        id,
                        grab,
                        start: pos,
                        cur: pos,
                        moved: false,
                    });
                    return;
                }
            }
            if self.flow_mode() && self.handle_at(pos).is_none() {
                if let Some(pi) = self.page_at(pos) {
                    self.page = pi;
                    if self.flow_press(ui, pi, pos, now) {
                        return;
                    }
                }
            }
            if let Some(h) = self.handle_at(pos) {
                self.begin_handle_drag(h, pos);
            } else if let Some(pi) = self.page_at(pos) {
                self.page = pi;
                let pp = self.page_view(pi).to_page(pos);
                if let Some(id) = self.element_at(pi, pos) {
                    let ids = if mods.alt {
                        vec![id]
                    } else {
                        self.members(pi, id)
                    };
                    if mods.shift || mods.command {
                        if self.sel.contains(&id) {
                            self.sel.retain(|s| !ids.contains(s));
                        } else {
                            let doc = &self.doc;
                            self.sel.retain(|s| {
                                doc.locate(*s).is_some_and(|(p, _)| p == pi) && !ids.contains(s)
                            });
                            self.sel.extend(ids);
                        }
                    } else if mods.alt || !ids.iter().all(|s| self.sel.contains(s)) {
                        self.sel = ids;
                    }
                    let orig: Vec<(u64, f32, f32)> = self
                        .sel
                        .iter()
                        .filter_map(|s| self.doc.get(*s))
                        .filter(|e| !e.locked)
                        .map(|e| (e.id, e.x, e.y))
                        .collect();
                    self.drag = Some(Drag::Move {
                        start: pp,
                        orig,
                        page: pi,
                        moved: false,
                    });
                } else {
                    if !mods.shift {
                        self.sel.clear();
                    }
                    self.drag = Some(Drag::Marquee {
                        page: pi,
                        start: pp,
                        cur: pp,
                    });
                }
            } else {
                self.sel.clear();
            }
        }

        if down {
            self.update_drag(pos, mods, now);
        }
        if let Some(Drag::Reorder { moved, .. }) = &self.drag {
            ui.ctx().set_cursor_icon(if *moved {
                CursorIcon::Grabbing
            } else {
                CursorIcon::Grab
            });
            if *moved {
                ui.ctx().request_repaint();
            }
        }
        if released {
            if let Some(Drag::Reorder {
                id,
                cur,
                moved: true,
                ..
            }) = self.drag
            {
                self.drop_block(id, cur, now);
            }
            self.end_drag();
        }
    }

    /// Mode Document : la poignée ⋮⋮ sous la souris (bloc du fil, dans la marge gauche).
    fn flow_grip(&self, pos: Pos2) -> Option<(u64, Pos2)> {
        if self.code_editing.is_some() || self.circuit_edit.is_some() {
            return None;
        }
        let (pi, id) = self.flow_row_at(pos)?;
        let c = self.grip_center(self.doc.get(id)?, self.page_view(pi));
        Rect::from_center_size(c, vec2(22.0, 28.0))
            .contains(pos)
            .then_some((id, c))
    }

    fn grip_center(&self, e: &Element, v: View) -> Pos2 {
        let m = self.doc.margin.clamp(24.0, self.doc.width * 0.3);
        let first_line = match &e.kind {
            Kind::Text(t) => (t.size * t.line_height + t.padding * 2.0 + t.label_height()).min(e.h),
            _ => e.h.min(40.0),
        };
        let x = v.to_screen(pos2(e.x.max(m), 0.0)).x - 16.0;
        let y = v.to_screen(pos2(0.0, e.y + first_line * 0.5)).y;
        pos2(x, y)
    }

    /// Le bloc survolé (sa rangée) : pour montrer la poignée.
    fn flow_row_at(&self, pos: Pos2) -> Option<(usize, u64)> {
        if !self.flow_mode() || self.review.is_some() || self.drag.is_some() {
            return None;
        }
        let pi = self.page_at(pos)?;
        let pp = self.page_view(pi).to_page(pos);
        let m = self.doc.margin.clamp(24.0, self.doc.width * 0.3);
        // Dans une rangée de blocs côte à côte : le bloc le plus à droite dont la marge (34 px
        // à sa gauche, pour la poignée) est déjà passée.
        self.doc.pages[pi]
            .elements
            .iter()
            .filter(|e| {
                e.flow
                    && !e.locked
                    && pp.y >= e.y - 2.0
                    && pp.y <= e.y + e.h.max(20.0) + 2.0
                    && pp.x >= e.x.max(m) - 34.0
                    && pp.x <= self.doc.width - m + 8.0
            })
            .max_by(|a, b| a.x.total_cmp(&b.x))
            .map(|e| (pi, e.id))
    }

    /// Où se range un bloc lâché en `pos` : devant le premier bloc dont le milieu est plus bas.
    fn drop_slot(&self, id: u64, pos: Pos2) -> Option<DropSlot> {
        let n = self.doc.pages.len();
        let page = self.page_at(pos).unwrap_or_else(|| {
            (0..n)
                .min_by(|&a, &b| {
                    let da = (self.page_rect(a).center().y - pos.y).abs();
                    let db = (self.page_rect(b).center().y - pos.y).abs();
                    da.total_cmp(&db)
                })
                .unwrap_or(0)
        });
        let pp = self.page_view(page).to_page(pos);
        let flows: Vec<&Element> = self.doc.pages[page]
            .elements
            .iter()
            .filter(|e| e.flow && e.id != id)
            .collect();
        let (m, col) = crate::docflow::colonne(&self.doc);
        let large = |e: &Element| e.w >= col - 1.0;
        // Souris dans une rangée de blocs étroits : la place se choisit de gauche à droite.
        let dans_rangee = |e: &&&Element| !large(e) && pp.y >= e.y && pp.y <= e.y + e.h;
        if let Some(r) = flows.iter().find(dans_rangee) {
            let rangee: Vec<&&Element> = flows
                .iter()
                .filter(|e| (e.y - r.y).abs() < 0.5 && !large(e))
                .collect();
            let (haut, bas) = (r.y, rangee.iter().map(|e| e.y + e.h).fold(r.y, f32::max));
            if let Some(e) = rangee.iter().find(|e| e.x + e.w * 0.5 > pp.x) {
                return Some(DropSlot {
                    page,
                    y: e.y,
                    before: Some(e.id),
                    colonne: Some((e.x - crate::docflow::ECART * 0.5, haut, bas)),
                });
            }
            let last = rangee.last().unwrap();
            let next = flows
                .iter()
                .skip_while(|e| e.id != last.id)
                .nth(1)
                .map(|e| e.id)
                .or_else(|| {
                    self.doc.pages[page + 1..]
                        .iter()
                        .flat_map(|p| p.elements.iter())
                        .find(|e| e.flow && e.id != id)
                        .map(|e| e.id)
                });
            let x = (last.x + last.w + crate::docflow::ECART * 0.5).min(m + col);
            return Some(DropSlot {
                page,
                y: haut,
                before: next,
                colonne: Some((x, haut, bas)),
            });
        }
        if let Some(e) = flows.iter().find(|e| e.y + e.h * 0.5 > pp.y) {
            return Some(DropSlot {
                page,
                y: e.y - 5.0,
                before: Some(e.id),
                colonne: None,
            });
        }
        let y = flows
            .last()
            .map(|e| e.y + e.h + 5.0)
            .unwrap_or(self.doc.margin);
        // Après le dernier bloc de la page : devant le premier bloc des pages suivantes.
        let before = self.doc.pages[page + 1..]
            .iter()
            .flat_map(|p| p.elements.iter())
            .find(|e| e.flow && e.id != id)
            .map(|e| e.id);
        Some(DropSlot {
            page,
            y,
            before,
            colonne: None,
        })
    }

    /// Range le bloc `id` à sa nouvelle place dans le fil ; la mise en page suit seule.
    fn drop_block(&mut self, id: u64, pos: Pos2, now: f64) {
        let Some(slot) = self.drop_slot(id, pos) else {
            return;
        };
        // Même place qu'avant : rien à faire (ni pas d'historique).
        let order: Vec<u64> = crate::docflow::order(&self.doc)
            .into_iter()
            .map(|(p, i)| self.doc.pages[p].elements[i].id)
            .collect();
        let at = order.iter().position(|x| *x == id);
        let next = at.and_then(|k| order.get(k + 1).copied());
        if next == slot.before {
            return;
        }
        let Some((p, i)) = self.doc.locate(id) else {
            return;
        };
        self.checkpoint();
        let e = self.doc.pages[p].elements.remove(i);
        match slot.before.and_then(|b| self.doc.locate(b)) {
            Some((bp, bi)) => self.doc.pages[bp].elements.insert(bi, e),
            None => {
                let last = self.doc.pages.len() - 1;
                let k = self.doc.pages[last]
                    .elements
                    .iter()
                    .rposition(|x| x.flow)
                    .map(|k| k + 1)
                    .unwrap_or(0);
                self.doc.pages[last].elements.insert(k, e);
            }
        }
        self.sel = vec![id];
        self.touched(now);
    }

    /// Mode Document : `n` blocs de texte côte à côte (colonnes), après le paragraphe en cours.
    pub fn insert_text_blocks(&mut self, n: usize, now: f64) {
        let (_, col) = crate::docflow::colonne(&self.doc);
        let w = crate::docflow::part(col, n.max(1));
        let mut first = None;
        for _ in 0..n.max(1) {
            let mut e = crate::docflow::paragraph("normal", "");
            e.largeur = if n > 1 {
                Some(w)
            } else {
                Some(crate::docflow::part(col, 2))
            };
            first.get_or_insert(e.id);
            self.flow_insert(e, None, now);
        }
        if let Some(id) = first {
            self.finish_editing(now);
            self.start_editing(id);
            self.pending_caret = Some(Caret::Index(0));
            self.sel = vec![id];
        }
    }

    /// Mode Document : les blocs étroits vides se voient (pointillés), à l'écran seulement.
    fn paint_text_blocks(&self, painter: &egui::Painter) {
        if !self.flow_mode() || self.review.is_some() {
            return;
        }
        let (_, col) = crate::docflow::colonne(&self.doc);
        for (pi, page) in self.doc.pages.iter().enumerate() {
            let v = self.page_view(pi);
            for e in page
                .elements
                .iter()
                .filter(|e| e.flow && e.w < col - 1.0 && matches!(e.kind, Kind::Text(_)))
            {
                let r = v.rect(e.rect()).expand(4.0);
                let vide = matches!(&e.kind, Kind::Text(t) if t.text.trim().is_empty());
                // Bloc rempli : ses bords ne se montrent qu'au survol ou pendant l'écriture.
                let survol = painter
                    .ctx()
                    .pointer_hover_pos()
                    .is_some_and(|p| r.contains(p))
                    || self.editing == Some(e.id)
                    || self.sel.contains(&e.id);
                if !vide && !survol {
                    continue;
                }
                let st = Stroke::new(
                    1.0,
                    theme::MUTED.gamma_multiply(if vide { 0.55 } else { 0.35 }),
                );
                let dash = |a: Pos2, b: Pos2| {
                    let d = b - a;
                    let n = (d.length() / 7.0).floor() as i32;
                    for k in (0..n).step_by(2) {
                        painter.line_segment(
                            [
                                a + d * (k as f32 / n as f32),
                                a + d * ((k + 1) as f32 / n as f32),
                            ],
                            st,
                        );
                    }
                };
                dash(r.left_top(), r.right_top());
                dash(r.right_top(), r.right_bottom());
                dash(r.right_bottom(), r.left_bottom());
                dash(r.left_bottom(), r.left_top());
                if vide && self.editing != Some(e.id) {
                    painter.text(
                        r.left_center() + vec2(8.0, 0.0),
                        Align2::LEFT_CENTER,
                        "Bloc de texte",
                        egui::FontId::proportional(12.0 * self.zoom.min(1.4)),
                        theme::MUTED.gamma_multiply(0.8),
                    );
                }
            }
        }
    }

    /// Mode Document : la poignée ⋮⋮ du bloc survolé, et pendant un glisser le bloc qui suit
    /// la souris et le trait orange de sa future place.
    fn paint_flow_drag(&self, ui: &Ui, painter: &egui::Painter, art: &mut ArtCache) {
        if !self.flow_mode() || self.review.is_some() {
            return;
        }
        let pointer = ui.ctx().pointer_hover_pos();
        // Poignée : apparaît au survol de la rangée, plus franche sous la souris.
        let shown = match &self.drag {
            Some(Drag::Reorder {
                id, moved: false, ..
            }) => self.doc.locate(*id).map(|(p, _)| (p, *id)),
            None => pointer.and_then(|p| self.flow_row_at(p)),
            _ => None,
        };
        if let Some((pi, id)) = shown {
            if let Some(e) = self.doc.get(id) {
                let c = self.grip_center(e, self.page_view(pi));
                let r = Rect::from_center_size(c, vec2(18.0, 24.0));
                let hot = pointer.is_some_and(|p| r.expand(2.0).contains(p)) || self.drag.is_some();
                let t = motion::animate(
                    ui.ctx(),
                    Id::new(("grip", id)),
                    if hot { 1.0 } else { 0.0 },
                    0.15,
                    motion::ease_out,
                );
                if t > 0.01 {
                    painter.rect_filled(r, 5.0, theme::INK.gamma_multiply(0.07 * t));
                }
                let col = theme::MUTED.gamma_multiply(0.55 + 0.45 * t);
                for k in 0..3 {
                    for j in 0..2 {
                        painter.circle_filled(
                            c + vec2(-3.0 + 6.0 * j as f32, -6.0 + 6.0 * k as f32),
                            1.6,
                            col,
                        );
                    }
                }
            }
        }
        let Some(Drag::Reorder {
            id,
            grab,
            cur,
            moved: true,
            ..
        }) = &self.drag
        else {
            return;
        };
        let Some((spi, _)) = self.doc.locate(*id) else {
            return;
        };
        let Some(src) = self.doc.get(*id) else { return };
        // La place d'origine s'efface.
        let sr = self.page_view(spi).rect(src.rect()).expand(3.0);
        painter.rect_filled(
            sr,
            6.0,
            self.doc.pages[spi]
                .background
                .to_egui()
                .gamma_multiply(0.75),
        );
        // Le bloc suit la souris, un peu transparent, avec une ombre douce.
        let gp_page = self.page_at(*cur).unwrap_or(spi);
        let v = self.page_view(gp_page);
        let mut ghost = src.clone();
        let at = v.to_page(*cur) - *grab;
        ghost.x = at.x;
        ghost.y = at.y;
        let gr = v.rect(ghost.rect());
        for (d, a) in [(2.0, 14u8), (8.0, 8), (16.0, 4)] {
            painter.rect_filled(
                gr.translate(vec2(0.0, d * 0.5)).expand(d * 0.5),
                8.0,
                Color32::from_black_alpha(a),
            );
        }
        painter.rect_filled(
            gr.expand(2.0),
            8.0,
            self.doc.pages[spi].background.to_egui(),
        );
        let mut gp = painter.clone();
        gp.set_opacity(0.85);
        let opts = Opts {
            editing: None,
            issues: None,
            reveal: None,
            shadow: false,
            code_editing: None,
        };
        render::element(&gp, art, &self.doc, &ghost, v, &opts);
        painter.rect_stroke(
            gr.expand(2.0),
            8.0,
            Stroke::new(1.0, theme::ORANGE.gamma_multiply(0.6)),
            StrokeKind::Outside,
        );
        // Le trait d'insertion, par-dessus : on voit où le bloc tombera.
        if let Some(slot) = self.drop_slot(*id, *cur) {
            let v = self.page_view(slot.page);
            let m = self.doc.margin.clamp(24.0, self.doc.width * 0.3);
            let (a, b) = match slot.colonne {
                Some((x, haut, bas)) => (v.to_screen(pos2(x, haut)), v.to_screen(pos2(x, bas))),
                None => (
                    v.to_screen(pos2(m, slot.y)),
                    v.to_screen(pos2(self.doc.width - m, slot.y)),
                ),
            };
            painter.line_segment([a, b], Stroke::new(2.0, theme::ORANGE));
            painter.circle_stroke(a, 3.5, Stroke::new(2.0, theme::ORANGE));
            painter.circle_filled(a, 2.0, Color32::WHITE);
        }
    }

    fn begin_handle_drag(&mut self, h: Handle, pos: Pos2) {
        let Some((pi, _)) = self.doc.locate(self.sel[0]) else {
            return;
        };
        let pp = self.page_view(pi).to_page(pos);
        let els: Vec<Element> = self.selected().into_iter().cloned().collect();
        if els.is_empty() {
            return;
        }
        match h {
            Handle::Rotate => {
                let e = &els[0];
                let c = e.center();
                self.drag = Some(Drag::Rotate {
                    id: e.id,
                    center: c,
                    start_angle: (pp - c).angle(),
                    orig: e.rotation,
                    page: pi,
                });
            }
            Handle::LineA | Handle::LineB => {
                self.drag = Some(Drag::LineEnd {
                    id: els[0].id,
                    end_b: h == Handle::LineB,
                    page: pi,
                });
            }
            _ => {
                let group = els
                    .iter()
                    .map(|e| e.bounds())
                    .reduce(|a, b| a.union(b))
                    .unwrap();
                self.drag = Some(Drag::Resize {
                    handle: h,
                    orig: els,
                    group,
                    page: pi,
                });
            }
        }
        self.checkpoint();
    }

    fn update_drag(&mut self, pos: Pos2, mods: Modifiers, now: f64) {
        let Some(drag) = self.drag.take() else { return };
        let drag = match drag {
            Drag::Move {
                start,
                orig,
                page,
                mut moved,
            } => {
                let pp = self.page_view(page).to_page(pos);
                let mut d = pp - start;
                if !moved && d.length() * self.zoom < 3.0 {
                    self.drag = Some(Drag::Move {
                        start,
                        orig,
                        page,
                        moved,
                    });
                    return;
                }
                if !moved {
                    self.checkpoint();
                    moved = true;
                }
                if mods.shift {
                    if d.x.abs() > d.y.abs() {
                        d.y = 0.0
                    } else {
                        d.x = 0.0
                    }
                }
                self.guides.clear();
                if !mods.alt {
                    d = self.snap_move(page, &orig, d);
                }
                for (id, x, y) in &orig {
                    if let Some(e) = self.doc.get_mut(*id) {
                        e.x = x + d.x;
                        e.y = y + d.y;
                    }
                }
                self.touched(now);
                Drag::Move {
                    start,
                    orig,
                    page,
                    moved,
                }
            }
            Drag::Reorder {
                id,
                grab,
                start,
                moved,
                ..
            } => {
                let moved = moved || (pos - start).length() > 4.0;
                Drag::Reorder {
                    id,
                    grab,
                    start,
                    cur: pos,
                    moved,
                }
            }
            Drag::Resize {
                handle,
                orig,
                group,
                page,
            } if orig.len() == 1
                && orig[0].flow
                && self.flow_mode()
                && matches!(orig[0].kind, Kind::Text(_)) =>
            {
                // Paragraphe : largeur depuis son bord gauche, aimantée sur ½, ⅓, ⅔ et toute
                // la colonne (Alt : sans aimant). Les blocs étroits se rangent côte à côte.
                let pp = self.page_view(page).to_page(pos);
                let o = &orig[0];
                let (_, col) = crate::docflow::colonne(&self.doc);
                let mut w = (pp.x - o.x).clamp(60.0_f32.min(col), col);
                if !mods.alt {
                    let th = 10.0 / self.zoom;
                    let crans = [
                        col,
                        crate::docflow::part(col, 2),
                        crate::docflow::part(col, 3),
                        2.0 * crate::docflow::part(col, 3) + crate::docflow::ECART,
                    ];
                    if let Some(c) = crans
                        .iter()
                        .copied()
                        .filter(|c| (w - c).abs() < th)
                        .min_by(|a, b| (w - a).abs().total_cmp(&(w - b).abs()))
                    {
                        w = c;
                    }
                }
                if let Some(e) = self.doc.get_mut(o.id) {
                    e.largeur = if w >= col - 1.0 { None } else { Some(w) };
                    e.w = w;
                    if handle.corner() {
                        if let (Kind::Text(t), Kind::Text(before)) = (&mut e.kind, &o.kind) {
                            t.resize_from(before, w / o.w.max(0.01));
                        }
                    }
                }
                self.touched(now);
                Drag::Resize {
                    handle,
                    orig,
                    group,
                    page,
                }
            }
            Drag::Resize {
                handle,
                orig,
                group,
                page,
            } if orig.len() == 1 && orig[0].flow && self.flow_mode() => {
                // Bloc du fil : il reste centré dans la colonne, sa taille suit la souris des
                // deux côtés, proportions gardées.
                let pp = self.page_view(page).to_page(pos);
                let o = &orig[0];
                let m = self.doc.margin.clamp(24.0, self.doc.width * 0.3);
                let col = self.doc.width - 2.0 * m;
                let cx = o.x + o.w * 0.5;
                let w = (2.0 * (pp.x - cx).abs()).clamp(48.0_f32.min(col), col);
                let k = w / o.w.max(1.0);
                if let Some(e) = self.doc.get_mut(o.id) {
                    e.w = w;
                    e.h = o.h * k;
                    e.x = cx - w * 0.5;
                    if let (Kind::Shape(s), Kind::Shape(before)) = (&mut e.kind, &o.kind) {
                        *s = before.clone();
                        s.resize_style(k);
                    }
                }
                self.touched(now);
                Drag::Resize {
                    handle,
                    orig,
                    group,
                    page,
                }
            }
            Drag::Resize {
                handle,
                orig,
                group,
                page,
            } => {
                let pp = self.page_view(page).to_page(pos);
                if orig.len() == 1 {
                    let mut e = orig[0].clone();
                    resize_one(&mut e, &orig[0], handle, pp, mods.shift);
                    if let Some(t) = self.doc.get_mut(e.id) {
                        *t = e;
                    }
                } else {
                    // Groupe : mise à l'échelle uniforme depuis le coin opposé.
                    let (sx, sy) = handle.signs();
                    let anchor = pos2(
                        if sx > 0.0 {
                            group.left()
                        } else {
                            group.right()
                        },
                        if sy > 0.0 {
                            group.top()
                        } else {
                            group.bottom()
                        },
                    );
                    let d = (pp - anchor).abs();
                    let k = (d.dot(group.size()) / group.size().length_sq().max(1.0)).max(0.05);
                    for o in &orig {
                        if let Some(e) = self.doc.get_mut(o.id) {
                            scale_about(e, o, anchor, k);
                        }
                    }
                }
                self.touched(now);
                Drag::Resize {
                    handle,
                    orig,
                    group,
                    page,
                }
            }
            Drag::Rotate {
                id,
                center,
                start_angle,
                orig,
                page,
            } => {
                let pp = self.page_view(page).to_page(pos);
                let mut deg =
                    (orig + ((pp - center).angle() - start_angle).to_degrees()).rem_euclid(360.0);
                if mods.shift {
                    deg = (deg / 15.0).round() * 15.0;
                } else {
                    let near = (deg / 45.0).round() * 45.0;
                    if (deg - near).abs() < 4.0 {
                        deg = near;
                    }
                }
                if deg >= 359.5 {
                    deg = 0.0;
                }
                if let Some(e) = self.doc.get_mut(id) {
                    e.rotation = deg;
                }
                self.touched(now);
                Drag::Rotate {
                    id,
                    center,
                    start_angle,
                    orig,
                    page,
                }
            }
            Drag::LineEnd { id, end_b, page } => {
                let mut pp = self.page_view(page).to_page(pos);
                if let Some(e) = self.doc.get_mut(id) {
                    let other = if end_b {
                        pos2(e.x, e.y)
                    } else {
                        pos2(e.x + e.w, e.y + e.h)
                    };
                    if mods.shift {
                        // Contrainte à 45°
                        let d = pp - other;
                        let a = (d.angle() / std::f32::consts::FRAC_PI_4).round()
                            * std::f32::consts::FRAC_PI_4;
                        pp = other + Vec2::angled(a) * d.length();
                    }
                    if end_b {
                        e.w = pp.x - e.x;
                        e.h = pp.y - e.y;
                    } else {
                        e.x = pp.x;
                        e.y = pp.y;
                        e.w = other.x - pp.x;
                        e.h = other.y - pp.y;
                    }
                }
                self.touched(now);
                Drag::LineEnd { id, end_b, page }
            }
            Drag::Marquee { page, start, .. } => {
                let cur = self.page_view(page).to_page(pos);
                Drag::Marquee { page, start, cur }
            }
            other => other,
        };
        self.drag = Some(drag);
    }

    fn end_drag(&mut self) {
        if let Some(Drag::Marquee { page, start, cur }) = &self.drag {
            let r = Rect::from_two_pos(*start, *cur);
            if r.width() * self.zoom > 4.0 || r.height() * self.zoom > 4.0 {
                let elements = &self.doc.pages[*page].elements;
                let groups: HashSet<_> = elements
                    .iter()
                    .filter(|e| r.intersects(e.bounds()))
                    .filter_map(|e| e.group)
                    .collect();
                for e in elements {
                    if (r.intersects(e.bounds()) || e.group.is_some_and(|g| groups.contains(&g)))
                        && !self.sel.contains(&e.id)
                    {
                        self.sel.push(e.id);
                    }
                }
            }
        }
        self.drag = None;
        self.guides.clear();
    }

    /// Aimantation : bords et centres de la page et des autres éléments.
    fn snap_move(&mut self, page: usize, orig: &[(u64, f32, f32)], d: Vec2) -> Vec2 {
        let ids: HashSet<u64> = orig.iter().map(|o| o.0).collect();
        let moving = orig
            .iter()
            .filter_map(|(id, x, y)| {
                let mut e = self.doc.get(*id)?.clone();
                e.x = x + d.x;
                e.y = y + d.y;
                Some(e.bounds())
            })
            .reduce(|a, b| a.union(b));
        let Some(m) = moving else { return d };
        let (w, h) = (self.doc.width, self.doc.height);
        let mut xs = vec![0.0, w * 0.5, w];
        let mut ys = vec![0.0, h * 0.5, h];
        for e in &self.doc.pages[page].elements {
            if ids.contains(&e.id) {
                continue;
            }
            let b = e.bounds();
            xs.extend([b.left(), b.center().x, b.right()]);
            ys.extend([b.top(), b.center().y, b.bottom()]);
        }
        let th = SNAP_PX / self.zoom;
        let best = |cands: &[f32], mine: [f32; 3]| -> Option<(f32, f32)> {
            let mut best: Option<(f32, f32)> = None;
            for c in cands {
                for v in mine {
                    let delta = c - v;
                    if delta.abs() <= th && best.is_none_or(|(bd, _)| delta.abs() < bd.abs()) {
                        best = Some((delta, *c));
                    }
                }
            }
            best
        };
        let mut out = d;
        if let Some((dx, line)) = best(&xs, [m.left(), m.center().x, m.right()]) {
            out.x += dx;
            self.guides.push((page, Guide::V(line)));
        }
        if let Some((dy, line)) = best(&ys, [m.top(), m.center().y, m.bottom()]) {
            out.y += dy;
            self.guides.push((page, Guide::H(line)));
        }
        out
    }

    fn paint_selection(&self, painter: &egui::Painter) {
        let sel_color = theme::ORANGE;
        // Repères d'aimantation, en rose vif pour trancher sur l'orange.
        for (page, g) in &self.guides {
            let v = self.page_view(*page);
            let pr = self.page_rect(*page);
            let st = Stroke::new(1.0, Color32::from_rgb(0xF7, 0x25, 0x85));
            match g {
                Guide::V(x) => {
                    let sx = v.to_screen(pos2(*x, 0.0)).x;
                    painter.line_segment([pos2(sx, pr.top()), pos2(sx, pr.bottom())], st);
                }
                Guide::H(y) => {
                    let sy = v.to_screen(pos2(0.0, *y)).y;
                    painter.line_segment([pos2(pr.left(), sy), pos2(pr.right(), sy)], st);
                }
            }
        }
        if let Some(Drag::Marquee { page, start, cur }) = &self.drag {
            let v = self.page_view(*page);
            let r = Rect::from_two_pos(v.to_screen(*start), v.to_screen(*cur));
            painter.rect_filled(r, 2.0, theme::ORANGE.gamma_multiply(0.08));
            painter.rect_stroke(r, 2.0, Stroke::new(1.0, sel_color), StrokeKind::Inside);
        }
        let els = self.selected();
        if els.is_empty() {
            return;
        }
        let Some((pi, _)) = self.doc.locate(self.sel[0]) else {
            return;
        };
        let v = self.page_view(pi);
        let grouped = self.is_group();
        for e in els.iter().filter(|_| !grouped) {
            // Mode Document : pas de cadre autour du paragraphe où l'on écrit, comme dans un traitement de texte.
            if self.flow_mode()
                && e.flow
                && matches!(e.kind, Kind::Text(_))
                && self.editing == Some(e.id)
            {
                continue;
            }
            if e.is_line() {
                let a = v.to_screen(pos2(e.x, e.y));
                let b = v.to_screen(pos2(e.x + e.w, e.y + e.h));
                painter.line_segment([a, b], Stroke::new(1.0, sel_color));
                continue;
            }
            let pts: Vec<Pos2> = [
                pos2(0.0, 0.0),
                pos2(e.w, 0.0),
                pos2(e.w, e.h),
                pos2(0.0, e.h),
            ]
            .into_iter()
            .map(|q| render::local_to_screen(e, v, q))
            .collect();
            let st = Stroke::new(
                if self.editing == Some(e.id) { 1.0 } else { 1.5 },
                sel_color,
            );
            painter.add(egui::Shape::closed_line(pts, st));
            if e.locked {
                let tr = render::local_to_screen(e, v, pos2(e.w, 0.0));
                painter.text(
                    tr + vec2(4.0, -4.0),
                    Align2::LEFT_BOTTOM,
                    egui_phosphor::regular::LOCK_SIMPLE,
                    egui::FontId::proportional(14.0),
                    theme::ORANGE_DARK,
                );
            }
        }
        if els.len() > 1 {
            let group = els
                .iter()
                .map(|e| e.bounds())
                .reduce(|a, b| a.union(b))
                .unwrap();
            painter.rect_stroke(
                v.rect(group).expand(2.0),
                2.0,
                Stroke::new(1.0, sel_color.gamma_multiply(0.6)),
                StrokeKind::Outside,
            );
        }
        for (h, p) in self.handles() {
            match h {
                Handle::Rotate => {
                    let e = els[0];
                    let top = render::local_to_screen(e, v, pos2(e.w * 0.5, 0.0));
                    painter.line_segment([top, p], Stroke::new(1.0, sel_color));
                    painter.circle_filled(p, 9.0, Color32::WHITE);
                    painter.circle_stroke(p, 9.0, Stroke::new(1.5, sel_color));
                    painter.text(
                        p,
                        Align2::CENTER_CENTER,
                        egui_phosphor::regular::ARROWS_CLOCKWISE,
                        egui::FontId::proportional(11.0),
                        theme::ORANGE_DARK,
                    );
                }
                Handle::N | Handle::S | Handle::E | Handle::W => {
                    let horizontal = matches!(h, Handle::N | Handle::S);
                    let size = if horizontal {
                        vec2(18.0, 6.0)
                    } else {
                        vec2(6.0, 18.0)
                    };
                    let r = Rect::from_center_size(p, size);
                    let rot = Rot2::from_angle(if els.len() == 1 {
                        els[0].rotation.to_radians()
                    } else {
                        0.0
                    });
                    let pts: Vec<Pos2> = [
                        r.left_top(),
                        r.right_top(),
                        r.right_bottom(),
                        r.left_bottom(),
                    ]
                    .into_iter()
                    .map(|q| p + rot * (q - p))
                    .collect();
                    painter.add(egui::Shape::convex_polygon(
                        pts,
                        Color32::WHITE,
                        Stroke::new(1.5, sel_color),
                    ));
                }
                _ => {
                    painter.circle_filled(p, 6.0, Color32::WHITE);
                    painter.circle_stroke(p, 6.0, Stroke::new(1.5, sel_color));
                }
            }
        }
        // Taille et angle pendant le geste.
        if let Some(d) = &self.drag {
            let label = match d {
                Drag::Rotate { .. } => Some(format!("{:.0}°", els[0].rotation)),
                Drag::Resize { .. }
                    if els.len() == 1
                        && self.flow_mode()
                        && els[0].flow
                        && matches!(els[0].kind, Kind::Text(_)) =>
                {
                    let (_, col) = crate::docflow::colonne(&self.doc);
                    let w = els[0].w;
                    let nom = [
                        (col, "Toute la largeur"),
                        (crate::docflow::part(col, 2), "½ colonne"),
                        (crate::docflow::part(col, 3), "⅓ colonne"),
                        (
                            2.0 * crate::docflow::part(col, 3) + crate::docflow::ECART,
                            "⅔ colonne",
                        ),
                    ]
                    .into_iter()
                    .find(|(c, _)| (w - c).abs() < 0.5)
                    .map(|(_, n)| n.to_string());
                    Some(nom.unwrap_or_else(|| format!("{:.0} px", w)))
                }
                Drag::Resize { .. } if els.len() == 1 => {
                    Some(format!("{:.0} × {:.0}", els[0].w.abs(), els[0].h.abs()))
                }
                _ => None,
            };
            if let (Some(label), Some(p)) = (label, painter.ctx().pointer_latest_pos()) {
                let galley = painter.layout_no_wrap(label, theme::semibold(11.0), Color32::WHITE);
                let r = Rect::from_min_size(p + vec2(14.0, 14.0), galley.size() + vec2(12.0, 6.0));
                painter.rect_filled(r, 6.0, theme::INK);
                painter.galley(r.min + vec2(6.0, 3.0), galley, Color32::WHITE);
            }
        }
    }

    fn text_editing(&mut self, ui: &mut Ui, now: f64) {
        let Some(id) = self.editing else { return };
        let Some((pi, _)) = self.doc.locate(id) else {
            self.editing = None;
            return;
        };
        let v = self.page_view(pi);
        if self.flow_mode() && crate::docflow::keys(self, ui.ctx(), id, now) {
            return;
        }
        let Some(e) = self.doc.get(id).cloned() else {
            return;
        };
        let Kind::Text(props) = &e.kind else { return };
        let z = self.zoom;
        let left = v.to_screen(pos2(
            e.x + props.inner_left(),
            e.y + props.padding + props.label_height(),
        ));
        let wrap = text::wrap_width(props, e.w) * z;
        let height = (e.h - props.padding * 2.0 - props.label_height()).max(10.0) * z + 4.0;
        let rect = Rect::from_min_size(left, vec2(wrap, height));
        let mut buf = props.text.clone();
        let p2 = props.clone();
        let w = e.w;
        let mut layouter = move |ui: &Ui, s: &dyn egui::TextBuffer, _wrap: f32| {
            let (job, _, _) = text::build_job(&p2, s.as_str(), w, z, Mode::Edit);
            ui.painter().layout_job(job)
        };
        let tid = Id::new(("edit", id));
        let align = match props.align {
            Align::Center => egui::Align::Center,
            Align::Right => egui::Align::RIGHT,
            _ => egui::Align::LEFT,
        };
        let (reserve_tab, accepted) = calculation::accept(ui, tid, &mut buf);
        let edit = egui::TextEdit::multiline(&mut buf)
            .lock_focus(reserve_tab)
            .id(tid)
            .frame(egui::Frame::NONE)
            .margin(egui::Margin::ZERO)
            .desired_width(wrap)
            .desired_rows(1)
            .horizontal_align(align)
            // Pendant qu'on règle la largeur, le texte ne prend pas le glisser pour une sélection.
            .interactive(!matches!(self.drag, Some(Drag::Resize { .. })))
            .layouter(&mut layouter);
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(egui::Layout::top_down(egui::Align::LEFT)),
        );
        let out = edit.show(&mut child);
        if !out.response.has_focus() && ui.ctx().memory(|m| m.focused().is_none()) {
            out.response.request_focus();
        }
        let mut state = out.state.clone();
        if let Some(c) = self.pending_caret.take() {
            let ci = match c {
                Caret::Index(i) => egui::text::CCursor::new(i.min(buf.chars().count())),
                Caret::Pos(p) => out.galley.cursor_from_pos(p - out.galley_pos),
            };
            state
                .cursor
                .set_char_range(Some(egui::text::CCursorRange::one(ci)));
            state.clone().store(ui.ctx(), tid);
            ui.ctx().request_repaint();
        }
        if let Some(r) = state.cursor.char_range() {
            let row = out.galley.layout_from_cursor(r.primary).row;
            self.edit_rows = (row, out.galley.rows.len().max(1));
            if out.response.has_focus() && !self.keyboard_blocked {
                calculation::draw(ui, tid, &buf, r, &out.galley, out.galley_pos);
            }
        }
        if accepted || out.response.changed() {
            if let Some(Element {
                kind: Kind::Text(t),
                ..
            }) = self.doc.get_mut(id)
            {
                t.text = buf.clone();
            }
            self.touched(now);
        }
        // Fautes sous le texte en cours de saisie.
        let origin = out.galley_pos - vec2(out.galley.rect.left(), 0.0);
        if let Some(issues) = self.issues.get(&id).cloned() {
            let map: Vec<usize> = buf.char_indices().map(|(i, _)| i).collect();
            let lay = text::TextLayout {
                galley: out.galley.clone(),
                map,
                anchor_dx: 0.0,
                sections: Vec::new(),
            };
            render::squiggles(ui.painter(), &lay, &issues, origin, 0.0, z);
        }
        // Clic droit : propositions pour un mot souligné, carte pour un nom de lieu.
        if out.response.secondary_clicked() {
            if let Some(p) = ui.input(|i| i.pointer.interact_pos()) {
                let ci = out.galley.cursor_from_pos(p - origin).index.0;
                let byte = buf
                    .char_indices()
                    .nth(ci)
                    .map(|(b, _)| b)
                    .unwrap_or(buf.len());
                let issue = self.issues.get(&id).and_then(|is| {
                    is.iter()
                        .find(|i| i.range.start <= byte && byte <= i.range.end)
                        .cloned()
                });
                let place = crate::carte::place_in(&buf, byte);
                let formula = crate::ui::graph::formula_at(&buf, byte);
                self.context = Some(ContextTarget {
                    id,
                    issue,
                    place,
                    formula,
                });
            }
        }
        let target = self
            .context
            .as_ref()
            .filter(|c| c.id == id)
            .map(|c| (c.issue.clone(), c.place.clone()));
        out.response.context_menu(|ui| {
            ui.set_min_width(260.0);
            let (issue, place) = target.clone().unwrap_or_default();
            if let Some(src) = self
                .context
                .as_ref()
                .filter(|c| c.id == id)
                .and_then(|c| c.formula.clone())
            {
                if crate::ui::graph::menu_section(ui, self, &src) {
                    return;
                }
            }
            if let Some(issue) = &issue {
                crate::ui::proof::issue_menu(ui, self, id, issue, now);
            }
            if let Some(name) = &place {
                if issue.is_some() {
                    ui.separator();
                }
                crate::ui::carte::context_section(ui, self, name, now);
            } else if issue.is_none() {
                ui.label(egui::RichText::new("Aucune faute ici.").color(theme::INK2));
            }
        });
        // Raccourcis de mise en forme pendant la saisie.
        let shortcuts = [
            (Key::B, "**"),
            (Key::U, "__"),
            (Key::H, "=="),
            (Key::K, "!!"),
        ];
        for (key, marker) in shortcuts {
            if ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, key)) {
                self.wrap_selection(ui.ctx(), marker, now);
            }
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.finish_editing(now);
            ui.ctx().memory_mut(|m| m.stop_text_input());
        }
    }

    /// Tape `s` à la place du curseur (ou de la sélection) du texte en cours d'écriture.
    /// Faux s'il n'y a pas de texte ouvert.
    pub fn insert_text(&mut self, ctx: &egui::Context, s: &str, now: f64) -> bool {
        let Some(id) = self.editing else { return false };
        let tid = Id::new(("edit", id));
        let Some(mut state) = egui::TextEdit::load_state(ctx, tid) else {
            return false;
        };
        let Some(range) = state.cursor.char_range() else {
            return false;
        };
        let (a, b) = (
            range.primary.index.0.min(range.secondary.index.0),
            range.primary.index.0.max(range.secondary.index.0),
        );
        let Some(Element {
            kind: Kind::Text(t),
            ..
        }) = self.doc.get_mut(id)
        else {
            return false;
        };
        let byte = |k: usize| {
            t.text
                .char_indices()
                .nth(k)
                .map_or(t.text.len(), |(i, _)| i)
        };
        let (ba, bb) = (byte(a), byte(b));
        t.text.replace_range(ba..bb, s);
        let n = a + s.chars().count();
        state
            .cursor
            .set_char_range(Some(egui::text::CCursorRange::one(
                egui::text::CCursor::new(n),
            )));
        state.store(ctx, tid);
        ctx.memory_mut(|m| m.request_focus(tid));
        self.touched(now);
        true
    }

    /// Entoure la sélection du champ de saisie d'une balise (gras, surligné…).
    pub fn wrap_selection(&mut self, ctx: &egui::Context, marker: &str, now: f64) {
        let Some(id) = self.editing else { return };
        let tid = Id::new(("edit", id));
        let Some(mut state) = egui::TextEdit::load_state(ctx, tid) else {
            return;
        };
        let Some(range) = state.cursor.char_range() else {
            return;
        };
        let (a, b) = (
            range.primary.index.0.min(range.secondary.index.0),
            range.primary.index.0.max(range.secondary.index.0),
        );
        let Some(Element {
            kind: Kind::Text(t),
            ..
        }) = self.doc.get_mut(id)
        else {
            return;
        };
        let (s, na, nb) = text::toggle_marker(&t.text, a, b, marker);
        t.text = s;
        state
            .cursor
            .set_char_range(Some(egui::text::CCursorRange::two(
                egui::text::CCursor::new(na),
                egui::text::CCursor::new(nb),
            )));
        state.store(ctx, tid);
        ctx.memory_mut(|m| m.request_focus(tid));
        self.touched(now);
    }

    fn keyboard(&mut self, ui: &mut Ui, now: f64) {
        if self.keyboard_blocked
            || self.editing.is_some()
            || ui.ctx().memory(|m| m.focused().is_some())
        {
            return;
        }
        let ctx = ui.ctx().clone();
        if !self.sel.is_empty()
            && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND | Modifiers::ALT, Key::C))
        {
            self.copy_style();
            return;
        }
        if !self.sel.is_empty()
            && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND | Modifiers::ALT, Key::V))
        {
            self.paste_style(now);
            return;
        }
        if let Some(me) = self.map_edit.as_mut() {
            if me.bend.is_some()
                && ctx.input(|i| {
                    i.key_pressed(Key::Escape) || (i.modifiers.command && i.key_pressed(Key::Z))
                })
            {
                me.bend = None;
                return;
            }
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                if me.draft.is_empty() {
                    self.map_edit = None;
                } else {
                    me.draft.clear();
                }
                return;
            }
            if matches!(me.tool, MapTool::Zone | MapTool::Arrow) {
                if ctx.input(|i| {
                    i.key_pressed(Key::Backspace)
                        || i.key_pressed(Key::Delete)
                        || (!me.draft.is_empty() && i.modifiers.command && i.key_pressed(Key::Z))
                }) {
                    me.draft.pop();
                    return;
                }
                if ctx.input(|i| i.key_pressed(Key::Enter)) {
                    self.finish_map_path(now);
                    return;
                }
            }
        }
        let cmd = |k: Key| ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, k));
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z))
            || cmd(Key::Y)
        {
            self.redo(now);
        }
        if cmd(Key::Z) {
            self.undo(now);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::G)) {
            self.set_group(false, now);
        } else if cmd(Key::G) {
            self.set_group(true, now);
        }
        if cmd(Key::D) {
            self.duplicate_selected(now);
        }
        if cmd(Key::A) {
            self.sel = self.doc.pages[self.page]
                .elements
                .iter()
                .map(|e| e.id)
                .collect();
        }
        if cmd(Key::CloseBracket) {
            self.reorder(1, now);
        }
        if cmd(Key::OpenBracket) {
            self.reorder(-1, now);
        }
        // Copier / coller arrivent comme des événements traduits par egui.
        let events = ctx.input(|i| i.events.clone());
        for ev in events {
            match ev {
                egui::Event::Copy => self.copy(),
                egui::Event::Cut => {
                    self.copy();
                    self.delete_selected(now);
                }
                egui::Event::Paste(s) => {
                    if !self.paste(now) && !s.trim().is_empty() {
                        let e = crate::ui::presets::text_with(s.trim());
                        self.add(e, now);
                    }
                }
                _ => {}
            }
        }
        if ctx.input(|i| i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace)) {
            self.delete_selected(now);
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.sel.clear();
        }
        if ctx.input(|i| i.key_pressed(Key::Enter)) && self.sel.len() == 1 {
            let id = self.sel[0];
            self.start_editing(id);
        }
        let step = if ctx.input(|i| i.modifiers.shift) {
            10.0
        } else {
            1.0
        };
        let mut nudge = Vec2::ZERO;
        ctx.input(|i| {
            if i.key_pressed(Key::ArrowLeft) {
                nudge.x -= step;
            }
            if i.key_pressed(Key::ArrowRight) {
                nudge.x += step;
            }
            if i.key_pressed(Key::ArrowUp) {
                nudge.y -= step;
            }
            if i.key_pressed(Key::ArrowDown) {
                nudge.y += step;
            }
        });
        if nudge != Vec2::ZERO && !self.sel.is_empty() {
            // Un seul pas d'historique pour une rafale de flèches.
            if now - self.last_change > 0.6 {
                self.checkpoint();
            }
            for id in self.sel.clone() {
                if let Some(e) = self.doc.get_mut(id) {
                    if !e.locked {
                        e.x += nudge.x;
                        e.y += nudge.y;
                    }
                }
            }
            self.touched(now);
        }
        // Ajouts rapides au clavier : T texte, R rectangle, O rond, L flèche.
        let plain = |k: Key| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, k));
        if plain(Key::T) {
            self.add(crate::ui::presets::body_text(), now);
            ctx.memory_mut(|m| m.request_focus(Id::new(("edit", self.sel[0]))));
        }
        if plain(Key::R) {
            self.add(crate::ui::presets::shape(ShapeKind::Rect), now);
        }
        if plain(Key::O) {
            self.add(crate::ui::presets::shape(ShapeKind::Ellipse), now);
        }
        if plain(Key::L) {
            self.add(crate::ui::presets::arrow(true), now);
        }
    }

    fn context_menu(&mut self, ui: &mut Ui, resp: &egui::Response, now: f64) {
        // Clic droit hors édition : sélectionne l'élément visé et repère une faute éventuelle.
        if resp.secondary_clicked() && self.editing.is_none() {
            if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                self.context = None;
                if let Some(pi) = self.page_at(pos) {
                    self.page = pi;
                    match self.element_at(pi, pos) {
                        Some(id) => {
                            if !self.sel.contains(&id) {
                                self.sel = self.members(pi, id);
                            }
                            let byte = self.text_byte_at(ui.painter(), pi, id, pos);
                            let (issue, place) = match (byte, self.doc.get(id).map(|e| &e.kind)) {
                                (Some(b), Some(Kind::Text(t))) => (
                                    self.issues.get(&id).and_then(|is| {
                                        is.iter()
                                            .find(|i| i.range.start <= b && b <= i.range.end)
                                            .cloned()
                                    }),
                                    crate::carte::place_in(&t.text, b),
                                ),
                                _ => (None, None),
                            };
                            let formula = match self.doc.get(id).map(|e| &e.kind) {
                                Some(Kind::Math(m)) => Some(m.src.clone()),
                                Some(Kind::Text(t)) => {
                                    byte.and_then(|b| crate::ui::graph::formula_at(&t.text, b))
                                }
                                _ => None,
                            };
                            self.context = Some(ContextTarget {
                                id,
                                issue,
                                place,
                                formula,
                            });
                        }
                        None => self.sel.clear(),
                    }
                }
            }
        }
        let target = self
            .context
            .as_ref()
            .map(|c| (c.id, c.issue.clone(), c.place.clone()));
        resp.context_menu(|ui| {
            ui.set_min_width(250.0);
            if let Some((id, Some(issue), _)) = &target {
                crate::ui::proof::issue_menu(ui, self, *id, issue, now);
                ui.separator();
            }
            if let Some((_, _, Some(name))) = &target {
                if crate::ui::carte::context_section(ui, self, name, now) {
                    ui.separator();
                }
            }
            if self.sel.is_empty() {
                if ui
                    .button(format!(
                        "{}  Ajouter une page",
                        egui_phosphor::regular::FILE_PLUS
                    ))
                    .clicked()
                {
                    self.add_page(now);
                    ui.close();
                }
                if self.has_clipboard()
                    && ui
                        .button(format!("{}  Coller", egui_phosphor::regular::CLIPBOARD))
                        .clicked()
                {
                    self.paste(now);
                    ui.close();
                }
                return;
            }
            if let Some(latex) = self.context.as_ref().and_then(|c| c.formula.clone()) {
                if crate::ui::graph::menu_section(ui, self, &latex) {
                    ui.separator();
                    ui.menu_button("Options de la formule", |ui| {
                        crate::ui::props::element_menu(ui, self, now)
                    });
                    return;
                }
            }
            crate::ui::props::element_menu(ui, self, now);
        });
    }

    /// Position (octet du texte brut) sous le pointeur dans un texte affiché.
    fn text_byte_at(
        &self,
        painter: &egui::Painter,
        page: usize,
        id: u64,
        pos: Pos2,
    ) -> Option<usize> {
        let e = self.doc.get(id)?;
        let Kind::Text(t) = &e.kind else { return None };
        let v = self.page_view(page);
        let lay = text::layout(painter, t, e.w, self.zoom, Mode::Display);
        let local_origin = pos2(t.inner_left(), t.padding + t.label_height());
        let rot = Rot2::from_angle(e.rotation.to_radians());
        let origin = render::local_to_screen(e, v, local_origin) + rot * vec2(lay.anchor_dx, 0.0);
        let rel = rot.inverse() * (pos - origin);
        let ci = lay.galley.cursor_from_pos(rel).index.0;
        Some(lay.map.get(ci).copied().unwrap_or(t.text.len()))
    }

    pub fn start_practice(&mut self) {
        let mut ids = Vec::new();
        for p in &self.doc.pages {
            let mut answers: Vec<_> = p.elements.iter().filter(|e| e.quiz).collect();
            answers.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
            ids.extend(answers.into_iter().map(|e| e.id));
        }
        self.scroll_to = ids.first().copied();
        self.review = Some(Review {
            practice: Some(Practice {
                ids,
                ..Default::default()
            }),
            ..Default::default()
        });
    }

    fn mask_input(&mut self, ui: &Ui, resp: &egui::Response, painter: &egui::Painter, now: f64) {
        if self.keyboard_blocked || ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.mask_tool = false;
            self.mask_start = None;
            return;
        }
        let (pos, pressed, down, shift) = ui.input(|i| {
            (
                i.pointer.interact_pos(),
                i.pointer.primary_pressed(),
                i.pointer.primary_down(),
                i.modifiers.shift,
            )
        });
        let Some(pos) = pos else {
            if !down {
                self.mask_start = None;
            }
            return;
        };
        if resp.contains_pointer() && self.drag.is_none() {
            ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
            if pressed {
                self.mask_start = self
                    .page_at(pos)
                    .map(|pi| (pi, self.page_view(pi).to_page(pos)));
            }
        }
        let Some((pi, start)) = self.mask_start else {
            return;
        };
        if pi >= self.doc.pages.len() {
            self.mask_start = None;
            return;
        }
        let view = self.page_view(pi);
        let end = view.to_page(self.page_rect(pi).clamp(pos));
        let r = Rect::from_two_pos(start, end);
        painter.rect_filled(view.rect(r), 0., theme::ORANGE.gamma_multiply(0.2));
        painter.rect_stroke(
            view.rect(r),
            0.,
            Stroke::new(1.5, theme::ORANGE),
            StrokeKind::Inside,
        );
        if down {
            return;
        }
        self.mask_start = None;
        if r.width() < 5. || r.height() < 5. {
            return;
        }
        let mut el = Element::new(
            r.min.x,
            r.min.y,
            r.width(),
            r.height(),
            Kind::Shape(ShapeProps {
                options: Default::default(),
                shape: ShapeKind::Rect,
                fill: None,
                stroke: None,
                stroke_width: 0.,
                radius: 0.,
                dashed: false,
            }),
        );
        el.mask = true;
        el.quiz = true;
        self.checkpoint();
        self.page = pi;
        self.sel = vec![el.id];
        self.doc.pages[pi].elements.push(el);
        self.touched(now);
        self.mask_tool = shift;
    }

    fn review_input(&mut self, ui: &mut Ui, resp: &egui::Response, now: f64) {
        let hover = ui.input(|i| i.pointer.hover_pos());
        let hit = |ed: &Self, pos: Pos2| -> Option<u64> {
            let pi = ed.page_at(pos)?;
            let pp = ed.page_view(pi).to_page(pos);
            let review = ed.review.as_ref()?;
            ed.doc.pages[pi]
                .elements
                .iter()
                .rev()
                .find(|e| {
                    e.quiz
                        && (review.practice.is_none() || review.current() == Some(e.id))
                        && e.bounds().expand(if e.mask { 0. } else { 4. }).contains(pp)
                })
                .map(|e| e.id)
        };
        if let Some(pos) = hover {
            if hit(self, pos).is_some() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
        }
        if resp.clicked() {
            if let Some(id) = resp.interact_pointer_pos().and_then(|p| hit(self, p)) {
                if let Some(r) = self.review.as_mut() {
                    if r.revealed.remove(&id).is_none() {
                        r.revealed.insert(id, now);
                    }
                }
            }
        }
    }

    /// Ajoute des pages après la page courante, en une seule étape d'annulation.
    pub fn insert_pages(&mut self, pages: Vec<Page>, now: f64) {
        if pages.is_empty() {
            return;
        }
        self.finish_editing(now);
        self.checkpoint();
        // Une fiche toute neuve dont la seule page est vide : on la remplace.
        let replace_blank = self.doc.pages.len() == 1 && self.doc.pages[0].elements.is_empty();
        let at = if replace_blank {
            0
        } else {
            (self.page + 1).min(self.doc.pages.len())
        };
        if replace_blank {
            self.doc.pages.clear();
        }
        for (k, p) in pages.into_iter().enumerate() {
            self.doc.pages.insert(at + k, p);
        }
        self.sel.clear();
        self.page = at;
        self.scroll_to_page(at);
        self.touched(now);
    }

    fn element_text(e: &Element) -> Option<String> {
        match &e.kind {
            Kind::Text(t) => {
                let body = text::display_text(&t.text).0;
                Some(match &t.label {
                    Some(l) => format!("{l} : {body}"),
                    None => body,
                })
            }
            _ => None,
        }
    }

    /// Texte d'une page, dans l'ordre de lecture.
    pub fn page_text(&self, i: usize) -> String {
        let Some(p) = self.doc.pages.get(i) else {
            return String::new();
        };
        let mut els: Vec<&Element> = p.elements.iter().collect();
        els.sort_by(|a, b| {
            (a.y, a.x)
                .partial_cmp(&(b.y, b.x))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        els.into_iter()
            .filter_map(Self::element_text)
            .filter(|s| !s.trim().is_empty())
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    pub fn selection_text(&self) -> String {
        let mut els = self.selected();
        els.sort_by(|a, b| {
            (a.y, a.x)
                .partial_cmp(&(b.y, b.x))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        els.into_iter()
            .filter_map(Self::element_text)
            .filter(|s| !s.trim().is_empty())
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    /// L'unique bloc de texte sélectionné, s'il y en a un.
    pub fn single_text_selected(&self) -> Option<u64> {
        match self.selected().as_slice() {
            [e] if matches!(e.kind, Kind::Text(_)) && !e.locked => Some(e.id),
            _ => None,
        }
    }

    pub fn quiz_total(&self) -> usize {
        self.doc
            .pages
            .iter()
            .flat_map(|p| &p.elements)
            .filter(|e| e.quiz)
            .count()
    }
}

/// Redimensionne un élément (éventuellement tourné) depuis une poignée :
/// le coin ou le bord opposé reste immobile.
fn resize_one(e: &mut Element, o: &Element, h: Handle, p: Pos2, shift: bool) {
    let (sx, sy) = h.signs();
    let rot = Rot2::from_angle(o.rotation.to_radians());
    let c = o.center();
    let lq = rot.inverse() * (p - c);
    let (hw, hh) = (o.w * 0.5, o.h * 0.5);
    let anchor = vec2(-sx * hw, -sy * hh);
    let min = 8.0;
    let mut w = if sx != 0.0 {
        ((lq.x - anchor.x) * sx).max(min)
    } else {
        o.w
    };
    let mut hgt = if sy != 0.0 {
        ((lq.y - anchor.y) * sy).max(min)
    } else {
        o.h
    };
    let is_text = matches!(o.kind, Kind::Text(_));
    // Images et dessins gardent leurs proportions par les coins (Maj pour les libérer) ;
    // les formes l'inverse.
    let diagram = matches!(
        o.kind,
        Kind::Map(_) | Kind::Math(_) | Kind::Geometry(_) | Kind::Ink(_)
    );
    let keep_ratio = if diagram {
        !shift
    } else {
        h.corner() && (matches!(o.kind, Kind::Art(_) | Kind::Image(_)) != shift)
    };
    let shape = if let Kind::Shape(s) = &o.kind {
        Some(s)
    } else {
        None
    };
    let keep_ratio = shape.map_or(keep_ratio, |s| s.options.keep_ratio != shift);
    if keep_ratio && o.w > 0. && o.h > 0. {
        let k = if sx == 0. {
            hgt / o.h
        } else if sy == 0. {
            w / o.w
        } else if diagram {
            // Projection sur la diagonale, même si la souris ne bouge que sur un axe.
            (w * o.w + hgt * o.h) / (o.w * o.w + o.h * o.h)
        } else {
            (w / o.w).max(hgt / o.h)
        };
        let k = k.max(min / o.w.min(o.h));
        w = o.w * k;
        hgt = o.h * k;
    }
    // Fixer la hauteur dès le glissement, avant de calculer le coin opposé.
    let auto_height = match &o.kind {
        Kind::Code(p) => Some(crate::ui::code::hauteur(p, w, false)),
        Kind::Frise(p) => Some(crate::frise::hauteur(p, w)),
        Kind::Circuit(c) => Some(crate::ui::circuit::hauteur(c, w)),
        Kind::Science(s) => Some(s.hauteur(w)),
        Kind::Text(ot) if h.corner() || !shift => {
            let k = w / o.w.max(0.01);
            if let Kind::Text(t) = &mut e.kind {
                t.resize_from(ot, k);
            }
            Some(o.h * k)
        }
        _ => None,
    };
    if let Some(height) = auto_height {
        hgt = height;
    }
    if let Kind::Shape(s) = &mut e.kind {
        s.resize_style(w.min(hgt) / o.w.min(o.h).max(0.001));
    }
    let mut center_local = vec2(
        if sx != 0.0 {
            anchor.x + sx * w * 0.5
        } else {
            0.0
        },
        if sy != 0.0 {
            anchor.y + sy * hgt * 0.5
        } else {
            0.0
        },
    );
    if (is_text || auto_height.is_some()) && !h.corner() {
        // Élargi par le côté : le haut du bloc ne bouge pas.
        center_local.y = -hh + hgt * 0.5;
    }
    let nc = c + rot * center_local;
    e.w = w;
    e.h = hgt;
    e.x = nc.x - w * 0.5;
    e.y = nc.y - hgt * 0.5;
}

fn renew_ids(e: &mut Element, groups: &mut HashMap<u64, u64>) {
    e.id = new_id();
    e.group = e.group.map(|g| *groups.entry(g).or_insert_with(new_id));
}

fn scale_about(e: &mut Element, o: &Element, anchor: Pos2, k: f32) {
    e.x = anchor.x + (o.x - anchor.x) * k;
    e.y = anchor.y + (o.y - anchor.y) * k;
    e.w = o.w * k;
    e.h = o.h * k;
    match (&mut e.kind, &o.kind) {
        (Kind::Text(t), Kind::Text(ot)) => t.resize_from(ot, k),
        (Kind::Line(l), Kind::Line(ol)) => l.width = ol.width * k,
        (Kind::Shape(s), Kind::Shape(os)) => {
            // Chaque événement repart de la taille initiale du groupe.
            *s = os.clone();
            s.resize_style(k);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect_el() -> Element {
        Element::new(
            100.0,
            100.0,
            200.0,
            100.0,
            Kind::Shape(ShapeProps {
                options: Default::default(),
                shape: ShapeKind::Rect,
                fill: None,
                stroke: None,
                stroke_width: 1.0,
                radius: 0.0,
                dashed: false,
            }),
        )
    }

    fn at(e: &Element, local: Pos2) -> Pos2 {
        render::local_to_screen(
            e,
            View {
                origin: Pos2::ZERO,
                zoom: 1.0,
            },
            local,
        )
    }

    #[test]
    fn code_resize_keeps_anchor_and_scales_output() {
        let mut o = crate::ui::code::demo("0");
        o.x = 70.;
        o.y = 120.;
        let mut e = o.clone();
        let opposite = o.rect().right_bottom();
        resize_one(
            &mut e,
            &o,
            Handle::NW,
            pos2(o.x + o.w / 2., o.y + 10.),
            false,
        );
        assert!(e.rect().right_bottom().distance(opposite) < 0.01);
        assert!((e.h - o.h / 2.).abs() < 0.01);
        resize_one(&mut e, &o, Handle::E, pos2(o.x + o.w / 4., o.y), false);
        assert!(e.rect().left_top().distance(o.rect().left_top()) < 0.01);
        assert!((e.h - o.h / 4.).abs() < 0.01);
        let (Kind::Code(apres), Kind::Code(avant)) = (&e.kind, &o.kind) else {
            unreachable!()
        };
        assert_eq!(apres, avant);
    }

    #[test]
    fn shape_canvas_resize_at_two_window_sizes_and_undo() {
        use egui::{Event, PointerButton};
        for screen in [vec2(560., 460.), vec2(1420., 900.)] {
            let ctx = egui::Context::default();
            let _fonts = crate::fonts::FontBook::install(&ctx);
            let mut art = ArtCache::default();
            let mut doc = Document::new("", 794., 1123.);
            let mut e = rect_el();
            e.x = 230.;
            e.y = 430.;
            e.rotation = 28.;
            let Kind::Shape(s) = &mut e.kind else {
                unreachable!()
            };
            s.options.keep_ratio = true;
            s.options.scale_style = true;
            s.fill = Some(Rgba::hex(0x123456));
            doc.pages[0].elements.push(e.clone());
            let initial = doc.to_json();
            let mut ed = Editor::new(doc, None);
            ed.sel = vec![e.id];
            let mut time = 0.;
            let mut frame = |ed: &mut Editor, events| {
                time += 0.04;
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, screen)),
                    time: Some(time),
                    events,
                    ..Default::default()
                };
                ctx.run_ui(input, |ui| ed.canvas(ui, &mut art))
                    .textures_delta
                    .clear();
            };
            for _ in 0..4 {
                frame(&mut ed, vec![]);
            }
            let p = ed
                .handles()
                .into_iter()
                .find(|(h, _)| *h == Handle::SE)
                .unwrap()
                .1;
            let dest = render::local_to_screen(&e, ed.page_view(0), pos2(300., 150.));
            let click = |pos, pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            frame(&mut ed, vec![Event::PointerMoved(p), click(p, true)]);
            frame(&mut ed, vec![Event::PointerMoved(p.lerp(dest, 0.5))]);
            frame(&mut ed, vec![Event::PointerMoved(dest)]);
            frame(&mut ed, vec![click(dest, false)]);
            let resized = ed.doc.get(e.id).unwrap();
            assert!(
                (resized.w - 300.).abs() < 0.1 && (resized.h - 150.).abs() < 0.1,
                "{screen:?} {} {}",
                resized.w,
                resized.h
            );
            assert!(at(&e, Pos2::ZERO).distance(at(resized, Pos2::ZERO)) < 0.01);
            ed.undo(time + 1.);
            assert_eq!(ed.doc.to_json(), initial);
        }
    }

    #[test]
    fn shape_ratio_rotated_side_shift_and_group_style() {
        let mut o = rect_el();
        o.rotation = 33.;
        let Kind::Shape(s) = &mut o.kind else {
            unreachable!()
        };
        s.options.keep_ratio = true;
        s.options.scale_style = true;
        s.options.corners = Some([0., 4., 8., 12.]);
        s.options.shadow = 6.;
        s.options.dash = Some([5., 3.]);
        let mut e = o.clone();
        let pointer = at(&o, pos2(400., 50.));
        resize_one(&mut e, &o, Handle::E, pointer, false);
        assert!((e.w - 400.).abs() < 0.01 && (e.h - 200.).abs() < 0.01);
        assert!(at(&e, pos2(0., e.h / 2.)).distance(at(&o, pos2(0., 50.))) < 0.01);
        let Kind::Shape(s) = &e.kind else {
            unreachable!()
        };
        assert!((s.stroke_width - 2.).abs() < 0.01);
        let mut e = o.clone();
        resize_one(&mut e, &o, Handle::E, pointer, true);
        assert_eq!(e.h, 100.);
        scale_about(&mut e, &o, Pos2::ZERO, 1.75);
        scale_about(&mut e, &o, Pos2::ZERO, 2.);
        let Kind::Shape(s) = &e.kind else {
            unreachable!()
        };
        assert_eq!(s.options.corners, Some([0., 8., 16., 24.]));
        assert_eq!(s.options.shadow, 12.);
        assert_eq!(s.options.dash, Some([10., 6.]));
        assert_eq!(s.stroke_width, 2.);
    }

    #[test]
    fn shape_hit_ignores_empty_rotated_corners_and_holes() {
        let mut e = rect_el();
        e.rotation = 64.;
        let Kind::Shape(s) = &mut e.kind else {
            unreachable!()
        };
        s.shape = ShapeKind::Ellipse;
        s.stroke = Some(Rgba::hex(0));
        assert!(!e.hit(at(&e, pos2(3., 3.)), 1.));
        assert!(!e.hit(e.center(), 1.));
        assert!(e.hit(at(&e, pos2(200., 50.)), 1.));
        let Kind::Shape(s) = &mut e.kind else {
            unreachable!()
        };
        s.fill = s.stroke;
        assert!(e.hit(e.center(), 1.));
    }

    #[test]
    fn shape_small_handles_and_locked_groups() {
        let mut ed = Editor::new(Document::new("", 800., 1100.), None);
        let mut e = rect_el();
        e.w = 8.;
        e.h = 8.;
        ed.zoom = 1.;
        ed.sel = vec![e.id];
        ed.doc.pages[0].elements.push(e);
        assert_eq!(ed.handles().len(), 2);
        let mut locked = rect_el();
        locked.locked = true;
        ed.sel.push(locked.id);
        ed.doc.pages[0].elements.push(locked);
        assert!(ed.handles().is_empty());
    }

    #[test]
    fn resize_from_east_keeps_west_edge() {
        let o = rect_el();
        let mut e = o.clone();
        resize_one(&mut e, &o, Handle::E, pos2(400.0, 150.0), false);
        assert!((e.x - 100.0).abs() < 0.01);
        assert!((e.w - 300.0).abs() < 0.01);
        assert!((e.h - 100.0).abs() < 0.01);
    }

    #[test]
    fn resize_rotated_keeps_opposite_corner() {
        let mut o = rect_el();
        o.rotation = 90.0;
        let before = at(&o, pos2(0.0, 0.0));
        let mut e = o.clone();
        resize_one(&mut e, &o, Handle::SE, pos2(120.0, 330.0), false);
        let after = at(&e, pos2(0.0, 0.0));
        assert!((before - after).length() < 0.5, "{before:?} {after:?}");
        assert!(e.w > o.w);
    }

    #[test]
    fn history_undo_redo() {
        let mut ed = Editor::new(Document::new("t", 794.0, 1123.0), None);
        ed.checkpoint();
        ed.doc.title = "changé".into();
        ed.undo(0.0);
        assert_eq!(ed.doc.title, "t");
        ed.redo(0.0);
        assert_eq!(ed.doc.title, "changé");
    }

    #[test]
    fn typing_is_one_undo_step() {
        let mut ed = Editor::new(Document::new("t", 794.0, 1123.0), None);
        let e = Element::new(
            0.0,
            0.0,
            100.0,
            20.0,
            Kind::Text(TextProps::new("a", "Montserrat", 12.0, Rgba::hex(0))),
        );
        let id = e.id;
        ed.doc.pages[0].elements.push(e);
        ed.start_editing(id);
        for s in ["ab", "abc", "abcd"] {
            if let Some(Element {
                kind: Kind::Text(t),
                ..
            }) = ed.doc.get_mut(id)
            {
                t.text = s.into();
            }
        }
        ed.finish_editing(1.0);
        ed.undo(2.0);
        let Some(Element {
            kind: Kind::Text(t),
            ..
        }) = ed.doc.get(id)
        else {
            panic!()
        };
        assert_eq!(t.text, "a");
    }
}

#[cfg(test)]
mod resize_tests;

#[cfg(test)]
mod map_gestures {
    use super::*;
    use egui::{Event, PointerButton};
    #[test]
    fn arrow_drag_and_polygon_on_rotated_map() {
        let ctx = egui::Context::default();
        let mut doc = Document::new("", 794., 1123.);
        let mut map = crate::ui::carte::new_element(crate::carte::Fond::Europe);
        map.x = 60.;
        map.y = 40.;
        map.rotation = 17.;
        doc.pages[0].elements.push(map.clone());
        let mut ed = Editor::new(doc, None);
        ed.canvas_rect = Rect::from_min_size(Pos2::ZERO, vec2(1050., 1000.));
        ed.sel = vec![map.id];
        ed.map_edit = Some(MapEdit::new(map.id, MapTool::Arrow, Rgba::hex(0xFF7700)));
        let view = ed.page_view(0);
        let at = |x, y| render::local_to_screen(&map, view, pos2(x, y));
        let (a, b, c) = (at(140., 100.), at(270., 150.), at(123., 200.));
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let mut time = 0.;
        let mut frame = |ed: &mut Editor, pos, pressed, events| {
            time += 0.5;
            let input = egui::RawInput {
                time: Some(time),
                events,
                ..Default::default()
            };
            ctx.run_ui(input, |ui| {
                assert!(ed.map_pointer(ui, pos, true, pressed, false, time));
                ed.keyboard(ui, time);
            })
            .textures_delta
            .clear();
        };
        frame(
            &mut ed,
            a,
            true,
            vec![Event::PointerMoved(a), button(a, true)],
        );
        frame(
            &mut ed,
            b,
            false,
            vec![Event::PointerMoved(b), button(b, false)],
        );
        let Kind::Map(m) = &ed.doc.get(map.id).unwrap().kind else {
            panic!()
        };
        assert!(m.zones.len() == 1 && m.zones[0].arrow);
        let proj = crate::carte::Proj::new(m.view(), map.w, map.h);
        let [x, y] = m.zones[0].pts[1];
        let [u, v] = proj.fwd(x, y);
        assert!((u - 270.).abs() < 0.01 && (v - 150.).abs() < 0.01);
        ed.map_edit.as_mut().unwrap().tool = MapTool::Zone;
        frame(&mut ed, a, true, vec![]);
        ed.finish_map_path(2.);
        assert_eq!(ed.map_edit.as_ref().unwrap().draft.len(), 1);
        frame(&mut ed, b, true, vec![]);
        frame(
            &mut ed,
            b,
            false,
            vec![Event::Key {
                key: Key::Backspace,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        assert_eq!(ed.map_edit.as_ref().unwrap().draft.len(), 1);
        for p in [b, c, a] {
            frame(&mut ed, p, true, vec![]);
        }
        let Kind::Map(m) = &ed.doc.get(map.id).unwrap().kind else {
            panic!()
        };
        assert_eq!(m.zones.len(), 2);
        assert!(!m.zones[1].arrow && m.zones[1].pts.len() == 3);
        ed.undo(9.);
        assert!(matches!(&ed.doc.get(map.id).unwrap().kind,Kind::Map(m) if m.zones.len()==1));
    }
}
