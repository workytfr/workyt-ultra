//! Le site Workyt dans l'application : catalogue des cours, leçons, exercices, quiz,
//! fiches de la communauté et forum. Mêmes routes publiques que l'app mobile.
//! Les champs absents ou d'un autre type sont tolérés : rien ne plante si l'API évolue.

pub mod members;
use crate::net;
use crate::rich::{self, Rich};
use members::Member;
use serde_json::Value;

pub const SITE: &str = "https://workyt.fr";
const API: &str = "https://workyt.fr/api";

fn s(v: &Value, k: &str) -> String {
    v.get(k)
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_string()
}

fn title(v: &Value) -> String {
    s(v, "title")
}

fn ptr(v: &Value, p: &str) -> String {
    v.pointer(p)
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_string()
}

fn num(v: &Value, k: &str) -> u64 {
    v.get(k)
        .and_then(|x| x.as_u64().or_else(|| x.as_array().map(|a| a.len() as u64)))
        .unwrap_or(0)
}

fn id(v: &Value) -> String {
    let i = s(v, "_id");
    if i.is_empty() {
        s(v, "id")
    } else {
        i
    }
}

fn arr<'a>(v: &'a Value, k: &str) -> impl Iterator<Item = &'a Value> {
    v.get(k).and_then(|x| x.as_array()).into_iter().flatten()
}

/// Adresse absolue pour une image ou un lien relatif du site.
pub fn absolute(url: &str) -> String {
    let u = url.trim();
    if u.starts_with("http://") || u.starts_with("https://") || u.starts_with("data:") {
        u.to_string()
    } else if let Some(rest) = u.strip_prefix("//") {
        format!("https://{rest}")
    } else if u.starts_with('/') {
        format!("{SITE}{u}")
    } else {
        format!("{SITE}/{u}")
    }
}

