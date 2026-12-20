//! Récupérer du contenu pour une fiche : cours, leçons, exercices, fiches et forum de
//! Workyt, ou n'importe quelle page web. Tout devient une liste de blocs simples
//! (titres, paragraphes, puces, citations) qui garde toujours sa source.

use crate::net;
use scraper::{ElementRef, Html, Node, Selector};
use serde_json::Value;

pub const WORKYT: &str = "https://workyt.fr";
const API: &str = "https://workyt.fr/api";

#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    Heading(String),
    Para(String),
    Item(String),
    Quote(String),
    /// Formule en LaTeX, sur sa propre ligne.
    Math(String),
}

impl Block {
    pub fn text(&self) -> &str {
        match self {
            Block::Heading(s)
            | Block::Para(s)
            | Block::Item(s)
            | Block::Quote(s)
            | Block::Math(s) => s,
        }
    }
}

/// Un contenu récupéré, avec sa provenance (affichée sur la fiche).
#[derive(Clone, Debug)]
pub struct Clip {
    pub title: String,
    /// « Workyt · fiche », « fr.wikipedia.org »…
    pub source: String,
    pub url: String,
    pub blocks: Vec<Block>,
}

impl Clip {
    /// Le texte brut, pour l'envoyer à une IA.
    pub fn plain(&self) -> String {
        let mut s = format!("{}\n\n", self.title);
        for b in &self.blocks {
            match b {
                Block::Heading(t) => s.push_str(&format!("\n## {t}\n")),
                Block::Item(t) => s.push_str(&format!("- {t}\n")),
                Block::Quote(t) => s.push_str(&format!("> {t}\n")),
                Block::Para(t) => s.push_str(&format!("{t}\n")),
                Block::Math(t) => s.push_str(&format!("$${t}$$\n")),
            }
        }
        s
    }

    pub fn credit(&self) -> String {
        format!("Source : {} — {}", self.source, self.url)
    }
}

fn clean_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

// ---------- HTML ----------

const SKIP: &[&str] = &[
    "script", "style", "noscript", "nav", "header", "footer", "aside", "form", "button", "svg",
    "iframe", "select", "template", "figure",
];

