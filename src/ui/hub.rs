//! L'application Workyt elle-même : une navigation (Accueil, Cours, Fiches, Forum) et
//! la lecture des contenus du site, formules comprises. De chaque leçon, exercice, quiz,
//! fiche ou discussion, on peut faire une fiche de révision en un clic.

#[cfg(test)]
#[path = "hub_profile_tests.rs"]
mod profile_tests;

#[path = "hub_detail.rs"]
mod detail;
#[path = "hub_lists.rs"]
mod lists;

/// Briques d'application (barre fixe, recherche, volet défilant), partagées avec l'accueil.
pub(super) use lists::{bar, bar_title, pane, search_field, BAR_H};

use super::reader::{self, Cache, Images};
use super::{home, widgets, Action};
use crate::art::ArtCache;
use crate::net::Job;
use crate::rich::{self, RBlock, Rich};
use crate::sources::Clip;
use crate::storage::Recent;
use crate::theme;
use crate::workyt::{
    self as wk, ChapterContent, Course, CourseCard, Fiche, FicheCard, ItemKind, QuestionCard,
    Thread,
};
use egui::{pos2, vec2, Align, Color32, Layout, Rect, RichText, Stroke, Ui};
use egui_phosphor::regular as ph;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Section {
    #[default]
    Home,
    Courses,
    Fiches,
    Forum,
}

pub const NAV_W: f32 = 232.0;

// ───────────── Chargements ─────────────

/// Liste paginée chargée en arrière-plan (« Voir plus » ajoute la page suivante).
struct Paged<T> {
    items: Vec<T>,
    total: u64,
    page: u32,
    job: Option<Job<(Vec<T>, u64)>>,
    append: bool,
    loaded: bool,
    error: Option<String>,
}

impl<T> Default for Paged<T> {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            total: 0,
            page: 1,
            job: None,
            append: false,
            loaded: false,
            error: None,
        }
    }
}

impl<T: Send + 'static> Paged<T> {
    fn poll(&mut self) {
        if let Some(r) = self.job.as_ref().and_then(|j| j.take()) {
            self.job = None;
            self.loaded = true;
            match r {
                Ok((v, total)) => {
                    if self.append {
                        self.items.extend(v);
                    } else {
                        self.items = v;
                    }
                    self.total = total;
                    self.error = None;
                }
                Err(e) => self.error = Some(e),
            }
        }
    }

    fn load(
        &mut self,
        ctx: &egui::Context,
        page: u32,
        f: impl FnOnce(u32) -> Result<(Vec<T>, u64), String> + Send + 'static,
    ) {
        self.page = page;
        self.append = page > 1;
        self.job = Some(Job::spawn(ctx, move || f(page)));
    }

    fn busy(&self) -> bool {
        self.job.is_some()
    }

    fn more(&self) -> bool {
        (self.items.len() as u64) < self.total
    }
}

/// Un contenu ouvert, chargé en arrière-plan.
struct Open<T> {
    job: Option<Job<T>>,
    value: Option<T>,
    error: Option<String>,
    id: String,
}

impl<T> Default for Open<T> {
    fn default() -> Self {
        Self {
            job: None,
            value: None,
            error: None,
            id: String::new(),
        }
    }
}

impl<T: Send + 'static> Open<T> {
    fn start(
        &mut self,
        ctx: &egui::Context,
        id: &str,
        f: impl FnOnce() -> Result<T, String> + Send + 'static,
    ) {
        *self = Self {
            job: Some(Job::spawn(ctx, f)),
            value: None,
            error: None,
            id: id.to_string(),
        };
    }

    fn poll(&mut self) -> bool {
        if let Some(r) = self.job.as_ref().and_then(|j| j.take()) {
            self.job = None;
            match r {
                Ok(v) => self.value = Some(v),
                Err(e) => self.error = Some(e),
            }
            return true;
        }
        false
    }

    fn active(&self) -> bool {
        self.job.is_some() || self.value.is_some() || self.error.is_some()
    }

    fn close(&mut self) {
        *self = Self::default();
    }
}

