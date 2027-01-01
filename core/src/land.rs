//! The height, climate and colour of the land before any fresh water: Gen.land, Planet.coast, Ecology.basin and benches.
use crate::ecology;
use crate::exact::{cos, exp, hypot, sin};
use crate::noise::{Noise, ss};
use crate::world::{Col, Walker, World};

pub const SEA: f64 = 114.;
/// Size of the squares that hold one continent and one island each.
const CC: f64 = 15000.;
const IC: f64 = 2600.;

pub fn clamp(v: f64, a: f64, b: f64) -> f64 {
    if v < a {
        a
    } else if v > b {
        b
    } else {
        v
    }
}

pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// A mountain ridge with a slightly rounded crest.
fn crest(n: f64, round: f64) -> f64 {
    1. - (n * n + round).sqrt() + round.sqrt() * 0.5
}

/// Hollows of Glassroot Basin: above .3 lies a pool, the ring from .08 to .3 is its raised rim, where the crystals stand.
pub fn hollow(n: &Noise, x: f64, z: f64) -> f64 {
    0.86 * n.n2(x * 0.0118 + 311., z * 0.0118 - 87.) + 0.10 * n.n2(x * 0.047 - 19., z * 0.047 + 140.)
}

/// Where the climate of a place is looked up in worlds with broad regions: they are 2.5 to 4 times as wide as before, here more and there less.
/// Gen.broad does the same: change both.
pub fn broad(n: &Noise, x: f64, z: f64) -> (f64, f64) {
    (0.322 * x + 92. * n.n2(x * 0.00012 + 520., z * 0.00012 - 310.), 0.322 * z + 92. * n.n2(x * 0.00012 - 730., z * 0.00012 + 640.))
}

/// What Java knows about a kind of world.
pub struct Style {
    pub frontier: bool,
    pub wilds: bool,
    pub ecology: bool,
    /// Settlements, ruins and deep places come from realm/.
    pub realms: bool,
    /// Regions are several times as wide, see broad().
    pub vast: bool,
    /// Beds and plants of their own under water, see waters.rs.
    pub tides: bool,
    t: [f64; 2],
    h: [f64; 2],
    v: [f64; 2],
    ranges: f64,
    tall: f64,
    swell: f64,
    pub trees: f64,
    /// How many springs there are.
    pub wet: f64,
    /// Rows of the climate table in use.
    rows: usize,
    pub climate: Vec<[f64; 8]>,
    shape: Vec<[f64; 5]>,
    id: Vec<i32>,
    /// By biome: whether it has woods of its own, chance of a tree, how far groves and clearings alternate, how close crowns stand.
    pub woods: Vec<[f64; 4]>,
    /// Share of cells with a floating isle.
    pub isles: f64,
    pub seed: i32,
    /// Share of cells with a ruin, with a giant tree where woods are thin, and with more crystal spires.
    pub ruins: f64,
    pub giants: f64,
    pub spires: f64,
    /// How many places are tried for a town.
    pub villages: i32,
}

impl Style {
    /// In the order of Gen.Shared.numbers.
    pub fn read(n: &[f64]) -> Style {
        let rows = n[14] as usize;
        let (climate, rest) = n[15..].split_at(rows * 8);
        let (shape, rest) = rest.split_at(rows * 5);
        let (id, rest) = rest.split_at(rows);
        let (woods, rest) = rest.split_at(31 * 4);
        assert!(rest.len() == 9 && rows >= 25);
        Style {
            frontier: n[0] != 0.,
            wilds: n[1] != 0.,
            ecology: n[2] != 0.,
            realms: rest[6] != 0.,
            vast: rest[7] != 0.,
            tides: rest[8] != 0.,
            t: [n[3], n[4]],
            h: [n[5], n[6]],
            v: [n[7], n[8]],
            ranges: n[9],
            tall: n[10],
            swell: n[11],
            trees: n[12],
            wet: n[13],
            rows: if n[0] != 0. { rows } else { 15 },
            climate: climate.as_chunks().0.to_vec(),
            shape: shape.as_chunks().0.to_vec(),
            id: id.iter().map(|&v| v as i32).collect(),
            woods: woods.as_chunks().0.to_vec(),
            isles: rest[0],
            seed: rest[1] as i32,
            ruins: rest[2],
            giants: rest[3],
            spires: rest[4],
            villages: rest[5] as i32,
        }
    }
}

