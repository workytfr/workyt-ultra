//! Le repère commun des outils de maths : graphique d'une formule (`plot`) et géométrie
//! dynamique (`geometry`). Mêmes nombres, mêmes graduations, mêmes couleurs : une courbe a
//! le même aspect partout où elle apparaît.

/// Un nombre à la française : deux décimales au plus, virgule, vrai signe moins.
pub fn fmt(v: f64) -> String {
    if !v.is_finite() {
        return "?".into();
    }
    let r = (v * 100.0).round() / 100.0;
    let s = if (r - r.round()).abs() < 1e-9 {
        format!("{}", r.round() as i64)
    } else {
        format!("{r:.2}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    };
    if s == "-0" {
        return "0".into();
    }
    s.replace('.', ",").replace('-', "−")
}

/// Un pas « rond » (1, 2, 5 × 10ⁿ) pour couper `span` en environ `parts` intervalles.
pub fn nice_step(span: f64, parts: f64) -> f64 {
    let raw = (span / parts).max(1e-12);
    let p = 10f64.powf(raw.log10().floor());
    let m = raw / p;
    p * if m < 1.5 {
        1.0
    } else if m < 3.5 {
        2.0
    } else if m < 7.5 {
        5.0
    } else {
        10.0
    }
}

/// Graduations de `a` à `b`, environ `parts` intervalles, 60 au plus.
pub fn ticks_n(a: f64, b: f64, parts: f64) -> Vec<f64> {
    let step = nice_step(b - a, parts);
    let mut v = Vec::new();
    let mut t = (a / step).ceil() * step;
    while t <= b + 1e-9 && v.len() < 60 {
        v.push(if t.abs() < step * 1e-6 { 0.0 } else { t });
        t += step;
    }
    v
}

/// Graduations d'un graphique de formule (environ 8 intervalles).
pub fn ticks(a: f64, b: f64) -> Vec<f64> {
    ticks_n(a, b, 8.0)
}

/// Couleurs des courbes, dans l'ordre : la première est toujours l'orange Workyt.
pub const CURVES: [u32; 4] = [0xFF6A1A, 0x2F86B3, 0x7C3AED, 0x087967];
/// Quadrillage, axes et graduations.
pub const GRID: u32 = 0xEFEAE2;
pub const AXIS: u32 = 0x635E5A;
pub const LABEL: u32 = 0x8C8883;
pub const INK: u32 = 0x1A1512;

/// `#RRGGBB` d'une couleur 0xRRGGBB.
pub fn hex(c: u32) -> String {
    format!("#{c:06X}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_ticks() {
        assert_eq!(fmt(2.5), "2,5");
        assert_eq!(fmt(-3.0), "−3");
        assert_eq!(fmt(-0.001), "0");
        assert_eq!(fmt(1.0 / 3.0), "0,33");
        assert_eq!(ticks(-10.0, 10.0).len(), 11);
        assert_eq!(ticks_n(-10.0, 10.0, 20.0)[..3], [-10.0, -9.0, -8.0]);
    }
}