/// Un cours ouvert : sommaire, chapitres chargés, réponses données aux quiz.
#[derive(Default)]
struct CourseState {
    /// (chapitre, élément) ouvert ; rien = présentation du cours.
    sel: Option<(usize, usize)>,
    chapters: HashMap<String, Arc<ChapterContent>>,
    job: Option<(String, Job<ChapterContent>)>,
    error: Option<String>,
    corrections: HashSet<String>,
    hints: HashMap<String, usize>,
    answers: HashMap<(String, usize), usize>,
}

#[derive(Default)]
pub struct Hub {
    pub section: Section,
    /// Compte Workyt (connexion, profil).
    pub compte: super::compte::Compte,
    /// Recherche et filtre de l'accueil.
    pub home: super::home::HomeState,
    cache: Cache,
    imgs: Images,
    members: super::members::Members,
    /// Remonter en haut de la page à la prochaine image.
    to_top: bool,

    c_query: String,
    c_subject: String,
    c_level: String,
    subjects: Vec<String>,
    courses: Paged<CourseCard>,
    course: Open<Course>,
    cs: CourseState,

    f_query: String,
    f_popular: bool,
    fiches: Paged<FicheCard>,
    fiche: Open<Fiche>,
    attachment: crate::ui::attachment::Viewer,

    q_query: String,
    questions: Paged<QuestionCard>,
    thread: Open<Thread>,
    /// Démo en ligne : ouvre tout seul le n-ième cours, ou la n-ième discussion.
    auto: Option<usize>,
    auto_profile: bool,
}

impl Hub {
    pub fn go(&mut self, s: Section) {
        // Un second clic sur la rubrique ouverte revient à sa liste.
        if self.section == s {
            match s {
                Section::Courses => self.course.close(),
                Section::Fiches => self.fiche.close(),
                Section::Forum => self.thread.close(),
                Section::Home => {}
            }
        }
        self.section = s;
        self.to_top = true;
    }

    fn poll(&mut self, ctx: &egui::Context) {
        self.courses.poll();
        self.fiches.poll();
        self.questions.poll();
        if self.courses.loaded && self.c_subject.is_empty() {
            // Matières proposées : celles du catalogue, dans l'ordre de fréquence.
            let mut count: HashMap<String, usize> = HashMap::new();
            for c in &self.courses.items {
                if !c.matiere.is_empty() {
                    *count.entry(c.matiere.clone()).or_default() += 1;
                }
            }
            let mut v: Vec<(String, usize)> = count.into_iter().collect();
            v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            let fresh: Vec<String> = v.into_iter().map(|x| x.0).collect();
            if fresh.len() > self.subjects.len() {
                self.subjects = fresh;
            }
        }
        if self.course.poll() {
            self.cs = CourseState::default();
        }
        if self.fiche.poll() {
            // Les images jointes s'affichent à la suite du texte.
            if let Some(f) = self.fiche.value.as_mut() {
                if let Some((name, url)) = f.documents.first() {
                    if f.body.is_empty() && crate::ui::attachment::kind(name).is_some() {
                        self.attachment.open(ctx, url);
                    }
                }
                for url in &f.images {
                    f.body.push(RBlock::Image {
                        url: url.clone(),
                        alt: String::new(),
                    });
                }
            }
        }
        self.thread.poll();
        if let Some((sid, job)) = &self.cs.job {
            if let Some(r) = job.take() {
                let sid = sid.clone();
                self.cs.job = None;
                match r {
                    Ok(c) => {
                        self.cs.chapters.insert(sid, Arc::new(c));
                        self.cs.error = None;
                    }
                    Err(e) => self.cs.error = Some(e),
                }
            }
        }
        let _ = ctx;
    }

    fn autopilot(&mut self, ctx: &egui::Context) {
        let Some(n) = self.auto else { return };
        match self.section {
            Section::Courses if !self.course.active() => {
                if let Some(id) = self.courses.items.get(n).map(|c| c.id.clone()) {
                    self.open_course(ctx, &id);
                }
            }
            Section::Courses if self.cs.sel.is_none() => {
                if let Some(ci) = self
                    .course
                    .value
                    .as_ref()
                    .and_then(|c| c.chapters.iter().position(|ch| !ch.items.is_empty()))
                {
                    self.select(ctx, ci, 0);
                    self.auto = None;
                }
            }
            Section::Fiches if !self.fiche.active() => {
                if let Some(id) = self.fiches.items.get(n).map(|c| c.id.clone()) {
                    if self.auto_profile {
                        self.members.open(ctx, &self.fiches.items[n].author);
                        self.auto_profile = false;
                    } else {
                        self.open_fiche(ctx, &id);
                    }
                    self.auto = None;
                }
            }
            Section::Forum if !self.thread.active() => {
                if let Some(id) = self.questions.items.get(n).map(|c| c.id.clone()) {
                    self.open_thread(ctx, &id);
                    self.auto = None;
                }
            }
            _ => {}
        }
    }

