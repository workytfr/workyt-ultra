//! Mouvement : courbes fortes, durées courtes, animations interruptibles.
//!
//! Règles : rien d'animé sur les actions clavier ni sur la sélection (centaines de fois
//! par jour) ; retour au clic par un léger rétrécissement ; entrées en ease-out,
//! déplacements à l'écran en ease-in-out ; tout sous 300 ms.

use egui::{Context, Id};
use std::sync::atomic::{AtomicBool, Ordering};

static REDUCED: AtomicBool = AtomicBool::new(false);

pub fn set_reduced(v: bool) {
    REDUCED.store(v, Ordering::Relaxed);
}
pub fn reduced() -> bool {
    REDUCED.load(Ordering::Relaxed)
}

pub const PRESS: f32 = 0.14;
pub const RELEASE: f32 = 0.20;
pub const MOVE: f32 = 0.24;
pub const ENTER: f32 = 0.22;
pub const EXIT: f32 = 0.15;
pub const STAGGER: f32 = 0.04;
pub const PRESS_SCALE: f32 = 0.97;

/// Résout une courbe de Bézier cubique CSS (x1, y1, x2, y2) pour t ∈ [0, 1].
pub fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t == 0.0 || t == 1.0 {
        return t;
    }
    let (cx, bx) = (3.0 * x1, 3.0 * (x2 - x1) - 3.0 * x1);
    let ax = 1.0 - cx - bx;
    let (cy, by) = (3.0 * y1, 3.0 * (y2 - y1) - 3.0 * y1);
    let ay = 1.0 - cy - by;
    let sample_x = |u: f32| ((ax * u + bx) * u + cx) * u;
    let sample_dx = |u: f32| (3.0 * ax * u + 2.0 * bx) * u + cx;
    // Newton puis dichotomie si la pente est trop faible.
    let mut u = t;
    for _ in 0..8 {
        let x = sample_x(u) - t;
        if x.abs() < 1e-5 {
            return ((ay * u + by) * u + cy) * u;
        }
        let d = sample_dx(u);
        if d.abs() < 1e-6 {
            break;
        }
        u -= x / d;
    }
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    u = t;
    for _ in 0..24 {
        let x = sample_x(u);
        if (x - t).abs() < 1e-5 {
            break;
        }
        if x < t {
            lo = u
        } else {
            hi = u
        }
        u = (lo + hi) * 0.5;
    }
    ((ay * u + by) * u + cy) * u
}

/// ease-out fort : démarre vite, la réponse est immédiate.
pub fn ease_out(t: f32) -> f32 {
    cubic_bezier(0.23, 1.0, 0.32, 1.0, t)
}
/// ease-in-out fort : pour ce qui se déplace à l'écran.
pub fn ease_in_out(t: f32) -> f32 {
    cubic_bezier(0.77, 0.0, 0.175, 1.0, t)
}

#[derive(Clone, Copy)]
struct Track {
    from: f32,
    to: f32,
    start: f64,
    dur: f32,
}

/// Anime une valeur vers `target`. Si la cible change en route, l'animation repart
/// de la valeur affichée (interruptible, sans saut).
pub fn animate(ctx: &Context, id: Id, target: f32, dur: f32, ease: fn(f32) -> f32) -> f32 {
    let now = ctx.input(|i| i.time);
    let dur = if reduced() { 0.0 } else { dur };
    let mut track = ctx.data(|d| d.get_temp::<Track>(id)).unwrap_or(Track {
        from: target,
        to: target,
        start: now,
        dur,
    });
    let value_at = |tr: &Track| {
        if tr.dur <= 0.0 {
            return tr.to;
        }
        let t = ((now - tr.start) as f32 / tr.dur).clamp(0.0, 1.0);
        tr.from + (tr.to - tr.from) * ease(t)
    };
    if (track.to - target).abs() > f32::EPSILON {
        let current = value_at(&track);
        track = Track {
            from: current,
            to: target,
            start: now,
            dur,
        };
    }
    let v = value_at(&track);
    ctx.data_mut(|d| d.insert_temp(id, track));
    if (v - target).abs() > 1e-4 {
        ctx.request_repaint();
    }
    v
}

/// Échelle de pression d'un bouton : 140 ms à l'appui, 200 ms au relâchement.
pub fn press(ctx: &Context, id: Id, pressed: bool) -> f32 {
    let target = if pressed { PRESS_SCALE } else { 1.0 };
    let dur = if pressed { PRESS } else { RELEASE };
    if reduced() {
        return 1.0;
    }
    animate(ctx, id.with("press"), target, dur, ease_out)
}

/// Apparition (0 → 1) déclenchée au premier affichage, avec un retard d'échelonnement.
pub fn appear(ctx: &Context, id: Id, delay: f32) -> f32 {
    let now = ctx.input(|i| i.time);
    let born = ctx.data_mut(|d| *d.get_temp_mut_or_insert_with(id.with("born"), || now));
    if reduced() {
        return 1.0;
    }
    let t = (((now - born) as f32 - delay) / ENTER).clamp(0.0, 1.0);
    if t < 1.0 {
        ctx.request_repaint();
    }
    ease_out(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// cubic-bezier(0.77, 0, 0.175, 1) à t = 0,5 (calcul de référence par dichotomie).
    const REF_MID: f32 = 0.596;

    #[test]
    fn bezier_endpoints_and_shape() {
        assert_eq!(ease_out(0.0), 0.0);
        assert_eq!(ease_out(1.0), 1.0);
        // ease-out fort : déjà bien avancé au premier quart
        assert!(ease_out(0.25) > 0.6);
        // ease-in-out : même valeur que la courbe CSS de référence au milieu
        assert!(
            (ease_in_out(0.5) - REF_MID).abs() < 0.01,
            "{}",
            ease_in_out(0.5)
        );
        assert!(ease_in_out(0.2) < 0.1);
    }

    #[test]
    fn linear_bezier_is_identity() {
        for i in 0..=10 {
            let t = i as f32 / 10.0;
            assert!((cubic_bezier(0.0, 0.0, 1.0, 1.0, t) - t).abs() < 1e-3);
        }
    }
}
