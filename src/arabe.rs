//! Écriture arabe à l'écran.
//!
//! egui 0.38 met en forme le texte avec harfrust : il lie les lettres arabes, pose les voyelles
//! (harakat) et dessine un passage arabe de droite à gauche. Il lui manque deux choses, que ce
//! module ajoute :
//!
//! 1. **une seule police pour une phrase** : egui découpe le texte par police ; une espace prise
//!    dans Montserrat couperait la phrase en mots isolés, rangés de gauche à droite. Les
//!    passages arabes (lettres, et espaces ou ponctuation entre deux lettres arabes) passent
//!    donc dans la famille « Arabe », dont la police arabe vient en premier ;
//! 2. **l'ordre des passages** (algorithme bidirectionnel Unicode, `unicode-bidi`) : dans une
//!    ligne arabe, le français et les nombres restent de gauche à droite, mais les passages se
//!    rangent de droite à gauche. Chaque passage garde son ordre logique : harfrust le retourne
//!    lui-même.
//!
//! Le texte enregistré ne change pas : seule son image change. La permutation (position
//! affichée → caractère d'origine) est rendue pour que les clics tombent juste.

use egui::text::{ByteIndex, LayoutJob, LayoutSection, TextFormat};
use egui::{Color32, FontFamily, FontId, Galley};
use std::ops::Range;
use unicode_bidi::{Level, ParagraphBidiInfo};

/// Familles de polices des passages arabes (voir `fonts`).
pub const FAMILLE: &str = "Arabe";
pub const FAMILLE_GRASSE: &str = "Arabe Bold";

/// Lettre ou signe de l'écriture arabe.
pub fn est_arabe(c: char) -> bool {
    matches!(c as u32, 0x0600..=0x06FF | 0x0750..=0x077F | 0xFB50..=0xFDFF | 0xFE70..=0xFEFF)
}

pub fn contient_arabe(s: &str) -> bool {
    s.chars().any(est_arabe)
}

/// Voyelles et signes posés sur une lettre.
pub fn est_signe(c: char) -> bool {
    matches!(c as u32, 0x064B..=0x065F | 0x0670 | 0x06D6..=0x06ED)
}

/// La ligne commence-t-elle (premier caractère fort) par de l'arabe ?
pub fn droite_a_gauche(s: &str) -> bool {
    for c in s.chars() {
        if est_arabe(c) && !est_signe(c) && !c.is_ascii_digit() {
            return true;
        }
        if c.is_alphabetic() {
            return false;
        }
    }
    false
}

/// Pour chaque caractère : appartient-il à un passage arabe ? Lettres arabes, et ce qui les
/// sépare (espaces, ponctuation) quand une lettre arabe vient avant et après. Les chiffres et
/// le latin restent dehors : harfrust les retournerait.
pub fn passages(chars: &[char]) -> Vec<bool> {
    let n = chars.len();
    let neutre = |c: char| !est_arabe(c) && !c.is_alphanumeric() && c != '\n';
    let mut out: Vec<bool> = chars.iter().map(|c| est_arabe(*c)).collect();
    let mut k = 0;
    while k < n {
        if neutre(chars[k]) {
            let debut = k;
            while k < n && neutre(chars[k]) {
                k += 1;
            }
            let avant = debut > 0 && est_arabe(chars[debut - 1]);
            let apres = k < n && est_arabe(chars[k]);
            if avant && apres {
                out[debut..k].iter_mut().for_each(|x| *x = true);
            }
        } else {
            k += 1;
        }
    }
    out
}

/// Ordre d'affichage d'une ligne (sans retour) : indices des caractères, passage par passage,
/// de gauche à droite ; dans un passage de droite à gauche, l'ordre logique est gardé.
pub fn ordre(ligne: &[char], rtl: bool) -> Vec<usize> {
    ordre_par_section(ligne, None, rtl)
}

/// Comme [`ordre`], mais egui dessine chaque section (police, gras…) à part, de gauche à
/// droite : dans un passage de droite à gauche, les morceaux de sections différentes
/// (`cles`) sont donc rangés en ordre inverse, chacun gardant son ordre logique.
pub fn ordre_par_section(ligne: &[char], cles: Option<&[usize]>, rtl: bool) -> Vec<usize> {
    if ligne.is_empty() {
        return Vec::new();
    }
    let s: String = ligne.iter().collect();
    let info = ParagraphBidiInfo::new(&s, Some(if rtl { Level::rtl() } else { Level::ltr() }));
    if !info.has_rtl() {
        return (0..ligne.len()).collect();
    }
    let (niveaux, runs) = info.visual_runs(0..s.len());
    let mut octet_vers_car = vec![0; s.len() + 1];
    for (ci, (b, _)) in s.char_indices().enumerate() {
        octet_vers_car[b] = ci;
    }
    octet_vers_car[s.len()] = ligne.len();
    let mut out = Vec::with_capacity(ligne.len());
    for r in runs {
        let (a, b) = (octet_vers_car[r.start], octet_vers_car[r.end]);
        match cles {
            Some(cles) if niveaux[r.start].is_rtl() => {
                let mut morceaux = Vec::new();
                let mut d = a;
                for k in a + 1..=b {
                    if k == b || cles[k] != cles[d] {
                        morceaux.push(d..k);
                        d = k;
                    }
                }
                for m in morceaux.into_iter().rev() {
                    out.extend(m);
                }
            }
            _ => out.extend(a..b),
        }
    }
    out
}