    /// Premier passage dans une rubrique : on charge sa liste.
    fn ensure_lists(&mut self, ctx: &egui::Context) {
        match self.section {
            Section::Courses
                if !self.courses.loaded && !self.courses.busy() && self.courses.error.is_none() =>
            {
                self.load_courses(ctx, 1)
            }
            Section::Fiches
                if !self.fiches.loaded && !self.fiches.busy() && self.fiches.error.is_none() =>
            {
                self.load_fiches(ctx, 1)
            }
            Section::Forum
                if !self.questions.loaded
                    && !self.questions.busy()
                    && self.questions.error.is_none() =>
            {
                self.load_questions(ctx, 1)
            }
            _ => {}
        }
    }

    fn load_courses(&mut self, ctx: &egui::Context, page: u32) {
        let (q, m, n) = (
            self.c_query.clone(),
            self.c_subject.clone(),
            self.c_level.clone(),
        );
        self.courses
            .load(ctx, page, move |p| wk::courses(&q, &m, &n, p));
    }

    fn load_fiches(&mut self, ctx: &egui::Context, page: u32) {
        let (q, pop) = (self.f_query.clone(), self.f_popular);
        self.fiches.load(ctx, page, move |p| wk::fiches(&q, pop, p));
    }

    fn load_questions(&mut self, ctx: &egui::Context, page: u32) {
        let q = self.q_query.clone();
        self.questions
            .load(ctx, page, move |p| wk::questions(&q, p));
    }

    fn open_course(&mut self, ctx: &egui::Context, id: &str) {
        let i = id.to_string();
        self.course.start(ctx, id, move || wk::course(&i));
        self.cs = CourseState::default();
        self.to_top = true;
    }

    fn open_fiche(&mut self, ctx: &egui::Context, id: &str) {
        let i = id.to_string();
        self.attachment = Default::default();
        self.fiche.start(ctx, id, move || wk::fiche(&i));
        self.to_top = true;
    }

    fn open_thread(&mut self, ctx: &egui::Context, id: &str) {
        let i = id.to_string();
        self.thread.start(ctx, id, move || wk::thread(&i));
        self.to_top = true;
    }

    /// Ouvre un élément du sommaire, en chargeant son chapitre si besoin.
    fn select(&mut self, ctx: &egui::Context, chapter: usize, item: usize) {
        self.cs.sel = Some((chapter, item));
        self.to_top = true;
        let (Some(course), true) = (self.course.value.as_ref(), self.cs.job.is_none()) else {
            return;
        };
        let Some(ch) = course.chapters.get(chapter) else {
            return;
        };
        if !self.cs.chapters.contains_key(&ch.id) {
            let (cid, sid) = (course.card.id.clone(), ch.id.clone());
            self.cs.error = None;
            let s2 = sid.clone();
            self.cs.job = Some((sid, Job::spawn(ctx, move || wk::chapter(&cid, &s2))));
        }
    }

