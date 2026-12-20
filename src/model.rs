//! Modèle de document : une fiche = des pages, une page = des éléments posés à plat.
//! Unités : pixels CSS à 96 ppp (A4 = 794 × 1123).

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

pub const FORMAT: &str = "workyt-ultra";
pub const FORMAT_VERSION: u32 = 1;
pub const MM: f32 = 96.0 / 25.4;

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// Identifiant unique dans la session, poussé au-delà de ceux d'un fichier ouvert.
pub fn new_id() -> u64 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}
pub fn bump_ids_past(max: u64) {
    NEXT_ID.fetch_max(max + 1, Ordering::Relaxed);
}

// ---------- Couleur ----------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgba(pub [u8; 4]);

impl Rgba {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self([r, g, b, 255])
    }
    pub const fn hex(v: u32) -> Self {
        Self([(v >> 16) as u8, (v >> 8) as u8, v as u8, 255])
    }
    pub fn with_alpha(self, a: u8) -> Self {
        Self([self.0[0], self.0[1], self.0[2], a])
    }
    pub fn to_hex(self) -> String {
        let [r, g, b, a] = self.0;
        if a == 255 {
            format!("#{r:02X}{g:02X}{b:02X}")
        } else {
            format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim().trim_start_matches('#');
        let v = |i: usize| u8::from_str_radix(s.get(i..i + 2)?, 16).ok();
        match s.len() {
            6 => Some(Self([v(0)?, v(2)?, v(4)?, 255])),
            8 => Some(Self([v(0)?, v(2)?, v(4)?, v(6)?])),
            _ => None,
        }
    }
    pub fn to_egui(self) -> egui::Color32 {
        let [r, g, b, a] = self.0;
        egui::Color32::from_rgba_unmultiplied(r, g, b, a)
    }
    pub fn from_egui(c: egui::Color32) -> Self {
        Self(c.to_srgba_unmultiplied())
    }
    /// Luminance relative (WCAG), pour choisir un texte lisible par-dessus.
    pub fn luminance(self) -> f32 {
        let f = |c: u8| {
            let c = c as f32 / 255.0;
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(self.0[0]) + 0.7152 * f(self.0[1]) + 0.0722 * f(self.0[2])
    }
}

impl Serialize for Rgba {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_hex())
    }
}
impl<'de> Deserialize<'de> for Rgba {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Rgba::parse(&s).ok_or_else(|| serde::de::Error::custom(format!("couleur invalide : {s}")))
    }
}

// ---------- Document ----------

