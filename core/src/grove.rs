//! Trees, rocks and bushes: Grove.java and Gen.growTree. All draws are independent of the chunk that receives a tree.
use crate::blocks::*;
use crate::ecology::{self, Kind};
use crate::exact::{cos, exp, hypot, sin};
use crate::gen_rng::Rng;
use crate::land::{clamp, lerp};
use crate::noise::Noise;

/// Something voxels can be written into.
pub trait Put {
    fn put(&mut self, x: i32, y: i32, z: i32, v: u16);
    /// Adds rounded ground; d is its density, positive inside.
    fn dens(&mut self, x: i32, y: i32, z: i32, v: u16, d: f64) {
        if d > 0. {
            self.put(x, y, z, v);
        }
    }
}

#[derive(Clone, Copy)]
pub struct Tree {
    pub kind: Kind,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub seed: i32,
    pub snowy: bool,
    pub height: i32,
    pub reach: i32,
    pub lean: i32,
    pub slot: i32,
    pub rank: f64,
    pub crown: f64,
    pub pack: f64,
}

/// Math.round for a double and for a float.
pub fn round(v: f64) -> i32 {
    let f = v.floor();
    (if v - f >= 0.5 { f + 1. } else { f }) as i32
}
fn round_f(v: f32) -> i32 {
    round(v as f64)
}

impl Tree {
    pub fn new(kind: Kind, x: i32, y: i32, z: i32, seed: i32) -> Tree {
        Tree { kind, x, y, z, seed, snowy: false, height: 0, reach: 0, lean: 0, slot: 0, rank: 0., crown: 0., pack: 0.66 }
    }

    pub fn size(&mut self, biome: i32, exposure: f64, n: &Noise, slot: i32, wilds: bool) {
        self.slot = slot;
        self.rank = n.hash(self.x, self.z, 6810 + slot) + if slot < 10 { 1. } else { 0. };
        if slot >= 10 {
            self.reach = if slot < 12 { 10 } else { 4 };
            return;
        }
        let mut age = 0.61 + 0.66 * n.hash(self.x, self.z, 6771);
        if biome == 7 || biome == 29 || biome == 20 {
            age *= 0.78;
        }
        if wilds {
            self.pack = ecology::pack(biome);
            // stands differ in age, and young trees grow up between the old ones
            age *= if n.hash(self.x, self.z, 6773) < 0.2 { 0.62 } else { 0.93 + 0.13 * n.n2(self.x as f64 * 0.011 + 40., self.z as f64 * 0.011) };
        }
        age *= 1. - 0.34 * exposure;
        let normal = match self.kind {
            Kind::Giant => 28,
            Kind::Jungle => 16,
            Kind::Pine => 13,
            Kind::Palm | Kind::Birch | Kind::Joak => 9,
            Kind::Acacia | Kind::Cherry => 5,
            Kind::Cactus | Kind::Shroom => 0,
            _ => 7,
        };
        if normal == 0 {
            (self.reach, self.crown) = if self.kind == Kind::Cactus { (1, 0.) } else { (11, 6.) };
            return;
        }
        self.height = round(normal as f64 * age).max(4);
        self.lean = if biome == 21 || biome == 27 || self.kind == Kind::Palm { 2 } else { i32::from(n.hash(self.x, self.z, 6772) < 0.37) };
        self.crown = match self.kind {
            Kind::Giant => 8.,
            Kind::Jungle => 6.,
            Kind::Pine => if wilds { 2.9 } else { 2.2 },
            Kind::Birch | Kind::Palm => 2.2,
            Kind::Acacia | Kind::Willow => 4.5,
            _ => 3.8,
        } * (0.63 + 0.37 * age);
        self.reach = (self.crown.ceil() as i32 + self.lean + 3).min(15);
    }

    pub fn halo(&self) -> i32 {
        (((self.crown + 8.8) * 0.66).ceil() as i32).clamp(5, 11)
    }