    /// Mode démo (captures d'écran hors ligne) : un cours d'exemple déjà chargé.
    pub fn demo(&mut self, what: &str) {
        let (course, content) = demo_course();
        // « live-cours-3 » : 4e cours du vrai catalogue ; « live-forum-0 » ; « live-fiches ».
        if let Some(rest) = what.strip_prefix("live-") {
            let mut it = rest.split('-');
            self.section = match it.next() {
                Some("forum") => Section::Forum,
                Some("fiches") => Section::Fiches,
                Some("profil") => {
                    self.auto_profile = true;
                    Section::Fiches
                }
                _ => Section::Courses,
            };
            self.auto = it.next().and_then(|n| n.parse().ok());
            return;
        }
        self.to_top = true;
        match what {
            "forum-liste" => {
                self.section = Section::Forum;
                self.questions.loaded = true;
                self.questions.items = demo_questions();
                self.questions.total = 4;
            }
            "forum" => {
                self.section = Section::Forum;
                self.questions.loaded = true;
                self.questions.items = demo_questions();
                self.questions.total = 2;
                if let Some(t) = demo_thread() {
                    self.thread.id = t.card.id.clone();
                    self.thread.value = Some(t);
                }
            }
            "fiches" => {
                self.section = Section::Fiches;
                self.fiches.loaded = true;
                self.fiches.items = demo_fiches();
                self.fiches.total = 3;
            }
            "fiche" => {
                self.section = Section::Fiches;
                self.fiches.loaded = true;
                self.fiches.items = demo_fiches();
                let card = demo_fiches().remove(0);
                self.fiche.id = card.id.clone();
                self.fiche.value = Some(Fiche {
                    card,
                    body: rich::parse("## Les dérivées usuelles\n\n- $(x^n)' = nx^{n-1}$\n- $(\\sqrt{x})' = \\frac{1}{2\\sqrt{x}}$\n- $(e^x)' = e^x$\n\n## Les règles de calcul\n\nLa dérivée d'une somme est la somme des dérivées. Pour un produit : $(uv)' = u'v + uv'$.\n\n## Tangente\n\nLa tangente à la courbe au point d'abscisse $a$ a pour équation $y = f'(a)(x-a) + f(a)$."),
                    images: Vec::new(),
                    documents: vec![("derivees-resume.pdf".into(), "https://workyt.fr/uploads/derivees-resume.pdf".into())],
                    course: "Dérivation".into(),
                });
            }
            "catalogue" => {
                self.section = Section::Courses;
                self.courses.loaded = true;
                self.courses.items = demo_cards();
                self.courses.total = 4;
                self.subjects = vec![
                    "Mathématiques".into(),
                    "Physique-Chimie".into(),
                    "SVT".into(),
                ];
            }
            _ => {
                self.section = Section::Courses;
                self.courses.loaded = true;
                self.courses.items = demo_cards();
                self.cs
                    .chapters
                    .insert(course.chapters[0].id.clone(), Arc::new(content));
                self.cs.sel = match what {
                    "cours-intro" => None,
                    "quiz" => Some((0, course.chapters[0].items.len() - 1)),
                    "exo-corrige" => {
                        self.cs.corrections.insert("e1".into());
                        self.cs.hints.insert("e1".into(), 1);
                        Some((0, 1))
                    }
                    "exo" => Some((0, 1)),
                    _ => Some((0, 0)),
                };
                self.course.id = course.card.id.clone();
                self.course.value = Some(course);
            }
        }
    }
}

// ───────────── Navigation ─────────────

