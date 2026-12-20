//! Lecteur de contenu riche : leçons, fiches et messages du forum, avec les formules
//! composées par le moteur de `math` au milieu du texte, comme sur le site.
//!
//! Chaque bloc est mis en page une fois pour une largeur donnée (mots, formules et
//! liens placés ligne par ligne), puis gardé en cache : à l'écran, on ne fait plus que
//! peindre les blocs visibles. Une leçon de plusieurs milliers de mots défile sans
//! rien recalculer.

use crate::math::layout::{self as mlayout, MBox};
use crate::net::Job;
use crate::rich::{RBlock, Rich, Span, Style};
use crate::theme;
use egui::{pos2, vec2, Color32, FontFamily, FontId, Galley, Pos2, Rect, Stroke, Ui};
use std::collections::HashMap;
use std::sync::Arc;
use unicode_segmentation::UnicodeSegmentation;

/// Taille du texte courant.
pub const BODY: f32 = 15.5;
const LINE: f32 = 1.62;
const GAP: f32 = 12.0;

fn font(st: &Style, size: f32) -> FontId {
    if st.code {
        FontId::monospace(size * 0.9)
    } else if st.bold {
        FontId::new(size, FontFamily::Name("Montserrat SemiBold".into()))
    } else {
        FontId::new(size, FontFamily::Name("Montserrat".into()))
    }
}

fn color(st: &Style) -> Color32 {
    if st.link.is_some() {
        theme::ORANGE_DARK
    } else if st.italic {
        theme::INK2
    } else {
        theme::INK
    }
}

// ───────────── Images ─────────────

enum Img {
    Loading(Job<egui::ColorImage>),
    Ready(egui::TextureHandle),
    Failed,
}

/// Images téléchargées en arrière-plan, gardées pour toute la session.
#[derive(Default)]
pub struct Images {
    map: HashMap<String, Img>,
    emoji: HashMap<String, Option<egui::TextureHandle>>,
}

fn is_emoji(g: &str) -> bool {
    g.starts_with(
        |c: char| matches!(c as u32, 0x1F000..=0x1FAFF | 0x2600..=0x27BF | 0x2B50 | 0x2B55),
    ) || g.ends_with('\u{20e3}')
}

impl Images {
    /// Le SVG garde les couches de couleur et la composition des séquences (ex. 👩‍🔬).
    fn paint_emoji(&mut self, p: &egui::Painter, rect: Rect, glyph: &str) {
        if !rect.intersects(p.clip_rect()) {
            return;
        }
        if crate::fonts::system().is_some()
            && glyph.len() <= 128
            && (self.emoji.len() < 512 || self.emoji.contains_key(glyph))
        {
            let texture = self.emoji.entry(glyph.to_owned()).or_insert_with(|| {
                let text = glyph.replace('&', "&amp;").replace('<',"&lt;").replace('>',"&gt;");
                let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128"><text x="64" y="98" text-anchor="middle" font-family="Segoe UI Emoji, Noto Color Emoji, Apple Color Emoji, Noto Emoji" font-size="96">{text}</text></svg>"#);
                crate::art::rasterize_with_fonts(&svg, 80)
                    .filter(|im| im.pixels().iter().any(|c| c.a()>0))
                    .map(|im| p.ctx().load_texture(format!("emoji:{glyph}"), im, egui::TextureOptions::LINEAR))
            });
            if let Some(t) = texture {
                p.image(
                    t.id(),
                    rect,
                    Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
                    Color32::WHITE,
                );
                return;
            }
        }
        p.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            glyph,
            FontId::proportional(rect.height() * 0.8),
            theme::INK,
        );
    }

    /// La texture si elle est prête ; lance le téléchargement sinon. `None` + vrai = échec.
    pub fn get(&mut self, ctx: &egui::Context, url: &str) -> (Option<egui::TextureHandle>, bool) {
        self.get_sized(ctx, url, 1600)
    }

    pub(super) fn get_sized(
        &mut self,
        ctx: &egui::Context,
        url: &str,
        size: u32,
    ) -> (Option<egui::TextureHandle>, bool) {
        let url = crate::workyt::absolute(url);
        if !self.map.contains_key(&url) {
            let u = url.clone();
            self.map.insert(
                url.clone(),
                Img::Loading(Job::spawn(ctx, move || crate::workyt::image(&u, size))),
            );
        }
        let entry = self.map.get_mut(&url).unwrap();
        if let Img::Loading(job) = entry {
            if let Some(r) = job.take() {
                *entry = match r {
                    Ok(img) => Img::Ready(ctx.load_texture(
                        format!("reader:{url}"),
                        img,
                        egui::TextureOptions::LINEAR,
                    )),
                    Err(_) => Img::Failed,
                };
            }
        }
        match entry {
            Img::Ready(t) => (Some(t.clone()), false),
            Img::Failed => (None, true),
            Img::Loading(_) => (None, false),
        }
    }
}