/// La famille arabe qui correspond à une famille (grasse si la famille d'origine l'est).
fn famille_arabe(f: &FontFamily) -> FontFamily {
    let gras = matches!(f, FontFamily::Name(n) if n.contains("Bold"));
    FontFamily::Name(if gras { FAMILLE_GRASSE } else { FAMILLE }.into())
}

/// Recompose un job à partir de caractères (dans l'ordre voulu) avec, pour chacun, l'indice
/// de son format d'origine et s'il est dans un passage arabe. Renvoie aussi, pour chaque
/// nouvelle section, l'indice du format d'origine.
fn recomposer(
    modele: &LayoutJob,
    formats: &[TextFormat],
    suite: &[(char, usize, bool)],
) -> (LayoutJob, Vec<(Range<usize>, usize)>) {
    let mut out = LayoutJob {
        wrap: modele.wrap.clone(),
        halign: modele.halign,
        justify: modele.justify,
        round_output_to_gui: modele.round_output_to_gui,
        ..Default::default()
    };
    let mut origines: Vec<(Range<usize>, usize)> = Vec::new();
    let mut cle = None;
    let mut buf = [0u8; 4];
    for &(c, f, ar) in suite {
        let start = out.text.len();
        out.text.push_str(c.encode_utf8(&mut buf));
        let end = out.text.len();
        if cle == Some((f, ar)) {
            if let Some(s) = out.sections.last_mut() {
                s.byte_range.end = ByteIndex(end);
            }
            if let Some(o) = origines.last_mut() {
                o.0.end = end;
            }
        } else {
            let mut format = formats[f].clone();
            if ar {
                format.font_id.family = famille_arabe(&format.font_id.family);
                // L'espacement des lettres casserait la liaison.
                format.extra_letter_spacing = 0.0;
            }
            out.sections.push(LayoutSection {
                leading_space: 0.0,
                wrap_indent: Default::default(),
                byte_range: ByteIndex(start)..ByteIndex(end),
                format,
            });
            origines.push((start..end, f));
            cle = Some((f, ar));
        }
    }
    (out, origines)
}

fn formats_par_car(job: &LayoutJob) -> (Vec<char>, Vec<usize>, Vec<TextFormat>) {
    let chars: Vec<char> = job.text.chars().collect();
    let fmt = job
        .text
        .char_indices()
        .map(|(b, _)| {
            job.sections
                .iter()
                .position(|s| s.byte_range.contains(&ByteIndex(b)))
                .unwrap_or(0)
        })
        .collect();
    (
        chars,
        fmt,
        job.sections.iter().map(|s| s.format.clone()).collect(),
    )
}

/// Mode écriture : seulement la police des passages arabes (l'ordre des caractères ne bouge
/// pas, le curseur reste juste). Renvoie `None` sans arabe.
pub fn polices(job: &LayoutJob) -> Option<(LayoutJob, Vec<(Range<usize>, usize)>)> {
    if !contient_arabe(&job.text) || job.sections.is_empty() {
        return None;
    }
    let (chars, fmt, formats) = formats_par_car(job);
    let ar = passages(&chars);
    let suite: Vec<(char, usize, bool)> = (0..chars.len())
        .map(|k| (chars[k], fmt[k], ar[k]))
        .collect();
    Some(recomposer(job, &formats, &suite))
}