fn nav_item(ui: &mut Ui, icon: &str, label: &str, selected: bool) -> egui::Response {
    let (rect, resp) =
        ui.allocate_exact_size(vec2(ui.available_width(), 36.0), egui::Sense::click());
    let p = ui.painter();
    let fill = if selected {
        theme::ORANGE_WASH
    } else if resp.hovered() {
        theme::HOVER
    } else {
        Color32::TRANSPARENT
    };
    p.rect_filled(rect, theme::R_SM, fill);
    let c = if selected {
        theme::ORANGE_DARK
    } else {
        theme::INK2
    };
    p.text(
        rect.left_center() + vec2(12.0, 0.0),
        egui::Align2::LEFT_CENTER,
        icon,
        egui::FontId::proportional(18.0),
        c,
    );
    let font = if selected {
        theme::semibold(13.5)
    } else {
        theme::body(13.5)
    };
    p.text(
        rect.left_center() + vec2(40.0, 0.0),
        egui::Align2::LEFT_CENTER,
        label,
        font,
        if selected { theme::INK } else { theme::INK2 },
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Colonne de gauche, toujours visible hors de l'atelier.
pub fn sidebar(ui: &mut Ui, hub: &mut Hub, art: &mut ArtCache, actions: &mut Vec<Action>) {
    ui.add_space(22.0);
    if let Some(tex) = art.misc(ui.ctx(), "wordmark", home::WORDMARK, 900) {
        let h = 30.0;
        let w = h * tex.size()[0] as f32 / tex.size()[1] as f32;
        ui.add(egui::Image::new(&tex).fit_to_exact_size(vec2(w.min(ui.available_width()), h)));
    }
    ui.add_space(22.0);
    ui.spacing_mut().item_spacing.y = 2.0;
    if nav_item(ui, ph::HOUSE, "Accueil", hub.section == Section::Home).clicked() {
        actions.push(Action::Browse(Section::Home));
    }
    // Les rubriques du site, avec leurs icônes workyt-icons (comme la barre de workyt.fr).
    for (s, icon, label) in [
        (Section::Courses, "cours", "Cours"),
        (Section::Fiches, "fiche", "Fiches"),
        (Section::Forum, "forum", "Forum"),
    ] {
        if nav_item(ui, "", label, hub.section == s).clicked() {
            actions.push(Action::Browse(s));
        }
        let r = ui.min_rect();
        let row = Rect::from_min_max(
            pos2(r.left(), ui.cursor().top() - 2.0 - 36.0),
            pos2(r.right(), ui.cursor().top() - 2.0),
        );
        let color = if hub.section == s {
            theme::ORANGE
        } else {
            theme::INK2
        };
        let ctx = ui.ctx().clone();
        super::site::icon_at(
            ui.painter(),
            art,
            &ctx,
            icon,
            Rect::from_center_size(row.left_center() + vec2(21.0, 0.0), vec2(19.0, 19.0)),
            color,
        );
    }
    ui.add_space(18.0);
    ui.label(
        RichText::new("ATELIER")
            .font(theme::bold(10.0))
            .color(theme::MUTED),
    );
    ui.add_space(4.0);
    if nav_item(ui, ph::PLUS_CIRCLE, "Nouvelle fiche", false).clicked() {
        actions.push(Action::NewBlank);
    }
    if nav_item(ui, ph::MAGIC_WAND, "Créer avec l’IA", false).clicked() {
        actions.push(Action::CreateWithAi);
    }
    if nav_item(ui, ph::FOLDER_OPEN, "Ouvrir une fiche", false).clicked() {
        actions.push(Action::Open);
    }
    if nav_item(ui, ph::FUNCTION, "Écrire une formule", false)
        .on_hover_text("Ouvre une fiche vierge avec l'éditeur de formules")
        .clicked()
    {
        actions.push(Action::NewBlank);
        actions.push(Action::Formula(String::new()));
    }
    ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
        ui.add_space(14.0);
        super::compte::encart(ui, &mut hub.compte, &mut hub.members);
        ui.add_space(10.0);
        if nav_item(ui, ph::SEAL_CHECK, "Crédits", false).clicked() {
            actions.push(Action::Credits);
        }
        if nav_item(ui, ph::GEAR_SIX, "Réglages", false).clicked() {
            actions.push(Action::Settings);
        }
        if nav_item(ui, ph::MAGIC_WAND, "Mes IA", false).clicked() {
            actions.push(Action::AiSettings);
        }
    });
}

/// Zone principale selon la rubrique.
pub fn show(
    ui: &mut Ui,
    hub: &mut Hub,
    art: &mut ArtCache,
    recents: &[Recent],
    has_autosave: bool,
    actions: &mut Vec<Action>,
) {
    let ctx = ui.ctx().clone();
    hub.poll(&ctx);
    hub.ensure_lists(&ctx);
    hub.autopilot(&ctx);
    match hub.section {
        Section::Home => {
            let who = hub.compte.profil.as_ref().map(|p| p.display().to_string());
            home::show(ui, art, recents, has_autosave, actions, &mut hub.home, who)
        }
        Section::Courses => lists::courses(ui, hub, art, actions),
        Section::Fiches => lists::fiches(ui, hub, art, actions),
        Section::Forum => lists::forum(ui, hub, art, actions),
    }
    hub.to_top = false;
    if let Some(id) = hub.members.show(&ctx, art) {
        hub.section = Section::Fiches;
        hub.open_fiche(&ctx, &id);
    }
}

// ───────────── Briques communes ─────────────

fn loading(ui: &mut Ui, label: &str) {
    ui.add_space(20.0);
    ui.horizontal(|ui| {
        ui.spinner();
        ui.label(RichText::new(label).color(theme::INK2));
    });
}

