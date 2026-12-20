//! Élément « Code » : un programme Python scolaire posé dans la fiche, coloré, exécutable,
//! avec son résultat (sortie, erreur, dessin de la tortue).
//!
//! - dessin : une carte blanche en SVG (même rendu à l'écran et à l'export) ;
//! - édition : double-clic, le code se tape directement dans l'élément (Tab, auto-indentation
//!   après « : », Ctrl+Entrée pour exécuter, Échap pour sortir) ;
//! - exécution : `code::run` tourne sur un fil, l'interface ne se fige jamais ;
//! - panneau « Code » : exemples, entrées pour `input()`.

use super::widgets;
use crate::code::{self, Tok};
use crate::editor::Editor;
use crate::frise::{couper, R};
use crate::model::*;
use crate::theme;
use egui::{pos2, vec2, Id, Key, Modifiers, RichText, Stroke, Ui};
use egui_phosphor::regular as ph;
use std::fmt::Write as _;
use std::hash::{Hash, Hasher};
use std::sync::{mpsc, LazyLock, Mutex};

// ---------------------------------------------------------------------------------------------
// Mise en page (px de page)
// ---------------------------------------------------------------------------------------------

/// Largeur d’insertion et de composition, indépendante du zoom de la page.
const LARGEUR_CODE: f32 = 560.0;
const PAD: f32 = 14.0;
const HEADER: f32 = 34.0;
pub const CODE_S: f32 = 13.0;
pub const CODE_LH: f32 = 19.0;
const GUTTER: f32 = 34.0;
const CODE_PY: f32 = 10.0;
const OUT_S: f32 = 12.0;
const OUT_LH: f32 = 17.0;
/// Chasse de Hack (avance d'un caractère / taille).
const MONO_W: f32 = 0.602;
const MAX_OUT_LINES: usize = 60;
const MAX_TORTUE: usize = 20_000;
const MONO: &str = "Hack, Consolas, 'Courier New', monospace";

/// Les zones sont en coordonnées de composition, avant la mise à l’échelle du bloc.
pub struct Geo {
    pub echelle: f32,
    pub h: f32,
    /// Bouton « Exécuter ».
    pub run: R,
    /// Fond de la zone du code.
    pub code: R,
    /// Coin haut-gauche du texte du code (première ligne).
    pub text: [f32; 2],
    pub lignes_code: usize,
    pub sortie: Option<(R, Vec<String>)>,
    pub erreur: Option<(R, Vec<String>)>,
    pub tortue: Option<R>,
}

fn nb_lignes(src: &str, editing: bool) -> usize {
    let s = if editing {
        src
    } else {
        src.trim_end_matches('\n')
    };
    s.split('\n').count().max(1)
}

/// Coupe la sortie en lignes de `cols` caractères au plus (police à chasse fixe).
fn lignes_sortie(s: &str, cols: usize) -> Vec<String> {
    let cols = cols.max(8);
    let mut out = Vec::new();
    let s = s.strip_suffix('\n').unwrap_or(s);
    for l in s.split('\n') {
        let chars: Vec<char> = l.chars().collect();
        if chars.is_empty() {
            out.push(String::new());
        }
        for c in chars.chunks(cols) {
            out.push(c.iter().collect());
        }
    }
    if out.len() > MAX_OUT_LINES {
        let reste = out.len() - (MAX_OUT_LINES - 1);
        out.truncate(MAX_OUT_LINES - 1);
        out.push(format!("… ({reste} lignes de plus)"));
    }
    out
}

/// Composer à largeur constante pour éviter de recouper la sortie pendant un glissement.
/// Une ligne très longue ne doit pas réduire indéfiniment tout le programme.
fn largeur_composition(p: &CodeProps, w: f32) -> f32 {
    let colonnes = p
        .source
        .lines()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(0);
    let besoin = 2.0 * PAD + GUTTER + 10.0 + colonnes as f32 * CODE_S * MONO_W;
    besoin.clamp(LARGEUR_CODE, w.max(1024.0))
}

pub fn geo(p: &CodeProps, largeur: f32, editing: bool) -> Geo {
    let w = largeur_composition(p, largeur);
    let echelle = largeur.max(0.01) / w;
    let inner = w - 2.0 * PAD;
    let run = R {
        x: w - PAD - 104.0,
        y: PAD,
        w: 104.0,
        h: 26.0,
    };
    let lignes_code = nb_lignes(&p.source, editing);
    let code = R {
        x: PAD,
        y: PAD + HEADER,
        w: inner,
        h: 2.0 * CODE_PY + lignes_code as f32 * CODE_LH,
    };
    let text = [PAD + GUTTER, code.y + CODE_PY];
    let mut y = code.y + code.h;
    let mut erreur = None;
    if let Some(e) = p.erreur.as_ref().filter(|_| p.afficher_sortie) {
        let l = couper(&e.message, 12.0, false, inner - 54.0, 8);
        let h = 20.0 + l.len() as f32 * 16.5;
        y += 10.0;
        erreur = Some((
            R {
                x: PAD,
                y,
                w: inner,
                h,
            },
            l,
        ));
        y += h;
    }
    let mut sortie = None;
    if p.afficher_sortie && !p.sortie.is_empty() {
        let cols = ((inner - 28.0) / (OUT_S * MONO_W)).floor() as usize;
        let l = lignes_sortie(&p.sortie, cols);
        y += 12.0;
        let h = 26.0 + 12.0 + l.len() as f32 * OUT_LH;
        sortie = Some((
            R {
                x: PAD,
                y,
                w: inner,
                h,
            },
            l,
        ));
        y += h;
    }
    let mut tortue = None;
    if p.afficher_sortie && !p.tortue.is_empty() {
        let (x0, y0, x1, y1) = bornes_tortue(&p.tortue);
        let aspect = ((x1 - x0) / (y1 - y0).max(1.0)).clamp(0.6, 2.2);
        let tw = inner.min(340.0).min(260.0 * aspect);
        let th = tw / aspect;
        y += 12.0;
        tortue = Some(R {
            x: (w - tw) / 2.0,
            y,
            w: tw,
            h: th,
        });
        y += th;
    }
    Geo {
        echelle,
        h: y + PAD,
        run,
        code,
        text,
        lignes_code,
        sortie,
        erreur,
        tortue,
    }
}

