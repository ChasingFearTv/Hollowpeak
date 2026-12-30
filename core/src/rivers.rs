//! Drainage of the land, after Rivers.java: springs, the way down, lakes and falls, and how they shape the ground.
//! The order of every sum and of every list is that of the Java version, so that both come to the same water.
use crate::exact::{atan2, hypot, pow, sin};
use crate::land::{SEA, clamp};
use crate::noise::ss;
use crate::world::{Cell, Col, Walker, World};
use std::collections::HashMap;
use std::sync::Arc;

/// Distance between points of the height grid.
const STEP: f64 = 24.;
/// One possible spring per square of this size.
const SPRINGS: f64 = 440.;
/// A river ends at the latest this far from its spring.
const REACH: f64 = 3400.;
/// Land is looked up in squares of this size; each lists the water near it.
const TILE: i32 = 128;
const MARGIN: i32 = 56;
const BLOCK: i32 = 64;
/// Surface of the sea, a little below the top of its uppermost voxel.
const SEALEVEL: f64 = SEA - 0.12;
/// Numbers of one waterfall in Chunk.falls.
pub const FALL: usize = 8;

/// A straight piece of river, or a round lake.
#[derive(Clone, Copy, Default)]
pub struct Seg {
    x0: f32,
    z0: f32,
    x1: f32,
    z1: f32,
    l0: f32,
    l1: f32,
    w: f32,
    slope: f32,
    /// Water level above the fall this piece starts with, or 0.
    up: f32,
    depth: f32,
    edge: i64,
    size: f32,
    lake: bool,
    river: i32,
    /// Direction of the current.
    dx: f32,
    dz: f32,
    /// Below a tall fall: place and direction of the cliff it drops from.
    cliff: Option<[f32; 4]>,
    /// Steepness of the valley sides.
    side: f32,
}

/// The way from one resting point of the water to the next lower one.
pub struct Edge {
    to: Cell,
    cells: Vec<Cell>,
    flooded: i32,
    end: bool,
}

fn key(c: Cell) -> i64 {
    (c.0 as i64) << 32 | c.1 as u32 as i64
}

/// The two halves of a number folded, as Java's (int) (k ^ k >>> 32).
fn fold(k: i64) -> i32 {
    (k ^ ((k as u64) >> 32) as i64) as i32
}

/// Math.round.
fn round(v: f64) -> i32 {
    let f = v.floor();
    (if v - f >= 0.5 { f + 1. } else { f }) as i32
}

/// The order in which Java's HashMap hands out its entries. keys: in the order in which they were put there.
fn as_in_java<T>(mut items: Vec<(i32, T)>) -> Vec<T> {
    let mut room = 16;
    while items.len() * 4 > room * 3 {
        room *= 2;
    }
    items.sort_by_key(|(k, _)| (k ^ ((*k as u32) >> 16) as i32) as usize & (room - 1));
    items.into_iter().map(|(_, v)| v).collect()
}

impl World {
    fn px(&self, c: Cell) -> f64 {
        (c.0 as f64 + (self.n.hash(c.0, c.1, 801) - 0.5) * 0.7) * STEP
    }

    fn pz(&self, c: Cell) -> f64 {
        (c.1 as f64 + (self.n.hash(c.0, c.1, 802) - 0.5) * 0.7) * STEP
    }

    fn height(&self, m: &mut Walker, c: Cell) -> f32 {
        let k = (c.0.div_euclid(BLOCK), c.1.div_euclid(BLOCK));
        if m.block.as_ref().is_none_or(|b| b.0 != k) {
            let block = self.heights.get(k).unwrap_or_else(|| {
                let mut o = Col::DRY;
                let block: Arc<[f32]> = (0..BLOCK * BLOCK)
                    .map(|q| {
                        let c = (k.0 * BLOCK + q % BLOCK, k.1 * BLOCK + q / BLOCK);
                        self.land(m, self.px(c), self.pz(c), &mut o);
                        o.h as f32
                    })
                    .collect();
                self.heights.put(k, block, usize::MAX)
            });
            m.block = Some((k, block));
        }
        m.block.as_ref().unwrap().1[(c.0 - k.0 * BLOCK + (c.1 - k.1 * BLOCK) * BLOCK) as usize]
    }