pub const KIND_FICHE: &str = "fiche";
fn kind_fiche() -> String {
    KIND_FICHE.into()
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Document {
    pub format: String,
    pub version: u32,
    /// Type de projet contenu dans le .wkt (voir `wkt.rs`). Ici toujours « fiche ».
    #[serde(default = "kind_fiche")]
    pub kind: String,
    pub title: String,
    pub width: f32,
    pub height: f32,
    pub pages: Vec<Page>,
    /// Images importées, partagées entre l'historique et les copies (Arc).
    #[serde(default)]
    pub images: BTreeMap<String, Arc<ImageData>>,
    /// Libre (on pose chaque élément où on veut) ou Document (le texte s'écoule de page en page).
    #[serde(default)]
    pub layout: Layout,
    /// Marges du mode Document, en px de page.
    #[serde(default = "default_margin")]
    pub margin: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Layout {
    #[default]
    Free,
    Flow,
}

fn default_margin() -> f32 {
    72.0
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ImageData {
    pub mime: String,
    /// Contenu original encodé en base64.
    pub data: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
#[serde(rename_all = "kebab-case")]
pub enum Paper {
    Blank,
    /// Grands carreaux d'écolier (réglure Seyès).
    Seyes,
    /// Petits carreaux 5 mm.
    Grid,
    Lines,
    Dots,
}

impl Paper {
    pub const ALL: [Paper; 5] = [
        Paper::Blank,
        Paper::Seyes,
        Paper::Grid,
        Paper::Lines,
        Paper::Dots,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Paper::Blank => "Uni",
            Paper::Seyes => "Seyès",
            Paper::Grid => "Petits carreaux",
            Paper::Lines => "Lignes",
            Paper::Dots => "Pointillés",
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Page {
    pub id: u64,
    pub background: Rgba,
    pub paper: Paper,
    pub elements: Vec<Element>,
}

impl Page {
    pub fn new(background: Rgba, paper: Paper) -> Self {
        Self {
            id: new_id(),
            background,
            paper,
            elements: Vec::new(),
        }
    }
    pub fn find(&self, id: u64) -> Option<&Element> {
        self.elements.iter().find(|e| e.id == id)
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Element {
    pub id: u64,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    /// Degrés, sens horaire.
    #[serde(default)]
    pub rotation: f32,
    #[serde(default = "one")]
    pub opacity: f32,
    #[serde(default)]
    pub locked: bool,
    /// Caché en mode révision : il faut cliquer pour le révéler.
    #[serde(default)]
    pub quiz: bool,
    /// Cache indépendant posé sur une image, un mot ou un schéma.
    #[serde(default, skip_serializing_if = "is_false")]
    pub mask: bool,
    /// En révision, seuls les passages surlignés de ce bloc sont masqués.
    #[serde(default, skip_serializing_if = "is_false")]
    pub cloze: bool,
    /// Palette personnalisée d’origine pour pouvoir recolorer le bloc à sa réouverture.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub palette: Option<crate::composer::Style>,
    /// Groupe de la page. Ses éléments restent éditables séparément.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<u64>,
    /// Dans un tableau groupé, les cellules d’une ligne prennent la même hauteur.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub table_row: Option<u8>,
    /// Mode Document : l'élément suit le fil du texte (placé par `docflow`), sinon il flotte.
    #[serde(default, skip_serializing_if = "is_false")]
    pub flow: bool,
    /// Style de paragraphe en mode Document (« normal », « titre1 », « box:Définition »…).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub para: Option<String>,
    /// Mode Document : largeur choisie d'un bloc de texte (sinon toute la colonne). Les blocs
    /// étroits qui se suivent se rangent côte à côte, comme des colonnes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub largeur: Option<f32>,
    pub kind: Kind,
}

fn is_false(b: &bool) -> bool {
    !*b
}

fn one() -> f32 {
    1.0
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Kind {
    Text(TextProps),
    Shape(ShapeProps),
    Line(LineProps),
    Art(ArtProps),
    Image(ImageProps),
    /// Formule (maths, physique, chimie), enregistrée en écriture Workyt.
    Math(MathProps),
    /// Carte d'histoire-géographie.
    Map(crate::carte::MapProps),
    /// Trait à main levée (mode Stylet).
    Ink(crate::ink::InkProps),
    /// Circuit électrique (schéma normalisé, calcul du régime continu et bilan d'énergie).
    Circuit(crate::circuit::Circuit),
    /// Programme Python scolaire, avec son dernier résultat.
    Code(CodeProps),
    /// Frise chronologique.
    Frise(crate::frise::FriseProps),
    Geometry(crate::geometry::Plane),
    /// Outil de sciences vivant (SVT, physique, chimie, graphiques de données).
    Science(crate::sciences::Science),
}

/// Un trait de tortue enregistré avec le programme (coordonnées « tortue », y vers le haut).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TraitTortue {
    pub de: [f32; 2],
    pub a: [f32; 2],
    /// Couleur 0xRRGGBB.
    pub couleur: u32,
    pub epaisseur: f32,
}

/// L'erreur de la dernière exécution : sa ligne (0 si inconnue) et le message complet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CodeErreur {
    pub ligne: usize,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CodeProps {
    pub source: String,
    /// Sortie de la dernière exécution, gardée pour l'affichage et l'export.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sortie: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub erreur: Option<CodeErreur>,
    /// Dessin de la tortue de la dernière exécution.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tortue: Vec<TraitTortue>,
    /// Réponses données à l'avance aux `input()`, dans l'ordre.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entrees: Vec<String>,
    #[serde(default = "yes")]
    pub afficher_sortie: bool,
}

fn yes() -> bool {
    true
}

impl CodeProps {
    pub fn new(source: &str) -> Self {
        Self {
            source: source.into(),
            sortie: String::new(),
            erreur: None,
            tortue: Vec::new(),
            entrees: Vec::new(),
            afficher_sortie: true,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct MathProps {
    /// La formule en écriture Workyt (voir `math::wk`) ; les anciens fichiers ont du LaTeX.
    #[serde(rename = "formule", alias = "latex")]
    pub src: String,
    /// Taille du corps de la formule (avant ajustement au cadre).
    pub size: f32,
    pub color: Rgba,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
#[serde(rename_all = "kebab-case")]
pub enum Align {
    Left,
    Center,
    Right,
    Justify,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct TextProps {
    /// Texte avec balisage léger : **gras**, __souligné__, ==surligné==, ~~barré~~, !!couleur!!
    pub text: String,
    pub font: String,
    pub size: f32,
    #[serde(default)]
    pub bold: bool,
    #[serde(default)]
    pub italic: bool,
    pub color: Rgba,
    pub align: Align,
    #[serde(default = "default_line_height")]
    pub line_height: f32,
    #[serde(default)]
    pub letter_spacing: f32,
    /// Fond de l'encadré (None = texte nu).
    #[serde(default)]
    pub fill: Option<Rgba>,
    #[serde(default)]
    pub stroke: Option<Rgba>,
    /// Barre verticale à gauche (encadrés Définition, À retenir…).
    #[serde(default)]
    pub accent: Option<Rgba>,
    /// Pastille au-dessus du texte, en capitales (ex. « DÉFINITION »).
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub radius: f32,
    #[serde(default)]
    pub padding: f32,
    /// Échelle des détails de l’encadré qui n’ont pas leur propre réglage.
    #[serde(default = "one", skip_serializing_if = "unit_scale")]
    pub decor_scale: f32,
    /// Couleur du balisage !!…!! et du surlignage ==…==.
    #[serde(default = "default_mark")]
    pub mark: Rgba,
}

fn default_line_height() -> f32 {
    1.35
}
fn default_mark() -> Rgba {
    Rgba::hex(0xFFD7A8)
}

fn unit_scale(k: &f32) -> bool {
    *k == 1.0
}

impl TextProps {
    pub fn new(text: &str, font: &str, size: f32, color: Rgba) -> Self {
        Self {
            text: text.into(),
            font: font.into(),
            size,
            bold: false,
            italic: false,
            color,
            align: Align::Left,
            line_height: default_line_height(),
            letter_spacing: 0.0,
            fill: None,
            stroke: None,
            accent: None,
            label: None,
            radius: 0.0,
            padding: 0.0,
            decor_scale: 1.0,
            mark: default_mark(),
        }
    }
    /// Toujours repartir des valeurs au début du geste, y compris pour un groupe.
    pub fn resize_from(&mut self, original: &Self, k: f32) {
        self.size = (original.size * k).clamp(0.1, 400.0);
        self.letter_spacing = original.letter_spacing * k;
        self.padding = original.padding * k;
        self.radius = original.radius * k;
        self.decor_scale = original.decor_scale * k;
    }
    /// Hauteur réservée à la pastille, en px de page.
    pub fn label_height(&self) -> f32 {
        if self.label.as_deref().is_some_and(|l| !l.is_empty()) {
            22.0 * self.decor_scale
        } else {
            0.0
        }
    }
    pub fn inner_left(&self) -> f32 {
        self.padding
            + if self.accent.is_some() {
                6.0 * self.decor_scale
            } else {
                0.0
            }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
#[serde(rename_all = "kebab-case")]
pub enum ShapeKind {
    Rect,
    Ellipse,
    Triangle,
    Diamond,
    Hexagon,
    Star,
    Arrow,
    Bubble,
    Cloud,
    Pen,
    Polygon,
    Heart,
    Trapezoid,
    Parallelogram,
    Chevron,
    Cross,
    Ribbon,
    Shield,
    Capsule,
}

impl ShapeKind {
    pub const ALL: [ShapeKind; 18] = [
        ShapeKind::Rect,
        ShapeKind::Ellipse,
        ShapeKind::Triangle,
        ShapeKind::Diamond,
        ShapeKind::Hexagon,
        ShapeKind::Star,
        ShapeKind::Arrow,
        ShapeKind::Bubble,
        ShapeKind::Cloud,
        Self::Polygon,
        Self::Heart,
        Self::Trapezoid,
        Self::Parallelogram,
        Self::Chevron,
        Self::Cross,
        Self::Ribbon,
        Self::Shield,
        Self::Capsule,
    ];
    pub fn label(self) -> &'static str {
        match self {
            ShapeKind::Rect => "Rectangle",
            ShapeKind::Ellipse => "Rond",
            ShapeKind::Triangle => "Triangle",
            ShapeKind::Diamond => "Losange",
            ShapeKind::Hexagon => "Hexagone",
            ShapeKind::Star => "Étoile",
            ShapeKind::Arrow => "Grosse flèche",
            ShapeKind::Bubble => "Bulle",
            ShapeKind::Cloud => "Nuage",
            Self::Pen => "Tracé à la plume",
            Self::Polygon => "Polygone",
            Self::Heart => "Cœur",
            Self::Trapezoid => "Trapèze",
            Self::Parallelogram => "Parallélogramme",
            Self::Chevron => "Chevron",
            Self::Cross => "Croix",
            Self::Ribbon => "Ruban",
            Self::Shield => "Écusson",
            Self::Capsule => "Capsule",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShapeOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<crate::geom::PenPath>,
    pub keep_ratio: bool,
    pub scale_style: bool,
    pub flip_x: bool,
    pub flip_y: bool,
    /// Haut gauche, haut droit, bas droit, bas gauche.
    pub corners: Option<[f32; 4]>,
    pub points: u8,
    /// Profondeur, épaisseur et position en pourcentage du cadre local.
    pub depth: u8,
    pub thickness: u8,
    pub position: u8,
    pub gradient: Option<Rgba>,
    pub angle: f32,
    pub shadow: f32,
    pub dash: Option<[f32; 2]>,
}
impl Default for ShapeOptions {
    fn default() -> Self {
        Self {
            path: None,
            keep_ratio: false,
            scale_style: true,
            flip_x: false,
            flip_y: false,
            corners: None,
            points: 5,
            depth: 38,
            thickness: 44,
            position: 50,
            gradient: None,
            angle: 35.,
            shadow: 0.,
            dash: None,
        }
    }
}
impl ShapeOptions {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShapeProps {
    #[serde(default, skip_serializing_if = "ShapeOptions::is_default")]
    pub options: ShapeOptions,
    pub shape: ShapeKind,
    pub fill: Option<Rgba>,
    pub stroke: Option<Rgba>,
    pub stroke_width: f32,
    #[serde(default)]
    pub radius: f32,
    #[serde(default)]
    pub dashed: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct LineProps {
    /// Le trait va de (x, y) à (x + w, y + h) ; w et h peuvent être négatifs.
    pub color: Rgba,
    pub width: f32,
    #[serde(default)]
    pub arrow_start: bool,
    #[serde(default)]
    pub arrow_end: bool,
    #[serde(default)]
    pub dashed: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Debug)]
#[serde(rename_all = "kebab-case")]
pub enum ArtSource {
    Workyt,
    Foxy,
    Sticker,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ArtProps {
    pub source: ArtSource,
    pub id: String,
    /// Couleur des icônes monochromes Workyt.
    #[serde(default)]
    pub tint: Option<Rgba>,
    #[serde(default)]
    pub flip: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ImageProps {
    pub image: String,
    #[serde(default)]
    pub radius: f32,
}

impl Element {
    pub fn new(x: f32, y: f32, w: f32, h: f32, kind: Kind) -> Self {
        Self {
            id: new_id(),
            x,
            y,
            w,
            h,
            rotation: 0.0,
            opacity: 1.0,
            locked: false,
            quiz: false,
            mask: false,
            cloze: false,
            palette: None,
            group: None,
            table_row: None,
            flow: false,
            para: None,
            largeur: None,
            kind,
        }
    }
    pub fn is_line(&self) -> bool {
        matches!(self.kind, Kind::Line(_))
    }
    /// Boîte englobante non tournée (normalisée pour les traits).
    pub fn rect(&self) -> egui::Rect {
        let a = egui::pos2(self.x, self.y);
        let b = egui::pos2(self.x + self.w, self.y + self.h);
        egui::Rect::from_two_pos(a, b)
    }
    pub fn center(&self) -> egui::Pos2 {
        self.rect().center()
    }
    /// Boîte englobante en tenant compte de la rotation.
    pub fn bounds(&self) -> egui::Rect {
        if self.rotation == 0.0 || self.is_line() {
            return self.rect().expand(if self.is_line() { 4.0 } else { 0.0 });
        }
        let r = self.rect();
        let c = r.center();
        let rot = egui::emath::Rot2::from_angle(self.rotation.to_radians());
        let pts = [
            r.left_top(),
            r.right_top(),
            r.right_bottom(),
            r.left_bottom(),
        ]
        .map(|p| c + rot * (p - c));
        egui::Rect::from_points(&pts)
    }
    /// Le point de la page touche-t-il l'élément ?
    pub fn hit(&self, p: egui::Pos2, tolerance: f32) -> bool {
        if let Kind::Line(l) = &self.kind {
            let a = egui::pos2(self.x, self.y);
            let b = egui::pos2(self.x + self.w, self.y + self.h);
            return dist_to_segment(p, a, b) <= (l.width * 0.5 + tolerance).max(6.0);
        }
        let c = self.center();
        let rot = egui::emath::Rot2::from_angle(-self.rotation.to_radians());
        let local = c + rot * (p - c);
        if let Kind::Shape(s) = &self.kind {
            let pad = tolerance
                + if s.stroke.is_some() {
                    s.stroke_width.max(0.) * 0.5
                } else {
                    0.
                };
            if !self.rect().expand(pad).contains(local) {
                return false;
            }
            let point = (local - self.rect().min).to_pos2();
            let pts = crate::geom::shape_outline(s, self.w, self.h);
            let mut inside = false;
            if s.open_path() {
                return pts
                    .windows(2)
                    .any(|pair| dist_to_segment(point, pair[0], pair[1]) <= pad.max(4.));
            }
            for (a, b) in pts.iter().zip(pts.iter().cycle().skip(1)) {
                if dist_to_segment(point, *a, *b) <= pad {
                    return true;
                }
                if (a.y > point.y) != (b.y > point.y)
                    && point.x < (b.x - a.x) * (point.y - a.y) / (b.y - a.y) + a.x
                {
                    inside = !inside;
                }
            }
            return inside
                && (s.fill.is_some() || s.stroke.is_none() || s.stroke_width <= 0. || self.mask);
        }
        self.rect().expand(tolerance).contains(local)
    }
    pub fn has_highlights(&self) -> bool {
        matches!(&self.kind, Kind::Text(t) if t.text.contains("==") && crate::text::parse(&t.text).iter()
            .any(|s| matches!(s, crate::text::Seg::Text {style, range} if style.highlight && !t.text[range.clone()].trim().is_empty())))
    }

    pub fn hides_highlights(&self) -> bool {
        self.quiz && self.cloze && self.has_highlights()
    }

    pub fn kind_label(&self) -> &'static str {
        if self.mask {
            return "Cache de révision";
        }
        match &self.kind {
            Kind::Text(t) if t.fill.is_some() || t.accent.is_some() => "Encadré",
            Kind::Text(_) => "Texte",
            Kind::Shape(s) => s.shape.label(),
            Kind::Line(l) if l.arrow_end || l.arrow_start => "Flèche",
            Kind::Line(_) => "Trait",
            Kind::Art(a) => match a.source {
                ArtSource::Workyt => "Icône Workyt",
                ArtSource::Foxy => "Foxy",
                ArtSource::Sticker => "Sticker",
            },
            Kind::Image(_) => "Image",
            Kind::Math(_) => "Formule",
            Kind::Map(_) => "Carte",
            Kind::Ink(i) if i.pen == crate::ink::Pen::Highlighter => "Surlignage",
            Kind::Ink(_) => "Trait à main levée",
            Kind::Circuit(_) => "Circuit électrique",
            Kind::Code(_) => "Programme Python",
            Kind::Frise(_) => "Frise chronologique",
            Kind::Geometry(_) => "Géométrie dynamique",
            Kind::Science(s) => s.libelle(),
        }
    }
}

pub fn dist_to_segment(p: egui::Pos2, a: egui::Pos2, b: egui::Pos2) -> f32 {
    let ab = b - a;
    let len2 = ab.length_sq();
    if len2 < 1e-6 {
        return (p - a).length();
    }
    let t = ((p - a).dot(ab) / len2).clamp(0.0, 1.0);
    (p - (a + ab * t)).length()
}

impl Document {
    pub fn new(title: &str, width: f32, height: f32) -> Self {
        Self {
            format: FORMAT.into(),
            version: FORMAT_VERSION,
            kind: KIND_FICHE.into(),
            title: title.into(),
            width,
            height,
            pages: vec![Page::new(crate::theme::PAPER_RGBA, Paper::Blank)],
            images: BTreeMap::new(),
            layout: Layout::Free,
            margin: default_margin(),
        }
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("sérialisation du document")
    }
    pub fn read_only(s: &str) -> Result<Self, String> {
        let mut doc: Document =
            serde_json::from_str(s).map_err(|e| format!("Fichier illisible : {e}"))?;
        if doc.format != FORMAT {
            return Err("Ce fichier n'est pas une fiche Workyt Ultra.".into());
        }
        if doc.kind != KIND_FICHE {
            return Err(format!(
                "Ce fichier .wkt contient un projet « {} », pas une fiche.",
                doc.kind
            ));
        }
        if doc.version > FORMAT_VERSION {
            return Err("Cette fiche vient d'une version plus récente de Workyt Ultra.".into());
        }
        for e in doc.pages.iter_mut().flat_map(|p| &mut p.elements) {
            if let Kind::Frise(p) = &mut e.kind {
                // Les anciennes frises étaient composées à la largeur de leur cadre.
                if p.largeur_reference <= 0.0 {
                    p.largeur_reference = e.w.max(160.0);
                }
            }
            if let Kind::Geometry(g) = &e.kind {
                if !g.valid() {
                    return Err("Construction géométrique invalide.".into());
                }
            }
            if let Kind::Shape(s) = &e.kind {
                if s.shape == ShapeKind::Pen
                    && !s
                        .options
                        .path
                        .as_ref()
                        .is_some_and(crate::geom::PenPath::valid)
                {
                    return Err("Tracé à la plume invalide.".into());
                }
                let values = [
                    e.x,
                    e.y,
                    e.w,
                    e.h,
                    e.rotation,
                    s.stroke_width,
                    s.radius,
                    s.options.shadow,
                ];
                if values
                    .iter()
                    .any(|v| !v.is_finite() || v.abs() > 1_000_000.)
                    || e.w < 0.
                    || e.h < 0.
                {
                    return Err("Dimensions ou position de forme invalides.".into());
                }
            }
        }
        Ok(doc)
    }

    pub fn from_json(s: &str) -> Result<Self, String> {
        let doc = Self::read_only(s)?;
        let max = doc
            .pages
            .iter()
            .flat_map(|p| {
                std::iter::once(p.id)
                    .chain(p.elements.iter().map(|e| e.id.max(e.group.unwrap_or(0))))
            })
            .max()
            .unwrap_or(0);
        bump_ids_past(max);
        Ok(doc)
    }
    /// Page et index d'un élément.
    pub fn locate(&self, id: u64) -> Option<(usize, usize)> {
        self.pages.iter().enumerate().find_map(|(pi, p)| {
            p.elements
                .iter()
                .position(|e| e.id == id)
                .map(|ei| (pi, ei))
        })
    }
    pub fn get(&self, id: u64) -> Option<&Element> {
        self.locate(id).map(|(p, e)| &self.pages[p].elements[e])
    }
    pub fn get_mut(&mut self, id: u64) -> Option<&mut Element> {
        self.locate(id).map(|(p, e)| &mut self.pages[p].elements[e])
    }
    /// Retire les images que plus aucun élément n'utilise.
    pub fn gc_images(&mut self) {
        let used: std::collections::HashSet<&str> = self
            .pages
            .iter()
            .flat_map(|p| p.elements.iter())
            .flat_map(|e| -> Vec<&str> {
                match &e.kind {
                    Kind::Image(i) => vec![i.image.as_str()],
                    Kind::Frise(f) => f.jalons.iter().filter_map(|j| j.image.as_deref()).collect(),
                    _ => Vec::new(),
                }
            })
            .collect();
        let used: std::collections::HashSet<String> = used.into_iter().map(String::from).collect();
        self.images.retain(|k, _| used.contains(k));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_roundtrip() {
        let c = Rgba([255, 106, 26, 128]);
        assert_eq!(Rgba::parse(&c.to_hex()), Some(c));
        assert_eq!(Rgba::parse("#FF6A1A"), Some(Rgba::hex(0xFF6A1A)));
        assert_eq!(Rgba::parse("zz"), None);
    }

    #[test]
    fn json_roundtrip_and_ids() {
        let mut d = Document::new("Test", 794.0, 1123.0);
        let mut e = Element::new(
            10.0,
            10.0,
            100.0,
            40.0,
            Kind::Text(TextProps::new("Bonjour", "Montserrat", 16.0, Rgba::hex(0))),
        );
        e.id = 9_000;
        d.pages[0].elements.push(e);
        let back = Document::from_json(&d.to_json()).unwrap();
        assert_eq!(back.pages[0].elements[0].id, 9_000);
        assert!(new_id() > 9_000);
    }

    #[test]
    fn new_elements_roundtrip() {
        let mut d = Document::new("Test", 794.0, 1123.0);
        let circuit = crate::circuit::exemple("serie").unwrap();
        let mut code = CodeProps::new("print('bonjour')\n");
        code.sortie = "bonjour\n".into();
        code.erreur = Some(CodeErreur {
            ligne: 2,
            message: "Ligne 2 : oups".into(),
        });
        code.tortue.push(TraitTortue {
            de: [0.0, 0.0],
            a: [10.0, 5.0],
            couleur: 0xFF6A1A,
            epaisseur: 2.0,
        });
        code.entrees.push("12".into());
        let frise = crate::frise::modele("revolution").unwrap();
        for k in [
            Kind::Circuit(circuit.clone()),
            Kind::Code(code.clone()),
            Kind::Frise(frise.clone()),
        ] {
            d.pages[0]
                .elements
                .push(Element::new(10.0, 10.0, 300.0, 200.0, k));
        }
        let back = Document::from_json(&d.to_json()).unwrap();
        let els = &back.pages[0].elements;
        assert!(matches!(&els[0].kind, Kind::Circuit(c) if *c == circuit));
        assert!(matches!(&els[1].kind, Kind::Code(c) if *c == code));
        assert!(matches!(&els[2].kind, Kind::Frise(f) if *f == frise));
        // Les images d'une frise survivent au ménage.
        let mut d2 = back.clone();
        d2.images.insert(
            "img1".into(),
            Arc::new(ImageData {
                mime: "image/png".into(),
                data: String::new(),
            }),
        );
        d2.images.insert(
            "img2".into(),
            Arc::new(ImageData {
                mime: "image/png".into(),
                data: String::new(),
            }),
        );
        if let Kind::Frise(f) = &mut d2.pages[0].elements[2].kind {
            f.jalons[0].image = Some("img1".into());
        }
        d2.gc_images();
        assert!(d2.images.contains_key("img1") && !d2.images.contains_key("img2"));
    }

    #[test]
    fn rejects_foreign_json() {
        assert!(Document::from_json(
            r#"{"format":"autre","version":1,"title":"","width":1,"height":1,"pages":[]}"#
        )
        .is_err());
    }

    #[test]
    fn rotated_hit_test() {
        let mut e = Element::new(
            0.0,
            0.0,
            100.0,
            10.0,
            Kind::Shape(ShapeProps {
                options: Default::default(),
                shape: ShapeKind::Rect,
                fill: None,
                stroke: None,
                stroke_width: 0.0,
                radius: 0.0,
                dashed: false,
            }),
        );
        assert!(e.hit(egui::pos2(95.0, 5.0), 0.0));
        e.rotation = 90.0;
        assert!(!e.hit(egui::pos2(95.0, 5.0), 0.0));
        assert!(e.hit(egui::pos2(50.0, 45.0), 0.0));
    }
}
