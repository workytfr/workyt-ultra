//! Interprétation au clic uniquement. Une référence ambiguë reste sans courbe.
use super::*;
use crate::rich::{RBlock, Span};

fn formulas<'a>(blocks: &'a [RBlock], out: &mut Vec<&'a str>) {
    for block in blocks {
        let mut spans = |items: &'a [Span]| {
            for item in items {
                if let Span::Math(src) = item {
                    out.push(src);
                }
            }
        };
        match block {
            RBlock::Math(src) => out.push(src),
            RBlock::Heading(_, s)
            | RBlock::Para(s)
            | RBlock::Quote(s)
            | RBlock::Item { spans: s, .. } => spans(s),
            RBlock::Table(rows) => {
                for cell in rows.iter().flatten() {
                    spans(cell);
                }
            }
            RBlock::Callout(_, inner) => formulas(inner, out),
            _ => {}
        }
    }
}

/// Fournit aussi la formule associée si elle diffère de celle sous la souris.
pub fn resolve(src: &str, doc: &[RBlock]) -> Option<(Func, Option<String>)> {
    let compact = src
        .split_whitespace()
        .collect::<String>()
        .replace(['{', '}'], "")
        .replace('−', "-");
    if matches!(
        compact.as_str(),
        r"\Delta=b^2-4ac"
            | "Δ=b^2-4ac"
            | "Δ=b²-4ac"
            | r"x_1=\frac-b-\sqrt\Delta2a"
            | r"x_2=\frac-b+\sqrt\Delta2a"
            | r"x_0=-\fracb2a"
            | r"x_0=\frac-b2a"
            | r"x=\frac-b\pm\sqrt\Delta2a"
    ) {
        let standard = "ax^2+bx+c";
        return Some((read(standard)?, Some(standard.into())));
    }
    let ts = tokenize(src)?;
    let reference = match ts.as_slice() {
        [Tok::Id(n), Tok::L, Tok::Id(v), Tok::R, tail @ ..]
        | [Tok::Id(n), Tok::Group(Ex::Var(v)), tail @ ..]
            if matches!(tail, [] | [Tok::Op('='), Tok::Num(0.0)]) =>
        {
            Some((n, v, tail.is_empty()))
        }
        _ => None,
    };
    if let Some((name, var, bare)) = reference {
        let mut sources = Vec::new();
        formulas(doc, &mut sources);
        let mut found: Option<(Func, Option<String>)> = None;
        for candidate in sources {
            if candidate == src {
                continue;
            }
            let Some(tokens) = tokenize(candidate) else {
                continue;
            };
            let Some((n, v, rhs)) = signature(&tokens) else {
                continue;
            };
            if n != name || v != var || matches!(rhs, [Tok::Num(0.0)]) {
                continue;
            }
            let f = read_tokens(&tokens)?;
            if let Some((prev, _)) = &found {
                if prev.curves != f.curves {
                    return None;
                }
            } else {
                found = Some((f, Some(candidate.into())));
            }
        }
        if found.is_some() || bare && matches!(name.as_str(), "f" | "g" | "h" | "f′" | "g′" | "h′")
        {
            return found;
        }
    }
    Some((read_tokens(&ts)?, None))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn course_definitions() {
        let doc = crate::rich::course(
            r#"<div blocktype="definition"><p>$f(x)=2x^2+1$</p></div><p>$f(x)$</p>"#,
        );
        let (func, related) = resolve("f(x)", &doc).unwrap();
        assert!(related.is_some());
        assert_eq!(func.curves[0].eval(&func.env(&BTreeMap::new(), 3.)), 19.);
        let doc = vec![
            RBlock::Math("f(x)=2x".into()),
            RBlock::Math("f(x)=x^2".into()),
        ];
        assert!(resolve("f(x)", &doc).is_none());
        assert!(resolve("f(x)", &[]).is_none());
        assert!(resolve(r"\Delta=b^2-4ac", &[]).unwrap().1.is_some());
    }

    #[test]
    fn graph_examples() {
        for (src, y) in [
            (r"f:x\mapsto 3x", 6.),
            (r"f\left(x\right)=5", 5.),
            (r"\boxed{y=x^2+1}", 5.),
            (r"\sin 2x", 4f64.sin()),
            (r"f(x)=\frac{x+1}{2}", 1.5),
        ] {
            let f = read(src).unwrap_or_else(|| panic!("{src}"));
            assert!(
                (f.curves[0].eval(&f.env(&BTreeMap::new(), 2.)) - y).abs() < 1e-9,
                "{src}"
            );
        }
        for src in ["x^2+y^2=4", "f(x)=g(x)", "f(x)=x=3", "f(x)"] {
            assert!(read(src).is_none(), "{src}");
        }
        let scene_for = |src| scene(&read(src).unwrap(), &BTreeMap::new());
        let s = scene_for("x^2=4");
        assert_eq!(
            s.marks.iter().map(|m| m.0).collect::<Vec<_>>(),
            [[-2., 4.], [2., 4.]]
        );
        assert!(png(&s).is_some());
        let s = scene_for("x^2-5x+6=0");
        assert_eq!(s.curves.len(), 1);
        assert_eq!(s.marks[0].0, [2., 0.]);
        assert!(scene_for(r"10\sin(x)+20").y1 > 30.);
        assert!(scene_for(r"\frac{1}{x-0.01}").curves[0].len() > 1);
    }
}
