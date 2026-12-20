//! Calcul local des deux membres. On s'abstient si l'expression est
//! incomplète, symbolique, hors domaine ou trop grande pour un résultat fiable.
use super::*;

#[derive(Debug, PartialEq)]
pub enum Hint {
    Complete { suffix: String, approximate: bool },
    Incorrect { expected: String },
}

fn number(row: &[Atom]) -> Option<f64> {
    let expr = row_ex(&row.to_vec())?;
    if expr.any(&|e| matches!(e, Ex::Var(_))) {
        return None;
    }
    let value = expr.eval(&BTreeMap::new());
    (value.is_finite() && value.abs() <= 1e12).then_some(value)
}

pub fn hint(row: &[Atom]) -> Option<Hint> {
    if row.len() > 256 {
        return None;
    }
    let eq = row
        .iter()
        .position(|a| matches!(a, Atom::Sym(s) if s=="="))?;
    let expected = number(&row[..eq])?;
    let rhs = &row[eq + 1..];
    let mut digits = String::new();
    for a in rhs {
        match a {
            Atom::Space(_) => {}
            Atom::Sym(s) if s.len() == 1 && s.as_bytes()[0].is_ascii_digit() => digits.push_str(s),
            Atom::Sym(s) if (s == "-" || s == "−") && digits.is_empty() => digits.push('−'),
            Atom::Sym(s) if s == "." || s == "," => digits.push(','),
            _ => return None,
        }
    }
    let mut result = format!("{expected:.8}");
    result.truncate(result.trim_end_matches('0').trim_end_matches('.').len());
    let rounded: f64 = result.parse().ok()?;
    if rounded == 0.0 && expected.abs() > 1e-14 {
        return None;
    }
    let tolerance = 1e-14_f64.max(8.0 * f64::EPSILON * expected.abs());
    let approximate = (rounded - expected).abs() > tolerance;
    result = if rounded == 0.0 {
        "0".into()
    } else {
        result.replace('.', ",").replace('-', "−")
    };
    if let Some(suffix) = result.strip_prefix(&digits) {
        return (!suffix.is_empty()).then(|| Hint::Complete {
            suffix: suffix.into(),
            approximate,
        });
    }
    if digits.ends_with(',') || digits == "−" {
        return None;
    }
    let actual = digits
        .replace('−', "-")
        .replace(',', ".")
        .parse::<f64>()
        .ok()?;
    if (actual - expected).abs() <= tolerance {
        return None;
    }
    // Une valeur arrondie correctement au nombre de décimales saisi n'est pas une faute.
    let precision = digits
        .split_once(',')
        .map_or(0, |(_, frac)| frac.len().min(14) as i32);
    if approximate && precision > 0 && (actual - expected).abs() <= 0.5 * 10f64.powi(-precision) {
        return None;
    }
    Some(Hint::Incorrect {
        expected: if approximate {
            format!("≈ {result}")
        } else {
            result
        },
    })
}

/// Dans un bloc de texte, on limite le calcul à une ligne numérique isolée.
pub fn text_hint(line: &str) -> Option<Hint> {
    if line.len() > 256
        || !line.contains('=')
        || line
            .chars()
            .any(|c| !c.is_ascii_digit() && !" ,.+-−/÷*×^()=".contains(c))
    {
        return None;
    }
    let trimmed = line.trim();
    if trimmed
        .as_bytes()
        .windows(3)
        .any(|w| w[0].is_ascii_digit() && w[1] == b' ' && w[2].is_ascii_digit())
    {
        return None;
    }
    let compact: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.contains("==") || compact.matches('=').count() != 1 {
        return None;
    }
    hint(&math::parse_latex(&compact))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn complete(s: &str) -> Option<Hint> {
        Some(Hint::Complete {
            suffix: s.into(),
            approximate: false,
        })
    }
    #[test]
    fn numeric_completion() {
        assert_eq!(text_hint("12 × 12 = "), complete("144"));
        assert_eq!(text_hint("12*12=1"), complete("44"));
        assert_eq!(text_hint("12*12=14"), complete("4"));
        assert_eq!(text_hint("12*12=144"), None);
        assert_eq!(text_hint("0,1+0,2=0."), complete("3"));
        assert_eq!(text_hint("3-10=-"), complete("7"));
        assert_eq!(
            hint(&math::parse_latex(r"\frac{3}{4}+\sqrt{9}=")),
            complete("3,75")
        );
        assert_eq!(
            text_hint("1/3="),
            Some(Hint::Complete {
                suffix: "0,33333333".into(),
                approximate: true
            })
        );
        assert_eq!(
            text_hint("2+2=5"),
            Some(Hint::Incorrect {
                expected: "4".into()
            })
        );
        for s in [
            "1/0=", "3+=", "2+2=4,0", "2x=4", "prix = 4", "==22==", "3=2=1", "2/3=0,67",
        ] {
            assert_eq!(text_hint(s), None, "{s}");
        }
    }
}