/// One continent: x, z, radius, cosine and sine of its turn, stretch.
fn mass(n: &Noise, i: i32, j: i32) -> [f64; 6] {
    let home = i == 0 && j == 0;
    let g = if home { 0.08 } else { 0.27 };
    let r = if home {
        5600. + 900. * n.hash(i, j, 603)
    } else if n.hash(i, j, 604) < 0.12 {
        900.
    } else {
        3700. + 2900. * n.hash(i, j, 603)
    };
    let a = n.hash(i, j, 605) * 3.1416;
    [(i as f64 + g * (2. * n.hash(i, j, 601) - 1.)) * CC, (j as f64 + g * (2. * n.hash(i, j, 602) - 1.)) * CC, r, cos(a), sin(a), 1. + 0.30 * n.hash(i, j, 606)]
}

/// One island: x, z, radius, 0 when there is none.
fn island(n: &Noise, i: i32, j: i32) -> [f64; 3] {
    let g = 0.16 + 0.62 * ss(-0.05, 0.35, n.n2(i as f64 * 0.31 + 8.3, j as f64 * 0.31 - 2.7));
    let r = if n.hash(i, j, 611) > g {
        0.
    } else {
        let k = n.hash(i, j, 614);
        150. + 800. * (k * k)
    };
    [(i as f64 + 0.18 + 0.64 * n.hash(i, j, 612)) * IC, (j as f64 + 0.18 + 0.64 * n.hash(i, j, 613)) * IC, r]
}

/// The nine squares around the place looked at last, which are nearly always the ones needed next.
pub struct Around<const N: usize> {
    at: Option<(i32, i32)>,
    cells: [[f64; N]; 9],
}

impl<const N: usize> Default for Around<N> {
    fn default() -> Self {
        Around { at: None, cells: [[0.; N]; 9] }
    }
}

impl<const N: usize> Around<N> {
    fn get(&mut self, i: i32, j: i32, make: impl Fn(i32, i32) -> [f64; N]) -> &[[f64; N]; 9] {
        if self.at != Some((i, j)) {
            self.cells = std::array::from_fn(|k| make(i - 1 + k as i32 / 3, j - 1 + k as i32 % 3));
            self.at = Some((i, j));
        }
        &self.cells
    }
}

impl World {
    fn inland(&self, m: &mut Walker, x: f64, z: f64) -> f64 {
        let mut best: f64 = -1.;
        for &[mx, mz, r, c, s, w] in m.masses.get((x / CC + 0.5).floor() as i32, (z / CC + 0.5).floor() as i32, |i, j| mass(&self.n, i, j)) {
            let (dx, dz) = (x - mx, z - mz);
            let (u, v) = ((dx * c + dz * s) / w, (dz * c - dx * s) * w.sqrt());
            best = best.max(1. - (u * u + v * v).sqrt() / r);
        }
        best
    }

    fn isle(&self, m: &mut Walker, x: f64, z: f64, rough: f64) -> f64 {
        let mut best: f64 = -1.;
        for &[mx, mz, r] in m.isles.get((x / IC).floor() as i32, (z / IC).floor() as i32, |i, j| island(&self.n, i, j)) {
            if r > 0. {
                best = best.max(1. - hypot(x - mx, z - mz) / (r * (1. + rough)));
            }
        }
        best
    }