/// Mode affichage : polices des passages arabes, chaque ligne affichée dans l'ordre
/// bidirectionnel, paragraphes arabes alignés à droite. `map` (caractère affiché → octet du
/// texte brut) suit la permutation.
pub fn mettre_en_forme(
    job: &LayoutJob,
    galley: &Galley,
    map: &[usize],
) -> Option<(LayoutJob, Vec<usize>, Vec<(Range<usize>, usize)>)> {
    if !contient_arabe(&job.text) || job.sections.is_empty() {
        return None;
    }
    let (chars, fmt, formats) = formats_par_car(job);
    let ar = passages(&chars);
    // Lignes affichées par egui (retours automatiques compris).
    let mut rangees = Vec::new();
    let mut ci = 0usize;
    // Un glyphe peut porter plusieurs caractères (lettre + harakat) : on recale chaque glyphe
    // sur le caractère qu'il dessine au lieu de compter les glyphes.
    let n = chars.len();
    for row in &galley.rows {
        let a = ci.min(n);
        for g in &row.row.glyphs {
            let mut k = ci;
            while k < n && chars[k] != g.chr && chars[k] != '\n' {
                k += 1;
            }
            if k < n && chars[k] == g.chr {
                ci = k + 1;
            }
        }
        while ci < n && est_signe(chars[ci]) {
            ci += 1;
        }
        rangees.push((a, ci.min(n), row.ends_with_newline));
        if row.ends_with_newline && ci < n && chars[ci] == '\n' {
            ci += 1;
        }
    }
    let cles: Vec<usize> = (0..chars.len())
        .map(|k| fmt[k] * 2 + ar[k] as usize)
        .collect();
    let mut perm: Vec<usize> = (0..chars.len()).collect();
    let mut texte = chars.clone();
    let mut tout_rtl = true;
    let mut debut_para = 0usize;
    for &(a, b, fin) in &rangees {
        let d = debut_para.min(chars.len());
        let para_fin = chars[d..]
            .iter()
            .position(|c| *c == '\n')
            .map_or(chars.len(), |p| d + p);
        let para: String = chars[d..para_fin].iter().collect();
        let rtl = droite_a_gauche(&para);
        tout_rtl &= rtl || para.trim().is_empty();
        if a < b {
            for (k, i) in ordre_par_section(&chars[a..b], Some(&cles[a..b]), rtl)
                .into_iter()
                .enumerate()
            {
                perm[a + k] = a + i;
                texte[a + k] = chars[a + i];
            }
            // Retour automatique : l'espace de fin de rangée devient un vrai retour, placé au
            // bout de la rangée affichée, pour que la rangée réordonnée ne soit pas recoupée.
            if !fin && b < chars.len() && chars[b - 1] == ' ' {
                if let Some(k) = (a..b).find(|&k| perm[k] == b - 1) {
                    texte[k..b].rotate_left(1);
                    perm[k..b].rotate_left(1);
                    texte[b - 1] = '\n';
                }
            }
        }
        if fin {
            debut_para = b + 1;
        }
    }
    let suite: Vec<(char, usize, bool)> = (0..texte.len())
        .map(|k| (texte[k], fmt[perm[k]], ar[perm[k]] && texte[k] != '\n'))
        .collect();
    let (mut out, origines) = recomposer(job, &formats, &suite);
    if tout_rtl && job.halign == egui::Align::LEFT {
        out.halign = egui::Align::RIGHT;
    }
    let new_map = perm
        .iter()
        .map(|&i| map.get(i).copied().unwrap_or(0))
        .collect();
    Some((out, new_map, origines))
}

/// Une ligne d'interface (étiquette, touche, tableau) prête à dessiner : l'arabe dans sa
/// police, les passages dans l'ordre d'affichage.
pub fn job(s: &str, font: FontId, color: Color32) -> LayoutJob {
    let format = TextFormat {
        font_id: font,
        color,
        ..Default::default()
    };
    if !contient_arabe(s) {
        return LayoutJob::single_section(s.to_string(), format);
    }
    let chars: Vec<char> = s.chars().collect();
    let ar = passages(&chars);
    let rtl = droite_a_gauche(s);
    let suite: Vec<(char, usize, bool)> = ordre(&chars, rtl)
        .into_iter()
        .map(|i| (chars[i], 0, ar[i]))
        .collect();
    recomposer(&LayoutJob::default(), &[format], &suite).0
}

/// Retire voyelles, tatwil et variantes d'alif : pour comparer deux mots arabes.
pub fn sans_voyelles(s: &str) -> String {
    s.chars()
        .filter(|c| !est_signe(*c) && *c != 'ـ')
        .map(|c| match c {
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ى' => 'ي',
            'ة' => 'ه',
            _ => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passages_arabes() {
        let c: Vec<char> = "أنا · je".chars().collect();
        let p = passages(&c);
        assert!(p[0] && p[2]);
        assert!(!p[3] && !p[6]);
        let c: Vec<char> = "سلام عليكم".chars().collect();
        assert!(passages(&c).iter().all(|x| *x));
    }

    #[test]
    fn ordre_des_passages() {
        // Ligne arabe : « je » passe à gauche ; le passage arabe garde son ordre logique.
        let c: Vec<char> = "أنا · je".chars().collect();
        let vis: String = ordre(&c, true).iter().map(|&i| c[i]).collect();
        assert!(vis.starts_with("je"), "{vis}");
        assert!(vis.contains("أنا"));
        // Ligne française : rien ne bouge.
        let c: Vec<char> = "le mot كتاب ici".chars().collect();
        assert_eq!(ordre(&c, false), (0..c.len()).collect::<Vec<_>>());
    }

    #[test]
    fn sections_inversees() {
        // « هو **يكتب** » : deux sections, le pronom doit finir à droite.
        let c: Vec<char> = "هو يكتب".chars().collect();
        let cles = [0, 0, 0, 1, 1, 1, 1];
        let vis: String = ordre_par_section(&c, Some(&cles), true)
            .iter()
            .map(|&i| c[i])
            .collect();
        assert_eq!(vis, "يكتبهو ");
    }

    #[test]
    fn comparer() {
        assert_eq!(sans_voyelles("كِتَابٌ"), sans_voyelles("كتاب"));
        assert_eq!(sans_voyelles("أَكَلَ"), "اكل");
    }
}