    /// Floods outwards from a grid point, lowest ground first, until lower ground is found.
    fn next(&self, m: &mut Walker, from: Cell) -> Arc<Edge> {
        if let Some(e) = self.edges.get(from) {
            return e;
        }
        let mut search = std::mem::take(&mut m.search);
        let mut out = [0; crate::drainage::WORDS];
        search.run([from.0, from.1], |p| self.height(m, (p[0], p[1])), &mut out);
        m.search = search;
        assert!(out[0] == 1);
        let to = (out[2], out[3]);
        let cells = out[5..5 + 2 * out[4] as usize].as_chunks::<2>().0.iter().map(|c| (c[0], c[1])).collect();
        self.edges.put(from, Arc::new(Edge { to, cells, flooded: out[1], end: to == from }), usize::MAX)
    }

    /// The river that rises in a spring square; empty when that square has no spring.
    fn river(&self, m: &mut Walker, g: Cell) -> Arc<[Seg]> {
        self.rivers.get(g).unwrap_or_else(|| {
            let river = self.trace(m, g).into();
            self.rivers.put(g, river, usize::MAX)
        })
    }

    fn trace(&self, m: &mut Walker, (gx, gz): Cell) -> Vec<Seg> {
        let n = &self.n;
        let id = gx.wrapping_mul(7919) ^ gz.wrapping_mul(104729);
        let mut hc = Col::DRY;
        // melt water high in the mountains
        let (mut tx, mut tz, mut th) = (0., 0., 0.);
        for q in 0..14 {
            let x = (gx as f64 + n.hash(gx.wrapping_mul(16).wrapping_add(q), gz, 815)) * SPRINGS;
            let z = (gz as f64 + n.hash(gx, gz.wrapping_mul(16).wrapping_add(q), 816)) * SPRINGS;
            self.land(m, x, z, &mut hc);
            if hc.mm > 0.3 && hc.h > SEA + 60. && hc.h < SEA + 260. && hc.h > th {
                (tx, tz, th) = (x, z, hc.h);
            }
        }
        for t in if th > 0. { -1 } else { 0 }..3 {
            let (x, z) = if t < 0 { (tx, tz) } else { ((gx as f64 + n.hash(gx, gz, 810 + t)) * SPRINGS, (gz as f64 + n.hash(gx, gz, 820 + t)) * SPRINGS) };
            let start = (round(x / STEP), round(z / STEP));
            self.land(m, self.px(start), self.pz(start), &mut hc);
            if hc.h < SEA + 9. || hc.land < 0.98 || hc.h > SEA + 280. {
                continue;
            }
            let wet = self.style.wet
                * if hc.wd > 0.4 {
                    0.10
                } else if hc.bio == 7 {
                    0.30
                } else if hc.bio == 5 {
                    0.34
                } else {
                    0.74
                };
            if t >= 0 && n.hash(gx, gz, 830 + t) > wet {
                break;
            }
            if let Some(river) = self.flow(m, start, id) {
                return river;
            }
        }
        Vec::new()
    }

