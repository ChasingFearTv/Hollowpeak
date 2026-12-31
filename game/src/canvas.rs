//! Painting with shapes, lines and gradients, without jagged edges: what the sprites of plants are drawn with.
use crate::prelude::*;
use std::sync::{Arc, Mutex};

/// Colours as 0xAARRGGBB, row by row from the top.
#[derive(Clone, Default, PartialEq)]
pub struct Board {
    pub w: i32,
    pub h: i32,
    pub p: Arr<i32>,
}
impl Board {
    pub const NULL: Board = Board { w: 0, h: 0, p: Arr::NULL };
    pub fn new(w: i32, h: i32) -> Board {
        Board { w, h, p: Arr::new(w * h) }
    }
    pub fn is_null(&self) -> bool {
        self.p.is_null()
    }
    pub fn get_rgb(&self, x: i32, y: i32) -> i32 {
        self.p[x + y * self.w]
    }
    pub fn set_rgb(&self, x: i32, y: i32, c: i32) {
        self.p.set(x + y * self.w, c)
    }
    pub fn canvas(&self) -> Canvas {
        Canvas(Some(Arc::new(Mutex::new(Now { to: self.clone(), at: Placing::ONE, ink: Ink::Flat(-1), pen: Pen { w: 1., cap: 2, join: 0 }, clip: Contour::NULL, mask: None }))))
    }
    /// Without opacity.
    pub fn save(&self, f: &Path) {
        rt::files::io(std::fs::write(f.real(), self.png()), f)
    }
    /// The same bytes a file would hold.
    pub fn png(&self) -> Vec<u8> {
        let px: Vec<u8> = self.p.slice().iter().flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8]).collect();
        crate::pic::write_png(self.w as usize, self.h as usize, 3, &px)
    }
}

/// x' = a x + c y + e, y' = b x + d y + f
#[derive(Clone, Copy, PartialEq)]
pub struct Matrix(pub [f64; 6]);
impl Matrix {
    const ONE: Matrix = Matrix([1., 0., 0., 1., 0., 0.]);
    fn go(&self, p: P) -> P {
        let m = &self.0;
        [m[0] * p[0] + m[2] * p[1] + m[4], m[1] * p[0] + m[3] * p[1] + m[5]]
    }
    fn then(&self, o: Matrix) -> Matrix {
        let (a, b) = (&self.0, &o.0);
        Matrix([
            a[0] * b[0] + a[2] * b[1],
            a[1] * b[0] + a[3] * b[1],
            a[0] * b[2] + a[2] * b[3],
            a[1] * b[2] + a[3] * b[3],
            a[0] * b[4] + a[2] * b[5] + a[4],
            a[1] * b[4] + a[3] * b[5] + a[5],
        ])
    }
    fn back(&self) -> Matrix {
        let [a, b, c, d, e, f] = self.0;
        let n = a * d - b * c;
        Matrix([d / n, -b / n, -c / n, a / n, (c * f - d * e) / n, (b * e - a * f) / n])
    }
    fn turn(v: f64) -> Matrix {
        Matrix([v.cos(), v.sin(), -v.sin(), v.cos(), 0., 0.])
    }
}
/// A matrix that can be changed.
#[derive(Clone)]
pub struct Placing(Arc<Mutex<Matrix>>);
impl Placing {
    const ONE: Matrix = Matrix::ONE;
    pub fn moved(x: f64, y: f64) -> Placing {
        Placing(Arc::new(Mutex::new(Matrix([1., 0., 0., 1., x, y]))))
    }
    pub fn rotate(&self, v: f64) {
        let mut m = self.0.lock().unwrap();
        *m = m.then(Matrix::turn(v));
    }
    pub fn place(&self, c: &Contour) -> Contour {
        let m = *self.0.lock().unwrap();
        let o = Contour::new();
        *o.path() = c.path().iter().map(|s| Step { kind: s.kind, p: s.p.map(|q| m.go(q)) }).collect();
        o
    }
}

