#[allow(unused_imports)]
use crate::prelude::*;

/// World-space trees. All random draws are independent of the receiving chunk's clip rectangle.
pub struct Grove;
/// What all of `Grove` share.
#[derive(Default)]
pub struct GroveStatics {
    /// Everything a tree can be, in the order of Kind in ecology.rs.
    pub KINDS: Fin<List<Str>>,
}
static GROVE_STATICS: rt::shared::Statics<GroveStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Grove {
    #[inline]
    pub fn st() -> &'static GroveStatics { GROVE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static GroveStatics) {
        Fin::init(&st.KINDS, List::of([s!("oak"), s!("birch"), s!("autumn"), s!("cherry"), s!("cactus"), s!("acacia"), s!("joak"), s!("jungle"), s!("giant"),
            s!("pine"), s!("palm"), s!("willow"), s!("shroom"), s!("rock"), s!("mossrock"), s!("redrock"), s!("bush_oak"), s!("bush_autumn"),
            s!("bush_cherry"), s!("bush_acacia"), s!("bush_jungle"), s!("bush_willow")]));
    }
    pub fn size(t: &Ref<gen_::Tree>, biome: i32, exposure: f64, n: &Ref<Noise>, slot: i32, wilds: bool) {
        t.slot.set(slot);
        t.rank.set(n.hash(t.x.get(), t.z.get(), 6810 + slot) + (if slot < 10 { 1 } else { 0 }) as f64);
        if slot >= 10 {
            t.reach.set(if slot < 12 { 10 } else { 4 });
            return;
        }
        let mut age: f64 = 0.61 + 0.66 * n.hash(t.x.get(), t.z.get(), 6771);
        if biome == 7 || biome == 29 || biome == 20 { age *= 0.78; }
        if wilds {
            t.pack.set(Ecology::pack(biome));
            // stands differ in age, and young trees grow up between the old ones
            age *= if n.hash(t.x.get(), t.z.get(), 6773) < 0.2 { 0.62 } else { 0.93 + 0.13 * n.n2(t.x.get() as f64 * 0.011 + 40., t.z.get() as f64 * 0.011) };
        }
        age *= 1. - 0.34 * exposure;
        let normal: i32 = match t.t.get().as_str() {
            "giant" => { 28 }
            "jungle" => { 16 }
            "pine" => { 13 }
            "palm" | "birch" | "joak" => { 9 }
            "acacia" | "cherry" => { 5 }
            "cactus" | "shroom" => { 0 }
            _ => { 7 }
        };
        if normal == 0 {
            t.reach.set(if t.t.peek().equals(&s!("cactus")) { 1 } else { 11 });
            t.crown.set((if t.reach.get() == 1 { 0 } else { 6 }) as f64);
            return;
        }
        t.height.set(max(4, round(normal as f64 * age) as i32));
        t.lean.set(if biome == 21 || biome == 27 || t.t.peek().equals(&s!("palm")) { 2 } else if n.hash(t.x.get(), t.z.get(), 6772) < 0.37 { 1 } else { 0 });
        t.crown.set((match t.t.get().as_str() {
            "giant" => { 8. }
            "jungle" => { 6. }
            "pine" => { if wilds { 2.9 } else { 2.2 } }
            "birch" | "palm" => { 2.2 }
            "acacia" | "willow" => { 4.5 }
            _ => { 3.8 }
        }) * (0.63 + 0.37 * age));
        t.reach.set(min(15, t.crown.get().ceil() as i32 + t.lean.get() + 3));
    }
    pub fn halo(t: &Ref<gen_::Tree>) -> i32 {
        // The largest elder crown is 8 * (0.63 + 0.37 * 1.27).
        min(11, max(5, ((t.crown.get() + 8.8) * 0.66).ceil() as i32))
    }
    pub fn beats(q: &Ref<gen_::Tree>, t: &Ref<gen_::Tree>) -> bool {
        if q.rank.get() < t.rank.get() { return false; }
        if q.rank.get() == t.rank.get() && (q.x.get() > t.x.get() || q.x.get() == t.x.get() && (q.z.get() > t.z.get() || q.z.get() == t.z.get()
            && q.slot.get() >= t.slot.get())) { return false; }
        let x: i32 = q.x.get() - t.x.get();
        let z: i32 = q.z.get() - t.z.get();
        let mut spacing: f64 = min(11., max(3., q.crown.get() * q.pack.get() + t.crown.get() * t.pack.get()));
        if q.slot.get() >= 10 && q.slot.get() < 12 || t.slot.get() >= 10 && t.slot.get() < 12 { spacing = max(5., spacing); }
        ((x * x + z * z) as f64) < spacing * spacing
    }
    // Fill every step, including ties on diagonal joints. No separate allocation per segment.
    pub fn limb(p: &Fun<dyn Fn(i32, i32, i32, i32)>, mut x: i32, mut y: i32, mut z: i32, a: i32, b: i32, c: i32, wood: i32) {
        let n: i32 = max((b - y).abs(), max((a - x).abs(), (c - z).abs()));
        let ox: i32 = x;
        let oy: i32 = y;
        let oz: i32 = z;
        for i in 1..=n {
            let nx: i32 = ox + round_f(((a - ox) * i) as f32 / n as f32);
            let ny: i32 = oy + round_f(((b - oy) * i) as f32 / n as f32);
            let nz: i32 = oz + round_f(((c - oz) * i) as f32 / n as f32);
            if ny != y {
                (p)(x, { y = ny; y }, z, wood);
            }
            if nx != x {
                (p)({ x = nx; x }, y, z, wood);
            }
            if nz != z {
                (p)(x, y, { z = nz; z }, wood);
            }
        }
    }
    pub fn grow(t: &Ref<gen_::Tree>, p: &Fun<dyn Fn(i32, i32, i32, i32)>) {
        let r: Ref<noise::Rng> = noise::Rng::new(t.seed.get() * 7919 + 13);
        let wood: i32 = match t.t.get().as_str() {
            "pine" => { Blocks::T_PINE }
            "birch" => { Blocks::T_BIRCH }
            "cherry" => { Blocks::T_CHERRY }
            "giant" | "jungle" => { Blocks::T_JUNGLE }
            "palm" => { Blocks::T_PALM }
            _ => { Blocks::T_OAK }
        };
        let leaf: i32 = Ecology::leaf(t.t.peek());
        let x: i32 = t.x.get();
        let y: i32 = t.y.get() + 1;
        let z: i32 = t.z.get();
        let h: i32 = t.height.get();
        let mut a: f64 = r.next() * 6.283;
        let dx: i32 = round(hpcore::exact::cos(a) * t.lean.get() as f64) as i32;
        let dz: i32 = round(hpcore::exact::sin(a) * t.lean.get() as f64) as i32;
        let fork: i32 = h / 2;
        for i in -1..=fork { (p)(x, y + i, z, wood); }
        Grove::limb(p, x, y + fork, z, x + dx, y + h, z + dz, wood);
        let elder: bool = t.t.peek().equals(&s!("giant"));
        if elder || h >= 7 && wood != Blocks::T_BIRCH && wood != Blocks::T_PALM {
            let offset: i32 = r.set_next(4);
            {
                let mut k: i32 = 0;
                while k < (if elder { 4 } else { 2 + r.set_next(2) }) {
                    let u: i32 = if (k + offset) % 2 == 0 { 0 } else if (k + offset) % 4 == 1 { 1 } else { -1 };
                    let v: i32 = if (k + offset) % 2 != 0 { 0 } else if (k + offset) % 4 == 0 { 1 } else { -1 };
                    {
                        let mut j: i32 = 1;
                        while j <= (if elder { 3 } else { 1 }) {
                            {
                                let mut i: i32 = -2;
                                while i <= (if elder { 4 - j } else { 0 }) {
                                    (p)(x + j * u, y + i, z + j * v, wood);
                                    i += 1;
                                }
                            }
                            j += 1;
                        }
                    }
                    if elder {
                        for i in 4..=fork { (p)(x + u, y + i, z + v, wood); }
                    }
                    k += 1;
                }
            }
        }
        if wood == Blocks::T_PALM {
            (p)(x + dx, y + h + 1, z + dz, Blocks::PALMTOP);
            return;
        }
        if wood == Blocks::T_PINE {
            for i in max(2, h / 5)..=h {
                let f: f64 = i as f64 / h as f64;
                let u: i32 = x + round_f((dx * max(0, i - fork)) as f32 / (h - fork) as f32);
                let v: i32 = z + round_f((dz * max(0, i - fork)) as f32 / (h - fork) as f32);
                let width: f64 = 0.78 + t.crown.get() * (1. - f) * (0.69 + floor_mod(h - i, 3) as f64 * 0.45);
                if i % 3 == 1 && width > 1.65 {
                    a += 2.4;
                    Grove::limb(p, u, y + i, v, u + round(hpcore::exact::cos(a)) as i32, y + i, v + round(hpcore::exact::sin(a)) as i32, wood);
                }
                Gen::blob(p, &r, u as f64, (y + i) as f64, v as f64, width, 1.04, leaf);
            }
            (p)(x + dx, y + h + 1, z + dz, leaf);
            return;
        }
        let flat: bool = t.t.peek().equals(&s!("acacia"));
        let hanging: bool = t.t.peek().equals(&s!("willow"));
        let slim: bool = wood == Blocks::T_BIRCH;
        let width: f64 = t.crown.get() * (if flat { 0.72 } else { 0.61 });
        Gen::blob(p, &r, (x + dx) as f64, (y + h + 1) as f64, (z + dz) as f64, width, if slim { 2.6 } else if flat { 1.12 } else { width * 0.56 + 0.66 }, leaf);
        let count: i32 = if elder { 8 } else if slim { 3 } else if flat { 3 } else { 4 + r.set_next(2) };
        for j in 0..count {
            a += 2.39996 + 0.36 * r.next();
            let distance: f64 = t.crown.get() * (0.44 + 0.32 * r.next());
            let start: i32 = fork + (((h - fork - 1) * j) as f64 / count as f64) as i32;
            let u: i32 = x + round_f((dx * (start - fork)) as f32 / (h - fork) as f32);
            let v: i32 = z + round_f((dz * (start - fork)) as f32 / (h - fork) as f32);
            let end: i32 = if flat { h + 1 - j % 2 } else { min(h + 1, start + 1 + (distance * 0.72) as i32) };
            let ex: i32 = u + round(hpcore::exact::cos(a) * distance) as i32;
            let ez: i32 = v + round(hpcore::exact::sin(a) * distance) as i32;
            Grove::limb(p, u, y + start, v, ex, y + end, ez, wood);
            Gen::blob(p, &r, ex as f64, (y + end + 1) as f64, ez as f64, width * (0.72 + 0.22 * r.next()), if flat { 1.06 } else if slim { 1.85 } else { 1.28
                + width * 0.18 }, leaf);
            if hanging {
                for k in -1..=1 {
                    let sx: i32 = ex + round(hpcore::exact::cos(a + k as f64)) as i32;
                    let sz: i32 = ez + round(hpcore::exact::sin(a + k as f64)) as i32;
                    let low: i32 = max(1, end - 2 - r.set_next(3));
                    for l in (low..=end + 1).rev() { (p)(sx, y + l, sz, leaf); }
                }
            }
        }
    }
}