    /// Does this tree take the place of the other?
    pub fn beats(&self, t: &Tree) -> bool {
        let q = self;
        if q.rank < t.rank || q.rank == t.rank && (q.x > t.x || q.x == t.x && (q.z > t.z || q.z == t.z && q.slot >= t.slot)) {
            return false;
        }
        let (x, z) = (q.x - t.x, q.z - t.z);
        let mut spacing = (q.crown * q.pack + t.crown * t.pack).max(3.).min(11.);
        if (10..12).contains(&q.slot) || (10..12).contains(&t.slot) {
            spacing = spacing.max(5.);
        }
        ((x * x + z * z) as f64) < spacing * spacing
    }

    pub fn grow(&self, p: &mut impl Put) {
        if self.height > 0 { sized(self, p) } else { old(self, p) }
    }
}

/// A ball of leaves with a ragged edge.
#[allow(clippy::too_many_arguments)]
pub fn blob(p: &mut impl Put, r: &mut Rng, cx: f64, cy: f64, cz: f64, rx: f64, ry: f64, id: u16) {
    let (a, b) = (rx.ceil() as i32, ry.ceil() as i32);
    let (x0, y0, z0) = (round(cx), round(cy), round(cz));
    let (ox, oz) = (cx - x0 as f64, cz - z0 as f64);
    for y in -b..=b {
        for z in -a..=a {
            for x in -a..=a {
                let (px, pz) = (x as f64 + ox, z as f64 + oz);
                if (px * px + pz * pz) / (rx * rx) + (y * y) as f64 / (ry * ry) < 1. - r.next() * 0.22 {
                    p.put(x0 + x, y0 + y, z0 + z, id);
                }
            }
        }
    }
}

/// A branch that climbs one block each step; gives its end.
#[allow(clippy::too_many_arguments)]
fn branch(p: &mut impl Put, x: i32, y: i32, z: i32, dx: f64, dz: f64, n: i32, id: u16) -> [f64; 3] {
    let mut e = [x, y, z];
    for i in 1..=n {
        e = [x + round(dx * i as f64), y + i, z + round(dz * i as f64)];
        p.put(e[0], e[1], e[2], id);
    }
    e.map(f64::from)
}

/// Fills every step, including ties on diagonal joints.
fn limb(p: &mut impl Put, from: [i32; 3], to: [i32; 3], wood: u16) {
    let [ox, oy, oz] = from;
    let [mut x, mut y, mut z] = from;
    let [a, b, c] = to;
    let n = (b - y).abs().max((a - x).abs()).max((c - z).abs());
    let part = |d: i32, i: i32| round_f((d * i) as f32 / n as f32);
    for i in 1..=n {
        let (nx, ny, nz) = (ox + part(a - ox, i), oy + part(b - oy, i), oz + part(c - oz, i));
        if ny != y {
            y = ny;
            p.put(x, y, z, wood);
        }
        if nx != x {
            x = nx;
            p.put(x, y, z, wood);
        }
        if nz != z {
            z = nz;
            p.put(x, y, z, wood);
        }
    }
}