/// Texte d'un élément, le gras conservé avec le balisage des fiches (**…**).
fn inline(el: ElementRef) -> String {
    fn walk(el: ElementRef, out: &mut String) {
        for child in el.children() {
            match child.value() {
                Node::Text(t) => out.push_str(t),
                Node::Element(e) => {
                    let name = e.name();
                    if SKIP.contains(&name) {
                        continue;
                    }
                    if let Some(c) = ElementRef::wrap(child) {
                        if name == "br" {
                            out.push(' ');
                        } else if matches!(name, "strong" | "b") {
                            let mut inner = String::new();
                            walk(c, &mut inner);
                            let inner = clean_ws(&inner);
                            if !inner.is_empty() {
                                out.push_str(&format!(" **{inner}** "));
                            }
                        } else if name == "sup" {
                            // Renvois de notes [1] : inutiles sur une fiche.
                            let mut inner = String::new();
                            walk(c, &mut inner);
                            if !inner.trim_start().starts_with('[') {
                                out.push_str(&inner);
                            }
                        } else {
                            walk(c, out);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    let mut s = String::new();
    walk(el, &mut s);
    clean_ws(&s)
        .replace(" ,", ",")
        .replace(" .", ".")
        .replace("** **", "")
}

fn html_blocks_into(el: ElementRef, out: &mut Vec<Block>) {
    for child in el.children() {
        let Some(c) = ElementRef::wrap(child) else {
            if let Node::Text(t) = child.value() {
                let t = clean_ws(t);
                if t.len() > 40 {
                    out.push(Block::Para(t));
                }
            }
            continue;
        };
        let name = c.value().name();
        if SKIP.contains(&name) {
            continue;
        }
        let class = c.value().attr("class").unwrap_or("");
        let id = c.value().attr("id").unwrap_or("");
        let noise = [
            "cookie",
            "share",
            "comment",
            "navbox",
            "infobox",
            "mw-editsection",
            "hatnote",
            "bandeau",
            "noprint",
            "reference",
            "toc",
            "breadcrumb",
            "newsletter",
            "advert",
            "promo",
        ];
        if noise.iter().any(|n| class.contains(n))
            || matches!(
                id,
                "siteSub" | "contentSub" | "toc" | "jump-to-nav" | "catlinks"
            )
        {
            continue;
        }
        match name {
            "h1" | "h2" | "h3" | "h4" => {
                let t = inline(c).replace("**", "");
                if !t.is_empty() {
                    out.push(Block::Heading(t));
                }
            }
            "p" => {
                let t = inline(c);
                if t.chars().count() > 1 {
                    out.push(Block::Para(t));
                }
            }
            "li" => {
                // Une puce qui contient une sous-liste : on garde son texte direct puis la sous-liste.
                let has_list = c
                    .children()
                    .filter_map(ElementRef::wrap)
                    .any(|x| matches!(x.value().name(), "ul" | "ol"));
                if has_list {
                    html_blocks_into(c, out);
                } else {
                    let t = inline(c);
                    if !t.is_empty() {
                        out.push(Block::Item(t));
                    }
                }
            }
            "blockquote" => {
                let t = inline(c);
                if !t.is_empty() {
                    out.push(Block::Quote(t));
                }
            }
            "pre" => {
                let t: String = c.text().collect();
                if !t.trim().is_empty() {
                    out.push(Block::Para(t.trim().to_string()));
                }
            }
            "tr" => {
                let cells: Vec<String> = c
                    .children()
                    .filter_map(ElementRef::wrap)
                    .map(inline)
                    .filter(|s| !s.is_empty())
                    .collect();
                if !cells.is_empty() {
                    out.push(Block::Item(cells.join(" — ")));
                }
            }
            "dt" => out.push(Block::Item(format!("**{}**", inline(c).replace("**", "")))),
            "dd" => out.push(Block::Para(inline(c))),
            _ => html_blocks_into(c, out),
        }
        if out.len() > 600 {
            return;
        }
    }
}

pub fn html_to_blocks(html: &str) -> Vec<Block> {
    let doc = Html::parse_fragment(html);
    let mut out = Vec::new();
    html_blocks_into(doc.root_element(), &mut out);
    out
}

/// Une page web complète : on cherche le contenu principal, sans menus ni publicités.
pub fn web_page(url: &str, html: &str) -> Clip {
    let doc = Html::parse_document(html);
    let meta = |sel: &str| -> Option<String> {
        let s = Selector::parse(sel).ok()?;
        doc.select(&s)
            .next()
            .and_then(|e| e.value().attr("content").map(clean_ws))
            .filter(|s| !s.is_empty())
    };
    let title = meta("meta[property='og:title']")
        .or_else(|| {
            let s = Selector::parse("title").ok()?;
            doc.select(&s)
                .next()
                .map(|t| clean_ws(&t.text().collect::<String>()))
        })
        .unwrap_or_else(|| url.to_string());
    let host = url
        .split("//")
        .nth(1)
        .unwrap_or(url)
        .split('/')
        .next()
        .unwrap_or("")
        .trim_start_matches("www.")
        .to_string();
    // « Les volcans — Wikipédia » → titre « Les volcans », source « Wikipédia ».
    let mut title = title;
    let mut source = meta("meta[property='og:site_name']");
    for sep in [" — ", " - ", " | ", " – ", " · "] {
        if let Some(i) = title.rfind(sep) {
            let suffix = title[i + sep.len()..].trim().to_string();
            let same = source.as_deref().is_none_or(|s| s == suffix);
            if same && !suffix.is_empty() && suffix.chars().count() <= 30 && i > 0 {
                title = title[..i].trim().to_string();
                source.get_or_insert(suffix);
                break;
            }
        }
    }
    let source = source.unwrap_or(host);

    // Zone la plus riche en paragraphes parmi les candidats habituels.
    let mut best: Option<(usize, Vec<Block>)> = None;
    for sel in [
        "article",
        "main",
        "[role=main]",
        "#mw-content-text",
        "#content",
        ".content",
        ".post",
        ".entry-content",
        "body",
    ] {
        let Ok(s) = Selector::parse(sel) else {
            continue;
        };
        for el in doc.select(&s).take(4) {
            let mut blocks = Vec::new();
            html_blocks_into(el, &mut blocks);
            let score: usize = blocks
                .iter()
                .filter(|b| matches!(b, Block::Para(_)))
                .map(|b| b.text().len())
                .sum();
            if best.as_ref().is_none_or(|(s0, _)| score > *s0) {
                best = Some((score, blocks));
            }
        }
        if best.as_ref().is_some_and(|(s, _)| *s > 1500) {
            break;
        }
    }
    let mut blocks = best.map(|b| b.1).unwrap_or_default();
    // Le titre de la page en premier titre : inutile de le répéter.
    if blocks
        .first()
        .is_some_and(|b| matches!(b, Block::Heading(h) if clean_ws(h) == title))
    {
        blocks.remove(0);
    }
    blocks.dedup();
    Clip {
        title,
        source,
        url: url.to_string(),
        blocks,
    }
}

pub fn fetch_web(url: &str) -> Result<Clip, String> {
    let url = url.trim();
    let url = if url.starts_with("http://") || url.starts_with("https://") {
        url.to_string()
    } else {
        format!("https://{url}")
    };
    let (mime, body) = net::get_text(&url)?;
    if mime.contains("pdf") || mime.starts_with("image/") {
        return Err("Ce lien mène à un fichier (PDF, image) : ouvre-le, puis copie le passage qui t'intéresse.".into());
    }
    let clip = web_page(&url, &body);
    if clip.blocks.is_empty() {
        return Err("Aucun texte lisible sur cette page (elle est peut-être faite en JavaScript ou protégée).".into());
    }
    Ok(clip)
}

// ---------- Markdown (fiches Workyt) ----------

pub fn markdown_to_blocks(md: &str) -> Vec<Block> {
    use pulldown_cmark::{Event, Parser, Tag, TagEnd};
    let mut out = Vec::new();
    let mut buf = String::new();
    let mut kind: Option<&str> = None;
    let mut quote = 0;
    let flush = |buf: &mut String, kind: Option<&str>, quote: i32, out: &mut Vec<Block>| {
        let t = clean_ws(buf);
        buf.clear();
        if t.is_empty() {
            return;
        }
        out.push(match (kind, quote > 0) {
            (Some("h"), _) => Block::Heading(t.replace("**", "")),
            (Some("li"), _) => Block::Item(t),
            (_, true) => Block::Quote(t),
            _ => Block::Para(t),
        });
    };
    for ev in Parser::new(md) {
        match ev {
            Event::Start(Tag::Heading { .. }) => kind = Some("h"),
            Event::Start(Tag::Item) => {
                flush(&mut buf, kind, quote, &mut out);
                kind = Some("li");
            }
            Event::Start(Tag::BlockQuote(_)) => quote += 1,
            Event::End(TagEnd::BlockQuote(_)) => {
                flush(&mut buf, kind, quote, &mut out);
                quote -= 1;
            }
            Event::Start(Tag::Strong) | Event::End(TagEnd::Strong) => buf.push_str("**"),
            Event::End(TagEnd::Heading(_))
            | Event::End(TagEnd::Paragraph)
            | Event::End(TagEnd::Item)
            | Event::End(TagEnd::CodeBlock) => {
                flush(&mut buf, kind, quote, &mut out);
                if !matches!(ev, Event::End(TagEnd::Paragraph)) || kind != Some("li") {
                    kind = None;
                }
            }
            Event::Text(t) | Event::Code(t) => buf.push_str(&t),
            Event::Html(h) | Event::InlineHtml(h) => {
                let inner = html_to_blocks(&h);
                if inner.is_empty() {
                    continue;
                }
                flush(&mut buf, kind, quote, &mut out);
                out.extend(inner);
            }
            Event::SoftBreak | Event::HardBreak => buf.push(' '),
            _ => {}
        }
    }
    flush(&mut buf, kind, quote, &mut out);
    out
}

/// Le contenu Workyt est en HTML (cours) ou en Markdown (fiches, forum).
fn rich_to_blocks(s: &str) -> Vec<Block> {
    crate::rich::to_blocks(&crate::rich::parse(s))
}

// ---------- Workyt ----------

#[derive(Clone, Debug)]
pub struct Found {
    pub kind: String,
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub url: String,
}

impl Found {
    pub fn kind_label(&self) -> &'static str {
        match self.kind.as_str() {
            "fiches" => "Fiche",
            "cours" => "Cours",
            "forum" => "Forum",
            "blog" => "Blog",
            _ => "Workyt",
        }
    }
}

fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string()
}

pub fn workyt_search(q: &str, category: &str) -> Result<Vec<Found>, String> {
    let url = format!(
        "{API}/search?q={}&category={category}&limit=20",
        urlencode(q)
    );
    let v = net::get_json(&url)?;
    let list = v
        .get("results")
        .and_then(|r| r.as_array())
        .cloned()
        .unwrap_or_default();
    Ok(list
        .iter()
        .map(|r| Found {
            kind: s(r, "type"),
            id: s(r, "id"),
            title: s(r, "title"),
            subtitle: s(r, "subtitle"),
            url: {
                let u = s(r, "url");
                if u.starts_with("http") {
                    u
                } else {
                    format!("{WORKYT}{u}")
                }
            },
        })
        .filter(|f| !f.id.is_empty() || !f.url.is_empty())
        .collect())
}

fn urlencode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            b' ' => "+".into(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Ramasse le texte utile d'un objet JSON de forme inconnue (exercice, quiz…).
fn harvest(v: &Value, out: &mut Vec<Block>, depth: usize) {
    if depth > 6 || out.len() > 500 {
        return;
    }
    match v {
        Value::Object(map) => {
            let title = ["title", "titre", "name", "question", "label"]
                .iter()
                .find_map(|k| map.get(*k).and_then(|x| x.as_str()))
                .map(clean_ws);
            let mut pushed_title = false;
            for key in [
                "statement",
                "enonce",
                "énoncé",
                "content",
                "contenu",
                "description",
                "text",
                "body",
                "explanation",
                "explication",
                "correction",
                "solution",
                "answer",
                "reponse",
            ] {
                if let Some(t) = map.get(key).and_then(|x| x.as_str()) {
                    if t.trim().is_empty() {
                        continue;
                    }
                    if let (Some(h), false) = (&title, pushed_title) {
                        out.push(Block::Heading(h.clone()));
                        pushed_title = true;
                    }
                    if matches!(key, "correction" | "solution" | "answer" | "reponse") {
                        out.push(Block::Quote(format!(
                            "Correction : {}",
                            clean_ws(
                                &rich_to_blocks(t)
                                    .iter()
                                    .map(|b| b.text().to_string())
                                    .collect::<Vec<_>>()
                                    .join(" ")
                            )
                        )));
                    } else {
                        out.extend(rich_to_blocks(t));
                    }
                }
            }
            // Choix d'un QCM.
            if let Some(choices) = map
                .get("choices")
                .or_else(|| map.get("options"))
                .or_else(|| map.get("answers"))
                .and_then(|x| x.as_array())
            {
                if choices
                    .iter()
                    .all(|c| c.is_string() || c.get("text").is_some())
                {
                    if let (Some(h), false) = (&title, pushed_title) {
                        out.push(Block::Heading(h.clone()));
                    }
                    for c in choices {
                        let t = c
                            .as_str()
                            .map(str::to_string)
                            .unwrap_or_else(|| s(c, "text"));
                        let ok = c
                            .get("isCorrect")
                            .or_else(|| c.get("correct"))
                            .and_then(|x| x.as_bool())
                            .unwrap_or(false);
                        out.push(Block::Item(if ok { format!("{t} ✓") } else { t }));
                    }
                    return;
                }
            }
            for (k, child) in map {
                if child.is_object() || child.is_array() {
                    if matches!(
                        k.as_str(),
                        "author"
                            | "authors"
                            | "user"
                            | "likes"
                            | "comments"
                            | "tags"
                            | "course"
                            | "image"
                            | "images"
                    ) {
                        continue;
                    }
                    harvest(child, out, depth + 1);
                }
            }
        }
        Value::Array(a) => {
            for x in a {
                harvest(x, out, depth + 1);
            }
        }
        _ => {}
    }
}

pub fn workyt_fetch(f: &Found) -> Result<Clip, String> {
    let mut blocks = Vec::new();
    let mut title = f.title.clone();
    let source;
    match f.kind.as_str() {
        "fiches" => {
            let v = net::get_json(&format!("{API}/fiches/{}", f.id))?;
            let d = v.get("data").unwrap_or(&v);
            if !s(d, "title").is_empty() {
                title = s(d, "title");
            }
            blocks = rich_to_blocks(&s(d, "content"));
            let author = d
                .pointer("/author/username")
                .or_else(|| d.pointer("/authors/username"))
                .and_then(|x| x.as_str())
                .unwrap_or("");
            source = if author.is_empty() {
                "Workyt · fiche".to_string()
            } else {
                format!("Workyt · fiche de {author}")
            };
        }
        "forum" => {
            let v = net::get_json(&format!("{API}/forum/questions/{}?page=1&limit=50", f.id))?;
            let q = v.get("question").unwrap_or(&v);
            if !s(q, "title").is_empty() {
                title = s(q, "title");
            }
            for (label, key) in [
                ("Ce que j'ai fait", "/description/whatIDid"),
                ("Ce dont j'ai besoin", "/description/whatINeed"),
            ] {
                let t = q.pointer(key).and_then(|x| x.as_str()).unwrap_or("");
                if !t.trim().is_empty() {
                    blocks.push(Block::Heading(label.into()));
                    blocks.extend(rich_to_blocks(t));
                }
            }
            let answers = v
                .get("answers")
                .and_then(|a| a.as_array())
                .cloned()
                .unwrap_or_default();
            // Réponse validée d'abord, puis les plus aimées.
            let mut answers: Vec<&Value> = answers.iter().collect();
            let score = |a: &Value| {
                let validated = ["isValidated", "validated", "isAccepted", "accepted"]
                    .iter()
                    .any(|k| a.get(*k).and_then(|x| x.as_bool()).unwrap_or(false))
                    || matches!(
                        a.get("status").and_then(|x| x.as_str()),
                        Some("Validée" | "Meilleure Réponse")
                    );
                let likes = a
                    .get("likes")
                    .and_then(|l| l.as_u64().or_else(|| l.as_array().map(|x| x.len() as u64)))
                    .unwrap_or(0);
                (validated, likes)
            };
            answers.sort_by(|a, b| score(b).cmp(&score(a)));
            for (i, a) in answers.iter().take(4).enumerate() {
                let validated = score(a).0;
                blocks.push(Block::Heading(if validated {
                    "Réponse validée".into()
                } else {
                    format!("Réponse {}", i + 1)
                }));
                for b in rich_to_blocks(&s(a, "content")) {
                    blocks.push(match b {
                        Block::Para(t) => Block::Quote(t),
                        other => other,
                    });
                }
            }
            source = "Workyt · forum".into();
        }
        "cours" => {
            let v = net::get_json(&format!("{API}/cours/{}/full", f.id))?;
            let c = v.get("cours").unwrap_or(&v);
            if !s(c, "title").is_empty() {
                title = s(c, "title");
            }
            let desc = s(c, "description");
            if !desc.is_empty() {
                blocks.extend(rich_to_blocks(&desc));
            }
            let sections = c
                .get("sections")
                .and_then(|x| x.as_array())
                .cloned()
                .unwrap_or_default();
            for sec in sections.iter().take(12) {
                let sid = s(sec, "_id");
                blocks.push(Block::Heading(s(sec, "title")));
                match net::get_json(&format!("{API}/cours/{}/sections/{sid}", f.id)) {
                    Ok(sv) => harvest(sv.get("section").unwrap_or(&sv), &mut blocks, 0),
                    Err(_) => {
                        for l in sec
                            .get("lessons")
                            .and_then(|x| x.as_array())
                            .into_iter()
                            .flatten()
                        {
                            blocks.push(Block::Item(s(l, "title")));
                        }
                    }
                }
            }
            source = "Workyt · cours".into();
        }
        _ => return fetch_web(&f.url),
    }
    blocks.retain(|b| !b.text().trim().is_empty());
    blocks.dedup();
    if blocks.is_empty() {
        return Err("Ce contenu est vide ou réservé aux membres connectés.".into());
    }
    Ok(Clip {
        title,
        source,
        url: f.url.clone(),
        blocks,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_extraction_keeps_the_article() {
        let html = r#"<html><head><title>Les volcans - Wikipédia</title><meta property="og:site_name" content="Wikipédia"></head>
        <body><nav><a>Accueil</a><a>Menu</a></nav>
        <main><h1>Les volcans</h1><p>Un <b>volcan</b> est une ouverture dans la croûte terrestre<sup>[1]</sup>.</p>
        <h2>Types</h2><ul><li>Volcan effusif</li><li>Volcan explosif</li></ul>
        <table><tr><td>Etna</td><td>Italie</td></tr></table></main>
        <footer>Mentions légales</footer><script>var x=1;</script></body></html>"#;
        let c = web_page("https://fr.wikipedia.org/wiki/Volcan", html);
        assert_eq!(c.title, "Les volcans");
        assert_eq!(c.source, "Wikipédia");
        assert_eq!(
            c.blocks[0],
            Block::Para("Un **volcan** est une ouverture dans la croûte terrestre.".into())
        );
        assert!(c.blocks.contains(&Block::Heading("Types".into())));
        assert!(c.blocks.contains(&Block::Item("Volcan explosif".into())));
        assert!(c.blocks.contains(&Block::Item("Etna — Italie".into())));
        assert!(
            !c.plain().contains("Mentions")
                && !c.plain().contains("Menu")
                && !c.plain().contains("var x")
        );
    }

    #[test]
    fn markdown_and_unknown_json() {
        let b = markdown_to_blocks(
            "# Les fractions\n\nUne **fraction** partage.\n\n- un demi\n- un tiers\n\n> À retenir",
        );
        assert_eq!(b[0], Block::Heading("Les fractions".into()));
        assert_eq!(b[1], Block::Para("Une **fraction** partage.".into()));
        assert_eq!(b[2], Block::Item("un demi".into()));
        assert_eq!(b[4], Block::Quote("À retenir".into()));
        let v: Value = serde_json::from_str(r#"{"exercise":{"title":"Exo 1","statement":"<p>Calcule 2+2.</p>","correction":"4","author":{"content":"x"}}}"#).unwrap();
        let mut out = Vec::new();
        harvest(&v, &mut out, 0);
        assert_eq!(
            out,
            vec![
                Block::Heading("Exo 1".into()),
                Block::Para("Calcule 2+2.".into()),
                Block::Quote("Correction : 4".into())
            ]
        );
    }
}

#[cfg(test)]
mod live {
    /// `cargo test live_ -- --ignored --nocapture` : vraie page web.
    #[test]
    #[ignore]
    fn live_wikipedia() {
        let c = super::fetch_web("https://fr.wikipedia.org/wiki/Volcan").unwrap();
        println!(
            "titre={} source={} blocs={}",
            c.title,
            c.source,
            c.blocks.len()
        );
        for b in c.blocks.iter().take(12) {
            println!("  {:?}", b);
        }
    }
}
