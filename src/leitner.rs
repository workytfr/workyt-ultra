//! Révision espacée : des cartes mémoire tirées de la fiche, rangées dans 5 boîtes de Leitner.
//!
//! # D'où viennent les cartes ?
//! `extraire_cartes` lit le document page par page, dans l'ordre de lecture (de haut en bas,
//! puis de gauche à droite), et fabrique une carte pour :
//! 1. chaque encadré « Question » suivi d'un encadré « Réponse » (ou « Solution ») ;
//! 2. chaque ligne « recto | verso » d'un bloc de texte (notes Cornell tapées à la main,
//!    « terme | définition », vocabulaire ; la tabulation marche aussi) ;
//! 3. chaque passage ==surligné== d'un bloc en mode trous (`cloze`) : la ligne avec un trou
//!    au recto, le passage au verso ;
//! 4. chaque élément caché en révision (`quiz`) : le texte du même groupe qui le précède
//!    (lignes des fiches générées par `notes.rs`) ou, à défaut, le texte posé juste au-dessus ;
//!    sinon l'étiquette de l'encadré (« À retenir — Titre de la fiche ») ;
//! 5. chaque encadré « Définition » écrit « terme : définition ».
//!
//! Le balisage léger (**gras**, __souligné__, ==surligné==, ~~barré~~, !!couleur!!) est retiré
//! du texte affiché. L'identifiant d'une carte est un hachage FNV-1a 64 bits du recto et du
//! verso normalisés (minuscules, espaces réduits) : il ne dépend ni de la position, ni des
//! identifiants d'éléments, ni de la version de Rust. Rouvrir la fiche, déplacer un bloc ou
//! changer sa mise en forme garde la progression ; corriger le texte crée une nouvelle carte.
//!
//! # Planification : Leitner à 5 boîtes
//! Choix : un Leitner classique plutôt que SM-2, parce qu'il se raconte en une phrase à un
//! collégien (« une carte sue monte d'une boîte, une carte ratée retourne au début ») et que
//! la vue des boîtes rend la progression visible. Intervalles : 1, 2, 4, 8, 16 jours.
//! - **Raté** : retour en boîte 1, à revoir demain (et une fois de plus en fin de séance) ;
//! - **Difficile** : la carte reste dans sa boîte (boîte 1 pour une nouvelle carte) ;
//! - **Bien** : boîte suivante ;
//! - **Facile** : saute une boîte.
//!
//! La boîte 5 est le plafond : une carte sue y revient tous les 16 jours.
//! Les nouvelles cartes sont introduites au plus `nouvelles_par_jour` par jour (20 par défaut).
//!
//! # Persistance
//! Un seul fichier JSON, `revision-espacee.json` dans `storage::data_dir()`, avec un paquet par
//! document. La clé d'un paquet est le chemin du fichier `.wkt` s'il est connu (c'est ce que
//! l'éditeur garde dans `Editor::path`), sinon le titre normalisé de la fiche. Quand une carte
//! est absente du paquet mais connue d'un autre (fiche renommée, déplacée, « Enregistrer
//! sous »), sa progression est reprise. Fichier absent ou illisible : on repart d'un état vide.
//! L'écriture passe par un fichier temporaire puis un renommage (`storage::write_atomic`).

#![allow(dead_code)]

use crate::model::{Document, Element, Kind};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use time::{Date, Month};

/// Nom du fichier de progression dans le dossier de données.
pub const FICHIER: &str = "revision-espacee.json";
/// Intervalle (en jours) de chaque boîte, de la boîte 1 à la boîte 5.
pub const INTERVALLES: [u32; 5] = [1, 2, 4, 8, 16];
pub const NB_BOITES: u8 = 5;
/// Nouvelles cartes introduites par jour, par défaut.
pub const NOUVELLES_PAR_JOUR: u32 = 20;
const VERSION: u32 = 1;
/// Au-delà, un texte n'est plus une question « raisonnable » (un paragraphe entier).
const QUESTION_MAX: usize = 280;
const COTE_MAX: usize = 400;

// ---------- Cartes ----------

/// D'où vient une carte (affiché en surtitre pendant la séance).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Source {
    QuestionReponse,
    RectoVerso,
    Trou,
    Cache,
    Definition,
    Vocabulaire,
}