/// Trees of the later worlds, which have a height and a crown.
fn sized(t: &Tree, p: &mut impl Put) {
    let r = &mut Rng(t.seed.wrapping_mul(7919).wrapping_add(13) as u32);
    let wood = match t.kind {
        Kind::Pine => T_PINE,
        Kind::Birch => T_BIRCH,
        Kind::Cherry => T_CHERRY,
        Kind::Giant | Kind::Jungle => T_JUNGLE,
        Kind::Palm => T_PALM,
        _ => T_OAK,
    };
    let leaf = ecology::leaf(t.kind);
    let (x, y, z, h) = (t.x, t.y + 1, t.z, t.height);
    let mut a = r.next() * 6.283;
    let (dx, dz) = (round(cos(a) * t.lean as f64), round(sin(a) * t.lean as f64));
    let fork = h / 2;
    for i in -1..=fork {
        p.put(x, y + i, z, wood);
    }
    limb(p, [x, y + fork, z], [x + dx, y + h, z + dz], wood);
    let elder = t.kind == Kind::Giant;
    if elder || h >= 7 && wood != T_BIRCH && wood != T_PALM {
        let offset = r.index(4) as i32;
        let mut k = 0;
        // the number of roots is drawn anew before each one
        while k < if elder { 4 } else { 2 + r.index(2) as i32 } {
            let q = k + offset;
            let u = if q % 2 == 0 { 0 } else if q % 4 == 1 { 1 } else { -1 };
            let v = if q % 2 != 0 { 0 } else if q % 4 == 0 { 1 } else { -1 };
            for j in 1..=if elder { 3 } else { 1 } {
                for i in -2..=if elder { 4 - j } else { 0 } {
                    p.put(x + j * u, y + i, z + j * v, wood);
                }
            }
            if elder {
                for i in 4..=fork {
                    p.put(x + u, y + i, z + v, wood);
                }
            }
            k += 1;
        }
    }
    if wood == T_PALM {
        p.put(x + dx, y + h + 1, z + dz, PALMTOP);
        return;
    }
    let along = |d: i32, i: i32| round_f((d * i) as f32 / (h - fork) as f32);
    if wood == T_PINE {
        for i in (h / 5).max(2)..=h {
            let f = i as f64 / h as f64;
            let (u, v) = (x + along(dx, (i - fork).max(0)), z + along(dz, (i - fork).max(0)));
            let width = 0.78 + t.crown * (1. - f) * (0.69 + (h - i).rem_euclid(3) as f64 * 0.45);
            if i % 3 == 1 && width > 1.65 {
                a += 2.4;
                limb(p, [u, y + i, v], [u + round(cos(a)), y + i, v + round(sin(a))], wood);
            }
            blob(p, r, u as f64, (y + i) as f64, v as f64, width, 1.04, leaf);
        }
        p.put(x + dx, y + h + 1, z + dz, leaf);
        return;
    }
    let (flat, hanging, slim) = (t.kind == Kind::Acacia, t.kind == Kind::Willow, wood == T_BIRCH);
    let width = t.crown * if flat { 0.72 } else { 0.61 };
    let tall = if slim {
        2.6
    } else if flat {
        1.12
    } else {
        width * 0.56 + 0.66
    };
    blob(p, r, (x + dx) as f64, (y + h + 1) as f64, (z + dz) as f64, width, tall, leaf);
    let count = if elder {
        8
    } else if slim || flat {
        3
    } else {
        4 + r.index(2) as i32
    };
    for j in 0..count {
        a += 2.39996 + 0.36 * r.next();
        let distance = t.crown * (0.44 + 0.32 * r.next());
        let start = fork + (((h - fork - 1) * j) as f64 / count as f64) as i32;
        let (u, v) = (x + along(dx, start - fork), z + along(dz, start - fork));
        let end = if flat { h + 1 - j % 2 } else { (h + 1).min(start + 1 + (distance * 0.72) as i32) };
        let (ex, ez) = (u + round(cos(a) * distance), v + round(sin(a) * distance));
        limb(p, [u, y + start, v], [ex, y + end, ez], wood);
        let wide = width * (0.72 + 0.22 * r.next());
        let tall = if flat {
            1.06
        } else if slim {
            1.85
        } else {
            1.28 + width * 0.18
        };
        blob(p, r, ex as f64, (y + end + 1) as f64, ez as f64, wide, tall, leaf);
        if hanging {
            for k in -1..=1 {
                let at = a + k as f64;
                let (sx, sz) = (ex + round(cos(at)), ez + round(sin(at)));
                let low = (end - 2 - r.index(3) as i32).max(1);
                for l in (low..=end + 1).rev() {
                    p.put(sx, y + l, sz, leaf);
                }
            }
        }
    }
}

