//! Éléments prêts à poser : titres, encadrés de cours, formes, flèches.

use crate::model::*;

const INK: Rgba = Rgba::hex(0x1A1512);

pub fn text_with(s: &str) -> Element {
    Element::new(
        0.0,
        0.0,
        420.0,
        30.0,
        Kind::Text(TextProps::new(s, "Montserrat", 18.0, INK)),
    )
}

pub fn body_text() -> Element {
    text_with("")
}

pub struct TextPreset {
    pub label: &'static str,
    pub hint: &'static str,
    pub build: fn() -> Element,
}

fn titled(s: &str, font: &str, size: f32, w: f32, bold: bool) -> Element {
    let mut t = TextProps::new(s, font, size, INK);
    t.bold = bold;
    t.line_height = 1.15;
    Element::new(0.0, 0.0, w, size * 1.3, Kind::Text(t))
}

pub static TEXTS: &[TextPreset] = &[
    TextPreset {
        label: "Ajouter un titre",
        hint: "Funnel Display",
        build: || titled("Mon titre", "Funnel Display", 44.0, 520.0, false),
    },
    TextPreset {
        label: "Ajouter un sous-titre",
        hint: "Montserrat gras",
        build: || titled("Mon sous-titre", "Montserrat", 24.0, 460.0, true),
    },
    TextPreset {
        label: "Ajouter du texte",
        hint: "Montserrat",
        build: || text_with("Écris ton texte ici."),
    },
    TextPreset {
        label: "Écriture d'école",
        hint: "Cursive",
        build: || {
            titled(
                "Je recopie ma leçon",
                "Playwrite FR Moderne",
                26.0,
                520.0,
                false,
            )
        },
    },
    TextPreset {
        label: "Texte facile à lire",
        hint: "Andika",
        build: || {
            titled(
                "Un texte clair, pour bien lire.",
                "Andika",
                22.0,
                480.0,
                false,
            )
        },
    },
    TextPreset {
        label: "Liste à puces",
        hint: "Commence par « - »",
        build: || {
            let mut e = text_with("- Premier point\n- Deuxième point\n- Troisième point");
            e.w = 380.0;
            e
        },
    },
];

pub struct BoxPreset {
    pub label: &'static str,
    pub icon: &'static str,
    pub fill: Rgba,
    pub accent: Rgba,
    pub sample: &'static str,
}

pub static BOXES: &[BoxPreset] = &[
    BoxPreset {
        label: "Définition",
        icon: "definition",
        fill: Rgba::hex(0xFFF3E8),
        accent: Rgba::hex(0xFF6A1A),
        sample: "Le mot à définir : sa définition en une phrase.",
    },
    BoxPreset {
        label: "À retenir",
        icon: "memo",
        fill: Rgba::hex(0xFFF6D9),
        accent: Rgba::hex(0xFFB547),
        sample: "- L'idée essentielle\n- Un ==mot clé== à connaître",
    },
    BoxPreset {
        label: "Exemple",
        icon: "exemple",
        fill: Rgba::hex(0xE6F5FB),
        accent: Rgba::hex(0x6EC1E4),
        sample: "Un exemple concret pour comprendre.",
    },
    BoxPreset {
        label: "Propriété",
        icon: "propriete",
        fill: Rgba::hex(0xEAF8E2),
        accent: Rgba::hex(0x2E7D32),
        sample: "Si… alors…",
    },
    BoxPreset {
        label: "Attention",
        icon: "attention",
        fill: Rgba::hex(0xFFE0E6),
        accent: Rgba::hex(0xE5484D),
        sample: "Le piège à éviter !",
    },
    BoxPreset {
        label: "Astuce",
        icon: "conseils-methodes",
        fill: Rgba::hex(0xF3E8FF),
        accent: Rgba::hex(0x8E4EC6),
        sample: "Une astuce pour s'en souvenir.",
    },
    BoxPreset {
        label: "Théorème",
        icon: "propriete",
        fill: Rgba::hex(0xE9FBF2),
        accent: Rgba::hex(0x0F9D63),
        sample: "Sous ces hypothèses, on peut démontrer que…",
    },
    BoxPreset {
        label: "Remarque",
        icon: "memo",
        fill: Rgba::hex(0xF3F1EC),
        accent: Rgba::hex(0x6B5844),
        sample: "Un détail qui mérite une précision.",
    },
    BoxPreset {
        label: "Question",
        icon: "quiz",
        fill: Rgba::hex(0xFFFFFF),
        accent: Rgba::hex(0x1A1512),
        sample: "Ma question pour me tester…",
    },
    BoxPreset {
        label: "Réponse",
        icon: "valide",
        fill: Rgba::hex(0xF5EFE3),
        accent: Rgba::hex(0xC24A0A),
        sample: "La réponse (cachée en mode révision).",
    },
];

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum CardStyle {
    #[default]
    Classic,
    Outline,
    Solid,
    Soft,
    Minimal,
    Double,
}

