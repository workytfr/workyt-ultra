//! Géométrie dynamique : les objets dépendent de leurs points, dans un repère orthonormé.
use egui::{pos2, vec2, Color32, Pos2, Rect, Vec2};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fmt::Write,
    hash::{Hash, Hasher},
};

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Relation {
    Segment,
    Line,
    Circle,
    Midpoint,
    Bisector,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plane {
    pub points: Vec<[f32; 2]>,
    pub objects: Vec<(Relation, usize, usize)>,
    pub expression: String,
    pub params: BTreeMap<String, f64>,
    pub center: [f32; 2],
    pub scale: f32,
    pub grid: bool,
    pub labels: bool,
    pub measures: bool,
}
impl Default for Plane {
    fn default() -> Self {
        Self {
            points: vec![],
            objects: vec![],
            expression: String::new(),
            params: Default::default(),
            center: [0., 0.],
            scale: 1.,
            grid: true,
            labels: true,
            measures: true,
        }
    }
}

pub enum Mark {
    Path(Vec<Pos2>, u32, f32),
    Dot(Pos2, f32, u32, bool),
    Text(Pos2, String, u32),
}
pub const SIZE: Vec2 = vec2(720., 432.);
const INK: u32 = 0x342d27;
const BLUE: u32 = 0x2563eb;
const PURPLE: u32 = 0x7c3aed;
const TEAL: u32 = 0x087967;
const RED: u32 = 0xd94720;
pub fn color(c: u32) -> Color32 {
    crate::model::Rgba::hex(c).to_egui()
}
pub fn letter(i: usize) -> char {
    (b'A' + i.min(25) as u8) as char
}
pub fn number(x: f32) -> String {
    format!("{:.2}", if x.abs() < 0.005 { 0. } else { x })
        .trim_end_matches('0')
        .trim_end_matches('.')
        .replace('.', ",")
}

impl Plane {
    pub fn example() -> Self {
        use Relation::*;
        Self {
            points: vec![[-4., -2.], [3., -2.], [1., 3.]],
            objects: vec![
                (Segment, 0, 1),
                (Segment, 1, 2),
                (Segment, 2, 0),
                (Midpoint, 0, 1),
            ],
            ..Default::default()
        }
    }
    pub fn valid(&self) -> bool {
        self.points.len() <= 26
            && self.objects.len() <= 128
            && self
                .objects
                .iter()
                .all(|&(_, a, b)| a < self.points.len() && b < self.points.len() && a != b)
            && self
                .points
                .iter()
                .flatten()
                .chain(&self.center)
                .all(|x| x.is_finite() && x.abs() <= 1000.)
            && (0.25..=4.).contains(&self.scale)
            && self.expression.len() <= 256
            && self.params.len() <= 32
            && self
                .params
                .values()
                .all(|v| v.is_finite() && v.abs() <= 1e6)
    }
    pub fn key(&self) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        "geometry".hash(&mut h);
        serde_json::to_vec(self).unwrap_or_default().hash(&mut h);
        h.finish()
    }
    pub fn map(&self, [x, y]: [f32; 2]) -> Pos2 {
        (SIZE * 0.5).to_pos2() + vec2(x - self.center[0], self.center[1] - y) * (36. * self.scale)
    }
    pub fn unmap(&self, pos: Pos2, snap: bool) -> [f32; 2] {
        let d = (pos - (SIZE * 0.5).to_pos2()) / (36. * self.scale);
        let round = |x: f32| if snap { (x * 2.).round() / 2. } else { x };
        [round(self.center[0] + d.x), round(self.center[1] - d.y)]
    }
    pub fn objects_for(&self, i: usize) -> Option<(Pos2, Pos2)> {
        let (_, a, b) = *self.objects.get(i)?;
        Some((
            self.map(*self.points.get(a)?),
            self.map(*self.points.get(b)?),
        ))
    }
    pub fn marks(&self) -> Vec<Mark> {
        use Mark::*;
        let mut out = vec![];
        if !self.valid() {
            return out;
        }
        let step = if self.scale < 0.45 {
            5
        } else if self.scale < 0.9 {
            2
        } else {
            1
        };
        let orig = self.map([0., 0.]);
        let bounds = Rect::from_min_size(Pos2::ZERO, SIZE);
        let [left, top] = self.unmap(Pos2::ZERO, false);
        let [right, bottom] = self.unmap(SIZE.to_pos2(), false);
        for x in (left.floor() as i32)..=(right.ceil() as i32) {
            if x % step != 0 {
                continue;
            }
            let u = self.map([x as f32, 0.]).x;
            if self.grid {
                out.push(Path(vec![pos2(u, 0.), pos2(u, SIZE.y)], 0xe6e7eb, 1.));
            }
            if u > 12. && u < SIZE.x - 23. && orig.y >= 0. && orig.y < SIZE.y - 16. {
                out.push(Text(
                    pos2(u - if x == 0 { 10. } else { 0. }, orig.y + 14.),
                    x.to_string(),
                    0x766d65,
                ));
            }
        }
        for y in (bottom.floor() as i32)..=(top.ceil() as i32) {
            if y % step != 0 {
                continue;
            }
            let v = self.map([0., y as f32]).y;
            if self.grid {
                out.push(Path(vec![pos2(0., v), pos2(SIZE.x, v)], 0xe6e7eb, 1.));
            }
            if v > 24. && v < SIZE.y - 10. && y != 0 && orig.x > 15. && orig.x <= SIZE.x {
                out.push(Text(pos2(orig.x - 14., v), y.to_string(), 0x766d65));
            }
        }
        if (0.0..SIZE.y).contains(&orig.y) {
            out.push(Path(vec![pos2(0., orig.y), pos2(SIZE.x, orig.y)], INK, 1.5));
            out.push(Text(pos2(SIZE.x - 12., orig.y - 12.), "x".into(), INK));
        }
        if (0.0..SIZE.x).contains(&orig.x) {
            out.push(Path(vec![pos2(orig.x, 0.), pos2(orig.x, SIZE.y)], INK, 1.5));
            out.push(Text(pos2(orig.x + 12., 12.), "y".into(), INK));
        }
        if let Some(f) = crate::plot::read(&self.expression) {
            for (idx, curve) in f.curves.iter().take(4).enumerate() {
                let color = [PURPLE, RED, TEAL, BLUE][idx];
                let mut line: Vec<Pos2> = vec![];
                let mut env = f.env(&self.params, 0.);
                for i in 0..=720 {
                    let x = self.unmap(pos2(i as f32, 0.), false)[0];
                    env.insert(f.var.clone(), x as f64);
                    let y = curve.eval(&env) as f32;
                    let p = self.map([x, y]);
                    let valid = p.is_finite() && (-SIZE.y..=2. * SIZE.y).contains(&p.y);
                    if !valid || line.last().is_some_and(|q| (q.y - p.y).abs() > SIZE.y) {
                        if line.len() > 1 {
                            out.push(Path(std::mem::take(&mut line), color, 2.7));
                        }
                        line.clear();
                    }
                    if valid {
                        line.push(p);
                    }
                }
                if line.len() > 1 {
                    out.push(Path(line, color, 2.7));
                }
            }
        }
        for (idx, &(kind, a, b)) in self.objects.iter().enumerate() {
            let Some((u, v)) = self.objects_for(idx) else {
                continue;
            };
            let d = v - u;
            let mid = u.lerp(v, 0.5);
            let dist = number(d.length() / (36. * self.scale));
            let name = format!("{}{}", letter(a), letter(b));
            match kind {
                Relation::Segment => {
                    out.push(Path(vec![u, v], BLUE, 2.5));
                    if self.measures {
                        out.push(Text(mid + d.normalized().rot90() * 16., dist, BLUE));
                    }
                }
                Relation::Line | Relation::Bisector => {
                    if d.length() < 0.01 {
                        continue;
                    }
                    let normal = kind == Relation::Bisector;
                    let direction = if normal {
                        d.normalized().rot90()
                    } else {
                        d.normalized()
                    };
                    let anchor = mid + direction.dot(bounds.center() - mid) * direction;
                    out.push(Path(
                        vec![anchor - direction * 900., anchor + direction * 900.],
                        if normal { PURPLE } else { BLUE },
                        2.,
                    ));
                }
                Relation::Circle => {
                    out.push(Dot(u, d.length(), TEAL, false));
                    if self.measures {
                        out.push(Text(
                            u + vec2(0., -d.length() - 14.),
                            format!("r = {dist}"),
                            TEAL,
                        ));
                    }
                }
                Relation::Midpoint => {
                    out.push(Dot(mid, 4.5, PURPLE, true));
                    if self.labels {
                        out.push(Text(mid + vec2(0., 18.), format!("Milieu {name}"), PURPLE));
                    }
                }
            }
        }
        for (i, &pt) in self.points.iter().enumerate() {
            let p = self.map(pt);
            out.push(Dot(p, 5.5, RED, true));
            if self.labels {
                out.push(Text(p + vec2(11., -14.), letter(i).to_string(), INK));
            }
        }
        out
    }

    pub fn svg(&self, w: f32, h: f32) -> String {
        use Mark::*;
        let mut s = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 720 432"><rect width="720" height="432" fill="white"/>"#
        );
        for m in self.marks() {
            match m {
                Path(points, c, stroke) => {
                    let _ = write!(
                        s,
                        r##"<polyline fill="none" stroke="#{c:06x}" stroke-width="{stroke}" points=""##
                    );
                    for p in points {
                        let _ = write!(s, "{:.2},{:.2} ", p.x, p.y);
                    }
                    s.push_str("\"/>");
                }
                Dot(p, r, c, fill) => {
                    let bg = if fill {
                        format!("#{c:06x}")
                    } else {
                        "none".into()
                    };
                    let _ = write!(
                        s,
                        r##"<circle cx="{}" cy="{}" r="{r}" fill="{bg}" stroke="#{c:06x}" stroke-width="2"/>"##,
                        p.x, p.y
                    );
                }
                Text(p, t, c) => {
                    let _ = write!(
                        s,
                        r##"<text x="{}" y="{}" font-size="14" font-weight="600" font-family="Montserrat" paint-order="stroke" stroke="white" stroke-width="3" text-anchor="middle" fill="#{c:06x}">{t}</text>"##,
                        p.x,
                        p.y + 5.
                    );
                }
            }
        }
        s.push_str("</svg>");
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn point_motion_updates_constructions_and_grid() {
        let mut g = Plane::example();
        g.objects.push((Relation::Circle, 0, 1));
        g.objects.push((Relation::Bisector, 1, 2));
        g.objects.push((Relation::Line, 1, 2));
        g.expression = "x^2/5-3".into();
        let before = g.key();
        g.points[0] = [-1., 1.];
        assert_ne!(before, g.key());
        let (a, b) = g.objects_for(0).unwrap();
        assert_eq!(g.unmap(a, false), [-1., 1.]);
        let marks = g.marks();
        assert!(marks
            .iter()
            .any(|m| matches!(m,Mark::Dot(p,r,_,false) if p==&a && *r==a.distance(b))));
        assert!(marks
            .iter()
            .any(|m| matches!(m,Mark::Dot(p,_,_,true) if *p==a.lerp(b,0.5))));
        assert!(marks
            .iter()
            .any(|m| matches!(m,Mark::Path(v,_,_) if v.len()>100)));
        let svg = g.svg(600., 360.);
        assert!(crate::art::rasterize_with_fonts(&svg, 800).is_some());
        g.objects.push((Relation::Line, 0, 42));
        assert!(!g.valid());
    }
}