// ───────────── Mise en page ─────────────

#[derive(Clone)]
enum Item {
    Emoji {
        rect: Rect,
        glyph: String,
    },
    Text {
        pos: Pos2,
        galley: Arc<Galley>,
        underline: bool,
    },
    Math {
        origin: Pos2,
        b: Arc<MBox>,
        scale: f32,
        latex: String,
    },
    Fill {
        rect: Rect,
        color: Color32,
        radius: f32,
    },
    Line {
        a: Pos2,
        b: Pos2,
        stroke: Stroke,
    },
}

#[derive(Clone, Default)]
struct Laid {
    h: f32,
    items: Vec<Item>,
    links: Vec<(Rect, String)>,
    /// Bloc image : sa hauteur dépend du téléchargement, calculée à l'affichage.
    image: Option<(String, String)>,
}

/// Mises en page gardées en mémoire (par contenu et par largeur).
#[derive(Default)]
pub struct Cache {
    map: HashMap<(String, u32), Arc<Vec<Laid>>>,
}

enum Tok {
    Emoji {
        glyph: String,
        size: f32,
        space_after: bool,
        link: Option<String>,
    },
    Word {
        text: String,
        st: Style,
        size: f32,
        space_after: bool,
    },
    Math(Arc<MBox>, bool, String),
    Break,
}