/// Hauteur naturelle de l'élément.
pub fn hauteur(p: &CodeProps, w: f32, editing: bool) -> f32 {
    let g = geo(p, w, editing);
    g.h * g.echelle
}

fn bornes_tortue(t: &[TraitTortue]) -> (f32, f32, f32, f32) {
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for s in t {
        for q in [s.de, s.a] {
            if q[0].is_finite() && q[1].is_finite() {
                x0 = x0.min(q[0]);
                y0 = y0.min(q[1]);
                x1 = x1.max(q[0]);
                y1 = y1.max(q[1]);
            }
        }
    }
    if x0 > x1 {
        return (-100.0, -100.0, 100.0, 100.0);
    }
    let m = ((x1 - x0).max(y1 - y0) * 0.06).max(4.0);
    (x0 - m, y0 - m, x1 + m, y1 + m)
}

// ---------------------------------------------------------------------------------------------
// Dessin SVG
// ---------------------------------------------------------------------------------------------

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Couleur et style d'un jeton (palette douce, Workyt).
pub fn tok_style(t: Tok) -> (u32, bool, bool) {
    // (couleur, gras, italique)
    match t {
        Tok::Keyword => (0xC24A0A, true, false),
        Tok::String => (0x2E7D32, false, false),
        Tok::Number => (0x8E4EC6, false, false),
        Tok::Comment => (0x8C8883, false, true),
        Tok::Builtin => (0x2F6FB5, false, false),
        Tok::Function => (0x1A1512, true, false),
        Tok::Operator => (0x635E5A, false, false),
        Tok::Ident => (0x1A1512, false, false),
    }
}

/// Les lignes du code, chacune en morceaux (texte, jeton) ; les espaces restent en clair.
pub fn morceaux(src: &str) -> Vec<Vec<(String, Option<Tok>)>> {
    let toks = code::highlight(src);
    let mut lignes: Vec<Vec<(String, Option<Tok>)>> = vec![Vec::new()];
    let push = |lignes: &mut Vec<Vec<(String, Option<Tok>)>>, txt: &str, t: Option<Tok>| {
        for (k, part) in txt.split('\n').enumerate() {
            if k > 0 {
                lignes.push(Vec::new());
            }
            if !part.is_empty() {
                lignes.last_mut().unwrap().push((part.to_string(), t));
            }
        }
    };
    let mut pos = 0;
    for (r, t) in toks {
        if r.start < pos
            || r.end > src.len()
            || !src.is_char_boundary(r.start)
            || !src.is_char_boundary(r.end)
        {
            continue;
        }
        if r.start > pos {
            push(&mut lignes, &src[pos..r.start], None);
        }
        push(&mut lignes, &src[r.clone()], Some(t));
        pos = r.end;
    }
    if pos < src.len() {
        push(&mut lignes, &src[pos..], None);
    }
    lignes
}

/// Le programme en SVG autonome `w` × `h`.
pub fn svg(p: &CodeProps, w: f32, h: f32, opts: Opts) -> String {
    let mut s = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w:.1}" height="{h:.1}" viewBox="0 0 {w:.1} {h:.1}">"#
    );
    body(&mut s, p, w, h, 0, opts);
    s.push_str("</svg>");
    s
}

#[derive(Clone, Copy, Default)]
pub struct Opts {
    /// Dessiner l'en-tête interactif (bouton Exécuter) : à l'écran seulement.
    pub boutons: bool,
    pub en_cours: bool,
    /// Le texte est saisi dans un champ par-dessus : on ne dessine que le fond.
    pub edition: bool,
}