impl Source {
    pub fn label(self) -> &'static str {
        match self {
            Source::QuestionReponse => "Question",
            Source::RectoVerso => "Recto",
            Source::Trou => "Texte à trous",
            Source::Cache => "Élément caché",
            Source::Definition => "Définition",
            Source::Vocabulaire => "Vocabulaire",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Carte {
    /// Hachage stable du recto et du verso normalisés (16 chiffres hexadécimaux).
    pub id: String,
    pub recto: String,
    pub verso: String,
    pub source: Source,
    /// Numéro de page (à partir de 1), 0 hors document.
    pub page: usize,
}

impl Carte {
    pub fn new(recto: &str, verso: &str, source: Source, page: usize) -> Self {
        let (recto, verso) = (recto.trim().to_string(), verso.trim().to_string());
        Self {
            id: identifiant(&recto, &verso),
            recto,
            verso,
            source,
            page,
        }
    }
}

/// Minuscules, espaces (y compris insécables) réduits à un seul.
pub fn normaliser(s: &str) -> String {
    s.split(|c: char| c.is_whitespace() || c == '\u{a0}' || c == '\u{202f}')
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// FNV-1a 64 bits : stable d'une version à l'autre (contrairement à `DefaultHasher`).
fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

pub fn identifiant(recto: &str, verso: &str) -> String {
    let s = format!("{}\u{1f}{}", normaliser(recto), normaliser(verso));
    format!("{:016x}", fnv1a(s.as_bytes()))
}

/// Texte affiché sans balisage léger, puces « - » rendues en « • ».
pub fn texte_affiche(raw: &str) -> String {
    crate::text::display_text(raw).0.trim().to_string()
}

/// Texte affiché et plages (en octets de ce texte) des passages surlignés.
fn texte_et_surlignes(raw: &str) -> (String, Vec<(usize, usize)>) {
    let mut s = String::with_capacity(raw.len());
    let mut plages: Vec<(usize, usize)> = Vec::new();
    for seg in crate::text::parse(raw) {
        if let crate::text::Seg::Text { range, style } = seg {
            let debut = s.len();
            s.push_str(&raw[range]);
            if style.highlight {
                // « ==**mot**== » donne plusieurs morceaux contigus : on les réunit.
                match plages.last_mut() {
                    Some(p) if p.1 == debut => p.1 = s.len(),
                    _ => plages.push((debut, s.len())),
                }
            }
        }
    }
    (s, plages)
}

fn sans_accents(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'à' | 'â' | 'ä' | 'À' | 'Â' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            c => c.to_ascii_lowercase(),
        })
        .collect()
}

fn etiquette(e: &Element) -> Option<String> {
    match &e.kind {
        Kind::Text(t) => t
            .label
            .as_deref()
            .map(|l| sans_accents(l.trim().trim_end_matches(':').trim()))
            .filter(|l| !l.is_empty()),
        _ => None,
    }
}

fn est_question(e: &Element) -> bool {
    etiquette(e).is_some_and(|l| l.starts_with("question"))
}

fn est_reponse(e: &Element) -> bool {
    etiquette(e).is_some_and(|l| {
        l.starts_with("reponse") || l.starts_with("solution") || l.starts_with("correction")
    })
}

fn texte_brut(e: &Element) -> Option<&str> {
    match &e.kind {
        Kind::Text(t) => Some(&t.text),
        _ => None,
    }
}

/// Texte d'exemple d'un encadré tout juste posé : pas encore une vraie carte.
fn est_exemple(raw: &str) -> bool {
    let raw = raw.trim();
    raw.is_empty() || crate::ui::presets::BOXES.iter().any(|b| b.sample == raw)
}

/// Ce que montre le verso d'un élément caché.
fn contenu(e: &Element) -> Option<String> {
    match &e.kind {
        Kind::Text(t) if !est_exemple(&t.text) => {
            Some(texte_affiche(&t.text)).filter(|s| !s.is_empty())
        }
        Kind::Math(m) if !m.src.trim().is_empty() => Some(m.src.trim().to_string()),
        _ => None,
    }
}

fn sans_puce(l: &str) -> &str {
    let l = l.trim();
    for p in ["• ", "- ", "* ", "– "] {
        if let Some(r) = l.strip_prefix(p) {
            return r.trim_start();
        }
    }
    l
}

/// « recto | verso » ou « recto<TAB>verso ». Un seul « | » pour ne pas prendre une valeur
/// absolue |x| pour un séparateur.
fn ligne_recto_verso(l: &str) -> Option<(String, String)> {
    let l = sans_puce(l);
    let (a, b) = if let Some(ab) = l.split_once('\t') {
        ab
    } else if l.matches('|').count() == 1 {
        l.split_once('|')?
    } else {
        return None;
    };
    let (a, b) = (a.trim(), b.trim());
    (!a.is_empty()
        && !b.is_empty()
        && a.chars().count() <= COTE_MAX
        && b.chars().count() <= COTE_MAX)
        .then(|| (a.to_string(), b.to_string()))
}

/// Cartes à trous d'un bloc : une carte par passage surligné, avec sa ligne pour contexte.
fn cartes_trous(raw: &str, page: usize) -> Vec<Carte> {
    let (s, plages) = texte_et_surlignes(raw);
    let mut out = Vec::new();
    for &(a, b) in &plages {
        let reponse = s[a..b].trim();
        if reponse.is_empty() {
            continue;
        }
        let debut = s[..a].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let fin = s[b..].find('\n').map(|i| b + i).unwrap_or(s.len());
        let recto = format!("{}[ … ]{}", &s[debut..a], &s[b..fin]);
        let recto = crate::text::display_text(sans_puce(&recto)).0;
        out.push(Carte::new(&recto, reponse, Source::Trou, page));
    }
    out
}

/// Ordre de lecture : par bandes horizontales de 8 px, puis de gauche à droite.
fn ordre_lecture(elements: &[Element]) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..elements.len()).collect();
    let cle = |e: &Element| {
        let r = e.rect();
        ((r.min.y / 8.0).floor() as i64, r.min.x.round() as i64)
    };
    idx.sort_by_key(|&i| cle(&elements[i]));
    idx
}

