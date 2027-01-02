#[allow(unused_imports)]
use crate::prelude::*;

/// Sculpts people and everything they wear: the bare body, hair, beards, piercings, and clothes and armor in five steps from plain to splendid.
/// Colours come from three tints when drawn: 1 the cloth or metal, 2 the trimmings, 3 the light inside precious pieces.
#[derive(Default)]
#[repr(C)]
pub struct Dress {
    pub f: Fin<Ref<Fit>>,
    pub b: Fin<Ref<Biped>>,
    pub s: Fin<Ref<Sculpt>>,
    pub r: Fin<Ref<Rig>>,
    pub S: Fin<f64>,
    pub sh: Fin<f64>,
    pub A: Fin<f64>,
    pub nk: Fin<f64>,
    /// The body all of this is sewn for, or null for people without a modelled one.
    pub hull: Var<Ref<crate::engine::anim::body::Body>>,
    pub man: Var<bool>,
}
impl rt::Obj for Dress {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 190, name: "hp.Dress", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.f, to);
        rt::cycles::see(&self.b, to);
        rt::cycles::see(&self.s, to);
        rt::cycles::see(&self.r, to);
        rt::cycles::see(&self.hull, to);
    }
}
/// What all of `Dress` share.
#[derive(Default)]
pub struct DressStatics {
    pub HERO: Fin<Ref<Fit>>,
    pub LEAN: Fin<Ref<Fit>>,
    pub STOUT: Fin<Ref<Fit>>,
    pub BONY: Fin<Ref<Fit>>,
    pub GRUK: Fin<Ref<Fit>>,
    pub FITS: Fin<Arr<Ref<Fit>>>,
    // ------------------------------------------------------------------ hair, beards, piercings (all on the hero's head)
    pub HAIR_NAMES: Fin<Arr<Str>>,
    pub BEARDS: Fin<Arr<Str>>,
    pub PIERCE: Fin<Arr<Str>>,
}
static DRESS_STATICS: rt::shared::Statics<DressStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Dress {
    /// Parts of the bare body that clothes can hide, so that nothing pokes through: bits for Bodies.draw.
    pub const TORSO: i32 = 1_i32 << 1;
    pub const UPPER: i32 = 1_i32 << 2;
    pub const FORE: i32 = 1_i32 << 3;
    pub const THIGH: i32 = 1_i32 << 4;
    pub const SHIN: i32 = 1_i32 << 5;
    pub const FOOT: i32 = 1_i32 << 6;
    pub const CROWN: i32 = 1_i32 << 7;
    pub const HAND: i32 = 1_i32 << 8;
    pub const LOCKS: i32 = 1_i32 << 9;
    pub const BANGS: i32 = 1_i32 << 10;
    pub const EARS: i32 = 1_i32 << 11;
    pub const BONES_COL: i32 = 0xe8dcc0;
    pub const LEA: i32 = 0x6a4430;
    pub const DARK: i32 = 0x443026;
    pub const W: i32 = 0xffffff;
    pub const HAIRS: i32 = 17;
    pub const RED: i32 = 0xc42a34;
    pub const GOLD: i32 = 0xe0a83c;
    pub const JADE: i32 = 0x4fb08a;
    #[inline]
    pub fn st() -> &'static DressStatics { DRESS_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static DressStatics) {
        Fin::init(&st.HERO, Fit::new(&Cast::st().HERO, 1.285, 0.130, 0.112, 0.086, 1.13, 0.102, 0.115, 0.076, 0.985, 0.114, 0.080, 0.085, 0.043, 0.037, 0.028,
            0.070, 0.050, 0.050, 0.035, 1.625, -0.014, 0.098, 0.116, 0.110, 1.));
        Fin::init(&st.LEAN, Dress::folk(0.94));
        Fin::init(&st.STOUT, Dress::folk(1.22));
        Fin::init(&st.BONY, Fit::new(&Cast::st().BONES, 1.20, 0.124, 0.108, 0.084, 1.06, 0.098, 0.110, 0.076, 0.92, 0.110, 0.078, 0.084, 0.036, 0.032, 0.026,
            0.055, 0.042, 0.040, 0.032, 1.535, -0.004, 0.090, 0.098, 0.102, 1.));
        Fin::init(&st.GRUK, Fit::new(&Cast::st().IMP, 0.80, 0.152, 0.100, 0.114, 0.66, 0.152, 0.110, 0.146, 0.515, 0.136, 0.075, 0.114, 0.056, 0.047, 0.052,
            0.084, 0.060, 0.056, 0.050, 1.035, 0.010, 0.132, 0.116, 0.126, 0.95));
        Fin::init(&st.FITS, arr![Dress::st().HERO.clone(), Dress::st().LEAN.clone(), Dress::st().STOUT.clone(), Dress::st().BONY.clone(),
            Dress::st().GRUK.clone()]);
        Fin::init(&st.HAIR_NAMES, arr![s!("Wanderer"), s!("Cropped"), s!("Long and loose"), s!("Twin braids"), s!("Topknot"), s!("Wild spikes"),
            s!("Chin length"), s!("Swept back"), s!("Curls"), s!("Long braid"), s!("Crested"), s!("Shaved"), s!("Twin loops"), s!("Blossom knot"),
            s!("Long with pins"), s!("Straight cut"), s!("Shaved side"), s!("Flowing locks"), s!("Tousled"), s!("Warrior braid"), s!("Emo"), s!("Punk mullet"),
            s!("Tidal waves"), s!("Wind swept")]);
        Fin::init(&st.BEARDS, arr![s!("None"), s!("Moustache"), s!("Short beard"), s!("Full beard"), s!("Braided beard"), s!("Goatee")]);
        Fin::init(&st.PIERCE, arr![s!("Ear studs"), s!("Ear rings"), s!("Ear chain"), s!("Brow ring"), s!("Nose stud"), s!("Nose ring"), s!("Lip ring"),
            s!("Lip studs"), s!("Brow studs"), s!("Nose bridge")]);
    }
    pub fn new(f: &Ref<Fit>) -> Ref<Dress> {
        let it = Ref::<Dress>::alloc(); it.construct(f); it
    }
    pub fn construct(&self, f: &Ref<Fit>) {
        Fin::init(&self.f, f.clone());
        Fin::init(&self.b, f.b.clone());
        Fin::init(&self.r, self.b.rig());
        Fin::init(&self.s, Sculpt::new(&self.r));
        self.s.stump.set(-1);
        Fin::init(&self.S, self.b.shoulder.get());
        Fin::init(&self.sh, self.b.leg.get() + self.b.torso.get());
        Fin::init(&self.A, self.b.arm.get());
        Fin::init(&self.nk, self.sh.get() + self.b.neck.get());
    }
    pub fn folk(f: f64) -> Ref<Fit> {
        Fit::new(&Cast::st().FOLK, 0.955, 0.146 * f, 0.115, 0.112 * f, 0.81, 0.150 * f, 0.130, 0.127 * f, 0.655, 0.150 * f, 0.100, 0.124 * f, 0.056, 0.050,
            0.047, 0.096 * f, 0.068, 0.062, 0.056, 1.285, -0.006, 0.130, 0.132, 0.124, 0.95)
    }
    pub fn cover(&self, gap: f64) { self.cover_2(gap, 0.035); }
    pub fn cover_2(&self, gap: f64, reach: f64) {
        if !self.hull.peek().is_null() { self.s.cover(self.hull.peek(), gap, reach); }
    }
    pub fn done(&self, h: f64) -> Ref<cast::Model> {
        let m: Ref<cast::Model> = cast::Model::new();
        m.rig.set(self.r.clone());
        m.s.set(self.s.clone());
        m.height.set(h);
        m
    }
    // ------------------------------------------------------------------ the bare hero
    /// The head everybody has: the one from Tripo (res/bodies, made by tools/face.py) with living eyes and lips. ears: 0 long, 1 pointed, 2 round. k and up
    /// put it on people of another size.
    pub fn head_6(s: &Ref<Sculpt>, ears: i32, tint: i32, k: f64, up: f64, man: bool) {
        s.visage_7(&Visage::of(&(if man { s!("man_head") } else { s!("woman_head") })), ears, tint, k, up, 1.425 * k + up, 0.080 * k);
    }
    /// The same head as a volume, for what lies on it: hair, beards, hats. A height y here is y * k + up on the hero.
    pub fn skull(s: &Ref<Sculpt>, k: f64, up: f64) { Dress::skull_4(s, k, up, false); }
    pub fn skull_4(s: &Ref<Sculpt>, k: f64, up: f64, man: bool) {
        let y: f64 = (1.600 - up) / k;
        s.group_2(0.0044, Sculpt::SKIN).ball(&s!("head"), 0., y, 0., 0.10 / k, 0.13 / k, 0.15 / k, Dress::W,
            0.01).given(&crate::engine::anim::body::Body::of(&(if man { s!("man_head") } else { s!("woman_head") })).in_(k, up), 0., &fun!(move |x: f64,
            v: f64, z: f64| 1.));
    }
    pub fn arm(&self, t0: f64, t1: f64, r0: f64, r1: f64, tint: i32, zone: i32, k: f64) {
        self.s.cone(&(if t0 < 0.5 { s!("armL") } else { s!("foreL") }), self.ax(t0), self.ay(t0), 0., self.ax(t1), self.ay(t1), 0., r0, r1, Dress::W,
            k).tint(tint).zone(zone).mirror();
    }
    pub fn ax(&self, t: f64) -> f64 { self.S.get() + self.A.get() * 0.5 * t }
    pub fn ay(&self, t: f64) -> f64 { self.sh.get() - self.A.get() * 0.866 * t }
    /// A little blossom of five petals that looks along (nx, ny, nz).
    pub fn flower(s: &Ref<Sculpt>, x: f64, y: f64, z: f64, mut nx: f64, mut ny: f64, mut nz: f64, r: f64, col: i32, mid: i32) {
        let l: f64 = (nx * nx + ny * ny + nz * nz).sqrt();
        nx /= l;
        ny /= l;
        nz /= l;
        let mut ux: f64 = -nz;
        let mut uz: f64 = nx;
        let k: f64 = hypot(ux, uz);
        ux /= k;
        uz /= k;
        let vx: f64 = ny * uz;
        let vy: f64 = nz * ux - nx * uz;
        let vz: f64 = -ny * ux;
        for i in 0..5 {
            let a: f64 = i as f64 * 1.2566 + 0.3;
            let c: f64 = a.cos() * r * 0.62;
            let e: f64 = a.sin() * r * 0.62;
            s.ball(&s!("head"), x + ux * c + vx * e + nx * 0.003, y + vy * e + ny * 0.003, z + uz * c + vz * e + nz * 0.003, r * 0.46, r * 0.46, r * 0.46, col,
                0.001).mat(Sculpt::CLOTH).zone(7);
        }
        s.ball(&s!("head"), x + nx * r * 0.42, y + ny * r * 0.42, z + nz * r * 0.42, r * 0.26, r * 0.26, r * 0.26, mid, 0.001).mat(Sculpt::METAL).zone(7);
    }
    pub fn hair(n: i32, man: bool) -> Ref<cast::Model> { Styles::hair(n, man) }
    /// The same style for the head of the new body.
    pub fn hair_close(n: i32, man: bool) -> Ref<cast::Model> { Styles::hair_3(n, man, true) }
    pub fn beard(n: i32, man: bool) -> Ref<cast::Model> { Styles::beard(n, man) }
    /// Jewellery sits on the skin of the head it is made for; x and y on the face in face units, see visage.glsl.
    pub fn pierce(n: i32, ears: i32, man: bool) -> Ref<cast::Model> {
        let d: Ref<Dress> = Dress::new(&Dress::st().HERO);
        let s: Ref<Sculpt> = d.s.clone();
        s.group_2(0.0024, Sculpt::METAL);
        let b: Ref<crate::engine::anim::body::Body> = crate::engine::anim::body::Body::of(&(if man { s!("man_head") } else { s!("woman_head") }));
        let lobe: Arr<f64> = Dress::lobe(&b, -0.32);
        let rim: Arr<f64> = Dress::lobe(&b, 0.34);
        match n {
            0 => { Dress::bead(&s, &lobe, 11, 0.0052); }
            1 => {
                s.ring(&s!("head"), lobe[0], lobe[1] - 0.010, lobe[2], 0.0115, 0.0024, 1., Dress::W, 0.001).turn(PI / 2., 0., 0.).tint(2).zone(11).mirror();
            }
            2 => {
                Dress::bead(&s, &lobe, 11, 0.0045);
                Dress::bead(&s, &rim, 11, 0.0045);
                for i in 1..10 {
                    let t: f64 = i as f64 / 10.;
                    let sag: f64 = -0.016_f64 * 4. * t * (1. - t);
                    s.ball(&s!("head"), lobe[0] + (rim[0] - lobe[0]) * t + 0.003, lobe[1] + (rim[1] - lobe[1]) * t + sag, lobe[2] + (rim[2] - lobe[2]) * t,
                        0.0028, 0.0028, 0.0028, Dress::W, 0.001).tint(2).zone(11).mirror();
                }
            }
            3 => {
                let p: Arr<f64> = Dress::spot(&b, 0.76, 0.60);
                s.ring(&s!("head"), p[0], p[1], p[2], 0.0066, 0.0019, 1., Dress::W, 0.001).turn(PI / 2., 0.7, 0.).tint(2);
            }
            4 => { Dress::one(&s, &Dress::spot(&b, 0.165, -0.21), 0.0030); }
            5 => {
                let p: Arr<f64> = Dress::spot(&b, 0., -0.33);
                s.ring(&s!("head"), 0., p[1], p[2] + 0.0010, 0.0062, 0.0018, 1., Dress::W, 0.001).turn(PI / 2., 0., 0.).tint(2);
            }
            7 => { Dress::bead(&s, &Dress::spot(&b, 0.23, -0.74), 0, 0.0030); }
            8 => {
                Dress::one(&s, &Dress::spot(&b, 0.70, 0.70), 0.0030);
                Dress::one(&s, &Dress::spot(&b, 0.78, 0.58), 0.0030);
            }
            9 => { Dress::bead(&s, &Dress::spot(&b, 0.105, 0.24), 0, 0.0030); }
            _ => {
                let p: Arr<f64> = Dress::spot(&b, 0.13, -0.68);
                s.ring(&s!("head"), p[0], p[1], p[2] - 0.001, 0.0062, 0.0018, 1., Dress::W, 0.001).turn(PI / 2., 0.25, 0.).tint(2);
            }
        }
        d.done(1.74)
    }
    pub fn one(s: &Ref<Sculpt>, p: &Arr<f64>, r: f64) { s.ball(&s!("head"), p[0], p[1], p[2], r, r, r, Dress::W, 0.001).tint(2); }
    pub fn bead(s: &Ref<Sculpt>, p: &Arr<f64>, zone: i32, r: f64) {
        s.ball(&s!("head"), p[0], p[1], p[2], r, r, r, Dress::W, 0.001).tint(2).zone(zone).mirror();
    }
    /// Where the skin is in front of a place on the face.
    pub fn spot(b: &Ref<crate::engine::anim::body::Body>, x: f64, y: f64) -> Arr<f64> {
        let X: f64 = x * 0.0925;
        let Y: f64 = 1.578 + y * 0.0925;
        let mut z: f64 = 0.20;
        while z > 0. && b.at(X, Y, z) > 0. { z -= 0.0005; }
        arr![X, Y, z]
    }
    /// The outer edge of the ear at some height.
    pub fn lobe(b: &Ref<crate::engine::anim::body::Body>, y: f64) -> Arr<f64> {
        let Y: f64 = 1.578 + y * 0.0925;
        {
            let mut x: f64 = 0.16;
            while x > 0.06 {
                {
                    let mut z: f64 = 0.03;
                    while z > -0.05 {
                        if b.at(x, Y, z) < 0. { return arr![x, Y, z]; }
                        z -= 0.001;
                    }
                }
                x -= 0.0005;
            }
        }
        arr![0.1, Y, 0.]
    }
    // ------------------------------------------------------------------ clothes and armor
    /// kind: which painted set plate armor is made of (Arms.SETS); own: in the colours of the picture, otherwise in those of the metal.
    pub fn wear(f: &Ref<Fit>, slot: wear::Slot, line: wear::Line, q: i32, kind: i32, own: bool) -> Ref<cast::Model> { Dress::wear_7(f, slot, line, q, kind,
        own, false) }
    pub fn wear_7(f: &Ref<Fit>, slot: wear::Slot, line: wear::Line, q: i32, kind: i32, own: bool, man: bool) -> Ref<cast::Model> {
        let d: Ref<Dress> = Dress::new(f);
        if *f == Dress::st().HERO {
            d.hull.set(crate::engine::anim::body::Body::of(&(if man { s!("man") } else { s!("woman") })));
            d.man.set(man);
        }
        if line == wear::Line::PLATE && Suit::ready() && slot != wear::Slot::CLOAK && slot != wear::Slot::SHIELD {
            let u: Ref<Suit> = Suit::new(&d, f, kind, own, q);
            match slot {
                wear::Slot::HEAD => {
                    u.head();
                    if q >= 4 {
                        d.halo(&s!("head"), f.hd_y + 0.055, f.hd_z - f.h_z - 0.070, 0.165 * f.h_x / 0.124, 0.0065, 12, 0.06);
                    }
                }
                wear::Slot::CHEST => {
                    u.chest();
                    if q >= 4 { d.halo(&s!("chest"), f.cy + 0.06, -0.235, 0.175, 0.0085, 16, 0.11); }
                }
                wear::Slot::LEGS => {
                    d.legs(line, 0);
                    u.legs();
                }
                _ => { u.feet(); }
            }
            return d.sewn(slot);
        }
        match slot {
            wear::Slot::HEAD => { d.head(line, q); }
            wear::Slot::CHEST => {
                match line {
                    wear::Line::CLOTH => { d.tunic(q); }
                    wear::Line::LEATHER => { d.jerkin(q); }
                    _ => { d.plate(q); }
                }
            }
            wear::Slot::LEGS => { d.legs(line, q); }
            wear::Slot::FEET => { d.feet(line, q); }
            wear::Slot::CLOAK => { d.cloak(line, q); }
            wear::Slot::SHIELD => { Ex::text(ExKind::IllegalArgument, &s!("a shield is not sewn")).throw(); }
            _ => {}
        }
        d.sewn(slot)
    }
    pub fn sewn(&self, k: wear::Slot) -> Ref<cast::Model> {
        if !self.hull.peek().is_null() && k != wear::Slot::HEAD {
            self.s.lift(self.hull.peek(), match k {
                wear::Slot::CHEST => { 0.0165 }
                wear::Slot::CLOAK => { 0.008 }
                wear::Slot::FEET => { 0.010 }
                _ => { 0.008 }
            });
        }
        self.done(1.74)
    }
    /// Which parts of the bare body and hair a piece covers.
    pub fn hides(w: &Ref<Wear>) -> i32 {
        let q: i32 = w.rarity.get().ordinal();
        let l: wear::Line = w.line();
        match w.slot.get() {
            wear::Slot::CHEST => {
                Dress::TORSO | (if q > 0 || l == wear::Line::PLATE { Dress::UPPER | Dress::FORE } else { 0 }) | (if l == wear::Line::PLATE
                    && q > 1 { Dress::HAND } else { 0 })
            }
            wear::Slot::LEGS => { Dress::THIGH | Dress::SHIN }
            wear::Slot::FEET => { Dress::FOOT }
            wear::Slot::HEAD => {
                match l {
                    wear::Line::CLOTH => {
                        if q == 0 || q == 3 { Dress::CROWN } else if q == 4 { 0 } else { Dress::CROWN | Dress::LOCKS | Dress::BANGS }
                    }
                    wear::Line::LEATHER => { if q == 3 { 0 } else { Dress::CROWN } }
                    _ => { Dress::CROWN | Dress::LOCKS | Dress::BANGS | Dress::EARS }
                }
            }
            wear::Slot::CLOAK | wear::Slot::SHIELD => { 0 }
            _ => unreachable!(),
        }
    }
    pub fn sleeve(&self, t0: f64, t1: f64, r0: f64, r1: f64, col: i32, mat: i32, tint: i32, k: f64) {
        let m: f64 = r0 + (r1 - r0) * (0.5 - t0) / (t1 - t0);
        if t0 < 0.5 {
            let e: f64 = min(0.5, t1);
            self.s.cone(&s!("armL"), self.ax(t0), self.ay(t0), 0., self.ax(e), self.ay(e), 0., r0, if t1 > 0.5 { m } else { r1 }, col,
                k).mat(mat).tint(tint).mirror();
        }
        if t1 > 0.5 {
            let e: f64 = max(0.5, t0);
            self.s.cone(&s!("foreL"), self.ax(e), self.ay(e), 0., self.ax(t1), self.ay(t1), 0., if t0 < 0.5 { m } else { r0 }, r1, col,
                k).mat(mat).tint(tint).mirror();
        }
    }
    pub fn mixed(a: i32, b: i32, t: f64) -> i32 {
        let mut r: i32 = 0;
        for i in (0..24).step_by(8) { r |= (((a >> i & 255) as f64 * (1. - t) + (b >> i & 255) as f64 * t) as i32) << i; }
        r
    }
    /// The padded suit, mail or shirt below plates, down to the thighs.
    pub fn under(&self, cloth: i32, mat: i32, lng: bool) {
        self.cover(0.008);
        if !self.hull.peek().is_null() {
            self.s.like(&Bare::skin(&self.f, self.man.get()));
            self.s.ball(&s!("chest"), 0., self.sh.get() - 0.012, -0.013, 0.149, 0.063, 0.089, cloth, 0.033);
        }
        self.sleeve(0.03, 0.96, self.f.ua + 0.010, self.f.wr + 0.008, cloth, mat, 0, 0.03);
        self.s.blend(0.04).ball(&s!("chest"), 0., self.f.cy, 0.002, self.f.cx + 0.008, self.f.ch + 0.004, self.f.cz + 0.006, cloth, 0.04).ball(&s!("spine"),
            0., self.f.wy, 0.002, self.f.wx + 0.008, self.f.wh, self.f.wz + 0.006, cloth, 0.06).ball(&s!("hips"), 0., self.f.hy, 0., self.f.hx + 0.008,
            self.f.hh, self.f.hz + 0.006, cloth, 0.06).cone(&s!("legL"), self.b.hip_w.get() - 0.012, self.b.leg.get() + 0.02, 0., self.b.hip_w.get() + 0.010,
            self.b.leg.get() * 0.80, 0.004, self.f.th + 0.014, self.f.th + 0.020, cloth, 0.06).mirror().box_(&s!("hips"), 0., self.b.leg.get() * 0.80 - 0.142,
            0., 0.4, 0.135, 0.4, 0.002, Dress::W, 0.).hole().ball(&s!("chest"), 0., self.nk.get() - 0.01, 0., 0.052, 0.07, 0.048, Dress::W, 0.).hole();
        if !lng { self.belt(1, Dress::DARK); }
    }
    /// A fan of metal feathers in a colour of its own.
    pub fn wing(&self, bone: &Str, x: f64, y: f64, z: f64, back: f64, a0: f64, a1: f64, n: i32, len: f64, w: f64, mat: i32, tint: i32, col: i32) {
        self.s.group_2(0.0058, mat);
        let from: i32 = self.s.count();
        self.fan(bone, x, y, z, back, a0, a1, n, len, w, mat, tint);
        if tint == 0 { self.s.dye(col, from); }
    }
    pub fn cuff(&self, t: f64, R: f64, h: f64, col: i32, mat: i32, tint: i32) {
        self.s.ball(&(if t < 0.5 { s!("armL") } else { s!("foreL") }), self.ax(t), self.ay(t), 0., R, h, R, col, 0.004).mat(mat).tint(tint).turn(0., 0.,
            PI / 6.).mirror();
    }
    pub fn trim_line(&self, bone: &Str, r: f64, p: &Arr<f64>) {
        {
            let mut i: i32 = 0;
            while i + 5 < p.len() {
                self.s.cone(bone, p[i], p[i + 1], p[i + 2], p[i + 3], p[i + 4], p[i + 5], r, r, Dress::W, r * 0.5).tint(2);
                i += 3;
            }
        }
    }
    /// Shoulder plates stacked down the arm.
    pub fn pads(&self, n: i32, big: f64, mat: i32, tint: i32, rim: bool) {
        for i in 0..n {
            let x: f64 = self.S.get() + (0.036 + 0.024 * i as f64) * self.f.k;
            let y: f64 = self.sh.get() + (0.008 - 0.030 * i as f64) * self.f.k;
            let a: f64 = -0.50 - 0.20 * i as f64;
            let R: f64 = (0.078 + self.f.ua - 0.043) * big;
            self.s.ball(&s!("armL"), x, y, 0., R, 0.044 * big, R * 0.97, if i % 2 == 0 { Dress::W } else { 0xc8c8c8 }, 0.010).mat(mat).tint(tint).turn(0., 0.,
                a).mirror();
            if rim {
                self.s.ring(&s!("armL"), x + 0.010, y - 0.010, 0., R * 0.965, 0.0065, 0.97, Dress::W, 0.003).mat(Sculpt::METAL).tint(2).turn(0., 0.,
                    a).mirror();
            }
        }
    }
    /// A wing of metal or light: long feathers above, shorter ones layered below, all swept up and back. a0 is the lowest angle, a1 the highest (0 level
    /// outward, 1.57 straight up).
    pub fn fan(&self, bone: &Str, x: f64, y: f64, z: f64, back: f64, a0: f64, a1: f64, mut n: i32, len: f64, w: f64, mat: i32, tint: i32) {
        n += 2;
        for i in 0..n {
            let t: f64 = i as f64 / (n as f64 - 1.);
            let a: f64 = a1 - (a1 - a0) * t;
            let l: f64 = len * 1.35 * (1. - 0.62 * t);
            let R: f64 = w * (1.05 - 0.25 * t);
            let ox: f64 = x - a1.sin() * 0. + 0.010 * t;
            let oy: f64 = y - t * len * 0.16;
            let mut p: Arr<f64> = arr![ox, oy, z];
            let m: i32 = 4;
            for k in 1..=m {
                let u: f64 = k as f64 / m as f64;
                let c: f64 = a + (u - 0.4) * 0.42;
                let st: f64 = l / m as f64;
                let q: Arr<f64> = arr![p[0] + c.cos() * st, p[1] + c.sin() * st, p[2] - back * st * (0.5 + u)];
                let r0: f64 = R * (if k == 1 { 0.75 } else if k == 2 { 1. } else if k == 3 { 0.95 } else { 0.72 });
                let r1: f64 = R * (if k == 1 { 1. } else if k == 2 { 0.95 } else if k == 3 { 0.72 } else { 0.10 });
                self.s.cone(bone, p[0], p[1], p[2], q[0], q[1], q[2], r0, r1, if i % 2 == 0 { Dress::W } else { 0xd0d0d0 }, 0.002).mat(mat).tint(tint).mirror();
                if mat == Sculpt::GLOW { self.s.glow(1.); }
                p = q.clone();
            }
        }
        self.s.ball(bone, x, y - len * 0.05, z, w * 1.4, w * 1.9, w * 1.3, Dress::W,
            0.004).mat(if mat == Sculpt::GLOW { Sculpt::GLOW } else { Sculpt::METAL }).tint(if mat == Sculpt::GLOW { 3 } else { 2 }).mirror();
    }
    /// A standing circle of light with rays, seen from behind and in front.
    pub fn halo(&self, bone: &Str, y: f64, z: f64, R: f64, w: f64, rays: i32, ray: f64) {
        self.s.group_2(0.0056, Sculpt::GLOW).ring(bone, 0., y, z, R, w, 1., Dress::W, 0.002).tint(3).glow(1.).turn(PI / 2., 0., 0.);
        for i in 0..rays {
            let a: f64 = (i * 2) as f64 * PI / rays as f64 + PI / 2.;
            let l: f64 = if i % 2 == 0 { ray } else { ray * 0.55 };
            self.s.cone(bone, a.cos() * (R + 0.012), y + a.sin() * (R + 0.012), z, a.cos() * (R + l), y + a.sin() * (R + l), z, w * 1.2, w * 0.3, Dress::W,
                0.001).tint(3).glow(1.);
        }
    }
    pub fn front(&self, y: f64) -> f64 {
        let u: f64 = min(1., (y - self.f.cy).abs() / (self.f.ch + 0.03));
        if y > self.f.wy + 0.05 * self.f.k { (self.f.cz + 0.016) * (1. - u * u * 0.55).sqrt() } else { self.f.wz + 0.012 }
    }
    pub fn belt(&self, q: i32, col: i32) {
        let y: f64 = self.f.wy - 0.078 * self.f.k;
        let R: f64 = self.f.wx + 0.012;
        if self.b == Cast::st().FOLK { return; }
        if q == 0 {
            self.s.group_2(0.0070, Sculpt::KNIT).ring(&s!("spine"), 0., y, 0.003, R, 0.011, 0.74, 0xb49a68, 0.003).ball(&s!("spine"), 0.02, y - 0.004,
                self.f.wz + 0.014, 0.016, 0.013, 0.012, 0xb49a68, 0.004).cone(&s!("spine"), 0.02, y, self.f.wz + 0.016, 0.032, y - 0.10, self.f.wz + 0.024,
                0.007, 0.006, 0xa48a58, 0.003).cone(&s!("spine"), 0.014, y, self.f.wz + 0.016, 0.006, y - 0.085, self.f.wz + 0.026, 0.007, 0.006, 0xa48a58,
                0.003);
            return;
        }
        self.s.group_2(0.0072, Sculpt::LEATHER).ring(&s!("spine"), 0., y, 0.003, R, 0.021, 0.74, col, 0.004).ring(&s!("spine"), 0., y, 0.003, R + 0.004, 0.009,
            0.74, Dress::DARK, 0.004).box_(&s!("spine"), 0., y, self.f.wz + 0.017, 0.026, 0.024, 0.008, 0.006, Dress::W,
            0.003).mat(Sculpt::METAL).tint(2).box_(&s!("hips"), -self.f.hx - 0.020, self.f.hy, 0.03, 0.030, 0.042, 0.036, 0.014, col, 0.006).box_(&s!("hips"),
            -self.f.hx - 0.034, self.f.hy + 0.02, 0.03, 0.022, 0.020, 0.040, 0.010, Dress::DARK, 0.004).ball(&s!("hips"), -self.f.hx - 0.054, self.f.hy, 0.03,
            0.007, 0.007, 0.007, Dress::W, 0.002).mat(Sculpt::METAL).tint(2);
        if q >= 2 {
            self.s.group_2(0.0050, Sculpt::GLOSS).box_(&s!("spine"), 0., y, self.f.wz + 0.025, 0.012, 0.011, 0.006, 0.004, Dress::W,
                0.002).tint(3).glow(if q > 2 { 0.8 } else { 0.25 });
        }
        if q >= 2 { self.s.mat(if q > 2 { Sculpt::GLOW } else { Sculpt::GLOSS }); }
    }
    pub fn bracers(&self, q: i32, mat: i32, tint: i32) {
        self.s.group_2(0.0070, if mat == Sculpt::METAL { Sculpt::METAL } else { Sculpt::LEATHER });
        self.cover_2(0.013, 0.012);
        self.sleeve(0.68, 0.96, self.f.fa + 0.006, self.f.wr + 0.008, if mat == Sculpt::METAL { Dress::W } else { Dress::LEA }, mat,
            if mat == Sculpt::METAL { tint } else { 0 }, 0.01);
        self.cuff(0.69, self.f.fa + 0.009, 0.010, Dress::W, Sculpt::METAL, 2);
        self.cuff(0.94, self.f.wr + 0.012, 0.009, if mat == Sculpt::METAL { Dress::W } else { Dress::DARK },
            if mat == Sculpt::METAL { Sculpt::METAL } else { Sculpt::LEATHER }, if mat == Sculpt::METAL { 2 } else { 0 });
        if q >= 3 {
            self.s.ball(&s!("foreL"), self.ax(0.80) + 0.030, self.ay(0.80) + 0.017, 0., 0.014, 0.022, 0.016, Dress::W,
                0.003).mat(Sculpt::GLOW).tint(3).glow(0.8).turn(0., 0., PI / 6.).mirror();
        }
    }
    pub fn torso(&self, gap: f64, k: f64, mat: i32, hem: f64, flare: f64, sleeves: bool) {
        self.s.group_2(if !self.hull.peek().is_null() { 0.0074 } else { 0.0088 }, mat);
        if !self.hull.peek().is_null() { self.s.cover(self.hull.peek(), 0.012, 0.052).like(&Bare::skin(&self.f, self.man.get())); }
        self.s.blend(0.04).ball(&s!("chest"), 0., self.f.cy, 0.004, self.f.cx + gap, self.f.ch + 0.006, self.f.cz + gap * 0.75, Dress::W,
            k).tint(1).cone(&s!("chest"), 0.06, self.sh.get() - 0.035, 0., self.S.get() - 0.015, self.sh.get() - 0.020, 0., 0.058 + gap * 0.2, 0.054
            + gap * 0.2, Dress::W, k).tint(1).mirror().ball(&s!("spine"), 0., self.f.wy, 0.004, self.f.wx + gap * 0.85, self.f.wh + 0.005, self.f.wz
            + gap * 0.6, Dress::W, 0.07).tint(1).ball(&s!("hips"), 0., self.f.hy, 0., self.f.hx + gap * 0.85, self.f.hh + 0.005, self.f.hz + gap * 0.6,
            Dress::W, 0.07).tint(1).cone(&s!("legL"), self.b.hip_w.get() - 0.012, self.b.leg.get() + 0.02, 0., self.b.hip_w.get() + 0.013, hem, 0.004,
            self.f.th + 0.018, self.f.th + 0.018 + flare, Dress::W, 0.07).tint(1).mirror().cone(&s!("hips"), 0., self.b.leg.get() + 0.02, 0., 0., hem + 0.025,
            0., 0.09, 0.10, Dress::W, 0.07).tint(1).box_(&s!("hips"), 0., hem - 0.142, 0., 0.4, 0.135, 0.4, 0.002, Dress::W, 0.).hole().ball(&s!("chest"), 0.,
            self.sh.get() + 0.012, 0.073, 0.040, 0.075, 0.045, Dress::W, 0.).hole();
        if sleeves {
            self.s.cone(&s!("armL"), self.ax(0.03), self.ay(0.03), 0., self.ax(0.30), self.ay(0.30), 0., self.f.ua + 0.017, self.f.ua + 0.020, Dress::W,
                0.03).tint(1).mirror().ball(&s!("armL"), self.S.get() + 0.004, self.sh.get() - 0.010, 0., self.f.ua + 0.021, self.f.ua + 0.017, self.f.ua
                + 0.021, Dress::W, 0.03).tint(1).mirror();
        }
        if mat != Sculpt::CLOTH {
            self.s.ball(&s!("armL"), self.ax(0.20), self.ay(0.20), 0., 0.055, 0.09, 0.11, Dress::W, 0.).hole().mirror();
        }
    }
    pub fn shirt(&self, to: f64, col: i32) {
        self.s.group_2(0.0074, Sculpt::CLOTH);
        self.cover(0.007);
        if !self.hull.peek().is_null() { self.s.like(&Bare::skin(&self.f, self.man.get())); }
        self.sleeve(0.14, to, self.f.ua + 0.006, if to < 0.5 { self.f.ua + 0.006 } else { self.f.fa + 0.002 }, col, Sculpt::CLOTH, 0, 0.03);
        self.s.ball(&s!("chest"), 0., self.sh.get() - 0.025, 0., 0.115, 0.058, 0.074, col, 0.04);
    }
    pub fn chest_v(&self, glow: bool) -> f64 {
        self.s.group_2(0.0050, Sculpt::METAL);
        let z: f64 = self.f.cz + 0.014;
        let y: f64 = self.sh.get();
        self.trim_line(&s!("chest"), 0.0080, &arr![0.040, y + 0.055, 0.045, 0.036, y - 0.010, 0.080]);
        self.trim_line(&s!("chest"), 0.0080, &arr![-0.040, y + 0.055, 0.045, -0.036, y - 0.010, 0.080]);
        self.trim_line(&s!("chest"), 0.0080, &arr![0.036, y - 0.010, 0.080, 0., y - 0.069, z]);
        self.trim_line(&s!("chest"), 0.0080, &arr![-0.036, y - 0.010, 0.080, 0., y - 0.069, z]);
        z
    }
    /// Cloth: tunic, embroidered tunic, mantled tunic, mage's coat, starlit robe.
    pub fn tunic(&self, q: i32) {
        let hem: f64 = self.b.leg.get() * (if q == 0 { 0.86 } else { 0.825 });
        if q > 0 { self.shirt(0.74, 0xd8ccb4); }
        self.torso(0.012, 0.05, Sculpt::CLOTH, hem, if q == 0 { 0.012 } else { 0.022 }, true);
        self.belt(q, if q > 2 { 0x4a2c50 } else { Dress::LEA });
        if q == 0 { return; }
        let z: f64 = self.chest_v(false);
        self.s.ring(&s!("legL"), self.b.hip_w.get() + 0.013, hem - 0.003, 0.004, self.f.th + 0.019 + 0.018, 0.0085, 1., Dress::W, 0.012).tint(2).mirror();
        self.cuff(0.31, self.f.ua + 0.024, 0.009, Dress::W, Sculpt::METAL, 2);
        self.trim_line(&s!("chest"), 0.0065, &arr![0., self.sh.get() - 0.069, z, 0., self.f.cy - 0.085, self.f.cz + 0.012]);
        for i in 0..3 {
            self.s.cone(&s!("chest"), -0.020, self.sh.get() - 0.010 - i as f64 * 0.022, 0.083 + i as f64 * 0.005, 0.020,
                self.sh.get() - 0.025 - i as f64 * 0.022, 0.085 + i as f64 * 0.005, 0.003, 0.003, Dress::LEA, 0.001).mat(Sculpt::LEATHER);
        }
        self.bracers(q, Sculpt::LEATHER, 1);
        if q >= 2 {
            self.s.group_2(0.0088, Sculpt::CLOTH).blend(0.05).ball(&s!("chest"), 0., self.sh.get() - 0.018, -0.004, self.S.get() + 0.052, 0.062, 0.104,
                0xb8b8b8, 0.03).tint(1).ball(&s!("chest"), 0., self.sh.get() + 0.030, 0.012, 0.058, 0.080, 0.062, Dress::W, 0.).hole().box_(&s!("chest"), 0.,
                self.sh.get() - 0.110, 0., 0.4, 0.055, 0.4, 0.01, Dress::W, 0.).hole().box_(&s!("chest"), 0., self.sh.get() - 0.02, 0.10, 0.022, 0.12, 0.05,
                0.004, Dress::W, 0.).hole();
            self.s.group_2(0.0056, Sculpt::METAL).blend(0.05).ring(&s!("chest"), 0., self.sh.get() - 0.052, -0.004, self.S.get() + 0.040, 0.0070, 0.53,
                Dress::W, 0.003).tint(2);
            let y: f64 = self.f.cy - 0.010;
            for e in (-1..=1).step_by(2) {
                self.trim_line(&s!("chest"), 0.0045, &arr![0., y + 0.030, self.f.cz + 0.016, e as f64 * 0.030, y, self.f.cz + 0.014, 0., y - 0.034, self.f.cz
                    + 0.014, e as f64 * 0.052, y - 0.060, self.f.cz + 0.002]);
            }
            self.s.ball(&s!("chest"), 0.058, self.sh.get() - 0.010, 0.068, 0.015, 0.015, 0.009, Dress::W, 0.003).tint(2).mirror();
        }
        if q >= 3 {
            self.s.group_2(0.0076, Sculpt::CLOTH).blend(0.04).ball(&s!("chest"), 0., self.nk.get() - 0.045, -0.010, 0.078, 0.058, 0.074, Dress::W,
                0.02).tint(1).ball(&s!("chest"), 0., self.nk.get() - 0.020, -0.006, 0.066, 0.085, 0.062, Dress::W, 0.).hole().box_(&s!("chest"), 0.,
                self.nk.get() - 0.02, 0.075, 0.034, 0.09, 0.05, 0.004, Dress::W, 0.).hole();
            self.s.group_2(0.0090, Sculpt::CLOTH).blend(0.05);
            for e in 0..2 {
                let zz: f64 = if e == 0 { -0.112 } else { 0.098 };
                let zb: f64 = if e == 0 { -0.170 } else { 0.120 };
                let x: f64 = if e == 0 { 0.055 } else { 0.088 };
                self.s.sheet(&s!("legL"), x, self.b.leg.get() + 0.035, zz, x + 0.036, self.b.leg.get() * 0.30, zb, 0.058, 0.080, 0.012, 0.006, Dress::W,
                    0.01).tint(1).mirror();
            }
            self.s.group_2(0.0056, Sculpt::CLOTH);
            for e in 0..2 {
                let zb: f64 = if e == 0 { -0.171 } else { 0.121 };
                let x: f64 = if e == 0 { 0.091 } else { 0.124 };
                self.s.sheet(&s!("legL"), x, self.b.leg.get() * 0.325, zb + (if e == 0 { 0.002 } else { -0.001 }), x + 0.001, self.b.leg.get() * 0.298, zb,
                    0.081, 0.082, 0.0135, 0.006, Dress::W, 0.002).tint(2).mirror();
            }
            self.s.group_2(0.0086, Sculpt::CLOTH);
            self.s.cone(&s!("foreL"), self.ax(0.54), self.ay(0.54), 0., self.ax(0.97), self.ay(0.97), -0.012, 0.046, 0.088, Dress::W,
                0.02).tint(1).mirror().cone(&s!("foreL"), self.ax(0.60), self.ay(0.60), 0., self.ax(1.08), self.ay(1.08), -0.012, 0.034, 0.090, Dress::W,
                0.).hole().mirror();
            self.s.group_2(0.0050, Sculpt::GLOW);
            for i in 0..6 {
                let y: f64 = self.f.cy + 0.035 - i as f64 * 0.052;
                self.s.box_(&(if i < 3 { s!("chest") } else if i < 5 { s!("spine") } else { s!("hips") }), 0., y, self.front(y) + 0.006, 0.0080, 0.011, 0.004,
                    0.002, Dress::W, 0.001).tint(3).glow(0.8).turn(0., 0., if i % 2 == 0 { 0.785 } else { 0. });
            }
            self.pads(1, 1., Sculpt::METAL, 2, false);
        }
        if q >= 4 {
            self.halo(&s!("chest"), self.sh.get() - 0.02, -0.225, 0.150, 0.0072, 12, 0.085);
            self.s.group_2(0.0056, Sculpt::METAL);
            self.fan(&s!("chest"), 0.062, self.nk.get() - 0.020, -0.030, 0.5, 0.95, 1.75, 4, 0.135, 0.0100, Sculpt::METAL, 2);
            self.fan(&s!("armL"), self.S.get() + 0.075, self.sh.get() + 0.030, -0.004, 0.35, 0.25, 1.10, 4, 0.150, 0.0115, Sculpt::METAL, 2);
            self.s.group_2(0.0050, Sculpt::GLOW);
            for i in 0..9 {
                let a: f64 = i as f64 * 0.7;
                self.s.ball(&s!("legL"), 0.091 + a.sin() * 0.060, self.b.leg.get() * (0.36 + 0.06 * i as f64), -0.176
                    + self.b.leg.get() * (0.06 * i as f64) * 0.11, 0.0062, 0.0062, 0.0062, Dress::W, 0.001).tint(3).glow(1.).mirror();
            }
            self.s.ball(&s!("chest"), 0., self.sh.get() - 0.055, self.f.cz + 0.022, 0.020, 0.020, 0.010, Dress::W, 0.003).tint(3).glow(1.);
        }
    }
    /// Strips of leather or plate hanging over the thighs.
    pub fn tassets(&self, mat: i32, tint: i32, len: f64, rows: i32, rim: bool) {
        self.s.group_2(0.0068, mat);
        for i in 0..4 {
            let a: f64 = -0.35 + i as f64 * 0.72;
            let R: f64 = self.f.th + 0.032;
            let x: f64 = self.b.hip_w.get() + a.sin() * R;
            let z: f64 = a.cos() * R * 0.98 - 0.004;
            for k in 0..rows {
                let y: f64 = self.b.leg.get() + 0.012 - k as f64 * len * 0.62;
                self.s.box_(&s!("legL"), x + a.sin() * k as f64 * 0.007, y - len * 0.5, z + a.cos() * k as f64 * 0.007, 0.032 - k as f64 * 0.002, len * 0.5,
                    0.0065, 0.005, if k % 2 == 0 { Dress::W } else { 0xc4c4c4 }, 0.002).tint(tint).turn(-0.10 * a.cos(), a, 0.10 * a.sin()).mirror();
                if rim && k == rows - 1 {
                    self.s.box_(&s!("legL"), x + a.sin() * (k as f64 * 0.007 + 0.004), y - len * 0.96, z + a.cos() * (k as f64 * 0.007 + 0.004),
                        0.032 - k as f64 * 0.002, 0.006, 0.0075, 0.003, Dress::W, 0.001).mat(Sculpt::METAL).tint(2).turn(-0.10 * a.cos(), a,
                        0.10 * a.sin()).mirror();
                }
            }
        }
    }
    /// Leather: vest, strapped jerkin, studded coat, fur-collared hunter's garb, wyrmhide with horns and glowing seams.
    pub fn jerkin(&self, q: i32) {
        self.shirt(if q == 0 { 0.34 } else { 0.74 }, 0xcfc2a6);
        self.torso(0.014, 0.04, Sculpt::LEATHER, self.b.leg.get() * 0.90, 0.010, false);
        self.belt(max(q, 1), if q > 2 { 0x2e2624 } else { Dress::DARK });
        self.s.group_2(0.0062, Sculpt::LEATHER);
        if q >= 1 {
            self.s.ring(&s!("chest"), 0., self.f.cy - 0.070, 0.002, self.f.cx + 0.030, 0.0125, 0.60, Dress::DARK, 0.004).turn(0., 0., 0.78).box_(&s!("chest"),
                0.054, self.f.cy - 0.022, self.f.cz + 0.017, 0.016, 0.018, 0.008, 0.005, Dress::W, 0.002).mat(Sculpt::METAL).tint(2).turn(0., 0., 0.78);
            self.tassets(Sculpt::LEATHER, 1, 0.110, 1, q > 1);
            self.bracers(q, Sculpt::LEATHER, 1);
            self.s.group_2(0.0068, Sculpt::LEATHER);
            self.pads(min(q, 3), 1., Sculpt::LEATHER, 1, q >= 2);
        }
        if q >= 2 {
            self.s.group_2(0.0050, Sculpt::METAL);
            for j in 0..4 {
                for i in 0..3 {
                    let y: f64 = self.f.cy + 0.035 - j as f64 * 0.042;
                    let x: f64 = 0.022 + i as f64 * 0.036 + (j % 2) as f64 * 0.012;
                    let zz: f64 = self.f.cz + 0.012;
                    let u: f64 = x / (self.f.cx + 0.016);
                    if u > 0.82 { continue; }
                    let dy: f64 = (y - self.f.cy) / (self.f.ch + 0.01);
                    self.s.ball(&s!("chest"), x, y, 0.004 + zz * max(0.05, 1. - u * u - dy * dy).sqrt(), 0.0060, 0.0060, 0.0050, Dress::W,
                        0.001).tint(2).mirror();
                }
            }
        }
        if q >= 3 {
            self.s.group_2(0.0095, Sculpt::FUR).blend(0.04).ring(&s!("chest"), 0., self.sh.get() + 0.004, -0.012, self.S.get() - 0.058, 0.040, 0.80,
                if q == 4 { 0x5a5048 } else { 0xd8cbb4 }, 0.03).ball(&s!("chest"), 0.085, self.sh.get() + 0.006, -0.02, 0.070, 0.040, 0.070,
                if q == 4 { 0x5a5048 } else { 0xd8cbb4 }, 0.04).mirror().ball(&s!("chest"), 0., self.sh.get() + 0.02, 0.075, 0.035, 0.06, 0.05, Dress::W,
                0.).hole().ball(&s!("chest"), 0., self.nk.get(), 0., 0.060, 0.09, 0.055, Dress::W, 0.).hole();
            self.s.group_2(0.0060, Sculpt::FEATHER);
            self.fan(&s!("armL"), self.S.get() + 0.055, self.sh.get() + 0.020, -0.020, 0.75, -0.10, 0.75, 5, 0.150, 0.0135,
                if q == 4 { Sculpt::BONE } else { Sculpt::FEATHER }, if q == 4 { 0 } else { 2 });
            self.s.group_2(0.0050, Sculpt::GLOW).ball(&s!("chest"), 0., self.sh.get() - 0.040, self.f.cz + 0.012, 0.016, 0.020, 0.011, Dress::W,
                0.003).tint(3).glow(0.9);
            self.s.group_2(0.0052, Sculpt::METAL).ring(&s!("chest"), 0., self.sh.get() - 0.040, self.f.cz + 0.010, 0.021, 0.0045, 1., Dress::W,
                0.002).tint(2).turn(PI / 2., 0., 0.);
        }
        if q >= 4 {
            self.s.group_2(0.0062, Sculpt::BONE);
            for i in 0..3 {
                let x: f64 = self.S.get() + 0.030 + i as f64 * 0.030;
                let y: f64 = self.sh.get() + 0.040 - i as f64 * 0.026;
                self.s.cone(&s!("armL"), x, y, -0.004, x + 0.030 + i as f64 * 0.016, y + 0.062, -0.012, 0.020 - i as f64 * 0.002, 0.010, Dress::BONES_COL,
                    0.006).mirror().cone(&s!("armL"), x + 0.030 + i as f64 * 0.016, y + 0.062, -0.012, x + 0.024 + i as f64 * 0.022, y
                    + 0.120 - i as f64 * 0.014, -0.030, 0.010, 0.0015, Dress::BONES_COL, 0.004).mirror();
            }
            self.s.group_2(0.0050, Sculpt::GLOW);
            for e in (-1..=1).step_by(2) {
                let z: f64 = self.f.cz + 0.015;
                self.line(3, 0.0042, &s!("chest"), &arr![e as f64 * 0.020, self.f.cy + 0.060, z - 0.002, e as f64 * 0.062, self.f.cy + 0.020, z - 0.012,
                    e as f64 * 0.040, self.f.cy - 0.040, z - 0.008, e as f64 * 0.070, self.f.cy - 0.085, z - 0.030]);
                self.line(3, 0.0042, &s!("spine"), &arr![e as f64 * 0.034, self.f.wy + 0.030, self.f.wz + 0.010, e as f64 * 0.052, self.f.wy - 0.030, self.f.wz
                    + 0.000]);
            }
            for i in 0..6 {
                self.s.cone(&(if i < 3 { s!("chest") } else { s!("spine") }), 0., self.sh.get() - 0.02 - i as f64 * 0.052, -self.f.cz - 0.018, 0.,
                    self.sh.get() - 0.02 - i as f64 * 0.052 + 0.012, -self.f.cz - 0.062 + i as f64 * 0.004, 0.012, 0.002, Dress::BONES_COL,
                    0.003).mat(Sculpt::BONE);
            }
        }
    }
    pub fn line(&self, tint: i32, r: f64, bone: &Str, p: &Arr<f64>) {
        {
            let mut i: i32 = 0;
            while i + 5 < p.len() {
                self.s.cone(bone, p[i], p[i + 1], p[i + 2], p[i + 3], p[i + 4], p[i + 5], r, r, Dress::W, r * 0.4).tint(tint).glow(1.);
                i += 3;
            }
        }
    }
    /// Plate: breastplate, guard's harness, knight's plate, winged plate, sun king's plate.
    pub fn plate(&self, q: i32) {
        let cloth: i32 = if q < 2 { 0x5a5048 } else if q == 2 { 0x3c4460 } else if q == 3 { 0x3e2c52 } else { 0x5a2230 };
        self.s.group_2(0.0095, Sculpt::CLOTH);
        self.cover(0.005);
        self.sleeve(0.10, 0.92, self.f.ua + 0.010, self.f.wr + 0.008, cloth, Sculpt::CLOTH, 0, 0.03);
        self.s.blend(0.04).ball(&s!("chest"), 0., self.f.cy, 0.002, self.f.cx + 0.010, self.f.ch + 0.004, self.f.cz + 0.008, cloth, 0.04).ball(&s!("spine"),
            0., self.f.wy, 0.002, self.f.wx + 0.010, self.f.wh, self.f.wz + 0.008, cloth, 0.06).ball(&s!("hips"), 0., self.f.hy, 0., self.f.hx + 0.010,
            self.f.hh, self.f.hz + 0.008, cloth, 0.06).cone(&s!("legL"), self.b.hip_w.get() - 0.012, self.b.leg.get() + 0.02, 0., self.b.hip_w.get() + 0.010,
            self.b.leg.get() * 0.86, 0.004, self.f.th + 0.016, self.f.th + 0.026, cloth, 0.06).mirror().box_(&s!("hips"), 0., self.b.leg.get() * 0.86 - 0.142,
            0., 0.4, 0.135, 0.4, 0.002, Dress::W, 0.).hole().ball(&s!("chest"), 0., self.nk.get() - 0.01, 0., 0.060, 0.07, 0.055, Dress::W, 0.).hole();
        let g: f64 = 0.020;
        self.s.group_2(0.0076, Sculpt::METAL).blend(0.04).ball(&s!("chest"), 0., self.f.cy - 0.002, 0.004, self.f.cx + g, self.f.ch + 0.004, self.f.cz
            + g * 0.8, Dress::W, 0.03).tint(1).ball(&s!("spine"), 0., self.f.wy + 0.010, 0.004, self.f.wx + 0.018, self.f.wh, self.f.wz + 0.017, Dress::W,
            0.10).tint(1).cone(&s!("chest"), 0., self.f.cy + 0.050, self.f.cz + g * 0.35, 0., self.f.wy + 0.02, self.f.wz + g * 0.75, 0.012, 0.010, Dress::W,
            0.05).tint(1).ball(&s!("chest"), 0., self.nk.get() - 0.012, 0.012, 0.082, 0.085, 0.080, Dress::W, 0.).hole().ball(&s!("chest"), self.S.get()
            + 0.022, self.sh.get() - 0.015, 0., 0.064, 0.095, 0.12, Dress::W, 0.).hole().mirror().box_(&s!("spine"), 0., self.f.wy - 0.042 - 0.30, 0., 0.4,
            0.30, 0.4, 0.004, Dress::W, 0.).hole();
        self.belt(max(1, q), Dress::DARK);
        if q == 0 { return; }
        self.s.group_2(0.0060, Sculpt::METAL);
        for i in 0..3 {
            let y: f64 = self.f.wy + 0.062 - i as f64 * 0.034;
            let u: f64 = (y - self.f.wy - 0.010) / self.f.wh;
            let k: f64 = max(0.2, 1. - u * u).sqrt();
            self.s.ring(&s!("spine"), 0., y, 0.004, (self.f.wx + 0.019) * k + (if i == 0 { 0.006 } else { 0.002 }), 0.0062, (self.f.wz + 0.018) / (self.f.wx
                + 0.019), if i == 0 { Dress::W } else { 0xb8b8b8 }, 0.002).tint(if i == 0 { 2 } else { 1 });
        }
        self.s.ring(&s!("spine"), 0., self.f.wy - 0.040, 0.004, self.f.wx + 0.016, 0.0080, (self.f.wz + 0.018) / (self.f.wx + 0.019), Dress::W, 0.002).tint(2);
        self.s.ring(&s!("chest"), 0., self.sh.get() + 0.022, -0.006, 0.070, 0.021, 0.92, Dress::W, 0.003).tint(1).ring(&s!("chest"), 0., self.sh.get() + 0.040,
            -0.006, 0.068, 0.0065, 0.92, Dress::W, 0.002).tint(2);
        self.pads(min(1 + q, 3), 1.04 + q as f64 * 0.035, Sculpt::METAL, 1, true);
        self.bracers(q, Sculpt::METAL, 1);
        self.tassets(Sculpt::METAL, 1, 0.085, if q >= 2 { 2 } else { 1 }, true);
        if q >= 2 {
            self.s.group_2(0.0044, Sculpt::METAL);
            Fingers::sculpt(&self.s, &self.b, 1.22, Dress::W, -1, 0.0285 * self.b.hand.get());
            self.s.every(1, 0);
            self.s.ball(&s!("foreL"), self.ax(0.52) + 0.010, self.ay(0.52) + 0.006, 0., self.f.fa + 0.016, self.f.fa + 0.020, self.f.fa + 0.016, Dress::W,
                0.004).tint(1).mirror();
            for e in (-1..=1).step_by(2) {
                self.trim_line(&s!("chest"), 0.0056, &arr![0., self.f.cy - 0.040, self.f.cz + g * 0.98 + 0.010, e as f64 * 0.055, self.f.cy + 0.015, self.f.cz
                    + g * 0.7, e as f64 * 0.092, self.f.cy + 0.062, self.f.cz * 0.62 + g * 0.5]);
            }
            self.s.group_2(0.0050, if q > 2 { Sculpt::GLOW } else { Sculpt::GLOSS }).ball(&s!("chest"), 0., self.f.cy - 0.008, self.f.cz + g + 0.010, 0.020
                + q as f64 * 0.002, 0.020 + q as f64 * 0.002, 0.010, Dress::W, 0.003).tint(3).glow(if q > 2 { 1. } else { 0.2 });
            self.s.group_2(0.0052, Sculpt::METAL).ring(&s!("chest"), 0., self.f.cy - 0.008, self.f.cz + g + 0.008, 0.028 + q as f64 * 0.002, 0.0055, 1.,
                Dress::W, 0.002).tint(2).turn(PI / 2., 0., 0.);
        }
        if q >= 3 {
            self.s.group_2(0.0060, Sculpt::METAL);
            self.fan(&s!("armL"), self.S.get() + 0.068, self.sh.get() + 0.036, -0.010, 0.50, 0.10, 1.15, if q == 4 { 6 } else { 4 },
                if q == 4 { 0.235 } else { 0.165 }, 0.0135, Sculpt::METAL, 2);
        }
        if q >= 4 {
            self.halo(&s!("chest"), self.f.cy + 0.06, -0.235, 0.175, 0.0085, 16, 0.11);
            self.s.group_2(0.0052, Sculpt::GLOW);
            for e in (-1..=1).step_by(2) {
                self.line(3, 0.0044, &s!("chest"), &arr![e as f64 * 0.030, self.f.cy + 0.028, self.f.cz + g + 0.005, e as f64 * 0.070, self.f.cy + 0.072,
                    self.f.cz + g * 0.4, e as f64 * 0.100, self.f.cy + 0.092, 0.058]);
                self.line(3, 0.0044, &s!("chest"), &arr![e as f64 * 0.026, self.f.cy - 0.040, self.f.cz + g + 0.008, e as f64 * 0.060, self.f.cy - 0.076,
                    self.f.cz + g * 0.7]);
            }
            self.s.group_2(0.0058, Sculpt::METAL);
            self.fan(&s!("chest"), 0.060, self.sh.get() + 0.050, -0.028, 0.4, 1.05, 1.70, 3, 0.120, 0.0110, Sculpt::METAL, 2);
        }
    }
    /// Trousers and leg armor.
    pub fn legs(&self, l: wear::Line, q: i32) {
        let plate: bool = l == wear::Line::PLATE;
        let mat: i32 = if l == wear::Line::LEATHER { Sculpt::LEATHER } else { Sculpt::CLOTH };
        let t: i32 = if plate { 0 } else { 1 };
        let c: i32 = if plate { 0x4c4650 } else { Dress::W };
        let puff: f64 = if l == wear::Line::CLOTH && q > 1 { 0.010 } else { 0. };
        let ky: f64 = self.b.leg.get() * 0.535;
        self.s.group_2(0.0064, mat);
        self.cover_2(0.010, 0.050);
        if !self.hull.peek().is_null() { self.s.like(&Bare::skin(&self.f, self.man.get())); }
        self.s.blend(0.035).ball(&s!("hips"), 0., self.f.hy + 0.009, 0., self.f.hx + 0.010, self.f.hh + 0.012, self.f.hz + 0.011, c,
            0.05).tint(t).cone(&s!("legL"), self.b.hip_w.get() - 0.003, self.b.leg.get() + 0.005, 0., self.b.hip_w.get() + 0.010, ky + 0.02, 0.012, self.f.th
            + 0.012 + puff, self.f.kn + 0.012 + puff, c, 0.03).tint(t).mirror().cone(&s!("shinL"), self.b.hip_w.get() + 0.010, ky + 0.02, 0.012,
            self.b.hip_w.get() + 0.014, 0.115, -0.018, self.f.kn + 0.010 + puff, self.f.an + 0.007, c, 0.03).tint(t).mirror();
        if self.b == Cast::st().HERO {
            self.s.ring(&s!("hips"), 0., self.f.hy + 0.062, 0., self.f.hx - 0.006, 0.012, 0.76, Dress::DARK, 0.004).mat(Sculpt::LEATHER);
        }
        if q == 0 {
            self.s.group_2(0.0070, if mat == Sculpt::CLOTH { Sculpt::LEATHER } else { Sculpt::CLOTH }).ball(&s!("legL"), self.b.hip_w.get() + 0.012, ky + 0.05,
                0.044, 0.036, 0.044, 0.024, 0x7a6248, 0.006);
            return;
        }
        self.s.group_2(0.0066, if plate { Sculpt::METAL } else { Sculpt::LEATHER });
        if plate {
            self.s.cone(&s!("legL"), self.b.hip_w.get() + 0.002, self.b.leg.get() - 0.10, 0.006, self.b.hip_w.get() + 0.010, ky + 0.075, 0.014, self.f.th
                + 0.018, self.f.kn + 0.024, Dress::W, 0.006).tint(1).mirror().cone(&s!("shinL"), self.b.hip_w.get() + 0.011, ky - 0.055, 0.008,
                self.b.hip_w.get() + 0.014, 0.15, -0.014, self.f.ca + 0.017, self.f.an + 0.020, Dress::W, 0.006).tint(1).mirror();
            self.s.box_(&s!("legL"), self.b.hip_w.get(), self.b.leg.get() * 0.75, -0.13, 0.16, 0.3, 0.09, 0.01, Dress::W, 0.).hole().mirror();
        }
        self.s.ball(&s!("shinL"), self.b.hip_w.get() + 0.010, ky + 0.012, 0.028, self.f.kn + 0.006, 0.050, 0.048, if plate { Dress::W } else { Dress::LEA },
            0.008).tint(if plate { 1 } else { 0 }).mirror();
        self.s.group_2(0.0054, Sculpt::METAL).ring(&s!("shinL"), self.b.hip_w.get() + 0.011, ky - 0.038, 0.010, self.f.kn + 0.012, 0.0058, 1., Dress::W,
            0.002).tint(2).mirror();
        for i in 0..4 {
            let y0: f64 = self.b.leg.get() - 0.06 - i as f64 * 0.085;
            let y1: f64 = y0 - 0.085;
            if y1 < ky + 0.05 { break; }
            let u0: f64 = (self.b.leg.get() - y0) / (self.b.leg.get() - ky);
            let u1: f64 = (self.b.leg.get() - y1) / (self.b.leg.get() - ky);
            let R0: f64 = self.f.th + (self.f.kn - self.f.th) * u0 + 0.010 + puff;
            let R1: f64 = self.f.th + (self.f.kn - self.f.th) * u1 + 0.010 + puff;
            self.s.cone(&s!("legL"), self.b.hip_w.get() + 0.013 * u0 - 0.003 + R0, y0, 0.004, self.b.hip_w.get() + 0.013 * u1 - 0.003 + R1, y1, 0.008, 0.0048,
                0.0048, Dress::W, 0.002).tint(2).mirror();
        }
        if q >= 2 {
            self.s.group_2(0.0066, Sculpt::LEATHER).ring(&s!("legL"), self.b.hip_w.get() + 0.004, self.b.leg.get() * 0.74, 0.006, self.f.th
                + (if plate { 0.022 } else { 0.012 }), 0.012, 1., Dress::DARK, 0.003).box_(&s!("legL"), self.b.hip_w.get() + self.f.th + 0.026,
                self.b.leg.get() * 0.735, 0.006, 0.016, 0.036, 0.028, 0.008, Dress::LEA, 0.004);
            self.s.group_2(0.0050, if q > 2 { Sculpt::GLOW } else { Sculpt::GLOSS }).ball(&s!("shinL"), self.b.hip_w.get() + 0.010, ky + 0.014, 0.028_f64
                + 0.050, 0.013, 0.017, 0.009, Dress::W, 0.003).tint(3).glow(if q > 2 { 0.9 } else { 0.2 }).mirror();
        }
        if q >= 3 {
            self.s.group_2(0.0054, Sculpt::METAL);
            self.fan(&s!("shinL"), self.b.hip_w.get() + 0.055, ky + 0.020, 0.010, 0.6, 0.2, 1.1, 3, 0.085, 0.0090, Sculpt::METAL, 2);
        }
        if q >= 4 {
            self.s.group_2(0.0048, Sculpt::GLOW);
            self.line(3, 0.0040, &s!("shinL"), &arr![self.b.hip_w.get() + 0.012, ky - 0.07, 0.060, self.b.hip_w.get() + 0.013, 0.20, 0.032]);
            self.line(3, 0.0040, &s!("shinR"), &arr![-self.b.hip_w.get() - 0.012, ky - 0.07, 0.060, -self.b.hip_w.get() - 0.013, 0.20, 0.032]);
            self.line(3, 0.0040, &s!("legL"), &arr![self.b.hip_w.get() + 0.002, self.b.leg.get() - 0.12, self.f.th + 0.022, self.b.hip_w.get() + 0.010, ky
                + 0.09, self.f.kn + 0.034]);
            self.line(3, 0.0040, &s!("legR"), &arr![-self.b.hip_w.get() - 0.002, self.b.leg.get() - 0.12, self.f.th + 0.022, -self.b.hip_w.get() - 0.010, ky
                + 0.09, self.f.kn + 0.034]);
        }
    }
    /// Shoes, boots and plated shoes.
    pub fn feet(&self, l: wear::Line, q: i32) {
        let plate: bool = l == wear::Line::PLATE;
        let big: bool = self.b == Cast::st().FOLK;
        let x: f64 = self.b.hip_w.get() + 0.015;
        let top: f64 = self.b.leg.get() * (if q == 0 { 0.20 } else { 0.475 });
        let R: f64 = self.f.an + 0.008;
        let F: f64 = if big { 1.32 } else { 1. };
        let mat: i32 = if plate { Sculpt::METAL } else if l == wear::Line::CLOTH && q == 0 { Sculpt::CLOTH } else { Sculpt::LEATHER };
        self.s.group_2(0.0076, mat);
        self.cover_2(0.009, 0.018);
        if !self.hull.peek().is_null() { self.s.like(&Bare::skin(&self.f, self.man.get())); }
        self.s.cone(&s!("shinL"), x - 0.003, top, 0.002, x, 0.12, -0.022, if q == 0 { R + 0.006 } else { self.f.ca + 0.014 }, R + 0.003, Dress::W,
            0.02).tint(1).mirror();
        if q > 0 {
            self.s.cone(&s!("shinL"), x - 0.003, top + 0.005, 0.003, x - 0.002, top - 0.050, 0., self.f.ca + 0.020, self.f.ca + 0.015, 0xa8a8a8,
                0.010).tint(1).mirror();
        }
        self.s.cone(&s!("footL"), x, 0.072 * F, -0.032, x + 0.004, 0.050 * F, 0.080 * F, 0.040 * F, 0.035 * F, Dress::W,
            0.03).tint(1).mirror().ball(&s!("footL"), x + 0.005, 0.042 * F, 0.100 * F, 0.038 * F, 0.031 * F, 0.045 * F, Dress::W,
            0.03).tint(1).mirror().cone(&s!("footL"), x, 0.016, -0.045 * F, x + 0.005, 0.014, 0.105 * F, 0.035 * F, 0.037 * F, Dress::DARK,
            0.008).mat(Sculpt::LEATHER).mirror();
        self.s.box_(&s!("footL"), x, -0.03, 0.04, 0.12, 0.03, 0.26, 0.004, Dress::W, 0.).hole().mirror();
        if q == 0 { return; }
        self.s.group_2(0.0060, Sculpt::LEATHER);
        for i in 0..2 {
            let y: f64 = top * 0.58 - i as f64 * top * 0.20;
            self.s.ball(&s!("shinL"), x, y, -0.012 - i as f64 * 0.006, self.f.ca + 0.014 - i as f64 * 0.005, 0.0085, self.f.ca + 0.014 - i as f64 * 0.005,
                if plate { Dress::W } else { Dress::DARK }, 0.003).mat(if plate { Sculpt::METAL } else { Sculpt::LEATHER }).tint(if plate { 2 } else { 0 }).mirror().box_(&s!("shinL"), x + self.f.ca + 0.011 - i as f64 * 0.005, y, -0.010, 0.006, 0.010, 0.010, 0.003, Dress::W, 0.001).mat(Sculpt::METAL).tint(2).mirror();
        }
        self.s.group_2(0.0054, Sculpt::METAL).ring(&s!("shinL"), x - 0.003, top + 0.010, 0.003, self.f.ca + 0.020, 0.0060, 1., Dress::W,
            0.002).tint(2).mirror();
        if plate {
            for i in 0..4 {
                self.s.ball(&s!("footL"), x + 0.003, (0.074 - i as f64 * 0.008) * F, (0.012 + i as f64 * 0.032) * F, 0.043 * F, 0.024 * F, 0.026 * F,
                    if i % 2 == 0 { Dress::W } else { 0xc0c0c0 }, 0.002).tint(1).mirror();
            }
        }
        if q >= 2 {
            self.s.ball(&s!("footL"), x + 0.004, 0.060 * F, 0.128 * F, 0.020 * F, 0.014, 0.014, Dress::W, 0.003).tint(2).mirror().ball(&s!("shinL"), x - 0.002,
                top - 0.022, self.f.ca + 0.020, 0.012, 0.015, 0.008, Dress::W, 0.003).mat(if q > 2 { Sculpt::GLOW } else { Sculpt::GLOSS }).tint(3).glow(if q > 2 { 0.9 } else { 0.2 }).mirror();
        }
        if q >= 3 {
            self.s.group_2(0.0050, Sculpt::METAL);
            self.fan(&s!("shinL"), x + self.f.an + 0.012, 0.125, -0.030, 1.1, 0.35, 1.25, if q == 4 { 5 } else { 3 }, if q == 4 { 0.150 } else { 0.105 },
                0.0095, if q == 4 { Sculpt::GLOW } else { Sculpt::METAL }, if q == 4 { 3 } else { 2 });
            if q == 4 {
                for e in (-1..=1).step_by(2) {
                    self.line(3, 0.0046, &(if e > 0 { s!("footL") } else { s!("footR") }), &arr![e as f64 * (x + 0.042), 0.022, -0.030, e as f64 * (x + 0.044),
                        0.020, 0.060, e as f64 * (x + 0.030), 0.020, 0.118]);
                }
            }
        }
    }
    /// Cloaks hang from the soft cape bones and sway.
    pub fn cloak(&self, l: wear::Line, q: i32) {
        let cape: bool = self.r.find(&s!("capeA")) >= 0;
        if !cape { return; }
        let y0: f64 = self.sh.get() + 0.040;
        let w: f64 = self.f.cx / 0.130;
        let len: i32 = if l == wear::Line::LEATHER { if q < 2 { 2 } else { 3 } } else if q == 0 { 2 } else { 3 };
        let y_a: f64 = self.sh.get() - 0.235;
        let y_b: f64 = self.sh.get() - 0.475;
        let y_c: f64 = self.sh.get() - 0.725;
        let z_a: f64 = -0.158 - (self.f.cz - 0.086);
        let z_b: f64 = z_a - 0.032;
        let z_c: f64 = z_b - 0.022;
        self.s.group_2(0.0088, if l == wear::Line::LEATHER { Sculpt::LEATHER } else { Sculpt::CLOTH }).blend(0.05).ring(&s!("chest"), 0., self.sh.get()
            + 0.034, -0.008, 0.084 * (w + 1.) / 2., if q == 0 { 0.016 } else { 0.026 }, 0.88, Dress::W, 0.02).tint(1).sheet(&s!("capeA"), 0., y0, z_a + 0.083,
            0., y_a, z_a, 0.090 * w, 0.150 * w, 0.013, 0.004, Dress::W, 0.02).tint(1).sheet(&s!("capeB"), 0., y_a, z_a, 0., y_b, z_b, 0.150 * w, 0.180 * w,
            0.012, 0.009, Dress::W, 0.02).tint(1).from(0.004);
        if len > 2 && q < 4 {
            self.s.sheet(&s!("capeC"), 0., y_b, z_b, 0., y_c, z_c, 0.180 * w, 0.205 * w, 0.011, 0.014, Dress::W, 0.02).tint(1).from(0.009);
        }
        if q == 4 {
            for i in -2..=2 {
                self.s.sheet(&s!("capeC"), i as f64 * 0.076 * w, y_b + 0.015, z_b, i as f64 * 0.092 * w, y_c - (if i % 2 == 0 { 0.055 } else { -0.01 }),
                    z_c - 0.004, 0.042 * w, 0.022 * w, 0.011, 0.004, Dress::W, 0.012).tint(1);
            }
        }
        self.s.group_2(0.0055, Sculpt::METAL).ball(&s!("chest"), 0.062, self.sh.get() + 0.027, 0.058, 0.015, 0.015, 0.010, Dress::W,
            0.004).tint(2).mirror().cone(&s!("chest"), -0.060, self.sh.get() + 0.025, 0.064, 0., self.sh.get() + 0.011, 0.076, 0.004, 0.004, Dress::W,
            0.002).tint(2).mirror();
        if q == 0 { return; }
        self.s.group_2(0.0060, Sculpt::CLOTH).blend(0.05);
        let ye: f64 = if len > 2 { y_c } else { y_b };
        let ze: f64 = if len > 2 { z_c } else { z_b };
        let we: f64 = (if len > 2 { 0.205 } else { 0.180 }) * w;
        let be: Str = if len > 2 { s!("capeC") } else { s!("capeB") };
        if q < 4 {
            self.s.sheet(&be, 0., ye + 0.025, ze + 0.0015, 0., ye + 0.003, ze, we, we + 0.002, 0.014, if len > 2 { 0.014 } else { 0.009 }, Dress::W,
                0.004).tint(2);
        }
        if l == wear::Line::LEATHER || q >= 2 {
            let fur: i32 = if l == wear::Line::LEATHER { 0x8a7258 } else if q >= 3 { 0xe8e0d0 } else { 0xcabfa8 };
            self.s.group_2(0.0095, Sculpt::FUR).blend(0.05).ring(&s!("chest"), 0., self.sh.get() + 0.022, -0.020, self.S.get() - 0.070, 0.036, 0.85, fur,
                0.03).ball(&s!("chest"), 0.080, self.sh.get() + 0.018, -0.030, 0.075, 0.036, 0.072, fur, 0.04).mirror().ball(&s!("chest"), 0., self.sh.get()
                + 0.03, 0.080, 0.040, 0.07, 0.05, Dress::W, 0.).hole().ball(&s!("chest"), 0., self.nk.get(), 0., 0.060, 0.09, 0.055, Dress::W, 0.).hole();
        }
        if q >= 2 {
            self.s.group_2(0.0050, if q > 2 { Sculpt::GLOW } else { Sculpt::GLOSS }).ball(&s!("chest"), 0., self.sh.get() + 0.009, 0.082, 0.013, 0.013, 0.008,
                Dress::W, 0.002).tint(3).glow(if q > 2 { 1. } else { 0.2 });
        }
        if q >= 3 {
            self.s.group_2(0.0054, Sculpt::METAL).blend(0.05);
            for e in (-1..=1).step_by(2) {
                self.s.cone(&s!("capeA"), e as f64 * 0.100 * w, y0 - 0.03, z_a + 0.072, e as f64 * 0.150 * w, y_a, z_a - 0.002, 0.0062, 0.0062, Dress::W,
                    0.002).tint(2).cone(&s!("capeB"), e as f64 * 0.150 * w, y_a, z_a - 0.002, e as f64 * 0.180 * w, y_b, z_b - 0.002, 0.0062, 0.0062, Dress::W,
                    0.002).tint(2);
                if q == 3 {
                    self.s.cone(&s!("capeC"), e as f64 * 0.180 * w, y_b, z_b - 0.002, e as f64 * 0.205 * w, y_c, z_c, 0.0062, 0.0062, Dress::W, 0.002).tint(2);
                }
            }
            self.s.group_2(0.0050, Sculpt::GLOW).blend(0.05);
            let y: f64 = y_a + 0.02;
            let z: f64 = z_a - 0.016;
            for i in 0..8 {
                let a: f64 = i as f64 * PI / 4. + PI / 2.;
                let R: f64 = if i % 2 == 0 { 0.070 } else { 0.036 };
                self.s.cone(&s!("capeA"), a.cos() * 0.012, y + a.sin() * 0.012, z, a.cos() * R, y + a.sin() * R, z - a.sin() * 0.008, 0.0062, 0.0020, Dress::W,
                    0.002).tint(3).glow(0.9);
            }
        }
        if q >= 4 {
            self.s.group_2(0.0050, Sculpt::GLOW).blend(0.05);
            let n: Random = Random::new(9);
            for i in 0..26 {
                let t: f64 = n.next_double() * 0.9;
                let x: f64 = (n.next_double() * 2. - 1.) * (0.10 + t * 0.08) * w;
                let yy: f64 = y_a - t * (y_a - y_c) + 0.08;
                let zz: f64 = if yy > y_b { z_a + (z_b - z_a) * (y_a - yy) / (y_a - y_b) } else { z_b + (z_c - z_b) * (y_b - yy) / (y_b - y_c) };
                let R: f64 = 0.003 + n.next_double() * 0.004;
                self.s.ball(&(if yy > y_a { s!("capeA") } else if yy > y_b { s!("capeB") } else { s!("capeC") }), x, yy, (if yy > y_a { z_a
                    + (yy - y_a) * 0.3 } else { zz }) - 0.016, R, R, R, Dress::W, 0.001).tint(3).glow(1.);
            }
            for i in -2..=2 {
                self.s.ball(&s!("capeC"), i as f64 * 0.092 * w, y_c - (if i % 2 == 0 { 0.055 } else { -0.01 }), z_c - 0.006, 0.008, 0.020, 0.006, Dress::W,
                    0.002).tint(3).glow(1.);
            }
            self.s.group_2(0.0076, Sculpt::CLOTH).ball(&s!("chest"), 0., self.nk.get() - 0.030, -0.014, 0.092, 0.080, 0.084, Dress::W,
                0.02).tint(1).ball(&s!("chest"), 0., self.nk.get() - 0.005, 0.006, 0.080, 0.110, 0.078, Dress::W, 0.).hole().box_(&s!("chest"), 0.,
                self.nk.get(), 0.085, 0.2, 0.2, 0.06, 0.004, Dress::W, 0.).hole();
        }
        if l == wear::Line::PLATE && q >= 1 {
            self.s.group_2(0.0062, Sculpt::METAL).ball(&s!("chest"), 0.092, self.sh.get() + 0.020, 0.040, 0.032, 0.032, 0.016, Dress::W,
                0.004).tint(1).mirror().ring(&s!("chest"), 0.092, self.sh.get() + 0.020, 0.046, 0.026, 0.0050, 1., Dress::W, 0.002).tint(2).turn(PI / 2., 0.,
                0.).mirror();
        }
    }
    /// Caps, hoods, hats and helmets.
    pub fn head(&self, l: wear::Line, q: i32) {
        let X: f64 = self.f.h_x;
        let Y: f64 = self.f.h_y;
        let Z: f64 = self.f.h_z;
        let y: f64 = self.f.hd_y;
        let z: f64 = self.f.hd_z;
        let m: f64 = X / 0.124;
        let e: i32 = 0;
        match l {
            wear::Line::CLOTH => {
                match q {
                    0 => {
                        self.s.group_2(0.0070, Sculpt::CLOTH).ball(&s!("head"), 0., y + 0.010, z, X + 0.010, Y + 0.004, Z + 0.010, Dress::W,
                            0.01).tint(1).box_(&s!("head"), 0., y - 0.118 * m, z, 0.3, 0.150 * m, 0.3, 0.002, Dress::W, 0.).hole().turn(-0.16, 0., 0.);
                        self.s.group_2(0.0062, Sculpt::CLOTH).ring(&s!("head"), 0., y + 0.034 * m, z, X + 0.008, 0.013, 1.10, 0xb0b0b0,
                            0.004).tint(1).turn(-0.16, 0., 0.).ball(&s!("head"), 0., y + 0.020 * m, z - Z - 0.016, 0.018, 0.018, 0.014, 0xb0b0b0,
                            0.006).tint(1).cone(&s!("head"), 0.006, y + 0.02 * m, z - Z - 0.02, 0.034, y - 0.07 * m, z - Z - 0.036, 0.012, 0.007, 0xb0b0b0,
                            0.004).tint(1).cone(&s!("head"), -0.006, y + 0.02 * m, z - Z - 0.02, -0.026, y - 0.085 * m, z - Z - 0.040, 0.012, 0.007, 0xb0b0b0,
                            0.004).tint(1);
                    }
                    1 | 2 => {
                        self.hood(m, q);
                        if q == 2 {
                            self.s.group_2(0.0050, Sculpt::METAL).ring(&s!("head"), 0., y + 0.058 * m, z + 0.012, X + 0.010, 0.0055, 1.05, Dress::W,
                                0.002).tint(2).turn(-0.30, 0., 0.);
                            self.s.group_2(0.0048, Sculpt::GLOSS).ball(&s!("head"), 0., y + 0.040 * m, z + Z + 0.022, 0.012, 0.016, 0.008, Dress::W,
                                0.002).tint(3).glow(0.35);
                        }
                    }
                    3 => {
                        self.s.group_2(0.0082, Sculpt::CLOTH).ball(&s!("head"), 0., y + 0.052 * m, z, X * 2.05, 0.0135, Z * 1.95, Dress::W,
                            0.02).tint(1).turn(-0.10, 0., 0.05).ball(&s!("head"), 0., y + 0.070 * m, z, X + 0.014, 0.060 * m, Z + 0.012, Dress::W,
                            0.02).tint(1).cone(&s!("head"), 0., y + 0.09 * m, z, 0.012, y + 0.22 * m, z - 0.02, X * 0.92, X * 0.62, Dress::W,
                            0.02).tint(1).cone(&s!("head"), 0.012, y + 0.22 * m, z - 0.02, -0.012, y + 0.34 * m, z - 0.07, X * 0.62, X * 0.32, Dress::W,
                            0.02).tint(1).cone(&s!("head"), -0.012, y + 0.34 * m, z - 0.07, 0.050, y + 0.37 * m, z - 0.17, X * 0.32, 0.006, Dress::W,
                            0.02).tint(1).ball(&s!("head"), 0., y - 0.06 * m, z, X + 0.004, 0.12 * m, Z + 0.002, Dress::W, 0.).hole();
                        self.s.group_2(0.0058, Sculpt::METAL).ring(&s!("head"), 0., y + 0.098 * m, z, X + 0.008, 0.011, 0.98, Dress::W,
                            0.003).tint(2).ring(&s!("head"), 0., y + 0.052 * m, z, X * 2.05, 0.0060, 0.95, Dress::W, 0.002).tint(2).turn(-0.10, 0., 0.05);
                        self.s.group_2(0.0050, Sculpt::GLOW);
                        self.star(&s!("head"), 0., y + 0.118 * m, z + Z + 0.022, 0.036);
                        self.s.ball(&s!("head"), 0.054, y + 0.366 * m, z - 0.182, 0.014, 0.014, 0.014, Dress::W, 0.002).tint(3).glow(1.);
                    }
                    _ => {
                        self.s.group_2(0.0050, Sculpt::METAL).ring(&s!("head"), 0., y + 0.048 * m, z, X + 0.012, 0.0070, 1.10, Dress::W,
                            0.002).tint(2).turn(-0.14, 0., 0.);
                        self.fan(&s!("head"), X * 0.82, y + 0.060 * m, z + 0.040, 0.5, 1.05, 1.45, 3, 0.085, 0.0070, Sculpt::METAL, 2);
                        self.s.group_2(0.0048, Sculpt::GLOW);
                        for i in 0..9 {
                            let a: f64 = (i * 2) as f64 * PI / 9.;
                            let R: f64 = X + 0.062;
                            let h: f64 = if i == 0 { 0.040 } else { 0.020 + 0.012 * (i % 2) as f64 };
                            let cx: f64 = a.sin() * R;
                            let cz: f64 = z + a.cos() * R * 1.08;
                            let cy: f64 = y + 0.115 * m;
                            self.s.cone(&s!("head"), cx, cy - h * 0.6, cz, cx, cy, cz, 0.002, 0.010, Dress::W, 0.001).tint(3).glow(1.).cone(&s!("head"), cx,
                                cy, cz, cx, cy + h, cz, 0.010, 0.0015, Dress::W, 0.001).tint(3).glow(1.);
                        }
                        self.s.ball(&s!("head"), 0., y + 0.035 * m, z + Z + 0.022, 0.013, 0.018, 0.009, Dress::W, 0.002).tint(3).glow(1.);
                        self.s.group_2(0.0056, Sculpt::GLOW).ring(&s!("head"), 0., y + 0.02, z - Z - 0.075, 0.135 * m, 0.0056, 1., Dress::W,
                            0.002).tint(3).glow(1.).turn(PI / 2., 0., 0.);
                    }
                }
            }
            wear::Line::LEATHER => {
                match q {
                    0 => {
                        self.s.group_2(0.0070, Sculpt::LEATHER).ball(&s!("head"), 0., y + 0.012, z, X + 0.011, Y + 0.006, Z + 0.011, Dress::W,
                            0.01).tint(1).box_(&s!("head"), 0., y - 0.112 * m, z, 0.3, 0.150 * m, 0.3, 0.002, Dress::W, 0.).hole().turn(-0.12, 0.,
                            0.).ball(&s!("head"), 0., y + Y + 0.012, z, 0.014, 0.010, 0.014, Dress::W, 0.004).mat(Sculpt::METAL).tint(2);
                    }
                    1 => {
                        self.s.group_2(0.0076, Sculpt::LEATHER).ball(&s!("head"), 0., y + 0.050 * m, z, X * 1.75, 0.012, Z * 1.85, Dress::W,
                            0.02).tint(1).turn(-0.08, 0., 0.).ball(&s!("head"), 0., y + 0.085 * m, z - 0.004, X + 0.012, 0.068 * m, Z + 0.010, Dress::W,
                            0.02).tint(1).ball(&s!("head"), 0., y + 0.168 * m, z, 0.028, 0.016, 0.070, Dress::W, 0.).hole().ball(&s!("head"), 0., y - 0.06 * m,
                            z, X + 0.003, 0.118 * m, Z + 0.002, Dress::W, 0.).hole().ring(&s!("head"), 0., y + 0.070 * m, z, X + 0.008, 0.010, 1.02,
                            Dress::DARK, 0.003);
                        self.s.group_2(0.0054, Sculpt::FEATHER).cone(&s!("head"), X + 0.012, y + 0.070 * m, z - 0.02, X + 0.060, y + 0.17 * m, z - 0.10, 0.006,
                            0.016, Dress::W, 0.003).tint(2).cone(&s!("head"), X + 0.060, y + 0.17 * m, z - 0.10, X + 0.060, y + 0.24 * m, z - 0.19, 0.016,
                            0.002, Dress::W, 0.003).tint(2);
                    }
                    2 => {
                        self.coif(m);
                        self.s.group_2(0.0050, Sculpt::METAL);
                        for i in 0..7 {
                            let a: f64 = -1.2 + i as f64 * 0.4;
                            self.s.ball(&s!("head"), a.sin() * (X + 0.010), y + 0.052 * m, z + a.cos() * (Z + 0.012), 0.0065, 0.0065, 0.0065, Dress::W,
                                0.001).tint(2);
                        }
                        self.s.ring(&s!("head"), 0.040 * m / 0.8, y + 0.085 * m, z + Z * 0.86, 0.026, 0.0075, 1., Dress::W, 0.002).tint(2).turn(1.15, 0.25,
                            0.).mirror();
                        self.s.group_2(0.0048, Sculpt::GLOSS).ball(&s!("head"), 0.040 * m / 0.8, y + 0.085 * m, z + Z * 0.86, 0.022, 0.010, 0.022, Dress::W,
                            0.001).tint(3).glow(0.3).turn(1.15, 0.25, 0.).mirror();
                    }
                    3 => {
                        self.s.group_2(0.0070, Sculpt::LEATHER).ring(&s!("head"), 0., y + 0.046 * m, z, X + 0.012, 0.012, 1.10, Dress::DARK, 0.003).turn(-0.14,
                            0., 0.);
                        self.antlers(m, 0xd8c09a);
                        self.s.group_2(0.0050, Sculpt::GLOW).ball(&s!("head"), 0., y + 0.034 * m, z + Z + 0.024, 0.013, 0.018, 0.009, Dress::W,
                            0.002).tint(3).glow(0.9);
                        self.s.group_2(0.0066, Sculpt::FUR).ball(&s!("head"), X + 0.012, y + 0.025 * m, z - 0.02, 0.022, 0.034, 0.040, 0xcabfa8, 0.01).mirror();
                    }
                    _ => {
                        self.s.group_2(0.0070, Sculpt::BONE).ball(&s!("head"), 0., y + 0.040 * m, z - 0.006, X + 0.020, 0.094 * m + 0.012, Z + 0.024,
                            Dress::BONES_COL, 0.02).cone(&s!("head"), 0., y + 0.055 * m, z + Z, 0., y + 0.020 * m, z + Z + 0.072, 0.058 * m, 0.034 * m,
                            Dress::BONES_COL, 0.03).ball(&s!("head"), 0., y - 0.085 * m, z, X + 0.006, 0.125 * m, Z + 0.010, Dress::W,
                            0.).hole().ball(&s!("head"), 0.040 * m, y + 0.062 * m, z + Z + 0.026, 0.015, 0.012, 0.022, Dress::W, 0.).hole().mirror();
                        for i in 0..4 {
                            self.s.cone(&s!("head"), 0.012 + i as f64 * 0.013, y + 0.004 * m, z + Z + 0.072 - i as f64 * 0.018, 0.013 + i as f64 * 0.014,
                                y - 0.030 * m, z + Z + 0.074 - i as f64 * 0.018, 0.0062, 0.001, Dress::BONES_COL, 0.002).mirror();
                        }
                        self.s.group_2(0.0066, Sculpt::BONE);
                        for i in 0..2 {
                            let x0: f64 = X * 0.80;
                            let y0: f64 = y + (0.095 - i as f64 * 0.05) * m;
                            let l0: f64 = if i == 0 { 1. } else { 0.62 };
                            self.s.cone(&s!("head"), x0, y0, z - 0.02, x0 + 0.075 * l0, y0 + 0.065 * l0, z - 0.085 * l0, 0.024 * (1. - i as f64 * 0.25), 0.016,
                                0x5a4a44, 0.008).mirror().cone(&s!("head"), x0 + 0.075 * l0, y0 + 0.065 * l0, z - 0.085 * l0, x0 + 0.085 * l0, y0 + 0.165 * l0,
                                z - 0.175 * l0, 0.016, 0.002, 0x3a2e2c, 0.006).mirror();
                        }
                        self.s.group_2(0.0048, Sculpt::GLOW).ball(&s!("head"), 0.040 * m, y + 0.062 * m, z + Z + 0.016, 0.010, 0.008, 0.012, Dress::W,
                            0.001).tint(3).glow(1.).mirror();
                    }
                }
            }
            _ => {
                self.s.group_2(0.0068, Sculpt::METAL).ball(&s!("head"), 0., y + 0.012, z, X + 0.016, Y + 0.012, Z + 0.016, Dress::W, 0.01).tint(1);
                if q == 0 {
                    self.s.box_(&s!("head"), 0., y - 0.108 * m, z, 0.3, 0.150 * m, 0.3, 0.002, Dress::W, 0.).hole().turn(-0.10, 0., 0.).ring(&s!("head"), 0., y
                        + 0.046 * m, z, X + 0.016, 0.0085, 1.08, 0xb0b0b0, 0.003).tint(1).turn(-0.10, 0., 0.);
                    return;
                }
                self.s.ball(&s!("head"), 0., y - 0.055 * m, z + 0.118 * m, 0.090 * m, 0.098 * m, 0.130 * m, Dress::W, 0.).hole().box_(&s!("head"), 0.,
                    y - 0.245 * m, z, 0.3, 0.150 * m, 0.3, 0.002, Dress::W, 0.).hole().ball(&s!("head"), X + 0.02, y - 0.012 * m, z - 0.02, 0.055, 0.034,
                    0.048, Dress::W, 0.).hole().mirror().cone(&s!("head"), X * 0.80, y - 0.02 * m, z + 0.062 * m, X * 0.56, y - 0.100 * m, z + 0.092 * m,
                    0.020 * m, 0.012 * m, Dress::W, 0.012).tint(1).mirror().cone(&s!("head"), 0., y + 0.060 * m, z + Z + 0.012, 0., y - 0.020 * m, z + Z
                    + 0.030, 0.012, 0.009, Dress::W, 0.008).tint(1);
                self.s.group_2(0.0052, Sculpt::METAL).ring(&s!("head"), 0., y + 0.040 * m, z + 0.002, X + 0.016, 0.0070, 1.08, Dress::W,
                    0.002).tint(2).turn(-0.24, 0., 0.);
                self.s.cone(&s!("head"), 0., y + 0.055 * m, z + Z + 0.018, 0., y + Y + 0.022, z + 0.02, 0.0085, 0.0085, Dress::W,
                    0.004).tint(2).cone(&s!("head"), 0., y + Y + 0.022, z + 0.02, 0., y + 0.05 * m, z - Z - 0.018, 0.0085, 0.0085, Dress::W, 0.004).tint(2);
                if q == 2 {
                    self.s.group_2(0.0066, Sculpt::HAIR);
                    for i in 0..11 {
                        let a: f64 = -0.75 + i as f64 * 0.24;
                        let R0: f64 = Y + 0.020;
                        let R1: f64 = Y + 0.085 + 0.02 * (i as f64 * 1.7).sin();
                        self.s.cone(&s!("head"), 0., y + 0.010 + a.cos() * R0, z - a.sin() * (R0 - 0.004), 0., y + 0.010 + a.cos() * R1, z - (a
                            + 0.22).sin() * R1, 0.017, 0.006, Dress::W, 0.010).tint(3);
                    }
                }
                if q >= 3 {
                    self.s.group_2(0.0054, Sculpt::METAL);
                    self.fan(&s!("head"), X + 0.012, y + 0.030 * m, z - 0.010, 0.85, 0.45, 1.35, if q == 4 { 6 } else { 5 },
                        if q == 4 { 0.215 } else { 0.165 }, 0.0125, Sculpt::METAL, 2);
                    self.s.group_2(0.0048, Sculpt::GLOW).ball(&s!("head"), 0., y + 0.062 * m, z + Z + 0.026, 0.013, 0.018, 0.009, Dress::W,
                        0.002).tint(3).glow(1.);
                }
                if q >= 4 {
                    self.s.group_2(0.0052, Sculpt::METAL);
                    for i in 0..9 {
                        let a: f64 = -1.6 + i as f64 * 0.4;
                        let h: f64 = if i == 4 { 0.082 } else { 0.046 + 0.016 * (i % 2) as f64 };
                        let cx: f64 = a.sin() * (X + 0.012);
                        let cz: f64 = z + a.cos() * (Z + 0.014);
                        self.s.cone(&s!("head"), cx, y + 0.055 * m, cz, cx * 1.16, y + 0.055 * m + h, z + (cz - z) * 1.16, 0.0110, 0.002, Dress::W,
                            0.003).tint(2);
                    }
                    self.halo(&s!("head"), y + 0.055, z - Z - 0.060, 0.165 * m, 0.0065, 12, 0.06);
                }
            }
        }
    }
    pub fn star(&self, bone: &Str, x: f64, y: f64, z: f64, R: f64) {
        for i in 0..4 {
            let a: f64 = i as f64 * PI / 2.;
            self.s.cone(bone, x, y, z, x + a.sin() * R, y + a.cos() * R, z, R * 0.26, R * 0.05, Dress::W, 0.002).tint(3).glow(1.);
        }
    }
    pub fn hood(&self, m: f64, q: i32) {
        let X: f64 = self.f.h_x;
        let Y: f64 = self.f.h_y;
        let Z: f64 = self.f.h_z;
        let y: f64 = self.f.hd_y;
        let z: f64 = self.f.hd_z;
        self.s.group_2(0.0082, Sculpt::CLOTH).blend(0.04).ball(&s!("head"), 0., y + 0.012 * m, z - 0.012, X + 0.024, Y + 0.022, Z + 0.022, Dress::W,
            0.03).tint(1).cone(&s!("head"), 0., y + 0.115 * m, z - 0.055 * m, 0., y + 0.175 * m, z - 0.19 * m, 0.070 * m, 0.012, Dress::W,
            0.05).tint(1).cone(&s!("head"), 0., y - 0.115 * m, z - 0.02, 0., y - 0.150 * m, z - 0.012, 0.105 * m, 0.122 * m, Dress::W,
            0.05).tint(1).ball(&s!("head"), 0., y - 0.040 * m, z + 0.128 * m, 0.100 * m, 0.118 * m, 0.125 * m, Dress::W, 0.).hole().ball(&s!("head"), X
            + 0.038, y + 0., z - 0.02, 0.055, 0.036, 0.05, Dress::W, 0.).hole().mirror();
        self.s.group_2(0.0054, Sculpt::CLOTH);
        for i in 0_i32..14 {
            let a: f64 = i as f64 * PI * 2. / 14.;
            let b2: f64 = a + PI * 2. / 14.;
            if ((a + b2) / 2.).cos() < -0.72 { continue; }
            self.s.cone(&s!("head"), a.sin() * 0.098 * m, y - 0.036 * m + a.cos() * 0.115 * m, z + (0.078 - 0.028 * a.sin().abs()) * m + 0.012,
                b2.sin() * 0.098 * m, y - 0.036 * m + b2.cos() * 0.115 * m, z + (0.078 - 0.028 * b2.sin().abs()) * m + 0.012, 0.0072, 0.0072, Dress::W,
                0.003).tint(2);
        }
    }
    pub fn coif(&self, m: f64) {
        let X: f64 = self.f.h_x;
        let Y: f64 = self.f.h_y;
        let Z: f64 = self.f.h_z;
        let y: f64 = self.f.hd_y;
        let z: f64 = self.f.hd_z;
        self.s.group_2(0.0072, Sculpt::LEATHER).blend(0.04).ball(&s!("head"), 0., y + 0.010, z, X + 0.013, Y + 0.010, Z + 0.013, Dress::W,
            0.02).tint(1).cone(&s!("head"), X * 0.86, y - 0.02 * m, z + 0.02, X * 0.66, y - 0.125 * m, z + 0.035, 0.030 * m, 0.016 * m, Dress::W,
            0.02).tint(1).mirror().ball(&s!("head"), 0., y - 0.050 * m, z + 0.120 * m, 0.100 * m, 0.108 * m, 0.130 * m, Dress::W, 0.).hole().ball(&s!("head"),
            X + 0.02, y - 0.002 * m, z - 0.02, 0.055, 0.034, 0.048, Dress::W, 0.).hole().mirror().box_(&s!("head"), 0., y - 0.255 * m, z, 0.3, 0.15 * m, 0.3,
            0.002, Dress::W, 0.).hole();
    }
    pub fn antlers(&self, m: f64, c: i32) {
        let X: f64 = self.f.h_x * 0.72;
        let y: f64 = self.f.hd_y + 0.075 * m;
        let z: f64 = self.f.hd_z - 0.005;
        let p: Arr<Arr<f64>> = arr![arr![0., 0., 0., 0.045, 0.10, -0.045, 0.015, 0.013], arr![0.045, 0.10, -0.045, 0.125, 0.19, -0.055, 0.013, 0.010],
            arr![0.125, 0.19, -0.055, 0.135, 0.30, -0.010, 0.010, 0.002], arr![0.045, 0.10, -0.045, 0.040, 0.19, 0.010, 0.010, 0.002], arr![0.125, 0.19,
            -0.055, 0.195, 0.245, -0.090, 0.008, 0.002], arr![0.090, 0.150, -0.050, 0.150, 0.160, 0.000, 0.008, 0.002]];
        self.s.group_2(0.0058, Sculpt::BONE);
        for a in p.slice() {
            self.s.cone(&s!("head"), X + a[0] * m, y + a[1] * m, z + a[2] * m, X + a[3] * m, y + a[4] * m, z + a[5] * m, a[6], a[7], c, 0.006).mirror();
        }
    }
}