type P = [f64; 2];
#[derive(Clone, Copy)]
struct Step {
    /// 0 go to, 1 line, 2 bent once, 3 bent twice, 4 back to where it began
    kind: u8,
    p: [P; 3],
}
/// The border of a shape, or a line.
#[derive(Clone, Default)]
pub struct Contour(Option<Arc<Mutex<Vec<Step>>>>);
/// How far the handles of a quarter of a circle reach.
const ROUND: f64 = 0.5522847498307933;
impl Contour {
    pub const NULL: Contour = Contour(None);
    pub fn is_null(&self) -> bool {
        self.0.is_none()
    }
    pub fn new() -> Contour {
        Contour(Some(Default::default()))
    }
    fn path(&self) -> std::sync::MutexGuard<'_, Vec<Step>> {
        self.0.as_ref().unwrap_or_else(|| rt::shared::null()).lock().unwrap()
    }
    fn step(&self, kind: u8, a: P, b: P, c: P) {
        self.path().push(Step { kind, p: [a, b, c] })
    }
    pub fn move_to(&self, x: f64, y: f64) {
        self.step(0, [x, y], [0.; 2], [0.; 2])
    }
    pub fn line_to(&self, x: f64, y: f64) {
        self.step(1, [x, y], [0.; 2], [0.; 2])
    }
    pub fn quad_to(&self, cx: f64, cy: f64, x: f64, y: f64) {
        self.step(2, [cx, cy], [x, y], [0.; 2])
    }
    pub fn curve_to(&self, ax: f64, ay: f64, bx: f64, by: f64, x: f64, y: f64) {
        self.step(3, [ax, ay], [bx, by], [x, y])
    }
    pub fn close(&self) {
        self.step(4, [0.; 2], [0.; 2], [0.; 2])
    }
    pub fn line(x0: f64, y0: f64, x1: f64, y1: f64) -> Contour {
        let o = Contour::new();
        o.move_to(x0, y0);
        o.line_to(x1, y1);
        o
    }
    pub fn quad(x0: f64, y0: f64, cx: f64, cy: f64, x1: f64, y1: f64) -> Contour {
        let o = Contour::new();
        o.move_to(x0, y0);
        o.quad_to(cx, cy, x1, y1);
        o
    }
    pub fn rect(x: f64, y: f64, w: f64, h: f64) -> Contour {
        let o = Contour::line(x, y, x + w, y);
        o.line_to(x + w, y + h);
        o.line_to(x, y + h);
        o.close();
        o
    }
    pub fn ellipse(x: f64, y: f64, w: f64, h: f64) -> Contour {
        Contour::round(x, y, w, h, w, h)
    }
    /// A rectangle whose corners are quarters of an ellipse of this size.
    pub fn round(x: f64, y: f64, w: f64, h: f64, aw: f64, ah: f64) -> Contour {
        let (a, b, k) = (aw.min(w) / 2., ah.min(h) / 2., 1. - ROUND);
        let (x1, y1) = (x + w, y + h);
        let o = Contour::new();
        o.move_to(x1, y + b);
        o.line_to(x1, y1 - b);
        o.curve_to(x1, y1 - b * k, x1 - a * k, y1, x1 - a, y1);
        o.line_to(x + a, y1);
        o.curve_to(x + a * k, y1, x, y1 - b * k, x, y1 - b);
        o.line_to(x, y + b);
        o.curve_to(x, y + b * k, x + a * k, y, x + a, y);
        o.line_to(x1 - a, y);
        o.curve_to(x1 - a * k, y, x1, y + b * k, x1, y + b);
        o.close();
        o
    }
    /// A part of an ellipse from an angle on, in degrees against the clock. kind: 0 open, 1 closed by a line, 2 like a piece of pie.
    pub fn arc(x: f64, y: f64, w: f64, h: f64, from: f64, by: f64, kind: i32) -> Contour {
        let (cx, cy, a, b) = (x + w / 2., y + h / 2., w / 2., h / 2.);
        let n = (by.abs() / 90.).ceil().max(1.);
        let (step, mut t) = (-(by / n).to_radians(), -from.to_radians());
        let k = 4. / 3. * (step / 4.).tan();
        let o = Contour::new();
        o.move_to(cx + a * t.cos(), cy + b * t.sin());
        for _ in 0..n as i32 {
            let e = t + step;
            o.curve_to(
                cx + a * (t.cos() - k * t.sin()),
                cy + b * (t.sin() + k * t.cos()),
                cx + a * (e.cos() + k * e.sin()),
                cy + b * (e.sin() - k * e.cos()),
                cx + a * e.cos(),
                cy + b * e.sin(),
            );
            t = e;
        }
        if kind == 2 {
            o.line_to(cx, cy);
        }
        if kind > 0 {
            o.close();
        }
        o
    }
    /// From where to where it reaches: left, top, right, bottom. Nothing for an empty one.
    pub fn within(&self) -> Option<[f64; 4]> {
        let l = self.straight(Matrix::ONE);
        l.iter().flat_map(|l| &l.0).fold(None, |b, p| {
            let b = b.unwrap_or([p[0], p[1], p[0], p[1]]);
            Some([b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])])
        })
    }
    /// Straight pieces only, so short that nobody sees it, and whether each row is closed.
    fn straight(&self, m: Matrix) -> Vec<(Vec<P>, bool)> {
        let mut all: Vec<(Vec<P>, bool)> = vec![];
        for s in self.path().iter() {
            let q = s.p.map(|p| m.go(p));
            if s.kind == 0 {
                all.push((vec![q[0]], false));
                continue;
            }
            let Some(l) = all.last_mut() else { continue };
            if l.1 {
                let a = l.0[0];
                all.push((vec![a], false));
            }
            let l = all.last_mut().unwrap();
            let a = *l.0.last().unwrap();
            let far = |b: P, c: P| (b[0] - c[0]).hypot(b[1] - c[1]);
            match s.kind {
                1 => l.0.push(q[0]),
                2 => {
                    let n = ((far(a, q[0]) + far(q[0], q[1])).sqrt() * 1.5).ceil().clamp(4., 200.) as i32;
                    for i in 1..=n {
                        let t = i as f64 / n as f64;
                        let u = 1. - t;
                        l.0.push([0, 1].map(|k| u * u * a[k] + 2. * t * u * q[0][k] + t * t * q[1][k]));
                    }
                }
                3 => {
                    let n = ((far(a, q[0]) + far(q[0], q[1]) + far(q[1], q[2])).sqrt() * 1.5).ceil().clamp(4., 200.) as i32;
                    for i in 1..=n {
                        let t = i as f64 / n as f64;
                        let u = 1. - t;
                        l.0.push([0, 1].map(|k| u * u * u * a[k] + 3. * t * u * u * q[0][k] + 3. * t * t * u * q[1][k] + t * t * t * q[2][k]));
                    }
                }
                _ => l.1 = true,
            }
        }
        all
    }
}

