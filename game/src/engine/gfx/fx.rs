#[allow(unused_imports)]
use crate::prelude::*;

/// Particles, ribbons and glowing guides. Positions are world coordinates.
#[derive(Default)]
#[repr(C)]
pub struct Fx {
    pub solid: Var<Fun<dyn Fn(f64, f64, f64) -> bool>>,
    pub layer: Fin<Arr<i32>>,
    pub sheets: Var<i32>,
    pub tex: Var<i32>,
    pub instead: Fin<Arr<i32>>,
    pub ps: Fin<List<Ref<P>>>,
    pub buf: Fin<Ref<gpu::Stream>>,
    pub b: Var<Buf>,
    pub n: Var<i32>,
    /// A second list for what adds its light to the picture (flames, lightning): drawn after the rest.
    pub buf_add: Fin<Ref<gpu::Stream>>,
    pub b_add: Var<Buf>,
    pub n_add: Var<i32>,
    /// By texture layer: does it add its light?
    pub adds: Fin<Arr<bool>>,
    pub cam: Var<Ref<Camera>>,
    pub r: Fin<Random>,
    pub rt: Var<Arr<f64>>,
    pub up: Var<Arr<f64>>,
    /// Which way the wind blows, in blocks per second.
    pub wind_x: Var<f64>,
    pub wind_z: Var<f64>,
    /// Warm air climbs fast at first and slower later; the higher it is, the more the wind has it. A puff only gets wider as far as it has climbed.
    pub clock: Var<f64>,
}
impl rt::Obj for Fx {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 94, name: "engine.gfx.Fx", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.layer, to);
        rt::cycles::see(&self.instead, to);
        rt::cycles::see(&self.ps, to);
        rt::cycles::see(&self.buf, to);
        rt::cycles::see(&self.b, to);
        rt::cycles::see(&self.buf_add, to);
        rt::cycles::see(&self.b_add, to);
        rt::cycles::see(&self.adds, to);
        rt::cycles::see(&self.cam, to);
        rt::cycles::see(&self.r, to);
        rt::cycles::see(&self.rt, to);
        rt::cycles::see(&self.up, to);
    }
}
/// What all of `Fx` share.
#[derive(Default)]
pub struct FxStatics { pub SHEETS: Fin<Arr<Ref<Sheet>>>, }
static FX_STATICS: rt::shared::Statics<FxStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Fx {
    pub const PUFF: i32 = 0;
    pub const SPARK: i32 = 1;
    pub const LEAF: i32 = 2;
    pub const CHUNK: i32 = 3;
    pub const RIBBON: i32 = 4;
    pub const RING: i32 = 5;
    pub const GHOST: i32 = 6;
    pub const STAR: i32 = 7;
    pub const SMOKE: i32 = 8;
    pub const DROP: i32 = 9;
    /// Mist and drops thrown up by falling water, painted for it.
    pub const SPRAY: i32 = 10;
    pub const DROPS: i32 = 11;
    pub const PAINTED: i32 = 16;
    /// Room for quads that add light.
    const ADDED: i32 = 6000 * 6;
    /// A spell picture is a sheet of 4 by 4 frames. Each takes four texture layers of 2 by 2 frames, so a frame keeps half a layer's sharpness.
    pub const FRAMES: i32 = 16;
    const PARTS: i32 = 4;
    #[inline]
    pub fn st() -> &'static FxStatics { FX_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static FxStatics) {
        Fin::init(&st.SHEETS, arr![Sheet::new(&s!("Slash"), 2, false, false, 1.), Sheet::new(&s!("Hit"), 2, false, false, 1.), Sheet::new(&s!("Fire"), 4, true,
            true, 3.2), Sheet::new(&s!("Smoke"), 2, false, false, 1.25), Sheet::new(&s!("Dust"), 2, false, false, 1.3), Sheet::new(&s!("Spark"), 2, false,
            false, 1.7), Sheet::new(&s!("Magic Glow"), 2, false, false, 1.6), Sheet::new(&s!("Magic Star"), 2, false, false, 1.5), Sheet::new(&s!("Splash"), 4,
            true, false, 1.), Sheet::new(&s!("Mist"), 2, false, false, 1.4), Sheet::new(&s!("Leaves"), 2, false, true, 1.5), Sheet::new(&s!("Blood"), 2, false,
            false, 2.), Sheet::new(&s!("Magic Circle"), 1, false, false, 1.), Sheet::new(&s!("Shockwave"), 1, false, false, 1.), Sheet::new(&s!("Lightning"),
            2, false, false, 1.), Sheet::new(&s!("Frost"), 2, false, false, 2.), Sheet::new(&s!("Poison"), 2, false, false, 2.6), Sheet::new(&s!("Shadow"), 2,
            false, false, 2.2), Sheet::new(&s!("Heal"), 2, false, false, 2.), Sheet::new(&s!("Explosion"), 4, true, true, 1.), Sheet::new(&s!("Arrow Trail"),
            1, false, false, 1.), Sheet::new(&s!("Stun"), 2, false, false, 1.6), Sheet::new(&s!("Block"), 2, false, false, 1.),
            Sheet::new(&s!("Dragon Breath"), 4, true, true, 1.), Sheet::new(&s!("Raindrop"), 2, false, false, 1.), Sheet::new(&s!("Rain Ring"), 2, false,
            false, 1.), Sheet::new(&s!("Snowflake"), 2, false, false, 1.), Sheet::new(&s!("Firefly"), 2, false, false, 2.4), Sheet::new(&s!("Petals"), 2,
            false, true, 1.5), Sheet::new(&s!("Pollen"), 2, false, false, 1.6), Sheet::new(&s!("Butterfly"), 2, true, true, 1.), Sheet::new(&s!("Foam"), 2,
            false, false, 1.), Sheet::new(&s!("Sun Ray"), 1, false, false, 1.), Sheet::new(&s!("Bubbles"), 2, false, false, 1.6), Sheet::new(&s!("Level Up"),
            4, true, false, 1.), Sheet::new(&s!("Loot Beam"), 1, false, false, 1.), Sheet::new(&s!("Loot Glow"), 1, false, false, 1.),
            Sheet::new(&s!("Gem Glint"), 2, false, false, 1.6), Sheet::new(&s!("Teleport"), 4, true, false, 1.), Sheet::new(&s!("Heart"), 2, false, false,
            1.6), Sheet::new(&s!("Sleep"), 2, false, false, 1.6), Sheet::new(&s!("Music Note"), 2, false, false, 1.6),
                // the spell pictures: one each, true adds light, true again is loaded white to take any colour
                Sheet::vfx(&s!("fire_plume"), true, false), Sheet::vfx(&s!("fire_slash"), true, false), Sheet::vfx(&s!("fire_burst"), true, false),
                Sheet::vfx(&s!("fire_embers"), true, false), Sheet::vfx(&s!("fire_burst white"), true, true), Sheet::vfx(&s!("lightning_bolt"),
                true, false), Sheet::vfx(&s!("lightning_arc"), true, false), Sheet::vfx(&s!("lightning_ring"), true, false),
                Sheet::vfx(&s!("lightning_orb"), true, false), Sheet::vfx(&s!("lightning_arc white"), true, true),
                Sheet::vfx(&s!("lightning_orb white"), true, true), Sheet::vfx(&s!("wind_tornado"), false, false), Sheet::vfx(&s!("wind_slash"),
                false, false), Sheet::vfx(&s!("wind_ribbon"), false, false), Sheet::vfx(&s!("wind_ring"), false, false),
                Sheet::vfx(&s!("ice_shatter"), false, false), Sheet::vfx(&s!("healing_spiral"), true, false), Sheet::vfx(&s!("arcane_circle"),
                true, true), Sheet::vfx(&s!("void_burst"), false, false), Sheet::vfx(&s!("fire_orb"), true, false),
                // what flying spells trail behind them; those named white add their light
                Sheet::vfx(&s!("trail_smoke"), false, true), Sheet::vfx(&s!("trail_wisp"), false, true), Sheet::vfx(&s!("trail_wisp white"), true, true),
                Sheet::vfx(&s!("trail_flame white"), true, true)]);
    }
    pub fn new() -> Ref<Fx> {
        let it = Ref::<Fx>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        Fin::init(&self.layer, Arr::<i32>::new(Fx::st().SHEETS.len()));
        Fin::init(&self.instead, arr![0, 1, 2, 3, 4, 5, 6, 7, 8]);
        Fin::init(&self.ps, List::new());
        Fin::init(&self.buf, gpu::Stream::new(24 * 6 * 24000));
        self.b.set(self.buf.next());
        Fin::init(&self.buf_add, gpu::Stream::new(24 * Fx::ADDED as i64));
        self.b_add.set(self.buf_add.next());
        // by layer; an animated sheet takes several
        Fin::init(&self.adds, Arr::<bool>::new(Fx::st().SHEETS.len() * Fx::PARTS));
        Fin::init(&self.r, Random::new(5));
        self.rt.set(Arr::<f64>::new(3));
        self.up.set(Arr::<f64>::new(3));
        self.wind_x.set(1.1);
        self.wind_z.set(0.5);
    }
    /// Loads the pictures that are there.
    pub fn paint(&self) {
        let all: Map<Str, Path> = Pictures::list(&arr![rt::text::setting_or(&s!("engine.effects"), &s!("effects"))]);
        let l: List<Ref<pictures::Img>> = List::new();
        let S: i32 = 512;
        for i in 0..Fx::st().SHEETS.len() {
            self.layer.set(i, -1);
            let p: Path = all.get(&Pictures::key(&Fx::st().SHEETS[i].name.replace_all(&s!(" white$"), &s!(""))));
            if p.is_null() { continue; }
            let a: Ref<pictures::Img> = Pictures::load(&p);
            if a.is_null() { continue; }
            self.layer.set(i, l.size());
            for _ in 0..if Fx::st().SHEETS[i].spell { Fx::PARTS } else { 1 } {
                self.adds.set(l.size(), Fx::st().SHEETS[i].add);
                l.add(a.clone());
            }
        }
        let base: Arr<Str> = arr![s!("Dust"), s!("Spark"), s!("Leaves"), s!(""), s!(""), s!("Shockwave"), s!(""), s!("Magic Star"), s!("Smoke")];
        for i in 0..9 { self.instead.set(i, i); }
        if l.is_empty() { return; }
        self.tex.set(Gpu::tex3(glc::GL_TEXTURE_2D_ARRAY, glc::GL_RGBA8, S, S, l.size(), 7, glc::GL_LINEAR, glc::GL_CLAMP_TO_EDGE));
        self.sheets.set(l.size());
        for i in 0..9 { self.instead.set(i, self.or(&base[i], i)); }
        {
            let mut i: i32 = 0;
            let mut k: i32 = 0;
            while i < Fx::st().SHEETS.len() {
                for part in 0..if self.layer[i] < 0 { 0 } else if Fx::st().SHEETS[i].spell { Fx::PARTS } else { 1 } {
                    let a: Ref<pictures::Img> = l.get(k);
                    let spell: bool = Fx::st().SHEETS[i].spell;
                    let mut clear: bool = false;
                    {
                        let mut j: i32 = 0;
                        while j < a.p.len() {
                            if ((a.p[j] as u32 >> 24) as i32) < 128 {
                                clear = true;
                                break;
                            }
                            j += 97;
                        }
                    }
                    let n: i32 = Fx::st().SHEETS[i].cells;
                    let cell: i32 = S / n;
                    let o: Buf = Buf::new(S * S * 4);
                    for y in 0..S {
                        for x in 0..S {
                            let mut r: i64 = 0;
                            let mut g: i64 = 0;
                            let mut b: i64 = 0;
                            let mut m: i64 = 0;
                            let mut c: i64 = 0;
                            // where this pixel comes from: the whole picture, or its place in one of the frames of the sheet
                            let (left, top_, w_, h_, px, py, side) = if spell {
                                let half: i32 = S / 2;
                                let f: i32 = part * Fx::PARTS + y / half * 2 + x / half;
                                (f % 4 * (a.w.get() / 4), f / 4 * (a.h.get() / 4), a.w.get() / 4, a.h.get() / 4, x % half, y % half, half)
                            } else { (0, 0, a.w.get(), a.h.get(), x, y, S) };
                            let x0: i32 = left + px * w_ / side;
                            let x1: i32 = rt::names::max(x0 + 1, left + (px + 1) * w_ / side);
                            let y0: i32 = top_ + py * h_ / side;
                            let y1: i32 = rt::names::max(y0 + 1, top_ + (py + 1) * h_ / side);
                            for v in y0..y1 {
                                for u in x0..x1 {
                                    let q: i32 = a.p[u + v * a.w.get()];
                                    let R: i32 = q >> 16 & 255;
                                    let G: i32 = q >> 8 & 255;
                                    let B: i32 = q & 255;
                                    let A: i32 = (q as u32 >> 24) as i32;
                                    let top: i32 = rt::names::max(R, rt::names::max(G, B));
                                    let w: i32 = if clear { A } else if top < 10 { 0 } else { (top - 10) * 255 / 245 };
                                    r += if clear { R as i64 * w as i64 } else if top == 0 { 0 } else { 255 * R as i64 / top as i64 * w as i64 };
                                    g += if clear { G as i64 * w as i64 } else if top == 0 { 0 } else { 255 * G as i64 / top as i64 * w as i64 };
                                    b += if clear { B as i64 * w as i64 } else if top == 0 { 0 } else { 255 * B as i64 / top as i64 * w as i64 };
                                    m += w as i64;
                                    c += 1;
                                }
                            }
                            // nothing reaches into the square next to it
                            let ex: i32 = min(x % cell, cell - 1 - x % cell);
                            let ey: i32 = min(y % cell, cell - 1 - y % cell);
                            let mut rim: f64 = min(1., min(ex, ey) as f64 / (cell as f64 * 0.05));
                            // the spell pictures come trimmed, with room of their own round them
                            if n == 1 && Fx::st().SHEETS[i].name.equals(&s!("Loot Beam")) || Fx::st().SHEETS[i].spell { rim = 1.; }
                            if m == 0 { o.put_int(0x00ffffff); } else {
                                let (mut R, mut G, mut B) = (r / m, g / m, b / m);
                                if Fx::st().SHEETS[i].white {
                                    let light: i64 = min(255., (R as f64 * 0.3 + G as f64 * 0.59 + B as f64 * 0.11) * 1.4) as i64;
                                    R = light;
                                    G = light;
                                    B = light;
                                }
                                o.put(R as i8).put(G as i8).put(B as i8).put(((m / c) as f64 * rim) as i32 as i8);
                            }
                        }
                    }
                    o.flip();
                    Gl::gl_texture_sub_image3_d(self.tex.get(), 0, 0, 0, k, S, S, 1, glc::GL_RGBA, glc::GL_UNSIGNED_BYTE, &o);
                    ();
                    k += 1;
                }
                i += 1;
            }
        }
        Gl::gl_generate_texture_mipmap(self.tex.get());
        Log::info(&cat!(l.size(), " painted effects in use"));
    }
    /// The painted effect with this name if there is a picture of it, otherwise the plain kind.
    pub fn or(&self, name: &Str, kind: i32) -> i32 {
        for i in 0..Fx::st().SHEETS.len() {
            if Fx::st().SHEETS[i].name.equals(name) { return if self.tex.get() > 0 && self.layer[i] >= 0 { Fx::PAINTED + i } else { kind }; }
        }
        kind
    }
    pub fn has(&self, name: &Str) -> bool { self.or(name, -1) >= 0 }
    /// A painted effect on a plane of its own: x and y point to the right and the upper edge of the picture, half its size long.
    pub fn plane(&self, name: &Str, x: f64, y: f64, z: f64, right: &Arr<f64>, top: &Arr<f64>, life: f64, argb: i32, glow: f64) {
        let k: i32 = self.or(name, -1);
        if k < 0 { return; }
        self.add(k, x, y, z, 0., 0., 0., 1., life, argb, glow, 0., 0.);
        let p: Ref<P> = self.ps.get(self.ps.size() - 1);
        p.right.set(right.clone());
        p.top.set(top.clone());
        p.grow.set(0.);
    }
    /// A picture lying on the ground, turned by yaw.
    pub fn floor(&self, name: &Str, x: f64, y: f64, z: f64, size: f64, yaw: f64, life: f64, argb: i32, glow: f64) {
        let s: f64 = yaw.sin() * size;
        let c: f64 = yaw.cos() * size;
        self.plane(name, x, y, z, &arr![c, 0., s], &arr![-s, 0., c], life, argb, glow);
    }
    /// A picture stretched from a (its lower edge) to b (its upper edge), turned towards the eye; wide: half its width as part of the length.
    pub fn between(&self, name: &Str, a: &Arr<f64>, b: &Arr<f64>, wide: f64, life: f64, argb: i32, glow: f64) {
        let t: Arr<f64> = arr![(b[0] - a[0]) / 2., (b[1] - a[1]) / 2., (b[2] - a[2]) / 2.];
        let m: Arr<f64> = arr![a[0] + t[0], a[1] + t[1], a[2] + t[2]];
        if self.cam.peek().is_null() { return; }
        let ex: f64 = m[0] - self.cam.peek().x.get();
        let ey: f64 = m[1] - self.cam.peek().y.get();
        let ez: f64 = m[2] - self.cam.peek().z.get();
        let r: Arr<f64> = arr![t[1] * ez - t[2] * ey, t[2] * ex - t[0] * ez, t[0] * ey - t[1] * ex];
        let l: f64 = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt();
        let s: f64 = (t[0] * t[0] + t[1] * t[1] + t[2] * t[2]).sqrt() * wide;
        if l < 1e-6 { return; }
        for i in 0..3 { r.mul(i, s / l); }
        self.plane(name, m[0], m[1], m[2], &r, &t, life, argb, glow);
    }
    /// A streak that ends at a point; (dx, dy, dz) is the way it flies, the right edge of the picture is in front.
    pub fn streak(&self, name: &Str, x: f64, y: f64, z: f64, dx: f64, dy: f64, dz: f64, len: f64, wide: f64, life: f64, argb: i32, glow: f64) {
        if self.cam.peek().is_null() { return; }
        let mx: f64 = x - dx * len / 2.;
        let my: f64 = y - dy * len / 2.;
        let mz: f64 = z - dz * len / 2.;
        let ex: f64 = mx - self.cam.peek().x.get();
        let ey: f64 = my - self.cam.peek().y.get();
        let ez: f64 = mz - self.cam.peek().z.get();
        let t: Arr<f64> = arr![dy * ez - dz * ey, dz * ex - dx * ez, dx * ey - dy * ex];
        let l: f64 = (t[0] * t[0] + t[1] * t[1] + t[2] * t[2]).sqrt();
        if l < 1e-6 { return; }
        for i in 0..3 { t.mul(i, wide / l); }
        self.plane(name, mx, my, mz, &arr![dx * len / 2., dy * len / 2., dz * len / 2.], &t, life, argb, glow);
    }
    /// Gives the newest particle a push.
    pub fn push(&self, vx: f64, vy: f64, vz: f64) {
        if self.ps.is_empty() { return; }
        let p: Ref<P> = self.ps.get(self.ps.size() - 1);
        p.vx.set(vx);
        p.vy.set(vy);
        p.vz.set(vz);
    }
    /// The newest particle beats its wings instead of playing its pictures once.
    pub fn flutter(&self) {
        if !self.ps.is_empty() { self.ps.get(self.ps.size() - 1).beat.set(14.); }
    }
    /// One upright picture that always faces the eye and is not turned, for example a splash.
    pub fn upright(&self, name: &Str, x: f64, y: f64, z: f64, size: f64, life: f64, argb: i32, glow: f64) {
        let k: i32 = self.or(name, -1);
        if k < 0 { return; }
        self.add(k, x, y, z, 0., 0., 0., size, life, argb, glow, 0., 0.);
        let p: Ref<P> = self.ps.get(self.ps.size() - 1);
        p.rot.set(p.spin.put(0.));
        p.size.set(p.size0.put(size as f32));
    }
    pub fn add(&self, mut kind: i32, x: f64, y: f64, z: f64, vx: f64, vy: f64, vz: f64, mut size: f64, life: f64, argb: i32, glow: f64, grav: f64, drag: f64) {
        if self.ps.size() > 9000 { return; }
        let p: Ref<P> = P::new();
        p.plain.set(kind);
        if kind < 9 && self.instead[kind] != kind {
            kind = self.instead[kind];
            size *= Fx::st().SHEETS[kind - Fx::PAINTED].big as f64;
        } else if kind >= Fx::PAINTED { size *= Fx::st().SHEETS[kind - Fx::PAINTED].big as f64; }
        p.kind.set(kind);
        p.cell.set(self.r.next_int_below(16));
        p.x.set(x);
        p.y.set(y);
        p.z.set(z);
        p.vx.set(vx);
        p.vy.set(vy);
        p.vz.set(vz);
        p.size.set(size as f32);
        p.life.set(p.max.put(life as f32));
        p.col.set(argb);
        p.glow.set(glow as f32);
        p.grav.set(grav as f32);
        p.drag.set(drag as f32);
        p.rot.set(self.r.next_float() * 6.28);
        p.spin.set(if p.plain.get() == Fx::LEAF || kind == Fx::CHUNK { (self.r.next_float() - 0.5) * 9. } else { self.r.next_float() - 0.5 });
        p.grow.set(if p.plain.get() == Fx::PUFF || kind == Fx::SPRAY { size as f32 * 1.8 } else if kind == Fx::DROPS { size as f32 * 2.2 } else { (if p.plain.get() == Fx::RING { 5 } else { 0 }) as f32 });
        if kind == Fx::DROP || kind == Fx::DROPS || kind >= Fx::PAINTED && Fx::st().SHEETS[kind - Fx::PAINTED].name.equals(&s!("Fire")) {
            p.rot.set(0.);
            p.spin.set(0.);
        }
        p.size0.set(size as f32);
        p.y0.set(y);
        self.ps.add(p.clone());
    }
    pub fn burst(&self, kind: i32, count: i32, x: f64, y: f64, z: f64, spread: f64, speed: f64, size: f64, life: f64, argb: i32, glow: f64, grav: f64) {
        for i in 0..count {
            let a: f64 = self.r.next_double() * 6.283;
            let u: f64 = self.r.next_double() * 2. - 1.;
            let s: f64 = (1. - u * u).sqrt();
            let k: f64 = speed * (0.4 + self.r.next_double() * 0.8);
            self.add(kind, x + a.cos() * s * spread, y + u * spread, z + a.sin() * s * spread, a.cos() * s * k, u * k + speed * 0.35, a.sin() * s * k,
                size * (0.6 + self.r.next_double() * 0.8), life * (0.6 + self.r.next_double() * 0.7), argb, glow, grav, 1.4);
        }
    }
    pub fn count(&self) -> i32 { self.ps.size() }
    /// How many of this painted effect are in the air.
    pub fn shown(&self, name: &Str) -> i32 { self.shown_1(self.or(name, -1)) }
    pub fn shown_1(&self, k: i32) -> i32 {
        let mut n: i32 = 0;
        for p in self.ps.look() {
            if p.kind.get() == k { n += 1; }
        }
        n
    }
    pub fn vert(&self, x: f64, y: f64, z: f64, argb: i32, u: f64, v: f64, kind: i32, glow: f64) {
        let add: bool = kind >= Fx::PAINTED && self.adds[kind - Fx::PAINTED];
        if add { if self.n_add.get() >= Fx::ADDED { return; } } else if self.n.get() >= 24000 * 6 { return; }
        let b = if add { self.b_add.peek() } else { self.b.peek() };
        b.put_float((x - self.cam.peek().x.get()) as f32).put_float((y - self.cam.peek().y.get()) as f32).put_float((z - self.cam.peek().z.get()) as f32);
        b.put_int(argb >> 16 & 255 | argb & 0xff00 | (argb & 255) << 16 | argb & 0xff000000_u32 as i32);
        b.put_int((u * 4096.) as i32 & 0xffff | ((v * 4096.) as i32 & 0xffff) << 16);
        b.put_int(kind | min(255, (glow * 16.) as i32) << 8);
        if add { self.n_add.add(1); } else { self.n.add(1); }
    }
    /// One picture for this frame only, from its centre along the half width and half height given; u0 to u1 is the part of its width that is shown,
    /// and phase, from 0 to 1, how far its animation has got.
    /// Call between begin() and the end of the frame.
    pub fn card(&self, name: &Str, p: [f64; 3], right: [f64; 3], top: [f64; 3], argb: i32, glow: f64, u0: f64, u1: f64, phase: f64) {
        let k: i32 = self.or(name, -1);
        if k < 0 || self.cam.peek().is_null() { return; }
        let (layer, cu, cv, edge, span) = self.frame(k, phase);
        let at = |u: f64, v: f64| [p[0] + right[0] * u + top[0] * v, p[1] + right[1] * u + top[1] * v, p[2] + right[2] * u + top[2] * v];
        let q = [(at(-1., 1.), u0, 0.), (at(1., 1.), u1, 0.), (at(1., -1.), u1, 1.), (at(-1., -1.), u0, 1.)];
        for e in [0, 1, 2, 0, 2, 3] {
            let (c, u, v) = q[e];
            self.vert(c[0], c[1], c[2], argb, cu + edge + u * span, cv + edge + v * span, layer, glow);
        }
    }
    /// The layer that holds this frame of a painted effect, and where in it: a frame of an animated one is a square of its layer, taken half a texel in
    /// from its edges so that the neighbour does not show.
    fn frame(&self, k: i32, phase: f64) -> (i32, f64, f64, f64, f64) {
        let layer: i32 = Fx::PAINTED + self.layer[k - Fx::PAINTED];
        if !Fx::st().SHEETS[k - Fx::PAINTED].spell { return (layer, 0., 0., 0., 1.); }
        let f: i32 = rt::names::max(0, min(Fx::FRAMES - 1, (phase * Fx::FRAMES as f64) as i32));
        (layer + f / Fx::PARTS, (f % 2) as f64 * 0.5, (f % 4 / 2) as f64 * 0.5, 0.5 / 512., 0.5 - 1. / 512.)
    }
    /// One piece of a ribbon for this frame only, from one cross-section to the next: each is its two edges, with a colour of its own. u0 to u1 is the
    /// part of the picture's width it shows. Call between begin() and the end of the frame.
    pub fn band(&self, name: &Str, a: [[f64; 3]; 2], b: [[f64; 3]; 2], ca: i32, cb: i32, glow: f64, u0: f64, u1: f64, phase: f64) {
        let k: i32 = self.or(name, -1);
        if k < 0 || self.cam.peek().is_null() { return; }
        let (layer, cu, cv, edge, span) = self.frame(k, phase);
        let q = [(a[0], ca, u0, 0.), (b[0], cb, u1, 0.), (b[1], cb, u1, 1.), (a[1], ca, u0, 1.)];
        for e in [0, 1, 2, 0, 2, 3] {
            let (c, col, u, v) = q[e];
            self.vert(c[0], c[1], c[2], col, cu + edge + u * span, cv + edge + v * span, layer, glow);
        }
    }
    pub fn quad(&self, a: &Arr<f64>, c: &Arr<f64>, d: &Arr<f64>, e: &Arr<f64>, argb: i32, kind: i32, glow: f64) {
        self.vert(a[0], a[1], a[2], argb, 0., 0., kind, glow);
        self.vert(c[0], c[1], c[2], argb, 1., 0., kind, glow);
        self.vert(d[0], d[1], d[2], argb, 1., 1., kind, glow);
        self.vert(a[0], a[1], a[2], argb, 0., 0., kind, glow);
        self.vert(d[0], d[1], d[2], argb, 1., 1., kind, glow);
        self.vert(e[0], e[1], e[2], argb, 0., 1., kind, glow);
    }
    /// One flat face of a glowing block outline; axis 0 x, 1 y, 2 z.
    pub fn box_(&self, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64, argb: i32, glow: f64) {
        let c: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(8);
        for i in 0..8 {
            c.set(i, arr![if i & 1 != 0 { x1 } else { x0 }, if i & 2 != 0 { y1 } else { y0 }, if i & 4 != 0 { z1 } else { z0 }]);
        }
        let f: Arr<Arr<i32>> = arr![arr![0, 1, 3, 2], arr![4, 5, 7, 6], arr![0, 4, 6, 2], arr![1, 5, 7, 3], arr![0, 1, 5, 4], arr![2, 3, 7, 6]];
        for q in f.slice() { self.quad(&c[q[0]], &c[q[1]], &c[q[2]], &c[q[3]], argb, Fx::GHOST, glow); }
    }
    // A strip between two edges with fading age (1 newest).
    /// The same, bent smoothly through its points, so that a fast swing draws an arc and not a slab.
    pub fn arc(&self, p: &List<Arr<f64>>, argb: i32, glow: f64) {
        let n: i32 = p.size();
        if n < 2 { return; }
        let k: i32 = if n > 12 { 2 } else if n > 5 { 4 } else { 7 };
        let o: List<Arr<f64>> = List::new();
        for i in 0..n - 1 {
            let a: Arr<f64> = p.get(rt::names::max(0, i - 1));
            let b: Arr<f64> = p.get(i);
            let c: Arr<f64> = p.get(i + 1);
            let d: Arr<f64> = p.get(min(n - 1, i + 2));
            for j in 0..k {
                let t: f64 = j as f64 / k as f64;
                let t2: f64 = t * t;
                let t3: f64 = t2 * t;
                let q: Arr<f64> = Arr::<f64>::new(7);
                for e in 0..6 {
                    q.set(e, 0.5 * (2. * b[e] + (c[e] - a[e]) * t + (2. * a[e] - 5. * b[e] + 4. * c[e] - d[e]) * t2 + (3. * b[e] - a[e] - 3. * c[e]
                        + d[e]) * t3));
                }
                q.set(6, b[6] + (c[6] - b[6]) * t);
                o.add(q.clone());
            }
        }
        o.add(p.get(n - 1));
        self.ribbon(&o, argb, glow);
    }
    pub fn ribbon(&self, pts: &List<Arr<f64>>, argb: i32, glow: f64) {
        {
            let mut i: i32 = 1;
            while i < pts.size() {
                let a: Arr<f64> = pts.get(i - 1);
                let c: Arr<f64> = pts.get(i);
                let v0: f64 = a[6];
                let v1: f64 = c[6];
                self.vert(a[0], a[1], a[2], argb, 0.02, v0, Fx::RIBBON, glow);
                self.vert(a[3], a[4], a[5], argb, 0.98, v0, Fx::RIBBON, glow);
                self.vert(c[3], c[4], c[5], argb, 0.98, v1, Fx::RIBBON, glow);
                self.vert(a[0], a[1], a[2], argb, 0.02, v0, Fx::RIBBON, glow);
                self.vert(c[3], c[4], c[5], argb, 0.98, v1, Fx::RIBBON, glow);
                self.vert(c[0], c[1], c[2], argb, 0.02, v1, Fx::RIBBON, glow);
                i += 1;
            }
        }
    }
    pub fn rise(&self, p: &Ref<P>, t: f32) {
        let up: f64 = p.y.get() - p.y0.get();
        let w: f64 = min(1.5, up / 11.);
        let age: f64 = (p.max.get() - p.life.get()) as f64;
        p.vy.add((0.95 - p.vy.get()) * 0.22 * t as f64);
        let wob: f64 = (age * 0.9 - self.clock.get() * 0.8 + p.y0.get()).sin() * 0.22 * min(1., up / 3.);
        p.x.add((p.vx.get() * (-age).exp() + self.wind_x.get() * w + wob * self.wind_z.get()) * t as f64);
        p.z.add((p.vz.get() * (-age).exp() + self.wind_z.get() * w - wob * self.wind_x.get()) * t as f64);
        p.y.add(p.vy.get() * t as f64);
        p.rot.set((p.rot.get() as f64 + p.spin.get() as f64 * 0.35 * t as f64) as f32);
        p.size.set(p.size0.get() * (1. + 0.42 * rt::names::max(0., up)) as f32);
    }
    /// Set the camera before queueing anything for the frame.
    pub fn begin(&self, c: &Ref<Camera>, dt: f64) {
        self.cam.set(c.clone());
        let cy: f64 = c.yaw.get().cos();
        let sy: f64 = c.yaw.get().sin();
        let cp: f64 = c.pitch.get().cos();
        let sp: f64 = c.pitch.get().sin();
        self.rt.set(arr![cy, 0., sy]);
        self.up.set(arr![-sy * sp, cp, cy * sp]);
        let t: f32 = min(dt, 0.05) as f32;
        self.clock.add(t as f64);
        for i in (0..=self.ps.size() - 1).rev() {
            let p: Ref<P> = self.ps.get(i);
            p.life.sub(t);
            if p.life.get() <= 0. {
                self.ps.set(i, self.ps.get(self.ps.size() - 1));
                self.ps.remove_at(self.ps.size() - 1);
                continue;
            }
            if p.plain.get() == Fx::SMOKE {
                self.rise(&p, t);
                continue;
            }
            p.vy.sub((p.grav.get() * t) as f64);
            let k: f64 = ((-p.drag.get() * t) as f64).exp();
            p.vx.mul(k);
            p.vy.mul(k);
            p.vz.mul(k);
            let nx: f64 = p.x.get() + p.vx.get() * t as f64;
            let ny: f64 = p.y.get() + p.vy.get() * t as f64;
            let nz: f64 = p.z.get() + p.vz.get() * t as f64;
            if p.grav.get() > 0. && !self.solid.peek().is_null() && (self.solid.get())(nx, ny - p.size.get() as f64 * 0.3, nz) {
                if p.kind.get() == Fx::DROP {
                    p.life.set(0.);
                    continue;
                }
                p.vy.set(p.vy.get().abs() * 0.3);
                p.vx.mul(0.6);
                p.vz.mul(0.6);
                p.spin.mul(0.6);
            } else {
                p.x.set(nx);
                p.y.set(ny);
                p.z.set(nz);
            }
            p.rot.add(p.spin.get() * t);
            p.size.add(if p.plain.get() == Fx::PUFF { p.grow.get() * t } else { p.grow.get() * p.size.get() * t });
        }
        for p in self.ps.look() {
            let f: f32 = p.life.get() / p.max.get();
            let a: f32 = if p.plain.get() == Fx::SMOKE {
                ((f as f64).powf(1.25) * min(1., (p.max.get() - p.life.get()) * 3.) as f64 * ((p.size0.get() / p.size.get()) as f64).powf(0.8)) as f32
            } else { min(1., f * 2.5) * min(1., (p.max.get() - p.life.get()) * 14. + 0.2) };
            let s: f32 = p.size.get() * (if p.plain.get() == Fx::SPARK || p.plain.get() == Fx::STAR { 0.4
                + 0.6 * f } else if p.kind.get() == Fx::CHUNK { min(1., f * 4.) } else { 1. });
            let mut col: i32 = p.col.get() & 0xffffff | (((p.col.get() as u32 >> 24) as i32 as f32 * a) as i32) << 24;
            let c1: f64 = (p.rot.get() as f64).cos() * s as f64 * 0.5;
            let s1: f64 = (p.rot.get() as f64).sin() * s as f64 * 0.5;
            let q: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(4);
            for k in 0..4 {
                let u: f64 = (if k == 1 || k == 2 { 1 } else { -1 }) as f64;
                let v: f64 = (if k > 1 { 1 } else { -1 }) as f64;
                let xx: f64 = u * c1 - v * s1;
                let yy: f64 = u * s1 + v * c1;
                q.set(k, if !p.right.peek().is_null() {
                    arr![p.x.get() + p.right.peek()[0] * u - p.top.peek()[0] * v, p.y.get() + p.right.peek()[1] * u - p.top.peek()[1] * v, p.z.get()
                        + p.right.peek()[2] * u - p.top.peek()[2] * v]
                } else if p.plain.get() == Fx::RING { arr![p.x.get() + u * s as f64, p.y.get(), p.z.get() + v * s as f64] } else {
                    arr![p.x.get() + self.rt.peek()[0] * xx + self.up.peek()[0] * yy, p.y.get() + self.up.peek()[1] * yy, p.z.get() + self.rt.peek()[2] * xx
                        + self.up.peek()[2] * yy]
                });
            }
            if p.kind.get() < Fx::PAINTED { self.quad(&q[0], &q[1], &q[2], &q[3], col, p.kind.get(), p.glow.get() as f64); } else {
                let h: Ref<Sheet> = Fx::st().SHEETS[p.kind.get() - Fx::PAINTED].clone();
                let all: i32 = h.cells * h.cells;
                let ci: i32 = if p.beat.get() > 0. { ((p.max.get() - p.life.get()) * p.beat.get()) as i32 % all } else if h.frames { min(all - 1,
                    ((1. - f) * all as f32) as i32) } else { p.cell.get() % all };
                if h.own { col |= 0xffffff; }
                let up: bool = !p.right.peek().is_null() || p.plain.get() == Fx::RING;
                let u0: f64 = (ci % h.cells) as f64 / h.cells as f64;
                let v0: f64 = (ci / h.cells) as f64 / h.cells as f64;
                let w: f64 = 1. / h.cells as f64;
                let va: f64 = if up { v0 } else { v0 + w };
                let vb: f64 = if up { v0 + w } else { v0 };
                let k: i32 = Fx::PAINTED + self.layer[p.kind.get() - Fx::PAINTED];
                let uv: Arr<Arr<f64>> = arr![arr![u0, va], arr![u0 + w, va], arr![u0 + w, vb], arr![u0, vb]];
                for e in arr![0, 1, 2, 0, 2, 3].iter() { self.vert(q[e][0], q[e][1], q[e][2], col, uv[e][0], uv[e][1], k, p.glow.get() as f64); }
            }
        }
    }
    /// A soft disc of light for this frame only. Call between begin() and the end of the frame.
    pub fn flash(&self, x: f64, y: f64, z: f64, s: f64, argb: i32, glow: f64) {
        let q: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(4);
        for k in 0..4 {
            let a: f64 = if k == 1 || k == 2 { s } else { -s };
            let c: f64 = if k > 1 { s } else { -s };
            q.set(k, arr![x + self.rt.peek()[0] * a + self.up.peek()[0] * c, y + self.rt.peek()[1] * a + self.up.peek()[1] * c, z + self.rt.peek()[2] * a
                + self.up.peek()[2] * c]);
        }
        self.quad(&q[0], &q[1], &q[2], &q[3], argb, Fx::SPARK, glow);
    }
    pub fn render(&self) {
        if self.n.get() > 0 {
            if self.tex.get() > 0 { Gl::gl_bind_texture_unit(33, self.tex.get()); }
            self.buf.bind(13);
            Gl::gl_draw_arrays(glc::GL_TRIANGLES, 0, self.n.get());
        }
        if self.n_add.get() > 0 {
            Gl::gl_bind_texture_unit(33, self.tex.get());
            Gl::gl_blend_func(glc::GL_SRC_ALPHA, glc::GL_ONE);
            self.buf_add.bind(13);
            Gl::gl_draw_arrays(glc::GL_TRIANGLES, 0, self.n_add.get());
            Gl::gl_blend_func(glc::GL_SRC_ALPHA, glc::GL_ONE_MINUS_SRC_ALPHA);
        }
    }
    pub fn end_frame(&self) {
        self.n.set(0);
        self.b.set(self.buf.next());
        self.n_add.set(0);
        self.b_add.set(self.buf_add.next());
    }
}