/// Measures of a body: chest, waist and hips as height, half width, half height and half depth; then radii of arms and legs; then the head.
#[derive(Default)]
#[repr(C)]
pub struct Fit {
    pub b: Ref<Biped>,
    pub cy: f64,
    pub cx: f64,
    pub ch: f64,
    pub cz: f64,
    pub wy: f64,
    pub wx: f64,
    pub wh: f64,
    pub wz: f64,
    pub hy: f64,
    pub hx: f64,
    pub hh: f64,
    pub hz: f64,
    pub ua: f64,
    pub fa: f64,
    pub wr: f64,
    pub th: f64,
    pub kn: f64,
    pub ca: f64,
    pub an: f64,
    pub hd_y: f64,
    pub hd_z: f64,
    pub h_x: f64,
    pub h_y: f64,
    pub h_z: f64,
    pub k: f64,
}
impl rt::Obj for Fit {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 191, name: "hp.Dress$Fit", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.b, to); }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.b, &o.b) && rt::Key::same(&self.cy, &o.cy) && rt::Key::same(&self.cx, &o.cx) && rt::Key::same(&self.ch, &o.ch)
            && rt::Key::same(&self.cz, &o.cz) && rt::Key::same(&self.wy, &o.wy) && rt::Key::same(&self.wx, &o.wx) && rt::Key::same(&self.wh, &o.wh)
            && rt::Key::same(&self.wz, &o.wz) && rt::Key::same(&self.hy, &o.hy) && rt::Key::same(&self.hx, &o.hx) && rt::Key::same(&self.hh, &o.hh)
            && rt::Key::same(&self.hz, &o.hz) && rt::Key::same(&self.ua, &o.ua) && rt::Key::same(&self.fa, &o.fa) && rt::Key::same(&self.wr, &o.wr)
            && rt::Key::same(&self.th, &o.th) && rt::Key::same(&self.kn, &o.kn) && rt::Key::same(&self.ca, &o.ca) && rt::Key::same(&self.an, &o.an)
            && rt::Key::same(&self.hd_y, &o.hd_y) && rt::Key::same(&self.hd_z, &o.hd_z) && rt::Key::same(&self.h_x, &o.h_x) && rt::Key::same(&self.h_y, &o.h_y)
            && rt::Key::same(&self.h_z, &o.h_z) && rt::Key::same(&self.k, &o.k))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.b)), rt::Key::hash(&self.cy)), rt::Key::hash(&self.cx)), rt::Key::hash(&self.ch)), rt::Key::hash(&self.cz)), rt::Key::hash(&self.wy)), rt::Key::hash(&self.wx)), rt::Key::hash(&self.wh)), rt::Key::hash(&self.wz)), rt::Key::hash(&self.hy)), rt::Key::hash(&self.hx)), rt::Key::hash(&self.hh)), rt::Key::hash(&self.hz)), rt::Key::hash(&self.ua)), rt::Key::hash(&self.fa)), rt::Key::hash(&self.wr)), rt::Key::hash(&self.th)), rt::Key::hash(&self.kn)), rt::Key::hash(&self.ca)), rt::Key::hash(&self.an)), rt::Key::hash(&self.hd_y)), rt::Key::hash(&self.hd_z)), rt::Key::hash(&self.h_x)), rt::Key::hash(&self.h_y)), rt::Key::hash(&self.h_z)), rt::Key::hash(&self.k)))
    }
}
#[allow(dead_code)]
impl Fit {
    pub fn new(b: &Ref<Biped>, cy: f64, cx: f64, ch: f64, cz: f64, wy: f64, wx: f64, wh: f64, wz: f64, hy: f64, hx: f64, hh: f64, hz: f64, ua: f64, fa: f64,
        wr: f64, th: f64, kn: f64, ca: f64, an: f64, hd_y: f64, hd_z: f64, h_x: f64, h_y: f64, h_z: f64, k: f64) -> Ref<Fit> {
        Ref::new(Fit {
            b: b.clone(), cy, cx, ch, cz, wy, wx, wh, wz, hy, hx, hh, hz, ua, fa, wr, th, kn, ca, an, hd_y, hd_z, h_x, h_y, h_z, k
        })
    }
}