    /// Height above the coast in noise units: below -.1 is sea, above .12 dry land, about 1 deep inland.
    fn coast(&self, m: &mut Walker, x: f64, z: f64, wx: f64, wz: f64) -> f64 {
        let n = &self.n;
        let k = self.inland(m, x + 700. * n.n2(x * 0.00021, z * 0.00021 + 61.), z + 700. * n.n2(x * 0.00021 + 47., z * 0.00021));
        let fine = n.n2(wx * 0.0027 + 50., wz * 0.0027);
        let mid = n.n2(wx * 0.00058, wz * 0.00058);
        let mut c = 1.75 * k + 0.06 + mid * (if k > 0. { 0.62 - 0.25 * k.min(1.) } else { 0.40 }) + fine * 0.24 + 0.7 * exp((-(x * x + z * z) / 1400000.).max(-700.));
        if c < 0.5 {
            let i = self.isle(m, x, z, 0.45 * mid + 0.30 * fine);
            if i > -0.4 {
                let e = i * 0.85 + 0.05 + fine * 0.10;
                let h = clamp(0.5 + 0.5 * (e - c) / 0.2, 0., 1.);
                c = lerp(c, e, h) + 0.2 * h * (1. - h);
            }
        }
        c
    }

    /// Hollows of Glassroot Basin with their raised rims.
    fn basin(&self, x: f64, z: f64, h: f64, share: f64) -> f64 {
        let k = hollow(&self.n, x, z);
        let rim = ss(0.04, 0.16, k) * (1. - ss(0.18, 0.32, k));
        let h = h + share * rim * 2.6;
        lerp(h, h.min(SEA - 2.1), share * ss(0.22, 0.56, k))
    }

    /// Frostveil's steps.
    fn benches(&self, x: f64, z: f64, h: f64, share: f64) -> f64 {
        let n = &self.n;
        let warp = 2.4 * n.n2(x * 0.0105 + 64., z * 0.0105 - 31.);
        let u = (h - SEA + warp) / 7.;
        let floor = u.floor();
        let step = SEA - warp + 7. * (floor + ss(0.80, 1., u - floor));
        lerp(h, step, share * ss(-0.30, 0.05, n.n2(x * 0.0061 - 140., z * 0.0061 + 52.)))
    }