/// Erreur réseau expliquée, avec « Réessayer ». Vrai si on relance.
fn error_card(ui: &mut Ui, e: &str) -> bool {
    let mut retry = false;
    ui.add_space(8.0);
    egui::Frame::new().fill(theme::SURFACE).stroke(Stroke::new(1.0, theme::BORDER)).corner_radius(theme::R_MD).inner_margin(egui::Margin::same(18)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new(ph::WIFI_SLASH).size(26.0).color(theme::ORANGE));
            ui.vertical(|ui| {
                ui.label(RichText::new("Impossible de joindre Workyt").font(theme::semibold(15.0)).color(theme::INK));
                ui.label(RichText::new(e).color(theme::INK2).size(12.5));
                ui.label(RichText::new("Vérifie ta connexion Internet. Tes fiches, elles, restent disponibles hors ligne.").color(theme::MUTED).size(12.0));
            });
        });
        ui.add_space(8.0);
        retry = widgets::secondary(ui, ph::ARROW_CLOCKWISE, "Réessayer", None).clicked();
    });
    retry
}

fn open_url(ui: &Ui, url: &str) {
    ui.ctx().open_url(egui::OpenUrl::new_tab(url));
}

// ───────────── Fiches de révision tirées d'un contenu ─────────────

fn clip_of(title: &str, source: String, url: String, body: &Rich) -> Clip {
    Clip {
        title: title.to_string(),
        source,
        url,
        blocks: rich::to_blocks(body),
    }
}

fn fiche_from(clip: Clip) -> Action {
    let pieces = super::sources::clip_pieces(&clip);
    Action::FicheFrom {
        title: clip.title.clone(),
        pieces,
        clip: Some(clip),
    }
}

// ───────────── Données d'exemple (mode démo hors ligne) ─────────────

/// Démo : « Faire une fiche » sur la leçon d'exemple.
pub fn demo_make_fiche() -> Action {
    let (course, content) = demo_course();
    let l = &content.lessons[0];
    fiche_from(clip_of(
        &l.title,
        format!("Workyt · cours « {} »", course.card.title),
        course.url(),
        &l.body,
    ))
}

fn demo_cards() -> Vec<CourseCard> {
    let c = |id: &str, t: &str, d: &str, m: &str, n: &str, chs: &[&str], ch: usize, a: &str| {
        CourseCard {
            id: id.into(),
            title: t.into(),
            description: d.into(),
            niveau: n.into(),
            matiere: m.into(),
            image: None,
            chapters: ch,
            chapter_titles: chs.iter().map(|s| s.to_string()).collect(),
            authors: vec![a.into()],
        }
    };
    vec![
        c("demo", "Les fonctions du second degré", "Forme canonique, discriminant, signe d'un trinôme et paraboles : tout pour résoudre une équation du second degré.", "Mathématiques", "Première", &["Forme canonique", "Le discriminant", "Signe d'un trinôme"], 4, "Ethwall"),
        c("d2", "Mouvement et forces", "Vecteurs vitesse, principe d'inertie et deuxième loi de Newton.", "Physique-Chimie", "Seconde", &["Décrire un mouvement", "Les forces", "Principe d'inertie"], 3, "jael"),
        c("d3", "La Révolution française", "De la convocation des États généraux à la chute de la monarchie : les grandes étapes et les idées.", "Histoire-Géographie", "4ème", &["1789, l'année des révolutions", "La monarchie constitutionnelle", "La République et la Terreur"], 5, "sarah candelier"),
        c("d4", "La cellule, unité du vivant", "Organites, membrane plasmique et division cellulaire.", "Sciences de la Vie et de la Terre (SVT)", "Seconde", &["L'organisation de la cellule", "La membrane plasmique"], 2, "bulledauria"),
    ]
}

