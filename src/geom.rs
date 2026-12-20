//! Géométrie des formes, partagée par l'écran et l'export.

use crate::model::ShapeKind;
use egui::{pos2, Pos2, Vec2};
use std::f32::consts::{PI, TAU};

/// La géométrie, les clics et les exports partagent le même contour.
pub fn shape_outline(s: &crate::model::ShapeProps, w: f32, h: f32) -> Vec<Pos2> {
    path(s.shape, w, h, s.radius, &s.options)
}
#[cfg(test)]
fn outline(shape: ShapeKind, w: f32, h: f32, radius: f32) -> Vec<Pos2> {
    path(shape, w, h, radius, &Default::default())
}
fn path(
    shape: ShapeKind,
    w: f32,
    h: f32,
    radius: f32,
    o: &crate::model::ShapeOptions,
) -> Vec<Pos2> {
    use ShapeKind::*;
    let at = |x: f32, y: f32| pos2(x * w, y * h);
    let d = o.depth.clamp(5, 90) as f32 / 100.;
    let t = o.thickness.clamp(5, 95) as f32 / 100.;
    let a = (1. - t) * 0.5;
    let x = o.position.min(100) as f32 / 100.;
    let n = o.points.clamp(3, 24) as usize;
    let radial = |count: usize, start: f32, r: &dyn Fn(usize, f32) -> f32| -> Vec<Pos2> {
        let mut pts: Vec<_> = (0..count)
            .map(|i| {
                let angle = i as f32 / count as f32 * TAU + start;
                let radius = r(i, angle);
                pos2(angle.cos() * radius, angle.sin() * radius)
            })
            .collect();
        fit(&mut pts, w, h);
        pts
    };
    let mut pts = match shape {
        Pen => o.path.as_ref().map(|p| p.outline(w, h)).unwrap_or_default(),
        Rect => corners(w, h, o.corners.unwrap_or([radius; 4])),
        Capsule => rounded_rect(w, h, w.min(h) * 0.5),
        Ellipse => radial(96, 0., &|_, _| 1.),
        Triangle => vec![at(x, 0.), at(1., 1.), at(0., 1.)],
        Diamond => {
            let y = x.clamp(0.05, 0.95);
            vec![at(0.5, 0.), at(1., y), at(0.5, 1.), at(0., y)]
        }
        Hexagon => radial(6, 0., &|_, _| 1.),
        Polygon => radial(n, -PI / 2., &|_, _| 1.),
        Star => radial(n * 2, -PI / 2., &|i, _| if i % 2 == 0 { 1. } else { d }),
        Arrow => vec![
            at(0., a),
            at(1. - d, a),
            at(1. - d, 0.),
            at(1., 0.5),
            at(1. - d, 1.),
            at(1. - d, 1. - a),
            at(0., 1. - a),
        ],
        Chevron => vec![
            at(0., 0.),
            at(1. - d, 0.),
            at(1., 0.5),
            at(1. - d, 1.),
            at(0., 1.),
            at(d, 0.5),
        ],
        Ribbon => vec![
            at(0., 0.),
            at(1., 0.),
            at(1. - d * 0.5, 0.5),
            at(1., 1.),
            at(0., 1.),
            at(d * 0.5, 0.5),
        ],
        Parallelogram => vec![at(d, 0.), at(1., 0.), at(1. - d, 1.), at(0., 1.)],
        Trapezoid => vec![
            at(d * 0.5, 0.),
            at(1. - d * 0.5, 0.),
            at(1., 1.),
            at(0., 1.),
        ],
        Shield => vec![
            at(0., 0.),
            at(1., 0.),
            at(1., 1. - d),
            at(0.5, 1.),
            at(0., 1. - d),
        ],
        Cross => vec![
            at(a, 0.),
            at(1. - a, 0.),
            at(1. - a, a),
            at(1., a),
            at(1., 1. - a),
            at(1. - a, 1. - a),
            at(1. - a, 1.),
            at(a, 1.),
            at(a, 1. - a),
            at(0., 1. - a),
            at(0., a),
            at(a, a),
        ],
        Heart => {
            let mut pts: Vec<_> = (0..80)
                .map(|i| {
                    let u = i as f32 * TAU / 80.;
                    pos2(
                        16. * u.sin().powi(3),
                        -13. * u.cos()
                            + (3.1 + d * 5.) * (2. * u).cos()
                            + 2. * (3. * u).cos()
                            + (4. * u).cos(),
                    )
                })
                .collect();
            fit(&mut pts, w, h);
            pts
        }
        Bubble => {
            let body = h * (1. - d * 0.52);
            let r = radius.max(0.).min(body * 0.5).min(w * 0.36);
            // Même premier sommet, y compris lorsque les coins sont carrés.
            let mut pts = corners(w, body, [r; 4]);
            let half = w * 0.08;
            let base = (w * x).clamp(r + half, w - r - half);
            let i = pts.len() / 2;
            pts.splice(
                i..i,
                [
                    pos2(base + half, body),
                    pos2(w * x, h),
                    pos2(base - half, body),
                ],
            );
            pts
        }
        Cloud => radial(144, 0., &|_, u| {
            1. + d * 0.25 * (u * n.min(18) as f32 * 0.5).sin().abs()
        }),
    };
    for q in &mut pts {
        if o.flip_x {
            q.x = w - q.x
        }
        if o.flip_y {
            q.y = h - q.y
        }
    }
    if o.flip_x != o.flip_y {
        pts.reverse();
    }
    clean(&mut pts);
    pts
}

