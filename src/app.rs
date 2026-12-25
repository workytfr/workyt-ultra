//! L'application : écran d'accueil, éditeur, fichiers, export, réglages.

use crate::art::ArtCache;
use crate::editor::{Editor, Review};
use crate::export::{self, Format, Shared, Status};
use crate::fonts::{self, FontBook};
use crate::model::*;
use crate::storage::{self, Recent, Settings};
use crate::templates::TEMPLATES;
use crate::ui::side::{self, SideState};
use crate::ui::{proof, props, widgets, Action};
use crate::{lang, motion, theme};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use egui::{pos2, vec2, Align2, Color32, Id, Key, Modifiers, RichText, Ui};
use egui_phosphor::regular as ph;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const ICON_SVG: &str = include_str!("../assets/brand/workyt-ultra-icon.svg");
mod header;
const AUTOSAVE_EVERY: f64 = 20.0;

struct Toast {
    text: String,
    icon: &'static str,
    born: f64,
    ttl: f64,
}

#[derive(Clone)]
enum Dialog {
    Credits,
    Settings,
    /// Des modifications ne sont pas enregistrées : que faire avant `then` ?
    Unsaved(Then),
}

#[derive(Clone)]
enum Then {
    Run(Action),
    Home,
    Quit,
}

pub struct App {
    home: bool,
    ed: Editor,
    art: ArtCache,
    fontbook: FontBook,
    side: SideState,
    proof_open: bool,
    settings: Settings,
    recents: Vec<Recent>,
    has_autosave: bool,
    last_autosave: f64,
    export: Shared,
    toasts: Vec<Toast>,
    dialog: Option<Dialog>,
    allow_close: bool,
    window_title: String,
    perf: Option<Perf>,
    /// Démo : capture de la fenêtre rendue par l'app elle-même (chemin, demandée ?).
    shot: Option<(PathBuf, bool)>,
    ai_setup: Option<crate::ui::ai::Setup>,
    /// Éditeur de formules ouvert.
    math: Option<crate::ui::math::Session>,
    /// Démo : formules à poser à la première image (les polices doivent être prêtes).
    demo_formulas: bool,
    /// Carte sélectionnée à l'image précédente (pour ouvrir son panneau une seule fois).
    last_map_sel: Option<u64>,
    demo_map: Option<String>,
    /// Circuit, programme ou frise sélectionné à l'image précédente (même rôle).
    last_block_sel: Option<u64>,
    /// Démo : éléments à insérer, (« circuit » | « code » | « frise », exemple).
    demo_blocks: Vec<(String, String)>,
    /// Démo : aperçu du graphique d'une formule (et insertion avec « graphinsert »).
    demo_graph: Option<(String, bool)>,
    demo_place: Option<String>,
    /// Démo : zoom de la page, centré sur l'élément sélectionné (« zoom=0.9 »).
    demo_zoom: Option<f32>,
    /// Démo : export automatique (PNG ou PDF selon l'extension), puis fermeture.
    demo_export: Option<(PathBuf, bool)>,
    /// Cours, fiches et forum de Workyt.
    hub: crate::ui::hub::Hub,
    ctx: egui::Context,
    /// Démo : actions jouées une fois les polices prêtes.
    demo_actions: Vec<Action>,
    /// Mode Document : onglet du ruban, et nombre de mots (recalculé quand le texte change).
    ribbon_tab: crate::ui::ribbon::RTab,
    /// Révision espacée (boîtes de Leitner).
    leitner: crate::ui::leitner::Etat,
    /// Mise à jour depuis les versions publiées sur GitHub.
    maj: crate::ui::maj::Maj,
    words: (u64, usize),
}

/// Mesure du temps de calcul de chaque image (mode `stress`).
#[derive(Default)]
struct Perf {
    frames: Vec<f64>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = &cc.egui_ctx;
        egui_extras::install_image_loaders(ctx);
        theme::apply(ctx);
        let fontbook = FontBook::install(ctx);
        fonts::scan_system(ctx.clone());
        lang::load_async(ctx.clone(), storage::personal_dictionary());
        let settings = storage::load_settings();
        motion::set_reduced(settings.reduced_motion);
        ctx.set_zoom_factor(settings.ui_scale.clamp(0.75, 2.0));
        let mut ed = Editor::new((TEMPLATES[0].build)(), None);
        ed.spell = settings.spellcheck;
        ed.grammar = settings.grammar;