/// Fabrique les cartes d'un document. Sans doublon (même identifiant).
pub fn extraire_cartes(doc: &Document) -> Vec<Carte> {
    let mut cartes = Vec::new();
    for (pi, page) in doc.pages.iter().enumerate() {
        cartes.extend(cartes_page(&page.elements, pi + 1, &doc.title));
    }
    let mut vus = HashSet::new();
    cartes.retain(|c| vus.insert(c.id.clone()));
    cartes
}

fn cartes_page(els: &[Element], page: usize, titre: &str) -> Vec<Carte> {
    let ordre = ordre_lecture(els);
    let mut pris = vec![false; els.len()];
    let mut out = Vec::new();

    // 1. Encadrés Question puis Réponse.
    for (k, &qi) in ordre.iter().enumerate() {
        if pris[qi] || !est_question(&els[qi]) {
            continue;
        }
        let Some(q) = texte_brut(&els[qi])
            .filter(|t| !est_exemple(t))
            .map(texte_affiche)
        else {
            continue;
        };
        let suite = ordre[k + 1..]
            .iter()
            .copied()
            .take_while(|&i| !est_question(&els[i]));
        let Some(ri) = suite.filter(|&i| !pris[i] && est_reponse(&els[i])).next() else {
            continue;
        };
        let Some(r) = contenu(&els[ri]) else { continue };
        if !q.is_empty() {
            out.push(Carte::new(&q, &r, Source::QuestionReponse, page));
            pris[qi] = true;
            pris[ri] = true;
        }
    }

    // 2. Trous, 3. lignes recto | verso, 4. définitions « terme : définition ».
    for &i in &ordre {
        let e = &els[i];
        if pris[i] || e.mask {
            continue;
        }
        let Some(raw) = texte_brut(e) else { continue };
        if e.cloze && e.has_highlights() {
            out.extend(cartes_trous(raw, page));
            pris[i] = true;
            continue;
        }
        if e.quiz || est_exemple(raw) {
            continue;
        }
        let texte = texte_affiche(raw);
        let lignes: Vec<_> = texte.lines().filter_map(ligne_recto_verso).collect();
        if !lignes.is_empty() {
            for (a, b) in lignes {
                out.push(Carte::new(&a, &b, Source::RectoVerso, page));
            }
            pris[i] = true;
            continue;
        }
        if etiquette(e).is_some_and(|l| l.starts_with("definition")) {
            let (premiere, reste) = texte.split_once('\n').unwrap_or((&texte, ""));
            let coupe = premiere
                .split_once(" : ")
                .or_else(|| premiere.split_once(" — "))
                .or_else(|| premiere.split_once(": "));
            if let Some((terme, def)) = coupe {
                let terme = sans_puce(terme);
                let def = format!("{}\n{}", def.trim(), reste.trim());
                if !terme.is_empty() && terme.chars().count() <= 60 && !def.trim().is_empty() {
                    out.push(Carte::new(terme, def.trim(), Source::Definition, page));
                    pris[i] = true;
                }
            }
        }
    }

    // 5. Éléments cachés : la question est le texte qui les précède.
    for (k, &ai) in ordre.iter().enumerate() {
        let a = &els[ai];
        if pris[ai] || !a.quiz || a.mask {
            continue;
        }
        let Some(verso) = contenu(a) else { continue };
        let candidat = |i: usize| -> Option<String> {
            let e = &els[i];
            if e.quiz || e.mask || i == ai {
                return None;
            }
            let t = texte_affiche(texte_brut(e)?);
            (!t.is_empty() && t.chars().count() <= QUESTION_MAX).then_some(t)
        };
        let precedents = || ordre[..k].iter().rev().copied();
        // a) Même groupe (lignes des fiches de notes : question à gauche ou au-dessus).
        let mut recto = a.group.and_then(|g| {
            precedents()
                .filter(|&i| els[i].group == Some(g))
                .find_map(candidat)
        });
        // b) Le texte posé juste au-dessus, s'il est proche et en vis-à-vis.
        if recto.is_none() {
            let ra = a.rect();
            recto = precedents()
                .find(|&i| {
                    let r = els[i].rect();
                    texte_brut(&els[i]).is_some()
                        && !els[i].quiz
                        && r.max.y <= ra.min.y + 4.0
                        && ra.min.y - r.max.y < 90.0
                        && r.max.x > ra.min.x
                        && r.min.x < ra.max.x
                })
                .and_then(candidat);
        }
        // c) L'étiquette de l'encadré (« À retenir »), avec le titre de la fiche.
        if recto.is_none() {
            if let Kind::Text(t) = &a.kind {
                if let Some(l) = t.label.as_deref().map(str::trim).filter(|l| !l.is_empty()) {
                    recto = Some(if titre.trim().is_empty() {
                        l.to_string()
                    } else {
                        format!("{l} — {}", titre.trim())
                    });
                }
            }
        }
        if let Some(r) = recto {
            out.push(Carte::new(&r, &verso, Source::Cache, page));
            pris[ai] = true;
        }
    }
    out
}

