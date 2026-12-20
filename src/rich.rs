//! Contenu riche à lire (leçons, fiches, messages du forum) : titres, paragraphes avec
//! gras, italique, liens et formules, listes, citations, images, tableaux.
//!
//! Workyt écrit en HTML (éditeur des cours, fiches) ou en Markdown (forum, anciennes
//! fiches). Les formules arrivent sous plusieurs formes : `$…$` et `$$…$$`, `\(…\)` et
//! `\[…\]`, nœuds `data-latex` de l'éditeur, ou HTML déjà rendu par KaTeX (on reprend
//! alors l'annotation TeX d'origine). Tout devient une `Formula` mise en page par le
//! moteur de `math`.

use scraper::{ElementRef, Html, Node};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Style {
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
    /// 1 = exposant, -1 = indice.
    pub shift: i8,
    pub link: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Span {
    Text(String, Style),
    /// Formule dans la phrase (LaTeX).
    Math(String),
    Break,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Callout {
    Definition,
    Property,
    Theorem,
    Note,
    Warning,
    Example,
    Tip,
}

impl Callout {
    pub fn label(self) -> &'static str {
        match self {
            Self::Definition => "Définition",
            Self::Property => "Propriété",
            Self::Theorem => "Théorème",
            Self::Note => "Remarque",
            Self::Warning => "Attention",
            Self::Example => "Exemple",
            Self::Tip => "Astuce",
        }
    }

    fn named(s: &str) -> Option<Self> {
        match s
            .trim_start_matches(|c: char| {
                c.is_whitespace()
                    || matches!(
                        c as u32,
                        0x1F000..=0x1FAFF | 0xFE0F | 0x200D | 0x2B50 | 0x2728 | 0x2705 | 0x274C
                    )
            })
            .trim()
            .trim_end_matches(':')
            .trim()
            .to_lowercase()
            .as_str()
        {
            "definition" | "définition" => Some(Self::Definition),
            "propriete" | "propriété" => Some(Self::Property),
            "theoreme" | "théorème" => Some(Self::Theorem),
            "remarque" => Some(Self::Note),
            "attention" => Some(Self::Warning),
            "exemple" => Some(Self::Example),
            "astuce" => Some(Self::Tip),
            _ => None,
        }
    }

    fn element(el: ElementRef) -> Option<Self> {
        let v = el.value();
        v.attr("blocktype")
            .or_else(|| v.attr("data-block-type"))
            .and_then(Self::named)
            .or_else(|| {
                v.attr("class")?
                    .split_whitespace()
                    .find_map(|s| Self::named(s.trim_start_matches("custom-block-")))
            })
    }

    fn heading(block: &RBlock) -> Option<Self> {
        let spans = match block {
            RBlock::Heading(_, s) | RBlock::Para(s) | RBlock::Quote(s) => s,
            _ => return None,
        };
        match spans.as_slice() {
            [Span::Text(t, st)] if st.bold || matches!(block, RBlock::Heading(..)) => {
                Self::named(t)
            }
            _ => None,
        }
    }
}

/// Certains cours plus anciens utilisent un intertitre au lieu du nœud Workyt.
pub fn course(src: &str) -> Rich {
    let mut blocks = parse(src).into_iter().peekable();
    let mut out = Vec::new();
    while let Some(block) = blocks.next() {
        if let Some(kind) = Callout::heading(&block) {
            let mut body = Vec::new();
            while let Some(next) = blocks.peek() {
                if Callout::heading(next).is_some()
                    || !matches!(
                        next,
                        RBlock::Math(_) | RBlock::Item { .. } | RBlock::Para(_)
                    )
                {
                    break;
                }
                if !body.is_empty() && matches!(next, RBlock::Para(_)) {
                    break;
                }
                body.push(blocks.next().unwrap());
            }
            if !body.is_empty() {
                out.push(RBlock::Callout(kind, body));
                continue;
            }
        }
        out.push(block);
    }
    out
}

#[derive(Clone, Debug, PartialEq)]
pub enum RBlock {
    Callout(Callout, Rich),
    Heading(u8, Vec<Span>),
    Para(Vec<Span>),
    /// Puce : profondeur, numéro (liste numérotée) ou rien.
    Item {
        depth: u8,
        num: Option<u32>,
        spans: Vec<Span>,
    },
    Quote(Vec<Span>),
    /// Formule centrée sur sa propre ligne.
    Math(String),
    Image {
        url: String,
        alt: String,
    },
    Code(String),
    Table(Vec<Vec<Vec<Span>>>),
    Rule,
}

pub type Rich = Vec<RBlock>;

/// Texte brut d'une suite de morceaux ; les formules gardent leur LaTeX entre `$`.
pub fn spans_text(spans: &[Span]) -> String {
    let mut s = String::new();
    for sp in spans {
        match sp {
            Span::Text(t, st) if st.bold => s.push_str(&format!("**{}**", t.trim())),
            Span::Text(t, _) => s.push_str(t),
            Span::Math(m) => s.push_str(&format!("${m}$")),
            Span::Break => s.push(' '),
        }
    }
    clean_ws(&s).replace("** **", " ")
}

/// Même chose, les formules converties en texte lisible (x², √2…).
pub fn spans_plain(spans: &[Span]) -> String {
    let mut s = String::new();
    for sp in spans {
        match sp {
            Span::Text(t, st) if st.bold => s.push_str(&format!("**{}**", t.trim())),
            Span::Text(t, _) => s.push_str(t),
            Span::Math(m) => s.push_str(&crate::math::plain(&crate::math::parse(m))),
            Span::Break => s.push(' '),
        }
    }
    clean_ws(&s).replace("** **", " ")
}

fn clean_ws(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut space = false;
    for c in s.chars() {
        if c.is_whitespace() {
            space = true;
        } else {
            if space && !out.is_empty() {
                out.push(' ');
            }
            space = false;
            out.push(c);
        }
    }
    out
}

/// Choisit l'analyseur : HTML si le texte en a l'air, sinon Markdown.
pub fn parse(src: &str) -> Rich {
    let looks_html = [
        "</p>",
        "<br",
        "</h",
        "</li>",
        "</div>",
        "<img",
        "</span>",
        "</strong>",
        "</table>",
    ]
    .iter()
    .any(|t| src.contains(t));
    let mut out = if looks_html {
        from_html(src)
    } else {
        from_markdown(src)
    };
    tidy(&mut out);
    out
}

/// Retire les blocs vides et fusionne les espaces superflus.
fn tidy(blocks: &mut Rich) {
    for b in blocks.iter_mut() {
        match b {
            RBlock::Callout(kind, body) => {
                tidy(body);
                if body.len() > 1 && Callout::heading(&body[0]) == Some(*kind) {
                    body.remove(0);
                }
            }
            RBlock::Heading(_, s)
            | RBlock::Para(s)
            | RBlock::Quote(s)
            | RBlock::Item { spans: s, .. } => trim_spans(s),
            _ => {}
        }
    }
    blocks.retain(|b| match b {
        RBlock::Heading(_, s)
        | RBlock::Para(s)
        | RBlock::Quote(s)
        | RBlock::Item { spans: s, .. } => !s.is_empty(),
        RBlock::Math(m) => !m.trim().is_empty(),
        RBlock::Code(c) => !c.trim().is_empty(),
        RBlock::Table(rows) => !rows.is_empty(),
        RBlock::Callout(_, body) => !body.is_empty(),
        _ => true,
    });
}

fn trim_spans(s: &mut Vec<Span>) {
    // Espaces multiples fusionnés, bords nettoyés, retours à la ligne en bout retirés.
    let mut out: Vec<Span> = Vec::with_capacity(s.len());
    let mut prev_space = true;
    for sp in s.drain(..) {
        match sp {
            Span::Text(t, st) => {
                let mut buf = String::with_capacity(t.len());
                for c in t.chars() {
                    if c.is_whitespace() {
                        if !prev_space {
                            buf.push(' ');
                        }
                        prev_space = true;
                    } else {
                        buf.push(c);
                        prev_space = false;
                    }
                }
                if buf.is_empty() {
                    continue;
                }
                match out.last_mut() {
                    Some(Span::Text(pt, ps)) if *ps == st => pt.push_str(&buf),
                    _ => out.push(Span::Text(buf, st)),
                }
            }
            Span::Break => {
                if !out.is_empty() && !matches!(out.last(), Some(Span::Break)) {
                    out.push(Span::Break);
                }
                prev_space = true;
            }
            m => {
                out.push(m);
                prev_space = false;
            }
        }
    }
    while matches!(out.last(), Some(Span::Break)) {
        out.pop();
    }
    if let Some(Span::Text(t, _)) = out.last_mut() {
        let n = t.trim_end().len();
        t.truncate(n);
    }
    if matches!(out.last(), Some(Span::Text(t, _)) if t.is_empty()) {
        out.pop();
    }
    *s = out;
}

// ───────────── Formules dans le texte ─────────────

/// Découpe un texte sur les délimiteurs de formules. Renvoie (texte, est_formule, en_bloc).
pub fn split_math(t: &str) -> Vec<(String, bool, bool)> {
    let mut out = Vec::new();
    let b = t.as_bytes();
    let mut i = 0;
    let mut start = 0;
    while i < b.len() {
        let rest = &t[i..];
        let found = if rest.starts_with("$$") {
            t[i + 2..]
                .find("$$")
                .map(|j| (i + 2, i + 2 + j, i + 4 + j, true))
        } else if rest.starts_with("\\[") {
            t[i + 2..]
                .find("\\]")
                .map(|j| (i + 2, i + 2 + j, i + 4 + j, true))
        } else if rest.starts_with("\\(") {
            t[i + 2..]
                .find("\\)")
                .map(|j| (i + 2, i + 2 + j, i + 4 + j, false))
        } else if b[i] == b'$' && (i == 0 || b[i - 1] != b'\\') {
            // `$…$` sur une ligne, sans espace juste après l'ouverture (« 5 $ et 6 $ » reste du texte).
            let after = &t[i + 1..];
            match after.find(['$', '\n']) {
                Some(j)
                    if after.as_bytes()[j] == b'$'
                        && j > 0
                        && !after.starts_with(' ')
                        && !after[..j].ends_with(' ') =>
                {
                    Some((i + 1, i + 1 + j, i + 2 + j, false))
                }
                _ => None,
            }
        } else {
            None
        };
        if let Some((a, z, next, block)) = found {
            if start < i {
                out.push((t[start..i].to_string(), false, false));
            }
            out.push((t[a..z].trim().to_string(), true, block));
            i = next;
            start = next;
        } else {
            i += rest.chars().next().map_or(1, char::len_utf8);
        }
    }
    if start < t.len() {
        out.push((t[start..].to_string(), false, false));
    }
    out
}

// ───────────── HTML ─────────────

const SKIP: &[&str] = &[
    "script", "style", "noscript", "button", "svg", "iframe", "select", "template", "input",
    "textarea", "form", "nav",
];

struct Builder {
    out: Rich,
    spans: Vec<Span>,
}

impl Builder {
    fn flush_para(&mut self) {
        if !self.spans.is_empty() {
            let s = std::mem::take(&mut self.spans);
            self.out.push(RBlock::Para(s));
        }
    }

    /// Ajoute du texte en découpant les formules ; une formule en bloc coupe le paragraphe.
    fn text(&mut self, t: &str, st: &Style) {
        if st.code || !(t.contains('$') || t.contains("\\(") || t.contains("\\[")) {
            self.spans.push(Span::Text(t.to_string(), st.clone()));
            return;
        }
        for (s, math, block) in split_math(t) {
            if !math {
                self.spans.push(Span::Text(s, st.clone()));
            } else if block {
                self.flush_para();
                self.out.push(RBlock::Math(s));
            } else {
                self.spans.push(Span::Math(s));
            }
        }
    }
}

/// Formule portée par un élément : nœud `data-latex`, ou rendu KaTeX/MathJax.
fn element_math(el: ElementRef) -> Option<(String, bool)> {
    let v = el.value();
    let class = v.attr("class").unwrap_or("");
    if let Some(l) = v.attr("data-latex").or_else(|| v.attr("data-formula")) {
        let block = matches!(v.attr("data-display"), Some("1" | "true" | "block"))
            || v.attr("data-math-block").is_some()
            || v.attr("data-type").is_some_and(|t| t.contains("block"))
            || (v.name() == "div" && v.attr("data-math-inline").is_none());
        return Some((l.to_string(), block));
    }
    if v.name() == "math"
        || class
            .split_whitespace()
            .any(|c| c == "katex" || c == "katex-display" || c == "MathJax")
    {
        let tex = el
            .descendants()
            .filter_map(ElementRef::wrap)
            .find(|d| {
                d.value().name() == "annotation"
                    && d.value()
                        .attr("encoding")
                        .is_some_and(|e| e.contains("tex"))
            })
            .map(|a| a.text().collect::<String>());
        let block = class.contains("katex-display") || v.attr("display") == Some("block");
        return tex.map(|t| (t.trim().to_string(), block));
    }
    None
}

fn inline_into(el: ElementRef, st: &Style, b: &mut Builder) {
    for child in el.children() {
        match child.value() {
            Node::Text(t) => b.text(t, st),
            Node::Element(e) => {
                let name = e.name();
                if SKIP.contains(&name) {
                    continue;
                }
                let Some(c) = ElementRef::wrap(child) else {
                    continue;
                };
                if let Some((latex, block)) = element_math(c) {
                    if block {
                        b.flush_para();
                        b.out.push(RBlock::Math(latex));
                    } else {
                        b.spans.push(Span::Math(latex));
                    }
                    continue;
                }
                let mut s = st.clone();
                match name {
                    "br" => {
                        b.spans.push(Span::Break);
                        continue;
                    }
                    "strong" | "b" => s.bold = true,
                    "em" | "i" => s.italic = true,
                    "code" | "kbd" => s.code = true,
                    "sup" => s.shift = 1,
                    "sub" => s.shift = -1,
                    "a" => s.link = e.attr("href").map(str::to_string),
                    "img" => {
                        // Image au milieu d'un paragraphe : elle passe sur sa propre ligne.
                        if let Some(src) = e.attr("src") {
                            b.flush_para();
                            b.out.push(RBlock::Image {
                                url: src.to_string(),
                                alt: e.attr("alt").unwrap_or("").to_string(),
                            });
                        }
                        continue;
                    }
                    "span" | "mark" | "u" | "font" | "small" | "abbr" | "s" | "del" | "label" => {}
                    _ if is_block(name) => {
                        // Bloc caché dans un élément en ligne (HTML approximatif) : on le traite comme tel.
                        b.flush_para();
                        block_into(c, 0, b);
                        continue;
                    }
                    _ => {}
                }
                // Les renvois de notes [1] n'ont pas d'intérêt à la lecture.
                if name == "sup" && c.text().collect::<String>().trim_start().starts_with('[') {
                    continue;
                }
                inline_into(c, &s, b);
            }
            _ => {}
        }
    }
}

fn is_block(name: &str) -> bool {
    matches!(
        name,
        "p" | "div"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "ul"
            | "ol"
            | "li"
            | "blockquote"
            | "pre"
            | "table"
            | "hr"
            | "section"
            | "article"
            | "figure"
            | "header"
            | "footer"
            | "main"
            | "aside"
            | "details"
            | "summary"
            | "dl"
            | "dt"
            | "dd"
            | "figcaption"
    )
}

/// Morceaux en ligne d'un élément (titre, cellule, puce…).
fn spans_of(el: ElementRef) -> (Vec<Span>, Rich) {
    let mut b = Builder {
        out: Vec::new(),
        spans: Vec::new(),
    };
    inline_into(el, &Style::default(), &mut b);
    (b.spans, b.out)
}

fn block_into(el: ElementRef, depth: u8, b: &mut Builder) {
    for child in el.children() {
        let Some(c) = ElementRef::wrap(child) else {
            if let Node::Text(t) = child.value() {
                b.text(t, &Style::default());
            }
            continue;
        };
        let name = c.value().name();
        if SKIP.contains(&name) {
            continue;
        }
        if let Some((latex, block)) = element_math(c) {
            if block {
                b.flush_para();
                b.out.push(RBlock::Math(latex));
            } else {
                b.spans.push(Span::Math(latex));
            }
            continue;
        }
        if matches!(name, "div" | "aside" | "section" | "blockquote") {
            if let Some(kind) = Callout::element(c) {
                b.flush_para();
                let mut inner = Builder {
                    out: Vec::new(),
                    spans: Vec::new(),
                };
                block_into(c, depth, &mut inner);
                inner.flush_para();
                b.out.push(RBlock::Callout(kind, inner.out));
                continue;
            }
        }
        if !is_block(name) && name != "img" {
            // Contenu en ligne au niveau bloc : il rejoint le paragraphe en cours.
            let mut tmp = Builder {
                out: Vec::new(),
                spans: std::mem::take(&mut b.spans),
            };
            let mut s = Style::default();
            match name {
                "strong" | "b" => s.bold = true,
                "em" | "i" => s.italic = true,
                "a" => s.link = c.value().attr("href").map(str::to_string),
                "br" => {
                    tmp.spans.push(Span::Break);
                }
                _ => {}
            }
            if name != "br" {
                inline_into(c, &s, &mut tmp);
            }
            b.spans = tmp.spans;
            if !tmp.out.is_empty() {
                let keep = std::mem::take(&mut b.spans);
                b.flush_para();
                b.out.extend(tmp.out);
                b.spans = keep;
            }
            continue;
        }
        b.flush_para();
        match name {
            "img" => {
                if let Some(src) = c.value().attr("src") {
                    b.out.push(RBlock::Image {
                        url: src.to_string(),
                        alt: c.value().attr("alt").unwrap_or("").to_string(),
                    });
                }
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                let level = name[1..].parse::<u8>().unwrap_or(2);
                let (s, extra) = spans_of(c);
                b.out.push(RBlock::Heading(level, s));
                b.out.extend(extra);
            }
            "p" | "dd" | "figcaption" | "summary" | "dt" => {
                let mut inner = Builder {
                    out: Vec::new(),
                    spans: Vec::new(),
                };
                let st = Style {
                    bold: name == "dt" || name == "summary",
                    italic: name == "figcaption",
                    ..Default::default()
                };
                inline_into(c, &st, &mut inner);
                inner.flush_para();
                b.out.extend(inner.out);
            }
            "ul" | "ol" => {
                let mut n = c
                    .value()
                    .attr("start")
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(1u32);
                for li in c
                    .children()
                    .filter_map(ElementRef::wrap)
                    .filter(|x| x.value().name() == "li")
                {
                    // Texte direct de la puce (paragraphes compris), puis ses sous-listes.
                    let mut inner = Builder {
                        out: Vec::new(),
                        spans: Vec::new(),
                    };
                    let mut nested = Vec::new();
                    for part in li.children() {
                        match ElementRef::wrap(part) {
                            Some(p) if matches!(p.value().name(), "ul" | "ol") => nested.push(p),
                            Some(p) if p.value().name() == "p" => {
                                if !inner.spans.is_empty() {
                                    inner.spans.push(Span::Break);
                                }
                                inline_into(p, &Style::default(), &mut inner);
                            }
                            Some(p) => {
                                let wrapper = Builder {
                                    out: Vec::new(),
                                    spans: std::mem::take(&mut inner.spans),
                                };
                                let mut w = wrapper;
                                if let Some((tex, _)) = element_math(p) {
                                    w.spans.push(Span::Math(tex));
                                } else if is_block(p.value().name()) {
                                    block_into(p, depth + 1, &mut w);
                                } else {
                                    let mut s = Style::default();
                                    match p.value().name() {
                                        "strong" | "b" => s.bold = true,
                                        "em" | "i" => s.italic = true,
                                        _ => {}
                                    }
                                    if p.value().name() == "br" {
                                        w.spans.push(Span::Break);
                                    } else {
                                        inline_into(p, &s, &mut w);
                                    }
                                }
                                inner.spans = w.spans;
                                inner.out.extend(w.out);
                            }
                            None => {
                                if let Node::Text(t) = part.value() {
                                    inner.text(t, &Style::default());
                                }
                            }
                        }
                    }
                    let num = if name == "ol" { Some(n) } else { None };
                    inner.flush_para();
                    if let Some(first) = inner.out.first_mut() {
                        if let RBlock::Para(s) = first {
                            *first = RBlock::Item {
                                depth,
                                num,
                                spans: std::mem::take(s),
                            };
                        } else if let RBlock::Math(m) = first {
                            *first = RBlock::Item {
                                depth,
                                num,
                                spans: vec![Span::Math(std::mem::take(m))],
                            };
                        }
                    }
                    b.out.extend(inner.out);
                    for list in nested {
                        let mut sub = Builder {
                            out: Vec::new(),
                            spans: Vec::new(),
                        };
                        // La sous-liste est traitée comme un enfant direct, un cran plus loin.
                        sub_list(list, depth + 1, &mut sub);
                        b.out.extend(sub.out);
                    }
                    n += 1;
                }
            }
            "blockquote" => {
                let mut inner = Builder {
                    out: Vec::new(),
                    spans: Vec::new(),
                };
                block_into(c, depth, &mut inner);
                inner.flush_para();
                for blk in inner.out {
                    b.out.push(match blk {
                        RBlock::Para(s) => RBlock::Quote(s),
                        other => other,
                    });
                }
            }
            "pre" => b.out.push(RBlock::Code(
                c.text().collect::<String>().trim_end().to_string(),
            )),
            "hr" => b.out.push(RBlock::Rule),
            "table" => {
                let mut rows = Vec::new();
                for tr in c
                    .descendants()
                    .filter_map(ElementRef::wrap)
                    .filter(|x| x.value().name() == "tr")
                {
                    let cells: Vec<Vec<Span>> = tr
                        .children()
                        .filter_map(ElementRef::wrap)
                        .filter(|x| matches!(x.value().name(), "td" | "th"))
                        .map(|cell| {
                            let (tail, before) = spans_of(cell);
                            let mut s = Vec::new();
                            for block in before {
                                match block {
                                    RBlock::Para(spans) => s.extend(spans),
                                    RBlock::Math(m) => s.push(Span::Math(m)),
                                    _ => {}
                                }
                            }
                            s.extend(tail);
                            if cell.value().name() == "th" {
                                for sp in &mut s {
                                    if let Span::Text(_, st) = sp {
                                        st.bold = true;
                                    }
                                }
                            }
                            trim_spans(&mut s);
                            s
                        })
                        .collect();
                    if !cells.is_empty() {
                        rows.push(cells);
                    }
                }
                b.out.push(RBlock::Table(rows));
            }
            _ => block_into(c, depth, b),
        }
        if b.out.len() > 4000 {
            return;
        }
    }
    b.flush_para();
}

fn sub_list(list: ElementRef, depth: u8, b: &mut Builder) {
    // On enveloppe la liste dans un parent fictif : block_into parcourt ses enfants.
    let html = format!("<div>{}</div>", list.html());
    let frag = Html::parse_fragment(&html);
    if let Some(div) = frag
        .root_element()
        .children()
        .filter_map(ElementRef::wrap)
        .next()
    {
        block_into(div, depth, b);
    }
}

pub fn from_html(html: &str) -> Rich {
    let doc = Html::parse_fragment(html);
    let mut b = Builder {
        out: Vec::new(),
        spans: Vec::new(),
    };
    block_into(doc.root_element(), 0, &mut b);
    b.flush_para();
    b.out
}

// ───────────── Markdown ─────────────

pub fn from_markdown(md: &str) -> Rich {
    use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
    let opts = Options::ENABLE_MATH | Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
    // Convertir les délimiteurs avant que Markdown ne consomme les antislashs.
    // Les exemples de code doivent rester littéraux.
    let mut normalized = String::new();
    let md = if md.contains("\\(") || md.contains("\\[") {
        let convert = |s: &str, dest: &mut String| {
            for (text, math, display) in split_math(s) {
                let sep = if !math {
                    ""
                } else if display {
                    "$$"
                } else {
                    "$"
                };
                dest.push_str(sep);
                dest.push_str(&text);
                dest.push_str(sep);
            }
        };
        let mut from = 0;
        for (ev, range) in Parser::new_ext(md, opts).into_offset_iter() {
            if matches!(ev, Event::Code(_) | Event::Start(Tag::CodeBlock(_))) && range.start >= from
            {
                convert(&md[from..range.start], &mut normalized);
                normalized.push_str(&md[range.clone()]);
                from = range.end;
            }
        }
        convert(&md[from..], &mut normalized);
        normalized.as_str()
    } else {
        md
    };
    let mut out: Rich = Vec::new();
    let mut spans: Vec<Span> = Vec::new();
    let mut st = Style::default();
    // Contexte du bloc en cours.
    let mut heading: Option<u8> = None;
    let mut quote = 0;
    let mut lists: Vec<Option<u32>> = Vec::new();
    let mut in_item = false;
    let mut code: Option<String> = None;
    let mut table: Option<Vec<Vec<Vec<Span>>>> = None;
    let mut row: Vec<Vec<Span>> = Vec::new();

    fn flush(
        spans: &mut Vec<Span>,
        out: &mut Rich,
        heading: Option<u8>,
        quote: i32,
        lists: &mut [Option<u32>],
        in_item: bool,
    ) {
        if spans.is_empty() {
            return;
        }
        let s = std::mem::take(spans);
        out.push(if let Some(l) = heading {
            RBlock::Heading(l, s)
        } else if in_item {
            let depth = lists.len().saturating_sub(1) as u8;
            let num = lists.last().copied().flatten();
            if let Some(Some(n)) = lists.last_mut() {
                *n += 1;
            }
            RBlock::Item {
                depth,
                num,
                spans: s,
            }
        } else if quote > 0 {
            RBlock::Quote(s)
        } else {
            RBlock::Para(s)
        });
    }

    for ev in Parser::new_ext(md, opts) {
        if let Some(c) = code.as_mut() {
            match ev {
                Event::Text(t) => c.push_str(&t),
                Event::End(TagEnd::CodeBlock) => {
                    out.push(RBlock::Code(
                        code.take().unwrap_or_default().trim_end().to_string(),
                    ));
                }
                _ => {}
            }
            continue;
        }
        match ev {
            Event::Start(Tag::Heading { level, .. }) => {
                flush(&mut spans, &mut out, heading, quote, &mut lists, in_item);
                heading = Some(level as u8);
            }
            Event::End(TagEnd::Heading(_)) => {
                flush(&mut spans, &mut out, heading, quote, &mut lists, in_item);
                heading = None;
            }
            Event::Start(Tag::BlockQuote(_)) => {
                flush(&mut spans, &mut out, heading, quote, &mut lists, in_item);
                quote += 1;
            }
            Event::End(TagEnd::BlockQuote(_)) => {
                flush(&mut spans, &mut out, heading, quote, &mut lists, in_item);
                quote -= 1;
            }
            Event::Start(Tag::List(first)) => {
                flush(&mut spans, &mut out, heading, quote, &mut lists, in_item);
                lists.push(first.map(|n| n as u32));
            }
            Event::End(TagEnd::List(_)) => {
                flush(&mut spans, &mut out, heading, quote, &mut lists, in_item);
                lists.pop();
                in_item = !lists.is_empty();
            }
            Event::Start(Tag::Item) => {
                flush(&mut spans, &mut out, heading, quote, &mut lists, in_item);
                in_item = true;
            }
            Event::End(TagEnd::Item) => {
                flush(&mut spans, &mut out, heading, quote, &mut lists, in_item)
            }
            Event::End(TagEnd::Paragraph) => {
                if in_item {
                    // Plusieurs paragraphes dans une puce : simple retour à la ligne.
                    if !spans.is_empty() {
                        spans.push(Span::Break);
                    }
                } else {
                    flush(&mut spans, &mut out, heading, quote, &mut lists, in_item);
                }
            }
            Event::Start(Tag::CodeBlock(_)) => {
                flush(&mut spans, &mut out, heading, quote, &mut lists, in_item);
                code = Some(String::new());
            }
            Event::Start(Tag::Strong) => st.bold = true,
            Event::End(TagEnd::Strong) => st.bold = false,
            Event::Start(Tag::Emphasis) => st.italic = true,
            Event::End(TagEnd::Emphasis) => st.italic = false,
            Event::Start(Tag::Link { dest_url, .. }) => st.link = Some(dest_url.to_string()),
            Event::End(TagEnd::Link) => st.link = None,
            Event::Start(Tag::Image { dest_url, .. }) => {
                flush(&mut spans, &mut out, heading, quote, &mut lists, in_item);
                out.push(RBlock::Image {
                    url: dest_url.to_string(),
                    alt: String::new(),
                });
            }
            Event::Start(Tag::Table(_)) => {
                flush(&mut spans, &mut out, heading, quote, &mut lists, in_item);
                table = Some(Vec::new());
            }
            Event::End(TagEnd::Table) => {
                if let Some(t) = table.take() {
                    out.push(RBlock::Table(t));
                }
            }
            Event::End(TagEnd::TableHead) | Event::End(TagEnd::TableRow) => {
                if let Some(t) = table.as_mut() {
                    t.push(std::mem::take(&mut row));
                }
            }
            Event::End(TagEnd::TableCell) => {
                let mut cell = std::mem::take(&mut spans);
                trim_spans(&mut cell);
                row.push(cell);
            }
            Event::Text(t) => {
                // Les `\(…\)` ne sont pas reconnus par l'option maths de pulldown-cmark.
                if t.contains("\\(") || t.contains("\\[") {
                    for (s, math, _) in split_math(&t) {
                        spans.push(if math {
                            Span::Math(s)
                        } else {
                            Span::Text(s, st.clone())
                        });
                    }
                } else {
                    spans.push(Span::Text(t.to_string(), st.clone()));
                }
            }
            Event::Code(t) => spans.push(Span::Text(
                t.to_string(),
                Style {
                    code: true,
                    ..st.clone()
                },
            )),
            Event::InlineMath(m) => spans.push(Span::Math(m.to_string())),
            Event::DisplayMath(m) if table.is_some() || heading.is_some() || in_item => {
                spans.push(Span::Math(m.trim().to_string()));
            }
            Event::DisplayMath(m) => {
                flush(&mut spans, &mut out, heading, quote, &mut lists, in_item);
                out.push(RBlock::Math(m.trim().to_string()));
            }
            Event::Html(h) | Event::InlineHtml(h) => {
                let inner = from_html(&h);
                if inner.is_empty() {
                    if h.trim_start().starts_with("<br") {
                        spans.push(Span::Break);
                    }
                    continue;
                }
                // Petit morceau en ligne (<sup>2</sup>…) : il reste dans le paragraphe.
                if let [RBlock::Para(s)] = inner.as_slice() {
                    spans.extend(s.iter().cloned());
                } else {
                    flush(&mut spans, &mut out, heading, quote, &mut lists, in_item);
                    out.extend(inner);
                }
            }
            Event::SoftBreak => spans.push(Span::Text(" ".into(), st.clone())),
            Event::HardBreak => spans.push(Span::Break),
            Event::Rule => {
                flush(&mut spans, &mut out, heading, quote, &mut lists, in_item);
                out.push(RBlock::Rule);
            }
            _ => {}
        }
    }
    flush(&mut spans, &mut out, heading, quote, &mut lists, in_item);
    out
}

/// Version simple, pour la fiche et l'IA : blocs de texte, formules seules gardées à part.
pub fn to_blocks(rich: &Rich) -> Vec<crate::sources::Block> {
    use crate::sources::Block;
    let mut out = Vec::new();
    for b in rich {
        match b {
            RBlock::Callout(kind, body) => {
                out.push(Block::Heading(kind.label().into()));
                out.extend(to_blocks(body));
            }
            RBlock::Heading(_, s) => out.push(Block::Heading(spans_plain(s).replace("**", ""))),
            RBlock::Para(s) => out.push(Block::Para(spans_plain(s))),
            RBlock::Item { spans, .. } => out.push(Block::Item(spans_plain(spans))),
            RBlock::Quote(s) => out.push(Block::Quote(spans_plain(s))),
            RBlock::Math(m) => out.push(Block::Math(m.clone())),
            RBlock::Code(c) => out.push(Block::Para(c.clone())),
            RBlock::Table(rows) => {
                for r in rows {
                    out.push(Block::Item(
                        r.iter()
                            .map(|c| spans_plain(c))
                            .collect::<Vec<_>>()
                            .join(" — "),
                    ));
                }
            }
            RBlock::Image { .. } | RBlock::Rule => {}
        }
    }
    out.retain(|b| !b.text().trim().is_empty());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(s: &str) -> Span {
        Span::Text(s.into(), Style::default())
    }

    #[test]
    fn dollars_become_formulas() {
        let p = split_math("Soit $x^2$ et $$\\frac{1}{2}$$ fin, 5 $ et 6 $.");
        assert_eq!(p[1], ("x^2".into(), true, false));
        assert_eq!(p[3], ("\\frac{1}{2}".into(), true, true));
        assert!(p.last().unwrap().0.contains("5 $ et 6 $"));
    }

    #[test]
    fn html_lesson() {
        let r = parse(
            r#"<h2>Les fractions</h2><p>Une <strong>fraction</strong> s'écrit $\frac{a}{b}$.</p>
            <ul><li>un demi</li><li>un tiers<ul><li>sous-puce</li></ul></li></ul>
            <div data-math-block="true" data-latex="a^2+b^2=c^2"></div>
            <p><span data-type="inline-math" data-latex="\pi"></span> vaut 3,14.</p>
            <p>H<sub>2</sub>O</p><img src="/img/a.png" alt="figure">"#,
        );
        assert_eq!(r[0], RBlock::Heading(2, vec![t("Les fractions")]));
        match &r[1] {
            RBlock::Para(s) => {
                assert!(s.contains(&Span::Math("\\frac{a}{b}".into())));
                assert!(s
                    .iter()
                    .any(|x| matches!(x, Span::Text(t, st) if t == "fraction" && st.bold)));
            }
            other => panic!("{other:?}"),
        }
        assert!(matches!(
            &r[2],
            RBlock::Item {
                depth: 0,
                num: None,
                ..
            }
        ));
        assert!(matches!(&r[4], RBlock::Item { depth: 1, .. }));
        assert_eq!(r[5], RBlock::Math("a^2+b^2=c^2".into()));
        assert!(matches!(&r[6], RBlock::Para(s) if s[0] == Span::Math("\\pi".into())));
        assert!(
            matches!(&r[7], RBlock::Para(s) if s.iter().any(|x| matches!(x, Span::Text(t, st) if t == "2" && st.shift == -1)))
        );
        assert!(matches!(&r[8], RBlock::Image { url, .. } if url == "/img/a.png"));
    }

    #[test]
    fn markdown_forum() {
        let r = parse("## Aide\n\nJ'ai essayé $x+1=3$ :\n\n1. d'abord\n2. ensuite\n\n$$\nx = 2\n$$\n\n> merci **beaucoup**");
        assert_eq!(r[0], RBlock::Heading(2, vec![t("Aide")]));
        assert!(matches!(&r[1], RBlock::Para(s) if s.contains(&Span::Math("x+1=3".into()))));
        assert!(matches!(&r[2], RBlock::Item { num: Some(1), .. }));
        assert!(matches!(&r[3], RBlock::Item { num: Some(2), .. }));
        assert_eq!(r[4], RBlock::Math("x = 2".into()));
        assert!(matches!(&r[5], RBlock::Quote(_)));
    }

    #[test]
    fn katex_annotation_is_recovered() {
        let r = parse(
            r#"<p>On a <span class="katex"><span class="katex-mathml"><math><semantics><mrow></mrow><annotation encoding="application/x-tex">\sqrt{2}</annotation></semantics></math></span><span class="katex-html">√2</span></span> environ.</p>"#,
        );
        assert!(
            matches!(&r[0], RBlock::Para(s) if s.contains(&Span::Math("\\sqrt{2}".into()))),
            "{r:?}"
        );
    }
}

#[cfg(test)]
mod course_tests {
    use super::*;
    #[test]
    fn workyt_labels_and_nested_formulas() {
        for name in [
            "definition",
            "propriete",
            "theoreme",
            "remarque",
            "attention",
            "exemple",
            "astuce",
        ] {
            let doc = course(&format!(
                r#"<div data-custom-block="" blocktype="{name}"><p><strong>{name} :</strong></p><p>Soit $x_1$.</p><div data-latex="\frac12"></div></div>"#
            ));
            let [RBlock::Callout(kind, inner)] = doc.as_slice() else {
                panic!("{doc:?}")
            };
            assert_eq!(Some(*kind), Callout::named(name));
            assert_eq!(inner.len(), 2);
            assert_eq!(inner[1], RBlock::Math(r"\frac12".into()));
            assert!(crate::ui::reader::plain(&doc).contains(kind.label()));
        }
        let doc = course("## Définition\n\nSoit $x$.\n\n## Suite");
        assert!(matches!(
            &doc[..],
            [RBlock::Callout(Callout::Definition, _), RBlock::Heading(..)]
        ));
    }

    #[test]
    fn tex_delimiters_code_lists_and_tables() {
        let doc =
            course("1. Soit \\(u_{n+1}\\).\n2. Calculer $u_0$.\n\n\\[\\frac{1}{2}\\]\n\n`\\(x\\)`");
        assert!(
            matches!(&doc[0], RBlock::Item{num: Some(1), spans, ..} if spans.contains(&Span::Math("u_{n+1}".into()))),
            "{doc:?}"
        );
        assert_eq!(doc[2], RBlock::Math(r"\frac{1}{2}".into()));
        assert!(
            matches!(&doc[3], RBlock::Para(s) if matches!(&s[..], [Span::Text(t, st)] if st.code && t == r"\(x\)"))
        );
        let doc = course(
            r#"<ol><li><span data-latex="x^2"></span> puis $$y$$ et $z$</li></ol><table><tr><td>$$a+b$$</td></tr></table>"#,
        );
        assert!(
            matches!(&doc[0], RBlock::Item {spans, ..} if spans[0] == Span::Math("x^2".into()))
        );
        assert_eq!(doc[1], RBlock::Math("y".into()));
        assert!(
            matches!(doc.last(), Some(RBlock::Table(rows)) if rows[0][0][0] == Span::Math("a+b".into()))
        );
    }
}