fn demo_course() -> (Course, ChapterContent) {
    use wk::{Chapter, TocItem};
    let card = demo_cards().remove(0);
    let item = |k: ItemKind, id: &str, t: &str| TocItem {
        kind: k,
        id: id.into(),
        title: t.into(),
        note: match id {
            "e1" => "Moyen 1",
            "e2" => "Facile 1",
            "e3" => "Difficile 2",
            _ => "",
        }
        .into(),
    };
    let course = Course {
        card,
        intro: rich::parse("<p>Dans ce cours, tu apprends à étudier une fonction <strong>polynôme du second degré</strong> $f(x)=ax^2+bx+c$ : sa forme canonique, ses racines et le signe qu'elle prend.</p>"),
        chapters: vec![
            Chapter {
                id: "c1".into(),
                title: "Racines d'un trinôme".into(),
                items: vec![item(ItemKind::Lesson, "l1", "Le discriminant"), item(ItemKind::Exercise, "e1", "Résoudre une équation"), item(ItemKind::Exercise, "e2", "Racine double"), item(ItemKind::Exercise, "e3", "Une équation sans solution réelle"), item(ItemKind::Quiz, "q1", "Quiz express")],
            },
            Chapter { id: "c2".into(), title: "Signe et variations".into(), items: vec![item(ItemKind::Lesson, "l2", "Signe d'un trinôme"), item(ItemKind::Lesson, "l3", "Tableau de variations")] },
        ],
    };
    let lesson = r#"<div data-custom-block="" blocktype="definition" class="custom-block definition">
<p>Soit $a\neq 0$, $b$ et $c$ trois réels. Le <strong>discriminant</strong> du trinôme $ax^2+bx+c$ est le nombre</p>
<div data-math-block="true" data-latex="\Delta=b^2-4ac"></div>
</div><div blocktype="propriete"><p><strong>Les trois cas</strong></p>
<ul><li>Si $\Delta&gt;0$, l'équation a deux solutions : $x_1=\frac{-b-\sqrt{\Delta}}{2a}$ et $x_2=\frac{-b+\sqrt{\Delta}}{2a}$.</li>
<li>Si $\Delta=0$, une seule solution : $x_0=-\frac{b}{2a}$.</li>
<li>Si $\Delta&lt;0$, aucune solution réelle.</li></ul></div>
<blockquote><p><strong>À retenir :</strong> le signe de $\Delta$ dit combien de fois la parabole coupe l'axe des abscisses.</p></blockquote>
<h3>Exemple</h3>
<p>Pour $2x^2-3x+1=0$, on a $\Delta=(-3)^2-4\times2\times1=1$, donc deux solutions :</p>
<p>$$x_1=\frac{3-1}{4}=\frac{1}{2}\quad\text{et}\quad x_2=\frac{3+1}{4}=1$$</p>
<table><tr><th>Signe de Δ</th><th>Solutions</th></tr><tr><td>positif</td><td>deux</td></tr><tr><td>nul</td><td>une</td></tr><tr><td>négatif</td><td>aucune</td></tr></table>"#;
    let content = ChapterContent {
        lessons: vec![wk::Lesson { id: "l1".into(), title: "Le discriminant".into(), body: rich::course(lesson) }],
        exercises: vec![wk::Exercise {
            id: "e1".into(),
            title: "Résoudre une équation".into(),
            difficulty: "Moyen 1".into(),
            body: rich::parse("<p>Résous dans $\\mathbb{R}$ l'équation $x^2-5x+6=0$, puis factorise le trinôme.</p>"),
            image: None,
            hints: vec![r"Calcule le discriminant \(\Delta = b^2 - 4ac\).".into(), "Les racines sont deux entiers consécutifs.".into()],
            correction: rich::parse("<p>$\\Delta=25-24=1$, donc $x_1=2$ et $x_2=3$, et $x^2-5x+6=(x-2)(x-3)$.</p>"),
            correction_image: None,
        }, wk::Exercise {
            id: "e2".into(), title: "Racine double".into(), difficulty: "Facile 1".into(),
            body: rich::course(r"Résous $x^2-6x+9=0$."), image: None, hints: vec![],
            correction: rich::course(r"$(x-3)^2=0$ donc $x=3$."), correction_image: None,
        }, wk::Exercise {
            id: "e3".into(), title: "Une équation sans solution réelle".into(), difficulty: "Difficile 2".into(),
            body: rich::course(r"Résous $x^2+x+1=0$ dans $\mathbb{R}$."), image: None, hints: vec![],
            correction: rich::course(r"$\Delta=-3<0$. Aucune solution réelle."), correction_image: None,
        }],
        quizzes: vec![wk::Quiz {
            id: "q1".into(),
            title: "Quiz express".into(),
            questions: vec![wk::QuizQuestion {
                question: rich::parse("<p>Combien de solutions a $x^2+1=0$ dans $\\mathbb{R}$ ?</p>"),
                answers: vec!["Aucune".into(), "Une".into(), "Deux".into()],
                correct: vec![0],
                correct_text: String::new(),
                explanation: rich::parse("<p>$\\Delta=-4&lt;0$.</p>"),
            }],
        }],
    };
    (course, content)
}

