#[allow(unused_imports)]
use crate::prelude::*;

/// The world map: a picture of the land around a place at any scale, drawn in the background, with states, towns and names.
#[derive(Default)]
#[repr(C)]
pub struct Atlas {
    pub tex: Fin<i32>,
    pub ready: Vol<Ref<Done>>,
    pub busy: Vol<bool>,
    pub want_x: Var<f64>,
    pub want_z: Var<f64>,
    pub want_span: Var<f64>,
    pub want_known: Var<i32>,
    pub of: Var<Ref<World>>,
    /// What the picture shows now: middle and half width in metres.
    pub x: Var<f64>,
    pub z: Var<f64>,
    pub span: Var<f64>,
    pub labels: Var<List<Ref<Label>>>,
    pub towns: Var<List<Ref<town::Site>>>,
}
impl rt::Obj for Atlas {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 136, name: "hp.Atlas", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        self.ready.see(to);
        rt::cycles::see(&self.of, to);
        rt::cycles::see(&self.labels, to);
        rt::cycles::see(&self.towns, to);
    }
}
#[allow(dead_code)]
impl Atlas {
    pub const N: i32 = 720;
    /// Edge of the squares that count as explored, in metres.
    pub const KNOWN: i32 = 128;
    pub fn new() -> Ref<Atlas> {
        let it = Ref::<Atlas>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        self.want_x.set(1e18);
        self.labels.set(List::new());
        self.towns.set(List::new());
        Fin::init(&self.tex, Gpu::tex(glc::GL_RGBA8, Atlas::N, Atlas::N, 1, glc::GL_LINEAR, glc::GL_CLAMP_TO_BORDER));
    }
    /// Map colour of a piece of land.
    pub fn color(q: &Ref<Gen>, o: &Ref<gen_::Col>, x: f64, z: f64) -> i32 {
        let mut r: f64 = o.r.get();
        let mut g: f64 = o.g.get();
        let mut b: f64 = o.b.get();
        if o.wl.get() > 0. { return 0x4a98c4; }
        if o.h.get() < Blocks::SEA as f64 {
            if q.S.ecology.get() && q.sea_ice(o, x, z) { return 0xb2def0; }
            let k: f64 = 1. - min(0.62, (Blocks::SEA as f64 - o.h.get()) * 0.0125);
            return ((64. * k) as i32) << 16 | ((146. * k) as i32) << 8 | (182. * k) as i32;
        }
        let f: f64 = min(0.8, o.tree.get() * 1.05) * (1. - o.mm.get());
        let c: i32 = Blocks::st().LEAFC[Gen::leaf(o)];
        r += ((c >> 16 & 255) as f64 * 0.8 - r) * f;
        g += ((c >> 8 & 255) as f64 * 0.8 - g) * f;
        b += ((c & 255) as f64 * 0.8 - b) * f;
        if o.bio.get() == 4 {
            r = 226.;
            g = 200.;
            b = 140.;
        }
        if o.bio.get() == Gen::BADLANDS {
            r = 196.;
            g = 112.;
            b = 72.;
        }
        if o.mm.get() > 0.35 {
            let k: f64 = min(1., (o.mm.get() - 0.35) * 2.5) * 0.7;
            r += (138. - r) * k;
            g += (134. - g) * k;
            b += (128. - b) * k;
        }
        if if q.S.ecology.get() { q.white(o, o.h.get(), x, z) > 0.52 } else { o.h.get() > (Blocks::SEA + 172) as f64 + o.T.get() * 40. || o.T.get() < -0.62 } {
            r = 236.;
            g = 242.;
            b = 248.;
        }
        (Noise::clamp(r, 0., 255.) as i32) << 16 | (Noise::clamp(g, 0., 255.) as i32) << 8 | Noise::clamp(b, 0., 255.) as i32
    }
    pub fn cell(x: f64, z: f64) -> i64 {
        Chunk::key((x / Atlas::KNOWN as f64).floor() as i32, (z / Atlas::KNOWN as f64).floor() as i32)
    }
    /// Asks for the land around a place. Cheap to call every frame; the picture follows as soon as it is ready. known is null when everything may be shown.
    pub fn want(&self, w: &Ref<World>, cx: f64, cz: f64, half: f64, known: &Set<i64>) {
        if *w != self.of.get() {
            self.of.set(w.clone());
            self.want_x.set(1e18);
            self.span.set(0.);
            self.ready.set(Ref::NULL);
            self.labels.set(List::new());
            self.towns.set(List::new());
        }
        let d: Ref<Done> = self.ready.get();
        if !d.is_null() {
            self.ready.set(Ref::NULL);
            let b: Buf = Buf::new_big(Atlas::N * Atlas::N * 4);
            let k: i32 = Atlas::N / d.n.get();
            for j in 0..Atlas::N {
                for i in 0..Atlas::N {
                    let c: i32 = d.pix.peek()[min(d.n.get() - 1, i / k) + min(d.n.get() - 1, j / k) * d.n.get()];
                    b.put((c >> 16) as i8).put((c >> 8) as i8).put(c as i8).put(255_i32 as i8);
                }
            }
            b.flip();
            Gl::gl_texture_sub_image2_d(self.tex.get(), 0, 0, 0, Atlas::N, Atlas::N, glc::GL_RGBA, glc::GL_UNSIGNED_BYTE, &b);
            self.x.set(d.x.get());
            self.z.set(d.z.get());
            self.span.set(d.span.get());
            self.labels.set(d.labels.get());
            self.towns.set(d.towns.get());
        }
        let kn: i32 = if known.is_null() { -1 } else { known.size() };
        if self.busy.get() || half == self.want_span.get() && (cx - self.want_x.get()).abs() < half * 0.18 && (cz - self.want_z.get()).abs() < half * 0.18
            && (kn - self.want_known.get()).abs() < 6 { return; }
        self.busy.set(true);
        self.want_x.set(cx);
        self.want_z.set(cz);
        self.want_span.set(half);
        self.want_known.set(kn);
        let seen: Set<i64> = if known.is_null() { Set::NULL } else { Set::copy(known) };
        self.draw(w, 120, cx, cz, half * 1.25, &seen, 4, &{
            let w = w.clone();
            let seen = seen.clone();
            let this = me(self);
            fun!(move || {
                this.draw(&w, Atlas::N, cx, cz, half * 1.25, &seen, 22, &{
                    let this = this.clone();
                    fun!(move || { this.busy.set(false); })
                });
            })
        });
    }
    pub fn draw(&self, w: &Ref<World>, n: i32, cx: f64, cz: f64, half: f64, known: &Set<i64>, prio: i32, then: &Fun<dyn Fn()>) {
        let px: f64 = half * 2. / n as f64;
        let col: Arr<i32> = Arr::<i32>::new(n * n);
        let h: Arr<f32> = Arr::<f32>::new(n * n);
        let edge: Arr<f32> = Arr::<f32>::new(n * n);
        let sea: Arr<i8> = Arr::<i8>::new(n * n);
        let st: Arr<Ref<planet::State>> = Arr::<Ref<planet::State>>::new(n * n);
        let parts: i32 = 24;
        let left: Count<i32> = Count::<i32>::new(parts);
        let fine: bool = px < 14.;
        for p in 0..parts {
            let part: i32 = p;
            w.jobs.submit(prio, &{
                let w = w.clone();
                let h = h.clone();
                let col = col.clone();
                let sea = sea.clone();
                let st = st.clone();
                let edge = edge.clone();
                let left = left.clone();
                let known = known.clone();
                let then = then.clone();
                let this = me(self);
                fun!(move || {
                    {
                        let end = attempt(|| -> Flow<()> {
                            let g: Ref<Gen> = w.gen_();
                            let o: Ref<gen_::Col> = gen_::Col::new();
                            let d: Arr<f64> = arr![0.];
                            {
                                let mut j: i32 = part;
                                while j < n {
                                    for i in 0..n {
                                        let X: f64 = cx - half + (i as f64 + 0.5) * px;
                                        let Z: f64 = cz - half + (j as f64 + 0.5) * px;
                                        if fine { g.column(X, Z, &o); } else {
                                            g.land(X, Z, &o);
                                            Gen::dry(&o);
                                        }
                                        let k: i32 = i + j * n;
                                        h.set(k, o.h.get() as f32);
                                        col.set(k, Atlas::color(&g, &o, X, Z));
                                        sea.set(k, (if o.h.get() < Blocks::SEA as f64 { 1 } else if o.wl.get() > 0. { 2 } else { 0 }) as i8);
                                        st.set(k, w.shared.planet.state(X, Z, &d));
                                        edge.set(k, d[0] as f32);
                                    }
                                    j += parts;
                                }
                            }
                            #[allow(unreachable_code)] Flow::On
                        });
                        if (left.step(-1) - 1) == 0 {
                            {
                                let end = attempt(|| -> Flow<()> {
                                    this.ready.set(Atlas::finish(&w, n, cx, cz, half, px, &col, &h, &edge, &sea, &st, &known, prio > 9));
                                    #[allow(unreachable_code)] Flow::On
                                });
                                (then)();
                                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                            }
                        }
                        match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                    }
                })
            });
        }
    }
    pub fn finish(w: &Ref<World>, n: i32, cx: f64, cz: f64, half: f64, px: f64, col: &Arr<i32>, h: &Arr<f32>, edge: &Arr<f32>, sea: &Arr<i8>,
        st: &Arr<Ref<planet::State>>, known: &Set<i64>, last: bool) -> Ref<Done> {
        let q: Ref<Done> = Done::new();
        q.n.set(n);
        q.x.set(cx);
        q.z.set(cz);
        q.span.set(half);
        q.pix.set(Arr::<i32>::new(n * n));
        let mid: Map<Ref<planet::State>, Arr<f64>> = Map::new();
        let reg: Map<Str, Arr<f64>> = Map::new();
        let steep: f64 = min(0.12, 0.55 / px + 0.012);
        for j in 0..n {
            for i in 0..n {
                let k: i32 = i + j * n;
                let c: i32 = col[k];
                let mut r: f64 = (c >> 16 & 255) as f64;
                let mut g: f64 = (c >> 8 & 255) as f64;
                let mut b: f64 = (c & 255) as f64;
                let X: f64 = cx - half + (i as f64 + 0.5) * px;
                let Z: f64 = cz - half + (j as f64 + 0.5) * px;
                let land: bool = sea[k] as i32 != 1;
                let mut coast: bool = false;
                if land {
                    let s: f64 = if i > 0 && j > 0 { Noise::clamp(1. + (h[k] - h[k - 1] + (h[k] - h[k - n])) as f64 * steep, 0.55, 1.4) } else { 1. };
                    r *= s;
                    g *= s;
                    b *= s;
                }
                if i > 0 && i < n - 1 && j > 0 && j < n - 1 {
                    coast = (sea[k - 1] as i32 == 1 || sea[k + 1] as i32 == 1 || sea[k - n] as i32 == 1 || sea[k + n] as i32 == 1) && land;
                }
                let seen: bool = known.is_null() || known.contains(&Atlas::cell(X, Z));
                if !seen {
                    let l: f64 = (r * 0.4 + g * 0.45 + b * 0.15) / 255.;
                    let m: f64 = if land { 0.62 + l * 0.55 } else { 0.40 + l * 0.42 };
                    let pr: f64 = (if land { 214 } else { 150 }) as f64;
                    let pg: f64 = (if land { 194 } else { 158 }) as f64;
                    let pb: f64 = (if land { 152 } else { 150 }) as f64;
                    r += (pr * m - r) * 0.84;
                    g += (pg * m - g) * 0.84;
                    b += (pb * m - b) * 0.84;
                }
                if land {
                    let s: Ref<planet::State> = st[k].clone();
                    let e: f64 = edge[k] as f64 / px;
                    let t: f64 = if e < 1.1 { 0.95 } else { Noise::clamp(1. - (e - 1.1) / 9., 0., 1.) * 0.42 + 0.05 };
                    let mut a: i32 = s.a.get();
                    if e < 1.1 { a = 0x2a1f1a; }
                    r += ((a >> 16 & 255) as f64 - r) * t;
                    g += ((a >> 8 & 255) as f64 - g) * t;
                    b += ((a & 255) as f64 - b) * t;
                    let m: Arr<f64> = mid.compute_if_absent(s.clone(), |z: &Ref<planet::State>| Arr::<f64>::new(3));
                    m.add(0, X);
                    m.add(1, Z);
                    m.add(2, 1.);
                }
                if coast {
                    r *= 0.45;
                    g *= 0.42;
                    b *= 0.40;
                }
                if last && i % 24 == 12 && j % 24 == 12 {
                    let m: Arr<f64> = reg.compute_if_absent(w.shared.planet.region(X, Z, (if land { 1 } else { -1 }) as f64), |z: &Str| Arr::<f64>::new(3));
                    m.add(0, X);
                    m.add(1, Z);
                    m.add(2, 1.);
                }
                q.pix.get().set(k, (Noise::clamp(r, 0., 255.) as i32) << 16 | (Noise::clamp(g, 0., 255.) as i32) << 8 | Noise::clamp(b, 0., 255.) as i32);
            }
        }
        q.labels.set(List::new());
        q.towns.set(List::new());
        for e in mid.entries().iter() {
            let m: Arr<f64> = e.get_value();
            if m[2] < (n * n) as f64 * 0.004 { continue; }
            let l: Ref<Label> = Label::new();
            l.state.set(e.get_key());
            l.text.set(l.state.peek().name.get());
            l.x.set(m[0] / m[2]);
            l.z.set(m[1] / m[2]);
            l.weight.set(m[2] / (n * n) as f64);
            q.labels.peek().add(l.clone());
        }
        if last && half > 6000. {
            for e in reg.entries().iter() {
                let m: Arr<f64> = e.get_value();
                if m[2] < 14. { continue; }
                let l: Ref<Label> = Label::new();
                l.region.set(true);
                l.text.set(e.get_key());
                l.x.set(m[0] / m[2]);
                l.z.set(m[1] / m[2]);
                l.weight.set(m[2] / 900.);
                q.labels.peek().add(l.clone());
            }
        }
        q.labels.peek().sort(|a: &Ref<Label>, b: &Ref<Label>| if a.region.get() != b.region.get() { if a.region.get() { 1 } else { -1 } } else { compare(b.weight.get(), a.weight.get()) });
        if last && half < 4600. {
            let g: Ref<Gen> = w.gen_();
            let C: i32 = g.spacing();
            {
                let mut i: i32 = ((cx - half) / C as f64).floor() as i32;
                while i as f64 <= (cx + half) / C as f64 {
                    {
                        let mut j: i32 = ((cz - half) / C as f64).floor() as i32;
                        while j as f64 <= (cz + half) / C as f64 {
                            'c1: {
                                if !known.is_null() {
                                    let mut near: bool = false;
                                    {
                                        let mut a: i32 = 0;
                                        while a <= C && !near {
                                            {
                                                let mut b: i32 = 0;
                                                while b <= C && !near {
                                                    near = known.contains(&Atlas::cell((i * C + a) as f64, (j * C + b) as f64));
                                                    b += Atlas::KNOWN;
                                                }
                                            }
                                            a += Atlas::KNOWN;
                                        }
                                    }
                                    if !near { break 'c1; }
                                }
                                let v: Ref<town::Site> = g.site(i, j);
                                if !v.is_null() && (known.is_null() || known.contains(&Atlas::cell(v.x.get() as f64,
                                    v.z.get() as f64))) { q.towns.peek().add(v.clone()); }
                            }
                            j += 1;
                        }
                    }
                    i += 1;
                }
            }
        }
        q
    }
}