/// Place une suite de morceaux sur des lignes de largeur `w`. Renvoie la hauteur.
/// `face` remplace la police du texte (titres) ; `base_color` sa couleur.
#[allow(clippy::too_many_arguments)]
fn flow(
    p: &egui::Painter,
    spans: &[Span],
    size: f32,
    w: f32,
    base_color: Option<Color32>,
    face: Option<&FontId>,
    at: Pos2,
    out: &mut Laid,
) -> f32 {
    let font = |st: &Style, sz: f32| match face {
        Some(f) if st.shift == 0 && !st.code => f.clone(),
        _ => font(st, sz),
    };
    // 1. Découpe en mots et formules.
    let mut toks: Vec<Tok> = Vec::new();
    for sp in spans {
        match sp {
            Span::Text(t, st) => {
                let sz = if st.shift != 0 { size * 0.7 } else { size };
                let mut first = true;
                for word in t.split(' ') {
                    if !first {
                        match toks.last_mut() {
                            Some(
                                Tok::Word { space_after, .. } | Tok::Emoji { space_after, .. },
                            )
                            | Some(Tok::Math(_, space_after, _)) => *space_after = true,
                            _ => {}
                        }
                    }
                    first = false;
                    let mut start = 0;
                    for (i, g) in word.grapheme_indices(true).filter(|(_, g)| is_emoji(g)) {
                        if i > start {
                            toks.push(Tok::Word {
                                text: word[start..i].into(),
                                st: st.clone(),
                                size: sz,
                                space_after: false,
                            });
                        }
                        toks.push(Tok::Emoji {
                            glyph: g.into(),
                            size: sz,
                            space_after: false,
                            link: st.link.clone(),
                        });
                        start = i + g.len();
                    }
                    if start < word.len() {
                        toks.push(Tok::Word {
                            text: word[start..].into(),
                            st: st.clone(),
                            size: sz,
                            space_after: false,
                        });
                    }
                }
            }
            Span::Math(m) => toks.push(Tok::Math(
                Arc::new(mlayout::layout_inline(m, size * 1.08, p)),
                false,
                m.clone(),
            )),
            Span::Break => toks.push(Tok::Break),
        }
    }

    // 2. Mesures : (largeur, au-dessus, en dessous de la ligne de base, largeur d'espace).
    struct M {
        w: f32,
        asc: f32,
        desc: f32,
        space: f32,
        galley: Option<Arc<Galley>>,
        rise: f32,
    }
    let space_w = |sz: f32, st: &Style| {
        p.layout_no_wrap(" ".into(), font(st, sz), Color32::BLACK)
            .size()
            .x
    };
    let measures: Vec<M> = toks
        .iter()
        .map(|t| match t {
            Tok::Word {
                text,
                st,
                size: sz,
                space_after,
            } => {
                let c = base_color.unwrap_or_else(|| color(st));
                let g = p.layout_no_wrap(text.clone(), font(st, *sz), c);
                let base = g
                    .rows
                    .first()
                    .and_then(|r| r.row.glyphs.first().map(|gl| r.pos.y + gl.pos.y))
                    .unwrap_or(sz * 0.8);
                let rise = match st.shift {
                    1 => size * 0.38,
                    -1 => -size * 0.18,
                    _ => 0.0,
                };
                M {
                    w: g.size().x,
                    asc: base + rise,
                    desc: (g.size().y - base - rise).max(0.0),
                    space: if *space_after { space_w(*sz, st) } else { 0.0 },
                    galley: Some(g),
                    rise,
                }
            }
            Tok::Emoji {
                size: sz,
                space_after,
                ..
            } => M {
                w: sz * 1.28,
                asc: *sz,
                desc: sz * 0.28,
                galley: None,
                rise: 0.,
                space: if *space_after {
                    space_w(*sz, &Style::default())
                } else {
                    0.
                },
            },
            Tok::Math(b, sp, _) => {
                let k = (w.max(1.) / b.w.max(1.)).min(1.);
                M {
                    w: b.w * k,
                    asc: b.asc * k,
                    desc: b.desc * k,
                    space: if *sp {
                        space_w(size, &Style::default())
                    } else {
                        0.0
                    },
                    galley: None,
                    rise: 0.0,
                }
            }
            Tok::Break => M {
                w: 0.0,
                asc: 0.0,
                desc: 0.0,
                space: 0.0,
                galley: None,
                rise: 0.0,
            },
        })
        .collect();

    // 3. Coupure en lignes.
    let min_line = size * LINE;
    let mut y = 0.0;
    let mut i = 0;
    let n = toks.len();
    while i < n {
        let mut x = 0.0;
        let start = i;
        while i < n {
            if matches!(toks[i], Tok::Break) {
                i += 1;
                break;
            }
            let m = &measures[i];
            if x + m.w > w && i > start {
                break;
            }
            x += m.w + m.space;
            i += 1;
        }
        let line = start..i;
        let asc = line
            .clone()
            .map(|k| measures[k].asc)
            .fold(size * 0.95, f32::max);
        let desc = line
            .clone()
            .map(|k| measures[k].desc)
            .fold(size * 0.3, f32::max);
        // Interligne régulier ; une grande formule écarte juste ce qu'il faut.
        let natural = asc + desc;
        let lh = natural.max(min_line);
        let baseline = y + (lh - natural) * 0.5 + asc;
        let mut x = 0.0;
        for k in line {
            let m = &measures[k];
            match &toks[k] {
                Tok::Word { st, .. } => {
                    let g = m.galley.clone().unwrap();
                    let gbase = m.asc - m.rise;
                    let pos = at + vec2(x, baseline - gbase - m.rise);
                    if st.code {
                        let r = Rect::from_min_size(pos, g.size()).expand2(vec2(3.0, 0.0));
                        out.items.push(Item::Fill {
                            rect: r,
                            color: theme::PAPER2,
                            radius: 4.0,
                        });
                    }
                    if let Some(url) = &st.link {
                        out.links
                            .push((Rect::from_min_size(pos, g.size()), url.clone()));
                    }
                    out.items.push(Item::Text {
                        pos,
                        galley: g,
                        underline: st.link.is_some(),
                    });
                }
                Tok::Emoji { glyph, link, .. } => {
                    let rect = Rect::from_min_size(at + vec2(x, baseline - m.asc), vec2(m.w, m.w));
                    if let Some(url) = link {
                        out.links.push((rect, url.clone()));
                    }
                    out.items.push(Item::Emoji {
                        rect,
                        glyph: glyph.clone(),
                    });
                }
                Tok::Math(b, _, latex) => {
                    // Formule plus large que la ligne : réduite pour tenir.
                    let scale = (w.max(1.) / b.w.max(1.)).min(1.);
                    out.items.push(Item::Math {
                        origin: at + vec2(x, baseline),
                        b: b.clone(),
                        scale,
                        latex: latex.clone(),
                    });
                }
                Tok::Break => {}
            }
            x += m.w + m.space;
        }
        y += lh;
    }
    y
}

