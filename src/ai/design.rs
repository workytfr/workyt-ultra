//! Modifications visuelles uniquement. Le modèle décrit une charte, jamais un document.
use crate::model::*;
use crate::{composer, docflow, flow};
use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};

pub const SCHEMA: &str = r##"Tu es maquettiste dans Workyt. Propose une modification de la fiche existante. Ne fournis aucun contenu, identifiant ou position. Réponds par un objet JSON strict, avec UNIQUEMENT les propriétés utiles à la consigne. Toutes sont facultatives.
{"fond":"#FFFDF8","papier":"uni","titres":"#593596","texte":"#231D2F","encadres":"#F1EBFF","accent":"#713FC7","surlignage":"#FFE293","formes":"#C0AEF3","contour":"#603A9A","epaisseur":2,"arrondi":14,"remplacer_formes":[{"de":"rectangle","vers":"capsule"}],"disposition":"deux_colonnes","marge":42,"espacement":16,"alignement_titres":"centre"}
Couleurs opaques #RRGGBB. Choisis des couleurs de texte lisibles sur leurs fonds. papier : uni, lignes, carreaux, points, seyes. accent pour barres et traits. encadres pour les fonds des blocs de texte existants. formes pour le remplissage des formes géométriques. epaisseur de contour 0 à 12, arrondi de 0 à 60. Ne change pas le type des formes sauf demande explicite. Pour remplacer_formes : de et vers peuvent être rectangle, rond, triangle, losange, hexagone, étoile, flèche, bulle, nuage, polygone, cœur, trapèze, parallélogramme, chevron, croix, ruban, écusson ou capsule. Pour cibler une couleur par type, ajoute "couleur":"#9988DD" à la conversion. Omettre "vers" pour conserver le type, p.ex. {"remplacer_formes":[{"de":"rond","couleur":"#2244CC"}]}. Une règle par type d’origine.
disposition : conserver, une_colonne (titres en pleine largeur), deux_colonnes, centrer (centrage horizontal des blocs), aerer (répartir verticalement) ou compact. marge 24 à 100, espacement entre blocs 4 à 48. alignement_titres : gauche, centre, droite. Toute la fiche par défaut. Si la demande vise des pages précises, ajoute "pages":[1,2] (numérotation à partir de 1). En mode Document, la disposition s'applique au document entier. N'ajoute pas d'autres propriétés. Omettre tout réglage sans rapport avec la demande. Si impossible, renvoie {}."##;

#[derive(Clone, Copy)]
struct Color(Rgba);
impl<'de> Deserialize<'de> for Color {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Rgba::parse(&s)
            .filter(|_| {
                s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|c| c.is_ascii_hexdigit())
            })
            .map(Self)
            .ok_or_else(|| serde::de::Error::custom("couleur #RRGGBB attendue"))
    }
}

