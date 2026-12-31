#[allow(unused_imports)]
use crate::prelude::*;

/// Seeded roadside landmarks. Work on natural soil before authored sites are stamped.
pub struct Frontier;
#[allow(dead_code)]
impl Frontier {
    pub fn next(g: &Ref<Gen>, x: f64, z: f64) -> Ref<town::Site> {
        let i: i32 = (x / g.spacing() as f64).floor() as i32;
        let j: i32 = (z / g.spacing() as f64).floor() as i32;
        let mut best: f64 = f64::MAX;
        let mut end: Ref<town::Site> = Ref::NULL;
        for dx in -2..=2 {
            for dz in -2..=2 {
                let site: Ref<town::Site> = g.site(i + dx, j + dz);
                if site.is_null() { continue; }
                let d: f64 = hypot(site.x.get() as f64 - x, site.z.get() as f64 - z);
                if d > 100. && d < best {
                    best = d;
                    end = site.clone();
                }
            }
        }
        end
    }
    pub fn dress(g: &Ref<Gen>, c: &Ref<Chunk>, X: i32, Z: i32, cols: &Arr<Ref<gen_::Col>>) {
        Frontier::roads(g, c, cols, X, Z, 0);
        let r: Random = Random::new(c.cx.get() as i64 * 71316553 ^ c.cz.get() as i64 * 9721769 ^ g.S.seed.get() as i64);
        for i in 0_i32..4 {
            let mut x: i32 = 6 + 16 * (i % 2) + r.next_int_below(4);
            let mut z: i32 = 6 + 16 * (i / 2) + r.next_int_below(4);
            let mut bio: i32 = c.bio[x + Blocks::CS * z] as i32;
            if g.S.ecology.get() {
                x = 8 + 16 * (i % 2);
                z = 8 + 16 * (i / 2);
                bio = c.bio[x + Blocks::CS * z] as i32;
                if !Frontier::planned(g, X + x, Z + z, bio) || !g.clear((X + x) as f64, (Z + z) as f64, 7.) { continue; }
            } else if bio < 20 || r.next_double() > (if bio == 20 { 0.88 } else if bio == 23 { 0.26 } else { 0.42 }) { continue; }
            let y: i32 = Frontier::ground(c, cols, x, z);
            if y < 0 { continue; }
            let mut free: bool = true;
            for u in -5_i32..=5 {
                for v in -5_i32..=5 {
                    let h: i32 = Frontier::ground(c, cols, x + u, z + v);
                    if h < 0 || (h - y).abs() > 3 || c.T.get()[h + Blocks::H * (x + u + Blocks::CS * (z + v))] as i32 == Blocks::PATH { free = false; }
                }
            }
            if free { Frontier::landmark(c, cols, x, z, y, bio, &r, g.S.ecology.get()); }
        }
    }
    pub fn planned(g: &Ref<Gen>, x: i32, z: i32, bio: i32) -> bool {
        if g.S.wilds.get() && bio == 24 {
            // crystal ribs follow the rims of the pools
            let k: f64 = Ecology::hollow(&g.N, x as f64, z as f64);
            return k > 0.04 && k < 0.26 && g.N.hash(x, z, 7123) < 0.5;
        }
        bio >= 20 && g.N.hash(x, z, 7123) < (if bio == 20 { 0.67 } else if bio == 23 { 0.20 } else if bio == 27 { 0.10 } else { 0.24 })
    }
    // Same world-space site and road tests as the stamp pass, including neighbouring chunks.
    pub fn reserved(g: &Ref<Gen>, x: i32, z: i32, radius: i32) -> bool {
        let reach: i32 = radius + 5;
        for i in x - reach - 8 + 15 >> 4..=x + reach - 8 >> 4 {
            for j in z - reach - 8 + 15 >> 4..=z + reach - 8 >> 4 {
                let a: i32 = i * 16 + 8;
                let b: i32 = j * 16 + 8;
                if g.N.hash(a, b, 7123) < 0.67 && Frontier::planned(g, a, b, g.land(a as f64 + 0.5, b as f64 + 0.5, &g.c_c).bio.get()) { return true; }
            }
        }
        Frontier::roads(g, &Ref::NULL, &Arr::NULL, x, z, radius)
    }
    pub fn roads(g: &Ref<Gen>, c: &Ref<Chunk>, cols: &Arr<Ref<gen_::Col>>, X: i32, Z: i32, radius: i32) -> bool {
        let step: i32 = g.spacing();
        let a: i32 = floor_div(X, step);
        let b: i32 = floor_div(Z, step);
        for i in a - (if g.S.wilds.get() { 2 } else { 1 })..=a + 1 {
            for j in b - (if g.S.wilds.get() { 2 } else { 1 })..=b + 1 {
                let from: Ref<town::Site> = g.site(i, j);
                if from.is_null() { continue; }
                for d in 0_i32..3 {
                    let mut to: Ref<town::Site> = if d == 2 { Ref::NULL } else { g.site(i + (if d == 0 { 1 } else { 0 }), j + (if d == 1 { 1 } else { 0 })) };
                    if d < 2 && to.is_null() && g.S.wilds.get() { to = g.site(i + (if d == 0 { 2 } else { 0 }), j + (if d == 1 { 2 } else { 0 })); }
                    // past a cell without a town
                    if d < 2 && to.is_null() { continue; }
                    let angle: f64 = from.seed.get() as f64 * 0.013;
                    let x: i32 = if to.is_null() { from.x.get() + (hpcore::exact::sin(angle) * 245.) as i32 } else { to.x.get() };
                    let z: i32 = if to.is_null() { from.z.get() + (hpcore::exact::cos(angle) * 245.) as i32 } else { to.z.get() };
                    if !c.is_null() { Frontier::trail(c, cols, X, Z, from.x.get(), from.z.get(), x, z, from.seed.get() + d); } else {
                        let dx: f64 = (x - from.x.get()) as f64;
                        let dz: f64 = (z - from.z.get()) as f64;
                        let len: f64 = hypot(dx, dz);
                        if len < 1. { continue; }
                        let u: f64 = (X - from.x.get()) as f64;
                        let v: f64 = (Z - from.z.get()) as f64;
                        let t: f64 = (u * dx + v * dz) / len;
                        if t < -radius as f64 || t > len + radius as f64 { continue; }
                        if ((u * dz - v * dx) / len - Frontier::bend(t, from.seed.get() + d, len)).abs() < 2. + 1.85 * radius as f64 { return true; }
                    }
                }
            }
        }
        false
    }
    pub fn ground(c: &Ref<Chunk>, cols: &Arr<Ref<gen_::Col>>, x: i32, z: i32) -> i32 {
        let column: i32 = x + z * Blocks::CS;
        let o: Ref<gen_::Col> = cols[x + 1 + (z + 1) * (Blocks::CS + 2)].clone();
        if o.h.get() < (Blocks::SEA + 1) as f64 || o.h.get() > (Blocks::H - 22) as f64 || o.edge.get() < 2. || o.mm.get() > 0.38 { return -1; }
        {
            let mut y: i32 = o.h.get() as i32 + 6;
            while y as f64 >= o.h.get() - 5. {
                'c1: {
                    let i: i32 = y + column * Blocks::H;
                    if c.T.get()[i] as i32 == Blocks::AIR { break 'c1; }
                    let id: i32 = c.T.get()[i] as i32 & 255;
                    return if c.T.get()[i + 1] as i32 == Blocks::AIR && (id == Blocks::GRASS || id == Blocks::MOSS || id == Blocks::DIRT || id == Blocks::SAND
                        || id == Blocks::REDROCK || id == Blocks::SNOW || id == Blocks::STONE || !cols[x + 1 + (z + 1) * (Blocks::CS
                        + 2)].habitat.peek().is_null() && (id == Blocks::SLATE || id == Blocks::CLAY) || id == Blocks::PATH) { y } else { -1 };
                }
                y -= 1;
            }
        }
        -1
    }
    pub fn bend(t: f64, seed: i32, len: f64) -> f64 {
        (16. * hpcore::exact::sin(t * 0.026 + seed as f64) + 5. * hpcore::exact::sin(t * 0.069 + seed as f64)) * hpcore::exact::sin(t * PI / len)
    }
    pub fn trail(c: &Ref<Chunk>, cols: &Arr<Ref<gen_::Col>>, X: i32, Z: i32, x0: i32, z0: i32, x1: i32, z1: i32, seed: i32) {
        let dx: f64 = (x1 - x0) as f64;
        let dz: f64 = (z1 - z0) as f64;
        let len: f64 = hypot(dx, dz);
        if len < 1. { return; }
        let ux: f64 = dx / len;
        let uz: f64 = dz / len;
        if ((X + 16 - x0) as f64 * uz - (Z + 16 - z0) as f64 * ux).abs() > 49. { return; }
        for x in 0_i32..Blocks::CS {
            for z in 0_i32..Blocks::CS {
                let u: f64 = (X + x - x0) as f64;
                let v: f64 = (Z + z - z0) as f64;
                let t: f64 = u * ux + v * uz;
                if t < 0. || t > len { continue; }
                let bend: f64 = Frontier::bend(t, seed, len);
                if (u * uz - v * ux - bend).abs() > 1.5 + 0.35 * hpcore::exact::sin(t * 0.12) { continue; }
                let h: i32 = Frontier::ground(c, cols, x, z);
                if h > 0 { c.T.get().set(h + Blocks::H * (x + z * Blocks::CS), Blocks::PATH as i16); }
            }
        }
    }
    pub fn landmark(c: &Ref<Chunk>, cols: &Arr<Ref<gen_::Col>>, x: i32, z: i32, floor: i32, bio: i32, r: &Random, ecology: bool) {
        let height: i32 = 5 + r.next_int_below(5);
        let turn: i32 = r.next_int_below(4);
        for u in -5_i32..=5 {
            for v in -5_i32..=5 {
                let X: i32 = x + (match turn { 0 => { u } 1 => { v } 2 => { -u } _ => { -v } });
                let Z: i32 = z + (match turn { 0 => { v } 1 => { -u } 2 => { -v } _ => { u } });
                let y: i32 = Frontier::ground(c, cols, X, Z);
                let a: i32 = u.abs();
                let b: i32 = v.abs();
                let d: i32 = max(a, b);
                let mut h: i32 = 0;
                let mut mat: i32 = Blocks::BR_STONE;
                let mut cap: i32 = 0;
                match bio {
                    20 => {
                        // broken cloisters
                        if a == 4 && (b == 4 || b == 0) {
                            h = 2 + r.next_int_below(height);
                            cap = Blocks::MARBLE;
                        } else if d == 4 && (v > 0 || a > 1) { h = r.next_int_below(4); } else if r.next_int_below(10) == 0 { h = 1; }
                        mat = if r.next_boolean() { Blocks::BR_MOSSY } else { Blocks::COBBLE };
                    }
                    21 => {
                        if a == 0 && b == 0 {
                            h = height;
                            cap = Blocks::RUNESTONE;
                        } else if a == 3 && b % 3 == 0 { h = 2; }
                        mat = Blocks::BR_SLATE;
                    }
                    22 => {
                        if a == 3 && b == 3 || d == 0 {
                            h = if d == 0 { 3 } else { height };
                            cap = Blocks::CRYSTAL_PINK;
                        } else if d == 3 && a + b > 3 { h = 1; }
                        mat = Blocks::MARBLE;
                    }
                    23 => {
                        if d == 3 && !(v == -3 && a < 2) { h = height + (if (a + b) % 2 == 0 { 1 } else { 0 }); }
                        mat = if b == 3 && a == 3 { Blocks::LOG_OAK } else { Blocks::BR_STONE };
                    }
                    24 => {
                        if d <= 2 && r.next_int_below(3) == 0 {
                            h = 1 + r.next_int_below(height - 2 * d + 1);
                            cap = Blocks::CRYSTAL_CYAN;
                        }
                        mat = Blocks::BR_SLATE;
                    }
                    25 => {
                        if d == 0 || d == 3 && r.next_boolean() { h = 1 + r.next_int_below(if d == 0 { height } else { 3 }); }
                        mat = Blocks::BR_CLAY;
                    }
                    26 => {
                        if b == 0 && a == 2 {
                            h = height;
                            cap = Blocks::CRYSTAL_CYAN;
                        } else if b == 0 && a < 2 { h = 1; }
                        mat = Blocks::MARBLE;
                    }
                    27 => {
                        if d == 2 && (a + b) % 2 == 0 {
                            h = 2 + r.next_int_below(4);
                            cap = Blocks::L_ELDER;
                        }
                        mat = Blocks::LOG_OAK;
                    }
                    28 => {
                        if b == 0 && a == 4 { h = height; } else if b == 0 && a == 3 { h = 2; }
                        mat = Blocks::MARBLE;
                    }
                    29 => {
                        if b <= 2 && a <= 3 {
                            h = 4 - a;
                            cap = Blocks::ICE;
                        }
                        mat = Blocks::BR_SLATE;
                    }
                    30 => {
                        if a == 3 && b == 2 { h = 5; } else if v == 1 && a <= 3 { h = 1; }
                        mat = Blocks::LOG_PALM;
                    }
                    _ => {}
                }
                let base: i32 = Blocks::H * (X + Z * Blocks::CS);
                if h > 0 {
                    {
                        let mut k: i32 = min(floor, y);
                        while k <= max(y + 1, floor + h) {
                            c.T.get().set(base + k, mat as i16);
                            c.D.get().set(base + k, 127);
                            k += 1;
                        }
                    }
                }
                if cap != 0 {
                    let top: i32 = base + max(y + 1, floor + h) + 1;
                    c.T.get().set(top, cap as i16);
                    // Frostveil caps are natural ice. Smooth terrain needs the matching density.
                    if ecology && Blocks::smooth(cap) { c.D.get().set(top, 127); }
                }
                if bio == 28 && b == 0 && a < 4 { c.T.get().set(base + floor + height, Blocks::MARBLE as i16); }
                if bio == 30 && a <= 3 && b <= 2 {
                    c.T.get().set(base + floor + 5, (if a % 2 == 0 { Blocks::ROOF_RED } else { Blocks::THATCH }) as i16);
                }
            }
        }
    }
}

