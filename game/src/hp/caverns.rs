#[allow(unused_imports)]
use crate::prelude::*;

/// The map of everything under the ground. It draws itself: wherever the hero walks below the surface, the floors that can
/// be reached from there are noted down, metre by metre. Caves lie above each other, so notes are kept in layers.
#[derive(Default)]
#[repr(C)]
pub struct Caverns {
    /// Chunk and layer to 32 by 32 floors: height above the bottom of the world times 8, plus what kind of floor.
    pub notes: Fin<Map<i64, Arr<i16>>>,
    pub g: Fin<Ref<Game>>,
    pub tex: Fin<i32>,
    /// What the picture shows: middle, half width and height.
    pub x: Var<f64>,
    pub z: Var<f64>,
    pub y: Var<f64>,
    pub span: Var<f64>,
    pub want_x: Var<f64>,
    pub want_z: Var<f64>,
    pub want_y: Var<f64>,
    pub want_span: Var<f64>,
    pub want_news: Var<i32>,
    pub news: Vol<i32>,
    pub ready: Vol<Arr<i32>>,
    pub next: Var<Arr<f64>>,
    pub busy: Vol<bool>,
    pub t: Var<f64>,
    pub last_x: Var<f64>,
    pub last_y: Var<f64>,
    pub last_z: Var<f64>,
    /// The hero is below the surface now.
    pub deep: Var<bool>,
    pub floors: Var<i32>,
    pub col: Fin<Ref<gen_::Col>>,
    pub queue: Fin<Arr<i32>>,
    pub at: Fin<Arr<i32>>,
}
impl rt::Obj for Caverns {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 157, name: "hp.Caverns", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.notes, to);
        rt::cycles::see(&self.g, to);
        self.ready.see(to);
        rt::cycles::see(&self.next, to);
        rt::cycles::see(&self.col, to);
        rt::cycles::see(&self.queue, to);
        rt::cycles::see(&self.at, to);
    }
}
#[allow(dead_code)]
impl Caverns {
    pub const N: i32 = 512;
    pub const LAYER: i32 = 16;
    pub const ROCK: i32 = 1;
    pub const POND: i32 = 2;
    pub const FIRE: i32 = 3;
    pub const OPEN: i32 = 4;
    pub const BUILT: i32 = 5;
    pub const SHINY: i32 = 6;
    pub const REACH: i32 = 30;
    pub const side: i32 = Caverns::REACH * 2 + 1;
    pub fn new(g: &Ref<Game>) -> Ref<Caverns> {
        let it = Ref::<Caverns>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        Fin::init(&self.notes, Map::new());
        self.want_x.set(1e18);
        self.last_x.set(1e9);
        Fin::init(&self.col, gen_::Col::new());
        Fin::init(&self.queue, Arr::<i32>::new(Caverns::side * Caverns::side));
        Fin::init(&self.at, Arr::<i32>::new(Caverns::side * Caverns::side));
        Fin::init(&self.g, g.clone());
        Fin::init(&self.tex, Gpu::tex(glc::GL_RGBA8, Caverns::N, Caverns::N, 1, glc::GL_LINEAR, glc::GL_CLAMP_TO_EDGE));
    }
    pub fn clear(&self) {
        self.notes.clear();
        self.floors.set(0);
        self.news.add(1);
        self.deep.set(false);
        self.want_x.set(1e18);
        self.span.set(0.);
        self.last_x.set(1e9);
        self.ready.set(Arr::NULL);
    }
    /// Square metres known so far.
    pub fn size(&self) -> i32 { self.floors.get() }
    pub fn key(cx: i32, cz: i32, l: i32) -> i64 { (cx as i64 & 0xffffff) << 32 | (cz as i64 & 0xffffff) << 8 | (l & 255) as i64 }
    // ------------------------------------------------------------ taking notes
    pub fn update(&self, dt: f64) {
        self.t.sub(dt);
        if self.t.get() > 0. { return; }
        self.t.set(0.4);
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        if !self.g.world.peek().ready(a.m.x(), a.m.z()) { return; }
        let c: Ref<gen_::Col> = self.col.clone();
        self.g.world.peek().main.column(a.m.x(), a.m.z(), &c);
        self.deep.set(a.m.y() < c.h.get() - 5. && self.g.world.peek().light(a.m.x(), a.m.y() + 1., a.m.z())[0] < 0.85 || self.g.delve.holds(a.m.x(), a.m.y()
            + 1., a.m.z()));
        if !self.deep.get() || (a.m.x() - self.last_x.get()).abs() + (a.m.y() - self.last_y.get()).abs() + (a.m.z() - self.last_z.get()).abs() < 2.5 { return; }
        self.last_x.set(a.m.x());
        self.last_y.set(a.m.y());
        self.last_z.set(a.m.z());
        self.walk(a.m.x().floor() as i32, (a.m.y() + 0.3).floor() as i32, a.m.z().floor() as i32);
    }
    pub fn air(&self, X: i32, Y: i32, Z: i32) -> bool {
        let id: i32 = self.g.world.peek().id(X, Y, Z);
        !Blocks::st().SOLID[id] && id != Blocks::WATER && id != Blocks::LAVA
    }
    /// Goes from the hero's feet to every floor that can be walked to, and writes them all down.
    pub fn walk(&self, X: i32, Y: i32, Z: i32) {
        self.at.fill(0);
        let mut n: i32 = 0;
        let mut q: i32 = 0;
        let m: i32 = Caverns::REACH + Caverns::REACH * Caverns::side;
        self.at.set(m, Y);
        self.queue.set(rt::num::inc(&mut n), m);
        let mut found: i32 = 0;
        while q < n {
            let k: i32 = self.queue[rt::num::inc(&mut q)];
            let i: i32 = k % Caverns::side;
            let j: i32 = k / Caverns::side;
            let y: i32 = self.at[k];
            let wx: i32 = X + i - Caverns::REACH;
            let wz: i32 = Z + j - Caverns::REACH;
            let mut f: i32 = y;
            while f > y - 5 && f > 1 && self.air(wx, f - 1, wz) { f -= 1; }
            let under: i32 = self.g.world.peek().id(wx, f - 1, wz);
            let mut kind: i32 = if under == Blocks::WATER { Caverns::POND } else if under == Blocks::LAVA { Caverns::FIRE } else if under >= Blocks::P_OAK
                && under <= Blocks::COBBLE || Props::is(under) { Caverns::BUILT } else if under >= Blocks::COAL && under <= Blocks::CRYSTAL_PINK
                || under == Blocks::COMB || under == Blocks::HOARD { Caverns::SHINY } else { Caverns::ROCK };
            if f > y - 5 {
                let s: Arr<i16> = self.notes.get(&Caverns::key(wx >> 5, wz >> 5, f / Caverns::LAYER));
                let old: i32 = if s.is_null() { 0 } else { s[wx & 31 | (wz & 31) << 5] as i32 & 0xffff };
                if old >> 3 == f { kind = if old & 7 == Caverns::OPEN { Caverns::OPEN } else { kind }; } else if self.g.world.peek().light(wx as f64 + 0.5,
                    f as f64 + 0.7, wz as f64 + 0.5)[0] > 0.8 { kind = Caverns::OPEN; }
                if self.note(wx, f, wz, kind) { found += 1; }
            }
            if kind == Caverns::OPEN { continue; }
            for d in 0..4 {
                let a: i32 = i + (if d == 0 { 1 } else if d == 1 { -1 } else { 0 });
                let b: i32 = j + (if d == 2 { 1 } else if d == 3 { -1 } else { 0 });
                if a < 0 || b < 0 || a >= Caverns::side || b >= Caverns::side || self.at[a + b * Caverns::side] != 0
                    || (a - Caverns::REACH) * (a - Caverns::REACH) + (b - Caverns::REACH) * (b - Caverns::REACH) > Caverns::REACH * Caverns::REACH { continue; }
                let ax: i32 = X + a - Caverns::REACH;
                let az: i32 = Z + b - Caverns::REACH;
                for up in 0..=2 {
                    if self.air(ax, f + up, az) && self.air(ax, f + up + 1, az) {
                        self.at.set(a + b * Caverns::side, f + up);
                        self.queue.set(rt::num::inc(&mut n), a + b * Caverns::side);
                        break;
                    }
                }
            }
        }
        if found > 0 {
            self.floors.add(found);
            self.news.add(1);
            if self.floors.get() > 300 { self.g.goal(&s!("depths")); }
        }
    }
    pub fn note(&self, X: i32, Y: i32, Z: i32, kind: i32) -> bool {
        let s: Arr<i16> = self.notes.compute_if_absent(Caverns::key(X >> 5, Z >> 5, Y / Caverns::LAYER), |&k: &i64| {
            let k = Some(k);
            Arr::<i16>::new(1024)
        });
        let i: i32 = X & 31 | (Z & 31) << 5;
        let fresh: bool = s[i] as i32 == 0;
        s.set(i, (Y << 3 | kind) as i16);
        fresh
    }
    // ------------------------------------------------------------ the picture
    /// Asks for the caves around a place, seen from a height. Cheap to call every frame.
    pub fn want(&self, cx: f64, cz: f64, half: f64, cy: f64) {
        let p: Arr<i32> = self.ready.get();
        if !p.is_null() {
            self.ready.set(Arr::NULL);
            let b: Buf = Buf::new_big(Caverns::N * Caverns::N * 4);
            for c in p.iter() { b.put((c >> 16) as i8).put((c >> 8) as i8).put(c as i8).put(255_i32 as i8); }
            b.flip();
            Gl::gl_texture_sub_image2_d(self.tex.get(), 0, 0, 0, Caverns::N, Caverns::N, glc::GL_RGBA, glc::GL_UNSIGNED_BYTE, &b);
            self.x.set(self.next.peek()[0]);
            self.z.set(self.next.peek()[1]);
            self.span.set(self.next.peek()[2]);
            self.y.set(self.next.peek()[3]);
            self.busy.set(false);
        }
        if self.busy.get() || half == self.want_span.get() && (cx - self.want_x.get()).abs() < half * 0.2 && (cz - self.want_z.get()).abs() < half * 0.2
            && (cy - self.want_y.get()).abs() < 3. && self.news.get() == self.want_news.get() { return; }
        self.busy.set(true);
        self.want_x.set(cx);
        self.want_z.set(cz);
        self.want_span.set(half);
        self.want_y.set(cy);
        self.want_news.set(self.news.get());
        let h: f64 = half * 1.35;
        self.next.set(arr![cx, cz, h, cy]);
        self.g.world.peek().jobs.submit(6, &{
            let this = me(self);
            fun!(move || {
                {
                    let end = attempt(|| -> Flow<()> {
                        this.ready.set(this.paint(cx, cz, h, cy));
                        #[allow(unreachable_code)] Flow::On
                    });
                    match end {
                        Ok(Flow::On) => {}
                        #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                        Err(e) => {
                            this.busy.set(false);
                            e.clone().throw();
                        }
                    }
                }
            })
        });
    }
    /// The floor nearest to a height at a place, or 0.
    pub fn floor(&self, X: i32, Z: i32, cy: f64, last: &Arr<i64>, found: &Arr<Arr<i16>>) -> i32 {
        let cx: i32 = X >> 5;
        let cz: i32 = Z >> 5;
        let k: i64 = Caverns::key(cx, cz, 0);
        if last[0] != k {
            last.set(0, k);
            for l in 0..found.len() { found.set(l, self.notes.get(&(k | l as i64))); }
        }
        let mut best: i32 = 0;
        let mut bd: f64 = 1e9;
        let i: i32 = X & 31 | (Z & 31) << 5;
        for s in found.slice() {
            if !s.is_null() && s[i] as i32 != 0 {
                let v: i32 = s[i] as i32 & 0xffff;
                let d: f64 = ((v >> 3) as f64 - cy).abs();
                if d < bd {
                    bd = d;
                    best = v;
                }
            }
        }
        best
    }
    pub fn paint(&self, cx: f64, cz: f64, half: f64, cy: f64) -> Arr<i32> {
        let p: Arr<i32> = Arr::<i32>::new(Caverns::N * Caverns::N);
        let f: Arr<i32> = Arr::<i32>::new(Caverns::N * Caverns::N);
        let last: Arr<i64> = arr![-1];
        let found: Arr<Arr<i16>> = Arr::<Arr<i16>>::new(Blocks::H / Caverns::LAYER + 1);
        let px: f64 = half * 2. / Caverns::N as f64;
        for j in 0..Caverns::N {
            for i in 0..Caverns::N {
                f.set(i + j * Caverns::N, self.floor((cx - half + (i as f64 + 0.5) * px).floor() as i32, (cz - half + (j as f64 + 0.5) * px).floor() as i32,
                    cy, &last, &found));
            }
        }
        let e: i32 = max(1, round(1.2 / px) as i32);
        for j in 0_i32..Caverns::N {
            for i in 0_i32..Caverns::N {
                let v: i32 = f[i + j * Caverns::N];
                let mut r: f64 = Default::default();
                let mut gr: f64 = Default::default();
                let mut b: f64 = Default::default();
                if v == 0 {
                    let mut wall: bool = false;
                    {
                        let mut d: i32 = 1;
                        while d <= e && !wall {
                            wall = i + d < Caverns::N && f[i + d + j * Caverns::N] != 0 || i >= d && f[i - d + j * Caverns::N] != 0 || j + d < Caverns::N
                                && f[i + (j + d) * Caverns::N] != 0 || j >= d && f[i + (j - d) * Caverns::N] != 0;
                            d += 1;
                        }
                    }
                    let n: f64 = ((i / 6 + j / 6 & 1) * 2) as f64;
                    r = if wall { 196. } else { 19. + n };
                    gr = if wall { 166. } else { 25. + n };
                    b = if wall { 112. } else { 32. + n };
                } else {
                    let dy: f64 = (v >> 3) as f64 - cy;
                    let k: f64 = max(-1., min(1., dy / 34.));
                    let far: f64 = max(0.34, 1. - max(0., dy.abs() - 7.) / 40.);
                    r = if k < 0. { 104. + 62. * k } else { 104. + 110. * k };
                    gr = if k < 0. { 98. + 38. * k } else { 98. + 88. * k };
                    b = if k < 0. { 104. + 34. * k } else { 104. + 26. * k };
                    match v & 7 {
                        Caverns::POND => {
                            r = 52.;
                            gr = 128.;
                            b = 186.;
                        }
                        Caverns::FIRE => {
                            r = 236.;
                            gr = 104.;
                            b = 36.;
                        }
                        Caverns::OPEN => {
                            r = 150.;
                            gr = 196.;
                            b = 120.;
                        }
                        Caverns::BUILT => {
                            r = r * 0.8 + 46.;
                            gr = gr * 0.8 + 30.;
                            b = b * 0.8 + 14.;
                        }
                        Caverns::SHINY => {
                            r = r * 0.7 + 46.;
                            gr = gr * 0.7 + 66.;
                            b = b * 0.7 + 72.;
                        }
                        _ => {}
                    }
                    let o: i32 = if i > 0 && j > 0 { f[i - 1 + (j - 1) * Caverns::N] } else { v };
                    let s: f64 = if o == 0 { 0.62 } else { 1. + max(-0.3, min(0.3, ((v >> 3) - (o >> 3)) as f64 * 0.11)) };
                    r *= s * far;
                    gr *= s * far;
                    b *= s * far;
                }
                p.set(i + j * Caverns::N, (max(0., min(255., r)) as i32) << 16 | (max(0., min(255., gr)) as i32) << 8 | max(0., min(255., b)) as i32);
            }
        }
        p
    }
    /// Draws a part of the picture into a box: middle and half width in metres.
    pub fn show(&self, u: &Ref<Ui>, bx: f32, by: f32, s: f32, rad: f32, cx: f64, cz: f64, half: f64) {
        if self.span.get() <= 0. {
            u.rect(bx, by, s, s, rad, 0xff141a20_u32 as i32);
            return;
        }
        let w: f64 = 2. * self.span.get();
        u.cave(bx, by, s, s, rad, ((cx - half - self.x.get() + self.span.get()) / w) as f32, ((cz - half - self.z.get() + self.span.get()) / w) as f32, ((cx
            + half - self.x.get() + self.span.get()) / w) as f32, ((cz + half - self.z.get() + self.span.get()) / w) as f32, 0xffffffff_u32 as i32);
    }
    /// Height of the floor at a place that is on the map, or -1.
    pub fn known(&self, X: f64, Z: f64, cy: f64) -> f64 {
        let v: i32 = self.floor(X.floor() as i32, Z.floor() as i32, cy, &arr![-1], &Arr::<Arr<i16>>::new(Blocks::H / Caverns::LAYER + 1));
        (if v == 0 { -1 } else { v >> 3 }) as f64
    }
    pub fn write(&self, o: &Output) {
        o.write_int(self.notes.size());
        for e in self.notes.entries().iter() {
            o.write_long(e.get_key());
            for s in e.get_value().iter() { o.write_short(s as i32); }
        }
    }
    pub fn read(&self, i: &Input) {
        self.clear();
        let n: i32 = i.read_int();
        for k in 0..n {
            let q: i64 = i.read_long();
            let s: Arr<i16> = Arr::<i16>::new(1024);
            for j in 0..1024 {
                if s.put(j, i.read_short()) as i32 != 0 { self.floors.add(1); }
            }
            self.notes.put_quiet(q, s.clone());
        }
    }
}