        let mut app = Self {
            home: true,
            ed,
            art: ArtCache::default(),
            fontbook,
            side: SideState::default(),
            proof_open: false,
            ribbon_tab: Default::default(),
            leitner: Default::default(),
            maj: Default::default(),
            words: (u64::MAX, 0),
            settings,
            recents: storage::recents(),
            has_autosave: storage::read_autosave().is_some(),
            last_autosave: 0.0,
            export: Arc::new(Mutex::new(Status::Idle)),
            toasts: Vec::new(),
            dialog: None,
            allow_close: false,
            window_title: String::new(),
            perf: None,
            shot: None,
            ai_setup: None,
            math: None,
            demo_formulas: false,
            last_map_sel: None,
            demo_map: None,
            last_block_sel: None,
            demo_blocks: Vec::new(),
            demo_graph: None,
            demo_place: None,
            demo_zoom: None,
            demo_export: None,
            hub: Default::default(),
            ctx: ctx.clone(),
            demo_actions: Vec::new(),
        };
        app.maj.demarrer(ctx);
        if let Some(style) = crate::ui::colors::init(ctx) {
            app.side.composer.palette = style;
        }
        // Fichier passé en argument (double-clic sur un .wkt).
        if let Some(arg) = std::env::args_os().nth(1) {
            let p = PathBuf::from(arg);
            if p.exists() {
                app.open_path(&p, 0.0);
            }
        }
        // Mode démo pour les captures d'écran : WORKYT_ULTRA_DEMO=template[,proof][,review]
        if let Ok(demo) = std::env::var("WORKYT_ULTRA_DEMO") {
            let parts: Vec<&str> = demo.split(',').collect();
            if let Some(i) = TEMPLATES.iter().position(|t| t.id == parts[0]) {
                app.load_doc((TEMPLATES[i].build)(), None);
            }
            if parts.contains(&"document") {
                let painter = egui::Painter::new(
                    ctx.clone(),
                    egui::LayerId::background(),
                    egui::Rect::EVERYTHING,
                );
                app.load_doc(crate::docflow::demo(&painter), None);
                // Le curseur dans le premier paragraphe, comme si on écrivait.
                if let Some(id) = app.ed.doc.pages[0].elements.get(1).map(|e| e.id) {
                    app.ed.start_editing(id);
                    app.ed.pending_caret = Some(crate::editor::Caret::Index(40));
                }
            }
            if let Some(block) = parts.iter().find_map(|p| p.strip_prefix("bloc=")) {
                app.load_doc(crate::model::Document::new("Blocs", 794., 1123.), None);
                let palette = crate::composer::PALETTES[1].1;
                match block {
                    "graphiques" => crate::ui::diagrams::demo(&mut app.ed),
                    "tableau" => app.ed.add_composition(
                        palette.table(
                            &[
                                vec!["Pays", "Capitale"],
                                vec!["Italie", "Rome"],
                                vec!["Japon", "Tokyo"],
                            ],
                            2,
                            true,
                        ),
                        None,
                        0.,
                    ),
                    "bulles" => app.ed.add_composition(
                        palette.build(crate::composer::Block::Mind, false),
                        None,
                        0.,
                    ),
                    _ => {}
                }
            }
            if let Some(studio) = parts.iter().find_map(|p| p.strip_prefix("studio=")) {
                app.load_doc(crate::model::Document::new("Géométrie", 794., 1123.), None);
                app.side.studio = Some(match studio {
                    "courbe" => crate::ui::construction::Studio::demo_curve(),
                    s => crate::ui::construction::Studio::demo(s == "plume"),
                });
            }
            if parts.contains(&"toflow") {
                crate::docflow::to_flow(&mut app.ed.doc);
                app.side.open = false;
            }
            if let Some(t) = parts.iter().find_map(|p| p.strip_prefix("rtab=")) {
                app.ribbon_tab = match t {
                    "insert" => crate::ui::ribbon::RTab::Insert,
                    "layout" => crate::ui::ribbon::RTab::Layout,
                    "review" => crate::ui::ribbon::RTab::Review,
                    _ => crate::ui::ribbon::RTab::Home,
                };
            }
            if let Some(method) = parts.iter().find_map(|p| p.strip_prefix("fiche=")) {
                let painter = egui::Painter::new(
                    ctx.clone(),
                    egui::LayerId::background(),
                    egui::Rect::EVERYTHING,
                );
                let mut d = crate::notes::Draft {
                    hand: true,
                    ..Default::default()
                };
                if method == "cloze" {
                    d.method = crate::notes::Method::Cloze;
                    d.width = 148. * crate::model::MM;
                    d.height = 210. * crate::model::MM;
                    d.palette = crate::composer::PALETTES[1].1;
                }
                d.example();
                if let Ok(doc) = d.build(&painter) {
                    app.load_doc(doc, None);
                }
            }
            if let Some(which) = parts.iter().find_map(|part| part.strip_prefix("shape=")) {
                crate::ui::shapes::demo(&mut app.ed, &mut app.side, which);
            }
            if parts.contains(&"colors") {
                crate::ui::colors::demo(
                    ctx,
                    if parts.contains(&"notes") {
                        "notes"
                    } else {
                        "composer"
                    },
                );
            }
            if parts.contains(&"notes") {
                app.side
                    .composer
                    .notes
                    .start(&app.ed, crate::composer::PALETTES[0].1, true);
                app.side.composer.notes.draft.example();
            }
            app.proof_open = parts.contains(&"proof");
            if parts.contains(&"review") {
                app.ed.review = Some(Review::default());
            }
            if parts.contains(&"practice") {
                app.ed.start_practice();
            }
            // glisser=<k>-<to>[-lacher] : le bloc k du fil glissé devant le bloc `to`.
            if let Some(v) = parts.iter().find_map(|p| p.strip_prefix("glisser=")) {
                let n: Vec<&str> = v.split('-').collect();
                if let (Some(k), Some(to)) = (
                    n.first().and_then(|x| x.parse().ok()),
                    n.get(1).and_then(|x| x.parse().ok()),
                ) {
                    app.ed.demo_glisser = Some((k, to, n.get(2) == Some(&"lacher")));
                }
            }
            // blocs=<n> : n blocs de texte côte à côte, remplis, après le premier paragraphe.
            if let Some(n) = parts
                .iter()
                .find_map(|p| p.strip_prefix("blocs=")?.parse::<usize>().ok())
            {
                let ids: Vec<u64> = crate::docflow::order(&app.ed.doc)
                    .into_iter()
                    .map(|(p, i)| app.ed.doc.pages[p].elements[i].id)
                    .collect();
                if let Some(&id) = ids.get(1) {
                    app.ed.finish_editing(0.0);
                    app.ed.start_editing(id);
                }
                app.ed.insert_text_blocks(n, 0.0);
                let textes = [
                    "**Si Δ > 0**, l'équation a deux solutions réelles distinctes.",
                    "**Si Δ = 0**, elle a une solution double : x₀ = −b / 2a.",
                    "**Si Δ < 0**, elle n'a pas de solution réelle.",
                ];
                let first = app.ed.sel.first().copied();
                app.ed.finish_editing(0.0);
                let ids: Vec<u64> = crate::docflow::order(&app.ed.doc)
                    .into_iter()
                    .map(|(p, i)| app.ed.doc.pages[p].elements[i].id)
                    .collect();
                if let Some(k) = first.and_then(|f| ids.iter().position(|x| *x == f)) {
                    for (j, t) in textes.iter().take(n).enumerate() {
                        if let Some(crate::model::Element {
                            kind: crate::model::Kind::Text(tp),
                            ..
                        }) = ids.get(k + j).and_then(|id| app.ed.doc.get_mut(*id))
                        {
                            tp.text = t.to_string();
                        }
                    }
                }
                app.ed.sel.clear();
                app.ed.scroll_to_page(0);
            }
            // choisir=<k> : sélectionne le bloc k du fil (poignées de taille).
            if let Some(k) = parts
                .iter()
                .find_map(|p| p.strip_prefix("choisir=")?.parse::<usize>().ok())
            {
                let ids: Vec<u64> = crate::docflow::order(&app.ed.doc)
                    .into_iter()
                    .map(|(p, i)| app.ed.doc.pages[p].elements[i].id)
                    .collect();
                if let Some(&id) = ids.get(k) {
                    app.ed.finish_editing(0.0);
                    app.ed.sel = vec![id];
                }
            }
            // langues=<langue>:<verbe>[:test] (ex. langues=es:tener:test).
            if let Some(v) = parts.iter().find_map(|p| p.strip_prefix("langues=")) {
                let mut it = v.split(':');
                let l = match it.next().unwrap_or("en") {
                    "es" => crate::langues::Langue::Espagnol,
                    "de" => crate::langues::Langue::Allemand,
                    "it" => crate::langues::Langue::Italien,
                    "fr" => crate::langues::Langue::Francais,
                    "ar" => crate::langues::Langue::Arabe,
                    _ => crate::langues::Langue::Anglais,
                };
                let s = &mut app.side.langues;
                s.langue = l;
                s.verbe = it.next().unwrap_or("").replace('_', " ");
                s.vocab = if l == crate::langues::Langue::Arabe {
                    "كِتاب = livre\nقَلَم = crayon\nمَدْرَسة = école\nسَلام = paix, bonjour".into()
                } else {
                    "dog = chien\nto borrow = emprunter\nthe weather = le temps (météo)\nlibrary = bibliothèque".into()
                };
                match it.next() {
                    Some("test") => s.start_demo_test(),
                    // Le tableau inséré dans la fiche (pour voir l'arabe dans le document).
                    Some("fiche") => {
                        if let Some(c) = crate::langues::conjuguer(l, &s.verbe) {
                            let k = 1.min(c.temps.len() - 1);
                            app.ed
                                .add(crate::ui::langues::tableau(&c, &c.temps[k]), 0.0);
                            app.ed.finish_editing(0.0);
                            app.ed.sel.clear();
                        }
                    }
                    _ => {}
                }
                app.side.tab = side::Tab::Langues;
                app.side.open = true;
            }
            // science=<outil> : un exemple de l'outil posé et sélectionné, onglet Sciences ouvert.
            if let Some(outil) = parts.iter().find_map(|p| p.strip_prefix("science=")) {
                app.load_doc(crate::model::Document::new("Sciences", 794., 1123.), None);
                app.ed.add(crate::ui::sciences::demo(outil), 0.0);
                app.side.tab = side::Tab::Sciences;
                app.side.open = true;
                if parts.contains(&"donnees") {
                    ctx.data_mut(|d| {
                        d.insert_temp(egui::Id::new("graphique-donnees-fenetre"), true)
                    });
                }
            }
            app.demo_zoom = parts
                .iter()
                .find_map(|p| p.strip_prefix("zoom=")?.parse::<f32>().ok());
            if parts.contains(&"leitner") {
                crate::ui::leitner::ouvrir(&mut app.leitner, &app.ed.doc);
            }
            if let Some(tab) = parts.iter().find_map(|p| p.strip_prefix("tab=")) {
                app.side.tab = match tab {
                    "composer" => side::Tab::Composer,
                    "templates" => side::Tab::Templates,
                    "shapes" => side::Tab::Shapes,
                    "stickers" => side::Tab::Stickers,
                    "workyt" => side::Tab::Workyt,
                    "page" => side::Tab::Page,
                    "layers" => side::Tab::Layers,
                    "ia" => side::Tab::Ai,
                    "ia-style" => {
                        app.side.ai.open_design();
                        side::Tab::Ai
                    }
                    "sources" => side::Tab::Sources,
                    "formules" => side::Tab::Formulas,
                    "cartes" => side::Tab::Maps,
                    "circuits" => side::Tab::Circuits,
                    "sciences" => side::Tab::Sciences,
                    "code" => side::Tab::Code,
                    "frises" => side::Tab::Frises,
                    "langues" => side::Tab::Langues,
                    _ => side::Tab::Text,
                };
            }
            if let Some(tab) = parts.iter().find_map(|p| p.strip_prefix("composer=")) {
                app.side.tab = side::Tab::Composer;
                app.side.composer.tab = match tab {
                    "tableau" => 1,
                    "chimie" => 2,
                    _ => 0,
                };
            }
            if let Some(path) = parts.iter().find_map(|p| p.strip_prefix("shot=")) {
                app.shot = Some((PathBuf::from(path), false));
            }
            if parts.contains(&"photo") {
                app.import_image_bytes(
                    include_bytes!("../assets/brand/icon-512.png").to_vec(),
                    None,
                    0.,
                );
                if let Some(&id) = app.ed.sel.first() {
                    crate::ui::photo::open(&mut app.ed, id);
                }
            }
            if let Some(query) = parts.iter().find_map(|p| p.strip_prefix("modeles=")) {
                app.side.tab = side::Tab::Templates;
                app.side.open = true;
                app.side.template_query = query.replace('_', " ");
            }
            if let Some(latex) = parts.iter().find_map(|p| p.strip_prefix("math=")) {
                app.math = Some(crate::ui::math::Session::new(latex, None));
            }
            app.demo_formulas = parts.contains(&"formulas");
            app.demo_map = parts
                .iter()
                .find_map(|p| p.strip_prefix("carte="))
                .map(String::from);
            for kind in ["circuit", "code", "frise"] {
                if let Some(which) = parts
                    .iter()
                    .find_map(|p| p.strip_prefix(&format!("{kind}=") as &str))
                {
                    app.demo_blocks.push((kind.to_string(), which.to_string()));
                }
            }
            app.demo_place = parts
                .iter()
                .find_map(|p| p.strip_prefix("lieu="))
                .map(|s| s.replace('_', " "));
            if parts.contains(&"stylet") {
                app.ed.ink.on = true;
                crate::ui::ink::demo(&mut app.ed);
            }
            if let Some(latex) = parts.iter().find_map(|p| p.strip_prefix("graph=")) {
                app.demo_graph = Some((latex.to_string(), parts.contains(&"graphinsert")));
            }
            if let Some(p) = parts.iter().find_map(|p| p.strip_prefix("export=")) {
                app.demo_export = Some((PathBuf::from(p), false));
            }
            // compte : fenêtre de connexion ; compte=Prénom_Nom : profil fictif affiché.
            if let Some(v) = parts.iter().find_map(|p| {
                if *p == "compte" {
                    Some("")
                } else {
                    p.strip_prefix("compte=")
                }
            }) {
                app.hub.compte.demo(v);
            }
            if let Some(what) = parts.iter().find_map(|p| p.strip_prefix("hub=")) {
                app.hub.demo(what);
            }
            if parts.contains(&"makefiche") {
                app.demo_actions.push(crate::ui::hub::demo_make_fiche());
            }
            if parts.contains(&"aisetup") {
                app.ai_setup = Some(Default::default());
            }
            if parts.contains(&"stress") {
                for _ in 0..39 {
                    app.ed.duplicate_page(0, 0.0);
                }
                app.ed.dirty = false;
                app.perf = Some(Perf::default());
            }
            // find=mot[:remplacement] : barre de recherche ouverte (les « _ » valent des espaces).
            if let Some(v) = parts.iter().find_map(|p| p.strip_prefix("find=")) {
                let mut it = v.splitn(2, ':');
                let q = it.next().unwrap_or("").replace('_', " ");
                crate::ui::find::demo(&mut app.ed, &q, it.next().map(|w| w.replace('_', " ")));
            }
            if parts.contains(&"select") {
                if let Some(e) = app.ed.doc.pages[0]
                    .elements
                    .iter()
                    .find(|e| matches!(e.kind, Kind::Text(_)) && e.y > 150.0)
                {
                    app.ed.sel = vec![e.id];
                }
            }
        }
        app
    }

    fn toast(&mut self, icon: &'static str, text: impl Into<String>, now: f64) {
        self.toasts.retain(|t| now - t.born < t.ttl);
        self.toasts.push(Toast {
            text: text.into(),
            icon,
            born: now,
            ttl: 3.2,
        });
        if self.toasts.len() > 3 {
            self.toasts.remove(0);
        }
    }

    // ---------- Fichiers ----------

    fn load_doc(&mut self, doc: Document, path: Option<PathBuf>) {
        let max = doc
            .pages
            .iter()
            .flat_map(|p| &p.elements)
            .map(|e| e.id)
            .chain(doc.pages.iter().map(|p| p.id))
            .max()
            .unwrap_or(0);
        bump_ids_past(max);
        let (spell, grammar) = (self.ed.spell, self.ed.grammar);
        let new_free = path.is_none() && doc.layout == Layout::Free;
        self.ed = Editor::new(doc, path);
        // Une réponse en attente appartient uniquement à la fiche qui l'a demandée.
        self.side.ai = Default::default();
        self.side.composer.dragging = None;
        self.side.shapes = Default::default();
        self.side.composer.notes = Default::default();
        if new_free {
            self.side.open = true;
            self.side.tab = side::Tab::Composer;
        }
        self.ed.spell = spell;
        self.ed.grammar = grammar;
        self.home = false;
        self.art = ArtCache::default();
        if self.ed.flow_mode() {
            // Le ruban remplace la bibliothèque ; elle s'ouvre à la demande.
            self.side.open = false;
        }
    }

    /// Passe de Libre à Document (ou l'inverse) sans rien perdre ; annulable.
    fn set_layout(&mut self, layout: Layout, now: f64) {
        if self.ed.doc.layout == layout {
            return;
        }
        self.ed.finish_editing(now);
        self.ed.checkpoint();
        self.ed.sel.clear();
        match layout {
            Layout::Flow => {
                crate::docflow::to_flow(&mut self.ed.doc);
                self.side.open = false;
                self.toast(ph::TEXT_ALIGN_LEFT, "Mode Document : le texte se suit de page en page. Stickers et formes restent où tu les as posés.", now);
            }
            Layout::Free => {
                self.ed.doc.layout = Layout::Free;
                self.side.open = true;
                self.toast(
                    ph::CURSOR_CLICK,
                    "Mode Libre : déplace chaque élément où tu veux.",
                    now,
                );
            }
        }
        self.ed.flow_key = 0;
        self.ed.fit_pending = true;
        self.ed.touched(now);
    }

    fn open_path(&mut self, path: &Path, now: f64) {
        let opened = std::fs::read_to_string(path)
            .map_err(|e| e.to_string())
            .and_then(|s| crate::wkt::open(&s));
        match opened {
            Ok(crate::wkt::Project::Fiche(doc)) => {
                let title = doc.title.clone();
                self.load_doc(doc, Some(path.to_path_buf()));
                storage::touch_recent(path, &title);
                self.recents = storage::recents();
            }
            Err(e) => self.toast(ph::WARNING, e, now),
        }
    }

    fn open_dialog(&mut self, now: f64) {
        let file = rfd::FileDialog::new()
            .set_title("Ouvrir une fiche")
            .add_filter("Projet Workyt Ultra", &[storage::EXT])
            .pick_file();
        if let Some(p) = file {
            self.open_path(&p, now);
        }
    }

    /// Enregistre ; `as_new` force le choix d'un emplacement. Renvoie vrai si c'est fait.
    fn save(&mut self, as_new: bool, now: f64) -> bool {
        if self.ed.editing.is_some() {
            self.ed.finish_editing(now);
        }
        let path = match (&self.ed.path, as_new) {
            (Some(p), false) => Some(p.clone()),
            _ => rfd::FileDialog::new()
                .set_title("Enregistrer la fiche")
                .add_filter("Fiche Workyt Ultra", &[storage::EXT])
                .set_file_name(format!(
                    "{}.{}",
                    storage::safe_name(&self.ed.doc.title),
                    storage::EXT
                ))
                .save_file(),
        };
        let Some(mut path) = path else { return false };
        if path.extension().is_none() {
            path.set_extension(storage::EXT);
        }
        self.ed.doc.gc_images();
        // Le .wkt emporte l'aperçu de ses pages pour être lu tel quel sur Workyt.
        let painter = egui::Painter::new(
            self.ctx.clone(),
            egui::LayerId::background(),
            egui::Rect::EVERYTHING,
        );
        let json = crate::web::to_json(&painter, &self.ed.doc);
        match storage::write_atomic(&path, json.as_bytes()) {
            Ok(()) => {
                self.ed.path = Some(path.clone());
                self.ed.dirty = false;
                storage::touch_recent(&path, &self.ed.doc.title);
                storage::clear_autosave();
                self.has_autosave = false;
                self.recents = storage::recents();
                self.toast(ph::CHECK_CIRCLE, "Fiche enregistrée.", now);
                true
            }
            Err(e) => {
                self.toast(ph::WARNING, format!("Échec de l'enregistrement : {e}"), now);
                false
            }
        }
    }

    fn start_export(&mut self, ui: &Ui, format: Format, now: f64) {
        if matches!(*self.export.lock().unwrap(), Status::Running(_)) {
            return;
        }
        if self.ed.editing.is_some() {
            self.ed.finish_editing(now);
        }
        let (ext, label) = match format {
            Format::Png => ("png", "Image PNG"),
            _ => ("pdf", "Document PDF"),
        };
        let suffix = match format {
            Format::PdfHoles => " (à trous)".to_string(),
            Format::Png if self.ed.doc.pages.len() > 1 => format!(" - page {}", self.ed.page + 1),
            _ => String::new(),
        };
        let name = format!(
            "{}{}.{}",
            storage::safe_name(&self.ed.doc.title),
            suffix,
            ext
        );
        let Some(path) = rfd::FileDialog::new()
            .set_title("Exporter")
            .add_filter(label, &[ext])
            .set_file_name(name)
            .save_file()
        else {
            return;
        };
        export::start(
            ui.ctx(),
            ui.painter(),
            &self.ed.doc,
            format,
            self.ed.page,
            path,
            self.export.clone(),
        );
    }

    fn import_image_bytes(&mut self, bytes: Vec<u8>, at: Option<egui::Pos2>, now: f64) {
        let Ok(img) = image::load_from_memory(&bytes) else {
            self.toast(ph::WARNING, "Ce fichier n'est pas une image lisible.", now);
            return;
        };
        let (w, h) = (img.width() as f32, img.height() as f32);
        let mime = match image::guess_format(&bytes) {
            Ok(image::ImageFormat::Jpeg) => "image/jpeg",
            Ok(image::ImageFormat::Png) => "image/png",
            Ok(image::ImageFormat::Gif) => "image/gif",
            Ok(image::ImageFormat::WebP) => "image/webp",
            _ => "",
        };
        // Formats moins courants : réencodés en PNG pour rester lisibles partout.
        let (mime, bytes) = if mime.is_empty() {
            let mut out = std::io::Cursor::new(Vec::new());
            if img.write_to(&mut out, image::ImageFormat::Png).is_err() {
                return;
            }
            ("image/png", out.into_inner())
        } else {
            (mime, bytes)
        };
        let id = format!("img{}", new_id());
        self.ed.doc.images.insert(
            id.clone(),
            Arc::new(ImageData {
                mime: mime.into(),
                data: B64.encode(&bytes),
            }),
        );
        let e = crate::ui::presets::image(&id, w, h);
        match at {
            Some(p) if self.ed.canvas_rect.contains(p) => self.ed.add_at(e, p, now),
            _ => self.ed.add(e, now),
        }
    }

    fn import_image_dialog(&mut self, now: f64) {
        let files = rfd::FileDialog::new()
            .set_title("Importer des images")
            .add_filter("Images", &["png", "jpg", "jpeg", "gif", "webp", "bmp"])
            .pick_files()
            .unwrap_or_default();
        for f in files {
            if let Ok(bytes) = std::fs::read(&f) {
                self.import_image_bytes(bytes, None, now);
            }
        }
    }

    fn paste_image(&mut self, img: &egui::ColorImage, now: f64) {
        let [w, h] = img.size();
        let raw: Vec<u8> = img
            .pixels()
            .iter()
            .flat_map(|c| c.to_srgba_unmultiplied())
            .collect();
        let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, raw) else {
            return;
        };
        let mut out = std::io::Cursor::new(Vec::new());
        if buf.write_to(&mut out, image::ImageFormat::Png).is_ok() {
            self.import_image_bytes(out.into_inner(), None, now);
        }
    }

    /// Actions qui remplacent la fiche ouverte : on demande d'abord si elle n'est pas enregistrée.
    fn guarded(&mut self, then: Then, now: f64) {
        let replaces = matches!(then, Then::Home | Then::Quit)
            || matches!(&then, Then::Run(a) if !matches!(a, Action::ImportImage | Action::RevisionEspacee | Action::DiscardAutosave | Action::AiSettings | Action::Settings | Action::Credits | Action::Browse(_) | Action::Formula(_)));
        if replaces && self.ed.dirty && !self.home {
            self.dialog = Some(Dialog::Unsaved(then));
        } else {
            self.run_then(then, now);
        }
    }

    fn run_then(&mut self, then: Then, now: f64) {
        match then {
            Then::Run(a) => self.run(a, now),
            Then::Home => {
                self.ed.finish_editing(now);
                self.home = true;
                self.recents = storage::recents();
            }
            Then::Quit => {}
        }
    }

    fn run(&mut self, a: Action, now: f64) {
        match a {
            Action::OpenTemplate(i) => {
                if let Some(t) = TEMPLATES.get(i) {
                    self.load_doc((t.build)(), None);
                }
            }
            Action::ImportImage => self.import_image_dialog(now),
            Action::CreateWithAi => {
                self.run(Action::NewBlank, now);
                self.side.tab = side::Tab::Ai;
                self.side.open = true;
            }
            Action::NewBlank => {
                let i = TEMPLATES.iter().position(|t| t.id == "vierge").unwrap_or(0);
                self.load_doc((TEMPLATES[i].build)(), None);
            }
            Action::NewDocument => {
                self.load_doc(crate::docflow::blank("Sans titre"), None);
                if let Some(id) = self.ed.doc.pages[0].elements.first().map(|e| e.id) {
                    self.ed.start_editing(id);
                }
            }
            Action::Open => self.open_dialog(now),
            Action::OpenPath(p) => self.open_path(&p, now),
            Action::RestoreAutosave => {
                if let Some(doc) =
                    storage::read_autosave().and_then(|s| Document::from_json(&s).ok())
                {
                    self.load_doc(doc, None);
                    self.ed.dirty = true;
                }
                self.has_autosave = false;
            }
            Action::AiSettings => self.ai_setup = Some(Default::default()),
            Action::Settings => self.dialog = Some(Dialog::Settings),
            Action::Credits => self.dialog = Some(Dialog::Credits),
            Action::RevisionEspacee => crate::ui::leitner::ouvrir_fichier(
                &mut self.leitner,
                &self.ed.doc,
                self.ed.path.as_deref(),
            ),
            Action::Browse(s) => {
                self.hub.go(s);
                self.home = true;
            }
            Action::FicheFrom {
                title,
                pieces,
                clip,
            } => {
                let i = TEMPLATES.iter().position(|t| t.id == "vierge").unwrap_or(0);
                let mut doc = (TEMPLATES[i].build)();
                doc.title = title.clone();
                let painter = egui::Painter::new(
                    self.ctx.clone(),
                    egui::LayerId::background(),
                    egui::Rect::EVERYTHING,
                );
                let pages = crate::flow::pages(&doc, &painter, &pieces);
                if !pages.is_empty() {
                    doc.pages = pages;
                }
                self.load_doc(doc, None);
                self.ed.dirty = true;
                if let Some(c) = clip {
                    // Le contenu reste sous la main dans « Sources », passage par passage.
                    self.side.tab = side::Tab::Sources;
                    self.side.open = true;
                    self.side.sources.clip = Some(c);
                }
                self.toast(
                    ph::CHECK_CIRCLE,
                    format!("Fiche créée à partir de « {title} », avec sa source."),
                    now,
                );
            }
            Action::Formula(latex) => self.math = Some(crate::ui::math::Session::new(&latex, None)),
            Action::DiscardAutosave => {
                storage::clear_autosave();
                self.has_autosave = false;
            }
        }
    }

    // ---------- Interface ----------

    fn shortcuts(&mut self, ui: &Ui, now: f64) {
        let cmd = |ui: &Ui, k: Key| ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, k));
        let cmd_shift = |ui: &Ui, k: Key| {
            ui.input_mut(|i| i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, k))
        };
        if !self.home && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F5)) {
            crate::ui::atelier::present(&mut self.ed, ui.ctx(), now);
            return;
        }
        if cmd_shift(ui, Key::S) {
            self.save(true, now);
        } else if cmd(ui, Key::S) && !self.home {
            self.save(false, now);
        }
        if cmd(ui, Key::O) {
            self.guarded(Then::Run(Action::Open), now);
        }
        // P : mode Stylet (hors saisie de texte).
        if !self.home
            && self.ed.editing.is_none()
            && ui.ctx().memory(|m| m.focused().is_none())
            && !self.ed.ink.drawing()
            && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::P))
        {
            self.ed.ink.on = !self.ed.ink.on;
        }
        if cmd_shift(ui, Key::N) {
            self.guarded(Then::Run(Action::NewDocument), now);
        }
        if cmd(ui, Key::N) {
            self.guarded(Then::Run(Action::NewBlank), now);
        }
        if !self.home && cmd(ui, Key::E) {
            self.start_export(ui, Format::Pdf, now);
        }
        // Ctrl+F : rechercher (et remplacer) dans la fiche.
        if !self.home && self.ed.review.is_none() && cmd(ui, Key::F) {
            crate::ui::find::open(&mut self.ed, ui.ctx(), now);
        }
        if !self.home && cmd(ui, Key::Num0) {
            self.ed.fit();
        }
        if !self.home
            && self.ed.editing.is_none()
            && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F7))
        {
            self.proof_open = !self.proof_open;
        }
    }

    fn files_and_paste(&mut self, ui: &Ui, now: f64) {
        let (dropped, pointer, images) = ui.input(|i| {
            let imgs: Vec<Arc<egui::ColorImage>> = i
                .events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::PasteImage(img) => Some(img.clone()),
                    _ => None,
                })
                .collect();
            (i.raw.dropped_files.clone(), i.pointer.hover_pos(), imgs)
        });
        for f in dropped {
            let path = f.path().to_path_buf();
            let is_wkt = path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case(storage::EXT));
            if is_wkt {
                self.guarded(Then::Run(Action::OpenPath(path)), now);
            } else if let Ok(b) = f.bytes() {
                if self.home {
                    self.run(Action::NewBlank, now);
                }
                self.import_image_bytes(b, pointer, now);
            }
        }
        if !self.home && self.ed.editing.is_none() {
            for img in images {
                self.paste_image(&img, now);
            }
        }
    }

    fn review_banner(&mut self, ui: &mut Ui) {
        let Some(r) = &self.ed.review else { return };
        let total = self.ed.quiz_total();
        let shown = r.revealed.len().min(total);
        let guided = r.practice.is_some();
        let now = ui.input(|i| i.time);
        let button = |ui: &mut Ui, label: &str| {
            ui.add(
                egui::Button::new(
                    RichText::new(label)
                        .font(theme::semibold(12.5))
                        .color(Color32::WHITE),
                )
                .fill(Color32::from_white_alpha(28))
                .min_size(vec2(0., 26.)),
            )
            .clicked()
        };
        egui::Frame::new()
            .fill(theme::OBSIDIAN)
            .inner_margin(egui::Margin::symmetric(16, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(ph::LIGHTNING).color(theme::HONEY).size(16.0));
                    if guided {
                        let r = self.ed.review.as_mut().unwrap();
                        let s = r.practice.as_ref().unwrap();
                        let n = s.ids.len();
                        let correct = s.index - s.missed.len();
                        if let Some(id) = r.current() {
                            ui.label(
                                RichText::new(format!("Question {} sur {n}", s.index + 1))
                                    .font(theme::bold(13.))
                                    .color(Color32::WHITE),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "{correct} acquises   ·   {} à revoir",
                                    s.missed.len()
                                ))
                                .color(theme::HONEY),
                            );
                            ui.add_space(12.);
                            if r.revealed.contains_key(&id) {
                                if button(ui, "À revoir") {
                                    self.ed.scroll_to = r.grade(false);
                                } else if button(ui, "Je sais") {
                                    self.ed.scroll_to = r.grade(true);
                                }
                            } else if button(ui, "Voir la réponse   ·   Espace")
                                || (!self.ed.keyboard_blocked
                                    && ui.ctx().memory(|m| m.focused().is_none())
                                    && ui.input_mut(|i| {
                                        i.consume_key(egui::Modifiers::NONE, egui::Key::Space)
                                    }))
                            {
                                r.revealed.insert(id, now);
                            }
                        } else {
                            ui.label(
                                RichText::new(format!(
                                    "Série terminée   ·   {correct} / {n} réponses acquises"
                                ))
                                .color(theme::HONEY),
                            );
                            let label = if s.missed.is_empty() {
                                "Recommencer"
                            } else {
                                "Reprendre les erreurs"
                            };
                            if button(ui, label) {
                                self.ed.scroll_to = r.retry();
                            }
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if button(ui, "Révision libre") {
                                *r = Review::default();
                            }
                        });
                        return;
                    }
                    ui.label(
                        RichText::new("Mode révision")
                            .font(theme::bold(13.0))
                            .color(Color32::WHITE),
                    );
                    if total > 0 && button(ui, "Série guidée") {
                        self.ed.start_practice();
                    }
                    ui.label(
                        RichText::new(if total > 0 {
                            "Clique sur un cadre pour vérifier ta réponse."
                        } else {
                            "Utilise l’œil ou « Cacher une zone » pour préparer ta fiche."
                        })
                        .color(Color32::from_gray(190))
                        .size(12.5),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("Tout recacher").color(Color32::WHITE),
                                )
                                .fill(Color32::from_white_alpha(20)),
                            )
                            .clicked()
                        {
                            if let Some(r) = self.ed.review.as_mut() {
                                r.revealed.clear();
                            }
                        }
                        ui.label(
                            RichText::new(format!("{shown} / {total} révélés"))
                                .font(theme::semibold(12.5))
                                .color(theme::HONEY),
                        );
                        // Barre de progression
                        let (rect, _) =
                            ui.allocate_exact_size(vec2(120.0, 6.0), egui::Sense::hover());
                        ui.painter()
                            .rect_filled(rect, 3.0, Color32::from_white_alpha(30));
                        let k = if total == 0 {
                            0.0
                        } else {
                            shown as f32 / total as f32
                        };
                        let k = motion::animate(
                            ui.ctx(),
                            Id::new("review-progress"),
                            k,
                            motion::MOVE,
                            motion::ease_out,
                        );
                        let mut fill = rect;
                        fill.set_width(rect.width() * k);
                        if k > 0.0 {
                            ui.painter().add(widgets::gradient_pill(
                                fill,
                                &[theme::ULTRA_A, theme::ULTRA_B, theme::ULTRA_C],
                            ));
                        }
                    });
                });
            });
    }

    fn drag_ghost(&mut self, ui: &mut Ui, now: f64) {
        crate::ui::composer::drag(
            ui,
            &mut self.side.composer,
            &mut self.ed,
            &mut self.art,
            now,
        );
        let Some(e) = &self.side.dragging else { return };
        let (pos, released) = ui.input(|i| (i.pointer.hover_pos(), i.pointer.any_released()));
        if let Some(p) = pos {
            let size = vec2(e.w, e.h.max(e.w * 0.25)) * self.ed.zoom;
            let r = egui::Rect::from_center_size(p, size.min(vec2(320.0, 320.0)));
            let painter = ui.ctx().layer_painter(egui::LayerId::new(
                egui::Order::Tooltip,
                Id::new("drag-ghost"),
            ));
            let over = self.ed.canvas_rect.contains(p);
            painter.rect_filled(
                r,
                10.0,
                if over {
                    theme::ORANGE.gamma_multiply(0.14)
                } else {
                    theme::INK.gamma_multiply(0.06)
                },
            );
            painter.rect_stroke(
                r,
                10.0,
                egui::Stroke::new(1.5, theme::ORANGE),
                egui::StrokeKind::Inside,
            );
            painter.text(
                r.center(),
                Align2::CENTER_CENTER,
                e.kind_label(),
                theme::semibold(12.0),
                theme::ORANGE_DARK,
            );
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        }
        if released {
            let e = self.side.dragging.take().unwrap();
            if let Some(p) = pos.filter(|p| self.ed.canvas_rect.contains(*p)) {
                self.ed.add_at(e, p, now);
            }
        }
    }

    fn toasts_ui(&mut self, ctx: &egui::Context, now: f64) {
        self.toasts
            .retain(|t| now - t.born < t.ttl + motion::EXIT as f64);
        if self.toasts.is_empty() {
            return;
        }
        let screen = ctx.content_rect();
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            Id::new("toasts"),
        ));
        let mut y = screen.bottom() - 28.0;
        for t in self.toasts.iter().rev() {
            let age = (now - t.born) as f32;
            let tin = motion::ease_out((age / motion::ENTER).clamp(0.0, 1.0));
            let tout = motion::ease_out(((age - t.ttl as f32) / motion::EXIT).clamp(0.0, 1.0));
            let (k, dy) = if motion::reduced() {
                (1.0 - tout, 0.0)
            } else {
                (tin * (1.0 - tout), (1.0 - tin) * 10.0 + tout * 6.0)
            };
            let galley =
                painter.layout(t.text.clone(), theme::semibold(13.0), Color32::WHITE, 520.0);
            let size = vec2(galley.size().x + 56.0, galley.size().y + 22.0);
            let rect =
                egui::Rect::from_center_size(pos2(screen.center().x, y - size.y * 0.5 + dy), size);
            painter.rect_filled(
                rect.translate(vec2(0.0, 4.0)),
                14.0,
                Color32::from_black_alpha((50.0 * k) as u8),
            );
            painter.rect_filled(rect, 14.0, theme::OBSIDIAN.gamma_multiply(k));
            painter.text(
                rect.left_center() + vec2(20.0, 0.0),
                Align2::CENTER_CENTER,
                t.icon,
                egui::FontId::proportional(16.0),
                theme::HONEY.gamma_multiply(k),
            );
            painter.galley(
                pos2(rect.left() + 38.0, rect.center().y - galley.size().y * 0.5),
                galley,
                Color32::WHITE.gamma_multiply(k),
            );
            y -= size.y + 8.0;
        }
        ctx.request_repaint();
    }

    fn dialogs(&mut self, ctx: &egui::Context, now: f64) {
        let Some(d) = self.dialog.clone() else { return };
        let mut close = false;
        let modal = egui::Modal::new(Id::new("dialog")).frame(
            egui::Frame::popup(&ctx.global_style())
                .corner_radius(theme::R_LG)
                .inner_margin(egui::Margin::same(24)),
        );
        let resp = modal.show(ctx, |ui| match d {
            Dialog::Unsaved(then) => {
                ui.set_width(400.0);
                ui.label(RichText::new("Enregistrer ta fiche ?").font(theme::semibold(17.0)).color(theme::INK));
                ui.add_space(6.0);
                ui.label(RichText::new(format!("« {} » contient des modifications qui ne sont pas encore enregistrées.", self.ed.doc.title)).color(theme::INK2));
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    if widgets::primary(ui, ph::FLOPPY_DISK, "Enregistrer").clicked() && self.save(false, now) {
                        close = true;
                        self.finish_then(ctx, then.clone(), now);
                    }
                    if widgets::ghost(ui, "", "Ne pas enregistrer").clicked() {
                        close = true;
                        self.ed.dirty = false;
                        storage::clear_autosave();
                        self.finish_then(ctx, then.clone(), now);
                    }
                    if widgets::ghost(ui, "", "Annuler").clicked() {
                        close = true;
                    }
                });
            }
            Dialog::Settings => {
                ui.set_width(380.0);
                ui.label(RichText::new("Réglages").font(theme::semibold(17.0)).color(theme::INK));
                ui.add_space(10.0);
                let mut s = self.settings.clone();
                widgets::section(ui, "Correction");
                widgets::toggle(ui, &mut s.spellcheck, "Souligner les fautes d'orthographe");
                widgets::toggle(ui, &mut s.grammar, "Souligner la grammaire et la ponctuation");
                widgets::section(ui, "Confort");
                widgets::toggle(ui, &mut s.reduced_motion, "Réduire les animations");
                ui.horizontal(|ui| {
                    ui.label("Taille de l'interface");
                    ui.add(egui::Slider::new(&mut s.ui_scale, 0.8..=1.6).step_by(0.05).custom_formatter(|v, _| format!("{:.0} %", v * 100.0)));
                });
                if widgets::ghost(ui, ph::BOOK_OPEN, "Ouvrir mon dictionnaire personnel").clicked() {
                    let _ = std::fs::create_dir_all(storage::data_dir());
                    let p = storage::data_dir();
                    let _ = open_folder(&p);
                }
                if s.spellcheck != self.settings.spellcheck || s.grammar != self.settings.grammar {
                    self.ed.spell = s.spellcheck;
                    self.ed.grammar = s.grammar;
                }
                if s.reduced_motion != self.settings.reduced_motion {
                    motion::set_reduced(s.reduced_motion);
                }
                if (s.ui_scale - self.settings.ui_scale).abs() > 1e-3 && ui.ctx().dragged_id().is_none() {
                    ctx.set_zoom_factor(s.ui_scale);
                }
                if s.spellcheck != self.settings.spellcheck
                    || s.grammar != self.settings.grammar
                    || s.reduced_motion != self.settings.reduced_motion
                    || (s.ui_scale - self.settings.ui_scale).abs() > 1e-3
                {
                    self.settings = s;
                    storage::save_settings(&self.settings);
                }
                ui.add_space(14.0);
                if widgets::primary(ui, "", "Fermer").clicked() {
                    close = true;
                }
            }
            Dialog::Credits => {
                ui.set_width(460.0);
                ui.label(RichText::new("Crédits et licences").font(theme::semibold(17.0)).color(theme::INK));
                ui.add_space(8.0);
                egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                    for (what, who, lic) in CREDITS {
                        ui.label(RichText::new(*what).font(theme::semibold(13.5)).color(theme::INK));
                        ui.label(RichText::new(format!("{who} — {lic}")).color(theme::INK2).size(12.0));
                        ui.add_space(6.0);
                    }
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Les textes complets des licences sont livrés dans le dossier « licenses » de l'application. Les polices de ton ordinateur ne sont jamais copiées dans les fiches : seul leur nom est enregistré, et l'export PDF les dessine en image.")
                            .color(theme::MUTED)
                            .size(11.5),
                    );
                });
                ui.add_space(12.0);
                if widgets::primary(ui, "", "Fermer").clicked() {
                    close = true;
                }
            }
        });
        if close || resp.should_close() {
            self.dialog = None;
        }
    }

    fn finish_then(&mut self, ctx: &egui::Context, then: Then, now: f64) {
        if matches!(then, Then::Quit) {
            self.allow_close = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else {
            self.run_then(then, now);
        }
    }

    fn autosave(&mut self, now: f64) {
        if !self.home
            && self.ed.dirty
            && now - self.last_autosave > AUTOSAVE_EVERY
            && now - self.ed.last_change > 1.0
        {
            self.last_autosave = now;
            storage::write_autosave(&self.ed.doc.to_json());
        }
    }

    fn poll_export(&mut self, ctx: &egui::Context, now: f64) {
        let st = self.export.lock().unwrap().clone();
        if self.demo_export.as_ref().is_some_and(|d| d.1) {
            match &st {
                Status::Done(_) => std::process::exit(0),
                Status::Failed(e) => {
                    eprintln!("export: {e}");
                    std::process::exit(2);
                }
                _ => {}
            }
        }
        match st {
            Status::Done(msg) => {
                *self.export.lock().unwrap() = Status::Idle;
                self.toast(ph::CHECK_CIRCLE, msg, now);
            }
            Status::Failed(msg) => {
                *self.export.lock().unwrap() = Status::Idle;
                self.toast(ph::WARNING, msg, now);
            }
            Status::Running(msg) => {
                egui::Area::new(Id::new("export-running"))
                    .order(egui::Order::Foreground)
                    .anchor(Align2::RIGHT_BOTTOM, vec2(-20.0, -20.0))
                    .show(ctx, |ui| {
                        egui::Frame::popup(ui.style())
                            .corner_radius(theme::R_MD)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spinner();
                                    ui.label(RichText::new(msg).font(theme::semibold(12.5)));
                                });
                            });
                    });
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            }
            Status::Idle => {}
        }
    }

    fn update_title(&mut self, ctx: &egui::Context) {
        let t = if self.home {
            "Workyt Ultra".to_string()
        } else {
            format!(
                "{}{} — Workyt Ultra",
                if self.ed.dirty { "• " } else { "" },
                self.ed.doc.title
            )
        };
        if t != self.window_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(t.clone()));
            self.window_title = t;
        }
    }
}