impl CardStyle {
    pub const ALL: [(Self, &'static str); 6] = [
        (Self::Classic, "Pastel"),
        (Self::Outline, "Contour"),
        (Self::Solid, "Plein"),
        (Self::Soft, "Doux"),
        (Self::Minimal, "Titre seul"),
        (Self::Double, "Cahier"),
    ];
    pub fn apply(self, t: &mut TextProps, accent: Rgba, wash: Rgba) {
        use CardStyle::*;
        t.accent = matches!(self, Classic | Double).then_some(accent);
        t.stroke = matches!(self, Outline | Double).then_some(accent);
        t.fill = match self {
            Classic | Soft | Double => Some(wash),
            Solid => Some(accent),
            _ => None,
        };
        t.color = match self {
            Solid => crate::composer::contrast(accent),
            Soft | Classic | Double => crate::composer::contrast(wash),
            Minimal => accent,
            Outline => INK,
        };
        t.padding = t.decor_scale
            * match self {
                Minimal => 4.,
                Double => 14.,
                _ => 16.,
            };
        t.radius = t.decor_scale
            * match self {
                Minimal | Double => 0.,
                Soft => 24.,
                _ => 14.,
            };
    }
}

pub fn boxed(p: &BoxPreset) -> Element {
    let mut t = TextProps::new(p.sample, "Montserrat", 15.0, INK);
    t.fill = Some(p.fill);
    t.accent = Some(p.accent);
    t.label = Some(p.label.into());
    t.radius = 14.0;
    t.padding = 16.0;
    t.line_height = 1.45;
    let mut e = Element::new(0.0, 0.0, 520.0, 90.0, Kind::Text(t));
    e.quiz = p.label == "Réponse";
    e
}

pub fn shape(kind: ShapeKind) -> Element {
    let (w, h) = match kind {
        ShapeKind::Arrow | ShapeKind::Ribbon | ShapeKind::Chevron => (220.0, 110.0),
        ShapeKind::Capsule => (240., 80.),
        ShapeKind::Trapezoid | ShapeKind::Parallelogram => (220., 145.),
        ShapeKind::Bubble | ShapeKind::Cloud => (260.0, 170.0),
        ShapeKind::Rect => (240.0, 150.0),
        _ => (180.0, 180.0),
    };
    let fill = match kind {
        ShapeKind::Star => Rgba::hex(0xFFB547),
        ShapeKind::Heart => Rgba::hex(0xF66080),
        ShapeKind::Polygon | ShapeKind::Shield => Rgba::hex(0x9273DD),
        ShapeKind::Chevron | ShapeKind::Capsule => Rgba::hex(0x159E92),
        ShapeKind::Cross | ShapeKind::Ribbon => Rgba::hex(0x5288EA),
        ShapeKind::Bubble | ShapeKind::Cloud => Rgba::hex(0xFFFFFF),
        ShapeKind::Ellipse => Rgba::hex(0x6EC1E4),
        ShapeKind::Arrow => Rgba::hex(0xFF6A1A),
        _ => Rgba::hex(0xFFD7A8),
    };
    let stroke = matches!(kind, ShapeKind::Bubble | ShapeKind::Cloud).then_some(INK);
    Element::new(
        0.0,
        0.0,
        w,
        h,
        Kind::Shape(ShapeProps {
            options: ShapeOptions {
                position: if kind == ShapeKind::Bubble { 24 } else { 50 },
                ..Default::default()
            },
            shape: kind,
            fill: Some(fill),
            stroke,
            stroke_width: 2.5,
            radius: if matches!(kind, ShapeKind::Rect | ShapeKind::Bubble) {
                18.0
            } else {
                0.0
            },
            dashed: false,
        }),
    )
}

pub fn arrow(head: bool) -> Element {
    Element::new(
        0.0,
        0.0,
        240.0,
        0.0,
        Kind::Line(LineProps {
            color: INK,
            width: 4.0,
            arrow_start: false,
            arrow_end: head,
            dashed: false,
        }),
    )
}

pub fn dashed_line() -> Element {
    Element::new(
        0.0,
        0.0,
        300.0,
        0.0,
        Kind::Line(LineProps {
            color: Rgba::hex(0x635E5A),
            width: 2.5,
            arrow_start: false,
            arrow_end: false,
            dashed: true,
        }),
    )
}

pub fn double_arrow() -> Element {
    Element::new(
        0.0,
        0.0,
        240.0,
        0.0,
        Kind::Line(LineProps {
            color: Rgba::hex(0xFF6A1A),
            width: 4.0,
            arrow_start: true,
            arrow_end: true,
            dashed: false,
        }),
    )
}

pub fn art(source: ArtSource, id: &str, tint: Option<Rgba>) -> Element {
    let w = match source {
        ArtSource::Workyt => 96.0,
        ArtSource::Foxy => 200.0,
        ArtSource::Sticker => 140.0,
    };
    crate::templates::art_el(source, id, 0.0, 0.0, w, tint)
}

pub fn image(image_id: &str, w: f32, h: f32) -> Element {
    // Taille raisonnable sur la page, proportions conservées.
    let k = (420.0 / w.max(h)).min(1.0);
    Element::new(
        0.0,
        0.0,
        w * k,
        h * k,
        Kind::Image(ImageProps {
            image: image_id.into(),
            radius: 0.0,
        }),
    )
}

#[test]
fn six_card_styles_preserve_content() {
    let mut e = boxed(&BOXES[5]);
    let Kind::Text(t) = &mut e.kind else { panic!() };
    let mut variants = std::collections::HashSet::new();
    for (style, _) in CardStyle::ALL {
        style.apply(t, Rgba::hex(0x8e4ec6), Rgba::hex(0xf3e8ff));
        assert_eq!(t.text, BOXES[5].sample);
        assert_eq!(t.label.as_deref(), Some("Astuce"));
        variants.insert((t.accent, t.fill, t.stroke));
    }
    assert_eq!(variants.len(), 6);
}