pub fn body(s: &mut String, p: &CodeProps, w: f32, h: f32, uid: u64, o: Opts) {
    let g = geo(p, w, o.edition);
    let clip = format!("code-{uid}");
    let _ = write!(s, r#"<g transform="scale({})">"#, g.echelle);
    let _ = write!(
        s,
        r##"<rect x="0.5" y="0.5" width="{:.1}" height="{:.1}" rx="18" fill="#FFFFFF" stroke="#1A1512" stroke-opacity="0.09"/>"##,
        w / g.echelle - 1.0,
        h / g.echelle - 1.0
    );
    // En-tête : pastille « Python », bouton Exécuter.
    let _ = write!(
        s,
        r##"<rect x="{PAD}" y="{:.1}" width="76" height="24" rx="12" fill="#FFF0E4"/>"##,
        PAD + 1.0
    );
    let _ = write!(
        s,
        r##"<circle cx="{:.1}" cy="{:.1}" r="3.5" fill="#FF6A1A"/>"##,
        PAD + 13.0,
        PAD + 13.0
    );
    let _ = write!(
        s,
        r##"<text x="{:.1}" y="{:.1}" font-family="Montserrat" font-size="11.5" font-weight="700" fill="#C24A0A">Python</text>"##,
        PAD + 22.0,
        PAD + 17.2
    );
    if o.boutons {
        let r = g.run;
        let (fond, encre, label) = if o.en_cours {
            ("#FFD7A8", "#C24A0A", "En cours…")
        } else {
            ("#FF6A1A", "#FFFFFF", "Exécuter")
        };
        let _ = write!(
            s,
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="13" fill="{fond}"/>"#,
            r.x, r.y, r.w, r.h
        );
        let (cx, cy) = (r.x + 18.0, r.y + r.h / 2.0);
        if o.en_cours {
            let _ = write!(
                s,
                r#"<circle cx="{cx:.1}" cy="{cy:.1}" r="5" fill="none" stroke="{encre}" stroke-width="2" stroke-dasharray="20 12"/>"#
            );
        } else {
            let _ = write!(
                s,
                r#"<path d="M{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}Z" fill="{encre}" stroke="{encre}" stroke-width="1.5" stroke-linejoin="round"/>"#,
                cx - 3.5,
                cy - 5.0,
                cx + 5.0,
                cy,
                cx - 3.5,
                cy + 5.0
            );
        }
        let _ = write!(
            s,
            r#"<text x="{:.1}" y="{:.1}" font-family="Montserrat" font-size="12" font-weight="700" fill="{encre}">{label}</text>"#,
            r.x + 30.0,
            cy + 4.3
        );
    }
    // Zone du code.
    let c = g.code;
    let _ = write!(
        s,
        r##"<defs><clipPath id="{clip}"><rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="12"/></clipPath></defs>"##,
        c.x, c.y, c.w, c.h
    );
    let _ = write!(
        s,
        r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="12" fill="#FBF8F3"/>"##,
        c.x, c.y, c.w, c.h
    );
    let _ = write!(s, r#"<g clip-path="url(#{clip})">"#);
    if let Some(e) = p
        .erreur
        .as_ref()
        .filter(|e| e.ligne > 0 && e.ligne <= g.lignes_code)
    {
        let y = g.text[1] + (e.ligne - 1) as f32 * CODE_LH;
        let _ = write!(
            s,
            r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{CODE_LH}" fill="#FDE3E3"/>"##,
            c.x, y, c.w
        );
        let _ = write!(
            s,
            r##"<rect x="{:.1}" y="{:.1}" width="3" height="{CODE_LH}" fill="#E5484D"/>"##,
            c.x, y
        );
    }
    // Numéros de ligne.
    for i in 0..g.lignes_code {
        let y = g.text[1] + i as f32 * CODE_LH + CODE_LH * 0.72;
        let _ = write!(
            s,
            r##"<text x="{:.1}" y="{y:.1}" font-family="{MONO}" font-size="11" fill="#B5B0AA" text-anchor="end">{}</text>"##,
            c.x + GUTTER - 12.0,
            i + 1
        );
    }
    if !o.edition {
        for (i, ligne) in morceaux(&p.source).iter().enumerate().take(g.lignes_code) {
            if ligne.is_empty() {
                continue;
            }
            let y = g.text[1] + i as f32 * CODE_LH + CODE_LH * 0.72;
            let _ = write!(
                s,
                r##"<text x="{:.1}" y="{y:.1}" font-family="{MONO}" font-size="{CODE_S}" fill="#1A1512" xml:space="preserve">"##,
                g.text[0]
            );
            for (txt, t) in ligne {
                match t {
                    Some(t) => {
                        let (col, gras, ital) = tok_style(*t);
                        let _ = write!(
                            s,
                            r##"<tspan fill="#{col:06X}"{}{}>{}</tspan>"##,
                            if gras { r#" font-weight="700""# } else { "" },
                            if ital { r#" font-style="italic""# } else { "" },
                            esc(txt)
                        );
                    }
                    None => s.push_str(&esc(txt)),
                }
            }
            s.push_str("</text>");
        }
    }
    s.push_str("</g>");
    // Erreur.
    if let Some((r, lignes)) = &g.erreur {
        let _ = write!(
            s,
            r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="12" fill="#FDECEC" stroke="#E5484D" stroke-opacity="0.3"/>"##,
            r.x, r.y, r.w, r.h
        );
        let (cx, cy) = (r.x + 20.0, r.y + 19.0);
        let _ = write!(
            s,
            r##"<circle cx="{cx:.1}" cy="{cy:.1}" r="8" fill="#E5484D"/>"##
        );
        let _ = write!(
            s,
            r##"<text x="{cx:.1}" y="{:.1}" font-family="Montserrat" font-size="11" font-weight="800" fill="#FFFFFF" text-anchor="middle">!</text>"##,
            cy + 4.0
        );
        for (i, l) in lignes.iter().enumerate() {
            let _ = write!(
                s,
                r##"<text x="{:.1}" y="{:.1}" font-family="Montserrat" font-size="12" font-weight="{}" fill="#B42318">{}</text>"##,
                r.x + 38.0,
                r.y + 23.0 + i as f32 * 16.5,
                if i == 0 { 600 } else { 500 },
                esc(l)
            );
        }
    }
    // Sortie.
    if let Some((r, lignes)) = &g.sortie {
        let _ = write!(
            s,
            r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="12" fill="#FBF3E8"/>"##,
            r.x, r.y, r.w, r.h
        );
        let _ = write!(
            s,
            r##"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#1A1512" stroke-opacity="0.35"/>"##,
            r.x + 14.0,
            r.y + 17.0,
            r.x + 30.0,
            r.y + 17.0
        );
        let _ = write!(
            s,
            r##"<text x="{:.1}" y="{:.1}" font-family="{MONO}" font-size="9.5" letter-spacing="1.2" fill="#1A1512" fill-opacity="0.6">RÉSULTAT</text>"##,
            r.x + 37.0,
            r.y + 20.5
        );
        for (i, l) in lignes.iter().enumerate() {
            if l.is_empty() {
                continue;
            }
            let _ = write!(
                s,
                r##"<text x="{:.1}" y="{:.1}" font-family="{MONO}" font-size="{OUT_S}" fill="#1A1512" xml:space="preserve">{}</text>"##,
                r.x + 14.0,
                r.y + 26.0 + 6.0 + i as f32 * OUT_LH + OUT_LH * 0.72,
                esc(l)
            );
        }
    }
    // Tortue.
    if let Some(r) = g.tortue {
        let _ = write!(
            s,
            r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="12" fill="#FFFFFF" stroke="#1A1512" stroke-opacity="0.09"/>"##,
            r.x, r.y, r.w, r.h
        );
        tortue_svg(s, &p.tortue, r);
    }
    s.push_str("</g>");
}

fn tortue_svg(s: &mut String, t: &[TraitTortue], r: R) {
    let (x0, y0, x1, y1) = bornes_tortue(t);
    let k = (r.w / (x1 - x0)).min(r.h / (y1 - y0));
    let ox = r.x + (r.w - (x1 - x0) * k) / 2.0;
    let oy = r.y + (r.h - (y1 - y0) * k) / 2.0;
    let px = |q: [f32; 2]| ((q[0] - x0) * k + ox, (y1 - q[1]) * k + oy);
    s.push_str(r#"<g fill="none" stroke-linecap="round" stroke-linejoin="round">"#);
    let mut i = 0;
    while i < t.len() {
        let a = t[i];
        let mut pts = vec![a.de, a.a];
        let mut j = i + 1;
        while j < t.len()
            && t[j].couleur == a.couleur
            && t[j].epaisseur == a.epaisseur
            && t[j].de == *pts.last().unwrap()
        {
            pts.push(t[j].a);
            j += 1;
        }
        let lw = (a.epaisseur * k.clamp(0.5, 1.5)).max(0.75);
        s.push_str("<polyline points=\"");
        for (n, q) in pts.iter().enumerate() {
            let (x, y) = px(*q);
            if n > 0 {
                s.push(' ');
            }
            let _ = write!(
                s,
                "{:.2},{:.2}",
                if x.is_finite() { x } else { 0.0 },
                if y.is_finite() { y } else { 0.0 }
            );
        }
        let _ = write!(
            s,
            "\" stroke=\"#{:06X}\" stroke-width=\"{lw:.2}\"/>",
            a.couleur & 0xFF_FFFF
        );
        i = j;
    }
    s.push_str("</g>");
}

/// Empreinte du dessin (cache des textures).
pub fn key(p: &CodeProps, w: f32, o: Opts) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    if o.edition {
        // Ne recalculer le fond de saisie que si sa géométrie change.
        (
            nb_lignes(&p.source, true),
            largeur_composition(p, w).to_bits(),
        )
            .hash(&mut h);
    } else {
        p.source.hash(&mut h);
    }
    p.sortie.hash(&mut h);
    p.erreur
        .as_ref()
        .map(|e| (e.ligne, &e.message))
        .hash(&mut h);
    p.tortue.len().hash(&mut h);
    for t in p.tortue.iter().take(64) {
        (t.a[0].to_bits(), t.a[1].to_bits(), t.couleur).hash(&mut h);
    }
    (
        p.afficher_sortie,
        w.to_bits(),
        o.boutons,
        o.en_cours,
        o.edition,
    )
        .hash(&mut h);
    h.finish()
}

// ---------------------------------------------------------------------------------------------
// Exécution sur un fil
// ---------------------------------------------------------------------------------------------

struct Job {
    id: u64,
    rx: mpsc::Receiver<code::RunResult>,
}

static JOBS: LazyLock<Mutex<Vec<Job>>> = LazyLock::new(Default::default);

/// Ce programme tourne-t-il en ce moment ?
pub fn running(id: u64) -> bool {
    JOBS.lock()
        .map(|j| j.iter().any(|x| x.id == id))
        .unwrap_or(false)
}

/// Lance l'exécution du programme de l'élément `id` (sans effet s'il tourne déjà).
pub fn start(ctx: &egui::Context, ed: &Editor, id: u64) {
    let Some(Element {
        kind: Kind::Code(p),
        ..
    }) = ed.doc.get(id)
    else {
        return;
    };
    if running(id) {
        return;
    }
    let (src, inputs) = (p.source.clone(), p.entrees.clone());
    let (tx, rx) = mpsc::channel();
    let ctx2 = ctx.clone();
    std::thread::Builder::new()
        .name("workyt-code-job".into())
        .spawn(move || {
            let r = code::run(&src, &inputs);
            let _ = tx.send(r);
            ctx2.request_repaint();
        })
        .ok();
    if let Ok(mut j) = JOBS.lock() {
        j.push(Job { id, rx });
    }
    ctx.request_repaint();
}

/// Range les résultats arrivés dans les éléments (sans historique : c'est un calcul).
pub fn poll(ed: &mut Editor, now: f64) {
    let mut done: Vec<(u64, code::RunResult)> = Vec::new();
    if let Ok(mut jobs) = JOBS.lock() {
        jobs.retain(|j| match j.rx.try_recv() {
            Ok(r) => {
                done.push((j.id, r));
                false
            }
            Err(mpsc::TryRecvError::Empty) => true,
            Err(mpsc::TryRecvError::Disconnected) => false,
        });
    }
    for (id, r) in done {
        if let Some(Element {
            kind: Kind::Code(p),
            ..
        }) = ed.doc.get_mut(id)
        {
            appliquer(p, r);
            ed.touched(now);
        }
    }
}

/// Recopie un résultat d'exécution dans le modèle.
pub fn appliquer(p: &mut CodeProps, r: code::RunResult) {
    p.sortie = r.output;
    p.erreur = r.error.map(|e| CodeErreur {
        ligne: e.line,
        message: e.message,
    });
    p.tortue = r
        .turtle
        .iter()
        .take(MAX_TORTUE)
        .map(|t| TraitTortue {
            de: t.from,
            a: t.to,
            couleur: t.color,
            epaisseur: t.width,
        })
        .collect();
    p.afficher_sortie = true;
}

// ---------------------------------------------------------------------------------------------
// Éléments et exemples
// ---------------------------------------------------------------------------------------------

pub fn new_element(src: &str) -> Element {
    let p = CodeProps::new(src);
    let w = LARGEUR_CODE;
    let h = hauteur(&p, w, false);
    Element::new(0.0, 0.0, w, h, Kind::Code(p))
}

/// Programme d'exemple déjà exécuté (démo et captures) : par numéro ou par début de titre.
pub fn demo(which: &str) -> Element {
    let ex = code::exemples();
    let src = match which {
        "erreur" => "# Calcul de la moyenne\nnotes = [12, 15, 9]\ntotal = 0\nfor n in notes:\n    total = total + n\nprint(\"Moyenne :\", total / len(note))\n".to_string(),
        "tortue" => ex.iter().find(|e| e.0.contains("spirale")).map(|e| e.1).unwrap_or(ex[0].1).to_string(),
        w => w
            .parse::<usize>()
            .ok()
            .and_then(|i| ex.get(i))
            .or_else(|| ex.iter().find(|e| crate::carte::fold(e.0).contains(&crate::carte::fold(w))))
            .map(|e| e.1)
            .unwrap_or(ex[1].1)
            .to_string(),
    };
    let mut e = new_element(&src);
    if let Kind::Code(p) = &mut e.kind {
        appliquer(p, code::run(&p.source.clone(), &[]));
        e.h = hauteur(p, e.w, false);
    }
    e
}

// ---------------------------------------------------------------------------------------------
// Souris et clavier
// ---------------------------------------------------------------------------------------------

/// Clic sur « Exécuter » ou double-clic dans le code. Rend `true` si l'événement est pris.
pub fn pointer(
    ed: &mut Editor,
    ui: &Ui,
    pos: egui::Pos2,
    ok: bool,
    pressed: bool,
    double: bool,
    now: f64,
) -> bool {
    poll(ed, now);
    // Clic hors du code en cours d'édition : on referme.
    if pressed && ok {
        if let Some(id) = ed.code_editing {
            let inside = ed.doc.locate(id).is_some_and(|(pi, _)| {
                let v = ed.page_view(pi);
                ed.doc
                    .get(id)
                    .is_some_and(|e| v.rect(e.rect()).contains(pos))
            });
            if !inside {
                finish(ed, now);
                ui.ctx().memory_mut(|m| m.stop_text_input());
            } else {
                return true;
            }
        }
    }
    if !ok {
        return false;
    }
    // L'élément de code le plus haut sous la souris.
    let mut hit = None;
    for (pi, page) in ed.doc.pages.iter().enumerate() {
        let v = ed.page_view(pi);
        for e in page.elements.iter().rev() {
            if let Kind::Code(p) = &e.kind {
                if e.rotation == 0.0 && v.rect(e.rect()).contains(pos) {
                    let local = v.to_page(pos) - e.rect().min;
                    let g = geo(p, e.w, ed.code_editing == Some(e.id));
                    let (lx, ly) = (local.x / g.echelle, local.y / g.echelle);
                    let on_run = lx >= g.run.x
                        && lx <= g.run.x + g.run.w
                        && ly >= g.run.y
                        && ly <= g.run.y + g.run.h;
                    let on_code = ly >= g.code.y && ly <= g.code.y + g.code.h;
                    hit = Some((e.id, on_run, on_code, e.locked));
                    break;
                }
            }
            if e.hit(v.to_page(pos), 0.0) {
                break;
            }
        }
        if hit.is_some() {
            break;
        }
    }
    let Some((id, on_run, on_code, locked)) = hit else {
        return false;
    };
    if on_run {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        if pressed {
            start(ui.ctx(), ed, id);
            return true;
        }
    }
    if double && on_code && !locked {
        begin(ed, id);
        ui.ctx()
            .memory_mut(|m| m.request_focus(Id::new(("code", id))));
        return true;
    }
    false
}

/// Entre dans l'édition du code de l'élément `id`.
pub fn begin(ed: &mut Editor, id: u64) {
    if ed.code_editing == Some(id) {
        return;
    }
    ed.finish_editing(0.0);
    ed.code_before = Some(ed.doc.clone());
    ed.code_editing = Some(id);
    ed.sel = vec![id];
}

/// Sort de l'édition : un seul pas d'historique pour toute la frappe.
pub fn finish(ed: &mut Editor, now: f64) {
    let Some(id) = ed.code_editing.take() else {
        return;
    };
    let Some(before) = ed.code_before.take() else {
        return;
    };
    let changed = match (before.get(id), ed.doc.get(id)) {
        (
            Some(Element {
                kind: Kind::Code(a),
                ..
            }),
            Some(Element {
                kind: Kind::Code(b),
                ..
            }),
        ) => a.source != b.source,
        _ => false,
    };
    if changed {
        ed.push_undo(before);
        ed.touched(now);
    }
}

/// Le champ de saisie posé sur le code en cours d'édition (appelé à chaque image).
pub fn overlay(ed: &mut Editor, ui: &mut Ui, now: f64) {
    poll(ed, now);
    if JOBS.lock().map(|j| !j.is_empty()).unwrap_or(false) {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(120));
    }
    let Some(id) = ed.code_editing else { return };
    let Some((pi, _)) = ed.doc.locate(id) else {
        ed.code_editing = None;
        return;
    };
    let Some(e) = ed.doc.get(id).cloned() else {
        return;
    };
    let Kind::Code(p) = &e.kind else {
        ed.code_editing = None;
        return;
    };
    let v = ed.page_view(pi);
    let g = geo(p, e.w, true);
    let z = v.zoom * g.echelle;
    let tid = Id::new(("code", id));
    // Raccourcis avant le champ (Ctrl+Entrée n'ajoute pas de ligne).
    if ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Enter)) {
        start(ui.ctx(), ed, id);
    }
    if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        finish(ed, now);
        ui.ctx().memory_mut(|m| m.stop_text_input());
        return;
    }
    let origine = v.to_screen(pos2(e.x, e.y));
    let left = origine + vec2(g.text[0], g.text[1]) * z;
    let width = (g.code.w - GUTTER - 8.0) * z;
    let rect =
        egui::Rect::from_min_size(left, vec2(width, g.lignes_code as f32 * CODE_LH * z + 2.0));
    let before = p.source.clone();
    let mut buf = before.clone();
    let mut layouter = move |ui: &Ui, s: &dyn egui::TextBuffer, _wrap: f32| {
        let mut job = egui::text::LayoutJob::default();
        let src = s.as_str();
        for ligne in morceaux_brut(src) {
            for (txt, t) in ligne {
                let (col, _, ital) = t.map(tok_style).unwrap_or((0x1A1512, false, false));
                let c = egui::Color32::from_rgb((col >> 16) as u8, (col >> 8) as u8, col as u8);
                job.append(
                    &txt,
                    0.0,
                    egui::TextFormat {
                        font_id: theme::mono(CODE_S * z),
                        color: c,
                        italics: ital,
                        line_height: Some(CODE_LH * z),
                        ..Default::default()
                    },
                );
            }
        }
        job.wrap.max_width = f32::INFINITY;
        ui.painter().layout_job(job)
    };
    let edit = egui::TextEdit::multiline(&mut buf)
        .id(tid)
        .frame(egui::Frame::NONE)
        .margin(egui::Margin::ZERO)
        .desired_width(width)
        .desired_rows(1)
        .lock_focus(true)
        .layouter(&mut layouter);
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
    );
    let zone = egui::Rect::from_min_size(
        origine + vec2(g.code.x, g.code.y) * z,
        vec2(g.code.w, g.code.h) * z,
    );
    child.set_clip_rect(zone.intersect(ui.clip_rect()));
    let out = edit.show(&mut child);
    if !out.response.has_focus() && ui.ctx().memory(|m| m.focused().is_none()) {
        out.response.request_focus();
    }
    if out.response.changed() {
        let mut state = out.state.clone();
        let mut cur = state
            .cursor
            .char_range()
            .map(|r| r.primary.index.0)
            .unwrap_or(0);
        // Tab : quatre espaces.
        if buf.contains('\t') {
            let avant = buf.chars().take(cur).filter(|c| *c == '\t').count();
            buf = buf.replace('\t', "    ");
            cur += 3 * avant;
        }
        // Entrée : même retrait que la ligne d'avant, un cran de plus après « : ».
        let n_avant = before.chars().count();
        if buf.chars().count() == n_avant + 1 && cur > 0 && buf.chars().nth(cur - 1) == Some('\n') {
            let chars: Vec<char> = buf.chars().collect();
            let fin = cur - 1;
            let debut = chars[..fin]
                .iter()
                .rposition(|c| *c == '\n')
                .map(|i| i + 1)
                .unwrap_or(0);
            let ligne: String = chars[debut..fin].iter().collect();
            let mut retrait = ligne.chars().take_while(|c| *c == ' ').count();
            if ligne.trim_end().ends_with(':') {
                retrait += 4;
            }
            if retrait > 0 {
                let byte = buf
                    .char_indices()
                    .nth(cur)
                    .map(|(b, _)| b)
                    .unwrap_or(buf.len());
                buf.insert_str(byte, &" ".repeat(retrait));
                cur += retrait;
            }
        }
        state
            .cursor
            .set_char_range(Some(egui::text::CCursorRange::one(
                egui::text::CCursor::new(cur),
            )));
        state.store(ui.ctx(), tid);
        if let Some(Element {
            kind: Kind::Code(p),
            ..
        }) = ed.doc.get_mut(id)
        {
            p.source = buf;
            // Une erreur ancienne ne désigne plus la bonne ligne.
            p.erreur = None;
        }
        ed.touched(now);
    }
}