const CREDITS: &[(&str, &str, &str)] = &[
    (
        "Icônes Workyt, Foxy et logos",
        "Workyt",
        "propriété de l'association Workyt",
    ),
    ("Stickers Fluent Emoji", "Microsoft", "licence MIT"),
    (
        "Montserrat",
        "Julieta Ulanovsky et contributeurs",
        "SIL Open Font License 1.1",
    ),
    ("Funnel Display", "NORD ID", "SIL Open Font License 1.1"),
    ("Andika", "SIL International", "SIL Open Font License 1.1"),
    (
        "Playwrite FR Moderne",
        "TypeTogether",
        "SIL Open Font License 1.1",
    ),
    (
        "STIX Two Math (formules)",
        "STI Pub Companies",
        "SIL Open Font License 1.1",
    ),
    (
        "Dictionnaire français",
        "Grammalecte, Olivier R.",
        "Mozilla Public License 2.0",
    ),
    (
        "Fonds de carte du monde, villes",
        "Natural Earth",
        "domaine public",
    ),
    (
        "Régions et départements français",
        "IGN Admin Express / INSEE, via france-geojson",
        "Licence Ouverte Etalab",
    ),
    (
        "Icônes d'interface Phosphor",
        "Phosphor Icons",
        "licence MIT",
    ),
    (
        "egui, resvg, spellbook",
        "leurs auteurs",
        "licences MIT / Apache-2.0 / MPL-2.0",
    ),
];