#[derive(Default, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Arrangement {
    #[default]
    Conserver,
    UneColonne,
    DeuxColonnes,
    Centrer,
    Aerer,
    Compact,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Conversion {
    de: String,
    vers: Option<String>,
    couleur: Option<Color>,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Design {
    pages: Option<Vec<usize>>,
    fond: Option<Color>,
    papier: Option<String>,
    titres: Option<Color>,
    texte: Option<Color>,
    encadres: Option<Color>,
    accent: Option<Color>,
    surlignage: Option<Color>,
    formes: Option<Color>,
    contour: Option<Color>,
    epaisseur: Option<f32>,
    arrondi: Option<f32>,
    remplacer_formes: Vec<Conversion>,
    disposition: Arrangement,
    marge: Option<f32>,
    espacement: Option<f32>,
    alignement_titres: Option<String>,
}

pub fn parse(raw: &str) -> Result<Design, String> {
    let s = raw.trim();
    let s = s
        .strip_prefix("\x60\x60\x60json")
        .and_then(|s| s.strip_suffix("\x60\x60\x60"))
        .unwrap_or(s);
    let d: Design = serde_json::from_str(s)
        .map_err(|_| "Modification refusée. Un réglage est invalide ou non autorisé.")?;
    for (val, low, high) in [
        (d.epaisseur, 0., 12.),
        (d.arrondi, 0., 60.),
        (d.marge, 24., 100.),
        (d.espacement, 4., 48.),
    ] {
        if val.is_some_and(|v| !(low..=high).contains(&v)) {
            return Err("Dimensions hors limites. Essaie des valeurs plus petites.".into());
        }
    }
    if d.remplacer_formes.len() > 18 {
        return Err("Trop de conversions de formes.".into());
    }
    Ok(d)
}

fn heading(e: &Element) -> bool {
    e.para.as_deref().is_some_and(|p| p.starts_with("titre"))
        || matches!(&e.kind,Kind::Text(t) if t.fill.is_none() && t.label.is_none() && (t.size>=22. || (t.bold && t.size>=17.)))
}

// Le résumé ne contient ni texte de cours, ni noms de fichiers, ni données d’images.
pub fn summary(doc: &Document) -> String {
    let mut counts = BTreeMap::new();
    let mut colors = BTreeMap::new();
    for page in &doc.pages {
        *colors.entry(page.background.to_hex()).or_insert(0usize) += 1;
        for e in &page.elements {
            let label = if e.locked || e.mask {
                "Verrouillé"
            } else if heading(e) {
                "Titre"
            } else {
                e.kind_label()
            };
            *counts.entry(label).or_insert(0usize) += 1;
            let color = match &e.kind {
                Kind::Text(t) => Some(t.fill.unwrap_or(t.color)),
                Kind::Line(l) => Some(l.color),
                Kind::Shape(s) => s.fill.or(s.stroke),
                _ => None,
            };
            if let Some(c) = color {
                *colors.entry(c.to_hex()).or_default() += 1;
            }
        }
    }
    let mut palette: Vec<_> = colors.into_iter().collect();
    palette.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    palette.truncate(12);
    serde_json::json!({"mode":if doc.layout==Layout::Flow{"Document"}else{"Libre"},"pages":doc.pages.len(),
        "dimensions":[doc.width,doc.height],"blocs":counts,"couleurs":palette}).to_string()
}

fn shape(name: &str) -> Result<ShapeKind, String> {
    let n = crate::carte::fold(name);
    match n.as_str() {
        "ellipse" | "cercle" => Ok(ShapeKind::Ellipse),
        "fleche" => Ok(ShapeKind::Arrow),
        "coeur" => Ok(ShapeKind::Heart),
        _ => ShapeKind::ALL
            .into_iter()
            .find(|k| *k != ShapeKind::Pen && crate::carte::fold(k.label()) == n)
            .ok_or("Forme inconnue. Le tracé à la plume est conservé.".into()),
    }
}

fn readable(fg: Rgba, bg: Rgba) -> Rgba {
    let (a, b) = (fg.luminance(), bg.luminance());
    if (a.max(b) + 0.05) / (a.min(b) + 0.05) < 3. {
        composer::contrast(bg)
    } else {
        fg
    }
}

pub fn unchanged(a: &Document, b: &Document) -> bool {
    a.width == b.width
        && a.height == b.height
        && a.margin == b.margin
        && a.layout == b.layout
        && a.pages.len() == b.pages.len()
        && a.pages.iter().zip(&b.pages).all(|(x, y)| same_page(x, y))
}
fn same_page(a: &Page, b: &Page) -> bool {
    serde_json::to_vec(a).is_ok_and(|v| serde_json::to_vec(b).is_ok_and(|w| v == w))
}

pub struct Changes {
    pub original: Document,
    pub changed: Vec<usize>,
    pub skipped: usize,
    pub before: bool,
}

impl Design {
    fn style(
        &self,
        e: &mut Element,
        bg: Rgba,
        conversions: &[(ShapeKind, ShapeKind, Option<Color>)],
        align: Option<Align>,
    ) {
        let is_heading = heading(e);
        match &mut e.kind {
            Kind::Text(t) => {
                let old_bg = t.fill;
                let header = e.table_row == Some(0) || old_bg.is_some_and(|f| f.luminance() < 0.25);
                if old_bg.is_some() {
                    if let Some(c) = if header {
                        self.accent.or(self.encadres)
                    } else {
                        self.encadres
                    } {
                        t.fill = Some(c.0);
                    }
                    if let Some(r) = self.arrondi {
                        t.radius = r;
                    }
                }
                if let Some(c) = self.accent {
                    if t.accent.is_some() {
                        t.accent = Some(c.0);
                    }
                    if t.stroke.is_some() {
                        t.stroke = Some(c.0);
                    }
                }
                if let Some(c) = self.surlignage {
                    t.mark = c.0;
                }
                let proposed = if is_heading {
                    self.titres.or(self.texte)
                } else {
                    self.texte
                };
                if proposed.is_some() || t.fill != old_bg || self.fond.is_some() {
                    t.color = readable(proposed.map_or(t.color, |c| c.0), t.fill.unwrap_or(bg));
                }
                if is_heading {
                    if let Some(a) = align {
                        t.align = a;
                    }
                }
            }
            Kind::Shape(s) => {
                let rule = conversions.iter().find(|(src, _, _)| s.shape == *src);
                if let Some((_, dest, _)) = rule {
                    if *dest != s.shape {
                        s.shape = *dest;
                        s.options.corners = None;
                    }
                }
                if let Some(c) = rule.and_then(|(_, _, c)| *c).or(self.formes) {
                    if s.fill.is_none() && s.stroke.is_some() {
                        s.stroke = Some(c.0);
                    } else {
                        s.fill = Some(c.0);
                        s.options.gradient = None;
                    }
                }
                if let Some(c) = self.contour {
                    s.stroke = Some(c.0);
                    if s.stroke_width == 0. {
                        s.stroke_width = 1.5;
                    }
                }
                if let Some(w) = self.epaisseur {
                    s.stroke_width = w;
                    if w > 0. && s.stroke.is_none() {
                        s.stroke = Some(self.accent.map_or(Rgba::hex(0x282428), |c| c.0));
                    }
                }
                if let Some(r) = self.arrondi {
                    s.radius = r;
                    s.options.corners = None;
                }
            }
            Kind::Line(l) => {
                if let Some(c) = self.accent {
                    l.color = c.0
                }
            }
            Kind::Math(m) => {
                if self.texte.is_some() || self.fond.is_some() {
                    m.color = readable(self.texte.map_or(m.color, |c| c.0), bg);
                }
            }
            _ => {}
        }
    }

    pub fn propose(
        self,
        original: Document,
        painter: &egui::Painter,
    ) -> Result<(Document, Changes), String> {
        let mut doc = original.clone();
        if self.pages.as_ref().is_some_and(|pages| {
            pages.is_empty() || pages.iter().any(|n| *n == 0 || *n > doc.pages.len())
        }) {
            return Err("Cette page n’existe pas dans la fiche.".into());
        }
        let paper = match self.papier.as_deref().map(crate::carte::fold).as_deref() {
            None => None,
            Some("uni") => Some(Paper::Blank),
            Some("lignes") => Some(Paper::Lines),
            Some("points") => Some(Paper::Dots),
            Some("carreaux") => Some(Paper::Grid),
            Some("seyes") => Some(Paper::Seyes),
            _ => return Err("Papier inconnu.".into()),
        };
        let align = match self.alignement_titres.as_deref() {
            None => None,
            Some("centre") => Some(Align::Center),
            Some("droite") => Some(Align::Right),
            Some("gauche") => Some(Align::Left),
            _ => return Err("Alignement inconnu.".into()),
        };
        let mut conversions = Vec::new();
        for rule in &self.remplacer_formes {
            let from = shape(&rule.de)?;
            if conversions.iter().any(|(src, _, _)| *src == from) {
                return Err(
                    "Plusieurs règles pour la même forme. Précise la transformation.".into(),
                );
            }
            let dest = rule.vers.as_deref().map(shape).transpose()?.unwrap_or(from);
            conversions.push((from, dest, rule.couleur));
        }
        let layout = self.disposition != Arrangement::Conserver
            || self.marge.is_some()
            || self.espacement.is_some();
        let mut skipped = 0;
        for (i, p) in doc.pages.iter_mut().enumerate() {
            if self.pages.as_ref().is_some_and(|v| !v.contains(&(i + 1))) {
                continue;
            }
            if let Some(c) = self.fond {
                p.background = c.0;
            }
            if let Some(paper) = paper {
                p.paper = paper;
            }
            let frozen: HashSet<_> = p
                .elements
                .iter()
                .filter(|e| e.locked || e.mask)
                .filter_map(|e| e.group)
                .collect();
            for e in &mut p.elements {
                if e.locked || e.mask || e.group.is_some_and(|g| frozen.contains(&g)) {
                    continue;
                }
                self.style(e, p.background, &conversions, align);
            }
            if layout && doc.layout == Layout::Free && !p.elements.is_empty() {
                let mut draft = p.clone();
                if self.arrange(&mut draft, doc.width, doc.height, painter) {
                    *p = draft;
                } else {
                    skipped += 1;
                }
            }
        }
        if layout && doc.layout == Layout::Flow {
            if !self.arrange_flow(&mut doc, painter) {
                skipped = doc.pages.len();
            }
            if let Some(c) = self.fond {
                for p in doc.pages.iter_mut().skip(original.pages.len()) {
                    p.background = c.0;
                }
            }
        }
        let changed: Vec<_> = doc
            .pages
            .iter()
            .enumerate()
            .filter_map(|(i, p)| {
                original
                    .pages
                    .get(i)
                    .is_none_or(|old| !same_page(p, old))
                    .then_some(i)
            })
            .collect();
        if changed.is_empty()
            && doc.margin == original.margin
            && doc.pages.len() == original.pages.len()
        {
            return Err(if skipped>0 {"La mise en page ne tient pas sans déplacer des éléments protégés ou dépasser la page."}else{"Aucun changement applicable. Précise les couleurs ou la disposition souhaitées."}.into());
        }
        Ok((
            doc,
            Changes {
                original,
                changed,
                skipped,
                before: false,
            },
        ))
    }

    // Le mode Document utilise le même moteur que l'éditeur. Un objet fixe ou
    // un bloc verrouillé ne doit jamais changer de page par effet de bord.
    fn arrange_flow(&self, doc: &mut Document, painter: &egui::Painter) -> bool {
        if self
            .pages
            .as_ref()
            .is_some_and(|list| !(1..=doc.pages.len()).all(|n| list.contains(&n)))
            || doc.pages.iter().flat_map(|p| &p.elements).any(|e| {
                e.mask
                    || (e.flow
                        && (e.group.is_some()
                            || (e.locked && e.para.as_deref() != Some(docflow::BREAK))))
            })
        {
            return false;
        }
        let mut draft = doc.clone();
        if let Some(m) = self.marge {
            draft.margin = m.min(doc.width * 0.3);
        }
        let col = docflow::colonne(&draft).1;
        let spacing = self.espacement.or(match self.disposition {
            Arrangement::Compact => Some(6.),
            Arrangement::Aerer => Some(24.),
            _ => None,
        });
        for e in draft.pages.iter_mut().flat_map(|p| &mut p.elements) {
            if e.locked || !e.flow {
                continue;
            }
            let title = heading(e);
            if let Kind::Text(t) = &mut e.kind {
                match self.disposition {
                    Arrangement::DeuxColonnes if !title => e.largeur = Some(docflow::part(col, 2)),
                    Arrangement::DeuxColonnes | Arrangement::UneColonne => e.largeur = None,
                    Arrangement::Centrer => t.align = Align::Center,
                    _ => {}
                }
                if let Some(s) = spacing {
                    t.line_height = (1. + s / 48.).clamp(1.1, 2.);
                }
            }
        }
        docflow::reflow(&mut draft, painter);
        if draft
            .pages
            .iter()
            .flat_map(|p| &p.elements)
            .any(|e| e.bounds().bottom() > doc.height + 0.1)
        {
            return false;
        }
        // Les illustrations flottantes gardent leur emplacement. Ne pas recréer de
        // colonne sous une image ou sous une zone de travail fixe.
        for page in &draft.pages {
            for floating in page.elements.iter().filter(|e| !e.flow) {
                if page
                    .elements
                    .iter()
                    .filter(|e| e.flow)
                    .any(|e| e.bounds().intersects(floating.bounds()))
                {
                    return false;
                }
            }
        }
        *doc = draft;
        true
    }

    fn arrange(&self, page: &mut Page, w: f32, h: f32, painter: &egui::Painter) -> bool {
        use Arrangement::*;
        let margin = self.marge.unwrap_or(if self.disposition == Compact {
            32.
        } else {
            48.
        });
        let gap = self.espacement.unwrap_or(match self.disposition {
            Compact => 8.,
            Aerer => 28.,
            _ => 16.,
        });
        let width = w - margin * 2.;
        if width < 100. || page.elements.len() > 1000 {
            return false;
        }
        let mut units = units(page);
        let obstacles: Vec<_> = units.iter().filter(|u| u.fixed).map(|u| u.bounds).collect();
        units.retain(|u| !u.fixed);
        if units.is_empty() {
            return false;
        }
        units.sort_by(|a, b| {
            a.bounds
                .top()
                .total_cmp(&b.bounds.top())
                .then(a.bounds.left().total_cmp(&b.bounds.left()))
        });
        let col = (width - gap) / 2.;
        let mut top = margin;
        let mut second = false;
        let mut bottom = margin;
        for u in units {
            let first = u.members[0];
            let e = &mut page.elements[first];
            let single =
                u.members.len() == 1 && e.rotation == 0. && e.group.is_none() && !e.is_line();
            let wrap = single && matches!(e.kind, Kind::Text(_));
            let half = self.disposition == DeuxColonnes
                && !heading(e)
                && (wrap || u.bounds.width() <= col);
            if second && !half {
                top = bottom + gap;
                second = false;
            }
            let available = if half { col } else { width };
            let mut b = u.bounds;
            if wrap
                && (e.w > available
                    || matches!(
                        self.disposition,
                        UneColonne | DeuxColonnes | Compact | Aerer
                    ))
            {
                e.w = available;
                e.h = flow::measure(painter, e);
                b = e.bounds();
            }
            if u.members.len() == 1 && e.is_line() && e.h.abs() < 1. && b.width() > available {
                e.w = (available - 8.).max(1.) * e.w.signum();
                b = e.bounds();
            }
            if single
                && b.width() > available
                && matches!(
                    e.kind,
                    Kind::Shape(_)
                        | Kind::Image(_)
                        | Kind::Art(_)
                        | Kind::Map(_)
                        | Kind::Geometry(_)
                )
            {
                e.h *= available / e.w;
                e.w = available;
                b = e.bounds();
            }
            if b.width() > available + 0.1 || !b.is_finite() {
                return false;
            }
            let mut left = if second { margin + col + gap } else { margin };
            if self.disposition == Centrer
                || (!wrap && matches!(self.disposition, DeuxColonnes | UneColonne))
            {
                left += (available - b.width()) / 2.;
            }
            let mut dest = egui::Rect::from_min_size(egui::pos2(left, top), b.size());
            // Les groupes et les éléments superposés gardent leurs positions relatives.
            // Contourner les éléments immobiles sans déplacer leurs caches de révision.
            loop {
                let next = obstacles
                    .iter()
                    .filter(|r| r.expand(gap * 0.5).intersects(dest))
                    .map(|r| r.bottom() + gap)
                    .fold(dest.top(), f32::max);
                if next <= dest.top() + 0.01 {
                    break;
                }
                dest = dest.translate(egui::vec2(0., next - dest.top()));
            }
            if dest.bottom() > h - margin + 0.1 {
                return false;
            }
            let delta = dest.min - b.min;
            for i in u.members {
                let e = &mut page.elements[i];
                e.x += delta.x;
                e.y += delta.y;
            }
            bottom = bottom.max(dest.bottom());
            if half && !second {
                second = true;
            } else {
                second = false;
                top = bottom + gap;
            }
        }
        true
    }
}

struct Unit {
    members: Vec<usize>,
    fixed: bool,
    bounds: egui::Rect,
}
fn units(p: &Page) -> Vec<Unit> {
    let mut result: Vec<Unit> = Vec::new();
    let mut groups = BTreeMap::new();
    for (i, e) in p.elements.iter().enumerate() {
        let index = if let Some(g) = e.group {
            *groups.entry(g).or_insert(result.len())
        } else {
            result.len()
        };
        if index == result.len() {
            result.push(Unit {
                members: vec![],
                fixed: false,
                bounds: egui::Rect::NOTHING,
            });
        }
        let u = &mut result[index];
        u.bounds = u.bounds.union(e.bounds());
        u.fixed |= e.locked || e.mask;
        u.members.push(i);
    }
    // Le pictogramme placé juste à côté d'un libellé voyage avec lui.
    // Une illustration, ses annotations et ses caches peuvent être superposés
    // sans groupe explicite. Réunir les éléments qui se recouvrent réellement.
    let mut i = 0;
    while i < result.len() {
        let mut j = i + 1;
        while j < result.len() {
            let r = result[i].bounds.intersect(result[j].bounds);
            let icon_pair = r.height() > 5.
                && r.width() > -14.
                && [i, j].into_iter().any(|k| {
                    result[k].members.len() == 1
                        && result[k].bounds.width() <= 40.
                        && matches!(p.elements[result[k].members[0]].kind, Kind::Art(_))
                });
            if icon_pair || (r.width() > 1. && r.height() > 1.) {
                let other = result.remove(j);
                let u = &mut result[i];
                u.fixed |= other.fixed;
                u.members.extend(other.members);
                u.bounds = u.bounds.union(other.bounds);
                j = i + 1;
            } else {
                j += 1;
            }
        }
        i += 1;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(doc: Document, request: &str) -> Result<(Document, Changes), String> {
        let ctx = egui::Context::default();
        let _fonts = crate::fonts::FontBook::install(&ctx);
        crate::theme::apply(&ctx);
        let mut result = None;
        ctx.run_ui(Default::default(), |ui| {
            result = Some(parse(request).and_then(|d| d.propose(doc.clone(), ui.painter())))
        })
        .textures_delta
        .clear();
        result.unwrap()
    }

    #[test]
    fn styles_and_columns_on_every_page() {
        let mut doc = Document::new("Nom privé", 794., 1123.);
        doc.pages.push(Page::new(Rgba::hex(0xffffff), Paper::Blank));
        for p in &mut doc.pages {
            for (i, t) in ["Titre du cours", "Bloc privé A", "Bloc privé B"]
                .into_iter()
                .enumerate()
            {
                let mut el = crate::ui::presets::text_with(t);
                el.x = 70.;
                el.y = 100. + i as f32 * 100.;
                el.w = 400.;
                el.h = 50.;
                if let Kind::Text(a) = &mut el.kind {
                    a.size = if i == 0 { 32. } else { 14. };
                }
                p.elements.push(el);
            }
            let mut s = crate::ui::presets::shape(ShapeKind::Rect);
            s.x = 70.;
            s.y = 400.;
            p.elements.push(s);
        }
        assert!(!summary(&doc).contains("privé"));
        let (new,c)=run(doc.clone(),r##"{"fond":"#fffbef","titres":"#482a80","formes":"#efdafe","contour":"#9944cc","epaisseur":3,"disposition":"deux_colonnes","marge":40,"espacement":20,"remplacer_formes":[{"de":"rectangle","vers":"capsule"}]}"##).unwrap();
        assert_eq!(c.changed, [0, 1]);
        assert_eq!(c.skipped, 0);
        for (old, p) in doc.pages.iter().zip(&new.pages) {
            assert_eq!(old.id, p.id);
            assert_eq!(p.background, Rgba::hex(0xfffbef));
            let es = &p.elements;
            assert_eq!(es[0].w, 714.);
            assert_eq!(es[1].y, es[2].y);
            assert_eq!(es[2].x - es[1].bounds().right(), 20.);
            assert!(matches!(&es[0].kind,Kind::Text(t) if t.color==Rgba::hex(0x482a80)));
            assert!(
                matches!(&es[3].kind,Kind::Shape(s) if s.shape==ShapeKind::Capsule && s.fill==Some(Rgba::hex(0xefdafe)) && s.stroke_width==3.)
            );
            for (a, b) in old.elements.iter().zip(es) {
                assert_eq!(a.id, b.id);
            }
        }
        let loaded = Document::from_json(&new.to_json()).unwrap();
        assert!(unchanged(&new, &loaded));
    }

    #[test]
    fn locked_group_mask_and_other_pages_are_untouched() {
        let mut doc = Document::new("test", 794., 1123.);
        doc.pages.push(Page::new(Rgba::hex(0xeeeeee), Paper::Dots));
        for i in 0..4 {
            let mut el = crate::ui::presets::shape(ShapeKind::Rect);
            el.y = 110. + i as f32 * 200.;
            el.x = 30.;
            el.locked = i == 0;
            el.group = (i < 2).then_some(88);
            el.mask = i == 2;
            doc.pages[0].elements.push(el);
        }
        let (after, c) = run(
            doc.clone(),
            r##"{"pages":[1],"formes":"#c44d77","disposition":"centrer","papier":"lignes"}"##,
        )
        .unwrap();
        assert_eq!(c.changed, [0]);
        for (old, new) in doc.pages[0]
            .elements
            .iter()
            .zip(&after.pages[0].elements)
            .take(3)
        {
            assert_eq!(
                serde_json::to_vec(old).unwrap(),
                serde_json::to_vec(new).unwrap()
            );
        }
        assert_eq!(after.pages[0].elements[3].center().x, 397.);
        assert_eq!(after.pages[0].paper, Paper::Lines);
        assert!(same_page(&doc.pages[1], &after.pages[1]));
    }

    #[test]
    fn flow_layout_keeps_paragraphs() {
        let mut d = docflow::blank("Doc");
        let page = &mut d.pages[0];
        page.elements.push(docflow::paragraph("normal", "A"));
        page.elements.push(docflow::paragraph("normal", "B"));
        let (after, c) = run(
            d,
            r#"{"marge":40,"disposition":"deux_colonnes","alignement_titres":"centre"}"#,
        )
        .unwrap();
        assert_eq!(c.skipped, 0);
        assert_eq!(after.margin, 40.);
        assert_eq!(
            after.pages[0].elements[2].largeur,
            Some(docflow::part(714., 2))
        );
        assert!(after.pages[0].elements[2].x > after.pages[0].elements[1].x);
    }

    #[test]
    fn color_rule_only_changes_matching_shapes() {
        let mut d = Document::new("Test", 794., 1123.);
        for shape in [ShapeKind::Ellipse, ShapeKind::Rect] {
            d.pages[0].elements.push(crate::ui::presets::shape(shape));
        }
        let (after, c) = run(
            d,
            r##"{"remplacer_formes":[{"de":"rond","couleur":"#3377EE"}]}"##,
        )
        .unwrap();
        let els = &after.pages[0].elements;
        assert!(
            matches!(&els[0].kind,Kind::Shape(s) if s.shape==ShapeKind::Ellipse && s.fill==Some(Rgba::hex(0x3377ee)))
        );
        assert_eq!(
            serde_json::to_vec(&els[1]).unwrap(),
            serde_json::to_vec(&c.original.pages[0].elements[1]).unwrap()
        );
    }

    #[test]
    fn cramped_pages_retain_geometry_and_report_it() {
        let mut d = Document::new("test", 320., 320.);
        let mut e = crate::ui::presets::shape(ShapeKind::Rect);
        e.x = 20.;
        e.y = 20.;
        e.w = 280.;
        e.h = 285.;
        d.pages[0].elements.push(e);
        let (after, c) = run(
            d,
            r##"{"marge":95,"disposition":"une_colonne","fond":"#fedcba"}"##,
        )
        .unwrap();
        assert_eq!(c.skipped, 1);
        assert_eq!(after.pages[0].background, Rgba::hex(0xfedcba));
        assert_eq!(
            after.pages[0].elements[0].rect(),
            c.original.pages[0].elements[0].rect()
        );
    }

    #[test]
    fn rejects_unsafe_or_out_of_range_changes() {
        for s in [
            r#"{"suppression":true}"#,
            r#"{"texte":"bonjour"}"#,
            r#"{"epaisseur":-1}"#,
            r#"{"marge":10000}"#,
            r##"{"fond":"#11002200"}"##,
        ] {
            assert!(parse(s).is_err(), "{s}");
        }
        let d = Document::new("test", 794., 1123.);
        for s in [
            r#"{}"#,
            r#"{"pages":[2],"papier":"points"}"#,
            r#"{"remplacer_formes":[{"de":"rectangle","vers":"programme"}]}"#,
        ] {
            assert!(run(d.clone(), s).is_err());
        }
    }
}