/// Cartes d'une liste de vocabulaire (mot → traduction).
pub fn cartes_vocab(v: &crate::langues::Vocab) -> Vec<Carte> {
    v.paires
        .iter()
        .map(|(a, b)| Carte::new(a, b, Source::Vocabulaire, 0))
        .collect()
}

// ---------- Dates (la crate `time` est compilée sans serde : « AAAA-MM-JJ ») ----------

pub fn aujourdhui() -> Date {
    time::OffsetDateTime::now_local()
        .unwrap_or_else(|_| time::OffsetDateTime::now_utc())
        .date()
}

pub fn date_texte(d: Date) -> String {
    format!("{:04}-{:02}-{:02}", d.year(), d.month() as u8, d.day())
}

pub fn lire_date(s: &str) -> Option<Date> {
    let mut it = s.trim().splitn(3, '-');
    let y: i32 = it.next()?.parse().ok()?;
    let m: u8 = it.next()?.parse().ok()?;
    let d: u8 = it.next()?.parse().ok()?;
    Date::from_calendar_date(y, Month::try_from(m).ok()?, d).ok()
}

fn plus_jours(d: Date, n: u32) -> Date {
    d.checked_add(time::Duration::days(n as i64)).unwrap_or(d)
}

/// « aujourd'hui », « demain », « dans 4 j ».
pub fn dans(jours: u32) -> String {
    match jours {
        0 => "aujourd'hui".into(),
        1 => "demain".into(),
        n => format!("dans {n} j"),
    }
}

mod jour {
    use serde::{de::Error, Deserialize, Deserializer, Serializer};
    use time::Date;
    pub fn serialize<S: Serializer>(d: &Date, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&super::date_texte(*d))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Date, D::Error> {
        let s = String::deserialize(d)?;
        super::lire_date(&s).ok_or_else(|| D::Error::custom(format!("date invalide : {s}")))
    }
}

mod jour_option {
    use serde::{de::Error, Deserialize, Deserializer, Serializer};
    use time::Date;
    pub fn serialize<S: Serializer>(d: &Option<Date>, s: S) -> Result<S::Ok, S::Error> {
        match d {
            Some(d) => s.serialize_some(&super::date_texte(*d)),
            None => s.serialize_none(),
        }
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Date>, D::Error> {
        match Option::<String>::deserialize(d)? {
            Some(s) => super::lire_date(&s)
                .map(Some)
                .ok_or_else(|| D::Error::custom(format!("date invalide : {s}"))),
            None => Ok(None),
        }
    }
}

mod jours {
    use serde::{Deserialize, Deserializer, Serializer};
    use std::collections::BTreeSet;
    use time::Date;
    pub fn serialize<S: Serializer>(d: &BTreeSet<Date>, s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(d.iter().map(|d| super::date_texte(*d)))
    }
    /// Une date illisible est ignorée plutôt que de perdre tout le paquet.
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<BTreeSet<Date>, D::Error> {
        Ok(Vec::<String>::deserialize(d)?
            .iter()
            .filter_map(|s| super::lire_date(s))
            .collect())
    }
}

// ---------- Progression ----------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Note {
    Rate,
    Difficile,
    Bien,
    Facile,
}