/// Smoke of a fire: a thin column that climbs, bends with the wind and thins out high up.
pub type Solid = dyn Fn(f64, f64, f64) -> bool;

/// Painted effects (art/effects, see EFFECTS LIST.txt): white ones take the colour of the particle, pictures "in colour" keep their own. cells: how many
/// squares a side, frames: played one after the other over
/// the life of a particle, otherwise every particle shows one of them for good.
#[derive(Default)]
#[repr(C)]
pub struct Sheet {
    pub name: Str,
    pub cells: i32,
    pub frames: bool,
    pub own: bool,
    pub big: f32,
    /// A spell picture (see hp::vfx); adds light; loaded without its colour.
    pub spell: bool,
    pub add: bool,
    pub white: bool,
}
impl rt::Obj for Sheet {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 96, name: "engine.gfx.Fx$Sheet", above: &[] };
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.name, &o.name) && rt::Key::same(&self.cells, &o.cells) && rt::Key::same(&self.frames, &o.frames) && rt::Key::same(&self.own,
            &o.own) && rt::Key::same(&self.big, &o.big))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.name)), rt::Key::hash(&self.cells)),
            rt::Key::hash(&self.frames)), rt::Key::hash(&self.own)), rt::Key::hash(&self.big)))
    }
}
#[allow(dead_code)]
impl Sheet {
    pub fn new(name: &Str, cells: i32, frames: bool, own: bool, big: f32) -> Ref<Sheet> {
        Ref::new(Sheet { name: name.clone(), cells, frames, own, big, spell: false, add: false, white: false })
    }
    pub fn vfx(name: &Str, add: bool, white: bool) -> Ref<Sheet> {
        Ref::new(Sheet { name: name.clone(), cells: 1, frames: false, own: false, big: 1., spell: true, add, white })
    }
}

#[derive(Default)]
#[repr(C)]
pub struct P {
    pub cell: Var<i32>,
    pub plain: Var<i32>,
    pub beat: Var<f32>,
    pub right: Var<Arr<f64>>,
    pub top: Var<Arr<f64>>,
    pub x: Var<f64>,
    pub y: Var<f64>,
    pub z: Var<f64>,
    pub vx: Var<f64>,
    pub vy: Var<f64>,
    pub vz: Var<f64>,
    pub size: Var<f32>,
    pub grow: Var<f32>,
    pub life: Var<f32>,
    pub max: Var<f32>,
    pub grav: Var<f32>,
    pub drag: Var<f32>,
    pub rot: Var<f32>,
    pub spin: Var<f32>,
    pub col: Var<i32>,
    pub kind: Var<i32>,
    pub glow: Var<f32>,
    pub size0: Var<f32>,
    pub y0: Var<f64>,
}
impl rt::Obj for P {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 97, name: "engine.gfx.Fx$P", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.right, to);
        rt::cycles::see(&self.top, to);
    }
}
#[allow(dead_code)]
impl P {
    pub fn new() -> Ref<P> {
        let it = Ref::<P>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