/// A name on the map. size grows with importance; region names (continents and seas) are written wide.
#[derive(Default)]
#[repr(C)]
pub struct Label {
    pub text: Var<Str>,
    pub x: Var<f64>,
    pub z: Var<f64>,
    pub weight: Var<f64>,
    pub region: Var<bool>,
    pub state: Var<Ref<planet::State>>,
}
impl rt::Obj for Label {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 137, name: "hp.Atlas$Label", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.state, to); }
}
#[allow(dead_code)]
impl Label {
    pub fn new() -> Ref<Label> {
        let it = Ref::<Label>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

#[derive(Default)]
#[repr(C)]
pub struct Done {
    pub pix: Var<Arr<i32>>,
    pub n: Var<i32>,
    pub x: Var<f64>,
    pub z: Var<f64>,
    pub span: Var<f64>,
    pub labels: Var<List<Ref<Label>>>,
    pub towns: Var<List<Ref<town::Site>>>,
    pub known: Var<i32>,
}
impl rt::Obj for Done {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 138, name: "hp.Atlas$Done", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.pix, to);
        rt::cycles::see(&self.labels, to);
        rt::cycles::see(&self.towns, to);
    }
}
#[allow(dead_code)]
impl Done {
    pub fn new() -> Ref<Done> {
        let it = Ref::<Done>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

