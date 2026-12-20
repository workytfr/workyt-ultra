//! Analyse lexicale : découpe le texte en jetons, en produisant les jetons
//! INDENT / DEDENT de l'indentation et NEWLINE en fin de ligne logique.

use super::Fault;

#[derive(Debug, Clone, PartialEq)]
pub enum T {
    Name(String),
    Int(i64),
    Float(f64),
    Str(String),
    /// f-string : contenu brut (échappements traités), accolades à analyser.
    FStr(String),
    Op(&'static str),
    Newline,
    Indent,
    Dedent,
    Eof,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub t: T,
    pub line: usize,
}

/// Opérateurs, du plus long au plus court (recherche du plus long préfixe).
const OPS: &[&str] = &[
    "**=", "//=", "**", "//", "==", "!=", "<=", ">=", "+=", "-=", "*=", "/=", "%=", "->", "+", "-",
    "*", "/", "%", "<", ">", "=", "(", ")", "[", "]", "{", "}", ",", ":", ".", ";",
];

impl T {
    /// Forme courte d'un jeton, pour les messages d'erreur.
    pub fn describe(&self) -> String {
        match self {
            T::Name(n) => n.clone(),
            T::Int(i) => i.to_string(),
            T::Float(f) => f.to_string(),
            T::Str(s) | T::FStr(s) => format!("\"{}\"", s.chars().take(20).collect::<String>()),
            T::Op(o) => o.to_string(),
            T::Newline => "fin de ligne".into(),
            T::Indent => "indentation".into(),
            T::Dedent => "fin de bloc".into(),
            T::Eof => "fin du programme".into(),
        }
    }
}

pub fn lex(src: &str) -> Result<Vec<Token>, Fault> {
    let c: Vec<char> = src.chars().collect();
    let n = c.len();
    let mut i = 0;
    let mut line = 1;
    let mut toks: Vec<Token> = Vec::new();
    let mut indents = vec![0usize];
    let mut brackets: Vec<(char, usize)> = Vec::new();
    let mut line_start = true;
    let push = |toks: &mut Vec<Token>, t: T, line: usize| toks.push(Token { t, line });

    while i < n {
        if line_start {
            line_start = false;
            if brackets.is_empty() {
                // Mesure du retrait (une tabulation avance au multiple de 8 suivant).
                let mut col = 0;
                while i < n && matches!(c[i], ' ' | '\t' | '\x0c') {
                    col = if c[i] == '\t' {
                        (col / 8 + 1) * 8
                    } else {
                        col + 1
                    };
                    i += 1;
                }
                // Lignes vides et lignes de commentaire : le retrait ne compte pas.
                if i >= n || matches!(c[i], '\n' | '\r' | '#') {
                    continue;
                }
                let cur = *indents.last().unwrap_or(&0);
                if col > cur {
                    indents.push(col);
                    push(&mut toks, T::Indent, line);
                } else if col < cur {
                    while col < *indents.last().unwrap_or(&0) {
                        indents.pop();
                        push(&mut toks, T::Dedent, line);
                    }
                    if col != *indents.last().unwrap_or(&0) {
                        return Err(Fault::at(line, "indentation incohérente : ce retrait ne correspond à aucun bloc au-dessus"));
                    }
                }
            }
            continue;
        }
        let ch = c[i];
        match ch {
            '\n' => {
                if brackets.is_empty()
                    && !matches!(toks.last().map(|t| &t.t), None | Some(T::Newline))
                {
                    push(&mut toks, T::Newline, line);
                }
                line += 1;
                i += 1;
                line_start = true;
            }
            ' ' | '\t' | '\r' | '\x0c' => i += 1,
            '#' => {
                while i < n && c[i] != '\n' {
                    i += 1;
                }
            }
            '\\' => {
                // Continuation de ligne.
                let mut j = i + 1;
                while j < n && c[j] == '\r' {
                    j += 1;
                }
                if j < n && c[j] == '\n' {
                    i = j + 1;
                    line += 1;
                } else if j >= n {
                    i = j;
                } else {
                    return Err(Fault::at(line, "caractère « \\ » inattendu"));
                }
            }
            '"' | '\'' => {
                let (s, ni, nl) = read_string(&c, i, line, false)?;
                push(&mut toks, T::Str(s), line);
                i = ni;
                line = nl;
            }
            _ if ch.is_ascii_digit() || (ch == '.' && i + 1 < n && c[i + 1].is_ascii_digit()) => {
                let (t, ni) = read_number(&c, i, line)?;
                push(&mut toks, t, line);
                i = ni;
            }
            _ if ch.is_alphabetic() || ch == '_' => {
                let st = i;
                while i < n && (c[i].is_alphanumeric() || c[i] == '_') {
                    i += 1;
                }
                let w: String = c[st..i].iter().collect();
                let lw = w.to_ascii_lowercase();
                let prefix = matches!(lw.as_str(), "f" | "r" | "fr" | "rf" | "b" | "u");
                if prefix && i < n && (c[i] == '"' || c[i] == '\'') {
                    let (s, ni, nl) = read_string(&c, i, line, lw.contains('r'))?;
                    push(
                        &mut toks,
                        if lw.contains('f') {
                            T::FStr(s)
                        } else {
                            T::Str(s)
                        },
                        line,
                    );
                    i = ni;
                    line = nl;
                } else {
                    push(&mut toks, T::Name(w), line);
                }
            }
            _ => {
                let Some(op) = OPS.iter().find(|op| {
                    op.chars()
                        .enumerate()
                        .all(|(k, oc)| c.get(i + k) == Some(&oc))
                }) else {
                    let hint = if "«»“”‘’".contains(ch) {
                        " (utilise des guillemets droits \" ou ')"
                    } else if ch == '×' || ch == '÷' {
                        " (en Python, on multiplie avec * et on divise avec /)"
                    } else {
                        ""
                    };
                    return Err(Fault::at(
                        line,
                        format!("caractère « {ch} » inattendu{hint}"),
                    ));
                };
                match *op {
                    "(" | "[" | "{" => brackets.push((ch, line)),
                    ")" | "]" | "}" => {
                        let open = match ch {
                            ')' => '(',
                            ']' => '[',
                            _ => '{',
                        };
                        match brackets.pop() {
                            Some((o, _)) if o == open => {}
                            Some((o, l)) => {
                                return Err(Fault::at(line, format!("« {ch} » ne correspond pas au « {o} » ouvert ligne {l}")))
                            }
                            None => {
                                return Err(Fault::at(
                                    line,
                                    format!("« {ch} » en trop : aucune parenthèse ouverte ne lui correspond"),
                                ))
                            }
                        }
                    }
                    _ => {}
                }
                push(&mut toks, T::Op(op), line);
                i += op.len();
            }
        }
    }
    if let Some((o, l)) = brackets.first() {
        let close = match o {
            '(' => ')',
            '[' => ']',
            _ => '}',
        };
        return Err(Fault::at(
            *l,
            format!("« {o} » ouvert ici n'est jamais fermé (il manque « {close} »)"),
        ));
    }
    if !matches!(toks.last().map(|t| &t.t), None | Some(T::Newline)) {
        push(&mut toks, T::Newline, line);
    }
    while indents.len() > 1 {
        indents.pop();
        push(&mut toks, T::Dedent, line);
    }
    push(&mut toks, T::Eof, line);
    Ok(toks)
}

/// Lit une chaîne qui commence au guillemet `c[i]`. Renvoie (contenu,
/// position après la chaîne, ligne après la chaîne).
fn read_string(
    c: &[char],
    i: usize,
    line: usize,
    raw: bool,
) -> Result<(String, usize, usize), Fault> {
    let n = c.len();
    let q = c[i];
    let triple = i + 2 < n && c[i + 1] == q && c[i + 2] == q;
    let unclosed = || {
        Fault::at(
            line,
            "chaîne de caractères non fermée : il manque le guillemet fermant",
        )
    };
    let mut j = i + if triple { 3 } else { 1 };
    let mut cur = line;
    let mut s = String::new();
    loop {
        if j >= n {
            return Err(unclosed());
        }
        let ch = c[j];
        if triple {
            if ch == q && j + 2 < n && c[j + 1] == q && c[j + 2] == q {
                return Ok((s, j + 3, cur));
            }
        } else if ch == q {
            return Ok((s, j + 1, cur));
        }
        if ch == '\n' {
            if !triple {
                return Err(unclosed());
            }
            cur += 1;
        }
        if ch == '\\' && j + 1 < n {
            let e = c[j + 1];
            if e == '\n' {
                cur += 1;
            }
            if raw {
                s.push('\\');
                s.push(e);
            } else {
                match e {
                    'n' => s.push('\n'),
                    't' => s.push('\t'),
                    'r' => s.push('\r'),
                    '0' => s.push('\0'),
                    '\\' | '\'' | '"' => s.push(e),
                    '\n' => {}
                    other => {
                        s.push('\\');
                        s.push(other);
                    }
                }
            }
            j += 2;
            continue;
        }
        s.push(ch);
        j += 1;
    }
}

fn read_number(c: &[char], mut i: usize, line: usize) -> Result<(T, usize), Fault> {
    let n = c.len();
    let st = i;
    let digits = |i: &mut usize| {
        while *i < n && (c[*i].is_ascii_digit() || c[*i] == '_') {
            *i += 1;
        }
    };
    digits(&mut i);
    let mut is_float = false;
    if i < n && c[i] == '.' {
        is_float = true;
        i += 1;
        digits(&mut i);
    }
    if i < n && (c[i] == 'e' || c[i] == 'E') {
        let mut j = i + 1;
        if j < n && (c[j] == '+' || c[j] == '-') {
            j += 1;
        }
        if j < n && c[j].is_ascii_digit() {
            is_float = true;
            i = j;
            digits(&mut i);
        }
    }
    let text: String = c[st..i].iter().filter(|&&x| x != '_').collect();
    if i < n && (c[i].is_alphabetic() || c[i] == '_') {
        let mut j = i;
        while j < n && (c[j].is_alphanumeric() || c[j] == '_') {
            j += 1;
        }
        let word: String = c[st..j].iter().collect();
        let name: String = c[i..j].iter().collect();
        return Err(Fault::at(
            line,
            format!("« {word} » est mal écrit : pour multiplier, écris {text}*{name}"),
        ));
    }
    if is_float {
        let f = text
            .parse::<f64>()
            .map_err(|_| Fault::at(line, format!("nombre « {text} » mal écrit")))?;
        Ok((T::Float(f), i))
    } else {
        let v = text.parse::<i64>().map_err(|_| {
            Fault::at(
                line,
                "nombre entier trop grand (au-delà de 9 223 372 036 854 775 807)",
            )
        })?;
        Ok((T::Int(v), i))
    }
}