/// Rocks and bushes, and the trees of the first worlds.
fn old(t: &Tree, p: &mut impl Put) {
    let r = &mut Rng(t.seed.wrapping_mul(7919).wrapping_add(13) as u32);
    let (x0, y0, z0) = (t.x, t.y + 1, t.z);
    let (fx, fy, fz) = (x0 as f64, y0 as f64, z0 as f64);
    match t.kind {
        Kind::Rock | Kind::Mossrock | Kind::Redrock => {
            // a few leaning, angular lumps half sunk into the soil
            let id = match t.kind {
                Kind::Rock => STONE,
                Kind::Redrock => REDROCK,
                _ => MOSS,
            };
            let n = 1 + r.index(3);
            let big = 1.1 + r.next() * r.next() * 2.6;
            let lumps: Vec<[f64; 9]> = (0..n)
                .map(|i| {
                    let a = r.next() * 6.28;
                    let q = if i == 0 { 0. } else { big * (0.7 + r.next() * 0.5) };
                    let k = if i == 0 { 1. } else { 0.45 + r.next() * 0.3 };
                    let (x, y, z) = (fx + 0.5 + cos(a) * q, fy + big * (0.12 + r.next() * 0.3) * k, fz + 0.5 + sin(a) * q);
                    let (sx, sy, sz) = (big * k * (0.8 + r.next() * 0.5), big * k * (0.75 + r.next() * 0.5), big * k * (0.8 + r.next() * 0.5));
                    let turn = r.next() * 3.;
                    // one more draw that nothing uses
                    r.next();
                    [x, y, z, sx, sy, sz, cos(turn), sin(turn), sx.min(sy)]
                })
                .collect();
            let (a, up) = ((big * 2.6).ceil() as i32, (big * 1.9).ceil() as i32);
            for y in -up..=up {
                for z in -a..=a {
                    for x in -a..=a {
                        let mut d: f64 = -9.;
                        for q in &lumps {
                            let (dx, dy, dz) = ((x0 + x) as f64 + 0.5 - q[0], (y0 + y) as f64 + 0.5 - q[1], (z0 + z) as f64 + 0.5 - q[2]);
                            let (c, s) = (q[6], q[7]);
                            let (px, pz) = ((dx * c - dz * s) / q[3], (dx * s + dz * c) / q[5]);
                            let py = (dy + px * 0.3) / q[4];
                            let m = px.abs().max(py.abs().max(pz.abs()));
                            let e = (px * px + py * py + pz * pz).sqrt();
                            d = d.max((1. - (m * 0.45 + e * 0.62)) * q[8]);
                        }
                        if d > -1. {
                            p.dens(x0 + x, y0 + y, z0 + z, id, d);
                        }
                    }
                }
            }
        }
        Kind::BushOak | Kind::BushAutumn | Kind::BushCherry | Kind::BushAcacia | Kind::BushJungle | Kind::BushWillow => {
            let leaf = match t.kind {
                Kind::BushAutumn => L_AUTUMN,
                Kind::BushCherry => L_CHERRY,
                Kind::BushAcacia => L_ACACIA,
                Kind::BushJungle => L_JUNGLE,
                Kind::BushWillow => L_WILLOW,
                _ => L_OAK,
            };
            let w = 1.3 + r.next() * 0.7;
            blob(p, r, fx, fy, fz, w, 1.1, leaf);
            if r.next() < 0.5 {
                let (x, z) = ((x0 + 1 + r.index(2) as i32) as f64, (z0 + r.index(3) as i32 - 1) as f64);
                let w = 1.1 + r.next() * 0.4;
                blob(p, r, x, fy - 0.3, z, w, 1., leaf);
            }
            if r.next() < 0.25 {
                p.put(x0, y0 + 1, z0 + 1, BERRY);
            }
        }
        Kind::Willow => {
            let h = 5 + r.index(3) as i32;
            let mut a = r.next() * 6.28;
            for i in -1..=h {
                p.put(x0, y0 + i, z0, T_OAK);
            }
            blob(p, r, fx, (y0 + h + 1) as f64, fz, 3.6, 1.7, L_WILLOW);
            for _ in 0..3 {
                let e = branch(p, x0, y0 + h - 2, z0, cos(a), sin(a), 2, T_OAK);
                blob(p, r, e[0], e[1] + 1., e[2], 2.5, 1.3, L_WILLOW);
                a += 2.1;
            }
            for _ in 0..22 {
                let q = 2.7 + r.next() * 1.9;
                let (x, z, n) = (x0 + round(cos(a) * q), z0 + round(sin(a) * q), 2 + r.index(4) as i32);
                for y in 0..n {
                    p.put(x, y0 + h + 1 - y, z, L_WILLOW);
                }
                a += 0.2856;
            }
        }
        Kind::Giant => {
            // towering old tree with buttress roots
            let h = 24 + r.index(11) as i32;
            let mut a = r.next() * 6.28;
            for i in -2..=h {
                for z in -1..=1i32 {
                    for x in -1..=1i32 {
                        if x == 0 && z == 0 || (i as f64) < h as f64 * 0.72 && x.abs() + z.abs() < 2 || i < 5 {
                            p.put(x0 + x, y0 + i, z0 + z, T_JUNGLE);
                        }
                    }
                }
            }
            for _ in 0..5 {
                for k in 1..=4 {
                    for y in -2..=4 - k {
                        let q = k as f64 + 0.8;
                        p.put(x0 + round(cos(a) * q), y0 + y, z0 + round(sin(a) * q), T_JUNGLE);
                    }
                }
                a += 1.257;
            }
            blob(p, r, fx, (y0 + h + 1) as f64, fz, 4.6, 2.6, L_ELDER);
            for i in 0..7 {
                let e = branch(p, x0, y0 + (h as f64 * 0.52) as i32 + i * (h / 16 + 1), z0, cos(a) * 1.2, sin(a) * 1.2, 4, T_JUNGLE);
                blob(p, r, e[0], e[1] + 1., e[2], 3.9 - i as f64 * 0.12, 1.8, L_ELDER);
                a += 2.4;
            }
        }
        Kind::Shroom => {
            // giant mushroom with a rounded cap
            let h = 5. + r.next() * 9.;
            let w = 2.6 + h * 0.26 + r.next();
            let th = 0.7 + h * 0.045;
            let (lx, lz) = ((r.next() - 0.5) * 2.4, (r.next() - 0.5) * 2.4);
            let a = w.ceil() as i32 + 3;
            let mut y = -2;
            while y as f64 <= h + w {
                let yc = y as f64 + 0.5;
                for z in -a..=a {
                    for x in -a..=a {
                        let f = clamp(yc / h, 0., 1.);
                        let (cx, cz) = (lx * f * f, lz * f * f);
                        let q = hypot(x as f64 - cx, z as f64 - cz);
                        let stem = if yc > h + 0.4 { -9. } else { th * (1.25 - 0.45 * f + 0.7 * exp(-(y.max(0) as f64) * 0.9)) - q };
                        let u = (yc - h) / (w * 0.62);
                        let e = (q * q / (w * w) + u * u).sqrt();
                        let cap = ((1. - e) * w * 0.62).min(yc - h + 0.9 - q * q / (w * w) * 0.9);
                        let d = stem.max(cap);
                        if d > -1. {
                            p.dens(x0 + x, y0 + y, z0 + z, if cap > stem { CAPFLESH } else { STEMFLESH }, d);
                        }
                    }
                }
                y += 1;
            }
        }
        Kind::Oak | Kind::Autumn | Kind::Joak => {
            let h = 4 + r.index(3) as i32 + if t.kind == Kind::Joak { 2 } else { 0 };
            let leaf = match t.kind {
                Kind::Oak => L_OAK,
                Kind::Autumn => L_AUTUMN,
                _ => L_JUNGLE,
            };
            let w = 2.6 + r.next() * 0.7;
            blob(p, r, fx, (y0 + h + 1) as f64, fz, w, 2.1, leaf);
            let n = 2 + r.index(2) as i32;
            let mut a = r.next() * 6.28;
            for i in 0..n {
                let e = branch(p, x0, y0 + h - 2 + (i & 1), z0, cos(a) * 0.95, sin(a) * 0.95, 2, T_OAK);
                let w = 1.9 + r.next() * 0.6;
                blob(p, r, e[0], e[1] + 1., e[2], w, 1.6, leaf);
                a += 6.28 / n as f64 + r.next() * 0.7;
            }
            for i in 0..=h {
                p.put(x0, y0 + i, z0, T_OAK);
            }
        }
        Kind::Birch => {
            let h = 7 + r.index(3) as i32;
            blob(p, r, fx, (y0 + h - 1) as f64, fz, 1.9, 3.1, L_BIRCH);
            let mut side = |v: i32| (v + if r.next() < 0.5 { 1 } else { -1 }) as f64;
            let (x, z) = (side(x0), side(z0));
            blob(p, r, x, (y0 + h - 3) as f64, z, 1.6, 1.4, L_BIRCH);
            for i in 0..=h {
                p.put(x0, y0 + i, z0, T_BIRCH);
            }
        }
        Kind::Pine => {
            let h = 9 + r.index(7) as i32;
            let b0 = 2 + r.index(2) as i32;
            for y in b0..=h + 1 {
                let f = (y - b0) as f64 / (h + 1 - b0) as f64;
                let saw = (h - y).rem_euclid(3) as f64 / 3.;
                let q = lerp(3.1, 0.7, f) * (0.62 + 0.5 * saw);
                let a = q.ceil() as i32;
                for z in -a..=a {
                    for x in -a..=a {
                        if ((x * x + z * z) as f64) < q * q + 0.3 {
                            p.put(x0 + x, y0 + y, z0 + z, L_PINE);
                        }
                    }
                }
            }
            p.put(x0, y0 + h + 2, z0, L_PINE);
            for i in 0..=h {
                p.put(x0, y0 + i, z0, T_PINE);
            }
        }
        Kind::Cherry => {
            let h = 3 + r.index(2) as i32;
            let mut a = r.next() * 6.28;
            for i in 0..3 {
                let e = branch(p, x0, y0 + h - 1, z0, cos(a), sin(a), 2 + (i & 1), T_CHERRY);
                let w = 2.7 + r.next() * 0.6;
                blob(p, r, e[0], e[1] + 1., e[2], w, 1.5, L_CHERRY);
                a += 2.1 + r.next() * 0.4;
            }
            blob(p, r, fx, (y0 + h + 3) as f64, fz, 2.8, 1.6, L_CHERRY);
            for i in 0..=h + 1 {
                p.put(x0, y0 + i, z0, T_CHERRY);
            }
        }
        Kind::Acacia => {
            let h = 4 + r.index(2) as i32;
            let a = r.next() * 6.28;
            for i in 0..=h {
                p.put(x0, y0 + i, z0, T_OAK);
            }
            let e = branch(p, x0, y0 + h, z0, cos(a), sin(a), 2, T_OAK);
            blob(p, r, e[0], e[1] + 1., e[2], 3.6, 1.05, L_ACACIA);
            let e = branch(p, x0, y0 + h - 2, z0, -cos(a), -sin(a), 2, T_OAK);
            blob(p, r, e[0], e[1] + 1., e[2], 2.4, 1., L_ACACIA);
        }
        Kind::Jungle => {
            let h = 13 + r.index(7) as i32;
            blob(p, r, fx + 0.4, (y0 + h + 1) as f64, fz + 0.4, 4.6, 2.1, L_JUNGLE);
            let mut a = r.next() * 6.28;
            for i in 0..3 {
                let e = branch(p, x0, y0 + h - 6 + i * 2, z0, cos(a), sin(a), 3, T_JUNGLE);
                blob(p, r, e[0], e[1] + 1., e[2], 2.7, 1.5, L_JUNGLE);
                a += 2.1;
            }
            for i in -1..=h {
                for (x, z) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    p.put(x0 + x, y0 + i, z0 + z, T_JUNGLE);
                }
            }
        }
        Kind::Palm => {
            let h = 6 + r.index(3) as i32;
            let a = r.next() * 6.28;
            let k = 1. + r.next() * 1.6;
            let (mut x, mut z) = (x0, z0);
            for i in 0..=h {
                let f = i as f64 / h as f64;
                x = x0 + round(cos(a) * k * f * f);
                z = z0 + round(sin(a) * k * f * f);
                p.put(x, y0 + i, z, T_PALM);
            }
            p.put(x, y0 + h + 1, z, PALMTOP);
        }
        Kind::Cactus => {
            let h = 2 + r.index(3) as i32;
            for i in 0..h {
                p.put(x0, y0 + i, z0, CACTUS);
            }
            if h > 2 {
                let d = if r.next() < 0.5 { 1 } else { -1 };
                let ax = r.next() < 0.5;
                for i in 1..3 {
                    p.put(if ax { x0 + d } else { x0 }, y0 + i, if ax { z0 } else { z0 + d }, CACTUS);
                }
            }
        }
    }
}