fn fit(pts: &mut [Pos2], w: f32, h: f32) {
    let r = egui::Rect::from_points(pts);
    for p in pts {
        p.x = (p.x - r.min.x) / r.width() * w;
        p.y = (p.y - r.min.y) / r.height() * h;
    }
}

fn clean(pts: &mut Vec<Pos2>) {
    pts.dedup_by(|a, b| a.distance_sq(*b) < 1e-7);
    if pts.len() > 1 && pts[0].distance_sq(pts[pts.len() - 1]) < 1e-7 {
        pts.pop();
    }
}

fn corners(w: f32, h: f32, r: [f32; 4]) -> Vec<Pos2> {
    let [tl, tr, br, bl] = r.map(|x| x.max(0.).min(w * 0.5).min(h * 0.5));
    let mut pts = vec![];
    for (c, start, r) in [
        (pos2(w - tr, tr), -PI / 2., tr),
        (pos2(w - br, h - br), 0., br),
        (pos2(bl, h - bl), PI / 2., bl),
        (pos2(tl, tl), PI, tl),
    ] {
        if r == 0. {
            pts.push(c);
            continue;
        }
        for k in 0..=8 {
            let a = start + k as f32 * PI / 16.;
            pts.push(c + Vec2::angled(a) * r);
        }
    }
    pts
}

pub fn is_convex(shape: ShapeKind) -> bool {
    use ShapeKind::*;
    !matches!(
        shape,
        Pen | Star | Arrow | Bubble | Cloud | Cross | Heart | Chevron | Ribbon
    )
}

/// Position des deux extrémités d’un dégradé dans le repère local.
pub fn gradient_axis(w: f32, h: f32, angle: f32) -> (Pos2, Pos2) {
    let u = Vec2::angled(angle.rem_euclid(360.).to_radians());
    let half = u * ((w * u.x.abs() + h * u.y.abs()) * 0.5);
    let center = pos2(w * 0.5, h * 0.5);
    (center - half, center + half)
}

impl crate::model::ShapeProps {
    pub fn dash_pattern(&self) -> [f32; 2] {
        let len = self.stroke_width * 3. + 3.;
        self.options
            .dash
            .unwrap_or([len, len * 0.7])
            .map(|n| n.clamp(1., 500.))
    }
    /// Borne le nombre de tirets sur les très grands tracés importés.
    pub fn safe_dash_pattern(&self, path: &[Pos2]) -> [f32; 2] {
        let [line, gap] = self.dash_pattern();
        let perimeter: f32 = path
            .iter()
            .zip(path.iter().cycle().skip(1))
            .map(|(a, b)| a.distance(*b))
            .sum();
        let factor = (perimeter / (8192. * (line + gap))).max(1.);
        [line * factor, gap * factor]
    }
    pub fn resize_style(&mut self, scale: f32) {
        if !self.options.scale_style {
            return;
        }
        let scale = scale.clamp(0.001, 1000.);
        self.radius = (self.radius * scale).min(10000.);
        if let Some(r) = &mut self.options.corners {
            *r = r.map(|v| (v * scale).min(10000.));
        }
        self.stroke_width = (self.stroke_width * scale).min(200.);
        self.options.shadow = (self.options.shadow * scale).min(200.);
        if let Some(d) = &mut self.options.dash {
            *d = d.map(|n| (n * scale).clamp(1., 500.));
        }
    }
}

pub fn rounded_rect(w: f32, h: f32, radius: f32) -> Vec<Pos2> {
    let r = radius.min(w * 0.5).min(h * 0.5).max(0.0);
    if r < 0.5 {
        return vec![pos2(0.0, 0.0), pos2(w, 0.0), pos2(w, h), pos2(0.0, h)];
    }
    let mut pts = Vec::with_capacity(40);
    let corners = [
        (pos2(w - r, r), -PI / 2.0),
        (pos2(w - r, h - r), 0.0),
        (pos2(r, h - r), PI / 2.0),
        (pos2(r, r), PI),
    ];
    for (c, start) in corners {
        for k in 0..=8 {
            let a = start + k as f32 / 8.0 * PI / 2.0;
            pts.push(c + Vec2::new(a.cos(), a.sin()) * r);
        }
    }
    pts
}