impl Note {
    pub const TOUTES: [Note; 4] = [Note::Rate, Note::Difficile, Note::Bien, Note::Facile];
    pub fn label(self) -> &'static str {
        match self {
            Note::Rate => "Raté",
            Note::Difficile => "Difficile",
            Note::Bien => "Bien",
            Note::Facile => "Facile",
        }
    }
    pub fn reussie(self) -> bool {
        self != Note::Rate
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Progression {
    /// 1 à 5.
    pub boite: u8,
    #[serde(with = "jour")]
    pub prochaine: Date,
    #[serde(default)]
    pub reussites: u32,
    #[serde(default)]
    pub echecs: u32,
    #[serde(default, with = "jour_option", skip_serializing_if = "Option::is_none")]
    pub derniere: Option<Date>,
    /// Jour où la carte a été vue pour la première fois (quota de nouvelles cartes).
    #[serde(with = "jour")]
    pub premiere: Date,
}

/// Boîte et délai (en jours) après une réponse, en partant de la boîte `boite` (0 = nouvelle).
pub fn apres(boite: u8, note: Note) -> (u8, u32) {
    let b = boite.min(NB_BOITES);
    let nouvelle = match note {
        Note::Rate => 1,
        Note::Difficile => b.max(1),
        Note::Bien => b + 1,
        Note::Facile => b + 2,
    }
    .clamp(1, NB_BOITES);
    (nouvelle, INTERVALLES[nouvelle as usize - 1])
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Paquet {
    /// Titre de la fiche au dernier passage (pour s'y retrouver dans le fichier).
    pub titre: String,
    pub cartes: BTreeMap<String, Progression>,
    /// Jours où au moins une carte a été révisée (série de jours consécutifs).
    #[serde(with = "jours")]
    pub jours: BTreeSet<Date>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stats {
    /// Cartes du document dans chaque boîte (1 à 5).
    pub par_boite: [usize; 5],
    /// Jamais vues.
    pub nouvelles: usize,
    /// Déjà vues et dues aujourd'hui (ou en retard).
    pub dues: usize,
    /// Jours consécutifs de révision, jusqu'à aujourd'hui (ou hier si pas encore révisé).
    pub serie: u32,
    /// Réussites / réponses, None sans aucune réponse.
    pub taux_reussite: Option<f32>,
    /// Prochaine date de révision après aujourd'hui.
    pub prochaine: Option<Date>,
}

impl Paquet {
    /// Délai qu'aurait la carte avec cette note (pour l'afficher sur les boutons).
    pub fn intervalle(&self, id: &str, note: Note) -> u32 {
        apres(self.cartes.get(id).map_or(0, |p| p.boite), note).1
    }

    pub fn repondre(&mut self, id: &str, note: Note, aujourdhui: Date) {
        let p = self.cartes.entry(id.to_string()).or_insert(Progression {
            boite: 0,
            prochaine: aujourdhui,
            reussites: 0,
            echecs: 0,
            derniere: None,
            premiere: aujourdhui,
        });
        let (boite, jours) = apres(p.boite, note);
        p.boite = boite;
        p.prochaine = plus_jours(aujourdhui, jours);
        p.derniere = Some(aujourdhui);
        if note.reussie() {
            p.reussites += 1;
        } else {
            p.echecs += 1;
        }
        self.jours.insert(aujourdhui);
    }

    /// Cartes à revoir aujourd'hui (indices dans `cartes`) : d'abord les cartes dues, des plus
    /// fragiles (boîte basse, en retard) aux plus solides, puis des nouvelles cartes dans la
    /// limite de `nouvelles_max` par jour (celles déjà introduites aujourd'hui comptent).
    pub fn a_reviser(&self, cartes: &[Carte], aujourdhui: Date, nouvelles_max: u32) -> Vec<usize> {
        let mut dues: Vec<(u8, Date, usize)> = Vec::new();
        let mut nouvelles = Vec::new();
        for (i, c) in cartes.iter().enumerate() {
            match self.cartes.get(&c.id) {
                Some(p) if p.prochaine <= aujourdhui => dues.push((p.boite, p.prochaine, i)),
                Some(_) => {}
                None => nouvelles.push(i),
            }
        }
        dues.sort();
        let deja = self
            .cartes
            .values()
            .filter(|p| p.premiere == aujourdhui)
            .count() as u32;
        let reste = nouvelles_max.saturating_sub(deja) as usize;
        dues.into_iter()
            .map(|d| d.2)
            .chain(nouvelles.into_iter().take(reste))
            .collect()
    }

    pub fn stats(&self, cartes: &[Carte], aujourdhui: Date) -> Stats {
        let mut s = Stats::default();
        let (mut ok, mut total) = (0u32, 0u32);
        for c in cartes {
            match self.cartes.get(&c.id) {
                Some(p) => {
                    s.par_boite[p.boite.clamp(1, NB_BOITES) as usize - 1] += 1;
                    if p.prochaine <= aujourdhui {
                        s.dues += 1;
                    } else if s.prochaine.is_none_or(|d| p.prochaine < d) {
                        s.prochaine = Some(p.prochaine);
                    }
                    ok += p.reussites;
                    total += p.reussites + p.echecs;
                }
                None => s.nouvelles += 1,
            }
        }
        s.taux_reussite = (total > 0).then(|| ok as f32 / total as f32);
        s.serie = serie(&self.jours, aujourdhui);
        s
    }
}

/// Jours consécutifs révisés se terminant aujourd'hui, ou hier (la série n'est pas encore
/// perdue tant que la journée n'est pas finie).
pub fn serie(jours: &BTreeSet<Date>, aujourdhui: Date) -> u32 {
    let mut d = if jours.contains(&aujourdhui) {
        aujourdhui
    } else {
        match aujourdhui.previous_day() {
            Some(h) if jours.contains(&h) => h,
            _ => return 0,
        }
    };
    let mut n = 0;
    while jours.contains(&d) {
        n += 1;
        match d.previous_day() {
            Some(p) => d = p,
            None => break,
        }
    }
    n
}

// ---------- Fichier de progression ----------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Revision {
    pub version: u32,
    pub nouvelles_par_jour: u32,
    pub paquets: BTreeMap<String, Paquet>,
}

impl Default for Revision {
    fn default() -> Self {
        Self {
            version: VERSION,
            nouvelles_par_jour: NOUVELLES_PAR_JOUR,
            paquets: BTreeMap::new(),
        }
    }
}

/// Clé du paquet d'un document : son chemin s'il est enregistré, sinon son titre.
pub fn cle_document(doc: &Document, chemin: Option<&Path>) -> String {
    match chemin {
        Some(p) => {
            let p = std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
            let s = p.to_string_lossy().replace('\\', "/");
            format!(
                "fichier:{}",
                if cfg!(windows) { s.to_lowercase() } else { s }
            )
        }
        None => format!("titre:{}", normaliser(&doc.title)),
    }
}

pub fn chemin_fichier() -> PathBuf {
    crate::storage::data_dir().join(FICHIER)
}

impl Revision {
    pub fn charger() -> Self {
        Self::charger_depuis(&chemin_fichier())
    }

    /// Fichier absent ou corrompu : état vide (le fichier abîmé sera remplacé au prochain
    /// enregistrement).
    pub fn charger_depuis(chemin: &Path) -> Self {
        std::fs::read_to_string(chemin)
            .ok()
            .and_then(|s| Self::depuis_json(&s))
            .unwrap_or_default()
    }

    pub fn depuis_json(s: &str) -> Option<Self> {
        let mut r: Self = serde_json::from_str(s).ok()?;
        if r.nouvelles_par_jour == 0 {
            r.nouvelles_par_jour = NOUVELLES_PAR_JOUR;
        }
        Some(r)
    }

    pub fn vers_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_else(|_| "{}".into())
    }

    pub fn enregistrer(&self) -> Result<(), String> {
        self.enregistrer_vers(&chemin_fichier())
    }

    pub fn enregistrer_vers(&self, chemin: &Path) -> Result<(), String> {
        crate::storage::write_atomic(chemin, self.vers_json().as_bytes())
    }

    /// Le paquet d'une fiche, créé au besoin. Une carte inconnue du paquet mais suivie dans un
    /// autre (fiche renommée ou déplacée) y reprend sa progression.
    pub fn preparer(&mut self, cle: &str, titre: &str, cartes: &[Carte]) -> &mut Paquet {
        let manquantes: Vec<&str> = match self.paquets.get(cle) {
            Some(p) => cartes
                .iter()
                .filter(|c| !p.cartes.contains_key(&c.id))
                .map(|c| c.id.as_str())
                .collect(),
            None => cartes.iter().map(|c| c.id.as_str()).collect(),
        };
        let mut reprises = Vec::new();
        let mut jours = BTreeSet::new();
        for id in manquantes {
            let trouvee = self
                .paquets
                .iter()
                .filter(|(k, _)| k.as_str() != cle)
                .find_map(|(_, p)| p.cartes.get(id).map(|pr| (pr.clone(), p)));
            if let Some((pr, p)) = trouvee {
                reprises.push((id.to_string(), pr));
                jours.extend(p.jours.iter().copied());
            }
        }
        let p = self.paquets.entry(cle.to_string()).or_default();
        p.titre = titre.to_string();
        p.cartes.extend(reprises);
        p.jours.extend(jours);
        p
    }

    /// Série de jours consécutifs, toutes fiches confondues.
    pub fn serie_globale(&self, aujourdhui: Date) -> u32 {
        let tous: BTreeSet<Date> = self
            .paquets
            .values()
            .flat_map(|p| p.jours.iter().copied())
            .collect();
        serie(&tous, aujourdhui)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Rgba, TextProps};

    fn jour(s: &str) -> Date {
        lire_date(s).unwrap()
    }

    fn texte(x: f32, y: f32, s: &str) -> Element {
        Element::new(
            x,
            y,
            300.0,
            40.0,
            Kind::Text(TextProps::new(s, "Montserrat", 16.0, Rgba::hex(0))),
        )
    }

    fn encadre(y: f32, label: &str, s: &str) -> Element {
        let mut e = texte(40.0, y, s);
        if let Kind::Text(t) = &mut e.kind {
            t.label = Some(label.into());
        }
        e
    }

    fn doc_exemple() -> Document {
        let mut d = Document::new("Les fractions", 794.0, 1123.0);
        let els = &mut d.pages[0].elements;
        els.push(texte(40.0, 20.0, "Les fractions"));
        els.push(encadre(100.0, "Question", "Que vaut **1/2 + 1/4** ?"));
        let mut r = encadre(160.0, "Réponse", "==3/4==");
        r.quiz = true;
        els.push(r);
        els.push(texte(40.0, 260.0, "- numérateur | le nombre du haut\n- dénominateur | le nombre du bas\nUne ligne sans séparateur"));
        let mut trou = texte(
            40.0,
            360.0,
            "La ==comparaison== utilise un outil.\nLa ==métaphore== n'en a pas.",
        );
        trou.cloze = true;
        trou.quiz = true;
        els.push(trou);
        d
    }

    #[test]
    fn extraction_qr_recto_verso_trous() {
        let cartes = extraire_cartes(&doc_exemple());
        let qr: Vec<_> = cartes
            .iter()
            .filter(|c| c.source == Source::QuestionReponse)
            .collect();
        assert_eq!(qr.len(), 1);
        assert_eq!(qr[0].recto, "Que vaut 1/2 + 1/4 ?");
        assert_eq!(qr[0].verso, "3/4");
        let rv: Vec<_> = cartes
            .iter()
            .filter(|c| c.source == Source::RectoVerso)
            .collect();
        assert_eq!(rv.len(), 2);
        assert_eq!(
            (rv[0].recto.as_str(), rv[0].verso.as_str()),
            ("numérateur", "le nombre du haut")
        );
        let trous: Vec<_> = cartes.iter().filter(|c| c.source == Source::Trou).collect();
        assert_eq!(trous.len(), 2);
        assert_eq!(trous[0].recto, "La [ … ] utilise un outil.");
        assert_eq!(trous[0].verso, "comparaison");
        assert_eq!(trous[1].recto, "La [ … ] n'en a pas.");
        assert_eq!(cartes.len(), 5);
        assert!(cartes.iter().all(|c| c.page == 1));
    }

    #[test]
    fn element_cache_avec_question_du_groupe_ou_au_dessus() {
        let mut d = Document::new("Lewis", 794.0, 1123.0);
        let els = &mut d.pages[0].elements;
        // Ligne de fiche Cornell : question à gauche, réponse cachée à droite, même groupe.
        let mut q = texte(40.0, 100.0, "Un doublet liant ?");
        q.group = Some(7);
        let mut r = texte(300.0, 100.0, "Deux électrons **partagés**.");
        r.group = Some(7);
        r.quiz = true;
        els.push(q);
        els.push(r);
        // Titre juste au-dessus d'un bloc caché.
        els.push(texte(40.0, 300.0, "La formule de l'eau"));
        let mut f = texte(40.0, 350.0, "H₂O");
        f.quiz = true;
        els.push(f);
        // Encadré caché isolé : son étiquette sert de question.
        let mut recap = encadre(800.0, "À retenir", "Un trait = deux électrons.");
        recap.quiz = true;
        els.push(recap);
        let cartes = extraire_cartes(&d);
        assert_eq!(cartes.len(), 3, "{cartes:?}");
        assert_eq!(
            (cartes[0].recto.as_str(), cartes[0].verso.as_str()),
            ("Un doublet liant ?", "Deux électrons partagés.")
        );
        assert_eq!(
            (cartes[1].recto.as_str(), cartes[1].verso.as_str()),
            ("La formule de l'eau", "H₂O")
        );
        assert_eq!(cartes[2].recto, "À retenir — Lewis");
        assert!(cartes.iter().all(|c| c.source == Source::Cache));
    }

    #[test]
    fn definition_et_exemples_ignores() {
        let mut d = Document::new("", 794.0, 1123.0);
        d.pages[0].elements.push(encadre(
            10.0,
            "Définition",
            "Un **atome** : la plus petite partie d'un élément.",
        ));
        // Encadrés tout juste posés, avec leur texte d'exemple : pas de carte.
        for b in crate::ui::presets::BOXES {
            d.pages[0].elements.push(crate::ui::presets::boxed(b));
        }
        let cartes = extraire_cartes(&d);
        assert_eq!(cartes.len(), 1, "{cartes:?}");
        assert_eq!(cartes[0].recto, "Un atome");
        assert_eq!(cartes[0].verso, "la plus petite partie d'un élément.");
    }

    #[test]
    fn valeur_absolue_pas_un_separateur() {
        assert!(ligne_recto_verso("|x| = 3").is_none());
        assert!(ligne_recto_verso("a | ").is_none());
        assert_eq!(
            ligne_recto_verso("dog\tchien"),
            Some(("dog".into(), "chien".into()))
        );
    }

    #[test]
    fn identifiants_stables() {
        let a = extraire_cartes(&doc_exemple());
        let b = extraire_cartes(&doc_exemple());
        assert_eq!(
            a.iter().map(|c| &c.id).collect::<Vec<_>>(),
            b.iter().map(|c| &c.id).collect::<Vec<_>>()
        );
        // Indépendant de la mise en forme et des espaces, sensible au contenu.
        assert_eq!(
            identifiant("Que vaut  X ?", "3"),
            identifiant("que vaut x ?", " 3 ")
        );
        assert_ne!(identifiant("a", "b"), identifiant("b", "a"));
        // Valeur figée : un changement d'algorithme ferait perdre les progressions.
        assert_eq!(
            identifiant("", ""),
            format!("{:016x}", fnv1a("\u{1f}".as_bytes()))
        );
        assert_eq!(fnv1a(b"a"), 0xaf63dc4c8601ec8c);
        let ids: HashSet<_> = a.iter().map(|c| &c.id).collect();
        assert_eq!(ids.len(), a.len());
    }

    #[test]
    fn progression_des_boites() {
        let j = jour("2026-03-01");
        let mut p = Paquet::default();
        assert_eq!(p.intervalle("c", Note::Bien), 1);
        p.repondre("c", Note::Bien, j);
        assert_eq!(p.cartes["c"].boite, 1);
        assert_eq!(p.cartes["c"].prochaine, jour("2026-03-02"));
        p.repondre("c", Note::Bien, jour("2026-03-02"));
        assert_eq!(p.cartes["c"].boite, 2);
        assert_eq!(p.cartes["c"].prochaine, jour("2026-03-04"));
        assert_eq!(p.intervalle("c", Note::Facile), 8);
        p.repondre("c", Note::Facile, jour("2026-03-04"));
        assert_eq!(p.cartes["c"].boite, 4);
        p.repondre("c", Note::Difficile, jour("2026-03-12"));
        assert_eq!(p.cartes["c"].boite, 4);
        assert_eq!(p.cartes["c"].prochaine, jour("2026-03-20"));
        p.repondre("c", Note::Facile, jour("2026-03-20"));
        p.repondre("c", Note::Bien, jour("2026-04-05"));
        assert_eq!(p.cartes["c"].boite, 5, "la boîte 5 est le plafond");
        assert_eq!(p.cartes["c"].reussites, 6);
    }

    #[test]
    fn echec_retour_en_boite_1() {
        let mut p = Paquet::default();
        let j = jour("2026-03-01");
        p.repondre("c", Note::Facile, j);
        p.repondre("c", Note::Facile, jour("2026-03-03"));
        assert_eq!(p.cartes["c"].boite, 4);
        p.repondre("c", Note::Rate, jour("2026-03-11"));
        let pr = &p.cartes["c"];
        assert_eq!(pr.boite, 1);
        assert_eq!(pr.prochaine, jour("2026-03-12"));
        assert_eq!((pr.reussites, pr.echecs), (2, 1));
        assert_eq!(pr.derniere, Some(jour("2026-03-11")));
        assert_eq!(pr.premiere, j);
    }

    #[test]
    fn cartes_dues_et_limite_des_nouvelles() {
        let cartes: Vec<Carte> = (0..10)
            .map(|i| Carte::new(&format!("q{i}"), "r", Source::RectoVerso, 1))
            .collect();
        let j = jour("2026-03-10");
        let mut p = Paquet::default();
        // Carte 0 vue il y a longtemps (boîte 2, due), carte 1 pas encore due, carte 2 en boîte 1 due.
        p.repondre(&cartes[0].id, Note::Facile, jour("2026-03-01"));
        p.repondre(&cartes[1].id, Note::Bien, j);
        p.repondre(&cartes[2].id, Note::Rate, jour("2026-03-05"));
        let dues = p.a_reviser(&cartes, j, 3);
        // D'abord les dues (boîte 1 avant boîte 2), puis 3 − 1 (carte 1 introduite aujourd'hui) nouvelles.
        assert_eq!(dues, vec![2, 0, 3, 4]);
        assert_eq!(p.a_reviser(&cartes, j, 0), vec![2, 0]);
        let s = p.stats(&cartes, j);
        assert_eq!(s.par_boite, [2, 1, 0, 0, 0]);
        assert_eq!(s.nouvelles, 7);
        assert_eq!(s.dues, 2);
        assert_eq!(s.prochaine, Some(jour("2026-03-11")));
        assert_eq!(s.taux_reussite, Some(2.0 / 3.0));
    }

    #[test]
    fn serie_de_jours() {
        let mut p = Paquet::default();
        for d in ["2026-02-27", "2026-02-28", "2026-03-01", "2026-03-02"] {
            p.repondre("c", Note::Bien, jour(d));
        }
        assert_eq!(serie(&p.jours, jour("2026-03-02")), 4);
        assert_eq!(
            serie(&p.jours, jour("2026-03-03")),
            4,
            "pas encore révisé aujourd'hui"
        );
        assert_eq!(serie(&p.jours, jour("2026-03-04")), 0);
    }

    #[test]
    fn serialisation_aller_retour_et_robustesse() {
        let mut r = Revision::default();
        r.nouvelles_par_jour = 12;
        let cartes = extraire_cartes(&doc_exemple());
        let p = r.preparer("titre:les fractions", "Les fractions", &cartes);
        p.repondre(&cartes[0].id, Note::Bien, jour("2026-12-20"));
        p.repondre(&cartes[1].id, Note::Rate, jour("2026-12-21"));
        let json = r.vers_json();
        assert!(json.contains("\"2026-12-21\""));
        assert_eq!(Revision::depuis_json(&json), Some(r.clone()));

        let dir = std::env::temp_dir().join(format!("wkt-leitner-{}", std::process::id()));
        let f = dir.join(FICHIER);
        assert_eq!(
            Revision::charger_depuis(&f),
            Revision::default(),
            "fichier absent"
        );
        r.enregistrer_vers(&f).unwrap();
        assert_eq!(Revision::charger_depuis(&f), r);
        assert!(!dir.join(format!("{FICHIER}.tmp")).exists());
        std::fs::write(&f, "{ pas du json").unwrap();
        assert_eq!(
            Revision::charger_depuis(&f),
            Revision::default(),
            "fichier corrompu"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn progression_reprise_apres_renommage() {
        let cartes = extraire_cartes(&doc_exemple());
        let mut r = Revision::default();
        r.preparer("titre:les fractions", "Les fractions", &cartes)
            .repondre(&cartes[0].id, Note::Facile, jour("2026-12-20"));
        let p = r.preparer("fichier:c:/cours/fractions.wkt", "Fractions", &cartes);
        assert_eq!(p.cartes[&cartes[0].id].boite, 2);
        assert!(p.jours.contains(&jour("2026-12-20")));
    }

    #[test]
    fn dates_texte() {
        assert_eq!(date_texte(jour("2026-01-05")), "2026-01-05");
        assert!(lire_date("2026-02-30").is_none());
        assert!(lire_date("n'importe quoi").is_none());
        assert_eq!(dans(4), "dans 4 j");
    }
}