fn heading_font(level: u8) -> (FontId, f32) {
    match level {
        1 => (theme::display_bold(27.0), 27.0),
        2 => (theme::display_bold(22.0), 22.0),
        3 => (theme::display_bold(18.5), 18.5),
        _ => (
            FontId::new(16.0, FontFamily::Name("Montserrat Bold".into())),
            16.0,
        ),
    }
}

fn layout_block(p: &egui::Painter, b: &RBlock, w: f32) -> Laid {
    let mut l = Laid::default();
    let o = Pos2::ZERO;
    l.h = match b {
        RBlock::Heading(level, spans) => {
            let (f, size) = heading_font(*level);
            let c = if *level <= 2 {
                theme::INK
            } else {
                theme::ORANGE_DARK
            };
            flow(p, spans, size, w, Some(c), Some(&f), o, &mut l)
        }
        RBlock::Para(spans) => flow(p, spans, BODY, w, None, None, o, &mut l),
        RBlock::Item { depth, num, spans } => {
            let indent = 6.0 + *depth as f32 * 22.0;
            let marker = match num {
                Some(n) => format!("{n}."),
                None => ["•", "◦", "▪"][(*depth as usize).min(2)].to_string(),
            };
            let g = p.layout_no_wrap(
                marker,
                FontId::new(BODY, FontFamily::Name("Montserrat SemiBold".into())),
                theme::ORANGE,
            );
            let mw = g.size().x;
            let text_x = indent + 22.0f32.max(mw + 8.0);
            let h = flow(
                p,
                spans,
                BODY,
                w - text_x,
                None,
                None,
                o + vec2(text_x, 0.0),
                &mut l,
            );
            // Puce alignée sur la première ligne.
            let first_y = (BODY * LINE - g.size().y) * 0.5;
            l.items.insert(
                0,
                Item::Text {
                    pos: o + vec2(text_x - 8.0 - mw, first_y.max(0.0)),
                    galley: g,
                    underline: false,
                },
            );
            h
        }
        RBlock::Quote(spans) => {
            let h = flow(
                p,
                spans,
                BODY,
                w - 40.0,
                Some(theme::INK2),
                None,
                o + vec2(22.0, 12.0),
                &mut l,
            ) + 24.0;
            l.items.insert(
                0,
                Item::Fill {
                    rect: Rect::from_min_size(o, vec2(w, h)),
                    color: theme::ORANGE_WASH,
                    radius: 10.0,
                },
            );
            l.items.insert(
                1,
                Item::Fill {
                    rect: Rect::from_min_size(o + vec2(0.0, 0.0), vec2(4.0, h)),
                    color: theme::ORANGE_SOFT,
                    radius: 2.0,
                },
            );
            h
        }
        RBlock::Callout(..) => unreachable!("encadré traité par show"),
        RBlock::Math(latex) => {
            let b = Arc::new(mlayout::layout(
                &crate::math::parse_latex(latex),
                21.0,
                p,
                false,
            ));
            let scale = ((w - 20.).max(1.) / b.w.max(1.)).min(1.);
            let x = (w - b.w * scale) * 0.5;
            let pad = 8.0;
            let origin = o + vec2(x, pad + b.asc * scale);
            let h = (b.asc + b.desc) * scale + 2.0 * pad;
            l.items.push(Item::Math {
                origin,
                b,
                scale,
                latex: latex.clone(),
            });
            h
        }
        RBlock::Code(code) => {
            let g = p.layout(code.clone(), FontId::monospace(13.0), theme::INK, w - 28.0);
            let h = g.size().y + 24.0;
            l.items.push(Item::Fill {
                rect: Rect::from_min_size(o, vec2(w, h)),
                color: theme::PAPER2,
                radius: 10.0,
            });
            l.items.push(Item::Text {
                pos: o + vec2(14.0, 12.0),
                galley: g,
                underline: false,
            });
            h
        }
        RBlock::Rule => {
            l.items.push(Item::Line {
                a: o + vec2(w * 0.3, 12.0),
                b: o + vec2(w * 0.7, 12.0),
                stroke: Stroke::new(1.0, theme::BORDER_STRONG),
            });
            24.0
        }
        RBlock::Table(rows) => {
            let cols = rows.iter().map(|r| r.len()).max().unwrap_or(1).max(1);
            let cw = w / cols as f32;
            let mut y = 0.0;
            for (ri, row) in rows.iter().enumerate() {
                let mut cell_items = Laid::default();
                let mut rh: f32 = 0.0;
                for (ci, cell) in row.iter().enumerate() {
                    let ch = flow(
                        p,
                        cell,
                        BODY * 0.92,
                        cw - 20.0,
                        None,
                        None,
                        o + vec2(ci as f32 * cw + 10.0, y + 7.0),
                        &mut cell_items,
                    );
                    rh = rh.max(ch + 14.0);
                }
                let fill = if ri == 0 {
                    theme::PAPER2
                } else if ri % 2 == 0 {
                    theme::HOVER
                } else {
                    theme::SURFACE
                };
                l.items.push(Item::Fill {
                    rect: Rect::from_min_size(o + vec2(0.0, y), vec2(w, rh)),
                    color: fill,
                    radius: 0.0,
                });
                l.items.extend(cell_items.items);
                l.links.extend(cell_items.links);
                l.items.push(Item::Line {
                    a: o + vec2(0.0, y + rh),
                    b: o + vec2(w, y + rh),
                    stroke: Stroke::new(1.0, theme::BORDER),
                });
                y += rh;
            }
            for c in 1..cols {
                let x = c as f32 * cw;
                l.items.push(Item::Line {
                    a: o + vec2(x, 0.0),
                    b: o + vec2(x, y),
                    stroke: Stroke::new(1.0, theme::BORDER),
                });
            }
            l.items.push(Item::Line {
                a: o,
                b: o + vec2(w, 0.0),
                stroke: Stroke::new(1.0, theme::BORDER),
            });
            y
        }
        RBlock::Image { url, alt } => {
            l.image = Some((url.clone(), alt.clone()));
            0.0
        }
    };
    l
}