/// One colour, or two that run into each other between two points.
#[derive(Clone, Copy, PartialEq)]
pub enum Ink {
    Flat(i32),
    Between([f64; 2], i32, [f64; 2], i32),
}
impl Default for Ink {
    fn default() -> Ink {
        Ink::Flat(0)
    }
}
impl Ink {
    pub fn is_null(&self) -> bool {
        false
    }
    pub fn rgb(r: i32, g: i32, b: i32) -> Ink {
        Ink::rgba(r, g, b, 255)
    }
    pub fn rgba(r: i32, g: i32, b: i32, a: i32) -> Ink {
        Ink::Flat(a << 24 | r << 16 | g << 8 | b)
    }
    pub fn between(x0: f32, y0: f32, a: &Ink, x1: f32, y1: f32, b: &Ink) -> Ink {
        let c = |i: &Ink| if let Ink::Flat(c) = i { *c } else { 0 };
        Ink::Between([x0 as f64, y0 as f64], c(a), [x1 as f64, y1 as f64], c(b))
    }
}
/// Width, ends (0 cut off, 1 round, 2 square) and corners (0 pointed, 1 round, 2 cut off).
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Pen {
    w: f64,
    cap: i32,
    join: i32,
}
impl Pen {
    pub fn new(w: f32, cap: i32, join: i32) -> Pen {
        Pen { w: w as f64, cap, join }
    }
}