    /// The whole river from its spring, or None when it is too short to be one.
    fn flow(&self, m: &mut Walker, start: Cell, id: i32) -> Option<Vec<Seg>> {
        let n = &self.n;
        // resting points and the ways between them
        let (sx, sz) = (self.px(start), self.pz(start));
        let mut pts = vec![[sx, sz, 0.]];
        let mut lakes: Vec<([f64; 4], usize)> = Vec::new();
        let mut ids: Vec<i64> = Vec::new();
        let mut level: Vec<f64> = Vec::new();
        let (mut c, mut run) = (start, 0.);
        loop {
            let h = self.height(m, c) as f64;
            let lv = h - 1.15;
            let k = ids.len();
            ids.push(key(c));
            if h < SEA + 1.3 {
                level.push(SEALEVEL);
                break;
            }
            level.push(SEALEVEL.max(lv));
            let e = self.next(m, c);
            if e.flooded > 14 || e.end {
                lakes.push(([self.px(c), self.pz(c), (9. + ((e.flooded + 1) as f64).sqrt() * STEP * 0.36).min(68.), SEALEVEL.max(lv)], k));
            }
            if e.end {
                break;
            }
            let p = *pts.last().unwrap();
            let (mut len, mut x0, mut z0) = (0., p[0], p[1]);
            for &q in &e.cells {
                let (a, b) = (self.px(q), self.pz(q));
                len += hypot(a - x0, b - z0);
                (x0, z0) = (a, b);
            }
            let mut s = 0.;
            (x0, z0) = (p[0], p[1]);
            for &q in &e.cells {
                let (x1, z1) = (self.px(q), self.pz(q));
                let l = hypot(x1 - x0, z1 - z0);
                let bend = (n.hash(q.0, q.1, 805) - 0.5) * 0.42;
                pts.push([(x0 + x1) / 2. - (z1 - z0) * bend, (z0 + z1) / 2. + (x1 - x0) * bend, k as f64 + (s + l * 0.5) / len]);
                s += l;
                pts.push([x1, z1, k as f64 + s / len]);
                (x0, z0) = (x1, z1);
            }
            run += len;
            c = e.to;
            if hypot(self.px(c) - sx, self.pz(c) - sz) > REACH - 200. {
                let l2 = SEALEVEL.max(self.height(m, c) as f64 - 1.15);
                lakes.push(([self.px(c), self.pz(c), 34., l2], k + 1));
                ids.push(key(c));
                level.push(l2);
                break;
            }
        }
        if pts.len() < 5 || run < 110. {
            return None;
        }
        for _ in 0..2 {
            let mut f = vec![pts[0]];
            for w in pts.windows(2) {
                let (a, b) = (w[0], w[1]);
                f.push(std::array::from_fn(|i| a[i] * 0.75 + b[i] * 0.25));
                f.push(std::array::from_fn(|i| a[i] * 0.25 + b[i] * 0.75));
            }
            f.push(*pts.last().unwrap());
            pts = f;
        }
        // lengths of the stretches decide where the water glides and where it falls
        let nodes = level.len();
        let mut len = vec![0.; nodes];
        for w in pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            len[(((a[2] + b[2]) / 2.) as usize).min(nodes - 1)] += hypot(b[0] - a[0], b[1] - a[1]);
        }
        // where the land drops a lot over a short way, the river has cut back into the slope: one tall fall into a gorge
        let (mut great, mut wide, mut along) = (vec![0.; nodes], vec![0f64; nodes], vec![0.; nodes]);
        for k in 1..nodes {
            along[k] = along[k - 1] + len[k - 1];
        }
        let mut k = 1;
        while k + 1 < nodes {
            let here = k;
            k += 1;
            let ch = fold(ids[here]).wrapping_mul(17).wrapping_add(ids[here] as i32);
            if n.hash(ch, 3, 814) > 0.8 {
                continue;
            }
            let reach = 90. + 150. * n.hash(ch, 4, 814) + if level[here] > SEA + 55. { 110. } else { 0. };
            let mut e = here;
            while e + 1 < nodes && along[e + 1] - along[here] <= reach {
                e += 1;
            }
            if e == here {
                continue;
            }
            let mut drop = level[here] - level[e];
            if drop > 118. {
                while e > here + 1 && level[here] - level[e] > 118. {
                    e -= 1;
                }
                drop = level[here] - level[e];
            }
            if drop < 16. || (level[here] - level[here + 1]) / len[here].max(1.) < 0.10 {
                continue;
            }
            let lo = level[e];
            great[here] = drop;
            let w = clamp(drop * 0.15 * (0.55 + 0.8 * n.hash(ch, 5, 814)), 1.6, 8.5).min(345. / drop);
            level[here + 1..e].fill(lo);
            for q in 0..nodes {
                wide[q] = wide[q].max(if q <= here { w * ss(-170., -25., along[q] - along[here]) } else { w * 0.92 });
            }
            k = e;
        }
        let mut out = self.pieces(id, &pts, &ids, &level, &len, &great, &wide);

