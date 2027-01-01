#[allow(unused_imports)]
use crate::prelude::*;

/// Paints every block texture at startup. Opaque layers keep a height value in alpha for relief; cut-out layers keep opacity there.
#[derive(Default)]
#[repr(C)]
pub struct Textures { pub px: Fin<Arr<Arr<i8>>>, }
impl rt::Obj for Textures {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 402, name: "hp.Textures", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.px, to); }
}
/// What all of `Textures` share.
#[derive(Default)]
pub struct TexturesStatics {
    pub loaded: Var<bool>,
    /// Pixels along one block in the textures in use.
    pub size: Var<i32>,
}
static TEXTURES_STATICS: rt::shared::Statics<TexturesStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Textures {
    pub const N: i32 = 512;
    #[inline]
    pub fn st() -> &'static TexturesStatics { TEXTURES_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static TexturesStatics) {}
    pub fn new() -> Ref<Textures> {
        let it = Ref::<Textures>::alloc(); it.construct(); it
    }
    pub fn construct(&self) { Fin::init(&self.px, Arr::<Arr<i8>>::new(Blocks::LAYERS)); }
    pub fn n(u: f32, v: f32, f: i32, s: i32) -> f32 { 0.5 + Paint::fbm2(u, v, f, f, 4, s) * 1.1 }
    pub fn n_5(u: f32, v: f32, fx: i32, fy: i32, s: i32) -> f32 { 0.5 + Paint::fbm2(u, v, fx, fy, 3, s) * 1.1 }
    pub fn ss(a: f32, b: f32, x: f32) -> f32 { Noise::ss(a as f64, b as f64, x as f64) as f32 }
    pub fn c01(x: f32) -> f32 { if x < 0. { 0. } else { min(x, 1.) } }
    pub fn col(o: &Arr<f32>, c: i32, m: f32) {
        o.set(0, (c >> 16 & 255) as f32 / 255. * m);
        o.set(1, (c >> 8 & 255) as f32 / 255. * m);
        o.set(2, (c & 255) as f32 / 255. * m);
    }
    pub fn mix(o: &Arr<f32>, c: i32, t: f32) {
        o.add(0, ((c >> 16 & 255) as f32 / 255. - o[0]) * t);
        o.add(1, ((c >> 8 & 255) as f32 / 255. - o[1]) * t);
        o.add(2, ((c & 255) as f32 / 255. - o[2]) * t);
    }
    pub fn paint(&self, layer: i32, p: &Fun<dyn Fn(f32, f32, &Arr<f32>)>) {
        let d: Arr<i8> = Arr::<i8>::new(Textures::N * Textures::N * 4);
        let o: Arr<f32> = Arr::<f32>::new(4);
        for y in 0..Textures::N {
            for x in 0..Textures::N {
                o.set(3, 0.5);
                (p)((x as f32 + 0.5) / Textures::N as f32, (y as f32 + 0.5) / Textures::N as f32, &o);
                let i: i32 = (x + y * Textures::N) * 4;
                for k in 0..4 { d.set(i + k, (Textures::c01(o[k]) * 255.) as i32 as i8); }
            }
        }
        self.px.set(layer, d.clone());
    }
    pub fn sprite(&self, layer: i32, q: &Fun<dyn Fn(&Canvas, &Random)>) {
        let S: i32 = Textures::N * 2;
        let im: Board = Board::new(S, S);
        let g: Canvas = im.canvas();
        ();
        ();
        g.scale(S as f64, S as f64);
        (q)(&g, &Random::new(layer as i64 * 77));
        ();
        let d: Arr<i8> = Arr::<i8>::new(Textures::N * Textures::N * 4);
        let mut ar: f32 = 0.;
        let mut ag: f32 = 0.;
        let mut ab: f32 = 0.;
        let mut aw: f32 = 0.;
        for y in 0..Textures::N {
            for x in 0..Textures::N {
                let mut r: f32 = 0.;
                let mut gg: f32 = 0.;
                let mut b: f32 = 0.;
                let mut a: f32 = 0.;
                for k in 0..4 {
                    let c: i32 = im.get_rgb(x * 2 + (k & 1), y * 2 + (k >> 1));
                    let w: f32 = (c as u32 >> 24) as i32 as f32 / 255.;
                    r += (c >> 16 & 255) as f32 * w;
                    gg += (c >> 8 & 255) as f32 * w;
                    b += (c & 255) as f32 * w;
                    a += w;
                }
                let i: i32 = (x + y * Textures::N) * 4;
                if a > 0. {
                    d.set(i, (r / a) as i32 as i8);
                    d.set(i + 1, (gg / a) as i32 as i8);
                    d.set(i + 2, (b / a) as i32 as i8);
                    ar += r;
                    ag += gg;
                    ab += b;
                    aw += a;
                }
                d.set(i + 3, (a * 63.75) as i32 as i8);
            }
        }
        for i in (0..d.len()).step_by(4) {
            if d[i + 3] as i32 == 0 {
                d.set(i, (ar / aw) as i32 as i8);
                d.set(i + 1, (ag / aw) as i32 as i8);
                d.set(i + 2, (ab / aw) as i32 as i8);
            }
        }
        Textures::bleed(&d);
        self.px.set(layer, d.clone());
    }
    pub fn bleed(d: &Arr<i8>) {
        for it in 0..12 {
            let s: Arr<i8> = d.copy();
            for y in 1..Textures::N - 1 {
                for x in 1..Textures::N - 1 {
                    let i: i32 = (x + y * Textures::N) * 4;
                    if s[i + 3] as i32 & 255 > 8 { continue; }
                    let mut r: i32 = 0;
                    let mut g: i32 = 0;
                    let mut b: i32 = 0;
                    let mut w: i32 = 0;
                    for k in 0..4 {
                        let j: i32 = i + (if k == 0 { 4 } else if k == 1 { -4 } else if k == 2 { Textures::N * 4 } else { -Textures::N * 4 });
                        if s[j + 3] as i32 & 255 > it * 0 + 8 || s[j + 3] as i32 == 1 {
                            r += s[j] as i32 & 255;
                            g += s[j + 1] as i32 & 255;
                            b += s[j + 2] as i32 & 255;
                            w += 1;
                        }
                    }
                    if w > 0 {
                        d.set(i, (r / w) as i8);
                        d.set(i + 1, (g / w) as i8);
                        d.set(i + 2, (b / w) as i8);
                        d.set(i + 3, 1);
                    }
                }
            }
        }
    }
    pub fn rock(&self, l: i32, base: i32, dark: i32, seed: i32, cells: i32) {
        self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
            let a: f32 = Textures::n(u, v, 4, seed);
            let b: f32 = Textures::n(u, v, 12, seed + 9);
            let w: Arr<f32> = Paint::worley((u + a * 0.06) * cells as f32, (v + b * 0.04) * cells as f32, 0., cells, seed, false);
            let cr: f32 = Textures::ss(0.02, 0.13, w[1] - w[0]);
            let pl: f32 = Paint::h((w[0] * 7.) as i32, 3, seed, 1);
            Textures::col(o, base, 0.80 + 0.34 * a + 0.10 * (b - 0.5));
            Textures::mix(o, dark, (1. - cr) * 0.62);
            o.set(3, 0.25 + cr * 0.45 + a * 0.3);
        }));
    }
    pub fn soft(&self, l: i32, base: i32, spot: i32, seed: i32) {
        self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
            let a: f32 = Textures::n(u, v, 3, seed);
            let b: f32 = Textures::n(u, v, 16, seed + 4);
            let c: f32 = Textures::n(u, v, 40, seed + 8);
            Textures::col(o, base, 0.88 + 0.22 * a + 0.10 * (c - 0.5));
            Textures::mix(o, spot, Textures::ss(0.60, 0.72, b) * 0.45);
            o.set(3, 0.3 + b * 0.4 + c * 0.2);
        }));
    }
    pub fn planks(&self, l: i32, base: i32, dark: i32, seed: i32) { self.planks_5(l, base, dark, seed, true); }
    /// Four boards per block. Without joints the shader adds them, so boards can be longer than a block.
    pub fn planks_5(&self, l: i32, base: i32, dark: i32, seed: i32, joints: bool) {
        self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
            let row: i32 = (v * 4.) as i32;
            let f: f32 = v * 4. - row as f32;
            let off: f32 = Paint::h(row, 1, seed, 3);
            let uu: f32 = (u + off) % 1.;
            let half: i32 = if joints && uu >= 0.5 { 1 } else { 0 };
            let t: f32 = Paint::h(row, half, seed, 5);
            let g: f32 = Textures::n_5(u + t, v * 4. % 1. * 0.25 + row as f32 * 0.25, 3, 40, seed + row);
            let k: f32 = Textures::n(u, v, 2, seed + 40);
            Textures::col(o, base, 0.84 + 0.20 * t + 0.22 * (g - 0.5) + 0.08 * k);
            let rx: f32 = uu * 2. % 1. - 0.5;
            let ry: f32 = f - 0.5;
            let kn: f32 = ((Textures::sq((rx - (t - 0.5) * 0.7) * 2.2) + Textures::sq((ry - 0.1) * 1.1)) as f64).sqrt() as f32;
            if t > 0.6 {
                Textures::mix(o, dark, Textures::ss(0.13, 0.05, kn) * 0.6 + 0.25 * Textures::ss(0.03, 0., (kn - 0.19).abs()));
            }
            let e: f32 = if joints { min(min(f, 1. - f), min(uu % 0.5, 0.5 - uu % 0.5) * 4.) } else { min(f, 1. - f) };
            Textures::mix(o, dark, Textures::ss(0.075, 0.02, e) * 0.85);
            Textures::mix(o, 0xfff0d0, Textures::ss(0.06, 0.10, f) * Textures::ss(0.17, 0.11, f) * 0.22);
            let nx: f32 = min(uu % 0.5, 0.5 - uu % 0.5);
            let nd: f32 = hypot(((nx - 0.035) * 4.) as f64, min((f - 0.3).abs(), (f - 0.7).abs()) as f64) as f32;
            if joints { Textures::mix(o, 0x3a3434, Textures::ss(0.06, 0.035, nd) * 0.8); }
            o.set(3, Textures::ss(0.02, 0.10, e) * 0.7 + g * 0.25);
        }));
    }
    pub fn sq(x: f32) -> f32 { x * x }
    pub fn bricks(&self, l: i32, base: i32, alt: i32, mortar: i32, rows: i32, cols: i32, gap: f32, seed: i32, moss: i32) {
        self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
            let vv: f32 = v * rows as f32;
            let row: i32 = vv as i32;
            let uu: f32 = u * cols as f32 + (row & 1) as f32 * 0.5;
            let c: i32 = floor_mod(uu as i32, cols);
            let fx: f32 = uu - uu as i32 as f32;
            let fy: f32 = vv - row as f32;
            let t: f32 = Paint::h(c, row, seed, 2);
            let a: f32 = Textures::n(u, v, 6, seed);
            let b: f32 = Textures::n(u, v, 20, seed + 3);
            let wob: f32 = (b - 0.5) * 0.05;
            let ex: f32 = min(fx, 1. - fx) / cols as f32 * rows as f32 + wob;
            let ey: f32 = min(fy, 1. - fy) + wob;
            let r: f32 = 0.16;
            let e: f32 = if ex < r && ey < r { r - hypot((r - ex) as f64, (r - ey) as f64) as f32 } else { min(ex, ey) };
            let m: f32 = Textures::ss(gap, gap + 0.05, e);
            Textures::col(o, base, 0.78 + 0.22 * t + 0.24 * a);
            Textures::mix(o, alt, Textures::ss(0.62, 0.8, Paint::h(c, row, seed, 8)) * 0.7);
            Textures::mix(o, 0xffffff, Textures::ss(gap + 0.16, gap + 0.05, fy) * m * 0.13);
            Textures::mix(o, 0, Textures::ss(1. - gap - 0.16, 1. - gap - 0.04, fy) * m * 0.16);
            let q: Arr<f32> = o.copy();
            Textures::col(o, mortar, 0.85 + 0.3 * b);
            for k in 0..3 { o.add(k, (q[k] - o[k]) * m); }
            if moss != 0 {
                Textures::mix(o, moss, Textures::ss(0.52, 0.66, Textures::n(u, v, 4, seed + 70)) * (0.55 + 0.4 * (1. - m)));
            }
            o.set(3, m * 0.75 + b * 0.2);
        }));
    }
    pub fn bark(&self, l: i32, base: i32, dark: i32, seed: i32, ridges: f32, birch: bool) {
        self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
            let w: f32 = Textures::n_5(u, v, 3, 2, seed) - 0.5;
            let a: f32 = Textures::n_5(u + w * 0.12, v, 14, 3, seed + 5);
            let b: f32 = Textures::n_5(u, v, 30, 8, seed + 9);
            let g: f32 = Textures::n(u, v, 3, seed + 20);
            Textures::col(o, base, 0.80 + 0.30 * g + 0.16 * (b - 0.5));
            if birch {
                let s: f32 = Textures::ss(0.66, 0.76, Textures::n_5(u, v, 5, 22, seed + 31)) * Textures::ss(0.45, 0.6, Textures::n_5(u, v, 6, 6, seed + 44));
                Textures::mix(o, dark, s * 0.85);
                o.set(3, 0.7 - s * 0.4);
            } else {
                let cr: f32 = Textures::ss(0.52, 0.36, a) * ridges;
                Textures::mix(o, dark, cr * 0.8);
                Textures::mix(o, 0xffe8c0, Textures::ss(0.60, 0.74, a) * 0.16);
                o.set(3, 1. - cr * 0.8);
            }
        }));
    }
    pub fn leaf_shape(x: f64, y: f64, len: f64, w: f64, ang: f64) -> Contour {
        let p: Contour = Contour::new();
        p.move_to(0., 0.);
        p.curve_to(len * 0.3, -w, len * 0.8, -w * 0.7, len, 0.);
        p.curve_to(len * 0.8, w * 0.7, len * 0.3, w, 0., 0.);
        let t: Placing = Placing::moved(x, y);
        t.rotate(ang);
        t.place(&p)
    }
    /// A painted leaf in greys: darker lower half, a pale rib with side veins, a lighter tip. m is the brightness.
    pub fn leaf(g: &Canvas, x: f64, y: f64, len: f64, w: f64, ang: f64, m: f64) {
        let keep: Placing = g.get_placing();
        g.translate(x, y);
        g.rotate(ang);
        let s: Contour = Textures::leaf_shape(0., 0., len, w, 0.);
        g.set_ink(&Ink::between(0., 0., &Textures::g(m * 0.80), len as f32, 0., &Textures::g(m * 1.14)));
        g.fill(&s);
        let clip: Contour = g.get_clip();
        g.clip(&s);
        g.set_ink(&Ink::rgba(0, 0, 0, 38));
        g.fill(&Contour::rect(0., 0., len, w));
        g.set_ink(&Ink::rgba(255, 255, 255, 46));
        g.set_pen(&Pen::new((w * 0.07) as f32, 1, 1));
        for k in 1..7 {
            let t: f64 = k as f64 / 7.5 * len;
            g.draw(&Contour::quad(t, 0., t + len * 0.06, -w * 0.35, t + len * 0.17, -w * 0.72));
            g.draw(&Contour::quad(t, 0., t + len * 0.06, w * 0.35, t + len * 0.17, w * 0.72));
        }
        g.set_ink(&Ink::rgba(0, 0, 0, 30));
        for k in 1..7 {
            let t: f64 = (k as f64 + 0.3) / 7.5 * len;
            g.draw(&Contour::quad(t, 0., t + len * 0.06, -w * 0.35, t + len * 0.17, -w * 0.72));
            g.draw(&Contour::quad(t, 0., t + len * 0.06, w * 0.35, t + len * 0.17, w * 0.72));
        }
        g.set_ink(&Textures::g(min(1., m * 1.42)));
        g.set_pen(&Pen::new((w * 0.13) as f32, 1, 1));
        g.draw(&Contour::line(0., 0., len * 0.94, 0.));
        g.set_clip(&clip);
        g.set_ink(&Ink::rgba(0, 0, 0, 60));
        g.set_pen(&Pen::new((w * 0.07) as f32, 2, 0));
        g.draw(&s);
        g.set_placing(&keep);
    }
    pub fn g(v: f64) -> Ink {
        let k: i32 = max(0., min(255., v * 255.)) as i32;
        Ink::rgb(k, k, k)
    }
    pub fn rgb(c: i32, m: f64) -> Ink {
        Ink::rgb(min(255., (c >> 16 & 255) as f64 * m) as i32, min(255., (c >> 8 & 255) as f64 * m) as i32, min(255., (c & 255) as f64 * m) as i32)
    }
    pub fn line(g: &Canvas, c: &Ink, w: f64, x0: f64, y0: f64, cx: f64, cy: f64, x1: f64, y1: f64) {
        g.set_ink(c);
        g.set_pen(&Pen::new(w as f32, 1, 1));
        g.draw(&Contour::quad(x0, y0, cx, cy, x1, y1));
    }
    /// Draws something near a border on the opposite side as well.
    pub fn wrap(x: f64, y: f64, q: &Fun<dyn Fn(f64, f64)>) {
        for a in -1..2 {
            for b in -1..2 {
                if x + a as f64 > -0.3 && (x + a as f64) < 1.3 && y + b as f64 > -0.3 && (y + b as f64) < 1.3 { (q)(x + a as f64, y + b as f64); }
            }
        }
    }
    pub fn heather(&self, l: i32) {
        self.sprite(l, &fun!(move |g: &Canvas, r: &Random| {
            for i in 0..26 {
                let x: f64 = 0.5 + (i as f64 / 25. - 0.5) * 0.74;
                let tip: f64 = 0.5 + (i as f64 / 25. - 0.5) * 0.92 + (r.next_double() - 0.5) * 0.08;
                let top: f64 = 0.06 + r.next_double() * 0.40;
                Textures::line(g, &Textures::rgb(0x5c7a40, 0.8 + r.next_double() * 0.3), 0.008, x, 1., (x + tip) / 2., 0.62, tip, top);
                for k in 0..9 {
                    let t: f64 = 0.42 + k as f64 * 0.068;
                    let px: f64 = (1. - t) * (1. - t) * x + 2. * t * (1. - t) * (x + tip) / 2. + t * t * tip;
                    let py: f64 = (1. - t) * (1. - t) + 2. * t * (1. - t) * 0.62 + t * t * top;
                    let q: f64 = 0.0215 - k as f64 * 0.0013;
                    g.set_ink(&Textures::rgb(if k % 3 == 0 { 0xc49ae0 } else if k % 2 == 0 { 0x9a66c4 } else { 0xb07ed2 }, 0.85 + r.next_double() * 0.3));
                    g.fill(&Contour::ellipse(px - q + (if k % 2 == 0 { 0.007 } else { -0.007 }), py - q, q * 2., q * 1.7));
                }
            }
        }));
    }
    /// A handful of small flowers on slim stems, some in bud, instead of one big one: five to a card, two or three cards to a block.
    pub fn posy(&self, l: i32, stem: i32, leaf: i32, b: &Fun<dyn Fn(&Canvas, f64, f64, f64, f64, &Random)>) {
        self.sprite(l, &{
            let b = b.clone();
            fun!(move |g: &Canvas, r: &Random| {
                let t: Arr<Arr<f64>> = arr![arr![0.13, 0.30], arr![0.32, 0.11], arr![0.52, 0.34], arr![0.70, 0.15], arr![0.88, 0.27], arr![0.42, 0.55],
                    arr![0.79, 0.50]];
                for i in 0..t.len() {
                    let x0: f64 = 0.5 + (t[i][0] - 0.5) * 0.55;
                    let x: f64 = t[i][0];
                    let y: f64 = t[i][1];
                    let mx: f64 = (x0 + x) / 2. + (r.next_double() - 0.5) * 0.06;
                    let my: f64 = y + (1. - y) * 0.5;
                    Textures::line(g, &Textures::rgb(stem, 0.85 + r.next_double() * 0.3), 0.016, x0, 1., mx, my, x, y);
                    for k in 0..2 {
                        let h: f64 = 0.3 + k as f64 * 0.26 + r.next_double() * 0.08;
                        let px: f64 = (1. - h) * (1. - h) * x0 + 2. * h * (1. - h) * mx + h * h * x;
                        let py: f64 = (1. - h) * (1. - h) + 2. * h * (1. - h) * my + h * h * y;
                        g.set_ink(&Textures::rgb(leaf, 0.8 + r.next_double() * 0.35));
                        g.fill(&Textures::leaf_shape(px, py, 0.11 + r.next_double() * 0.04, 0.022, if (k + i) % 2 == 0 { -0.6 } else { PI + 0.6 }));
                    }
                }
                for i in 0..t.len() {
                    (b)(g, t[i][0], t[i][1], if i < 5 { 0.40 + r.next_double() * 0.05 } else { 0.24 }, r.next_double() * 6.283, r);
                }
            })
        });
    }
    pub fn flower(&self, l: i32, petal: i32, heart: i32, petals: i32, len: f64, wid: f64) {
        self.posy(l, 0x5a9a3c, 0x62a040, &fun!(move |g: &Canvas, x: f64, y: f64, s: f64, turn: f64, r: &Random| {
            for ring in 0..2 {
                for i in 0..petals {
                    let a: f64 = turn + i as f64 * PI * 2. / petals as f64 + ring as f64 * 0.4;
                    g.set_ink(&Textures::rgb(petal, (if ring == 0 { 0.80 } else { 1.02 }) * (0.94 + r.next_double() * 0.1)));
                    g.fill(&Textures::leaf_shape(x, y, len * s * (if ring == 0 { 1. } else { 0.78 }), wid * s * 1.15, a));
                }
            }
            let q: f64 = 0.062 * s;
            g.set_ink(&Textures::rgb(heart, 0.8));
            g.fill(&Contour::ellipse(x - q, y - q, q * 2., q * 2.));
            g.set_ink(&Textures::rgb(heart, 1.1));
            g.fill(&Contour::ellipse(x - q * 0.7, y - q * 0.8, q * 1.4, q * 1.4));
        }));
    }
    pub fn one(&self, l: i32) {
        match l {
            Blocks::X_NONE => {
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| { o.set(0, o.put(1, o.put(2, 1.))); }));
            }
            Blocks::X_DIRT => { self.soft(l, 0x946a46, 0x6a4a34, 11); }
            Blocks::X_STONE => { self.rock(l, 0xa4a098, 0x5e5a5c, 21, 4); }
            Blocks::X_SAND => { self.soft(l, 0xefd49a, 0xd8b478, 31); }
            Blocks::X_SNOW => { self.soft(l, 0xf0f5fd, 0xd0e0f4, 41); }
            Blocks::X_REDROCK => { self.rock(l, 0xd47e52, 0x8a4434, 51, 4); }
            Blocks::X_CLAY => { self.soft(l, 0xb8a496, 0x947e72, 61); }
            Blocks::X_SLATE => { self.rock(l, 0x666b80, 0x363a4c, 71, 5); }
            Blocks::X_MOSS => { self.soft(l, 0x6a9450, 0x4a7238, 81); }
            Blocks::X_ICE => { self.rock(l, 0xb8e2f2, 0x7cc0e0, 91, 3); }
            Blocks::X_SKYSTONE => { self.rock(l, 0xe0d8ba, 0xa8a084, 101, 4); }
            Blocks::X_BEDROCK => { self.rock(l, 0x3a3844, 0x18161e, 111, 5); }
            Blocks::X_CRYSTAL => {
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let w: Arr<f32> = Paint::worley(u * 5., v * 5., 0., 5, 5, false);
                    let f: f32 = 0.62 + 0.38 * Paint::h((w[0] * 9.) as i32, 1, 2, 3) - w[0] * 0.2;
                    o.set(0, o.put(1, o.put(2, f + Textures::ss(0.09, 0.02, w[1] - w[0]) * 0.4)));
                    o.set(3, w[0]);
                }));
            }
            Blocks::X_ORE => { self.rock(l, 0x9a968e, 0x504c50, 121, 4); }
            Blocks::X_LEAFCUBE => { self.soft(l, 0x5ea23a, 0x3c7a28, 131); }
            Blocks::X_TURF_TOP => {
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let a: f32 = Textures::n(u, v, 5, 141);
                    let b: f32 = Textures::n(u, v, 28, 143);
                    o.set(0, o.put(1, o.put(2, 0.46 + 0.10 * a + 0.10 * (b - 0.5))));
                    o.set(3, b);
                }));
            }
            Blocks::X_TURF_SIDE | Blocks::X_SNOW_SIDE | Blocks::X_MOSS_SIDE => {
                let soil: i32 = if l == Blocks::X_MOSS_SIDE { 0x9a968e } else { 0x946a46 };
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let a: f32 = Textures::n(u, v, 4, 151);
                    let b: f32 = Textures::n(u, v, 22, 153);
                    let e: f32 = 0.24 + 0.10 * (Textures::n_5(u, 0.3, 9, 1, 155) - 0.5) * 2. + 0.05 * ((u * 6.2832 * 7. + a * 3.) as f64).sin() as f32;
                    let t: f32 = Textures::ss(e + 0.012, e - 0.012, v);
                    Textures::col(o, soil, 0.84 + 0.24 * a + 0.12 * (b - 0.5));
                    Textures::mix(o, 0x4a3428, Textures::ss(0.09, 0., v - e) * 0.4 * (1. - t));
                    if l == Blocks::X_TURF_SIDE {
                        let k: f32 = 0.46 + 0.1 * a + 0.1 * (b - 0.5);
                        for i in 0..3 { o.add(i, (k - o[i]) * t); }
                        o.set(3, t);
                    } else {
                        Textures::mix(o, if l == Blocks::X_SNOW_SIDE { 0xf0f5fd } else { 0x6a9450 }, t);
                        o.set(3, t * 0.7 + b * 0.2);
                    }
                }));
            }
            Blocks::X_BARK_OAK => { self.bark(l, 0x85603f, 0x46301f, 201, 1., false); }
            Blocks::X_BARK_BIRCH => { self.bark(l, 0xece4d2, 0x3e3a38, 211, 0., true); }
            Blocks::X_BARK_PINE => { self.bark(l, 0x74503a, 0x3a261c, 221, 1., false); }
            Blocks::X_BARK_CHERRY => { self.bark(l, 0x68464e, 0x38222a, 231, 0.8, false); }
            Blocks::X_BARK_ANCIENT => { self.bark(l, 0x86726a, 0x40333a, 241, 1., false); }
            Blocks::X_BARK_PALM => {
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let a: f32 = Textures::n_5(u, v, 10, 6, 251);
                    let r: f32 = (v * 5. + (a - 0.5) * 0.4) % 1.;
                    Textures::col(o, 0xb48f62, 0.72 + 0.36 * r + 0.14 * a);
                    Textures::mix(o, 0x6a4c30, Textures::ss(0.14, 0., r) * 0.6);
                    o.set(3, r);
                }));
            }
            Blocks::X_LOGTOP => {
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let dx: f32 = u - 0.5;
                    let dy: f32 = v - 0.5;
                    let a: f32 = Textures::n(u, v, 3, 261);
                    let d: f32 = ((dx * dx + dy * dy) as f64).sqrt() as f32 + (a - 0.5) * 0.05;
                    let r: f32 = ((d * 103. + a * 7.) as f64 + 1.3 * ((d * 23.) as f64).sin()).sin() as f32 * 0.5 + 0.5;
                    Textures::col(o, 0xdcb274, 0.86 + 0.2 * r);
                    Textures::mix(o, 0x7a5638, Textures::ss(0.43, 0.47, max(dx.abs(), dy.abs())) * 0.95);
                    Textures::mix(o, 0x9a6c40, Textures::ss(0.012, 0., (dy - dx * 0.7).abs()) * Textures::ss(0.3, 0.05, d) * 0.6);
                    o.set(3, r * 0.3 + 0.4);
                }));
            }
            Blocks::X_CACTUS => {
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let r: f32 = ((u * 3.14159 * 6.) as f64).sin().abs() as f32;
                    let a: f32 = Textures::n(u, v, 4, 271);
                    Textures::col(o, 0x62a850, 0.62 + 0.42 * r + 0.1 * a);
                    let cy: f32 = v * 6. % 1. - 0.5;
                    let cx: f32 = u * 6. % 1. - 0.5;
                    Textures::mix(o, 0xfff6d8, Textures::ss(0.12, 0.05, hypot(cx as f64, cy as f64) as f32) * 0.8);
                    o.set(3, r);
                }));
            }
            Blocks::X_P_OAK => { self.planks_5(l, 0xcc9a5c, 0x5e3e24, 301, false); }
            Blocks::X_P_BIRCH => { self.planks_5(l, 0xf0daa8, 0xa08458, 311, false); }
            Blocks::X_P_PINE => { self.planks_5(l, 0xa6764a, 0x4a2e1e, 321, false); }
            Blocks::X_P_PALM => { self.planks_5(l, 0xe2b272, 0x84592e, 331, false); }
            Blocks::X_P_CHERRY => { self.planks_5(l, 0xe69a90, 0x84464a, 341, false); }
            Blocks::X_BR_STONE => { self.bricks(l, 0xb2aea6, 0xc4beb0, 0x6c6864, 4, 2, 0.035, 401, 0); }
            Blocks::X_BR_CLAY => { self.bricks(l, 0xc86a50, 0xe08a64, 0xd8c8b0, 6, 3, 0.05, 411, 0); }
            Blocks::X_BR_SAND => { self.bricks(l, 0xeccc94, 0xf6deb0, 0xb89a68, 4, 2, 0.035, 421, 0); }
            Blocks::X_BR_MOSSY => { self.bricks(l, 0xaaa89c, 0xb8b4a4, 0x5e5e50, 4, 2, 0.035, 431, 0x6a9448); }
            Blocks::X_BR_SLATE => { self.bricks(l, 0x676d86, 0x7a819a, 0x343848, 4, 2, 0.035, 441, 0); }
            Blocks::X_COBBLE => {
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let a: f32 = Textures::n(u, v, 5, 451);
                    let w: Arr<f32> = Paint::worley((u + a * 0.04) * 5., (v + a * 0.03) * 5., 0., 5, 453, false);
                    let m: f32 = Textures::ss(0.04, 0.16, w[1] - w[0]);
                    Textures::col(o, 0xa6a29a, 0.72 + 0.38 * a + 0.18 * (0.5 - w[0]));
                    let q: Arr<f32> = o.copy();
                    Textures::col(o, 0x56524e, 1.);
                    for k in 0..3 { o.add(k, (q[k] - o[k]) * m); }
                    o.set(3, m * (0.9 - w[0] * 0.5));
                }));
            }
            Blocks::X_MARBLE => {
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let a: f32 = Textures::n(u, v, 3, 461);
                    let b: f32 = Textures::n(u + a * 0.3, v + a * 0.2, 5, 463);
                    Textures::col(o, 0xf6f2e8, 0.93 + 0.08 * a);
                    Textures::mix(o, 0xb8b0b8, Textures::ss(0.035, 0., (b - 0.5).abs()) * 0.55);
                    Textures::mix(o, 0xe8c878, Textures::ss(0.012, 0., (b - 0.56).abs()) * 0.5);
                    let e: f32 = min(min(u, 1. - u), min(v, 1. - v));
                    Textures::mix(o, 0x9a948c, Textures::ss(0.02, 0.005, e) * 0.6);
                    o.set(3, 0.6);
                }));
            }
            Blocks::X_RUNE => {
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let a: f32 = Textures::n(u, v, 4, 471);
                    let dx: f32 = u - 0.5;
                    let dy: f32 = v - 0.5;
                    let d: f32 = hypot(dx as f64, dy as f64) as f32;
                    let t: f32 = (dy as f64).atan2(dx as f64) as f32;
                    Textures::col(o, 0x586a84, 0.8 + 0.34 * a);
                    let s: f32 = Textures::ss(0.016, 0.004, (d - 0.34).abs());
                    let sp: f32 = Textures::ss(0.018, 0.005, (d - (0.05 + (t / 6.2832 + 1.) % 1. * 0.22)).abs());
                    let rays: f32 = if d > 0.36 && d < 0.45 { Textures::ss(0.10, 0.03, ((t / 6.2832 * 8. + 8.) % 1. - 0.5).abs()) } else { 0. };
                    let k: f32 = max(s, max(sp, rays));
                    Textures::mix(o, 0x7affff, k);
                    let e: f32 = min(min(u, 1. - u), min(v, 1. - v));
                    Textures::mix(o, 0x2c3648, Textures::ss(0.03, 0.01, e) * 0.7);
                    o.set(3, 0.6 - k * 0.3);
                }));
            }
            Blocks::X_PLASTER => {
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let a: f32 = Textures::n(u, v, 3, 481);
                    let b: f32 = Textures::n_5(u, v, 14, 5, 483);
                    Textures::col(o, 0xf6e8cc, 0.90 + 0.12 * a + 0.08 * (b - 0.5));
                    Textures::mix(o, 0xd8bc90, Textures::ss(0.66, 0.78, a) * 0.3);
                    o.set(3, 0.3 + b * 0.5);
                }));
            }
            Blocks::X_TIMBER => {
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let a: f32 = Textures::n(u, v, 3, 491);
                    let b: f32 = Textures::n_5(u, v, 14, 5, 483);
                    let e: f32 = min(min(u, 1. - u), min(v, 1. - v));
                    let dg: f32 = (u - v).abs() * 0.7;
                    Textures::col(o, 0xf6e8cc, 0.90 + 0.12 * a + 0.08 * (b - 0.5));
                    let w: f32 = max(Textures::ss(0.115, 0.10, e), Textures::ss(0.062, 0.050, dg));
                    let g: f32 = Textures::n_5(u, v, 24, 4, 495);
                    if w > 0. {
                        let q: Arr<f32> = o.copy();
                        Textures::col(o, 0x8a5e3a, 0.78 + 0.4 * g);
                        for k in 0..3 { o.set(k, q[k] + (o[k] - q[k]) * w); }
                    }
                    Textures::mix(o, 0x6a4428, Textures::ss(0.02, 0., min((e - 0.115).abs(), if e < 0.1 { 1. } else { (dg - 0.06).abs() })) * 0.5);
                    o.set(3, 0.2 + w * 0.6);
                }));
            }
            Blocks::X_ROOF => {
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let vv: f32 = v * 4.;
                    let row: i32 = vv as i32;
                    let fy: f32 = vv - row as f32;
                    let uu: f32 = u * 5. + (row & 1) as f32 * 0.5;
                    let c: i32 = floor_mod(uu as i32, 5);
                    let fx: f32 = uu - uu as i32 as f32 - 0.5;
                    let a: f32 = Textures::n(u, v, 8, 501);
                    let low: f32 = 1. - Textures::ss(0.10, 0.02, 1. - fy - fx * fx * 1.1);
                    let t: f32 = Paint::h(c, row, 7, 4);
                    let mut k: f32 = 0.50 + 0.14 * t + 0.10 * a + 0.16 * fy;
                    k *= if low < 0.5 { 0.55 } else { 1. };
                    k *= 1. - 0.35 * Textures::ss(0.44, 0.5, fx.abs());
                    o.set(0, o.put(1, o.put(2, min(1., k * 1.12))));
                    o.set(3, fy * 0.8 * low);
                }));
            }
            Blocks::X_THATCH => {
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let a: f32 = Textures::n_5(u, v, 60, 4, 511);
                    let b: f32 = Textures::n_5(u, v, 24, 3, 513);
                    let r: f32 = v * 3. % 1.;
                    Textures::col(o, 0xe2be66, 0.62 + 0.3 * a + 0.2 * b + 0.12 * r);
                    Textures::mix(o, 0x7a5a28, Textures::ss(0.12, 0., r) * 0.5);
                    o.set(3, a * 0.6 + r * 0.3);
                }));
            }
            Blocks::X_WOOL => {
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let a: f32 = Textures::n(u, v, 5, 521);
                    let w: f32 = ((u as f64 * 6.2832 * 16.).sin() * (v as f64 * 6.2832 * 16.).sin()) as f32;
                    o.set(0, o.put(1, o.put(2, 0.70 + 0.10 * a + 0.055 * w)));
                    o.set(3, 0.5 + 0.4 * w);
                }));
            }
            Blocks::X_BENCH_TOP => {
                self.planks(l, 0xd8a868, 0x6a4628, 531);
                self.over(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let e: f32 = min(min(u, 1. - u), min(v, 1. - v));
                    Textures::mix(o, 0x7a4e2c, Textures::ss(0.075, 0.06, e) * 0.9);
                    let gx: f32 = (u - 0.5).abs();
                    let gy: f32 = (v - 0.5).abs();
                    Textures::mix(o, 0x5a3820, max(Textures::ss(0.012, 0.004, gx), Textures::ss(0.012, 0.004, gy)) * Textures::ss(0.42, 0.40, max(gx, gy)));
                }));
            }
            Blocks::X_BENCH_SIDE => {
                self.planks(l, 0xb8824e, 0x55361f, 541);
                self.over(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    Textures::mix(o, 0x7a4e2c, Textures::ss(0.17, 0.15, v));
                    let x: f32 = (u - 0.5).abs();
                    let h: f32 = (v - 0.55).abs();
                    if x < 0.22 && h < 0.05 { Textures::mix(o, 0xd0d4dc, 1.); }
                    if (u - 0.70).abs() < 0.05 && h < 0.13 { Textures::mix(o, 0x9aa0ac, 1.); }
                    Textures::mix(o, 0x5a3820, Textures::ss(0.05, 0.04, min(u, 1. - u)));
                }));
            }
            Blocks::X_FURN_SIDE => { self.bricks(l, 0x9c968e, 0xaaa49a, 0x565250, 3, 2, 0.04, 551, 0); }
            Blocks::X_FURN_FRONT => {
                self.bricks(l, 0x9c968e, 0xaaa49a, 0x565250, 3, 2, 0.04, 551, 0);
                self.over(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let x: f32 = (u - 0.5).abs();
                    let y: f32 = v - 0.62;
                    let d: f32 = if y < 0. { hypot(x as f64, y as f64) as f32 } else { x };
                    let in_: f32 = Textures::ss(0.27, 0.25, d) * (if v < 0.9 { 1 } else { 0 }) as f32;
                    Textures::mix(o, 0x2a2024, in_);
                    Textures::mix(o, 0xff9a30, in_ * Textures::ss(0.62, 0.9, v + Textures::n_5(u, v, 9, 4, 561) * 0.14));
                    Textures::mix(o, 0xffe070, in_ * Textures::ss(0.80, 0.95, v + Textures::n_5(u, v, 9, 4, 563) * 0.12));
                    Textures::mix(o, 0xcac4b8, Textures::ss(0.025, 0.012, (d - 0.29).abs()) * (if v < 0.92 { 0.9 } else { 0. }));
                }));
            }
            Blocks::X_CHEST_SIDE | Blocks::X_CHEST_TOP => {
                self.planks(l, 0xc4863e, 0x5e3a1c, 571);
                self.over(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let e: f32 = min(min(u, 1. - u), min(v, 1. - v));
                    Textures::mix(o, 0x8a5a2a, Textures::ss(0.10, 0.085, e));
                    let gd: f32 = max(Textures::ss(0.05, 0.04, ((u - 0.5).abs() - 0.30).abs()), if l == Blocks::X_CHEST_SIDE { Textures::ss(0.025, 0.015,
                        (v - 0.34).abs()) } else { 0. });
                    Textures::mix(o, 0xf0c050, gd);
                    if l == Blocks::X_CHEST_SIDE {
                        let d: f32 = hypot((u - 0.5) as f64, ((v - 0.40) * 0.9) as f64) as f32;
                        Textures::mix(o, 0xffd870, Textures::ss(0.10, 0.09, d));
                        Textures::mix(o, 0x3a2a1a, Textures::ss(0.03, 0.02, d));
                    }
                }));
            }
            Blocks::X_BED_TOP => {
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let a: f32 = Textures::n(u, v, 4, 581);
                    let w: f32 = (((u + v) * 6.2832 * 3.) as f64).sin() as f32;
                    Textures::col(o, 0xd05a50, 0.84 + 0.2 * a);
                    Textures::mix(o, 0xf2c46a, Textures::ss(0.7, 0.85, w) * (if v > 0.42 { 0.8 } else { 0. }));
                    if v < 0.38 {
                        Textures::col(o, 0xfaf4e6, 0.9 + 0.1 * a);
                        Textures::mix(o, 0xc8bca8, Textures::ss(0.02, 0., (v - 0.37).abs()));
                    }
                    let e: f32 = min(u, 1. - u);
                    Textures::mix(o, 0x8a5a34, Textures::ss(0.05, 0.035, min(e, min(v, 1. - v))));
                }));
            }
            Blocks::X_BED_SIDE => {
                self.planks(l, 0xb8824e, 0x55361f, 591);
                self.over(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    if v < 0.72 {
                        Textures::col(o, 0xd05a50, 0.86 + 0.16 * Textures::n(u, v, 4, 581));
                        Textures::mix(o, 0xf2c46a, Textures::ss(0.03, 0.02, (v - 0.62).abs()));
                    }
                }));
            }
            Blocks::X_PATH => {
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let a: f32 = Textures::n(u, v, 3, 811);
                    let b: f32 = Textures::n(u, v, 18, 813);
                    let c: f32 = Textures::n(u, v, 44, 815);
                    Textures::col(o, 0xc4a67c, 0.84 + 0.22 * a + 0.12 * (c - 0.5));
                    Textures::mix(o, 0x8c6c4a, Textures::ss(0.58, 0.72, b) * 0.4);
                    let w: Arr<f32> = Paint::worley(u * 7., v * 7., 0., 7, 817, false);
                    let r: f32 = Paint::h((w[0] * 9.) as i32, 2, 817, 3);
                    let st: f32 = Textures::ss(0.30, 0.24, w[0]) * (if Textures::n(u, v, 5, 819) > 0.52 { 1 } else { 0 }) as f32;
                    Textures::mix(o, if r > 0.5 { 0xa8a096 } else { 0x8e867c }, st * 0.9);
                    o.set(3, 0.3 + c * 0.15 + st * 0.5);
                }));
            }
            Blocks::X_TILTH => {
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let w: f32 = Textures::n(u, v, 4, 831) - 0.5;
                    let f: f32 = (v + w * 0.03) * 4. % 1.;
                    let up: f32 = 0.5 - 0.5 * (f as f64 * 6.2832).cos() as f32;
                    let c: f32 = Textures::n(u, v, 26, 833);
                    let d: f32 = Textures::n(u, v, 9, 835);
                    Textures::col(o, 0x7c5638, 0.62 + 0.46 * up + 0.22 * (c - 0.5));
                    Textures::mix(o, 0x3a2618, (1. - up) * (1. - up) * 0.55);
                    Textures::mix(o, 0xa4794e, Textures::ss(0.62, 0.74, d) * up * 0.5);
                    o.set(3, 0.08 + 0.7 * up + c * 0.2);
                }));
            }
            Blocks::X_CAP => {
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let a: f32 = Textures::n(u, v, 3, 851);
                    let b: f32 = Textures::n(u, v, 22, 853);
                    Textures::col(o, 0xc04468, 0.82 + 0.28 * a + 0.10 * (b - 0.5));
                    let w: Arr<f32> = Paint::worley(u * 3., v * 3., 0., 3, 857, false);
                    let s: f32 = Textures::ss(0.27, 0.22, w[0] + (b - 0.5) * 0.05);
                    let e: f32 = Textures::ss(0.34, 0.27, w[0]);
                    Textures::mix(o, 0x7c2446, e * (1. - s) * 0.5);
                    Textures::mix(o, 0xffe6dc, s * 0.92);
                    o.set(3, 0.35 + b * 0.15 + s * 0.45);
                }));
            }
            Blocks::X_STEM => {
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let w: f32 = Textures::n_5(u, v, 3, 2, 871) - 0.5;
                    let a: f32 = Textures::n_5(u + w * 0.06, v, 26, 2, 873);
                    let b: f32 = Textures::n_5(u, v, 40, 6, 875);
                    let g: f32 = Textures::n(u, v, 3, 877);
                    Textures::col(o, 0xeadcc4, 0.84 + 0.18 * g + 0.12 * (b - 0.5));
                    Textures::mix(o, 0xa88c78, Textures::ss(0.56, 0.72, a) * 0.55);
                    o.set(3, 0.55 - Textures::ss(0.52, 0.72, a) * 0.4 + b * 0.15);
                }));
            }
            Blocks::X_DEEPORE => { self.rock(l, 0x645e74, 0x24202e, 891, 4); }
            Blocks::X_COMB => {
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let c: Arr<f32> = Grounds::hex(u, v, 4);
                    let a: f32 = Textures::n(u, v, 5, 701);
                    let rim: f32 = Textures::ss(0.10, 0.02, c[0]);
                    let t: f32 = Paint::h(c[1] as i32, 3, 7, 1);
                    let full: f32 = (if t > 0.42 { 1 } else { 0 }) as f32;
                    Textures::col(o, if full > 0. { 0xf2b244 } else { 0x9a5c1e }, 0.74 + 0.30 * a + 0.20 * t);
                    Textures::mix(o, 0xffe9a0, full * Textures::ss(0.34, 0.10, hypot((c[2] + 0.12) as f64, (c[3] + 0.14) as f64) as f32) * 0.55);
                    Textures::mix(o, 0xf6d07a, rim * 0.85);
                    o.set(3, 0.25 + 0.6 * rim + 0.25 * full);
                }));
            }
            Blocks::X_COINS => {
                Grounds::coins(&{
                    let this = me(self);
                    fun!(move |r: &Arr<f32>, g: &Arr<f32>, b: &Arr<f32>, h: &Arr<f32>| {
                        let d: Arr<i8> = Arr::<i8>::new(Textures::N * Textures::N * 4);
                        for i in 0..Textures::N * Textures::N {
                            d.set(i * 4, (Textures::c01(r[i] * 0.94) * 255.) as i32 as i8);
                            d.set(i * 4 + 1, (Textures::c01(g[i] * 0.75) * 255.) as i32 as i8);
                            d.set(i * 4 + 2, (Textures::c01(b[i] * 0.28) * 255.) as i32 as i8);
                            d.set(i * 4 + 3, (Textures::c01(h[i]) * 255.) as i32 as i8);
                        }
                        this.px.set(l, d.clone());
                    })
                });
            }
            Blocks::X_LAMP => {
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let x: f32 = (u - 0.5).abs();
                    let y: f32 = (v - 0.5).abs();
                    let a: f32 = Textures::n(u, v, 6, 601);
                    let rim: f32 = max(x, y);
                    let copper: f32 = max(rim - 0.406, 0.019 - (x + y - 0.34).abs());
                    let lead: f32 = Textures::ss(-0.004, 0.003, copper);
                    let sheen: f32 = Textures::ss(0.018, 0.002, copper);
                    Textures::col(o, 0x67ddd6, 0.67 + 0.36 * a);
                    Textures::mix(o, 0xe4ffff, Textures::ss(0.44, 0.025, x + y) * 0.93);
                    Textures::mix(o, 0x392924, lead);
                    Textures::mix(o, 0xb98444, lead * (0.3 + 0.64 * sheen));
                    let stud: f32 = Textures::ss(0.033, 0.023, hypot(x as f64 - 0.445, y as f64 - 0.445) as f32);
                    Textures::mix(o, 0xe5c084, stud);
                    o.set(3, 0.32 + 0.12 * a + lead * (0.29 + 0.10 * sheen) + 0.16 * stud);
                }));
            }
            Blocks::X_SHELF => {
                self.planks(l, 0x9a6a40, 0x4a2e1c, 611);
                self.over(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let e: f32 = min(u, 1. - u);
                    let vv: f32 = v * 2.;
                    let fy: f32 = vv % 1.;
                    let row: i32 = vv as i32;
                    if e > 0.07 && fy > 0.12 && fy < 0.9 {
                        Textures::col(o, 0x3a2418, 1.);
                        let b: i32 = ((u - 0.07) / 0.86 * 9.) as i32;
                        let t: f32 = Paint::h(b, row, 3, 6);
                        let top: f32 = 0.16 + t * 0.28;
                        let fx: f32 = (u - 0.07) / 0.86 * 9. % 1.;
                        let pal: Arr<i32> = arr![0x914335, 0x38576b, 0x3c6251, 0xbf843b, 0x633b58, 0xbea17b];
                        if fy > top {
                            Textures::col(o, pal[(Paint::h(b, row, 9, 6) * 5.99) as i32], 0.75 + 0.4 * (1. - (fx - 0.4).abs()));
                            Textures::mix(o, 0xffd694, Textures::ss(0.022, 0.008, min((fy - top - 0.08).abs(), (fy - 0.83).abs())) * 0.83);
                            Textures::mix(o, 0xe0bd7a, Textures::ss(0.20, 0.09, (fx - 0.5).abs() + (fy - 0.61).abs() * 1.7) * 0.75);
                            Textures::mix(o, 0, Textures::ss(0.08, 0.02, min(fx, 1. - fx)) * 0.6);
                        }
                    }
                }));
            }
            Blocks::X_METAL => {
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                    let a: f32 = Textures::n(u, v, 3, 621);
                    let b: f32 = Textures::n_5(u, v, 3, 40, 623);
                    let e: f32 = min(min(u, 1. - u), min(v, 1. - v));
                    o.set(0, o.put(1, o.put(2, 0.70 + 0.10 * a + 0.10 * (b - 0.5))));
                    Textures::mix(o, 0xffffff, Textures::ss(0.03, 0., (u + v - 0.8 - a * 0.1).abs()) * 0.35);
                    Textures::mix(o, 0x303038, Textures::ss(0.035, 0.02, (e - 0.08).abs()) * 0.4);
                    o.set(3, 0.6);
                }));
            }
            Blocks::X_GLASS => {
                self.sprite(l, &fun!(move |g: &Canvas, r: &Random| {
                    g.set_ink(&Textures::rgb(0x9a7a52, 1.));
                    let t: f64 = 0.075;
                    g.fill(&Contour::rect(0., 0., 1., t));
                    g.fill(&Contour::rect(0., 1. - t, 1., t));
                    g.fill(&Contour::rect(0., 0., t, 1.));
                    g.fill(&Contour::rect(1. - t, 0., t, 1.));
                    g.set_ink(&Textures::rgb(0x8a6a44, 1.));
                    g.fill(&Contour::rect(0.48, 0., 0.04, 1.));
                    g.fill(&Contour::rect(0., 0.48, 1., 0.04));
                    g.set_ink(&Textures::rgb(0xe8fbff, 1.));
                    for q in arr![arr![0.16, 0.34, 0.30, 0.20], arr![0.62, 0.84, 0.82, 0.64]].iter() {
                        g.set_pen(&Pen::new(0.03, 2, 0));
                        g.draw(&Contour::line(q[0], q[1], q[2], q[3]));
                    }
                }));
            }
            // whole blocks of foliage: the pieces run on over the border, so blocks join without a seam
            Blocks::X_LEAFB => {
                self.sprite(l, &fun!(move |g: &Canvas, r: &Random| {
                    for i in 0..190 {
                        let x: f64 = r.next_double();
                        let y: f64 = r.next_double();
                        let a: f64 = r.next_double() * 6.283;
                        let s: f64 = 0.19 + r.next_double() * 0.08;
                        let m: f64 = if i < 60 { 0.25 + r.next_double() * 0.06 } else { 0.33 + 0.27 * (i - 60) as f64 / 130. + r.next_double() * 0.09 };
                        Textures::wrap(x, y, &{
                            let g = g.clone();
                            fun!(move |X: f64, Y: f64| { Textures::leaf(&g, X, Y, s, 0.062, a, m); })
                        });
                    }
                }));
            }
            Blocks::X_NEEDLEB => {
                self.sprite(l, &fun!(move |g: &Canvas, r: &Random| {
                    for i in 0..560 {
                        let x: f64 = r.next_double();
                        let y: f64 = r.next_double();
                        let b: f64 = 1.57 + (r.next_double() - 0.5) * 2.4;
                        let s: f64 = 0.15 + r.next_double() * 0.06;
                        let m: f64 = if i < 200 { 0.24 + r.next_double() * 0.05 } else { 0.33 + 0.28 * (i - 200) as f64 / 360. + r.next_double() * 0.06 };
                        Textures::wrap(x, y, &{
                            let g = g.clone();
                            fun!(move |X: f64, Y: f64| {
                                Textures::line(&g, &Textures::g(m), 0.021, X, Y, X + b.cos() * s * 0.5, Y + b.sin() * s * 0.5, X + b.cos() * s, Y + b.sin() * s
                                    + 0.02);
                            })
                        });
                    }
                }));
            }
            Blocks::X_BLOSSOMB => {
                self.sprite(l, &fun!(move |g: &Canvas, r: &Random| {
                    for i in 0..70 {
                        let x: f64 = r.next_double();
                        let y: f64 = r.next_double();
                        let a: f64 = r.next_double() * 6.283;
                        let m: f64 = 0.27 + r.next_double() * 0.06;
                        Textures::wrap(x, y, &{
                            let g = g.clone();
                            fun!(move |X: f64, Y: f64| { Textures::leaf(&g, X, Y, 0.22, 0.062, a, m); })
                        });
                    }
                    for i in 0..120 {
                        let x: f64 = r.next_double();
                        let y: f64 = r.next_double();
                        let a: f64 = r.next_double() * 6.283;
                        let m: f64 = 0.46 + 0.14 * i as f64 / 120. + r.next_double() * 0.05;
                        Textures::wrap(x, y, &{
                            let g = g.clone();
                            fun!(move |X: f64, Y: f64| {
                                for k in 0..5 {
                                    let b: f64 = a + k as f64 * 1.2566;
                                    g.set_ink(&Textures::g(m));
                                    g.fill(&Contour::ellipse(X + b.cos() * 0.038 - 0.034, Y + b.sin() * 0.038 - 0.034, 0.068, 0.068));
                                }
                                g.set_ink(&Textures::g(m * 0.72));
                                g.fill(&Contour::ellipse(X - 0.017, Y - 0.017, 0.034, 0.034));
                            })
                        });
                    }
                }));
            }
            Blocks::X_LEAF => {
                self.sprite(l, &fun!(move |g: &Canvas, r: &Random| {
                    for i in 0..46 {
                        let a: f64 = r.next_double() * 6.283;
                        let d: f64 = r.next_double().sqrt() * 0.36;
                        let x: f64 = 0.5 + a.cos() * d;
                        let y: f64 = 0.5 + a.sin() * d;
                        Textures::leaf(g, x, y, 0.20 + r.next_double() * 0.07, 0.062, a + (r.next_double() - 0.5) * 1.6, 0.42 + 0.22 * i as f64 / 46.
                            + r.next_double() * 0.08);
                    }
                }));
            }
            Blocks::X_NEEDLE => {
                self.sprite(l, &fun!(move |g: &Canvas, r: &Random| {
                    for i in 0..150 {
                        let a: f64 = r.next_double() * 6.283;
                        let d: f64 = r.next_double() * 0.34;
                        let x: f64 = 0.5 + a.cos() * d;
                        let y: f64 = 0.5 + a.sin() * d;
                        let b: f64 = a + (r.next_double() - 0.5) * 1.2;
                        Textures::line(g, &Textures::g(0.40 + 0.26 * i as f64 / 150. + r.next_double() * 0.06), 0.020, x, y, x + b.cos() * 0.08, y
                            + b.sin() * 0.08, x + b.cos() * 0.17, y + b.sin() * 0.17 + 0.02);
                    }
                }));
            }
            Blocks::X_BLOSSOM => {
                self.sprite(l, &fun!(move |g: &Canvas, r: &Random| {
                    for i in 0..34 {
                        let a: f64 = r.next_double() * 6.283;
                        let d: f64 = r.next_double().sqrt() * 0.38;
                        let x: f64 = 0.5 + a.cos() * d;
                        let y: f64 = 0.5 + a.sin() * d;
                        let s: f64 = 0.075 + r.next_double() * 0.03;
                        let t: f64 = 0.46 + 0.16 * i as f64 / 34.;
                        for k in 0..5 {
                            let b: f64 = k as f64 * 1.2566 + a;
                            g.set_ink(&Textures::g(t + (k % 2) as f64 * 0.03));
                            g.fill(&Contour::ellipse(x + b.cos() * s * 0.6 - s * 0.55, y + b.sin() * s * 0.6 - s * 0.55, s * 1.1, s * 1.1));
                        }
                        g.set_ink(&Ink::rgb(150, 90, 60));
                        g.fill(&Contour::ellipse(x - s * 0.22, y - s * 0.22, s * 0.44, s * 0.44));
                    }
                }));
            }
            Blocks::X_TALLGRASS => {
                self.sprite(l, &fun!(move |g: &Canvas, r: &Random| {
                    for i in 0..26 {
                        let x: f64 = 0.15 + r.next_double() * 0.7;
                        let h: f64 = 0.45 + r.next_double() * 0.5;
                        let b: f64 = (x - 0.5) * 0.7 + (r.next_double() - 0.5) * 0.4;
                        let p: Contour = Contour::new();
                        let w: f64 = 0.022;
                        p.move_to(x - w, 1.);
                        p.quad_to(x - w + b * 0.2, 1. - h * 0.6, x + b, 1. - h);
                        p.quad_to(x + w + b * 0.3, 1. - h * 0.55, x + w, 1.);
                        g.set_ink(&Ink::between(0., 1., &Textures::g(0.36), 0., (1. - h) as f32, &Textures::g(0.66 + r.next_double() * 0.08)));
                        g.fill(&p);
                    }
                }));
            }
            Blocks::X_HEATHER => { self.heather(l); }
            Blocks::X_FL_RED => { self.flower(l, 0xe84a48, 0xffd860, 6, 0.24, 0.075); }
            Blocks::X_FL_YELLOW => { self.flower(l, 0xffce3c, 0xd87a24, 9, 0.23, 0.05); }
            Blocks::X_FL_BLUE => { self.flower(l, 0x5a86f0, 0xf4ecff, 5, 0.24, 0.09); }
            Blocks::X_FL_WHITE => { self.flower(l, 0xf6f2ff, 0xffcc4a, 8, 0.23, 0.055); }
            Blocks::X_REED => {
                self.sprite(l, &fun!(move |g: &Canvas, r: &Random| {
                    for i in 0..9 {
                        let x: f64 = 0.15 + i as f64 * 0.085;
                        let b: f64 = (r.next_double() - 0.5) * 0.2;
                        let h: f64 = 0.7 + r.next_double() * 0.28;
                        Textures::line(g, &Textures::rgb(0x86a24a, 0.8 + r.next_double() * 0.4), 0.022, x, 1., x + b * 0.2, 0.6, x + b, 1. - h);
                        if i % 2 == 0 {
                            g.set_ink(&Textures::rgb(0x8a5a34, 1.));
                            g.set_pen(&Pen::new(0.045, 1, 1));
                            g.draw(&Contour::line(x + b, 1. - h + 0.02, x + b * 0.95, 1. - h + 0.16));
                        }
                    }
                }));
            }
            Blocks::X_FERN => {
                self.sprite(l, &fun!(move |g: &Canvas, r: &Random| {
                    for i in 0_i32..7 {
                        let a: f64 = -PI / 2. + (i - 3) as f64 * 0.40;
                        let L: f64 = 0.62 + r.next_double() * 0.2;
                        for k in 0_i32..14 {
                            let t: f64 = k as f64 / 14.;
                            let x: f64 = 0.5 + a.cos() * L * t;
                            let y: f64 = 1. + a.sin() * L * t + t * t * 0.16 * (i - 3).abs() as f64 * 0.5;
                            let s: f64 = 0.13 * (1. - t) + 0.02;
                            g.set_ink(&Textures::g(0.40 + 0.24 * t + (i & 1) as f64 * 0.05));
                            g.fill(&Textures::leaf_shape(x, y, s, 0.02, a - 1.));
                            g.fill(&Textures::leaf_shape(x, y, s, 0.02, a + 1.));
                        }
                    }
                }));
            }
            Blocks::X_DEADBUSH => {
                self.sprite(l, &fun!(move |g: &Canvas, r: &Random| {
                    for i in 0..9 {
                        let b: f64 = (i - 4) as f64 * 0.10 + (r.next_double() - 0.5) * 0.1;
                        let h: f64 = 0.45 + r.next_double() * 0.4;
                        let x1: f64 = 0.5 + b * 1.1;
                        let y1: f64 = 1. - h;
                        Textures::line(g, &Textures::rgb(0xa07848, 0.7 + r.next_double() * 0.5), 0.022, 0.5, 1., 0.5 + b * 0.3, 1. - h * 0.5, x1, y1);
                        for k in 0..3 {
                            let t: f64 = 0.4 + k as f64 * 0.2;
                            let x: f64 = 0.5 + b * t * 1.1;
                            let y: f64 = 1. - h * t;
                            Textures::line(g, &Textures::rgb(0x8a6238, 0.8 + r.next_double() * 0.4), 0.013, x, y, x + 0.04, y - 0.08, x
                                + (r.next_double() - 0.5) * 0.3, y - 0.16);
                        }
                    }
                }));
            }
            Blocks::X_FROND => {
                self.sprite(l, &fun!(move |g: &Canvas, r: &Random| {
                    Textures::line(g, &Textures::g(0.45), 0.03, 0.5, 1., 0.5, 0.5, 0.5, 0.02);
                    for k in 0..24 {
                        let y: f64 = 0.98 - k as f64 * 0.039;
                        let s: f64 = 0.46 * (min(1., k as f64 / 24. * 0.9 + 0.15) * 2.9).sin() + 0.04;
                        Textures::leaf(g, 0.5, y, s, 0.024, -0.55, 0.47 + (k % 3) as f64 * 0.06);
                        Textures::leaf(g, 0.5, y, s, 0.024, PI + 0.55, 0.45 + (k % 3) as f64 * 0.06);
                    }
                }));
            }
            Blocks::X_SAPLING => {
                self.sprite(l, &fun!(move |g: &Canvas, r: &Random| {
                    Textures::line(g, &Textures::rgb(0x7a5638, 1.), 0.04, 0.5, 1., 0.48, 0.7, 0.5, 0.35);
                    for i in 0..16 {
                        let a: f64 = r.next_double() * 6.283;
                        let d: f64 = r.next_double() * 0.16;
                        g.set_ink(&Textures::rgb(0x6cb444, 0.75 + r.next_double() * 0.4));
                        g.fill(&Textures::leaf_shape(0.5 + a.cos() * d, 0.34 + a.sin() * d, 0.17, 0.05, a));
                    }
                }));
            }
            Blocks::X_LILY => {
                self.sprite(l, &fun!(move |g: &Canvas, r: &Random| {
                    g.set_ink(&Textures::rgb(0x4f9a48, 1.));
                    g.fill(&Contour::arc(0.06, 0.06, 0.88, 0.88, 20., 325., 2));
                    g.set_ink(&Textures::rgb(0x6cb858, 1.));
                    g.fill(&Contour::arc(0.13, 0.13, 0.74, 0.74, 24., 317., 2));
                    for i in 0..7 {
                        let a: f64 = -0.6 - i as f64 * 0.75;
                        Textures::line(g, &Textures::rgb(0x4f9a48, 1.), 0.012, 0.5, 0.5, 0.5 + a.cos() * 0.2, 0.5 + a.sin() * 0.2, 0.5 + a.cos() * 0.36, 0.5
                            + a.sin() * 0.36);
                    }
                    for i in 0..8 {
                        g.set_ink(&Textures::rgb(0xffc8e0, if i % 2 == 0 { 0.92 } else { 1. }));
                        g.fill(&Textures::leaf_shape(0.66, 0.36, 0.17, 0.05, i as f64 * 0.785));
                    }
                    g.set_ink(&Textures::rgb(0xffd860, 1.));
                    g.fill(&Contour::ellipse(0.625, 0.325, 0.07, 0.07));
                }));
            }
            Blocks::X_DOOR_LO | Blocks::X_DOOR_HI => {
                self.planks(l, 0xb87c46, 0x55361f, 701);
                let d: Arr<i8> = self.px[l].clone();
                self.paint(l, &{
                    let d = d.clone();
                    fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                        let x: i32 = (v * Textures::N as f32) as i32;
                        let y: i32 = Textures::N - 1 - (u * Textures::N as f32) as i32;
                        let i: i32 = (x + y * Textures::N) * 4;
                        for k in 0..3 { o.set(k, (d[i + k] as i32 & 255) as f32 / 255.); }
                        let e: f32 = min(u, 1. - u);
                        Textures::mix(o, 0x7a4c2a, Textures::ss(0.10, 0.085, e));
                        let hi: bool = l == Blocks::X_DOOR_HI;
                        let b: f32 = if hi { v } else { 1. - v };
                        Textures::mix(o, 0x7a4c2a, Textures::ss(0.10, 0.085, b));
                        Textures::mix(o, 0x4a4650, Textures::ss(0.035, 0.025, (v - 0.5).abs()) * (if u < 0.7 { 1 } else { 0 }) as f32);
                        if hi {
                            let q: f32 = hypot((u - 0.5) as f64, (v - 0.38) as f64) as f32;
                            Textures::mix(o, 0xffe6a0, Textures::ss(0.15, 0.14, q));
                            Textures::mix(o, 0x4a3220, max(Textures::ss(0.025, 0.015, (q - 0.155).abs()), if q < 0.15 { Textures::ss(0.014, 0.006,
                                min((u - 0.5).abs(), (v - 0.38).abs())) } else { 0. }));
                        } else {
                            let q: f32 = hypot((u - 0.84) as f64, (v - 0.14) as f64) as f32;
                            Textures::mix(o, 0xf0c050, Textures::ss(0.06, 0.05, q));
                        }
                        o.set(3, 1.);
                    })
                });
            }
            Blocks::X_LADDER => {
                self.sprite(l, &fun!(move |g: &Canvas, r: &Random| {
                    for x in arr![0.14, 0.74].iter() {
                        g.set_ink(&Textures::rgb(0x9a6a3e, 1.));
                        g.fill(&Contour::rect(x, 0., 0.12, 1.));
                        g.set_ink(&Textures::rgb(0xb8854e, 1.));
                        g.fill(&Contour::rect(x + 0.02, 0., 0.04, 1.));
                    }
                    for i in 0..4 {
                        let y: f64 = 0.08 + i as f64 * 0.25;
                        g.set_ink(&Textures::rgb(0x7a5230, 1.));
                        g.fill(&Contour::round(0.06, y + 0.03, 0.88, 0.10, 0.04, 0.04));
                        g.set_ink(&Textures::rgb(0xc4905a, 1.));
                        g.fill(&Contour::round(0.06, y, 0.88, 0.09, 0.04, 0.04));
                    }
                }));
            }
            Blocks::X_MOONBLOOM => {
                self.posy(l, 0x3a7a78, 0x4a9a90, &fun!(move |g: &Canvas, x: f64, y: f64, s: f64, turn: f64, r: &Random| {
                    for i in 0..7 {
                        let a: f64 = -PI / 2. + (i - 3) as f64 * 0.42 + (turn - 3.14) * 0.12;
                        g.set_ink(&Textures::rgb(if i % 2 == 0 { 0x9ab4ff } else { 0xc4d4ff }, 1.));
                        g.fill(&Textures::leaf_shape(x, y, 0.30 * s, 0.07 * s, a));
                    }
                    let q: f64 = 0.055 * s;
                    g.set_ink(&Textures::rgb(0xf0ffff, 1.));
                    g.fill(&Contour::ellipse(x - q, y - q * 1.6, q * 2., q * 2.));
                }));
            }
            _ => {
                self.paint(l, &fun!(move |u: f32, v: f32, o: &Arr<f32>| { o.set(0, o.put(1, o.put(2, 0.8))); }));
            }
        }
    }
    pub fn over(&self, l: i32, p: &Fun<dyn Fn(f32, f32, &Arr<f32>)>) {
        let d: Arr<i8> = self.px[l].clone();
        self.paint(l, &{
            let d = d.clone();
            let p = p.clone();
            fun!(move |u: f32, v: f32, o: &Arr<f32>| {
                let i: i32 = ((u * Textures::N as f32) as i32 + (v * Textures::N as f32) as i32 * Textures::N) * 4;
                for k in 0..4 { o.set(k, (d[i + k] as i32 & 255) as f32 / 255.); }
                (p)(u, v, o);
            })
        });
    }
    /// Tells the renderer how each layer behaves: gloss, long boards, tints and glow.
    pub fn looks() -> Arr<i32> { Textures::set_looks(true) }
    pub fn set_looks(pictures: bool) -> Arr<i32> {
        let mut k: Arr<i32> = Arr::<i32>::new(128);
        // how smooth each surface is, 0 to 255; the texture's own height makes joints rougher and edges smoother
        let shine: Arr<Arr<i32>> = arr![arr![Blocks::X_MARBLE, 150], arr![Blocks::X_METAL, 217], arr![Blocks::X_COINS, 200], arr![Blocks::X_COMB, 120],
            arr![Blocks::X_ICE, 153], arr![Blocks::X_STONE, 34], arr![Blocks::X_SAND, 16], arr![Blocks::X_SNOW, 40], arr![Blocks::X_REDROCK, 24],
            arr![Blocks::X_CLAY, 38], arr![Blocks::X_SLATE, 72], arr![Blocks::X_SKYSTONE, 52], arr![Blocks::X_BEDROCK, 60], arr![Blocks::X_DIRT, 8],
            arr![Blocks::X_PATH, 14], arr![Blocks::X_TILTH, 12], arr![Blocks::X_ORE, 66], arr![Blocks::X_DEEPORE, 84], arr![Blocks::X_BARK_BIRCH, 26],
            arr![Blocks::X_BARK_OAK, 14], arr![Blocks::X_BARK_PINE, 12], arr![Blocks::X_BARK_PALM, 16], arr![Blocks::X_BARK_CHERRY, 34],
            arr![Blocks::X_BARK_ANCIENT, 24], arr![Blocks::X_LOGTOP, 26], arr![Blocks::X_CACTUS, 40], arr![Blocks::X_BR_STONE, 46], arr![Blocks::X_BR_CLAY,
            40], arr![Blocks::X_BR_SAND, 32], arr![Blocks::X_BR_MOSSY, 34], arr![Blocks::X_BR_SLATE, 88], arr![Blocks::X_RUNE, 96], arr![Blocks::X_PLASTER,
            14], arr![Blocks::X_TIMBER, 48], arr![Blocks::X_ROOF, 92], arr![Blocks::X_THATCH, 12], arr![Blocks::X_BENCH_TOP, 58], arr![Blocks::X_BENCH_SIDE,
            46], arr![Blocks::X_FURN_FRONT, 44], arr![Blocks::X_FURN_SIDE, 44], arr![Blocks::X_CHEST_SIDE, 70], arr![Blocks::X_CHEST_TOP, 74],
            arr![Blocks::X_BED_SIDE, 40], arr![Blocks::X_LAMP, 140], arr![Blocks::X_SHELF, 48], arr![Blocks::X_COBBLE, 40], arr![Blocks::X_CAP, 80],
            arr![Blocks::X_STEM, 30]];
        for q in shine.slice() { k.set(q[0], q[1]); }
        k.or(Blocks::X_FURN_FRONT, Renderer::GLOW_FIRE);
        for i in Blocks::X_P_OAK..=Blocks::X_P_CHERRY { k.set(i, Renderer::BOARDS | 60); }
        k.set(Blocks::X_TURF_SIDE, Renderer::EDGE_TINT);
        k.set(Blocks::X_TURF_TOP, Renderer::FULL_TINT);
        k.set(Blocks::X_CRYSTAL, Renderer::CRYSTAL);
        k.set(Blocks::X_GLASS, k.put(Blocks::X_LADDER, Renderer::SOLID_CUT));
        k.set(Blocks::X_MOONBLOOM, Renderer::GLOW_LIGHT);
        k.or(Blocks::X_RUNE, Renderer::GLOW_RUNE);
        k.or(Blocks::X_LAMP, Renderer::GLOW_LIGHT);
        k.or(Blocks::X_CAP, Renderer::GLOW_LIGHT);
        k = k.copy_of(512);
        let land: Arr<Arr<i32>> = arr![arr![Blocks::X_DIRT, Grounds::SOIL, 0x8e6644], arr![Blocks::X_STONE, Grounds::STONE, 0x9a968e], arr![Blocks::X_SAND,
            Grounds::SAND, 0xecd096], arr![Blocks::X_SNOW, Grounds::SNOW, 0xecf3fc], arr![Blocks::X_REDROCK, Grounds::REDROCK, 0xcc764c], arr![Blocks::X_CLAY,
            Grounds::CLAY, 0xb29e92], arr![Blocks::X_SLATE, Grounds::SLATE, 0x5e6377], arr![Blocks::X_MOSS, Grounds::MOSS, 0x628a48], arr![Blocks::X_ICE,
            Grounds::ICE, 0xb2def0], arr![Blocks::X_SKYSTONE, Grounds::SKYSTONE, 0xd8cfae], arr![Blocks::X_BEDROCK, Grounds::STONE, 0x302e3a],
            arr![Blocks::X_TURF_TOP, Grounds::TURF, 0xffffff], arr![Blocks::X_PATH, Grounds::GRAVEL, 0xb89a72], arr![Blocks::X_TURF_SIDE, Grounds::SOIL,
            0x8e6644, Grounds::TURF], arr![Blocks::X_SNOW_SIDE, Grounds::SOIL, 0x8e6644, Grounds::SNOW], arr![Blocks::X_MOSS_SIDE, Grounds::STONE, 0x9a968e,
            Grounds::MOSS]];
        // natural ground: which close-up texture it has (it runs on over the joints), its colour, and what hangs over its edge
        for q in land.slice() {
            k.or(q[0], q[1] + 1 << 24 | (if q.len() > 3 { q[3] + 1 << 16 } else { 0 }));
            k.set(256 + q[0], q[2]);
        }
        if pictures {
            Art::looks(&k);
            Library::looks(&k);
        }
        k
    }
    /// Paints everything this game's worlds need and hands it to the renderer.
    pub fn install(r: &Ref<Renderer>) {
        r.block_textures.set(Textures::set_build(r));
        r.ground_textures.set(Grounds::build());
        r.looks(&Textures::looks());
    }
    pub fn build() -> i32 { Textures::set_build(&Ref::NULL) }
    pub fn again(r: &Ref<Renderer>) -> i32 { Textures::set_build(r) }
    pub fn set_build(renderer: &Ref<Renderer>) -> i32 {
        let lv: i32 = 10;
        let all: Arr<Arr<i8>> = Store::get(&s!("blocks"), Store::code(&arr![s!("hp::textures"), s!("hp::patina"), s!("engine::gfx::paint"), s!("hp::noise"),
            s!("hp::grounds"), s!("hp::blocks"), s!("hp::finish"), s!("hp::surfaces"), s!("engine::gfx::pictures")]) ^ Surfaces::revision(), &fun!(move || {
            let t: Ref<Textures> = Textures::new();
            List::range(0, Blocks::LAYERS).parallel().for_each(|&l: &i32| {
                t.one(l);
                if !t.px[l].is_null() {
                    Patina::apply(l, &t.px[l], Textures::N);
                    Surfaces::face(l, &t.px[l]);
                    Finish::block(l, &t.px[l], Textures::N);
                }
            });
            let o: Arr<Arr<i8>> = Arr::<Arr<i8>>::new(Blocks::LAYERS * lv);
            List::range(0, Blocks::LAYERS).parallel().for_each(|&l: &i32| { Textures::mips(&t.px[l].clone(), lv, Art::holes(l)).copy_to(0, &o, l * lv, lv); });
            return o.clone();
        }));
        let means: Arr<Arr<i32>> = grid![i32; Blocks::LAYERS, 3];
        for l in 0..Blocks::LAYERS {
            for c in 0..3 { means[l].set(c, all[l * lv + lv - 1][c] as i32 & 255); }
        }
        if !Textures::st().loaded.get() {
            Art::load(&means);
            Textures::st().loaded.set(true);
        }
        // pictures from the folder art are twice as fine; then everything else is stretched to their size in the largest step and stays as it was in the others
        let mut fine: bool = false;
        for q in Art::st().px.slice() { fine |= !q.is_null(); }
        let up: i32 = if fine { 1 } else { 0 };
        let L: i32 = Art::st().layers.get();
        let lm: i32 = lv + up;
        let own: Arr<Arr<Arr<i8>>> = Arr::<Arr<Arr<i8>>>::new(L);
        List::range(0, L).parallel().for_each(|&l: &i32| {
            if !Art::st().px[l].is_null() { own.set(l, Textures::mips(&Art::st().px[l].clone(), lm, Art::holes(l))); }
        });
        let more: bool = L + Library::PICTURED <= 256 && Library::there();
        if more { Library::place(L); }
        if !renderer.is_null() { renderer.library_layer.set(if more { L } else { 0 }); }
        // the quality setting leaves out the finest steps; whatever is seen from further away stays the same
        let want: i32 = if renderer.is_null() { Textures::N << up } else { renderer.q.block_size() };
        let mut drop: i32 = 0;
        while Textures::N << up >> drop > want { drop += 1; }
        let S: i32 = Textures::N << up >> drop;
        let near: i32 = max(Surfaces::RES, S / 2);
        Textures::st().size.set(S);
        if !renderer.is_null() {
            crate::weather_live::materials::build(renderer,L+if more{Library::PICTURED}else{0});
            renderer.surface_maps.set(Surfaces::upload(&all, &own, lv, &Textures::looks(), near, if more { Library::PICTURED } else { 0 }));
        }
        let steps: i32 = lm - drop;
        let id: i32 = Gpu::tex3(glc::GL_TEXTURE_2D_ARRAY, glc::GL_RGBA8, S, S, L + (if more { Library::PICTURED } else { 0 }), steps, glc::GL_LINEAR,
            glc::GL_REPEAT);
        let b: Buf = Buf::new_big(S * S * 4);
        for l in 0..L {
            for m in drop..lm {
                b.clear();
                b.put_bytes(&(if !own[l].is_null() { own[l][m].clone() } else if m < up { Textures::twice(&all[l * lv]) } else { all[l * lv
                    + m - up].clone() })).flip();
                let s: i32 = max(1, Textures::N << up >> m);
                Gl::gl_texture_sub_image3_d(id, m - drop, 0, 0, l, s, s, 1, glc::GL_RGBA, glc::GL_UNSIGNED_BYTE, &b);
            }
        }
        if more {
            for from in (0..Library::PICTURED).step_by(16) {
                let o: i32 = from;
                let some: Arr<Arr<Arr<i8>>> = Arr::<Arr<Arr<i8>>>::new(min(16, Library::PICTURED - o));
                List::range(0, some.len()).parallel().for_each(|&k: &i32| { some.set(k, Textures::mips(&Library::colour(o + k, S), steps, false)); });
                for k in 0..some.len() {
                    for m in 0..steps {
                        b.clear();
                        b.put_bytes(&some[k][m].clone()).flip();
                        let s: i32 = max(1, S >> m);
                        Gl::gl_texture_sub_image3_d(id, m, 0, 0, L + o + k, s, s, 1, glc::GL_RGBA, glc::GL_UNSIGNED_BYTE, &b);
                    }
                }
            }
        }
        Gl::gl_texture_parameterf(id, glc::GL_TEXTURE_MAX_ANISOTROPY, 8.);
        id
    }
    /// Loads the block textures again when the quality setting asks for another size.
    pub fn resize(r: &Ref<Renderer>) {
        if Textures::st().size.get() == 0 || r.q.block_size() == Textures::st().size.get() { return; }
        let was: i32 = r.block_textures.get();
        let maps: i32 = r.surface_maps.get();
        r.block_textures.set(Textures::again(r));
        Gl::gl_delete_textures(was);
        Gl::gl_delete_textures(maps);
        Log::info(&cat!("block textures: ", Textures::st().size.get(), " px"));
    }
    /// The same picture at twice the size, running on over its border.
    pub fn twice(a: &Arr<i8>) -> Arr<i8> {
        let n: i32 = round((a.len() as f64 / 4.).sqrt()) as i32;
        let m: i32 = n * 2;
        let o: Arr<i8> = Arr::<i8>::new(m * m * 4);
        List::range(0, m).parallel().for_each(|&y: &i32| {
            for x in 0..m {
                let x0: i32 = floor_mod(x - 1 >> 1, n);
                let x1: i32 = (x0 + 1) % n;
                let y0: i32 = floor_mod(y - 1 >> 1, n);
                let y1: i32 = (y0 + 1) % n;
                let fx: i32 = if x & 1 == 0 { 3 } else { 1 };
                let fy: i32 = if y & 1 == 0 { 3 } else { 1 };
                for c in 0..4 {
                    o.set((x + y * m) * 4 + c, ((a[(x0 + y0 * n) * 4 + c] as i32 & 255) * (4 - fx) * (4 - fy) + (a[(x1 + y0 * n) * 4
                        + c] as i32 & 255) * fx * (4 - fy) + (a[(x0 + y1 * n) * 4 + c] as i32 & 255) * (4 - fx) * fy + (a[(x1 + y1 * n) * 4
                        + c] as i32 & 255) * fx * fy + 8 >> 4) as i8);
                }
            }
        });
        o
    }
    /// Cut-out layers keep the same share of visible texels in every mip level, so leaves do not thin out with distance.
    pub fn mips(a: &Arr<i8>, lv: i32, cut: bool) -> Arr<Arr<i8>> {
        let N: i32 = round((a.len() as f64 / 4.).sqrt()) as i32;
        let r: Arr<Arr<i8>> = Arr::<Arr<i8>>::new(lv);
        r.set(0, a.clone());
        let mut want: f32 = 0.;
        if cut {
            for i in (3..a.len()).step_by(4) {
                if a[i] as i32 & 255 > 107 { want += 1.; }
            }
            want /= a.len() as f32 / 4.;
        }
        {
            let mut m: i32 = 1;
            let mut s: i32 = N / 2;
            while m < lv {
                let p: Arr<i8> = r[m - 1].clone();
                let q: Arr<i8> = Arr::<i8>::new(s * s * 4);
                for y in 0..s {
                    for x in 0..s {
                        let c: Arr<f32> = Arr::<f32>::new(4);
                        let mut w: f32 = 0.;
                        for k in 0..4 {
                            let i: i32 = (x * 2 + (k & 1) + (y * 2 + (k >> 1)) * s * 2) * 4;
                            let al: f32 = if cut { (p[i + 3] as i32 & 255) as f32 + 0.5 } else { 1. };
                            for j in 0..3 { c.add(j, (p[i + j] as i32 & 255) as f32 * al); }
                            c.add(3, (p[i + 3] as i32 & 255) as f32);
                            w += al;
                        }
                        let o: i32 = (x + y * s) * 4;
                        for j in 0..3 { q.set(o + j, (c[j] / w) as i32 as i8); }
                        q.set(o + 3, (c[3] / 4.) as i32 as i8);
                    }
                }
                r.set(m, q.clone());
                m += 1;
                s /= 2;
            }
        }
        if cut {
            for m in 1..lv {
                let q: Arr<i8> = r[m].clone();
                let mut lo: f32 = 0.5;
                let mut hi: f32 = 6.;
                for it in 0..12 {
                    let k: f32 = (lo + hi) / 2.;
                    let mut c: f32 = 0.;
                    for i in (3..q.len()).step_by(4) {
                        if (q[i] as i32 & 255) as f32 * k > 107. { c += 1.; }
                    }
                    if c / (q.len() as f32 / 4.) < want { lo = k; } else { hi = k; }
                }
                for i in (3..q.len()).step_by(4) { q.set(i, min(255., (q[i] as i32 & 255) as f32 * hi) as i32 as i8); }
            }
        }
        r
    }
}

pub type P = dyn Fn(f32, f32, &Arr<f32>);

pub type D = dyn Fn(&Canvas, &Random);

pub type At = dyn Fn(f64, f64);

pub type Bloom = dyn Fn(&Canvas, f64, f64, f64, f64, &Random);