/// Espace avant un bloc (les titres respirent plus).
fn space_before(b: &RBlock, first: bool) -> f32 {
    if first {
        return 0.0;
    }
    match b {
        RBlock::Heading(1 | 2, _) => 30.0,
        RBlock::Heading(..) => 22.0,
        RBlock::Item { .. } => 4.0,
        _ => GAP,
    }
}

/// Affiche un contenu riche sur toute la largeur disponible. `key` identifie le contenu
/// (son identifiant Workyt) pour garder sa mise en page entre deux images.
pub fn show(ui: &mut Ui, key: &str, doc: &[RBlock], cache: &mut Cache, imgs: &mut Images) {
    show_inner(ui, key, doc, cache, imgs, doc);
}

fn show_inner(
    ui: &mut Ui,
    key: &str,
    doc: &[RBlock],
    cache: &mut Cache,
    imgs: &mut Images,
    root: &[RBlock],
) {
    use crate::rich::Callout::*;
    let mut start = 0;
    for (i, b) in doc.iter().enumerate() {
        let RBlock::Callout(kind, body) = b else {
            continue;
        };
        if i > start {
            show_flat(
                ui,
                &format!("{key}/{start}"),
                &doc[start..i],
                cache,
                imgs,
                root,
            );
        }
        if i > 0 {
            ui.add_space(12.);
        }
        let (wash, accent, ink) = match kind {
            Definition => (0xfff3e6, 0xff6a1a, 0xac400c),
            Property => (0xeaf2ff, 0x2563eb, 0x1d4ed8),
            Theorem => (0xe9fbf2, 0x0f9d63, 0x076a46),
            Note => (0xf3f1ec, 0x6b5844, 0x604f3c),
            Warning => (0xfdecec, 0xd93636, 0xb52222),
            Example => (0xf3eeff, 0x7c3aed, 0x6529cc),
            Tip => (0xf3e8ff, 0x914bc5, 0x7835aa),
        };
        let rgb = |v| crate::model::Rgba::hex(v).to_egui();
        let r = egui::Frame::new()
            .fill(rgb(wash))
            .corner_radius(12)
            .inner_margin(egui::Margin::symmetric(20, 14))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    egui::RichText::new(kind.label().to_uppercase())
                        .font(theme::semibold(13.))
                        .color(rgb(ink)),
                );
                ui.add_space(5.);
                show_inner(ui, &format!("{key}/box{i}"), body, cache, imgs, root);
            })
            .response
            .rect;
        ui.painter().rect_filled(
            Rect::from_min_size(r.min + vec2(0., 4.), vec2(4., r.height() - 8.)),
            2.,
            rgb(accent),
        );
        start = i + 1;
    }
    if start < doc.len() {
        if start > 0 {
            ui.add_space(14.);
        }
        show_flat(
            ui,
            &format!("{key}/{start}"),
            &doc[start..],
            cache,
            imgs,
            root,
        );
    }
}