fn area2(p: &[Pos2]) -> f32 {
    let mut s = 0.0;
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        s += a.x * b.y - b.x * a.y;
    }
    s
}

fn cross(o: Pos2, a: Pos2, b: Pos2) -> f32 {
    (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x)
}

fn in_triangle(p: Pos2, a: Pos2, b: Pos2, c: Pos2) -> bool {
    let (d1, d2, d3) = (cross(a, b, p), cross(b, c, p), cross(c, a, p));
    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(neg && pos)
}

/// Triangulation par oreilles d'un polygone simple (formes concaves).
pub fn triangulate(points: &[Pos2]) -> Vec<[u32; 3]> {
    let n = points.len();
    if n < 3 {
        return Vec::new();
    }
    let ccw = area2(points) > 0.0;
    let mut idx: Vec<usize> = (0..n).collect();
    let mut tris = Vec::with_capacity(n - 2);
    let mut guard = 0;
    while idx.len() > 3 && guard < n * n {
        guard += 1;
        let m = idx.len();
        let mut clipped = false;
        for i in 0..m {
            let (ia, ib, ic) = (idx[(i + m - 1) % m], idx[i], idx[(i + 1) % m]);
            let (a, b, c) = (points[ia], points[ib], points[ic]);
            let cr = cross(a, b, c);
            if (ccw && cr <= 0.0) || (!ccw && cr >= 0.0) {
                continue;
            }
            if idx
                .iter()
                .any(|&j| j != ia && j != ib && j != ic && in_triangle(points[j], a, b, c))
            {
                continue;
            }
            tris.push([ia as u32, ib as u32, ic as u32]);
            idx.remove(i);
            clipped = true;
            break;
        }
        if !clipped {
            break;
        }
    }
    if idx.len() == 3 {
        tris.push([idx[0] as u32, idx[1] as u32, idx[2] as u32]);
    }
    tris
}

/// Pointe de flèche (triangle plein) au bout `tip`, venant de `from`.
pub fn arrow_head(from: Pos2, tip: Pos2, width: f32) -> [Pos2; 3] {
    let dir = (tip - from).normalized();
    let len = (width * 3.2).max(9.0);
    let half = (width * 2.0).max(5.5);
    let base = tip - dir * len;
    let n = dir.rot90();
    [tip, base + n * half, base - n * half]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn triangulates_concave_arrow() {
        let pts = outline(ShapeKind::Arrow, 100.0, 50.0, 0.0);
        assert_eq!(triangulate(&pts).len(), pts.len() - 2);
        let star = outline(ShapeKind::Star, 100.0, 100.0, 0.0);
        assert_eq!(triangulate(&star).len(), star.len() - 2);
    }

    #[test]
    fn bubble_has_tail() {
        let pts = outline(ShapeKind::Bubble, 100.0, 100.0, 10.0);
        assert!(pts.iter().any(|p| (p.y - 100.0).abs() < 0.01));
        assert!(triangulate(&pts).len() >= pts.len() - 2);
    }
}

#[cfg(test)]
mod shape_tests {
    use super::*;
    use crate::model::ShapeOptions;