fn demo_fiches() -> Vec<FicheCard> {
    let f =
        |id: &str, t: &str, s: &str, l: &str, a: &str, e: &str, likes: u64, st: &str| FicheCard {
            id: id.into(),
            title: t.into(),
            author: a.into(),
            excerpt: e.into(),
            likes,
            comments: likes / 3,
            status: st.into(),
            level: l.into(),
            subject: s.into(),
            date: "12 mars 2026".into(),
            files: 0,
            has_pdf: false,
        };
    vec![
        f(
            "f1",
            "Les dérivées en un coup d'œil",
            "Mathématiques",
            "Première",
            "lea_m",
            "Dérivées usuelles, règles de calcul, tangente et sens de variation.",
            42,
            "Certifiée",
        ),
        f(
            "f2",
            "La Révolution française",
            "Histoire",
            "Quatrième",
            "tom",
            "De 1789 à 1799 : les grandes dates, les acteurs et les idées.",
            18,
            "Non Certifiée",
        ),
        f(
            "f3",
            "Tableau périodique : les familles",
            "Physique-Chimie",
            "Seconde",
            "ines",
            "Alcalins, halogènes et gaz nobles : propriétés et exemples.",
            9,
            "Vérifiée",
        ),
    ]
}

fn demo_questions() -> Vec<QuestionCard> {
    vec![
        QuestionCard { id: "t1".into(), title: "Comment trouver la forme canonique ?".into(), author: "sami".into(), subject: "Mathématiques".into(), level: "Première".into(), status: "Résolue".into(), answers: 2, points: 10, date: "3 févr. 2026".into(), excerpt: "Je n'arrive pas à passer de ax²+bx+c à a(x-α)²+β.".into() },
        QuestionCard { id: "t2".into(), title: "Équilibrer une équation de combustion".into(), author: "jade".into(), subject: "Physique-Chimie".into(), level: "Seconde".into(), status: "Non validée".into(), answers: 0, points: 5, date: "5 févr. 2026".into(), excerpt: "Pour le propane, je ne trouve pas les bons coefficients.".into() },
        QuestionCard { id: "t3".into(), title: "Grand oral HGGSP : un regard sur mon plan".into(), author: "appopo".into(), subject: "Géopolitique (HGGSP)".into(), level: "Terminale".into(), status: "Validée".into(), answers: 1, points: 12, date: "il y a 2 sem.".into(), excerpt: "J'ai déjà beaucoup travaillé dessus, mais j'aimerais un regard critique avant de finaliser.".into() },
        QuestionCard { id: "t4".into(), title: "Première orientation".into(), author: "adm".into(), subject: "Français".into(), level: "Première".into(), status: "Résolue".into(), answers: 1, points: 8, date: "il y a 2 sem.".into(), excerpt: "Comment changer de filière ?".into() },
    ]
}

fn demo_thread() -> Option<Thread> {
    let card = demo_questions().remove(0);
    Some(Thread {
        card,
        did: rich::parse("J'ai essayé de factoriser $x^2-6x+5$ mais je ne vois pas comment faire apparaître un carré."),
        need: rich::parse("Comment obtenir la forme $a(x-\\alpha)^2+\\beta$ ?"),
        attachments: Vec::new(),
        context: "Les fonctions du second degré".into(),
        answers: vec![wk::Answer {
            author: "Workyt".into(),
            body: rich::parse("Utilise $\\alpha=-\\frac{b}{2a}$ puis $\\beta=f(\\alpha)$. Ici $\\alpha=3$ et $\\beta=-4$, donc :\n\n$$x^2-6x+5=(x-3)^2-4$$"),
            likes: 4,
            status: "Meilleure Réponse".into(),
            date: "3 févr. 2026".into(),
        }],
    })
}