        for &([x, z, r, l], k) in &lakes {
            for g in &mut out {
                let d = hypot(g.x0 as f64 - x, g.z0 as f64 - z).min(hypot(g.x1 as f64 - x, g.z1 as f64 - z));
                if d < r * 0.96 && g.l1 as f64 > l && (g.l1 as f64) < l + 4. {
                    g.l0 = g.l0.min(l as f32);
                    g.l1 = l as f32;
                    g.up = 0.;
                    g.slope = 0.004;
                }
            }
            let (x, z, l) = (x as f32, z as f32, l as f32);
            out.push(Seg { lake: true, x0: x, x1: x, z0: z, z1: z, w: r as f32, l0: l, l1: l, depth: (2.2 + r * 0.07) as f32, edge: ids[k] ^ 0x55_5555_5555, size: 1e6, river: id, side: 0.52, ..Seg::default() });
        }
        // the level only ever goes down
        let mut now = 1e9f32;
        for g in out.iter_mut().filter(|g| !g.lake) {
            let t0 = now.min(if g.up > 0. { g.up } else { g.l0 });
            if g.up > 0. {
                g.up = t0;
                g.l0 = g.l0.min(t0);
                if g.up - g.l0 < 0.9 {
                    g.up = 0.;
                }
            } else {
                g.l0 = t0;
            }
            g.l1 = g.l1.min(g.l0);
            now = g.l1;
        }
        for i in 0..out.len() {
            let k = out[i];
            if !k.lake {
                continue;
            }
            let (mut lo, mut d0) = (k.l0, 1e9f32);
            for g in out.iter().filter(|g| !g.lake) {
                let d = hypot((g.x1 - k.x0) as f64, (g.z1 - k.z0) as f64) as f32;
                if d < d0 {
                    d0 = d;
                    lo = g.l1;
                }
            }
            if d0 < k.w {
                out[i].l0 = k.l0.min(lo);
                out[i].l1 = out[i].l0;
            }
        }
        let (x, z, l) = (pts[0][0] as f32, pts[0][1] as f32, level[0] as f32);
        out.push(Seg { lake: true, x0: x, x1: x, z0: z, z1: z, w: 2.6, l0: l, l1: l, depth: 1.1, edge: ids[0] ^ 0x33_3333_3333, size: 1e5, river: id, side: 0.52, ..Seg::default() });
        Some(out)
    }

    /// The straight pieces along the way, cut where the water falls.
    fn pieces(&self, id: i32, pts: &[[f64; 3]], ids: &[i64], level: &[f64], len: &[f64], great: &[f64], wide: &[f64]) -> Vec<Seg> {
        let (n, nodes) = (&self.n, level.len());
        let mut out: Vec<Seg> = Vec::new();
        let mut gone = 0.;
        // the last tall fall: place and direction, its upper level, how far down the river it is
        let mut cliff: Option<([f32; 4], f32, f64)> = None;
        for pair in pts.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let st = (((a[2] + b[2]) / 2.) as usize).min(nodes - 1);
            let after = (st + 1).min(nodes - 1);
            let la = level[st];
            let drop = la - level[after];
            let stretch = len[st].max(1.);
            let ek = ids[st];
            let eh = fold(ek).wrapping_mul(31).wrapping_add(ek as i32);
            let most = 4.5 + 13. * pow(n.hash(eh, 0, 811), 1.6);
            let falls = if great[st] > 0. {
                1
            } else if drop > 2. && drop / stretch > 0.16 {
                (drop / most).ceil() as i32
            } else {
                0
            };
            let (u0, u1) = (a[2] - st as f64, b[2] - st as f64);
            let l = hypot(b[0] - a[0], b[1] - a[1]);
            if l < 1e-6 {
                continue;
            }
            let w = (wide[st] + (wide[after] - wide[st]) * clamp((u0 + u1) / 2., 0., 1.)).max(1.0 + 6.8 * ss(0., 1700., gone) + 0.5 * (n.hash(eh, 1, 812) - 0.5)) * if falls > 0 { 0.82 } else { 1. };
            let lip = clamp(5. / stretch, 0.12, 0.5);
            let mut cuts = vec![u0];
            for q in 0..falls {
                let c = if great[st] > 0. { lip } else { (q as f64 + 0.10) / falls as f64 };
                if c > u0 && c <= u1 {
                    cuts.push(c);
                }
            }
            cuts.push(u1);
            for (q, c) in cuts.windows(2).enumerate() {
                let (c0, c1) = (c[0], c[1]);
                let (f0, f1) = ((c0 - u0) / (u1 - u0), (c1 - u0) / (u1 - u0));
                let mut g = Seg {
                    x0: (a[0] + (b[0] - a[0]) * f0) as f32,
                    z0: (a[1] + (b[1] - a[1]) * f0) as f32,
                    x1: (a[0] + (b[0] - a[0]) * f1) as f32,
                    z1: (a[1] + (b[1] - a[1]) * f1) as f32,
                    w: w as f32,
                    dx: ((b[0] - a[0]) / l) as f32,
                    dz: ((b[1] - a[1]) / l) as f32,
                    edge: ek,
                    size: gone as f32,
                    river: id,
                    side: 0.52,
                    ..Seg::default()
                };
                if falls > 0 {
                    let mid = (c0 + c1) / 2.;
                    let step = if great[st] > 0. { i32::from(mid > lip) } else { (mid * falls as f64 + 0.90).floor() as i32 };
                    g.l0 = (la - drop * step as f64 / falls as f64) as f32;
                    g.l1 = g.l0;
                    if q > 0 {
                        g.up = (la - drop * (step - 1) as f64 / falls as f64) as f32;
                    }
                    g.slope = 0.02;
                } else {
                    g.l0 = (la - drop * clamp(c0, 0., 1.)) as f32;
                    g.l1 = (la - drop * clamp(c1, 0., 1.)) as f32;
                    g.slope = (drop / stretch) as f32;
                }
                g.depth = (0.55 + 0.36 * w) as f32;
                let new = g.up > 0. && g.up - g.l0 > 13.;
                if new {
                    cliff = Some(([g.x0, g.z0, g.dx, g.dz], g.up, gone));
                }
                if let Some((at, up, from)) = cliff {
                    if gone - from < 260. && up - g.l0 > 2. {
                        g.cliff = Some(at);
                        g.side = (0.52 + 0.75 * ss(12., 45., (up - g.l0) as f64) * (1. - ss(120., 260., gone - from))) as f32;
                        g.depth += if new { 1.5 } else { 0. };
                    } else {
                        cliff = None;
                    }
                }
                out.push(g);
            }
            gone += l;
        }
        out
    }

    /// The water near a place.
    fn near(&self, m: &mut Walker, x: f64, z: f64) -> Arc<[Seg]> {
        let k = ((x / TILE as f64).floor() as i32, (z / TILE as f64).floor() as i32);
        if let Some((at, t)) = &m.tile
            && *at == k
        {
            return t.clone();
        }
        let t = self.tiles.get(k).unwrap_or_else(|| {
            let tile = self.gather(m, k).into();
            self.tiles.put(k, tile, 40000)
        });
        m.tile = Some((k, t.clone()));
        t
    }

    fn gather(&self, m: &mut Walker, k: Cell) -> Vec<Seg> {
        let (x0, z0) = ((k.0 * TILE - MARGIN) as f64, (k.1 * TILE - MARGIN) as f64);
        let size = (TILE + 2 * MARGIN) as f64;
        let (x1, z1) = (x0 + size, z0 + size);
        let mut all: Vec<Seg> = Vec::new();
        let cells = |a: f64, b: f64| ((a - REACH) / SPRINGS).floor() as i32..=((b + REACH) / SPRINGS).floor() as i32;
        for j in cells(z0, z1) {
            for i in cells(x0, x1) {
                all.extend(self.river(m, (i, j)).iter().filter(|s| {
                    let r = s.w as f64;
                    !(s.x0.max(s.x1) as f64 + r < x0 || s.x0.min(s.x1) as f64 - r > x1 || s.z0.max(s.z1) as f64 + r < z0 || s.z0.min(s.z1) as f64 - r > z1)
                }));
            }
        }
        // where rivers share a bed, the biggest one shapes it
        let mut best: HashMap<i64, (f32, i32)> = HashMap::new();
        for s in &all {
            let b = best.entry(s.edge).or_insert((s.size, s.river));
            if s.size > b.0 || s.size == b.0 && s.river > b.1 {
                *b = (s.size, s.river);
            }
        }
        all.retain(|s| best[&s.edge].1 == s.river);
        all.sort_by(|a, b| a.edge.cmp(&b.edge).then(a.size.total_cmp(&b.size)).then(a.x0.total_cmp(&b.x0)));
        joins(&mut all);
        all
    }

    /// Shapes a column of land around nearby water: bed, banks and valley sides, and fills in the water level and current.
    pub fn shape(&self, m: &mut Walker, x: f64, z: f64, o: &mut Col) {
        let t = self.near(m, x, z);
        if t.is_empty() {
            return;
        }
        let n = &self.n;
        let mut h = o.h;
        let (mut e0, mut le_inside, mut bed, mut roof, mut out, mut lout) = (99., 1e9, 0., 1e9, 99., 0.);
        let mut water: Option<&Seg> = None;
        let gorge = ss(0.08, 0.45, o.mm);
        for s in t.iter() {
            let (dx, dz) = ((s.x1 - s.x0) as f64, (s.z1 - s.z0) as f64);
            let l2 = dx * dx + dz * dz;
            let u = if l2 < 1e-9 { 0. } else { clamp(((x - s.x0 as f64) * dx + (z - s.z0 as f64) * dz) / l2, 0., 1.) };
            let (qx, qz) = (x - s.x0 as f64 - dx * u, z - s.z0 as f64 - dz * u);
            let d = (qx * qx + qz * qz).sqrt();
            let mut w = s.w as f64;
            if d > w + MARGIN as f64 {
                continue;
            }
            if s.lake {
                let a = atan2(qz, qx);
                w *= 1. + 0.20 * sin(a * 2. + s.x0 as f64) + 0.12 * sin(a * 3. + s.z0 as f64 * 0.7) + 0.10 * n.n2(x * 0.05, z * 0.05);
            } else {
                w *= 1. + 0.22 * n.n2(x * 0.06 + 31., z * 0.06);
            }
            let e = d - w;
            let lv = s.l0 as f64 + (s.l1 - s.l0) as f64 * u;
            if e < 0. {
                let q = d / w;
                let b = lv - s.depth as f64 * (1. - q * q).max(0.).sqrt() - 0.22;
                if lv < le_inside - 0.01 || lv < le_inside + 0.01 && b < bed {
                    bed = if lv < le_inside - 0.01 { b } else { b.min(bed) };
                    le_inside = lv;
                    water = Some(s);
                }
            } else {
                let slope = if s.lake { 0.30 } else { s.side as f64 };
                let mut r = lv + 0.45 + e * slope + e * e * 0.022;
                if e > 9. {
                    // mountain valleys close towards their rim instead of ending in a sheer wall
                    r += (e - 9.) * (e - 9.) * 0.085 * gorge;
                }
                if let Some([cx, cz, dx, dz]) = s.cliff {
                    let back = (cx as f64 - x) * dx as f64 + (cz as f64 - z) * dz as f64;
                    if back > -0.6 {
                        r += (back + 0.6) * 7.;
                    }
                }
                if r < roof {
                    roof = r;
                }
                if e < out {
                    (out, lout) = (e, lv);
                }
            }
            if e < e0 {
                e0 = e;
                o.near = lv;
                o.ww = if s.lake { 99. } else { s.w as f64 };
            }
        }
        o.edge = e0.max(0.);
        let inside = le_inside;
        if let Some(s) = water {
            let sp = if s.lake { 0. } else { (0.45 + (s.slope * 16.) as f64 + s.w as f64 * 0.05).min(3.4) };
            o.h = bed.max(4.);
            o.wl = inside;
            o.fx = s.dx as f64 * sp;
            o.fz = s.dz as f64 * sp;
            o.foam = if s.lake { 0. } else { ss(0.035, 0.15, s.slope as f64) * 0.75 };
            o.river = 1.;
            for s in t.iter().filter(|s| s.up > 0.) {
                let d = hypot(x - s.x0 as f64, z - s.z0 as f64);
                let r = s.w as f64 + 5.5;
                if d < r && (s.l0 as f64 - inside).abs() < 1.2 {
                    o.foam = o.foam.max(1. - d / r);
                    o.h = o.h.min(inside - s.depth as f64 * 0.5 - 1.3 * (1. - d / r));
                }
            }
            for s in t.iter().filter(|s| s.up > 0. && (s.l0 as f64 - inside).abs() < 0.7) {
                let (qx, qz, dx, dz) = (x - s.x0 as f64, z - s.z0 as f64, s.dx as f64, s.dz as f64);
                let (along, across) = (qx * dx + qz * dz, qz * dx - qx * dz);
                if along < 0. || along > 1.5 || across.abs() > s.w as f64 * 0.97 {
                    continue;
                }
                o.fall = s.up as f64;
                o.foam = 1.;
                o.fx = dx * 2.6;
                o.fz = dz * 2.6;
            }
        } else if e0 < 50. {
            let k = 2.2;
            let a = (k - (h - roof).abs()).max(0.) / k;
            h = h.min(roof) - a * a * k * 0.25;
            let rim = if out < 3. { lout + 0.30 + out.min(1.) * 0.3 } else { lout + 0.6 - (out - 3.) * 0.55 };
            o.h = h.max(rim);
            if e0 < 1.2 {
                o.river = o.river.max(0.5);
            }
        }
    }

    /// The waterfalls that touch a chunk, FALL numbers each: see Chunk.falls.
    pub fn falls(&self, m: &mut Walker, x0: i32, z0: i32) -> Vec<[f32; FALL]> {
        let t = self.near(m, x0 as f64 + 16., z0 as f64 + 16.);
        let there = |s: &&Seg| s.up > 0. && s.x0 > (x0 - 14) as f32 && s.z0 > (z0 - 14) as f32 && s.x0 < (x0 + 46) as f32 && s.z0 < (z0 + 46) as f32;
        t.iter().filter(there).map(|s| [s.x0, s.z0, s.dx, s.dz, s.w, s.up, s.l0, 0.]).collect()
    }
}