/// Fin séparateur vertical entre deux groupes de commandes.
const BAR_H: f32 = 44.0;

fn open_folder(p: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    let cmd = "explorer";
    #[cfg(not(target_os = "windows"))]
    let cmd = "xdg-open";
    std::process::Command::new(cmd).arg(p).spawn().map(|_| ())
}

fn file_menu(app: &mut App, ui: &mut Ui, now: f64) {
    let resp = widgets::icon_btn(ui, ph::LIST, "Fichier et réglages", false);
    let mut todo: Option<u8> = None;
    egui::Popup::menu(&resp)
        .id(Id::new("file-menu"))
        .show(|ui| {
            ui.set_width(250.0);
            let item = |ui: &mut Ui, icon: &str, label: &str, key: &str| {
                ui.add(egui::Button::new(format!("{icon}  {label}")).shortcut_text(key))
                    .clicked()
            };
            if item(ui, ph::FILE_PLUS, "Nouvelle fiche", "Ctrl+N") {
                todo = Some(0);
            }
            if item(ui, ph::FILE_TEXT, "Nouveau document", "Ctrl+Maj+N") {
                todo = Some(8);
            }
            if item(ui, ph::FOLDER_OPEN, "Ouvrir…", "Ctrl+O") {
                todo = Some(1);
            }
            if !app.home {
                if ui.ctx().content_rect().width() < 635. && app.ed.review.is_none() {
                    ui.add_enabled_ui(app.ed.can_undo(), |ui| {
                        if item(ui, ph::ARROW_COUNTER_CLOCKWISE, "Annuler", "Ctrl+Z") {
                            todo = Some(9);
                        }
                    });
                    ui.add_enabled_ui(app.ed.can_redo(), |ui| {
                        if item(ui, ph::ARROW_CLOCKWISE, "Rétablir", "Ctrl+Y") {
                            todo = Some(10);
                        }
                    });
                    ui.separator();
                }
                if item(ui, ph::FLOPPY_DISK, "Enregistrer", "Ctrl+S") {
                    todo = Some(2);
                }
                if item(ui, ph::FLOPPY_DISK_BACK, "Enregistrer sous…", "Ctrl+Maj+S") {
                    todo = Some(3);
                }
                if item(ui, ph::FILE_PDF, "Exporter en PDF", "Ctrl+E") {
                    todo = Some(4);
                }
                if item(ui, ph::HOUSE, "Accueil", "") {
                    todo = Some(5);
                }
            }
            ui.separator();
            if item(ui, ph::GEAR_SIX, "Réglages", "") {
                todo = Some(6);
            }
            if item(ui, ph::SEAL_CHECK, "Crédits et licences", "") {
                todo = Some(7);
            }
        });
    match todo {
        Some(0) => app.guarded(Then::Run(Action::NewBlank), now),
        Some(1) => app.guarded(Then::Run(Action::Open), now),
        Some(2) => {
            app.save(false, now);
        }
        Some(3) => {
            app.save(true, now);
        }
        Some(4) => app.start_export(ui, Format::Pdf, now),
        Some(5) => app.guarded(Then::Home, now),
        Some(6) => app.dialog = Some(Dialog::Settings),
        Some(7) => app.dialog = Some(Dialog::Credits),
        Some(8) => app.guarded(Then::Run(Action::NewDocument), now),
        Some(9) => {
            app.ed.undo(now);
        }
        Some(10) => {
            app.ed.redo(now);
        }
        _ => {}
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = ui.input(|i| i.time);
        let t0 = std::time::Instant::now();
        self.fontbook.begin_frame(&ctx);
        if self.perf.is_some() && !self.home {
            // Défilement continu à travers les 40 pages.
            let max = self.ed.doc.pages.len() as f32 * (self.ed.doc.height * self.ed.zoom + 64.0);
            self.ed.scroll.y = (self.ed.scroll.y + 37.0) % max;
            ctx.request_repaint();
        }

        if !self.home && self.dialog.is_none() && self.ed.review.is_none() {
            crate::ui::ai::poll(ui, &mut self.side.ai, &mut self.ed, now);
        }
        // Fermeture de la fenêtre avec une fiche non enregistrée.
        if ctx.input(|i| i.viewport().close_requested())
            && !self.allow_close
            && self.ed.dirty
            && !self.home
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.dialog = Some(Dialog::Unsaved(Then::Quit));
        }

        if !self.home
            && self.dialog.is_none()
            && crate::ui::atelier::overlay(ui, &mut self.ed, &mut self.art, now)
        {
            self.autosave(now);
            return;
        }
        self.ed.keyboard_blocked = self.ed.tools.photo.is_some()
            || crate::ui::graph::is_open(&ctx)
            || self.math.is_some()
            || self.dialog.is_some()
            || self.ai_setup.is_some()
            || self.side.composer.notes.open
            || self.side.studio.is_some()
            || self.leitner.ouvert;
        if !self.ed.keyboard_blocked {
            self.shortcuts(ui, now);
        }
        if self.ed.tools.photo.is_none()
            && !crate::ui::graph::is_open(&ctx)
            && !self.side.composer.notes.open
            && self.side.studio.is_none()
        {
            self.files_and_paste(ui, now);
        }
        self.update_title(&ctx);

        let mut actions: Vec<Action> = Vec::new();
        if !self.home {
            if let Some(which) = self.demo_map.take() {
                let e = crate::ui::carte::demo(&which);
                let id = e.id;
                self.ed.add(e, now);
                self.ed.sel = vec![id];
                if which.ends_with("arrow") {
                    self.ed.map_edit = Some(crate::editor::MapEdit::new(
                        id,
                        crate::editor::MapTool::Arrow,
                        crate::model::Rgba::hex(0xE5484D),
                    ));
                } else if which.ends_with("zone") {
                    let mut me = crate::editor::MapEdit::new(
                        id,
                        crate::editor::MapTool::Point,
                        crate::model::Rgba::hex(0xE5484D),
                    );
                    me.symbol = crate::carte::Symbol::Bataille;
                    self.ed.map_edit = Some(me);
                }
            }
            for (kind, which) in std::mem::take(&mut self.demo_blocks) {
                let (spec, extra) = which
                    .split_once(':')
                    .map(|(a, b)| (a.to_string(), Some(b.to_string())))
                    .unwrap_or((which.clone(), None));
                let e = match kind.as_str() {
                    "circuit" => crate::ui::circuit::demo(&spec),
                    "code" => crate::ui::code::demo(&spec),
                    _ => crate::ui::frise::demo(&spec),
                };
                let id = e.id;
                self.ed.add(e, now);
                self.ed.sel = vec![id];
                self.ed.scroll_to = Some(id);
                if kind == "circuit" {
                    let mut ce = crate::ui::circuit::Edit::new(id);
                    // « circuit=serie:1 » : la pièce n° 1 est sélectionnée.
                    ce.piece = extra.as_deref().and_then(|x| x.parse().ok());
                    self.ed.circuit_edit = Some(ce);
                }
                if kind == "frise" && extra.as_deref() == Some("clic") {
                    self.ed.frise_pick = Some(id);
                }
            }
            // Circuit, programme, frise sélectionné : son panneau s'ouvre (une fois).
            let block_sel = (self.ed.sel.len() == 1)
                .then(|| self.ed.sel[0])
                .and_then(|id| {
                    let element = self.ed.doc.get(id)?;
                    let tab = match Some(&element.kind) {
                        Some(crate::model::Kind::Shape(_))
                            if !element.mask
                                && !element.locked
                                && element.group.is_none()
                                && self.side.open
                                && !self.ed.flow_mode() =>
                        {
                            crate::ui::side::Tab::Shapes
                        }
                        Some(crate::model::Kind::Circuit(_)) => crate::ui::side::Tab::Circuits,
                        Some(crate::model::Kind::Code(_)) => crate::ui::side::Tab::Code,
                        Some(crate::model::Kind::Frise(_)) => crate::ui::side::Tab::Frises,
                        Some(crate::model::Kind::Science(_)) => crate::ui::side::Tab::Sciences,
                        _ => return None,
                    };
                    Some((id, tab))
                });
            if block_sel.map(|b| b.0) != self.last_block_sel {
                if let Some((id, tab)) = block_sel {
                    self.side.open = true;
                    self.side.tab = tab;
                    if tab == side::Tab::Shapes {
                        self.side.shapes.library_for = None;
                    }
                    if tab == crate::ui::side::Tab::Circuits
                        && self.ed.circuit_edit.as_ref().is_none_or(|ce| ce.id != id)
                    {
                        self.ed.circuit_edit = Some(crate::ui::circuit::Edit::new(id));
                    }
                }
                if self
                    .ed
                    .circuit_edit
                    .as_ref()
                    .is_some_and(|ce| Some(ce.id) != block_sel.map(|b| b.0))
                {
                    self.ed.circuit_edit = None;
                }
                if self.ed.frise_pick.is_some() && self.ed.frise_pick != block_sel.map(|b| b.0) {
                    self.ed.frise_pick = None;
                }
                self.last_block_sel = block_sel.map(|b| b.0);
            }
            // Une carte sélectionnée ouvre son panneau (une fois : on peut le refermer).
            let map_sel = (self.ed.sel.len() == 1)
                .then(|| self.ed.sel[0])
                .filter(|id| {
                    matches!(
                        self.ed.doc.get(*id).map(|e| &e.kind),
                        Some(crate::model::Kind::Map(_))
                    )
                });
            if map_sel != self.last_map_sel {
                if map_sel.is_some() {
                    self.side.open = true;
                    self.side.tab = crate::ui::side::Tab::Maps;
                }
                if self
                    .ed
                    .map_edit
                    .as_ref()
                    .is_some_and(|me| Some(me.id) != map_sel)
                {
                    self.ed.map_edit = None;
                }
                self.last_map_sel = map_sel;
            }
        }
        if self.home {
            egui::Panel::left("nav")
                .show_separator_line(false)
                .exact_size(crate::ui::hub::NAV_W)
                .resizable(false)
                .frame(
                    egui::Frame::new()
                        .fill(theme::SURFACE)
                        .inner_margin(egui::Margin::symmetric(14, 0))
                        .stroke(egui::Stroke::new(1.0, theme::BORDER)),
                )
                .show(ui, |ui| {
                    crate::ui::hub::sidebar(ui, &mut self.hub, &mut self.art, &mut actions)
                });
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(theme::PAPER))
                .show(ui, |ui| {
                    crate::ui::hub::show(
                        ui,
                        &mut self.hub,
                        &mut self.art,
                        &self.recents,
                        self.has_autosave,
                        &mut actions,
                    );
                });
        } else {
            egui::Panel::top("top")
                .show_separator_line(false)
                .exact_size(54.0)
                .frame(egui::Frame::new().fill(theme::SURFACE))
                .show(ui, |ui| self.top_bar(ui, now));
            if self.ed.review.is_some() {
                egui::Panel::top("review")
                    .show_separator_line(false)
                    .frame(egui::Frame::NONE)
                    .show(ui, |ui| self.review_banner(ui));
            }
            let flow = self.ed.flow_mode();
            if flow && self.ed.review.is_none() {
                if self.words.0 != self.ed.flow_key {
                    self.words = (self.ed.flow_key, crate::docflow::word_count(&self.ed.doc));
                }
                egui::Panel::top("ribbon")
                    .show_separator_line(false)
                    .exact_size(crate::ui::ribbon::H)
                    .frame(
                        egui::Frame::new()
                            .fill(theme::SURFACE)
                            .stroke(egui::Stroke::new(1.0, theme::BORDER)),
                    )
                    .show(ui, |ui| {
                        let c = crate::ui::ribbon::Ctx {
                            ed: &mut self.ed,
                            fontbook: &mut self.fontbook,
                            side: &mut self.side,
                            proof_open: &mut self.proof_open,
                            words: self.words.1,
                            actions: &mut actions,
                        };
                        crate::ui::ribbon::show(ui, &mut self.ribbon_tab, c);
                    });
                egui::Panel::bottom("status")
                    .show_separator_line(false)
                    .exact_size(26.0)
                    .frame(egui::Frame::new().fill(theme::SURFACE).inner_margin(egui::Margin::symmetric(16, 0)).stroke(egui::Stroke::new(1.0, theme::BORDER)))
                    .show(ui, |ui| {
                        ui.horizontal_centered(|ui| {
                            let n = self.ed.doc.pages.len();
                            let w = self.words.1;
                            ui.label(RichText::new(format!("Page {} sur {n}", self.ed.page + 1)).size(11.5).color(theme::INK2));
                            ui.label(RichText::new("·").color(theme::MUTED));
                            ui.label(RichText::new(format!("{w} mot{}", if w > 1 { "s" } else { "" })).size(11.5).color(theme::INK2));
                            ui.label(RichText::new("·").color(theme::MUTED));
                            ui.label(RichText::new("Français").size(11.5).color(theme::INK2));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(RichText::new("Entrée : nouveau paragraphe  ·  Maj+Entrée : à la ligne").size(11.0).color(theme::MUTED));
                            });
                        });
                    });
                if self.side.open {
                    egui::Panel::left("library")
                        .show_separator_line(false)
                        .exact_size(300.0)
                        .resizable(false)
                        .frame(
                            egui::Frame::new()
                                .fill(theme::SURFACE)
                                .inner_margin(egui::Margin::symmetric(14, 0))
                                .stroke(egui::Stroke::new(1.0, theme::BORDER)),
                        )
                        .show(ui, |ui| {
                            side::panel(
                                ui,
                                &mut self.side,
                                &mut self.ed,
                                &mut self.art,
                                &mut actions,
                            )
                        });
                }
                if self.proof_open {
                    egui::Panel::right("proof")
                        .show_separator_line(false)
                        .exact_size(300.0)
                        .resizable(false)
                        .frame(
                            egui::Frame::new()
                                .fill(theme::SURFACE)
                                .inner_margin(egui::Margin::symmetric(14, 0))
                                .stroke(egui::Stroke::new(1.0, theme::BORDER)),
                        )
                        .show(ui, |ui| proof::panel(ui, &mut self.ed, &mut self.art));
                }
            }
            if !flow && self.ed.review.is_none() {
                egui::Panel::left("rail")
                    .show_separator_line(false)
                    .exact_size(68.0)
                    .resizable(false)
                    .frame(
                        egui::Frame::new()
                            .fill(theme::SURFACE)
                            .stroke(egui::Stroke::new(1.0, theme::BORDER)),
                    )
                    .show(ui, |ui| side::rail(ui, &mut self.side));
                if self.side.open {
                    egui::Panel::left("library")
                        .show_separator_line(false)
                        .exact_size(300.0)
                        .resizable(false)
                        .frame(
                            egui::Frame::new()
                                .fill(theme::SURFACE)
                                .inner_margin(egui::Margin::symmetric(14, 0))
                                .stroke(egui::Stroke::new(1.0, theme::BORDER)),
                        )
                        .show(ui, |ui| {
                            side::panel(
                                ui,
                                &mut self.side,
                                &mut self.ed,
                                &mut self.art,
                                &mut actions,
                            )
                        });
                }
                if self.proof_open {
                    egui::Panel::right("proof")
                        .show_separator_line(false)
                        .exact_size(300.0)
                        .resizable(false)
                        .frame(
                            egui::Frame::new()
                                .fill(theme::SURFACE)
                                .inner_margin(egui::Margin::symmetric(14, 0))
                                .stroke(egui::Stroke::new(1.0, theme::BORDER)),
                        )
                        .show(ui, |ui| proof::panel(ui, &mut self.ed, &mut self.art));
                }
            }
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(theme::CANVAS))
                .show(ui, |ui| {
                    let full = ui.max_rect();
                    // Barre contextuelle à hauteur fixe : la page ne saute pas quand on sélectionne.
                    // En mode Document, la barre ne sert qu'aux objets flottants (stickers, formes…).
                    let floating = flow
                        && self.ed.editing.is_none()
                        && self
                            .ed
                            .selected()
                            .iter()
                            .any(|e| !e.flow || !matches!(e.kind, Kind::Text(_)));
                    let show_bar = self.ed.review.is_none() && (!flow || floating);
                    if show_bar {
                        let (bar, _) = ui.allocate_exact_size(
                            vec2(ui.available_width(), BAR_H),
                            egui::Sense::hover(),
                        );
                        ui.painter().rect_filled(bar, 0.0, theme::SURFACE);
                        ui.painter().hline(
                            bar.x_range(),
                            bar.bottom() - 0.5,
                            egui::Stroke::new(1.0, theme::BORDER),
                        );
                        let inner = bar.shrink2(vec2(12.0, 0.0));
                        ui.scope_builder(
                            egui::UiBuilder::new()
                                .max_rect(inner)
                                .layout(egui::Layout::left_to_right(egui::Align::Center)),
                            |ui| {
                                ui.set_clip_rect(bar);
                                if !self.ed.sel.is_empty() {
                                    props::toolbar(
                                        ui,
                                        &mut self.ed,
                                        &mut self.fontbook,
                                        &mut self.side,
                                    );
                                } else {
                                    self.quick_insert(ui, &mut actions, now);
                                }
                            },
                        );
                    }
                    // La toile occupe exactement le reste, quoi que contienne la barre.
                    let top = if show_bar {
                        full.top() + BAR_H
                    } else {
                        full.top()
                    };
                    let area = egui::Rect::from_min_max(pos2(full.left(), top), full.max);
                    ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                        self.ed.canvas(ui, &mut self.art)
                    });
                    if std::mem::take(&mut self.ed.open_page_style) {
                        self.side.tab = side::Tab::Page;
                        self.side.open = true;
                    }
                });
            self.drag_ghost(ui, now);
            if let Some(t) = self.ed.toast.take() {
                self.toast(ph::INFO, t, now);
            }
            self.autosave(now);
        }

        if now > 0.6 {
            actions.append(&mut self.demo_actions);
        }
        if !self.home {
            crate::ui::photo::show(&ctx, &mut self.ed, now);
        }
        crate::ui::graph::show(&ctx, (!self.home).then_some(&mut self.ed));
        for a in actions {
            self.guarded(Then::Run(a), now);
        }
        self.poll_export(&ctx, now);
        if !self.home && self.dialog.is_none() && self.ai_setup.is_none() && self.math.is_none() {
            crate::ui::construction::show(&ctx, &mut self.side.studio, &mut self.ed, now);
            crate::ui::notes::show(
                &ctx,
                &mut self.side.composer.notes,
                &mut self.ed,
                &mut self.art,
                now,
            );
        }
        self.dialogs(&ctx, now);
        if !self.home {
            crate::ui::leitner::fenetre(&ctx, &mut self.leitner);
        }
        if let Some(setup) = self.ai_setup.as_mut() {
            let modal = egui::Modal::new(Id::new("ai-setup")).frame(
                egui::Frame::popup(&ctx.global_style())
                    .corner_radius(theme::R_LG)
                    .inner_margin(egui::Margin::same(24)),
            );
            let mut close = false;
            let resp = modal.show(&ctx, |ui| close = crate::ui::ai::setup_ui(ui, setup));
            if close || resp.should_close() {
                self.ai_setup = None;
            }
        }
        if let Some(name) = self.demo_place.clone() {
            if !self.home {
                let ed = &mut self.ed;
                let now = ui.input(|i| i.time);
                egui::Area::new(egui::Id::new("demo-place"))
                    .fixed_pos(egui::pos2(520.0, 200.0))
                    .order(egui::Order::Foreground)
                    .show(&ctx, |ui| {
                        egui::Frame::menu(ui.style()).show(ui, |ui| {
                            crate::ui::carte::context_section(ui, ed, &name, now);
                            ui.separator();
                            let _ = ui.button(format!("{}  Copier", egui_phosphor::regular::COPY));
                            let _ = ui.button(format!(
                                "{}  Dupliquer",
                                egui_phosphor::regular::COPY_SIMPLE
                            ));
                        });
                    });
            }
        }
        if let Some((latex, insert)) = self.demo_graph.clone() {
            if self.home && !insert {
                crate::ui::graph::open(&ctx, &latex, &[]);
                self.demo_graph = None;
            } else if !self.home {
                if insert && ui.input(|i| i.time) > 0.5 {
                    if let Some(f) = crate::plot::read(&latex) {
                        self.ed.insert_image =
                            crate::plot::png(&crate::plot::scene(&f, &Default::default()));
                    }
                    self.demo_graph = None;
                } else if !insert {
                    let ed = &mut self.ed;
                    egui::Area::new(egui::Id::new("demo-graph"))
                        .fixed_pos(egui::pos2(520.0, 200.0))
                        .order(egui::Order::Foreground)
                        .show(&ctx, |ui| {
                            egui::Frame::menu(ui.style()).show(ui, |ui| {
                                crate::ui::graph::menu_section(ui, ed, &latex);
                                ui.separator();
                                let _ =
                                    ui.button(format!("{}  Copier", egui_phosphor::regular::COPY));
                                let _ = ui.button(format!(
                                    "{}  Dupliquer",
                                    egui_phosphor::regular::COPY_SIMPLE
                                ));
                            });
                        });
                }
            }
        }
        if self.demo_formulas && !self.home && ui.input(|i| i.time) > 0.3 {
            self.demo_formulas = false;
            let painter = ctx.layer_painter(egui::LayerId::background());
            let samples = [
                "x=\\frac{-b\\pm\\sqrt{b^{2}-4ac}}{2a}",
                "\\sum_{k=0}^{n}\\binom{n}{k}=2^{n}",
                "\\int_{0}^{1}x^{2}\\,dx=\\frac{1}{3}",
                "\\lim_{x\\to+\\infty}\\left(1+\\frac{1}{x}\\right)^{x}=e",
                "\\sum\\vec{F}=m\\vec{a}",
                "\\ce{CH4 + 2O2 -> CO2 + 2H2O}",
                "\\begin{cases}x+y=5 \\\\ 2x-y=1\\end{cases}",
                "A=\\begin{pmatrix}1 & 2 \\\\ 3 & 4\\end{pmatrix}",
                "\\ce{Cu^2+ + 2e- <=> Cu}",
            ];
            self.ed.doc.pages[0].elements.retain(|e| e.y < 150.0);
            let mut y = 170.0;
            for (i, s) in samples.iter().enumerate() {
                let mut e = crate::ui::math::element_for(s, &painter);
                e.x = if i % 2 == 0 { 60.0 } else { 330.0 };
                e.y = y;
                if i % 2 == 1 {
                    y += e.h.max(70.0) + 24.0;
                }
                self.ed.doc.pages[0].elements.push(e);
            }
        }
        if let Some((path, started)) = self.demo_export.clone() {
            if !started
                && !self.demo_formulas
                && ui.input(|i| i.time) > 1.0
                && path.extension().is_some_and(|e| e == storage::EXT)
            {
                // Démo : le .wkt tel que l'enregistrement l'écrit, aperçu web compris.
                let json = crate::web::to_json(ui.painter(), &self.ed.doc);
                *self.export.lock().unwrap() = match storage::write_atomic(&path, json.as_bytes()) {
                    Ok(()) => Status::Done(path.to_string_lossy().to_string()),
                    Err(e) => Status::Failed(e),
                };
                self.demo_export = Some((path, true));
            } else if !started && !self.demo_formulas && ui.input(|i| i.time) > 1.0 {
                let format = if path.extension().is_some_and(|e| e == "png") {
                    Format::Png
                } else if path.to_string_lossy().ends_with("-trous.pdf") {
                    Format::PdfHoles
                } else {
                    Format::Pdf
                };
                export::start(
                    &ctx,
                    ui.painter(),
                    &self.ed.doc,
                    format,
                    0,
                    path.clone(),
                    self.export.clone(),
                );
                self.demo_export = Some((path, true));
            }
            // La fin de l'export est captée dans poll_export.
            ctx.request_repaint();
        }
        // Éditeur de formules : ouvert depuis le panneau, ou par un double-clic sur une formule.
        if !self.home {
            if self.ed.review.is_none() {
                crate::ui::ink::toolbar(&ctx, &mut self.ed);
            }
            crate::ui::find::bar(&ctx, &mut self.ed, now);
        }
        if let Some(bytes) = self.ed.insert_image.take() {
            self.import_image_bytes(bytes, None, now);
        }
        if let Some(id) = self.ed.math_request.take() {
            if let Some(e) = self.ed.doc.get(id) {
                self.math = crate::ui::math::Session::for_element(e);
            }
        }
        if let Some(s) = self.math.as_mut() {
            match crate::ui::math::window(&ctx, s) {
                crate::ui::math::Outcome::Commit => {
                    let painter = ctx.layer_painter(egui::LayerId::background());
                    crate::ui::math::commit(s, &mut self.ed, &painter, now);
                    self.math = None;
                }
                crate::ui::math::Outcome::Cancel => self.math = None,
                crate::ui::math::Outcome::Keep => {}
            }
        }
        if let Some(crate::ui::maj::Choix::InstallerMaintenant) = self.maj.ui(&ctx) {
            // La fermeture passe par la question « Enregistrer ? » si la fiche a changé.
            self.maj.relancer = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if let Some(z) = self.demo_zoom {
            let c = self.ed.canvas_rect;
            if !self.home && c.is_positive() && !self.ed.fit_pending && now > 1.0 {
                self.ed.zoom = z;
                let cible = self
                    .ed
                    .sel
                    .first()
                    .and_then(|id| self.ed.doc.get(*id))
                    .map(|e| egui::vec2(e.x + e.w * 0.5, e.y + e.h * 0.5) * z)
                    .unwrap_or(egui::vec2(self.ed.doc.width * z * 0.5, c.height() * 0.5 - 24.0));
                let p = self.ed.page_view(0).origin + cible;
                self.ed.scroll += p - c.center();
                self.ed.scroll = self.ed.scroll.max(egui::Vec2::ZERO);
                self.demo_zoom = None;
                ctx.request_repaint();
            }
        }
        self.toasts_ui(&ctx, now);
        if let Some((path, sent)) = self.shot.as_mut() {
            // Fonctionne même écran verrouillé : l'image vient du rendu, pas de l'écran.
            let wait = std::env::var("WORKYT_ULTRA_DEMO")
                .ok()
                .and_then(|d| {
                    d.split(',')
                        .find_map(|p| p.strip_prefix("wait=")?.parse::<f64>().ok())
                })
                .unwrap_or(2.5);
            if !*sent && now > wait {
                ctx.request_repaint();
            }
            if !*sent && now > wait {
                let path = path.clone();
                ctx.request_screenshot(move |img| {
                    let [w, h] = img.size();
                    let bytes: Vec<u8> = img.pixels().iter().flat_map(|c| c.to_array()).collect();
                    if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, bytes) {
                        let _ = buf.save(&path);
                    }
                    std::process::exit(0);
                });
                *sent = true;
            }
            ctx.request_repaint();
        }
        if let Some(p) = self.perf.as_mut() {
            p.frames.push(t0.elapsed().as_secs_f64() * 1000.0);
            if p.frames.len() == 240 {
                let mut v = std::mem::take(&mut p.frames);
                v.sort_by(|a, b| a.partial_cmp(b).unwrap());
                let avg = v.iter().sum::<f64>() / v.len() as f64;
                let line = format!("perf: {} pages, image moyenne {:.2} ms, médiane {:.2} ms, p95 {:.2} ms, max {:.2} ms\n", self.ed.doc.pages.len(), avg, v[120], v[228], v[239]);
                use std::io::Write;
                if let Ok(mut f) = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open("perf.log")
                {
                    let _ = f.write_all(line.as_bytes());
                }
            }
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.ed.dirty && !self.home {
            storage::write_autosave(&self.ed.doc.to_json());
        }
        self.maj.a_la_fermeture();
    }
}