/// Comme `morceaux`, mais à plat (les retours à la ligne restent dans le texte).
fn morceaux_brut(src: &str) -> Vec<Vec<(String, Option<Tok>)>> {
    let toks = code::highlight(src);
    let mut out: Vec<(String, Option<Tok>)> = Vec::new();
    let mut pos = 0;
    for (r, t) in toks {
        if r.start < pos
            || r.end > src.len()
            || !src.is_char_boundary(r.start)
            || !src.is_char_boundary(r.end)
        {
            continue;
        }
        if r.start > pos {
            out.push((src[pos..r.start].to_string(), None));
        }
        out.push((src[r.clone()].to_string(), Some(t)));
        pos = r.end;
    }
    if pos < src.len() {
        out.push((src[pos..].to_string(), None));
    }
    vec![out]
}

// ---------------------------------------------------------------------------------------------
// Panneau « Code »
// ---------------------------------------------------------------------------------------------

fn eyebrow(ui: &mut Ui, text: &str) {
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(24.0, 10.0), egui::Sense::hover());
        ui.painter().line_segment(
            [r.left_center(), r.right_center()],
            Stroke::new(1.0, theme::INK.gamma_multiply(0.35)),
        );
        ui.label(
            RichText::new(text.to_uppercase())
                .font(theme::mono(10.5))
                .color(theme::INK.gamma_multiply(0.6)),
        );
    });
    ui.add_space(4.0);
}

