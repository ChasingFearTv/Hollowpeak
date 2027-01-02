#[allow(unused_imports)]
use crate::prelude::*;

/// Grows hair the way it grows: every ribbon (a tuft of a few hairs, see Sculpt.ribbon) has its root on the scalp behind a hairline, leaves the skin in the
/// direction it is
/// combed, bends under its own weight, slides over the head and the shoulders and lies on the hair that is rooted below it. Ribbons gather in locks around
/// guide hairs.
/// On top of that come fine, short hairs along the hairline, so it fades out, and ropes: tails, braids, buns and loops of tied hair.
/// All places are in the space of the head as it is sculpted; Sculpt.about moves them with everything else.
#[derive(Default)]
#[repr(C)]
pub struct Hair {
    /// Ribbons and guide hairs on the whole scalp.
    pub count: Var<i32>,
    pub locks: Var<i32>,
    /// Width of a ribbon, how deep the hair lies on the head, how much deeper where hair from above lies on it, metres it takes to turn into the combed
    /// direction, how steeply it leaves the skin.
    pub width: Var<f64>,
    pub base: Var<f64>,
    pub depth: Var<f64>,
    pub bend: Var<f64>,
    pub lift: Var<f64>,
    /// Lowest height above the skin, so that hair stays above the dark ground below it.
    pub low: Var<f64>,
    /// How strongly locks draw together towards their tips (0 to 1), size and length of waves, how round they are (0 flat waves, 1 curls), stray hairs.
    pub clump: Var<f64>,
    pub wave: Var<f64>,
    pub waves: Var<f64>,
    pub curl: Var<f64>,
    pub stray: Var<f64>,
    pub length: Var<Fun<dyn Fn(&Ref<Root>) -> f64>>,
    pub comb: Var<Fun<dyn Fn(&Arr<f64>, &Arr<f64>, &Ref<Root>, f64, &Arr<f64>)>>,
    /// Only roots with a value above 0 grow hair of this kind.
    pub where_: Var<Fun<dyn Fn(&Ref<Root>) -> f64>>,
    /// Zone of the ribbons, for hats.
    pub zone: Var<Fun<dyn Fn(&Ref<Root>) -> f64>>,
    pub s: Fin<Ref<Sculpt>>,
    pub head: Fin<Ref<sculpt::Group>>,
    pub line: Fin<Arr<f64>>,
    pub weigh: Fin<Fun<dyn Fn(f64, f64, f64, &Arr<f64>)>>,
    pub bones: Fin<Arr<Str>>,
    pub r: Fin<Random>,
    /// Another area for hair than the scalp, for example a beard: metres from its edge, above 0 inside.
    pub region: Var<Fun<dyn Fn(f64, f64, f64) -> f64>>,
    /// Usual length of a ribbon in a rope: short where it winds.
    pub tuft: Var<f64>,
    // Hair that somebody modelled (res/hair, made by tools/hair.py): ribbons along the ways of its locks and the dark ground below them. It hangs on the bones
    // and hides under hats like hair that
    // has been grown here.
    /// The head that hair was modelled for, if it is another one than this: it moves out where this head is larger.
    pub made: Var<Ref<sculpt::Group>>,
    /// For the new body: the hairline goes close around the ear, where it really is, instead of leaving a wide circle free.
    pub close: Var<bool>,
}
impl rt::Obj for Hair {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 13, name: "engine.anim.Hair", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.s, to);
        rt::cycles::see(&self.head, to);
        rt::cycles::see(&self.line, to);
        rt::cycles::see(&self.bones, to);
        rt::cycles::see(&self.r, to);
        rt::cycles::see(&self.made, to);
    }
}
#[allow(dead_code)]
impl Hair {
    pub const CX: f64 = 0.;
    pub const CY: f64 = 1.618;
    pub const CZ: f64 = -0.004;
    /// head: the bare head the hair grows on. line: pairs of angle in degrees and height of the hairline from front to back. weigh fills one weight per name
    /// in bones.
    pub fn new(s: &Ref<Sculpt>, head: &Ref<sculpt::Group>, line: &Arr<f64>, bones: &Arr<Str>, weigh: &Fun<dyn Fn(f64, f64, f64, &Arr<f64>)>,
        seed: i32) -> Ref<Hair> {
        let it = Ref::<Hair>::alloc(); it.construct(s, head, line, bones, weigh, seed); it
    }
    pub fn construct(&self, s: &Ref<Sculpt>, head: &Ref<sculpt::Group>, line: &Arr<f64>, bones: &Arr<Str>, weigh: &Fun<dyn Fn(f64, f64, f64, &Arr<f64>)>,
        seed: i32) {
        self.count.set(1500);
        self.locks.set(90);
        self.width.set(0.0062);
        self.base.set(0.0035);
        self.depth.set(0.011);
        self.bend.set(0.016);
        self.lift.set(0.35);
        self.low.set(0.0030);
        self.clump.set(0.55);
        self.wave.set(0.);
        self.waves.set(0.07);
        self.curl.set(0.);
        self.stray.set(0.06);
        self.length.set(fun!(move |r: &Ref<Root>| 0.12));
        self.where_.set(fun!(move |r: &Ref<Root>| 1.));
        self.zone.set(fun!(move |r: &Ref<Root>| 9.));
        self.tuft.set(0.15);
        Fin::init(&self.s, s.clone());
        Fin::init(&self.head, head.clone());
        Fin::init(&self.line, line.clone());
        Fin::init(&self.bones, bones.clone());
        Fin::init(&self.weigh, weigh.clone());
        Fin::init(&self.r, Random::new(seed as i64));
    }
    /// Metres above (behind) the hairline, negative in the face and on the neck.
    pub fn in_(&self, x: f64, y: f64, z: f64) -> f64 {
        if !self.region.peek().is_null() { return (self.region.get())(x, y, z); }
        let a: f64 = (x.abs().atan2(z + 0.005) * 57.29577951308232);
        let line = |i: i32| if self.close.get() { Hair::CLOSE[i as usize] } else { self.line[i] };
        let n: i32 = if self.close.get() { Hair::CLOSE.len() as i32 } else { self.line.len() };
        let mut i: i32 = 0;
        while i + 4 < n && a > line(i + 2) { i += 2; }
        let mut t: f64 = max(0., min(1., (a - line(i)) / (line(i + 2) - line(i))));
        t = t * t * (3. - 2. * t);
        let ear: f64 = if x.abs() < 0.066 { 9. } else if self.close.get() { (Hair::round_ear(y, z) - 1.) * 0.060 } else { (Hair::sq(y - 1.592) + Hair::sq(z + 0.004)).sqrt() - 0.031 };
        min(ear, y - line(i + 1) - (line(i + 3) - line(i + 1)) * t - 0.0022 * (a * 0.55
            + (if x > 0. { 1. } else { 2.6 })).sin() - 0.0012 * (a * 1.7 + (if x > 0. { 0 } else { 4 }) as f64).sin())
    }
    /// The hairline for the new body: in front of the ears and over them it has no notch, there round_ear makes room.
    pub const CLOSE: [f64; 24] = [0., 1.6655, 22., 1.6680, 42., 1.6700, 56., 1.6500, 66., 1.6180, 76., 1.5800, 83., 1.5720, 92., 1.5700, 104., 1.5600, 118., 1.5480, 138., 1.5300, 180., 1.5150];
    /// 1 along the outline of an ear seen from the side, less inside.
    pub fn round_ear(y: f64, z: f64) -> f64 { (Hair::sq((y - 1.591) / 0.026) + Hair::sq((z + 0.040) / 0.021)).sqrt() }
    /// A place on the skin in this direction from the middle of the head.
    pub fn skin(&self, dx: f64, dy: f64, dz: f64) -> Arr<f64> {
        let mut a: f64 = 0.05;
        let mut b: f64 = 0.16;
        for i in 0..22 {
            let m: f64 = (a + b) / 2.;
            if Sculpt::field(&self.head, Hair::CX + dx * m, Hair::CY + dy * m, Hair::CZ + dz * m) < 0. { a = m; } else { b = m; }
        }
        arr![Hair::CX + dx * a, Hair::CY + dy * a, Hair::CZ + dz * a]
    }
    pub fn root(&self, near: f64) -> Ref<Root> {
        for tries in 0_i32..4000 {
            let y: f64 = self.r.next_double() * 1.9 - 0.9;
            let a: f64 = self.r.next_double() * 2. * PI;
            let q: f64 = max(0., 1. - y * y).sqrt();
            let p: Arr<f64> = self.skin(a.sin() * q, y, a.cos() * q);
            let in_: f64 = self.in_(p[0], p[1], p[2]);
            if in_ < 0. || in_ > near { continue; }
            if in_ < 0.007 && self.r.next_double() > 0.30 + in_ * 100. { continue; }
            let o: Ref<Root> = Root::new();
            o.x.set(p[0]);
            o.y.set(p[1]);
            o.z.set(p[2]);
            let n: Arr<f64> = Sculpt::grad(&self.head, p[0], p[1], p[2], 0.012);
            o.nx.set(n[0]);
            o.ny.set(n[1]);
            o.nz.set(n[2]);
            o.in_.set(in_);
            o.angle.set(p[0].abs().atan2(p[2] + 0.005));
            o.side.set((if p[0] < 0. { -1 } else { 1 }) as f64);
            o.a.set(self.r.next_double());
            o.b.set(self.r.next_double());
            o.c.set(self.r.next_double());
            if (self.where_.get())(&o) <= 0. { continue; }
            return o;
        }
        Ref::NULL
    }
    /// Shoulders and back, simple shapes that hair rests on.
    pub fn body(x: f64, y: f64, z: f64) -> f64 {
        let t: f64 = max(-0.15, min(0.15, x));
        let a: f64 = ((x - t) * (x - t) + (y - 1.392) * (y - 1.392) + (z + 0.004) * (z + 0.004)).sqrt() - 0.066;
        let kx: f64 = x / 0.14;
        let ky: f64 = (y - 1.27) / 0.18;
        let kz: f64 = (z + 0.004) / 0.112;
        let b: f64 = ((kx * kx + ky * ky + kz * kz).sqrt() - 1.) * 0.11;
        min(a, b)
    }
    pub fn field(&self, x: f64, y: f64, z: f64) -> f64 {
        let a: f64 = Sculpt::field(&self.head, x, y, z);
        if y > 1.50 { a } else { min(a, Hair::body(x, y, z)) }
    }
    pub fn normal(&self, x: f64, y: f64, z: f64) -> Arr<f64> {
        let e: f64 = 0.006;
        let a: f64 = self.field(x + e, y, z) - self.field(x - e, y, z);
        let b: f64 = self.field(x, y + e, z) - self.field(x, y - e, z);
        let c: f64 = self.field(x, y, z + e) - self.field(x, y, z - e);
        let l: f64 = (a * a + b * b + c * c).sqrt() + 1e-12;
        arr![a / l, b / l, c / l]
    }
    /// One hair from its root to its tip: x, y, z and the normal of the head below it, a step apart.
    pub fn grow(&self, o: &Ref<Root>, len: f64, layer: f64) -> List<Arr<f64>> {
        let w: List<Arr<f64>> = List::new();
        let p: Arr<f64> = arr![o.x.get(), o.y.get(), o.z.get()];
        let n: Arr<f64> = arr![o.nx.get(), o.ny.get(), o.nz.get()];
        let d: Arr<f64> = Arr::<f64>::new(3);
        let want: Arr<f64> = Arr::<f64>::new(3);
        let step: f64 = max(0.0035, min(0.010, len / 12.));
        let deep: f64 = self.base.get() + self.depth.get() * min(1., o.in_.get() / 0.15) + layer;
        (self.comb.get())(&p, &n, o, 0., &want);
        Hair::tangent(&want, &n);
        for k in 0..3 { d.set(k, want[k] + n[k] * self.lift.get()); }
        Hair::unit(&d);
        {
            let mut gone: f64 = 0.;
            while gone <= len && w.size() < 90 {
                w.add(arr![p[0], p[1], p[2], n[0], n[1], n[2]]);
                want.set(0, want.put(1, want.put(2, 0.)));
                (self.comb.get())(&p, &n, o, gone, &want);
                if want[0] == 0. && want[1] == 0. && want[2] == 0. { break; }
                Hair::unit(&want);
                let k: f64 = min(1., step / self.bend.get());
                for i in 0..3 { d.add(i, (want[i] - d[i]) * k); }
                Hair::unit(&d);
                for i in 0..3 { p.add(i, d[i] * step); }
                let h: f64 = max(self.low.get() * min(1., 0.35 + o.in_.get() / 0.012), deep * min(1., (gone + step) / 0.028));
                let f: f64 = self.field(p[0], p[1], p[2]);
                let m: Arr<f64> = self.normal(p[0], p[1], p[2]);
                if f < h {
                    let q: f64 = if f < 0.0008 { 0.0008 - f + (h - 0.0008) * 0.5 } else { (h - f) * 0.5 };
                    for i in 0..3 { p.add(i, m[i] * q); }
                    let in_: f64 = d[0] * m[0] + d[1] * m[1] + d[2] * m[2];
                    if in_ < 0. {
                        for i in 0..3 { d.sub(i, m[i] * in_); }
                        Hair::unit(&d);
                    }
                }
                for i in 0..3 { n.set(i, n[i] * 0.5 + m[i] * 0.5); }
                Hair::unit(&n);
                gone += step;
            }
        }
        w
    }
    pub fn unit(v: &Arr<f64>) {
        let l: f64 = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if l > 1e-9 {
            for i in 0..3 { v.div(i, l); }
        }
    }
    pub fn tangent(v: &Arr<f64>, n: &Arr<f64>) {
        let k: f64 = v[0] * n[0] + v[1] * n[1] + v[2] * n[2];
        for i in 0..3 { v.sub(i, n[i] * k); }
        Hair::unit(v);
    }
    pub fn at(w: &List<Arr<f64>>, t: f64, o: &Arr<f64>) {
        let mut q: f64 = t * (w.size() - 1) as f64;
        let a: i32 = min(w.size() - 2, q as i32);
        q -= a as f64;
        let A: Arr<f64> = w.get(a);
        let B: Arr<f64> = w.get(a + 1);
        for i in 0..6 { o.set(i, A[i] + (B[i] - A[i]) * q); }
    }
    /// Covers the scalp.
    pub fn cover(&self) -> Ref<Hair> {
        let gr: List<Ref<Root>> = List::new();
        let gp: List<List<Arr<f64>>> = List::new();
        {
            let mut i: i32 = 0;
            while i < self.locks.get() {
                'c1: {
                    let mut best: Ref<Root> = Ref::NULL;
                    let mut far: f64 = -1.;
                    for k in 0..7 {
                        let q: Ref<Root> = self.root(9.);
                        if q.is_null() { return me(self); }
                        let mut m: f64 = 9.;
                        for g in gr.look() {
                            m = min(m, Hair::sq(g.x.get() - q.x.get()) + Hair::sq(g.y.get() - q.y.get()) + Hair::sq(g.z.get() - q.z.get()));
                        }
                        if m > far {
                            far = m;
                            best = q.clone();
                        }
                    }
                    let w: List<Arr<f64>> = self.grow(&best, max(0.004, (self.length.get())(&best)), 0.);
                    if w.size() < 2 { break 'c1; }
                    gr.add(best.clone());
                    gp.add(w.clone());
                }
                i += 1;
            }
        }
        if gr.is_empty() { return me(self); }
        let g: Arr<f64> = Arr::<f64>::new(6);
        let p: Arr<f64> = Arr::<f64>::new(6);
        {
            let mut i: i32 = 0;
            while i < self.count.get() {
                'c2: {
                    let o: Ref<Root> = self.root(9.);
                    if o.is_null() { return me(self); }
                    let mut b: i32 = 0;
                    let mut bd: f64 = 9.;
                    {
                        let mut k: i32 = 0;
                        while k < gr.size() {
                            let q: Ref<Root> = gr.get(k);
                            let e: f64 = Hair::sq(q.x.get() - o.x.get()) + Hair::sq(q.y.get() - o.y.get()) + Hair::sq(q.z.get() - o.z.get());
                            if e < bd {
                                bd = e;
                                b = k;
                            }
                            k += 1;
                        }
                    }
                    let loose: bool = self.r.next_double() < self.stray.get();
                    let layer: f64 = (self.r.next_double() - 0.35) * 0.0045;
                    let len: f64 = (self.length.get())(&o) * (0.86 + 0.28 * self.r.next_double()) * (if loose { 0.9 } else { 1. });
                    let w: List<Arr<f64>> = self.grow(&o, len, layer + (if loose { 0.004 } else { 0. }));
                    if w.size() < 2 { break 'c2; }
                    let to: List<Arr<f64>> = gp.get(b);
                    let q: Ref<Root> = gr.get(b);
                    let real: f64 = (w.size() - 1) as f64 * max(0.0035, min(0.010, len / 12.));
                    let S: i32 = max(3., min(11., real / (if self.wave.get() > 0. { 0.009 } else { 0.014 }))) as i32;
                    let path: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(S + 1);
                    let ph: f64 = q.a.get() * 6.28 + (self.r.next_double() - 0.5) * (1. - self.clump.get()) * 3.;
                    let pull: f64 = if loose { 0.1 } else { self.clump.get() };
                    for k in 0..=S {
                        let t: f64 = k as f64 / S as f64;
                        let c: f64 = pull * t.powf(1.25);
                        Hair::at(&w, t, &p);
                        Hair::at(&to, t, &g);
                        let v: Arr<f64> = Arr::<f64>::new(6);
                        for e in 0..6 { v.set(e, p[e] + (g[e] - p[e]) * c); }
                        path.set(k, v.clone());
                    }
                    if self.wave.get() > 0. {
                        for k in 1..=S {
                            let v: Arr<f64> = path[k].clone();
                            let u: Arr<f64> = path[k - 1].clone();
                            let t: f64 = k as f64 / S as f64;
                            let run: f64 = t * real;
                            let tx: f64 = v[0] - u[0];
                            let ty: f64 = v[1] - u[1];
                            let tz: f64 = v[2] - u[2];
                            let ax: f64 = v[4] * tz - v[5] * ty;
                            let ay: f64 = v[5] * tx - v[3] * tz;
                            let az: f64 = v[3] * ty - v[4] * tx;
                            let l: f64 = (ax * ax + ay * ay + az * az).sqrt() + 1e-9;
                            let e: f64 = self.wave.get() * min(1., run / 0.03) * (0.8 + 0.4 * o.b.get());
                            let si: f64 = (run / self.waves.get() * 6.283 + ph).sin() * e / l;
                            let co: f64 = ((run / self.waves.get() * 6.283 + ph).cos() * 0.5 + 0.5) * e * self.curl.get();
                            v.add(0, ax * si + v[3] * co);
                            v.add(1, ay * si + v[4] * co);
                            v.add(2, az * si + v[5] * co);
                        }
                    }
                    let shade: f64 = (0.74 + 0.26 * max(0., min(1., (layer + 0.0016) / 0.0045))) * (0.92 + 0.08 * o.c.get());
                    self.emit(&path, self.width.get() * (0.7 + 0.6 * o.b.get()) * (if loose { 0.4 } else { 1. }), (o.c.get() - 0.5) * 0.6, shade,
                        (self.zone.get())(&o) as i32, 1., loose);
                }
                i += 1;
            }
        }
        me(self)
    }
    /// Fine short hairs that lie flat on the skin along the hairline and further in, so skin turns into hair without an edge.
    pub fn edge(&self, n: i32, len: f64, near: f64) -> Ref<Hair> {
        for i in 0..n {
            let o: Ref<Root> = self.root(near);
            if o.is_null() { return me(self); }
            let keep: f64 = self.depth.get();
            let kb: f64 = self.base.get();
            let kl: f64 = self.lift.get();
            let ko: f64 = self.low.get();
            self.depth.set(0.);
            self.base.set(0.0010);
            self.low.set(0.0010);
            self.lift.set(0.08);
            let w: List<Arr<f64>> = self.grow(&o, len * (0.6 + 0.8 * self.r.next_double()) * (0.55 + 0.45 * min(1., o.in_.get() / 0.012)), o.a.get() * 0.001);
            self.depth.set(keep);
            self.base.set(kb);
            self.lift.set(kl);
            self.low.set(ko);
            if w.size() < 2 { continue; }
            let path: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(4);
            for k in 0..4 { Hair::at(&w, k as f64 / 3., &path.put(k, Arr::<f64>::new(6))); }
            self.emit(&path, 0.0032 + 0.0026 * o.b.get(), (o.c.get() - 0.5) * 0.3, 0.84 + 0.12 * o.a.get(), (self.zone.get())(&o) as i32, 0.55, false);
        }
        me(self)
    }
    /// A rope of tied hair: a tail, one strand of a braid, a coil. c holds places and radii (x, y, z, r) it runs through; the ribbons run along it, turn
    /// around it twist times and
    /// come together where the radius ends. layers: how many of them lie on each other. shape: also puts a dark body into it, so nobody looks through.
    pub fn rope(&self, c: &Arr<Arr<f64>>, layers: f64, wide: f64, twist: f64, fray: f64, zone: i32, shape: bool) -> Ref<Hair> {
        let M: i32 = max(8, (c.len() - 1) * 7);
        let q: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(M + 1);
        for i in 0..=M { q.set(i, Hair::spline(c, i as f64 / M as f64)); }
        let u: Arr<f64> = arr![0.31, 0.2, 0.93];
        let U: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(M + 1);
        let V: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(M + 1);
        let mut all: f64 = 0.;
        for i in 0..=M {
            let a: Arr<f64> = q[max(0, i - 1)].clone();
            let b: Arr<f64> = q[min(M, i + 1)].clone();
            let t: Arr<f64> = arr![b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            Hair::unit(&t);
            Hair::tangent(&u, &t);
            U.set(i, u.copy());
            V.set(i, arr![t[1] * u[2] - t[2] * u[1], t[2] * u[0] - t[0] * u[2], t[0] * u[1] - t[1] * u[0]]);
            if i > 0 {
                all += (Hair::sq(q[i][0] - q[i - 1][0]) + Hair::sq(q[i][1] - q[i - 1][1]) + Hair::sq(q[i][2] - q[i - 1][2])).sqrt();
            }
        }
        let mut skin: f64 = 0.;
        for i in 1..=M { skin += 5.7 * q[i][3] * all / M as f64; }
        let n: i32 = (layers * skin / (wide * min(self.tuft.get(), all * 0.7) * 0.72)) as i32 + 6;
        if shape {
            {
                let mut i: i32 = 0;
                while i + 1 < c.len() {
                    let w: Arr<f64> = Arr::<f64>::new(self.bones.len());
                    (self.weigh)(c[i][0], c[i][1], c[i][2], &w);
                    let mut b: i32 = 0;
                    for k in 1..w.len() {
                        if w[k] > w[b] { b = k; }
                    }
                    for k in 0..2 {
                        let A: Arr<f64> = Hair::spline(c, (i as f64 + k as f64 * 0.5) / (c.len() - 1) as f64);
                        let B: Arr<f64> = Hair::spline(c, (i as f64 + k as f64 * 0.5 + 0.5) / (c.len() - 1) as f64);
                        self.s.cone(&self.bones[b], A[0], A[1], A[2], B[0], B[1], B[2], max(0.001, A[3] * 0.80 - 0.001), max(0.001, B[3] * 0.80 - 0.001),
                            0x949494, 0.006).tint(1).zone(zone);
                    }
                    i += 1;
                }
            }
        }
        for i in 0..n {
            let a: f64 = i as f64 * 2.39996 + self.r.next_double() * 0.5;
            let rho: f64 = (0.55 + 0.5 * self.r.next_double()).sqrt();
            let span: f64 = min(1., self.tuft.get() * (0.7 + 0.6 * self.r.next_double()) / all);
            let mut from: f64 = max(0., self.r.next_double() * (1. + span * 0.6) - span * 0.6);
            let mut to: f64 = min(1., from + span);
            if from == 0. && to < 0.06 { to = 0.06; }
            if to - from < span * 0.4 { from = max(0., to - span); }
            let S: i32 = max(3., min(11., (to - from) * all / (if self.tuft.get() < 0.1 { 0.0095 } else { 0.015 }))) as i32;
            let path: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(S + 1);
            for k in 0..=S {
                let t: f64 = from + (to - from) * k as f64 / S as f64;
                let m: f64 = t * M as f64;
                let j: i32 = min(M - 1, m as i32);
                let e: f64 = m - j as f64;
                let x: f64 = q[j][0] + (q[j + 1][0] - q[j][0]) * e;
                let y: f64 = q[j][1] + (q[j + 1][1] - q[j][1]) * e;
                let z: f64 = q[j][2] + (q[j + 1][2] - q[j][2]) * e;
                let R: f64 = (q[j][3] + (q[j + 1][3] - q[j][3]) * e) * rho * (1. + fray * (self.r.next_double() - 0.5) * t);
                let an: f64 = a + twist * 6.283 * t;
                let ca: f64 = an.cos();
                let sa: f64 = an.sin();
                let nx: f64 = U[j][0] * ca + V[j][0] * sa;
                let ny: f64 = U[j][1] * ca + V[j][1] * sa;
                let nz: f64 = U[j][2] * ca + V[j][2] * sa;
                path.set(k, arr![x + nx * R, y + ny * R, z + nz * R, nx, ny, nz]);
            }
            self.emit(&path, wide * (0.7 + 0.6 * self.r.next_double()), (self.r.next_double() - 0.5) * 0.5, (0.72 + 0.28 * max(0., (rho - 0.74) / 0.3)) * (0.92
                + 0.08 * self.r.next_double()), zone, 1., false);
        }
        me(self)
    }
    /// A braid of three strands along c. turns: how often they cross.
    pub fn braid(&self, c: &Arr<Arr<f64>>, turns: i32, layers: f64, wide: f64, zone: i32) -> Ref<Hair> {
        let was: f64 = self.tuft.get();
        self.tuft.set(0.046);
        let M: i32 = turns * 8;
        let mut L: f64 = 0.;
        for i in 1..c.len() {
            L += (Hair::sq(c[i][0] - c[i - 1][0]) + Hair::sq(c[i][1] - c[i - 1][1]) + Hair::sq(c[i][2] - c[i - 1][2])).sqrt();
        }
        for k in 0..3 {
            let w: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(M + 1);
            for i in 0..=M {
                let t: f64 = i as f64 / M as f64;
                let a: f64 = t * turns as f64 * 6.283 + k as f64 * 2.0944;
                let p: Arr<f64> = Hair::spline(c, t);
                let a0: Arr<f64> = Hair::spline(c, max(0., t - 0.02));
                let b0: Arr<f64> = Hair::spline(c, min(1., t + 0.02));
                let d: Arr<f64> = arr![b0[0] - a0[0], b0[1] - a0[1], b0[2] - a0[2]];
                let n0: Arr<f64> = self.normal(p[0], p[1], p[2]);
                Hair::unit(&d);
                Hair::tangent(&n0, &d);
                let sx: f64 = d[1] * n0[2] - d[2] * n0[1];
                let sy: f64 = d[2] * n0[0] - d[0] * n0[2];
                let sz: f64 = d[0] * n0[1] - d[1] * n0[0];
                let u: f64 = a.sin() * p[3] * 0.62;
                let v: f64 = (2. * a).sin() * p[3] * 0.36;
                w.set(i, arr![p[0] + sx * u + n0[0] * v, p[1] + sy * u + n0[1] * v, p[2] + sz * u + n0[2] * v, p[3] * 0.56]);
            }
            self.rope(&w, layers, wide, 0., 0., zone, true);
        }
        self.tuft.set(was);
        me(self)
    }
    pub fn spline(c: &Arr<Arr<f64>>, t: f64) -> Arr<f64> {
        let mut q: f64 = t * (c.len() - 1) as f64;
        let i: i32 = min(c.len() - 2, q as i32);
        q -= i as f64;
        let a: Arr<f64> = c[max(0, i - 1)].clone();
        let b: Arr<f64> = c[i].clone();
        let d: Arr<f64> = c[i + 1].clone();
        let e: Arr<f64> = c[min(c.len() - 1, i + 2)].clone();
        let o: Arr<f64> = Arr::<f64>::new(4);
        for k in 0..4 {
            let m: f64 = (d[k] - a[k]) * 0.5;
            let n: f64 = (e[k] - b[k]) * 0.5;
            if k == 3 { o.set(k, max(0., b[k] + (d[k] - b[k]) * q)); } else {
                o.set(k, (2. * q * q * q - 3. * q * q + 1.) * b[k] + (q * q * q - 2. * q * q + q) * m + (3. * q * q - 2. * q * q * q) * d[k]
                    + (q * q * q - q * q) * n);
            }
        }
        o
    }
    pub fn fit(&self, p: &Arr<f64>) {
        if self.made.peek().is_null() { return; }
        for i in 0..3 {
            let a: f64 = Sculpt::field(self.made.peek(), p[0], p[1], p[2]);
            let e: f64 = (min(a, 0.02) - Sculpt::field(&self.head, p[0], p[1], p[2])) * max(0., min(1., (0.09 - a) / 0.05));
            if e < 2e-4 { return; }
            let n: Arr<f64> = Sculpt::grad(&self.head, p[0], p[1], p[2], 0.004);
            for k in 0..3 { p.add(k, n[k] * e); }
        }
    }
    pub fn laid(&self, name: &Str) -> Ref<Hair> {
        let mut b: Buf = Default::default();
        {
            let end = attempt(|| -> Flow<()> {
                let a: Arr<i8> = Files::read_all_bytes(&Gpu::st().res.peek().resolve(&s!("hair")).resolve(&cat!(name, ".bin")));
                b = Buf::of(&Arr::<i8>::new(Buf::of(&a).get_int()));
                let i: Inflater = Inflater::new();
                i.set_input(&a, 4, a.len() - 4);
                let mut n: i32 = 0;
                while n < b.capacity() {
                    let k: i32 = i.inflate(&b.array(), n, b.capacity() - n);
                    if k <= 0 { Ex::text(ExKind::Io, &s!("cut short")).throw(); }
                    n += k;
                }
                ();
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Exception) => {
                    Log::error(&cat!("hair ", name), &e);
                    return self.cover();
                }
                Err(e) => e.throw(),
            }
        }
        {
            let mut i: i32 = 0;
            let n: i32 = b.get_int();
            while i < n {
                let p: Arr<Arr<f64>> = grid![f64; b.get_int(), 6];
                let wide: f64 = b.get_float() as f64;
                let shade: f64 = b.get_float() as f64;
                for q in p.slice() {
                    for k in 0..6 { q.set(k, b.get_float() as f64); }
                    self.fit(q);
                }
                self.emit(&p, wide, (self.r.next_double() - 0.5) * 0.4, shade * (0.93 + 0.07 * self.r.next_double()), self.zone_at(&p[0].clone()), 1., false);
                i += 1;
            }
        }
        for far in 0..2 {
            let p: Arr<Arr<f64>> = grid![f64; b.get_int(), 6];
            let w: Arr<Arr<f64>> = grid![f64; p.len(), self.bones.len()];
            let t: Arr<i32> = Arr::<i32>::new(b.get_int() * 3);
            let z: Arr<i32> = Arr::<i32>::new(p.len());
            for i in 0..p.len() {
                for k in 0..6 { p[i].clone().set(k, b.get_float() as f64); }
                self.fit(&p[i]);
                (self.weigh)(p[i][0], p[i][1], p[i][2], &w[i].clone());
                z.set(i, self.zone_at(&p[i].clone()));
            }
            for i in 0..t.len() { t.set(i, b.get_int()); }
            self.s.web_7(&p, &t, &self.bones, &w, 0.46, &z, far == 1);
        }
        me(self)
    }
    pub fn zone_at(&self, p: &Arr<f64>) -> i32 {
        let o: Ref<Root> = Root::new();
        o.x.set(p[0]);
        o.y.set(p[1]);
        o.z.set(p[2]);
        o.in_.set(self.in_(p[0], p[1], p[2]));
        o.angle.set(p[0].abs().atan2(p[2] + 0.005));
        (self.zone.get())(&o) as i32
    }
    pub fn sq(v: f64) -> f64 { v * v }
    pub fn emit(&self, path: &Arr<Arr<f64>>, wide: f64, twist: f64, shade: f64, zone: i32, dense: f64, loose: bool) {
        let w: Arr<Arr<f64>> = grid![f64; path.len(), self.bones.len()];
        for i in 0..path.len() { (self.weigh)(path[i][0], path[i][1], path[i][2], &w[i].clone()); }
        self.s.ribbon_10(path, &self.bones, &w, wide, twist, self.r.next_int_below(256) as f64 / 255., shade, zone, dense,
            if loose { 0.5 } else { self.r.next_double() });
    }
}

/// A place on the scalp: where, its normal, metres behind the hairline, angle around the head (0 front, PI back, always positive), and numbers of its own from
/// 0 to 1.
#[derive(Default)]
#[repr(C)]
pub struct Root {
    pub x: Var<f64>,
    pub y: Var<f64>,
    pub z: Var<f64>,
    pub nx: Var<f64>,
    pub ny: Var<f64>,
    pub nz: Var<f64>,
    pub in_: Var<f64>,
    pub angle: Var<f64>,
    pub side: Var<f64>,
    pub a: Var<f64>,
    pub b: Var<f64>,
    pub c: Var<f64>,
}
impl rt::Obj for Root {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 14, name: "engine.anim.Hair$Root", above: &[] };
}
#[allow(dead_code)]
impl Root {
    pub fn new() -> Ref<Root> {
        let it = Ref::<Root>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

/// Which way the hair of this root wants to go at p, where the head has the normal n, after so many metres. Writes a direction of any length to out; a
/// direction of zero ends the hair.
pub type Comb = dyn Fn(&Arr<f64>, &Arr<f64>, &Ref<Root>, f64, &Arr<f64>);

/// Any number that depends on the root.
pub type Of = dyn Fn(&Ref<Root>) -> f64;

/// Bone weights of a place: pairs of bone and weight.
pub type Weigh = dyn Fn(f64, f64, f64, &Arr<f64>);

