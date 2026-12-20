//! Compositions en mode libre. Tous les éléments restent du texte, des traits
//! ou des formes ordinaires pour l'édition, la recherche, la révision et l'export.
use crate::model::*;

const INK: Rgba = Rgba::hex(0x202642);
const WHITE: Rgba = Rgba::hex(0xffffff);
const HAND: &str = "Playwrite FR Moderne";
const SANS: &str = "Funnel Display";
const WIDTH: f32 = 682.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Style {
    pub accent: Rgba,
    pub wash: Rgba,
    pub mark: Rgba,
}

pub const PALETTES: [(&str, Style); 5] = [
    ("Lagon", Style::new(0x086864, 0xdef5ef, 0x9fe9d2)),
    ("Iris", Style::new(0x6342aa, 0xefe9ff, 0xd9c5ff)),
    ("Framboise", Style::new(0xaf3158, 0xffeaf0, 0xffbad4)),
    ("Mandarine", Style::new(0xb04812, 0xffefe0, 0xffd379)),
    ("Encre", Style::new(0x2347a0, 0xe9efff, 0xbedaff)),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Block {
    Heading,
    Section,
    Note,
    Compare,
    Steps,
    Mind,
    Card,
    Practice,
    Water,
    Carbon,
    Nitrogen,
    Atom,
}

pub const BLOCKS: [(Block, &str); 12] = [
    (Block::Heading, "Grand titre"),
    (Block::Section, "Partie"),
    (Block::Note, "Mémo"),
    (Block::Compare, "Comparer"),
    (Block::Steps, "Étapes"),
    (Block::Mind, "Carte mentale"),
    (Block::Card, "Question / réponse"),
    (Block::Practice, "Exercice"),
    (Block::Water, "Eau"),
    (Block::Carbon, "Dioxyde de carbone"),
    (Block::Nitrogen, "Diazote"),
    (Block::Atom, "Atome d’oxygène"),
];

/// Change uniquement les couleurs issues du nuancier de Composer.
/// Les couleurs libres, le texte courant et les illustrations sont conservés.
pub fn recolor(e: &mut Element, target: Style) {
    if e.locked || e.mask {
        return;
    }
    let original = e.palette;
    let map = |color: Rgba| {
        for s in original.into_iter().chain(PALETTES.map(|(_, style)| style)) {
            if color == s.accent {
                return target.accent;
            }
            if color == s.mark {
                return target.mark;
            }
            if color == s.wash {
                return target.wash;
            }
        }
        color
    };
    match &mut e.kind {
        Kind::Text(t) => {
            let header = t.fill.is_some_and(|bg| {
                original
                    .into_iter()
                    .chain(PALETTES.map(|x| x.1))
                    .any(|s| s.accent == bg && t.color == contrast(bg))
            });
            t.color = if header {
                contrast(target.accent)
            } else {
                map(t.color)
            };
            t.fill = if header {
                Some(target.accent)
            } else if original.is_some_and(|s| t.fill == Some(s.wash)) {
                Some(target.wash)
            } else {
                t.fill.map(map)
            };
            t.stroke = t.stroke.map(map);
            t.accent = t.accent.map(map);
            t.mark = if original.is_some_and(|s| t.mark == s.mark) {
                target.mark
            } else {
                map(t.mark)
            };
        }
        Kind::Line(l) => l.color = map(l.color),
        Kind::Shape(s) => {
            s.fill = s.fill.map(map);
            s.stroke = s.stroke.map(map);
        }
        Kind::Science(crate::sciences::Science::Graphique(g)) => {
            g.ambiance = Some(crate::sciences::graphique::Ambiance::depuis(target));
        }
        _ => return,
    }
    e.palette = target.custom();
}

pub fn contrast(bg: Rgba) -> Rgba {
    if bg.luminance() > 0.18 {
        Rgba::hex(0x1a1512)
    } else {
        WHITE
    }
}

fn text(x: f32, y: f32, w: f32, s: &str, size: f32, color: Rgba) -> Element {
    let t = TextProps::new(s, SANS, size, color);
    Element::new(
        x,
        y,
        w,
        size * t.line_height * s.lines().count().max(1) as f32 + 2.0,
        Kind::Text(t),
    )
}

fn centered(mut e: Element, fill: Option<Rgba>, padding: f32) -> Element {
    if let Kind::Text(t) = &mut e.kind {
        t.align = Align::Center;
        t.padding = padding;
        t.fill = fill;
        t.radius = 10.0;
        e.h += 2.0 * padding;
    }
    e
}

pub(crate) fn line(x: f32, y: f32, w: f32, h: f32, color: Rgba, width: f32) -> Element {
    Element::new(
        x,
        y,
        w,
        h,
        Kind::Line(LineProps {
            color,
            width,
            arrow_start: false,
            arrow_end: false,
            dashed: false,
        }),
    )
}

pub(crate) fn circle(x: f32, y: f32, r: f32, fill: Option<Rgba>, stroke: Option<Rgba>) -> Element {
    Element::new(
        x - r,
        y - r,
        2.0 * r,
        2.0 * r,
        Kind::Shape(ShapeProps {
            options: Default::default(),
            shape: ShapeKind::Ellipse,
            fill,
            stroke,
            stroke_width: 1.6,
            radius: 0.0,
            dashed: false,
        }),
    )
}

fn group(els: &mut [Element]) {
    let id = (els.len() > 1).then(new_id);
    for e in els {
        e.group = id;
    }
}

impl Style {
    pub fn custom(self) -> Option<Self> {
        (!PALETTES.iter().any(|&(_, s)| s == self)).then_some(self)
    }

    pub fn tag(self, els: &mut [Element]) {
        let palette = self.custom();
        for e in els {
            e.palette = palette;
            if let Kind::Text(t) = &mut e.kind {
                t.mark = self.mark;
            }
        }
    }

    const fn new(a: u32, b: u32, c: u32) -> Self {
        Self {
            accent: Rgba::hex(a),
            wash: Rgba::hex(b),
            mark: Rgba::hex(c),
        }
    }

    fn highlight(self, x: f32, y: f32, w: f32, s: &str, size: f32, hand: bool) -> Element {
        let mut e = text(x, y, w, s, size, self.accent);
        if let Kind::Text(t) = &mut e.kind {
            t.mark = self.mark;
            if hand {
                t.font = HAND.into();
                t.line_height = 1.8;
                e.h = size * 1.8 + 2.0;
            } else {
                t.bold = true;
            }
        }
        e
    }

    fn section(self, n: &str, title: &str, hand: bool) -> Vec<Element> {
        vec![
            centered(
                text(0., 2., 47., n, 18., contrast(self.accent)),
                Some(self.accent),
                8.,
            ),
            self.highlight(
                63.,
                0.,
                WIDTH - 63.,
                title,
                if hand { 21. } else { 28. },
                hand,
            ),
        ]
    }

    fn panel(self, x: f32, w: f32, s: &str, accent: bool) -> Element {
        let mut e = text(x, 0., w, s, 18., INK);
        if let Kind::Text(t) = &mut e.kind {
            t.fill = Some(if accent {
                self.wash
            } else {
                Rgba::hex(0xf1f3f8)
            });
            t.mark = self.mark;
            t.padding = 15.;
            t.radius = 12.;
            e.h += 30.;
        }
        e
    }

    pub fn build(self, block: Block, hand: bool) -> Vec<Element> {
        use Block::*;
        let mut els = match block {
            Heading => vec![
                text(0., 0., WIDTH, "MATIÈRE · CHAPITRE 01", 14., self.accent),
                self.highlight(
                    0.,
                    27.,
                    WIDTH,
                    "==Le titre de ma fiche==",
                    if hand { 29. } else { 40. },
                    hand,
                ),
                line(0., 98., WIDTH, 0., self.accent, 2.),
            ],
            Section => self.section("01", "==Une idée essentielle==", hand),
            Note => vec![self.panel(
                0.,
                WIDTH,
                "**À retenir**\nUne idée courte et un ==mot clé== pour la retrouver.",
                true,
            )],
            Compare => vec![
                self.panel(0., 331., "**Point commun**\nCe qui les rapproche.", true),
                self.panel(351., 331., "**Différence**\nCe qui les distingue.", false),
            ],
            Steps => {
                let mut out = vec![];
                for (i, s) in ["Observer", "Expliquer", "Conclure"].iter().enumerate() {
                    let x = 245.0 * i as f32;
                    out.push(centered(
                        text(
                            x,
                            0.,
                            192.,
                            &format!("**0{}** {s}", i + 1),
                            18.,
                            self.accent,
                        ),
                        Some(self.wash),
                        14.,
                    ));
                    if i < 2 {
                        let mut arrow = line(x + 202., 26., 33., 0., self.accent, 2.4);
                        if let Kind::Line(l) = &mut arrow.kind {
                            l.arrow_end = true;
                        }
                        out.push(arrow);
                    }
                }
                out
            }
            Mind => {
                let mut out = vec![];
                for (i, s) in ["Définition", "Exemple", "Causes", "Effets"]
                    .iter()
                    .enumerate()
                {
                    let x = if i < 2 { 0. } else { 502. };
                    let y = 116. * (i % 2) as f32;
                    out.push(line(
                        341.,
                        83.,
                        x + 90. - 341.,
                        y + 25. - 83.,
                        self.accent,
                        2.5,
                    ));
                    out.push(centered(
                        text(x, y, 180., s, 18., self.accent),
                        Some(self.wash),
                        13.,
                    ));
                }
                out.push(centered(
                    text(
                        232.,
                        55.,
                        218.,
                        "**Idée centrale**",
                        20.,
                        contrast(self.accent),
                    ),
                    Some(self.accent),
                    14.,
                ));
                out
            }
            Card => self.pair("Ma question", "La réponse à retrouver"),
            Practice => {
                let mut answer = self.panel(
                    0.,
                    WIDTH,
                    "**Correction** Explique les étapes de ta réponse.",
                    true,
                );
                answer.y = 71.;
                answer.quiz = true;
                vec![
                    self.panel(0., WIDTH, "**Exercice** Écris ici la consigne.", false),
                    answer,
                ]
            }
            Water | Carbon | Nitrogen => self.molecule(block),
            Atom => self.atom(),
        };
        self.tag(&mut els);
        group(&mut els);
        els
    }

    fn pair(self, q: &str, a: &str) -> Vec<Element> {
        let mut answer = self.panel(352., 330., a, true);
        answer.quiz = true;
        vec![self.panel(0., 330., q, false), answer]
    }

    fn molecule(self, block: Block) -> Vec<Element> {
        use Block::*;
        let mut els = vec![];
        // Un trait par doublet liant, deux points par doublet non liant.
        let mut atom = |x: f32, y: f32, s: &str| {
            els.push(centered(
                text(
                    x - 23.,
                    y - 23.,
                    46.,
                    s,
                    34.,
                    if s == "H" { INK } else { self.accent },
                ),
                None,
                0.,
            ));
        };
        let (label, pairs): (&str, &[(f32, f32, bool)]) = match block {
            Water => {
                atom(100., 40., "O");
                atom(33., 93., "H");
                atom(167., 93., "H");
                els.extend([
                    line(50., 80., 33., -27., INK, 3.),
                    line(117., 53., 33., 27., INK, 3.),
                ]);
                ("Eau · H₂O", &[(81., 14., false), (119., 14., false)])
            }
            Carbon => {
                atom(30., 60., "O");
                atom(100., 60., "C");
                atom(170., 60., "O");
                for y in [55., 65.] {
                    for x in [49., 119.] {
                        els.push(line(x, y, 32., 0., INK, 3.));
                    }
                }
                (
                    "Dioxyde de carbone · CO₂",
                    &[
                        (30., 33., false),
                        (30., 87., false),
                        (170., 33., false),
                        (170., 87., false),
                    ],
                )
            }
            _ => {
                atom(58., 60., "N");
                atom(142., 60., "N");
                for y in [52., 60., 68.] {
                    els.push(line(78., y, 44., 0., INK, 3.));
                }
                ("Diazote · N₂", &[(29., 60., true), (171., 60., true)])
            }
        };
        for &(x, y, vertical) in pairs {
            for d in [-5., 5.] {
                let (dx, dy) = if vertical { (0., d) } else { (d, 0.) };
                els.push(circle(x + dx, y + dy, 3.4, Some(self.accent), None));
            }
        }
        els.push(centered(
            text(0., 121., 200., label, 15., INK),
            Some(self.wash),
            6.,
        ));
        els
    }

    fn atom(self) -> Vec<Element> {
        let mut els = vec![
            circle(100., 100., 90., None, Some(self.accent)),
            circle(100., 100., 49., None, Some(INK)),
            circle(100., 100., 25., Some(self.wash), None),
            centered(text(80., 82., 40., "O", 26., self.accent), None, 0.),
        ];
        for (r, n, color) in [(49., 2, INK), (90., 6, self.accent)] {
            for i in 0..n {
                let a = std::f32::consts::TAU * i as f32 / n as f32 - 0.6;
                els.push(circle(
                    100. + r * a.cos(),
                    100. + r * a.sin(),
                    6.,
                    Some(color),
                    None,
                ));
            }
        }
        els
    }

    pub fn table(self, rows: &[Vec<&str>], cols: usize, hide: bool) -> Vec<Element> {
        let mut out = vec![];
        let w = (WIDTH + 2.) / cols as f32 - 2.;
        for (i, row) in rows.iter().enumerate() {
            for j in 0..cols {
                let value = row.get(j).copied().unwrap_or("");
                let bg = if i == 0 {
                    self.accent
                } else if i % 2 == 1 {
                    self.wash
                } else {
                    Rgba::hex(0xf3f5f9)
                };
                let mut e = centered(
                    text(
                        j as f32 * (w + 2.),
                        i as f32 * 42.,
                        w,
                        value,
                        if i == 0 { 14. } else { 16. },
                        if i == 0 { contrast(bg) } else { INK },
                    ),
                    Some(bg),
                    9.,
                );
                if let Kind::Text(t) = &mut e.kind {
                    t.bold = i == 0 || j == 0;
                    t.radius = 3.;
                }
                e.quiz = hide && i > 0 && j == cols - 1;
                e.table_row = Some(i as u8);
                out.push(e);
            }
        }
        self.tag(&mut out);
        group(&mut out);
        out
    }
}

/// Même matériel que le panneau Composer, présenté sur une feuille à carreaux.
pub fn lewis() -> Document {
    use Block::*;
    let mut doc = Document::new("Les liaisons chimiques de Lewis", 794., 1123.);
    let p = &mut doc.pages[0];
    p.paper = Paper::Grid;
    let teal = PALETTES[0].1;
    let rose = PALETTES[2].1;
    let iris = PALETTES[1].1;
    let mut put = |x: f32, y: f32, mut els: Vec<Element>| {
        group(&mut els);
        for e in &mut els {
            e.x += x;
            e.y += y;
        }
        p.elements.extend(els);
    };
    put(
        56.,
        45.,
        vec![
            text(
                0.,
                0.,
                WIDTH,
                "**PHYSIQUE-CHIMIE** · SECONDE / STRUCTURE DE LA MATIÈRE",
                14.,
                teal.accent,
            ),
            teal.highlight(0., 35., WIDTH, "Les schémas de Lewis", 36., true),
            line(0., 110., WIDTH, 0., teal.accent, 2.4),
        ],
    );
    put(
        56.,
        180.,
        teal.section("01", "Les doublets d’électrons", true),
    );
    put(
        56.,
        238.,
        vec![
            teal.highlight(0., 0., WIDTH, "==Doublet liant==", 19., false),
            text(
                0.,
                33.,
                WIDTH,
                "Deux électrons partagés entre deux atomes. On les représente par un trait.",
                18.,
                INK,
            ),
            rose.highlight(0., 77., WIDTH, "==Doublet non liant==", 19., false),
            text(
                0.,
                110.,
                WIDTH,
                "Deux électrons sur un même atome. Ici, on les dessine avec deux points.",
                18.,
                INK,
            ),
        ],
    );
    put(
        56.,
        409.,
        rose.section("02", "Simple, double ou triple ?", true),
    );
    for (x, style, block) in [
        (56., teal, Water),
        (297., rose, Carbon),
        (538., iris, Nitrogen),
    ] {
        put(x, 469., style.build(block, true));
    }
    put(
        56.,
        648.,
        iris.section("03", "Compter autour de l’atome", true),
    );
    let rows = [
        vec![
            "Atome",
            "Électrons de valence",
            "Liaisons usuelles",
            "Doublets non liants",
        ],
        vec!["Hydrogène", "1", "1", "0"],
        vec!["Carbone", "4", "4", "0"],
        vec!["Azote", "5", "3", "1"],
        vec!["Oxygène", "6", "2", "2"],
    ];
    put(56., 711., iris.table(&rows, 4, true));
    put(
        56.,
        944.,
        teal.pair(
            "**À toi !** Dans H₂O, combien de\ndoublets entourent l’oxygène ?",
            "**Quatre** · deux liants et deux\nnon liants, soit huit électrons.",
        ),
    );
    put(
        56.,
        1060.,
        vec![text(
            0.,
            0.,
            WIDTH,
            "**RÉVISION** · Retrouve la dernière colonne et la réponse sans regarder.",
            14.,
            teal.accent,
        )],
    );
    doc
}