fn example_row(ui: &mut Ui, titre: &str, src: &str) -> egui::Response {
    let first = src
        .lines()
        .find(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .unwrap_or("")
        .trim();
    let (rect, resp) =
        ui.allocate_exact_size(vec2(ui.available_width(), 46.0), egui::Sense::click());
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(rect, theme::R_MD as f32, theme::HOVER);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let ic = if titre.starts_with("Tortue") {
        ph::PEN_NIB
    } else {
        ph::CODE
    };
    p.text(
        rect.left_center() + vec2(18.0, 0.0),
        egui::Align2::CENTER_CENTER,
        ic,
        egui::FontId::proportional(17.0),
        theme::ORANGE_DARK,
    );
    p.text(
        rect.left_top() + vec2(38.0, 8.0),
        egui::Align2::LEFT_TOP,
        titre,
        theme::semibold(12.5),
        theme::INK,
    );
    let line: String = first.chars().take(40).collect();
    p.text(
        rect.left_top() + vec2(38.0, 26.0),
        egui::Align2::LEFT_TOP,
        line,
        theme::mono(10.5),
        theme::MUTED,
    );
    resp
}

pub fn panel(ui: &mut Ui, ed: &mut Editor, now: f64) {
    let selected = (ed.sel.len() == 1)
        .then(|| ed.sel[0])
        .filter(|id| matches!(ed.doc.get(*id).map(|e| &e.kind), Some(Kind::Code(_))));
    match selected {
        Some(id) => edit(ui, ed, id, now),
        None => gallery(ui, ed, now),
    }
}

fn gallery(ui: &mut Ui, ed: &mut Editor, now: f64) {
    ui.label(RichText::new("Un vrai programme Python dans ta fiche : il s'exécute, affiche son résultat et dessine avec la tortue.").color(theme::INK2).size(12.5));
    ui.add_space(8.0);
    if widgets::primary(ui, ph::PLUS, "Nouveau programme").clicked() {
        let e = new_element("# Écris ton programme ici\nprint(\"Bonjour !\")\n");
        let id = e.id;
        ed.add(e, now);
        begin(ed, id);
        ui.ctx()
            .memory_mut(|m| m.request_focus(Id::new(("code", id))));
    }
    eyebrow(ui, "Exemples");
    for (titre, src) in code::exemples() {
        if example_row(ui, titre, src).clicked() {
            let e = new_element(src);
            let id = e.id;
            ed.add(e, now);
            start(ui.ctx(), ed, id);
        }
    }
}

fn edit(ui: &mut Ui, ed: &mut Editor, id: u64, now: f64) {
    let Some(Element {
        kind: Kind::Code(p),
        ..
    }) = ed.doc.get(id)
    else {
        return;
    };
    let p = p.clone();
    ui.label(
        RichText::new("Programme Python")
            .font(theme::display(22.0))
            .color(theme::INK),
    );
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let busy = running(id);
        if widgets::primary(
            ui,
            if busy { ph::HOURGLASS_MEDIUM } else { ph::PLAY },
            if busy { "En cours…" } else { "Exécuter" },
        )
        .on_hover_text("Ctrl+Entrée pendant la saisie")
        .clicked()
            && !busy
        {
            start(ui.ctx(), ed, id);
        }
        let editing = ed.code_editing == Some(id);
        if widgets::secondary(
            ui,
            if editing {
                ph::CHECK
            } else {
                ph::PENCIL_SIMPLE
            },
            if editing { "Terminer" } else { "Modifier" },
            None,
        )
        .clicked()
        {
            if editing {
                finish(ed, now);
            } else {
                begin(ed, id);
                ui.ctx()
                    .memory_mut(|m| m.request_focus(Id::new(("code", id))));
            }
        }
    });
    ui.add_space(4.0);
    ui.label(
        RichText::new(
            "Double-clic dans le code pour l'écrire · Tab : 4 espaces · Échap pour sortir.",
        )
        .size(11.5)
        .color(theme::MUTED),
    );
    ui.add_space(4.0);
    let mut show = p.afficher_sortie;
    if widgets::toggle(ui, &mut show, "Afficher le résultat dans la fiche").changed() {
        ed.checkpoint();
        if let Some(Element {
            kind: Kind::Code(c),
            ..
        }) = ed.doc.get_mut(id)
        {
            c.afficher_sortie = show;
        }
        ed.touched(now);
    }
    if !p.sortie.is_empty() || p.erreur.is_some() {
        if ui
            .add(
                egui::Button::new(
                    RichText::new(format!("{}  Effacer le résultat", ph::ERASER)).size(12.0),
                )
                .frame(false),
            )
            .clicked()
        {
            ed.checkpoint();
            if let Some(Element {
                kind: Kind::Code(c),
                ..
            }) = ed.doc.get_mut(id)
            {
                c.sortie.clear();
                c.erreur = None;
                c.tortue.clear();
            }
            ed.touched(now);
        }
    }

    eyebrow(ui, "Réponses aux input()");
    ui.label(
        RichText::new("Le programme lit ces réponses dans l'ordre, à chaque input().")
            .size(11.5)
            .color(theme::INK2),
    );
    let mut entrees = p.entrees.clone();
    let mut changed = false;
    let mut remove = None;
    for (i, v) in entrees.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("{}", i + 1))
                    .font(theme::mono(11.0))
                    .color(theme::MUTED),
            );
            let r = ui.add(
                egui::TextEdit::singleline(v)
                    .desired_width(ui.available_width() - 44.0)
                    .font(theme::mono(12.0)),
            );
            if r.gained_focus() {
                ed.checkpoint();
            }
            changed |= r.changed();
            if widgets::icon_btn(ui, ph::X, "Retirer", false).clicked() {
                remove = Some(i);
            }
        });
    }
    if let Some(i) = remove {
        ed.checkpoint();
        entrees.remove(i);
        changed = true;
    }
    if ui
        .add(
            egui::Button::new(
                RichText::new(format!("{}  Ajouter une réponse", ph::PLUS)).size(12.0),
            )
            .frame(false),
        )
        .clicked()
    {
        ed.checkpoint();
        entrees.push(String::new());
        changed = true;
    }
    if changed {
        if let Some(Element {
            kind: Kind::Code(c),
            ..
        }) = ed.doc.get_mut(id)
        {
            c.entrees = entrees;
        }
        ed.touched(now);
    }

    eyebrow(ui, "Remplacer par un exemple");
    for (titre, src) in code::exemples() {
        if example_row(ui, titre, src).clicked() {
            finish(ed, now);
            ed.checkpoint();
            if let Some(Element {
                kind: Kind::Code(c),
                ..
            }) = ed.doc.get_mut(id)
            {
                *c = CodeProps::new(src);
            }
            ed.touched(now);
            start(ui.ctx(), ed, id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn svg_du_code_bien_forme() {
        for which in ["tortue", "erreur", "0", "Syracuse"] {
            let e = demo(which);
            let Kind::Code(p) = &e.kind else { panic!() };
            for o in [
                Opts {
                    boutons: true,
                    en_cours: false,
                    edition: false,
                },
                Opts {
                    boutons: true,
                    en_cours: true,
                    edition: true,
                },
                Opts::default(),
            ] {
                let s = svg(p, e.w, e.h, o);
                let opt = resvg::usvg::Options::default();
                resvg::usvg::Tree::from_str(&s, &opt, &resvg::usvg::Resolvers::default())
                    .unwrap_or_else(|err| panic!("{which} : {err}"));
            }
        }
        let e = demo("erreur");
        let Kind::Code(p) = &e.kind else { panic!() };
        assert_eq!(p.erreur.as_ref().map(|e| e.ligne), Some(6));
        let e = demo("tortue");
        let Kind::Code(p) = &e.kind else { panic!() };
        assert!(!p.tortue.is_empty());
        assert!(geo(p, e.w, false).tortue.is_some());
    }

    #[test]
    fn reduction_proportionnelle_du_programme_et_de_ses_resultats() {
        let mut p = CodeProps::new("print('Bonjour')");
        p.sortie = "Une sortie sur plusieurs lignes. ".repeat(6);
        let exemple = |nom| {
            let Kind::Code(p) = demo(nom).kind else {
                unreachable!()
            };
            p
        };
        for p in [p, exemple("erreur"), exemple("tortue")] {
            for opts in [
                Opts::default(),
                Opts {
                    boutons: true,
                    ..Default::default()
                },
            ] {
                let rendu = |w| {
                    let h = hauteur(&p, w, false);
                    crate::art::rasterize_with_fonts(&svg(&p, w, h, opts), 840).unwrap()
                };
                // À résolution égale, les deux rendus doivent se superposer, texte compris.
                let normal = rendu(560.);
                let petit = rendu(280.);
                // Arrondir le SVG au dixième peut ajouter une rangée au bord inférieur.
                assert_eq!(normal.size()[0], petit.size()[0]);
                assert!(normal.size()[1].abs_diff(petit.size()[1]) <= 1);
                let ecarts = normal
                    .pixels()
                    .iter()
                    .zip(petit.pixels())
                    .filter(|(a, b)| a != b)
                    .count();
                assert!(
                    ecarts < normal.pixels().len() / 100,
                    "{ecarts} pixels différents"
                );
            }
            for edition in [false, true] {
                let reference = geo(&p, 560., edition);
                for w in [100., 280., 420., 700.] {
                    let g = geo(&p, w, edition);
                    assert!(
                        (hauteur(&p, w, edition) - hauteur(&p, 560., edition) * w / 560.).abs()
                            < 0.01
                    );
                    assert_eq!(
                        g.sortie.as_ref().map(|s| &s.1),
                        reference.sortie.as_ref().map(|s| &s.1)
                    );
                    assert!(
                        (g.run.w * g.echelle - reference.run.w * reference.echelle * w / 560.)
                            .abs()
                            < 0.01
                    );
                }
            }
        }
    }

    #[test]
    fn double_clic_et_saisie_dans_un_programme_reduit() {
        let ctx = egui::Context::default();
        let _fonts = crate::fonts::FontBook::install(&ctx);
        let mut art = crate::art::ArtCache::default();
        let mut doc = Document::new("", 794., 1123.);
        let mut bloc = new_element("print(42)");
        bloc.w *= 0.5;
        bloc.h *= 0.5;
        bloc.x = 120.;
        bloc.y = 210.;
        let id = bloc.id;
        doc.pages[0].elements.push(bloc);
        let mut ed = Editor::new(doc, None);
        let mut temps = 0.;
        let mut frame = |ed: &mut Editor, events| {
            temps += 0.04;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(1250., 900.),
                )),
                time: Some(temps),
                events,
                ..Default::default()
            };
            let mut sortie = ctx.run_ui(input, |ui| ed.canvas(ui, &mut art));
            sortie.textures_delta.clear();
            sortie.shapes
        };
        for _ in 0..3 {
            frame(&mut ed, vec![]);
        }
        let vue = ed.page_view(0);
        let pos = vue.to_screen(pos2(120. + 70. / 2., 210. + 67. / 2.));
        let clic = |pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: Modifiers::NONE,
        };
        for _ in 0..2 {
            frame(&mut ed, vec![egui::Event::PointerMoved(pos), clic(true)]);
            frame(&mut ed, vec![clic(false)]);
        }
        assert_eq!(ed.code_editing, Some(id));
        let formes = frame(&mut ed, vec![]);
        let texte = formes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.job.text == "print(42)" => Some(t),
                _ => None,
            })
            .expect("texte en cours de saisie");
        let attendu = vue.to_screen(pos2(120. + 48. / 2., 210. + 58. / 2.));
        assert!(texte.pos.distance(attendu) < 1.5);
        let taille = texte.galley.job.sections[0].format.font_id.size;
        assert!((taille - CODE_S * vue.zoom / 2.).abs() < 0.01);
    }

    #[test]
    fn une_ligne_large_reste_dans_le_bloc_en_edition() {
        let court = CodeProps::new("print(1)");
        let long = CodeProps::new(&"x".repeat(90));
        let g = geo(&long, 240., true);
        assert!(g.text[0] + 90. * CODE_S * MONO_W < g.code.x + g.code.w);
        assert_eq!(g.echelle, geo(&long, 240., false).echelle);
        let o = Opts {
            edition: true,
            ..Default::default()
        };
        assert_ne!(key(&court, 240., o), key(&long, 240., o));
    }

    #[test]
    fn morceaux_gardent_le_texte() {
        let src = "def f(x):\n    return x * 2  # double\nprint(f(\"a\"))\n";
        let l = morceaux(src);
        let back: Vec<String> = l
            .iter()
            .map(|m| m.iter().map(|x| x.0.as_str()).collect::<String>())
            .collect();
        assert_eq!(back.join("\n"), src);
        let flat: String = morceaux_brut(src)[0].iter().map(|x| x.0.as_str()).collect();
        assert_eq!(flat, src);
    }

    #[test]
    fn sortie_coupee() {
        let l = lignes_sortie("abcdefghij\n\nxyz\n", 8);
        assert_eq!(l, vec!["abcdefgh", "ij", "", "xyz"]);
        let long = "x\n".repeat(200);
        assert_eq!(lignes_sortie(&long, 20).len(), MAX_OUT_LINES);
    }
}