    #[test]
    fn contours_and_fills_survive_extreme_aspect_ratios() {
        for kind in ShapeKind::ALL {
            for (w, h) in [(8., 8.), (8., 600.), (900., 8.), (240., 150.)] {
                for v in [0, 38, 100] {
                    for (flip_x, flip_y) in
                        [(false, false), (true, false), (false, true), (true, true)]
                    {
                        let o = ShapeOptions {
                            points: if v == 38 { 5 } else { v },
                            depth: v,
                            thickness: v,
                            position: v,
                            flip_x,
                            flip_y,
                            corners: Some([0., 999., 1., 999.]),
                            ..Default::default()
                        };
                        let pts = path(kind, w, h, if v == 0 { 0. } else { 999. }, &o);
                        let info = format!("{kind:?} {w}×{h} {v} {flip_x} {flip_y}");
                        assert!(
                            pts.iter().all(|q| (-0.001..=w + 0.001).contains(&q.x)
                                && (-0.001..=h + 0.001).contains(&q.y)),
                            "{info}"
                        );
                        let area = area2(&pts).abs();
                        assert!(area > 0.001, "{info}");
                        if !is_convex(kind) {
                            let tris = triangulate(&pts);
                            assert_eq!(tris.len(), pts.len() - 2, "{info}");
                            let filled: f32 = tris
                                .iter()
                                .map(|&[a, b, c]| {
                                    cross(pts[a as usize], pts[b as usize], pts[c as usize]).abs()
                                })
                                .sum();
                            assert!(
                                (filled - area).abs() < area * 0.001,
                                "{info} {area} {filled}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[test]
fn shape_gallery_roundtrip_and_dash_budget() {
    use crate::model::{Document, Kind};
    let doc = Document::from_json(include_str!("../docs/exemples/formes-workyt.wkt")).unwrap();
    let json = doc.to_json();
    assert_eq!(Document::from_json(&json).unwrap().to_json(), json);
    for kind in ShapeKind::ALL {
        let mut matching = doc.pages[0].elements.iter().filter_map(|e| match &e.kind {
            Kind::Shape(s) if s.shape == kind => Some(s.clone()),
            _ => None,
        });
        let mut s = matching.next().unwrap();
        assert!(matching.next().is_none());
        s.options.dash = Some([1., 1.]);
        let path = shape_outline(&s, 900000., 500000.);
        let [line, gap] = s.safe_dash_pattern(&path);
        let length: f32 = path
            .iter()
            .zip(path.iter().cycle().skip(1))
            .map(|(a, b)| a.distance(*b))
            .sum();
        assert!(length / (line + gap) <= 8192.1);
    }
}

/// Chaque nœud conserve ses coordonnées et le vecteur de sa tangente dans le plan de dessin.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PenPath {
    pub nodes: Vec<[f32; 4]>,
    pub closed: bool,
}

impl crate::model::ShapeProps {
    pub fn open_path(&self) -> bool {
        self.shape == ShapeKind::Pen && self.options.path.as_ref().is_some_and(|p| !p.closed)
    }
}

impl PenPath {
    pub fn valid(&self) -> bool {
        let min = if self.closed { 3 } else { 2 };
        (min..=64).contains(&self.nodes.len())
            && self
                .nodes
                .iter()
                .flatten()
                .all(|x| x.is_finite() && x.abs() <= 2.)
    }

    pub fn curves(&self) -> Vec<[Pos2; 4]> {
        let mut out = vec![];
        let n = self.nodes.len();
        if n < 2 {
            return out;
        }
        for i in 0..if self.closed { n } else { n - 1 } {
            let [x, y, u, v] = self.nodes[i];
            let [a, b, c, d] = self.nodes[(i + 1) % n];
            out.push([
                pos2(x, y),
                pos2(x + u, y + v),
                pos2(a - c, b - d),
                pos2(a, b),
            ]);
        }
        out
    }

    pub fn samples(&self) -> Vec<Pos2> {
        let mut pts = vec![];
        for [a, b, c, d] in self.curves() {
            if pts.is_empty() {
                pts.push(a);
            }
            let steps = if a == b && c == d { 1 } else { 16 };
            for i in 1..=steps {
                let t = i as f32 / steps as f32;
                let left = a.lerp(b, t).lerp(b.lerp(c, t), t);
                let right = b.lerp(c, t).lerp(c.lerp(d, t), t);
                pts.push(left.lerp(right, t));
            }
        }
        pts
    }

    fn outline(&self, w: f32, h: f32) -> Vec<Pos2> {
        let mut pts = self.samples();
        let r = egui::Rect::from_points(&pts);
        for pt in &mut pts {
            *pt = pos2(
                unit(pt.x, r.left(), r.width()) * w,
                unit(pt.y, r.top(), r.height()) * h,
            );
        }
        pts
    }

    pub fn svg_path(&self, e: &crate::model::Element, s: &crate::model::ShapeProps) -> String {
        use std::fmt::Write;
        let r = egui::Rect::from_points(&self.samples());
        let map = |p: Pos2| {
            let x = unit(p.x, r.left(), r.width());
            let y = unit(p.y, r.top(), r.height());
            format!(
                "{:.3} {:.3}",
                e.x + e.w * if s.options.flip_x { 1. - x } else { x },
                e.y + e.h * if s.options.flip_y { 1. - y } else { y }
            )
        };
        let mut path = String::new();
        for [a, b, c, d] in self.curves() {
            if path.is_empty() {
                let _ = write!(path, "M{}", map(a));
            }
            let _ = write!(path, " C{} {} {}", map(b), map(c), map(d));
        }
        if self.closed {
            path.push('Z');
        }
        path
    }
}

fn unit(x: f32, origin: f32, size: f32) -> f32 {
    if size < 1e-6 {
        0.5
    } else {
        (x - origin) / size
    }
}