fn show_flat(
    ui: &mut Ui,
    key: &str,
    doc: &[RBlock],
    cache: &mut Cache,
    imgs: &mut Images,
    root: &[RBlock],
) {
    let w = ui.available_width().floor();
    // Sonde : si les polices changent (premier affichage, polices du système), la mesure
    // d'un mot témoin change aussi, et la mise en page est refaite.
    let probe = ui
        .painter()
        .layout_no_wrap(
            "Workyt ∑ fx".into(),
            font(&Style::default(), BODY),
            Color32::BLACK,
        )
        .size()
        .x;
    let ck = (format!("{key}#{}", probe.to_bits()), w.to_bits());
    let laid = match cache.map.get(&ck) {
        Some(l) => l.clone(),
        None => {
            if cache.map.len() > 48 {
                cache.map.clear();
            }
            let p = ui.painter();
            let l = Arc::new(
                doc.iter()
                    .map(|b| layout_block(p, b, w))
                    .collect::<Vec<_>>(),
            );
            cache.map.insert(ck, l.clone());
            l
        }
    };

    // Hauteurs (images comprises), puis une seule zone allouée pour tout le contenu.
    let ctx = ui.ctx().clone();
    let mut heights = Vec::with_capacity(laid.len());
    let mut textures = Vec::with_capacity(laid.len());
    let mut total = 0.0;
    for (i, (b, l)) in doc.iter().zip(laid.iter()).enumerate() {
        total += space_before(b, i == 0);
        let (h, tex) = match &l.image {
            Some((url, _)) => {
                let (tex, failed) = imgs.get(&ctx, url);
                match (&tex, failed) {
                    (Some(t), _) => {
                        let [tw, th] = t.size();
                        let dw = (tw as f32).min(w);
                        (dw * th as f32 / tw.max(1) as f32, tex)
                    }
                    (None, true) => (40.0, None),
                    (None, false) => (180.0, None),
                }
            }
            None => (l.h, None),
        };
        heights.push(h);
        textures.push(tex);
        total += h;
    }
    let links = laid.iter().any(|l| !l.links.is_empty());
    let (rect, resp) = ui.allocate_exact_size(
        vec2(w, total),
        if links {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    let p = ui.painter().clone();
    let clip = ui.clip_rect();
    let hover = resp.hover_pos();
    let mut y = rect.top();
    for (i, (b, l)) in doc.iter().zip(laid.iter()).enumerate() {
        y += space_before(b, i == 0);
        let h = heights[i];
        let block = Rect::from_min_size(pos2(rect.left(), y), vec2(w, h));
        if block.intersects(clip) {
            let off = block.min.to_vec2();
            if let Some((_, alt)) = &l.image {
                match &textures[i] {
                    Some(t) => {
                        let [tw, _] = t.size();
                        let dw = (tw as f32).min(w);
                        let r =
                            Rect::from_min_size(pos2(rect.left() + (w - dw) * 0.5, y), vec2(dw, h));
                        egui::Image::new(t).corner_radius(10).paint_at(ui, r);
                    }
                    None => {
                        p.rect_filled(block, 10.0, theme::HOVER);
                        let label = if h < 50.0 {
                            format!(
                                "Image indisponible{}",
                                if alt.is_empty() {
                                    String::new()
                                } else {
                                    format!(" : {alt}")
                                }
                            )
                        } else {
                            "Chargement de l'image…".into()
                        };
                        p.text(
                            block.center(),
                            egui::Align2::CENTER_CENTER,
                            label,
                            theme::body(12.0),
                            theme::MUTED,
                        );
                    }
                }
            }
            for (index, it) in l.items.iter().enumerate() {
                match it {
                    Item::Text {
                        pos,
                        galley,
                        underline,
                    } => {
                        let at = *pos + off;
                        if *underline {
                            let r = Rect::from_min_size(at, galley.size());
                            p.hline(
                                r.x_range(),
                                r.bottom() - 2.0,
                                Stroke::new(1.0, theme::ORANGE_SOFT),
                            );
                        }
                        // Galley refait à partir de sa recette : celui du cache peut pointer vers
                        // un atlas de polices périmé (polices du système chargées après coup).
                        let fresh = p.layout_job((*galley.job).clone());
                        p.galley(at, fresh, theme::INK);
                    }
                    Item::Emoji { rect, glyph } => imgs.paint_emoji(&p, rect.translate(off), glyph),
                    Item::Math {
                        origin,
                        b,
                        scale,
                        latex,
                    } => {
                        let base = *origin + off;
                        let bounds = Rect::from_min_size(
                            base - vec2(0.0, b.asc * scale),
                            vec2(b.w * scale, (b.asc + b.desc) * scale),
                        );
                        if bounds.intersects(clip) {
                            let hit = ui.interact(
                                bounds.expand(1.0),
                                resp.id.with(("formula", i, index)),
                                egui::Sense::click(),
                            );
                            if hit.hovered() {
                                p.rect_filled(
                                    bounds.expand(2.0),
                                    4,
                                    theme::ORANGE.linear_multiply(0.12),
                                );
                                p.hline(
                                    bounds.x_range(),
                                    bounds.bottom() + 1.0,
                                    Stroke::new(1.0, theme::ORANGE),
                                );
                            }
                            if hit.secondary_clicked() {
                                super::graph::open(ui.ctx(), latex, root);
                            }
                            hit.on_hover_text(
                                "Clic droit pour explorer la formule et son graphique",
                            );
                            mlayout::paint(&p, b, base, *scale, theme::INK);
                        }
                    }
                    Item::Fill {
                        rect,
                        color,
                        radius,
                    } => {
                        p.rect_filled(rect.translate(off), *radius, *color);
                    }
                    Item::Line { a, b, stroke } => {
                        p.line_segment([*a + off, *b + off], *stroke);
                    }
                }
            }
            // Liens : main au survol, ouverture dans le navigateur.
            for (r, url) in &l.links {
                let r = r.translate(off);
                if hover.is_some_and(|h| r.contains(h)) {
                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                    if resp.clicked() {
                        ctx.open_url(egui::OpenUrl::new_tab(crate::workyt::absolute(url)));
                    }
                }
            }
        }
        y += h;
    }
}

/// Texte brut d'un contenu (pour copier ou envoyer à l'IA).
pub fn plain(doc: &Rich) -> String {
    let mut s = String::new();
    for b in doc {
        match b {
            RBlock::Callout(kind, body) => {
                s.push_str(&format!("{}\n{}\n", kind.label(), plain(body)))
            }
            RBlock::Heading(_, sp) => s.push_str(&format!(
                "\n{}\n",
                crate::rich::spans_text(sp).replace("**", "")
            )),
            RBlock::Para(sp) | RBlock::Quote(sp) => s.push_str(&format!(
                "{}\n",
                crate::rich::spans_text(sp).replace("**", "")
            )),
            RBlock::Item { depth, num, spans } => {
                let pad = "  ".repeat(*depth as usize);
                let m = num.map(|n| format!("{n}.")).unwrap_or_else(|| "-".into());
                s.push_str(&format!(
                    "{pad}{m} {}\n",
                    crate::rich::spans_text(spans).replace("**", "")
                ));
            }
            RBlock::Math(m) => s.push_str(&format!("$${m}$$\n")),
            RBlock::Code(c) => s.push_str(&format!("{c}\n")),
            RBlock::Table(rows) => {
                for r in rows {
                    s.push_str(&format!(
                        "{}\n",
                        r.iter()
                            .map(|c| crate::rich::spans_text(c).replace("**", ""))
                            .collect::<Vec<_>>()
                            .join(" | ")
                    ));
                }
            }
            RBlock::Image { .. } | RBlock::Rule => {}
        }
    }
    s.trim().to_string()
}

#[test]
fn secondary_click_targets_only_the_chosen_course_formula() {
    use egui::{Event, PointerButton};
    let ctx = egui::Context::default();
    crate::fonts::FontBook::install(&ctx);
    theme::apply(&ctx);
    for block in [
        RBlock::Para(vec![Span::Math("x+1".into()), Span::Math("x^2".into())]),
        RBlock::Table(vec![vec![
            vec![Span::Math("x+1".into())],
            vec![Span::Math("x^2".into())],
        ]]),
        RBlock::Math("x^2".into()),
    ] {
        let mut cache = Cache::default();
        let mut imgs = Images::default();
        let mut frame = |events| {
            let mut pos = None;
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(960., 640.))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let start = ui.cursor().min;
                    show(
                        ui,
                        "lesson",
                        std::slice::from_ref(&block),
                        &mut cache,
                        &mut imgs,
                    );
                    for item in &cache.map.values().next().unwrap()[0].items {
                        if let Item::Math {
                            origin,
                            b,
                            scale,
                            latex,
                        } = item
                        {
                            if latex == "x^2" {
                                pos = Some(
                                    *origin
                                        + start.to_vec2()
                                        + vec2(
                                            b.w * 0.5 * scale,
                                            space_before(&block, true)
                                                + (b.desc - b.asc) * 0.5 * scale,
                                        ),
                                );
                            }
                        }
                    }
                },
            );
            output.textures_delta.clear();
            pos.unwrap()
        };
        frame(vec![]);
        let pos = frame(vec![]);
        let mouse = |pressed| Event::PointerButton {
            pos,
            pressed,
            button: PointerButton::Secondary,
            modifiers: egui::Modifiers::NONE,
        };
        frame(vec![Event::PointerMoved(pos), mouse(true)]);
        frame(vec![mouse(false)]);
        assert_eq!(super::graph::take_test_source(&ctx).as_deref(), Some("x^2"));
    }
}