    /// One place. The order of every sum is that of Gen.land, so that both round alike.
    pub fn land(&self, m: &mut Walker, x: f64, z: f64, o: &mut Col) {
        let (n, l) = (&self.n, &self.style);
        let n2 = |x, z| n.n2(x, z);
        let wx = x + 38. * n2(x * 0.0041 + 3.1, z * 0.0041);
        let wz = z + 38. * n2(x * 0.0041, z * 0.0041 + 9.7);
        let c = self.coast(m, x, z, wx, wz);
        // mountains stand in long ranges with foothills; most of the land lies between them
        let land = ss(-0.10, 0.12, c);
        let rg = 1. - (n2(wx * 0.00023 + 300., wz * 0.00023 - 120.) + 0.10 * n2(wx * 0.0016, wz * 0.0016 + 77.)).abs();
        let place = ss(-0.06, 0.24, n2(x * 0.00036 + 71., z * 0.00036 + 23.)) * ss(0.02, 0.28, c);
        let wide = rg + 0.07 * n2(wx * 0.0011 - 55., wz * 0.0011 + 8.);
        let mm = ss(0.40 + l.ranges * 0.8, 0.97 + l.ranges * 0.2, wide) * place;
        let foot = ss(0.22 + l.ranges * 0.8, 0.66 + l.ranges * 0.5, wide) * place;
        let climate = if l.frontier { 2.15 } else { 1. };
        let (bx, bz) = if l.vast { broad(n, x, z) } else { (x, z) };
        let warmth = clamp((n2(bx * 0.00056 * climate + 100., bz * 0.00056 * climate) * 0.88 + n2(bx * 0.0036, bz * 0.0036 + 50.) * 0.09) * 1.22, -1., 1.);
        let wetness = clamp((n2(bx * 0.00064 * climate - 60., bz * 0.00064 * climate + 210.) * 0.88 + n2(bx * 0.004 + 31., bz * 0.004) * 0.09) * 1.22 + 0.10, -1., 1.);
        let variety = clamp((n2(bx * 0.00078 * climate + 410., bz * 0.00078 * climate + 77.) * 0.88 + n2(bx * 0.0044 + 5., bz * 0.0044 + 8.) * 0.09) * 1.4, -1., 1.);
        let warmth = clamp(l.t[0] + (warmth + 0.38 * sin(z * 1.047e-4)) * l.t[1], -1., 1.);
        let wetness = clamp(l.h[0] + wetness * l.h[1], -1., 1.);
        let variety = clamp(l.v[0] + variety * l.v[1], -1., 1.);

        let mut w = [0.; 32];
        let (mut sw, mut best, mut second, mut bi, mut other) = (0., -1., -1., 0, 0);
        // red, green, blue, trees, then the five numbers of SHAPE
        let mut sum = [0.; 9];
        for i in 0..l.rows {
            let (q, f) = (&l.climate[i], &l.shape[i]);
            let (dt, dh, dv) = (warmth - q[0], wetness - q[1], variety - q[2]);
            let e = exp(-17. * (dt * dt + dh * dh * 0.85 + dv * dv * q[7])) + 1e-9;
            w[i] = e;
            sw += e;
            if e > best {
                (second, other) = (best, bi);
                (best, bi) = (e, i);
            } else if e > second {
                (second, other) = (e, i);
            }
            for k in 0..4 {
                sum[k] += q[3 + k] * e;
            }
            for k in 0..5 {
                sum[4 + k] += f[k] * e;
            }
        }
        // Mix the two closest climates in continuous patches.
        let mut patch_bio = l.id[bi];
        let gap = (best - second) / (best + second);
        if gap < 0.64 {
            let patch = 0.53 * n2(x * 0.046 + 113., z * 0.046 - 61.) + 0.26 * n2(x * 0.151 - 32., z * 0.151 + 17.) + 0.16 * n2(x * 0.44 + 47., z * 0.44);
            if (if bi < other { patch } else { -patch }) > gap {
                patch_bio = l.id[other];
            }
        }
        let [mut r, mut g, mut b, mut trees, lift, mut a1, mut a2, a3, hi] = sum.map(|s| s / sw);
        a1 *= l.swell;
        a2 *= l.swell;
        trees *= l.trees;
        let (wb, dune) = (w[12] / sw, w[4] / sw);
        let desert = wb + dune;
        let marsh = w[9] / sw;

        let swell = (n2(wx * 0.0023, wz * 0.0023) * 1.7 * a1 + n2(wx * 0.0095, wz * 0.0095 + 40.) * 1.25 * a2 + n2(x * 0.042, z * 0.042) * 1.4 * a3 + n2(x * 0.11, z * 0.11 + 9.) * 0.22) * ss(0., 0.3, c);
        let mut h = SEA + 7. + lift * ss(0.02, 0.34, c) + swell + 6. * ss(0.2, 0.8, c) * (1. - marsh) + foot * (7. + 9. * n2(wx * 0.0056 + 21., wz * 0.0056));
        if mm > 0. {
            // a broad body with long main ridges; side ridges run down from them and fade out towards the blunt summits
            let ux = x + 64. * n2(x * 0.0017 + 17., z * 0.0017) + 7. * n2(x * 0.0075, z * 0.0075 + 51.);
            let uz = z + 64. * n2(x * 0.0017, z * 0.0017 - 29.) + 7. * n2(x * 0.0075 + 51., z * 0.0075);
            let mut a = crest(n2(ux * 0.0011 + 11., uz * 0.0011), 0.022);
            let mut d = crest(n2(ux * 0.0031, uz * 0.0031 + 5.), 0.036);
            let e = crest(n2(ux * 0.0096 + 60., uz * 0.0096), 0.040);
            let k = n2(ux * 0.026 + 7., uz * 0.026 - 3.);
            a *= a;
            d *= d;
            let tall = 0.46 + 0.70 * ss(-0.35, 0.30, n2(x * 0.00041 - 90., z * 0.00041 + 140.));
            let top = ss(0.50, 0.90, a);
            let saddle = n2(wx * 0.0023 + 33., wz * 0.0023 - 71.);
            let mut v = 0.15 + a * (0.54 + 0.20 * saddle) + d * (0.09 + 0.15 * a) * (1. - 0.55 * top) + e * (0.045 + 0.04 * a) * (1. - 0.90 * top) + k * 0.014 * (1. - 0.8 * top);
            if v > 0.56 {
                v = 0.56 + 0.36 * (1. - exp((0.56 - v) / 0.36));
            }
            // shoulders with cliffs below them
            let sh = n2(ux * 0.0047 - 13., uz * 0.0047 + 88.);
            h += mm * (18. + 400. * l.tall * tall * v + (ss(0.02, 0.22, sh) * 26. + ss(0.30, 0.50, sh) * 24.) * tall * (1. - top * 0.8));
        }
        let p = n2(wx * 0.0038 - 40., wz * 0.0038 + 12.);
        let pm = ss(-0.2, 0.15, n2(x * 0.0016 + 9., z * 0.0016 - 31.));
        h += (ss(0.10, 0.21, p) * 13. + ss(0.38, 0.48, p) * 13.) * pm * land * (1. - mm * 0.95) * hi.max(foot * 0.45);
        if desert > 0.02 {
            let du = 1. - n2(wx * 0.014, wz * 0.009).abs();
            let q = n2(wx * 0.0055 + 70., wz * 0.0055);
            h += (du * du * 9. * dune + (ss(0.02, 0.09, q) * 24. + ss(0.24, 0.30, q) * 20. + ss(0.42, 0.47, q) * 14.) * wb) * land;
        }
        let bottom = if c > -0.1 {
            SEA - 7.
        } else {
            SEA - 7. - 22. * ss(-0.1, -0.6, c) - 30. * ss(-0.5, -1.3, c) + (5. * n2(x * 0.006, z * 0.006 + 33.) + 2. * n2(x * 0.03, z * 0.03)) * ss(-0.1, -0.5, c)
        };
        h = lerp(bottom, h, land);
        if marsh > 0.25 {
            // wetland: pools between low banks
            let low = SEA + 1.1 + 2.7 * n2(x * 0.021 + 61., z * 0.021) + 1.3 * n2(x * 0.057, z * 0.057 - 44.);
            h = lerp(h, h.min(low), ss(0.25, 0.65, marsh) * land * (1. - foot) * 0.92);
        }
        if l.wilds {
            let (glass, frost, level) = (w[19] / sw, w[24] / sw, land * (1. - foot) * (1. - mm));
            if glass > 0.28 {
                h = self.basin(x, z, h, ss(0.28, 0.68, glass) * level);
            }
            if frost > 0.28 {
                h = self.benches(x, z, h, ss(0.28, 0.62, frost) * land * (1. - mm));
            }
        }
        if h > 440. {
            h = 440. + (h - 440.) * 0.30;
        }
        let al = mm * 0.7;
        r = lerp(r, 112., al);
        g = lerp(g, 156., al);
        b = lerp(b, 80., al);
        let pt = n2(x * 0.021, z * 0.021) * 0.07 + n2(x * 0.006 + 9., z * 0.006) * 0.08;
        r *= 1. + pt * 1.2;
        g *= 1. + pt * 0.5;
        b *= 1. - pt;
        let field = n2(x * 0.013 + 88., z * 0.013);
        *o = Col { h, mm, t: warmth, hu: wetness, v: variety, wd: desert, land, r: clamp(r, 0., 255.), g: clamp(g, 0., 255.), b: clamp(b, 0., 255.), bio: l.id[bi], surface_bio: patch_bio, ..Col::DRY };
        if l.ecology {
            ecology::climate(l, o, field, pt, trees);
        } else {
            o.tree = trees * ss(-0.35, 0.3, field) * 1.25;
        }
    }
}