pub fn enc(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Date ISO → « 12 mars 2025 ».
pub fn date(iso: &str) -> String {
    const M: [&str; 12] = [
        "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.",
        "déc.",
    ];
    let p: Vec<&str> = iso.get(..10).unwrap_or("").split('-').collect();
    match (
        p.first().and_then(|y| y.parse::<u32>().ok()),
        p.get(1).and_then(|m| m.parse::<usize>().ok()),
        p.get(2).and_then(|d| d.parse::<u32>().ok()),
    ) {
        (Some(y), Some(m), Some(d)) if (1..=12).contains(&m) => format!("{d} {} {y}", M[m - 1]),
        _ => String::new(),
    }
}

// ───────────── Cours ─────────────

#[derive(Clone, Debug, Default)]
pub struct CourseCard {
    pub id: String,
    pub title: String,
    pub description: String,
    pub niveau: String,
    pub matiere: String,
    pub image: Option<String>,
    pub chapters: usize,
    /// Titres des chapitres (sommaire de la carte), s'ils viennent avec la liste.
    pub chapter_titles: Vec<String>,
    pub authors: Vec<Member>,
}

fn course_card(c: &Value) -> CourseCard {
    let desc = rich::parse(&s(c, "description"));
    let summary = desc
        .iter()
        .find_map(|b| match b {
            rich::RBlock::Para(sp) => Some(rich::spans_plain(sp).replace("**", "")),
            _ => None,
        })
        .unwrap_or_default();
    CourseCard {
        id: id(c),
        title: title(c),
        description: summary,
        niveau: s(c, "niveau"),
        matiere: s(c, "matiere"),
        image: Some(s(c, "image"))
            .filter(|x| !x.is_empty())
            .map(|x| absolute(&x)),
        chapters: arr(c, "sections").count(),
        chapter_titles: arr(c, "sections")
            .map(|x| s(x, "title"))
            .filter(|t| !t.is_empty())
            .collect(),
        authors: arr(c, "authors")
            .map(Member::parse)
            .filter(|m| !m.name.is_empty())
            .collect(),
    }
}

/// Une page du catalogue des cours publiés. Renvoie (cours, total).
pub fn courses(
    search: &str,
    matiere: &str,
    niveau: &str,
    page: u32,
) -> Result<(Vec<CourseCard>, u64), String> {
    let mut url = format!("{API}/cours?public=1&page={page}&limit=24");
    for (k, v) in [("search", search), ("matiere", matiere), ("niveau", niveau)] {
        if !v.trim().is_empty() {
            url.push_str(&format!("&{k}={}", enc(v.trim())));
        }
    }
    let v = net::get_json(&url)?;
    let list: Vec<CourseCard> = arr(&v, "courses")
        .filter(|c| {
            matches!(
                c.get("status").and_then(|x| x.as_str()),
                None | Some("publie")
            )
        })
        .map(course_card)
        .collect();
    Ok((list, num(&v, "total")))
}

#[derive(Clone, Debug, PartialEq)]
pub enum ItemKind {
    Lesson,
    Exercise,
    Quiz,
}

#[derive(Clone, Debug)]
pub struct TocItem {
    pub kind: ItemKind,
    pub id: String,
    pub title: String,
    /// Difficulté d'un exercice.
    pub note: String,
}

#[derive(Clone, Debug)]
pub struct Chapter {
    pub id: String,
    pub title: String,
    pub items: Vec<TocItem>,
}

impl Chapter {
    pub fn exercises(&self) -> Vec<usize> {
        self.items
            .iter()
            .enumerate()
            .filter_map(|(i, it)| (it.kind == ItemKind::Exercise).then_some(i))
            .collect()
    }
}

#[derive(Clone, Debug)]
pub struct Course {
    pub card: CourseCard,
    pub intro: Rich,
    pub chapters: Vec<Chapter>,
}

impl Course {
    pub fn url(&self) -> String {
        format!("{SITE}/cours/{}", self.card.id)
    }
}

pub fn course(course_id: &str) -> Result<Course, String> {
    let v = net::get_json(&format!("{API}/cours/{}/full", enc(course_id)))?;
    let c = v.get("cours").unwrap_or(&v);
    let mut chapters: Vec<(f64, Chapter)> = arr(c, "sections")
        .map(|sec| {
            let mut items = Vec::new();
            for (k, kind) in [
                ("lessons", ItemKind::Lesson),
                ("exercises", ItemKind::Exercise),
                ("quizzes", ItemKind::Quiz),
            ] {
                let mut part: Vec<(f64, TocItem)> = arr(sec, k)
                    .map(|x| {
                        (
                            x.get("order").and_then(|o| o.as_f64()).unwrap_or(0.0),
                            TocItem {
                                kind: kind.clone(),
                                id: id(x),
                                title: title(x),
                                note: s(x, "difficulty"),
                            },
                        )
                    })
                    .filter(|(_, t)| !t.id.is_empty())
                    .collect();
                part.sort_by(|a, b| a.0.total_cmp(&b.0));
                items.extend(part.into_iter().map(|p| p.1));
            }
            (
                sec.get("order").and_then(|o| o.as_f64()).unwrap_or(0.0),
                Chapter {
                    id: id(sec),
                    title: title(sec),
                    items,
                },
            )
        })
        .collect();
    chapters.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut card = course_card(c);
    card.chapters = chapters.len();
    Ok(Course {
        card,
        intro: rich::parse(&s(c, "description")),
        chapters: chapters.into_iter().map(|c| c.1).collect(),
    })
}

#[derive(Clone, Debug)]
pub struct Lesson {
    pub id: String,
    pub title: String,
    pub body: Rich,
}

#[derive(Clone, Debug)]
pub struct Exercise {
    pub id: String,
    pub title: String,
    pub difficulty: String,
    pub body: Rich,
    pub image: Option<String>,
    pub hints: Vec<String>,
    pub correction: Rich,
    pub correction_image: Option<String>,
}

#[derive(Clone, Debug)]
pub struct QuizQuestion {
    pub question: Rich,
    pub answers: Vec<String>,
    /// Indices des bonnes réponses (vide si la réponse est un texte libre).
    pub correct: Vec<usize>,
    pub correct_text: String,
    pub explanation: Rich,
}

#[derive(Clone, Debug)]
pub struct Quiz {
    pub id: String,
    pub title: String,
    pub questions: Vec<QuizQuestion>,
}

/// Un chapitre complet : toutes ses leçons, exercices et quiz.
#[derive(Clone, Debug, Default)]
pub struct ChapterContent {
    pub lessons: Vec<Lesson>,
    pub exercises: Vec<Exercise>,
    pub quizzes: Vec<Quiz>,
}

fn img(v: &Value, p: &str) -> Option<String> {
    Some(ptr(v, p))
        .filter(|x| !x.is_empty())
        .map(|x| absolute(&x))
}

pub fn chapter(course_id: &str, section_id: &str) -> Result<ChapterContent, String> {
    let v = net::get_json(&format!(
        "{API}/cours/{}/sections/{}",
        enc(course_id),
        enc(section_id)
    ))?;
    Ok(parse_chapter(&v))
}

fn parse_chapter(v: &Value) -> ChapterContent {
    let sec = v.get("section").unwrap_or(v);
    let lessons = arr(sec, "lessons")
        .map(|l| Lesson {
            id: id(l),
            title: title(l),
            body: rich::course(&s(l, "content")),
        })
        .collect();
    let exercises = arr(sec, "exercises")
        .map(|e| {
            let statement = ["content", "enonce", "consigne", "statement", "description"]
                .iter()
                .map(|k| s(e, k))
                .find(|x| !x.is_empty())
                .unwrap_or_default();
            let correction = if e.get("correction").is_some_and(|c| c.is_string()) {
                s(e, "correction")
            } else {
                ptr(e, "/correction/text")
            };
            Exercise {
                id: id(e),
                title: title(e),
                difficulty: s(e, "difficulty"),
                body: rich::course(&statement),
                image: img(e, "/image"),
                hints: arr(e, "hints")
                    .filter_map(|h| h.as_str().map(str::to_string))
                    .collect(),
                correction: rich::course(&correction),
                correction_image: img(e, "/correction/image"),
            }
        })
        .collect();
    let quizzes = arr(sec, "quizzes")
        .map(|q| Quiz {
            id: id(q),
            title: title(q),
            questions: arr(q, "questions")
                .map(|qq| {
                    let answers: Vec<String> = arr(qq, "answers")
                        .map(|a| {
                            a.as_str()
                                .map(str::to_string)
                                .unwrap_or_else(|| s(a, "text"))
                        })
                        .collect();
                    let (correct, correct_text) = match qq.get("correctAnswer") {
                        Some(Value::Number(n)) => (
                            n.as_u64().map(|i| vec![i as usize]).unwrap_or_default(),
                            String::new(),
                        ),
                        Some(Value::Array(a)) => (
                            a.iter()
                                .filter_map(|x| {
                                    x.as_u64()
                                        .map(|i| i as usize)
                                        .or_else(|| x.as_str()?.parse().ok())
                                })
                                .collect(),
                            String::new(),
                        ),
                        // Certains quiz stockent l'indice en texte (« 2 »), d'autres la réponse elle-même.
                        Some(Value::String(t)) => match t.trim().parse::<usize>() {
                            Ok(i)
                                if i < answers.len().max(1) && !answers.iter().any(|a| a == t) =>
                            {
                                (vec![i], String::new())
                            }
                            _ => (
                                answers
                                    .iter()
                                    .position(|a| a.trim() == t.trim())
                                    .map(|i| vec![i])
                                    .unwrap_or_default(),
                                t.clone(),
                            ),
                        },
                        _ => (Vec::new(), String::new()),
                    };
                    // Les indices commencent à 1 dans d'anciens quiz : on recale si besoin.
                    let correct = if !correct.is_empty()
                        && correct.iter().all(|&i| i >= 1 && i <= answers.len())
                        && correct.iter().any(|&i| i == answers.len())
                    {
                        correct.iter().map(|i| i - 1).collect()
                    } else {
                        correct
                    };
                    QuizQuestion {
                        question: rich::course(&s(qq, "question")),
                        answers,
                        correct,
                        correct_text,
                        explanation: rich::course(&s(qq, "explanation")),
                    }
                })
                .collect(),
        })
        .collect();
    ChapterContent {
        lessons,
        exercises,
        quizzes,
    }
}

// ───────────── Fiches ─────────────

#[derive(Clone, Debug, Default)]
pub struct FicheCard {
    pub id: String,
    pub title: String,
    pub author: Member,
    pub excerpt: String,
    pub likes: u64,
    pub comments: u64,
    pub status: String,
    pub level: String,
    pub subject: String,
    pub date: String,
    pub files: u64,
    pub has_pdf: bool,
}

impl FicheCard {
    pub fn certified(&self) -> bool {
        matches!(self.status.as_str(), "Certifiée" | "Vérifiée")
    }
}

fn fiche_author(f: &Value) -> Member {
    let a = Member::parse(&f["author"]);
    let b = Member::parse(&f["authors"]);
    if a.id.is_empty() && (a.name.is_empty() || a.name == b.name) {
        b
    } else if a.name.is_empty() && a.id == b.id {
        b
    } else {
        a
    }
}

pub fn fiches(query: &str, popular: bool, page: u32) -> Result<(Vec<FicheCard>, u64), String> {
    let mut url = format!("{API}/fiches/search?page={page}&limit=24");
    if popular {
        url.push_str("&sort=popular");
    }
    if !query.trim().is_empty() {
        url.push_str(&format!("&query={}", enc(query.trim())));
    }
    let v = net::get_json(&url)?;
    let list = arr(&v, "data")
        .map(|f| {
            let body = rich::parse(&s(f, "content"));
            let excerpt: String = body
                .iter()
                .filter_map(|b| match b {
                    rich::RBlock::Para(sp) | rich::RBlock::Item { spans: sp, .. } => {
                        Some(rich::spans_plain(sp).replace("**", ""))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join(" ");
            FicheCard {
                id: id(f),
                title: title(f),
                author: fiche_author(f),
                excerpt: excerpt.chars().take(220).collect(),
                likes: num(f, "likes"),
                comments: num(f, "comments"),
                status: s(f, "status"),
                level: s(f, "level"),
                subject: s(f, "subject"),
                date: date(&s(f, "createdAt")),
                files: num(f, "fileCount"),
                has_pdf: f["hasPdf"] == true,
            }
        })
        .filter(|f| !f.id.is_empty())
        .collect();
    Ok((
        list,
        v.pointer("/pagination/total")
            .and_then(|x| x.as_u64())
            .unwrap_or(0),
    ))
}

#[derive(Clone, Debug)]
pub struct Fiche {
    pub card: FicheCard,
    pub body: Rich,
    pub images: Vec<String>,
    /// Pièces jointes qui ne sont pas des images (PDF…).
    pub documents: Vec<(String, String)>,
    pub course: String,
}

impl Fiche {
    pub fn url(&self) -> String {
        format!("{SITE}/fiches/{}", self.card.id)
    }
}

fn is_image(u: &str) -> bool {
    let path = u.split('?').next().unwrap_or("").to_lowercase();
    [".png", ".jpg", ".jpeg", ".webp", ".gif"]
        .iter()
        .any(|e| path.ends_with(e))
}

fn fiche_files(fiche_id: &str, data: &Value) -> (Vec<String>, Vec<(String, String)>) {
    let mut images = Vec::new();
    let mut documents = Vec::new();
    // L'index du proxy est celui du tableau original, images comprises.
    for (index, file) in arr(data, "files").enumerate() {
        let Some(name) = file.as_str() else { continue };
        let url = format!("{API}/file-proxy?ficheId={}&index={index}", enc(fiche_id));
        if is_image(name) {
            images.push(url);
        } else {
            documents.push((name.to_owned(), url));
        }
    }
    (images, documents)
}

pub fn fiche(fiche_id: &str) -> Result<Fiche, String> {
    let v = net::get_json(&format!("{API}/fiches/{}", enc(fiche_id)))?;
    let d = v.get("data").unwrap_or(&v);
    let (images, documents) = fiche_files(fiche_id, d);
    Ok(Fiche {
        card: FicheCard {
            id: id(d),
            title: title(d),
            author: fiche_author(d),
            excerpt: String::new(),
            likes: num(d, "likes"),
            comments: num(d, "comments"),
            status: s(d, "status"),
            level: s(d, "level"),
            subject: s(d, "subject"),
            date: date(&s(d, "createdAt")),
            files: (images.len() + documents.len()) as u64,
            has_pdf: documents.iter().any(|(name, _)| {
                name.split('?')
                    .next()
                    .unwrap_or("")
                    .to_ascii_lowercase()
                    .ends_with(".pdf")
            }),
        },
        body: rich::parse(&s(d, "content")),
        images,
        documents,
        course: ptr(d, "/courseId/title"),
    })
}

// ───────────── Forum ─────────────

#[derive(Clone, Debug, Default)]
pub struct QuestionCard {
    pub id: String,
    pub title: String,
    pub author: Member,
    pub subject: String,
    pub level: String,
    pub status: String,
    pub answers: u64,
    pub points: u64,
    pub date: String,
    pub excerpt: String,
}

impl QuestionCard {
    pub fn solved(&self) -> bool {
        matches!(self.status.as_str(), "Validée" | "Résolue")
    }
}

fn question_card(q: &Value) -> QuestionCard {
    let need = rich::parse(&ptr(q, "/description/whatINeed"));
    let excerpt = need
        .iter()
        .find_map(|b| match b {
            rich::RBlock::Para(sp) => Some(rich::spans_plain(sp).replace("**", "")),
            _ => None,
        })
        .unwrap_or_default();
    QuestionCard {
        id: id(q),
        title: title(q),
        author: Member::parse(&q["user"]),
        subject: s(q, "subject"),
        level: s(q, "classLevel"),
        status: s(q, "status"),
        answers: num(q, "answerCount"),
        points: num(q, "points"),
        date: date(&s(q, "createdAt")),
        excerpt: excerpt.chars().take(200).collect(),
    }
}

pub fn questions(search: &str, page: u32) -> Result<(Vec<QuestionCard>, u64), String> {
    let mut url = format!("{API}/forum/questions?page={page}&limit=20");
    if !search.trim().is_empty() {
        url.push_str(&format!("&title={}", enc(search.trim())));
    }
    let v = net::get_json(&url)?;
    let list = arr(&v, "data")
        .map(question_card)
        .filter(|q| !q.id.is_empty())
        .collect();
    Ok((
        list,
        v.pointer("/pagination/totalQuestions")
            .and_then(|x| x.as_u64())
            .unwrap_or(0),
    ))
}

#[derive(Clone, Debug)]
pub struct Answer {
    pub author: Member,
    pub body: Rich,
    pub likes: u64,
    /// « Validée » ou « Meilleure Réponse ».
    pub status: String,
    pub date: String,
}

impl Answer {
    pub fn best(&self) -> bool {
        self.status == "Meilleure Réponse"
    }
    pub fn validated(&self) -> bool {
        matches!(self.status.as_str(), "Validée" | "Meilleure Réponse")
    }
}

#[derive(Clone, Debug)]
pub struct Thread {
    pub card: QuestionCard,
    pub did: Rich,
    pub need: Rich,
    pub attachments: Vec<String>,
    pub context: String,
    pub answers: Vec<Answer>,
}

impl Thread {
    pub fn url(&self) -> String {
        format!("{SITE}/forum/{}", self.card.id)
    }
}

pub fn thread(question_id: &str) -> Result<Thread, String> {
    let v = net::get_json(&format!(
        "{API}/forum/questions/{}?page=1&limit=50",
        enc(question_id)
    ))?;
    let q = v.get("question").unwrap_or(&v);
    let mut answers: Vec<Answer> = arr(&v, "answers")
        .map(|a| Answer {
            author: Member::parse(&a["user"]),
            body: rich::parse(&s(a, "content")),
            likes: num(a, "likes"),
            status: s(a, "status"),
            date: date(&s(a, "createdAt")),
        })
        .collect();
    // Meilleure réponse, puis réponses validées, puis l'ordre d'arrivée.
    answers.sort_by_key(|a| (!a.best(), !a.validated()));
    Ok(Thread {
        card: question_card(q),
        did: rich::parse(&ptr(q, "/description/whatIDid")),
        need: rich::parse(&ptr(q, "/description/whatINeed")),
        attachments: arr(q, "attachments")
            .filter_map(|f| f.as_str().map(absolute))
            .collect(),
        context: s(q, "contextTitle"),
        answers,
    })
}

// ───────────── Images ─────────────

/// Télécharge et décode une image, réduite à `max` pixels de côté.
pub fn image(url: &str, max: u32) -> Result<egui::ColorImage, String> {
    let bytes = if let Some(data) = url.strip_prefix("data:") {
        use base64::Engine;
        let b64 = data.split_once(',').map(|x| x.1).ok_or("Image invalide.")?;
        base64::engine::general_purpose::STANDARD
            .decode(b64.trim())
            .map_err(|_| "Image invalide.".to_string())?
    } else {
        net::get_bytes(url)?
    };
    let img = image::load_from_memory(&bytes)
        .map_err(|_| "Format d'image non pris en charge.".to_string())?;
    let img = if img.width() > max || img.height() > max {
        img.thumbnail(max, max)
    } else {
        img
    };
    let rgba = img.to_rgba8();
    Ok(egui::ColorImage::from_rgba_unmultiplied(
        [rgba.width() as usize, rgba.height() as usize],
        rgba.as_raw(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fiche_same_member_in_list_and_reader() {
        let user = serde_json::json!({"_id":"0123456789abcdef01234567","username":"Léa"});
        let list = fiche_author(&serde_json::json!({"authors":user}));
        let detail = fiche_author(&serde_json::json!({"author":user}));
        assert_eq!(list, detail);
        assert_eq!(list.name, "Léa");
        assert_eq!(list.id, "0123456789abcdef01234567");
        assert!(fiche_author(&Value::Null).id.is_empty());
    }

    #[test]
    #[ignore = "API publique de Workyt"]
    fn public_sheet_profile_matches() {
        let (cards, _) = fiches("", false, 1).unwrap();
        let card = cards.iter().find(|c| !c.author.id.is_empty()).unwrap();
        let f = fiche(&card.id).unwrap();
        assert_eq!(card.author.id, f.card.author.id);
        let profile = members::profile(&card.author.id).unwrap();
        assert_eq!(card.author.id, profile.user.id);
        assert_eq!(card.author.name, profile.user.name);
        if profile.totals[0] > 0 {
            assert!(!profile.sheets.is_empty());
        }
        let avatars = members::portraits(&[card.author.id.clone()]).unwrap();
        assert!(avatars[0].1.fallback.is_some());
    }

    #[test]
    fn helpers() {
        assert_eq!(
            absolute("/uploads/a.png"),
            "https://workyt.fr/uploads/a.png"
        );
        assert_eq!(absolute("https://cdn.x/a.png"), "https://cdn.x/a.png");
        assert_eq!(date("2025-03-12T10:00:00.000Z"), "12 mars 2025");
        assert_eq!(enc("é a"), "%C3%A9%20a");
    }

    #[test]
    fn quiz_answers_are_resolved() {
        let v: Value = serde_json::from_str(
            r#"{"section":{"lessons":[{"_id":"l1","title":"Intro","content":"<p>Bonjour $x$</p>"}],
            "exercises":[{"_id":"e1","title":"Exo","difficulty":"Facile 1","content":"Calcule","correction":{"text":"42"}}],
            "quizzes":[{"_id":"q1","title":"Quiz","questions":[
                {"question":"2+2 ?","answers":["3","4"],"correctAnswer":1},
                {"question":"Capitale ?","answers":["Paris","Lyon"],"correctAnswer":"Paris"}]}]}}"#,
        )
        .unwrap();
        let c = parse_chapter(&v);
        assert_eq!(c.lessons[0].title, "Intro");
        assert!(
            matches!(&c.lessons[0].body[0], rich::RBlock::Para(s) if s.contains(&rich::Span::Math("x".into())))
        );
        assert_eq!(c.exercises[0].difficulty, "Facile 1");
        assert!(!c.exercises[0].correction.is_empty());
        let q = &c.quizzes[0].questions;
        assert_eq!(q[0].correct, vec![1]);
        assert_eq!(q[1].correct, vec![0]);
    }
}

#[cfg(test)]
mod live {
    /// `cargo test live_workyt -- --ignored --nocapture` : vraie API du site.
    #[test]
    #[ignore]
    fn live_workyt() {
        match super::courses("", "", "", 1) {
            Ok((c, total)) => {
                println!("cours : {} / {total}", c.len());
                if let Some(first) = c.first() {
                    let full = super::course(&first.id).unwrap();
                    println!(
                        "« {} » : {} chapitres",
                        full.card.title,
                        full.chapters.len()
                    );
                    if let Some(ch) = full.chapters.iter().find(|c| !c.items.is_empty()) {
                        let content = super::chapter(&first.id, &ch.id).unwrap();
                        println!(
                            "chapitre : {} leçons, {} exercices, {} quiz",
                            content.lessons.len(),
                            content.exercises.len(),
                            content.quizzes.len()
                        );
                    }
                }
            }
            Err(e) => println!("cours : ERREUR {e}"),
        }
        match super::fiches("", false, 1) {
            Ok((f, t)) => println!("fiches : {} / {t}", f.len()),
            Err(e) => println!("fiches : ERREUR {e}"),
        }
        match super::questions("", 1) {
            Ok((q, t)) => {
                println!("forum : {} / {t}", q.len());
                if let Some(first) = q.first() {
                    let th = super::thread(&first.id).unwrap();
                    println!("« {} » : {} réponses", th.card.title, th.answers.len());
                }
            }
            Err(e) => println!("forum : ERREUR {e}"),
        }
    }
}

#[test]
fn exercise_order_and_mixed_attachment_indices() {
    let chapter = Chapter {
        id: "1".into(),
        title: "Test".into(),
        items: [
            ItemKind::Lesson,
            ItemKind::Exercise,
            ItemKind::Quiz,
            ItemKind::Exercise,
        ]
        .into_iter()
        .map(|kind| TocItem {
            kind,
            title: String::new(),
            id: String::new(),
            note: String::new(),
        })
        .collect(),
    };
    assert_eq!(chapter.exercises(), vec![1, 3]);
    let (images, docs) = fiche_files(
        "abc",
        &serde_json::json!({"files":["1.png","2.WKT","3.jpeg","4.pdf"]}),
    );
    assert!(images[1].ends_with("index=2"));
    assert!(docs[0].1.ends_with("index=1"));
    assert!(docs[1].1.ends_with("index=3"));
}