struct Now {
    to: Board,
    at: Matrix,
    ink: Ink,
    pen: Pen,
    clip: Contour,
    /// Which pixels may be painted.
    mask: Option<Arc<Vec<bool>>>,
}
#[derive(Clone, Default)]
pub struct Canvas(Option<Arc<Mutex<Now>>>);
impl Canvas {
    pub fn is_null(&self) -> bool {
        self.0.is_none()
    }
    fn now(&self) -> std::sync::MutexGuard<'_, Now> {
        self.0.as_ref().unwrap_or_else(|| rt::shared::null()).lock().unwrap()
    }
    pub fn set_ink(&self, i: &Ink) {
        self.now().ink = *i
    }
    pub fn set_pen(&self, p: &Pen) {
        self.now().pen = *p
    }
    pub fn get_placing(&self) -> Placing {
        Placing(Arc::new(Mutex::new(self.now().at)))
    }
    pub fn set_placing(&self, p: &Placing) {
        self.now().at = *p.0.lock().unwrap()
    }
    pub fn translate(&self, x: f64, y: f64) {
        let mut n = self.now();
        n.at = n.at.then(Matrix([1., 0., 0., 1., x, y]))
    }
    pub fn scale(&self, x: f64, y: f64) {
        let mut n = self.now();
        n.at = n.at.then(Matrix([x, 0., 0., y, 0., 0.]))
    }
    pub fn rotate(&self, v: f64) {
        let mut n = self.now();
        n.at = n.at.then(Matrix::turn(v))
    }
    /// What `clip` left, in pixels.
    pub fn get_clip(&self) -> Contour {
        self.now().clip.clone()
    }
    pub fn set_clip(&self, c: &Contour) {
        let mut n = self.now();
        n.clip = c.clone();
        n.mask = None;
        if !c.is_null() {
            let m = n.cut(c, Matrix::ONE);
            n.mask = Some(Arc::new(m));
        }
    }
    /// From now on only inside of this as well.
    pub fn clip(&self, c: &Contour) {
        let mut n = self.now();
        let at = n.at;
        let mut m = n.cut(c, at);
        if let Some(old) = &n.mask {
            m.iter_mut().zip(old.iter()).for_each(|(a, b)| *a &= b)
        }
        n.clip = Placing(Arc::new(Mutex::new(at))).place(c);
        n.mask = Some(Arc::new(m));
    }
    pub fn fill(&self, c: &Contour) {
        let n = self.now();
        let l = c.straight(n.at).into_iter().map(|l| l.0).collect();
        n.paint(l)
    }
    pub fn draw(&self, c: &Contour) {
        let n = self.now();
        // the pen is as wide as everything else is large
        let mut o = vec![];
        let one = (n.at.0[0].hypot(n.at.0[1]) + n.at.0[2].hypot(n.at.0[3])) / 2.;
        let r = n.pen.w / 2. * one;
        for (mut l, closed) in c.straight(n.at) {
            l.dedup_by(|a, b| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-9);
            let mut closed = closed;
            if closed && l.len() > 1 && (l[0][0] - l[l.len() - 1][0]).hypot(l[0][1] - l[l.len() - 1][1]) < 1e-9 {
                l.pop();
            }
            closed &= l.len() > 2;
            stroke(&l, closed, r, n.pen, &mut o)
        }
        n.paint(o)
    }
}
fn circle(c: P, r: f64) -> Vec<P> {
    let n = ((r.sqrt() * 8.).ceil() as i32).clamp(8, 96);
    (0..n).map(|i| i as f64 / n as f64 * std::f64::consts::TAU).map(|a| [c[0] + r * a.cos(), c[1] + r * a.sin()]).collect()
}
/// The outlines whose sum is a line drawn with a pen. All of them turn the same way.
fn stroke(l: &[P], closed: bool, r: f64, pen: Pen, o: &mut Vec<Vec<P>>) {
    let n = l.len();
    if n == 1 {
        if pen.cap == 1 {
            o.push(circle(l[0], r));
        }
        return;
    }
    let pieces = if closed { n } else { n - 1 };
    let way = |i: usize| {
        let (a, b) = (l[i % n], l[(i + 1) % n]);
        let d = (b[0] - a[0]).hypot(b[1] - a[1]);
        [(b[0] - a[0]) / d, (b[1] - a[1]) / d]
    };
    let mut put = |mut p: Vec<P>| {
        let s: f64 = (0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()])).map(|(a, b)| a[0] * b[1] - a[1] * b[0]).sum();
        if s < 0. {
            p.reverse();
        }
        o.push(p)
    };
    for i in 0..pieces {
        let (mut a, mut b, d) = (l[i], l[(i + 1) % n], way(i));
        if !closed && pen.cap == 2 {
            if i == 0 {
                a = [a[0] - d[0] * r, a[1] - d[1] * r];
            }
            if i == pieces - 1 {
                b = [b[0] + d[0] * r, b[1] + d[1] * r];
            }
        }
        let s = [-d[1] * r, d[0] * r];
        put(vec![[a[0] + s[0], a[1] + s[1]], [b[0] + s[0], b[1] + s[1]], [b[0] - s[0], b[1] - s[1]], [a[0] - s[0], a[1] - s[1]]]);
    }
    if !closed && pen.cap == 1 {
        put(circle(l[0], r));
        put(circle(l[n - 1], r));
    }
    for i in if closed { 0..n } else { 1..n - 1 } {
        let (d, e, p) = (way((i + n - 1) % n), way(i), l[i]);
        if pen.join == 1 {
            put(circle(p, r));
            continue;
        }
        let side = if d[0] * e[1] - d[1] * e[0] > 0. { -r } else { r };
        let (a, b) = ([p[0] - d[1] * side, p[1] + d[0] * side], [p[0] - e[1] * side, p[1] + e[0] * side]);
        let half = ((1. + d[0] * e[0] + d[1] * e[1]) / 2.).sqrt();
        if pen.join == 0 && half > 0.1 {
            let m = [a[0] + b[0] - 2. * p[0], a[1] + b[1] - 2. * p[1]];
            let k = r / half / m[0].hypot(m[1]).max(1e-12);
            put(vec![p, a, [p[0] + m[0] * k, p[1] + m[1] * k], b]);
        } else {
            put(vec![p, a, b]);
        }
    }
}
/// Finer steps than pixels, in both directions.
const SUB: i32 = 8;
impl Now {
    /// For every row of steps: where the outline is crossed, and which way.
    fn rows(&self, l: &[Vec<P>], sub: i32, mut each: impl FnMut(i32, &[(f64, i32)])) {
        let s = sub as f64;
        let mut edges: Vec<(i32, i32, f64, f64, i32)> = vec![];
        for p in l {
            for i in 0..p.len() {
                let (mut a, mut b, mut way) = (p[i], p[(i + 1) % p.len()], 1);
                if a[1] > b[1] {
                    (a, b, way) = (b, a, -1);
                }
                let from = ((a[1] * s - 0.5).ceil() as i32).max(0);
                let to = ((b[1] * s - 0.5).ceil() as i32).min(self.to.h * sub);
                if from < to {
                    let k = (b[0] - a[0]) / (b[1] - a[1]);
                    edges.push((from, to, a[0] * s + ((from as f64 + 0.5) - a[1] * s) * k, k, way));
                }
            }
        }
        edges.sort_by_key(|e| e.0);
        let (mut live, mut next, mut x): (Vec<(i32, f64, f64, i32)>, usize, Vec<(f64, i32)>) = (vec![], 0, vec![]);
        let Some(first) = edges.first() else { return };
        for y in first.0..self.to.h * sub {
            live.retain(|e| e.0 > y);
            while next < edges.len() && edges[next].0 == y {
                let e = edges[next];
                live.push((e.1, e.2, e.3, e.4));
                next += 1;
            }
            if live.is_empty() {
                if next == edges.len() {
                    break;
                }
                continue;
            }
            x.clear();
            x.extend(live.iter().map(|e| (e.1, e.3)));
            x.sort_by(|a, b| a.0.total_cmp(&b.0));
            each(y, &x);
            live.iter_mut().for_each(|e| e.1 += e.2);
        }
    }
    /// The pixels whose middle is inside.
    fn cut(&self, c: &Contour, at: Matrix) -> Vec<bool> {
        let w = self.to.w;
        let mut m = vec![false; (w * self.to.h) as usize];
        let l: Vec<Vec<P>> = c.straight(at).into_iter().map(|l| l.0).collect();
        self.rows(&l, 1, |y, x| {
            let mut turns = 0;
            for i in 0..x.len() {
                turns += x[i].1;
                if turns != 0 && i + 1 < x.len() {
                    let (a, b) = (((x[i].0 - 0.5).ceil() as i32).clamp(0, w), ((x[i + 1].0 - 0.5).ceil() as i32).clamp(0, w));
                    if a < b {
                        m[(y * w + a) as usize..(y * w + b) as usize].fill(true);
                    }
                }
            }
        });
        m
    }
    fn paint(&self, l: Vec<Vec<P>>) {
        let w = self.to.w;
        let mut row = vec![0i32; w as usize + 2];
        let mut at = -1;
        let back = self.at.back();
        let mut flush = |y: i32, row: &mut Vec<i32>| {
            let mut sum = 0;
            for x in 0..w {
                sum += std::mem::take(&mut row[x as usize]);
                if sum > 0 && self.mask.as_ref().is_none_or(|m| m[(y * w + x) as usize]) {
                    self.dot(x, y, sum as f64 / (SUB * SUB) as f64, &back);
                }
            }
            row.fill(0);
        };
        self.rows(&l, SUB, |y, x| {
            if y / SUB != at {
                if at >= 0 {
                    flush(at, &mut row);
                }
                at = y / SUB;
            }
            let mut turns = 0;
            for i in 0..x.len() {
                turns += x[i].1;
                if turns != 0 && i + 1 < x.len() {
                    let (a, b) = (((x[i].0 - 0.5).ceil() as i32).clamp(0, w * SUB), ((x[i + 1].0 - 0.5).ceil() as i32).clamp(0, w * SUB));
                    if a >= b {
                        continue;
                    }
                    // the first and last pixel only in part, all between them in full: written down as changes from one pixel to the next
                    for (e, sign) in [(a, 1), (b, -1)] {
                        let (p, part) = ((e / SUB) as usize, e % SUB);
                        row[p] += sign * (SUB - part);
                        row[p + 1] += sign * part;
                    }
                }
            }
        });
        if at >= 0 {
            flush(at, &mut row);
        }
    }
    fn dot(&self, x: i32, y: i32, cover: f64, back: &Matrix) {
        let c = match self.ink {
            Ink::Flat(c) => c,
            Ink::Between(a, c, b, d) => {
                let p = back.go([x as f64 + 0.5, y as f64 + 0.5]);
                let v = [b[0] - a[0], b[1] - a[1]];
                let t = (((p[0] - a[0]) * v[0] + (p[1] - a[1]) * v[1]) / (v[0] * v[0] + v[1] * v[1])).clamp(0., 1.);
                [24, 16, 8, 0].iter().fold(0, |o, k| o | (((c >> k & 255) as f64 * (1. - t) + (d >> k & 255) as f64 * t + 0.5) as i32) << k)
            }
        };
        let a = (c >> 24 & 255) as f64 / 255. * cover;
        let i = x + y * self.to.w;
        let old = self.to.p[i];
        let b = (old >> 24 & 255) as f64 / 255. * (1. - a);
        let all = a + b;
        if all <= 0. {
            return;
        }
        let mix = |k: i32| ((((c >> k & 255) as f64 * a + (old >> k & 255) as f64 * b) / all + 0.5) as i32) << k;
        self.to.p.set(i, ((all * 255. + 0.5) as i32) << 24 | mix(16) | mix(8) | mix(0));
    }
}