/// A side stream that arrives high above the river it joins gets a fall of its own.
fn joins(all: &mut Vec<Seg>) {
    let mut end: Vec<(i32, Seg)> = Vec::new();
    for s in all.iter().filter(|s| !s.lake) {
        match end.iter_mut().find(|e| e.0 == s.river) {
            None => end.push((s.river, *s)),
            Some(e) if s.size > e.1.size => e.1 = *s,
            _ => {}
        }
    }
    let mut more = Vec::new();
    for s in as_in_java(end) {
        let (mut to, mut best) = (None, 12.);
        for o in all.iter().filter(|o| !o.lake && o.river != s.river) {
            let d = hypot((o.x0 - s.x1) as f64, (o.z0 - s.z1) as f64);
            if d < best {
                (best, to) = (d, Some(o));
            }
        }
        let Some(to) = to else { continue };
        if ((s.l1 - to.l0) as f64) < 0.85 || s.l1 - to.l0 > 90. {
            continue;
        }
        let l = best.max(3.);
        let mut g = Seg {
            x0: s.x1,
            z0: s.z1,
            dx: s.dx,
            dz: s.dz,
            x1: (s.x1 as f64 + s.dx as f64 * l) as f32,
            z1: (s.z1 as f64 + s.dz as f64 * l) as f32,
            w: s.w,
            up: s.l1,
            l0: to.l0,
            l1: to.l0,
            depth: s.depth + 1.,
            edge: s.edge ^ 0x77,
            size: s.size + 1.,
            river: s.river,
            slope: 0.02,
            side: to.side,
            ..Seg::default()
        };
        if g.up - g.l0 > 13. {
            g.cliff = Some([g.x0, g.z0, g.dx, g.dz]);
        }
        more.push(g);
    }
    all.extend(more);
}
