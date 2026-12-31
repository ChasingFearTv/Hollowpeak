#[allow(unused_imports)]
use crate::prelude::*;

/// Drainage of the land. Springs rise in the hills, and from there water always takes the lowest way down over a coarse grid of
/// land heights. Where a hollow has no way out it fills to a lake; steep stretches break into waterfalls. Because the way
/// onwards depends only on the place itself, rivers that meet flow on together, and the water level never rises downstream.
/// rivers.rs does the same and is what the game uses when it is there: change both.
#[derive(Default)]
#[repr(C)]
pub struct Rivers {
    pub gen_: Fin<Ref<Gen>>,
    pub N: Fin<Ref<Noise>>,
    pub D: Fin<Ref<Data>>,
    // ------------------------------------------------------------ height grid
    pub hc: Fin<Ref<gen_::Col>>,
    pub last_block: Var<Arr<f32>>,
    pub last_key: Var<i64>,
    // ------------------------------------------------------------ water near a place
    pub tile_key: Var<i64>,
    pub tile: Var<Arr<Ref<Seg>>>,
}
impl rt::Obj for Rivers {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 359, name: "hp.Rivers", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.gen_, to);
        rt::cycles::see(&self.N, to);
        rt::cycles::see(&self.D, to);
        rt::cycles::see(&self.hc, to);
        rt::cycles::see(&self.last_block, to);
        rt::cycles::see(&self.tile, to);
    }
}
#[allow(dead_code)]
impl Rivers {
    /// Distance between points of the height grid.
    pub const STEP: f64 = 24.;
    /// One possible spring per square of this size.
    pub const SPRINGS: i32 = 440;
    /// A river ends at the latest this far from its spring.
    pub const REACH: i32 = 3400;
    /// Land is looked up in squares of this size; each lists the water near it.
    pub const TILE: i32 = 128;
    pub const MARGIN: i32 = 56;
    pub const BLOCK: i32 = 64;
    /// Surface of the sea, a little below the top of its uppermost voxel.
    pub const SEALEVEL: f64 = Blocks::SEA as f64 - 0.12;
    pub fn new(gen_: &Ref<Gen>, d: &Ref<Data>) -> Ref<Rivers> {
        let it = Ref::<Rivers>::alloc(); it.construct(gen_, d); it
    }
    pub fn construct(&self, gen_: &Ref<Gen>, d: &Ref<Data>) {
        Fin::init(&self.hc, gen_::Col::new());
        self.last_key.set(i64::MIN);
        self.tile_key.set(i64::MIN);
        Fin::init(&self.gen_, gen_.clone());
        Fin::init(&self.N, gen_.N.clone());
        Fin::init(&self.D, d.clone());
    }
    pub fn px(&self, i: i32, j: i32) -> f64 { (i as f64 + (self.N.hash(i, j, 801) - 0.5) * 0.7) * Rivers::STEP }
    pub fn pz(&self, i: i32, j: i32) -> f64 { (j as f64 + (self.N.hash(i, j, 802) - 0.5) * 0.7) * Rivers::STEP }
    pub fn height(&self, i: i32, j: i32) -> f64 {
        let bi: i32 = floor_div(i, Rivers::BLOCK);
        let bj: i32 = floor_div(j, Rivers::BLOCK);
        let k: i64 = Chunk::key(bi, bj);
        let mut b: Arr<f32> = self.last_block.get();
        if k != self.last_key.get() || b.is_null() {
            b = self.D.heights.get(&k);
            if b.is_null() {
                b = Arr::<f32>::new(Rivers::BLOCK * Rivers::BLOCK);
                for q in 0..b.len() {
                    let x: i32 = bi * Rivers::BLOCK + q % Rivers::BLOCK;
                    let z: i32 = bj * Rivers::BLOCK + q / Rivers::BLOCK;
                    self.gen_.land_in_java(self.px(x, z), self.pz(x, z), &self.hc);
                    b.set(q, self.hc.h.get() as f32);
                }
                self.D.heights.put_quiet(k, b.clone());
            }
            self.last_block.set(b.clone());
            self.last_key.set(k);
        }
        b[i - bi * Rivers::BLOCK + (j - bj * Rivers::BLOCK) * Rivers::BLOCK] as f64
    }
    // ------------------------------------------------------------ the way down
    /// Floods outwards from a grid point, lowest ground first, until lower ground is found.
    pub fn next(&self, i: i32, j: i32) -> Ref<Edge> {
        let from: i64 = Chunk::key(i, j);
        let known: Ref<Edge> = self.D.edges.get(&from);
        if !known.is_null() { return known; }
        let h0: f64 = self.height(i, j);
        let parent: Map<i64, i64> = Map::new();
        let open: Ref<Heap<Arr<f64>>> = Ref::new(Heap::by(|a: &Arr<f64>, b: &Arr<f64>| if a[0] != b[0] { compare(a[0],
            b[0]) } else if a[1] != b[1] { compare(a[1], b[1]) } else { compare(a[2], b[2]) }));
        open.add(arr![h0, i as f64, j as f64]);
        parent.put_quiet(from, from);
        let e: Ref<Edge> = Edge::new();
        let mut goal: i64 = from;
        let mut popped: i32 = 0;
        while !open.is_empty() && popped < 420 {
            let c: Arr<f64> = open.poll();
            let x: i32 = c[1] as i32;
            let z: i32 = c[2] as i32;
            if c[0] < h0 - 0.04 {
                goal = Chunk::key(x, z);
                break;
            }
            if c[0] > h0 + 11. { break; }
            popped += 1;
            for dz in -1..=1 {
                for dx in -1..=1 {
                    if dx == 0 && dz == 0 { continue; }
                    let k: i64 = Chunk::key(x + dx, z + dz);
                    if parent.contains_key(&k) { continue; }
                    parent.put_quiet(k, Chunk::key(x, z));
                    open.add(arr![self.height(x + dx, z + dz), (x + dx) as f64, (z + dz) as f64]);
                }
            }
        }
        e.flooded.set(popped - 1);
        e.to.set(goal);
        e.end.set(goal == from);
        if !e.end.get() {
            let way: List<i64> = List::new();
            {
                let mut k: i64 = goal;
                while k != from {
                    way.add(k);
                    k = parent.get(&k).unwrap_or_else(|| rt::shared::null());
                }
            }
            e.cells.set(Arr::<i32>::new(way.size() * 2));
            {
                let mut q: i32 = 0;
                while q < way.size() {
                    let k: i64 = way.get(way.size() - 1 - q);
                    e.cells.peek().set(q * 2, (k >> 32) as i32);
                    e.cells.peek().set(q * 2 + 1, k as i32);
                    q += 1;
                }
            }
        }
        self.D.edges.put_quiet(from, e.clone());
        e
    }
    // ------------------------------------------------------------ one river from spring to mouth
    /// The river that rises in a spring square; empty when that square has no spring.
    pub fn river(&self, gx: i32, gz: i32) -> List<Ref<Seg>> {
        let key: i64 = Chunk::key(gx, gz);
        let known: List<Ref<Seg>> = self.D.rivers.get(&key);
        if !known.is_null() { known.clone() } else {
            self.D.rivers.compute_if_absent(key, |&k: &i64| {
                let k = Some(k);
                self.trace(gx, gz)
            })
        }
    }
    pub fn trace(&self, gx: i32, gz: i32) -> List<Ref<Seg>> {
        let out: List<Ref<Seg>> = List::new();
        let id: i32 = gx * 7919 ^ gz * 104729;
        let mut tx: f64 = 0.;
        let mut tz: f64 = 0.;
        let mut th: f64 = 0.;
        for q in 0..14 {
            let x: f64 = (gx as f64 + self.N.hash(gx * 16 + q, gz, 815)) * Rivers::SPRINGS as f64;
            let z: f64 = (gz as f64 + self.N.hash(gx, gz * 16 + q, 816)) * Rivers::SPRINGS as f64;
            self.gen_.land_in_java(x, z, &self.hc);
            if self.hc.mm.get() > 0.3 && self.hc.h.get() > (Blocks::SEA + 60) as f64 && self.hc.h.get() < (Blocks::SEA + 260) as f64 && self.hc.h.get() > th {
                th = self.hc.h.get();
                tx = x;
                tz = z;
            }
        }
        // melt water high in the mountains
        for t in (if th > 0. { -1 } else { 0 })..3 {
            let x: f64 = if t < 0 { tx } else { (gx as f64 + self.N.hash(gx, gz, 810 + t)) * Rivers::SPRINGS as f64 };
            let z: f64 = if t < 0 { tz } else { (gz as f64 + self.N.hash(gx, gz, 820 + t)) * Rivers::SPRINGS as f64 };
            let i: i32 = round(x / Rivers::STEP) as i32;
            let j: i32 = round(z / Rivers::STEP) as i32;
            self.gen_.land_in_java(self.px(i, j), self.pz(i, j), &self.hc);
            if self.hc.h.get() < (Blocks::SEA + 9) as f64 || self.hc.land.get() < 0.98 || self.hc.h.get() > (Blocks::SEA + 280) as f64 { continue; }
            let wet: f64 = self.gen_.S.style.get().wet.get() * (if self.hc.wd.get() > 0.4 { 0.10 } else if self.hc.bio.get() == 7 { 0.30 } else if self.hc.bio.get() == 5 { 0.34 } else { 0.74 });
            if t >= 0 && self.N.hash(gx, gz, 830 + t) > wet { break; }
            // resting points and the ways between them
            let mut pts: List<Arr<f64>> = List::new();
            let lakes: List<Arr<f64>> = List::new();
            let ids: List<i64> = List::new();
            let level: List<f64> = List::new();
            let mut ci: i32 = i;
            let mut cj: i32 = j;
            let sx: f64 = self.px(i, j);
            let sz: f64 = self.pz(i, j);
            let mut run: f64 = 0.;
            pts.add(arr![sx, sz, 0.]);
            let mut done: bool = false;
            while !done {
                let h: f64 = self.height(ci, cj);
                let lv: f64 = h - 1.15;
                let n: i32 = ids.size();
                ids.add(Chunk::key(ci, cj));
                if h < Blocks::SEA as f64 + 1.3 {
                    level.add(Rivers::SEALEVEL);
                    break;
                }
                level.add(max(Rivers::SEALEVEL, lv));
                let e: Ref<Edge> = self.next(ci, cj);
                if e.flooded.get() > 14 || e.end.get() {
                    lakes.add(arr![self.px(ci, cj), self.pz(ci, cj), min(68., 9. + ((e.flooded.get() + 1) as f64).sqrt() * Rivers::STEP * 0.36),
                        max(Rivers::SEALEVEL, lv), n as f64]);
                }
                if e.end.get() { break; }
                let p: Arr<f64> = pts.get(pts.size() - 1);
                let mut len: f64 = 0.;
                let mut x0: f64 = p[0];
                let mut z0: f64 = p[1];
                let m: i32 = e.cells.peek().len() / 2;
                for q in 0..m {
                    let a: f64 = self.px(e.cells.peek()[q * 2], e.cells.peek()[q * 2 + 1]);
                    let b: f64 = self.pz(e.cells.peek()[q * 2], e.cells.peek()[q * 2 + 1]);
                    len += hypot(a - x0, b - z0);
                    x0 = a;
                    z0 = b;
                }
                let mut s: f64 = 0.;
                x0 = p[0];
                z0 = p[1];
                for q in 0..m {
                    let a: i32 = e.cells.peek()[q * 2];
                    let b: i32 = e.cells.peek()[q * 2 + 1];
                    let x1: f64 = self.px(a, b);
                    let z1: f64 = self.pz(a, b);
                    let l: f64 = hypot(x1 - x0, z1 - z0);
                    let bend: f64 = (self.N.hash(a, b, 805) - 0.5) * 0.42;
                    pts.add(arr![(x0 + x1) / 2. - (z1 - z0) * bend, (z0 + z1) / 2. + (x1 - x0) * bend, n as f64 + (s + l * 0.5) / len]);
                    s += l;
                    pts.add(arr![x1, z1, n as f64 + s / len]);
                    x0 = x1;
                    z0 = z1;
                }
                run += len;
                ci = (e.to.get() >> 32) as i32;
                cj = e.to.get() as i32;
                if hypot(self.px(ci, cj) - sx, self.pz(ci, cj) - sz) > (Rivers::REACH - 200) as f64 {
                    let l2: f64 = max(Rivers::SEALEVEL, self.height(ci, cj) - 1.15);
                    lakes.add(arr![self.px(ci, cj), self.pz(ci, cj), 34., l2, (n + 1) as f64]);
                    ids.add(e.to.get());
                    level.add(l2);
                    done = true;
                }
            }
            if pts.size() < 5 || run < 110. { continue; }
            for q in 0..2 {
                let f: List<Arr<f64>> = List::new();
                f.add(pts.get(0));
                {
                    let mut k: i32 = 0;
                    while k + 1 < pts.size() {
                        let a: Arr<f64> = pts.get(k);
                        let b: Arr<f64> = pts.get(k + 1);
                        f.add(arr![a[0] * 0.75 + b[0] * 0.25, a[1] * 0.75 + b[1] * 0.25, a[2] * 0.75 + b[2] * 0.25]);
                        f.add(arr![a[0] * 0.25 + b[0] * 0.75, a[1] * 0.25 + b[1] * 0.75, a[2] * 0.25 + b[2] * 0.75]);
                        k += 1;
                    }
                }
                f.add(pts.get(pts.size() - 1));
                pts = f.clone();
            }
            // lengths of the stretches decide where the water glides and where it falls
            let len: Arr<f64> = Arr::<f64>::new(level.size());
            {
                let mut k: i32 = 0;
                while k + 1 < pts.size() {
                    let a: Arr<f64> = pts.get(k);
                    let b: Arr<f64> = pts.get(k + 1);
                    len.add(min(len.len() - 1, ((a[2] + b[2]) / 2.) as i32), hypot(b[0] - a[0], b[1] - a[1]));
                    k += 1;
                }
            }
            // where the land drops a lot over a short way, the river has cut back into the slope: one tall fall into a gorge
            let nodes: i32 = level.size();
            let great: Arr<f64> = Arr::<f64>::new(nodes);
            let wide: Arr<f64> = Arr::<f64>::new(nodes);
            let along: Arr<f64> = Arr::<f64>::new(nodes);
            for k in 1..nodes { along.set(k, along[k - 1] + len[k - 1]); }
            {
                let mut k: i32 = 1;
                while k + 1 < nodes {
                    'c1: {
                        let c: i64 = ids.get(k);
                        let ch: i32 = (c ^ (c as u64 >> 32) as i64) as i32 * 17 + c as i32;
                        if self.N.hash(ch, 3, 814) > 0.8 { break 'c1; }
                        let reach_out: f64 = 90. + 150. * self.N.hash(ch, 4, 814) + (if level.get(k) > (Blocks::SEA + 55) as f64 { 110 } else { 0 }) as f64;
                        let mut e: i32 = k;
                        while e + 1 < nodes && along[e + 1] - along[k] <= reach_out { e += 1; }
                        if e == k { break 'c1; }
                        let mut D: f64 = level.get(k) - level.get(e);
                        if D > 118. {
                            while e > k + 1 && level.get(k) - level.get(e) > 118. { e -= 1; }
                            D = level.get(k) - level.get(e);
                        }
                        if D < 16. || (level.get(k) - level.get(k + 1)) / max(1., len[k]) < 0.10 { break 'c1; }
                        let lo: f64 = level.get(e);
                        great.set(k, D);
                        let w: f64 = min(Noise::clamp(D * 0.15 * (0.55 + 0.8 * self.N.hash(ch, 5, 814)), 1.6, 8.5), 345. / D);
                        for q in k + 1..e { level.set(q, lo); }
                        for q in 0..nodes {
                            wide.set(q, max(wide[q], if q <= k { w * Noise::ss(-170., -25., along[q] - along[k]) } else { w * 0.92 }));
                        }
                        k = e - 1;
                    }
                    k += 1;
                }
            }
            let mut gone: f64 = 0.;
            let mut cliff: Ref<Seg> = Ref::NULL;
            let mut cliff_at: f64 = 0.;
            {
                let mut k: i32 = 0;
                while k + 1 < pts.size() {
                    'c2: {
                        let a: Arr<f64> = pts.get(k);
                        let b: Arr<f64> = pts.get(k + 1);
                        let st: i32 = min(ids.size() - 1, ((a[2] + b[2]) / 2.) as i32);
                        let la: f64 = level.get(st);
                        let lb: f64 = level.get(min(level.size() - 1, st + 1));
                        let drop: f64 = la - lb;
                        let L: f64 = max(1., len[st]);
                        let ek: i64 = ids.get(st);
                        let eh: i32 = (ek ^ (ek as u64 >> 32) as i64) as i32 * 31 + ek as i32;
                        let most: f64 = 4.5 + 13. * hpcore::exact::pow(self.N.hash(eh, 0, 811), 1.6);
                        let falls: i32 = if great[st] > 0. { 1 } else if drop > 2. && drop / L > 0.16 { (drop / most).ceil() as i32 } else { 0 };
                        let u0: f64 = a[2] - st as f64;
                        let u1: f64 = b[2] - st as f64;
                        let l: f64 = hypot(b[0] - a[0], b[1] - a[1]);
                        if l < 1e-6 { break 'c2; }
                        let w: f64 = max(wide[st] + (wide[min(nodes - 1, st + 1)] - wide[st]) * Noise::clamp((u0 + u1) / 2., 0., 1.), 1. + 6.8 * Noise::ss(0.,
                            1700., gone) + 0.5 * (self.N.hash(eh, 1, 812) - 0.5)) * (if falls > 0 { 0.82 } else { 1. });
                        let cuts: List<f64> = List::new();
                        cuts.add(u0);
                        for q in 0..falls {
                            let c: f64 = if great[st] > 0. { Noise::clamp(5. / L, 0.12, 0.5) } else { (q as f64 + 0.10) / falls as f64 };
                            if c > u0 && c <= u1 { cuts.add(c); }
                        }
                        cuts.add(u1);
                        {
                            let mut q: i32 = 0;
                            while q + 1 < cuts.size() {
                                let c0: f64 = cuts.get(q);
                                let c1: f64 = cuts.get(q + 1);
                                let f0: f64 = (c0 - u0) / (u1 - u0);
                                let f1: f64 = (c1 - u0) / (u1 - u0);
                                let g: Ref<Seg> = Seg::new();
                                g.x0.set((a[0] + (b[0] - a[0]) * f0) as f32);
                                g.z0.set((a[1] + (b[1] - a[1]) * f0) as f32);
                                g.x1.set((a[0] + (b[0] - a[0]) * f1) as f32);
                                g.z1.set((a[1] + (b[1] - a[1]) * f1) as f32);
                                g.w.set(w as f32);
                                g.dx.set(((b[0] - a[0]) / l) as f32);
                                g.dz.set(((b[1] - a[1]) / l) as f32);
                                g.edge.set(ek);
                                g.size.set(gone as f32);
                                g.river.set(id);
                                if falls > 0 {
                                    let mid: f64 = (c0 + c1) / 2.;
                                    let step: i32 = if great[st] > 0. { if mid > Noise::clamp(5. / L, 0.12, 0.5) { 1 } else { 0 } } else { (mid * falls as f64
                                        + 0.90).floor() as i32 };
                                    g.l0.set(g.l1.put((la - drop * step as f64 / falls as f64) as f32));
                                    if q > 0 { g.up.set((la - drop * (step - 1) as f64 / falls as f64) as f32); }
                                    g.slope.set(0.02);
                                } else {
                                    g.l0.set((la - drop * Noise::clamp(c0, 0., 1.)) as f32);
                                    g.l1.set((la - drop * Noise::clamp(c1, 0., 1.)) as f32);
                                    g.slope.set((drop / L) as f32);
                                }
                                g.depth.set((0.55 + 0.36 * w) as f32);
                                if g.up.get() > 0. && g.up.get() - g.l0.get() > 13. {
                                    cliff = g.clone();
                                    cliff_at = gone;
                                }
                                if !cliff.is_null() {
                                    if gone - cliff_at < 260. && cliff.up.get() - g.l0.get() > 2. {
                                        g.cliff.set(cliff.clone());
                                        g.side.set((0.52 + 0.75 * Noise::ss(12., 45., (cliff.up.get() - g.l0.get()) as f64) * (1. - Noise::ss(120., 260.,
                                            gone - cliff_at))) as f32);
                                        g.depth.add(if g == cliff { 1.5 } else { 0. });
                                    } else { cliff = Ref::NULL; }
                                }
                                out.add(g.clone());
                                q += 1;
                            }
                        }
                        gone += l;
                    }
                    k += 1;
                }
            }
            for k in lakes.look() {
                for g in out.look() {
                    let d: f64 = min(hypot(g.x0.get() as f64 - k[0], g.z0.get() as f64 - k[1]), hypot(g.x1.get() as f64 - k[0], g.z1.get() as f64 - k[1]));
                    if d < k[2] * 0.96 && g.l1.get() as f64 > k[3] && (g.l1.get() as f64) < k[3] + 4. {
                        g.l0.set(min(g.l0.get(), k[3] as f32));
                        g.l1.set(k[3] as f32);
                        g.up.set(0.);
                        g.slope.set(0.004);
                    }
                }
                let g: Ref<Seg> = Seg::new();
                g.lake.set(true);
                g.x0.set(g.x1.put(k[0] as f32));
                g.z0.set(g.z1.put(k[1] as f32));
                g.w.set(k[2] as f32);
                g.l0.set(g.l1.put(k[3] as f32));
                g.depth.set((2.2 + k[2] * 0.07) as f32);
                g.edge.set(ids.get(k[4] as i32) ^ 0x5555555555);
                g.size.set(1e6);
                g.river.set(id);
                out.add(g.clone());
            }
            let mut now: f32 = 1e9;
            for g in out.look() {
                if g.lake.get() { continue; }
                let t0: f32 = min(now, if g.up.get() > 0. { g.up.get() } else { g.l0.get() });
                if g.up.get() > 0. {
                    g.up.set(t0);
                    g.l0.set(min(g.l0.get(), t0));
                    if g.up.get() - g.l0.get() < 0.9 { g.up.set(0.); }
                } else { g.l0.set(t0); }
                g.l1.set(min(g.l1.get(), g.l0.get()));
                now = g.l1.get();
            }
            // the level only ever goes down
            for k in out.look() {
                if k.lake.get() {
                    let mut lo: f32 = k.l0.get();
                    let mut d0: f32 = 1e9;
                    for g in out.look() {
                        if !g.lake.get() {
                            let d: f32 = hypot((g.x1.get() - k.x0.get()) as f64, (g.z1.get() - k.z0.get()) as f64) as f32;
                            if d < d0 {
                                d0 = d;
                                lo = g.l1.get();
                            }
                        }
                    }
                    if d0 < k.w.get() { k.l0.set(k.l1.put(min(k.l0.get(), lo))); }
                }
            }
            let s: Ref<Seg> = Seg::new();
            s.lake.set(true);
            s.x0.set(s.x1.put(if pts.is_empty() { 0. } else { pts.at(0)[0] as f32 }));
            s.z0.set(s.z1.put(pts.at(0)[1] as f32));
            s.w.set(2.6);
            s.l0.set(s.l1.put((level.get(0) as f32)));
            s.depth.set(1.1);
            s.edge.set(ids.get(0) ^ 0x3333333333);
            s.size.set(1e5);
            s.river.set(id);
            out.add(s.clone());
            break;
        }
        out
    }
    /// All rivers that rise near a place. For tests and the map.
    pub fn rivers_near(&self, x: f64, z: f64, r: f64) -> List<List<Ref<Seg>>> {
        let o: List<List<Ref<Seg>>> = List::new();
        {
            let mut j: i32 = ((z - r) / Rivers::SPRINGS as f64).floor() as i32;
            while j as f64 <= ((z + r) / Rivers::SPRINGS as f64).floor() {
                {
                    let mut i: i32 = ((x - r) / Rivers::SPRINGS as f64).floor() as i32;
                    while i as f64 <= ((x + r) / Rivers::SPRINGS as f64).floor() {
                        let s: List<Ref<Seg>> = self.river(i, j);
                        if !s.is_empty() { o.add(s.clone()); }
                        i += 1;
                    }
                }
                j += 1;
            }
        }
        o
    }
    pub fn near(&self, x: f64, z: f64) -> Arr<Ref<Seg>> {
        let tx: i32 = (x / Rivers::TILE as f64).floor() as i32;
        let tz: i32 = (z / Rivers::TILE as f64).floor() as i32;
        let k: i64 = Chunk::key(tx, tz);
        if k == self.tile_key.get() { return self.tile.get(); }
        let mut t: Arr<Ref<Seg>> = self.D.tiles.get(&k);
        if t.is_null() {
            let x0: f64 = (tx * Rivers::TILE - Rivers::MARGIN) as f64;
            let z0: f64 = (tz * Rivers::TILE - Rivers::MARGIN) as f64;
            let x1: f64 = x0 + Rivers::TILE as f64 + (2 * Rivers::MARGIN) as f64;
            let z1: f64 = z0 + Rivers::TILE as f64 + (2 * Rivers::MARGIN) as f64;
            let mx: f64 = (x0 + x1) / 2.;
            let mz: f64 = (z0 + z1) / 2.;
            let all: List<Ref<Seg>> = List::new();
            let best: Map<i64, Ref<Seg>> = Map::new();
            {
                let mut j: i32 = ((z0 - Rivers::REACH as f64) / Rivers::SPRINGS as f64).floor() as i32;
                while j as f64 <= ((z1 + Rivers::REACH as f64) / Rivers::SPRINGS as f64).floor() {
                    {
                        let mut i: i32 = ((x0 - Rivers::REACH as f64) / Rivers::SPRINGS as f64).floor() as i32;
                        while i as f64 <= ((x1 + Rivers::REACH as f64) / Rivers::SPRINGS as f64).floor() {
                            for s in self.river(i, j).iter() {
                                let r: f64 = s.w.get() as f64;
                                if max(s.x0.get(), s.x1.get()) as f64 + r < x0 || min(s.x0.get(), s.x1.get()) as f64 - r > x1 || max(s.z0.get(),
                                    s.z1.get()) as f64 + r < z0 || min(s.z0.get(), s.z1.get()) as f64 - r > z1 { continue; }
                                all.add(s.clone());
                            }
                            i += 1;
                        }
                    }
                    j += 1;
                }
            }
            for s in all.look() {
                let b: Ref<Seg> = best.get(&s.edge.get());
                if b.is_null() || s.size.get() > b.size.get() || s.size.get() == b.size.get() && s.river.get() > b.river.get() { best.put_quiet(s.edge.get(),
                    s.clone()); }
            }
            // where rivers share a bed, the biggest one shapes it
            let owner: Map<i64, i32> = Map::new();
            for e in best.entries().iter() { owner.put_quiet(e.get_key(), e.get_value().river.get()); }
            all.remove_if(|s: &Ref<Seg>| owner.get(&s.edge.get()).unwrap_or_else(|| rt::shared::null()) != s.river.get());
            all.sort(|a: &Ref<Seg>, b: &Ref<Seg>| if a.edge.get() != b.edge.get() { compare_l(a.edge.get(),
                b.edge.get()) } else if a.size.get() != b.size.get() { compare_f(a.size.get(), b.size.get()) } else { compare_f(a.x0.get(), b.x0.get()) });
            Rivers::joins(&all);
            t = all.to_arr();
            if self.D.tiles.size() > 40000 { self.D.tiles.clear(); }
            self.D.tiles.put_quiet(k, t.clone());
        }
        self.tile_key.set(k);
        self.tile.set(t.clone());
        t
    }
    /// A side stream that arrives high above the river it joins gets a fall of its own.
    pub fn joins(all: &List<Ref<Seg>>) {
        let more: List<Ref<Seg>> = List::new();
        let end: Map<i32, Ref<Seg>> = Map::new();
        for s in all.look() {
            if s.lake.get() { continue; }
            let e: Ref<Seg> = end.get(&s.river.get());
            if e.is_null() || s.size.get() > e.size.get() { end.put_quiet(s.river.get(), s.clone()); }
        }
        for s in end.values().iter() {
            let mut to: Ref<Seg> = Ref::NULL;
            let mut best: f64 = 12.;
            for o in all.look() {
                if o.lake.get() || o.river.get() == s.river.get() { continue; }
                let d: f64 = hypot((o.x0.get() - s.x1.get()) as f64, (o.z0.get() - s.z1.get()) as f64);
                if d < best {
                    best = d;
                    to = o.clone();
                }
            }
            if to.is_null() || ((s.l1.get() - to.l0.get()) as f64) < 0.85 || s.l1.get() - to.l0.get() > 90. { continue; }
            let g: Ref<Seg> = Seg::new();
            g.x0.set(s.x1.get());
            g.z0.set(s.z1.get());
            g.dx.set(s.dx.get());
            g.dz.set(s.dz.get());
            let l: f64 = max(3., best);
            g.x1.set((g.x0.get() as f64 + s.dx.get() as f64 * l) as f32);
            g.z1.set((g.z0.get() as f64 + s.dz.get() as f64 * l) as f32);
            g.w.set(s.w.get());
            g.up.set(s.l1.get());
            g.l0.set(g.l1.put(to.l0.get()));
            g.depth.set(s.depth.get() + 1.);
            g.edge.set(s.edge.get() ^ 0x77 as i64);
            g.size.set(s.size.get() + 1.);
            g.river.set(s.river.get());
            g.slope.set(0.02);
            g.side.set(to.side.get());
            if g.up.get() - g.l0.get() > 13. { g.cliff.set(g.clone()); }
            more.add(g.clone());
        }
        all.add_all(&more);
    }
    pub fn falls_near(&self, X0: i32, Z0: i32) -> Arr<f32> {
        if Core::st().on.get() {
            let f: Arr<f32> = Gen::st().ROOM.get().falls(&self.gen_.S, X0, Z0);
            if !f.is_null() { return f; }
        }
        let o: List<Ref<Seg>> = List::new();
        for s in self.near(X0 as f64 + Blocks::CS as f64 / 2., Z0 as f64 + Blocks::CS as f64 / 2.).iter() {
            if s.up.get() > 0. && s.x0.get() > (X0 - 14) as f32 && s.z0.get() > (Z0 - 14) as f32 && s.x0.get() < (X0 + Blocks::CS + 14) as f32
                && s.z0.get() < (Z0 + Blocks::CS + 14) as f32 { o.add(s.clone()); }
        }
        let f: Arr<f32> = Arr::<f32>::new(o.size() * Chunk::FALL);
        let mut k: i32 = 0;
        for s in o.look() {
            f.set(rt::num::inc(&mut k), s.x0.get());
            f.set(rt::num::inc(&mut k), s.z0.get());
            f.set(rt::num::inc(&mut k), s.dx.get());
            f.set(rt::num::inc(&mut k), s.dz.get());
            f.set(rt::num::inc(&mut k), s.w.get());
            f.set(rt::num::inc(&mut k), s.up.get());
            f.set(rt::num::inc(&mut k), s.l0.get());
            k += 1;
        }
        f
    }
    /// Shapes a column of land around nearby water: bed, banks and valley sides, and fills in the water level and current.
    pub fn shape(&self, x: f64, z: f64, o: &Ref<gen_::Col>) {
        Gen::dry(o);
        let t: Arr<Ref<Seg>> = self.near(x, z);
        if t.len() == 0 { return; }
        let mut h: f64 = o.h.get();
        let mut e0: f64 = 99.;
        let mut le: f64 = 0.;
        let mut inside: f64 = 1e9;
        let mut bed: f64 = 0.;
        let mut roof: f64 = 1e9;
        let mut out: f64 = 99.;
        let mut lout: f64 = 0.;
        let mut in_: Ref<Seg> = Ref::NULL;
        let mut in_along: f64 = 0.;
        let mut in_d: f64 = 0.;
        let gorge: f64 = Noise::ss(0.08, 0.45, o.mm.get());
        for s in t.slice() {
            let dx: f64 = (s.x1.get() - s.x0.get()) as f64;
            let dz: f64 = (s.z1.get() - s.z0.get()) as f64;
            let L2: f64 = dx * dx + dz * dz;
            let u: f64 = if L2 < 1e-9 { 0. } else { Noise::clamp(((x - s.x0.get() as f64) * dx + (z - s.z0.get() as f64) * dz) / L2, 0., 1.) };
            let qx: f64 = x - s.x0.get() as f64 - dx * u;
            let qz: f64 = z - s.z0.get() as f64 - dz * u;
            let d: f64 = (qx * qx + qz * qz).sqrt();
            let mut w: f64 = s.w.get() as f64;
            if d > w + Rivers::MARGIN as f64 { continue; }
            if s.lake.get() {
                let a: f64 = qz.atan2(qx);
                w *= 1. + 0.20 * hpcore::exact::sin(a * 2. + s.x0.get() as f64) + 0.12 * hpcore::exact::sin(a * 3. + s.z0.get() as f64 * 0.7)
                    + 0.10 * self.N.n2(x * 0.05, z * 0.05);
            } else { w *= 1. + 0.22 * self.N.n2(x * 0.06 + 31., z * 0.06); }
            let e: f64 = d - w;
            let lv: f64 = s.l0.get() as f64 + (s.l1.get() - s.l0.get()) as f64 * u;
            if e < 0. {
                let q: f64 = d / w;
                let b: f64 = lv - s.depth.get() as f64 * max(0., 1. - q * q).sqrt() - 0.22;
                if lv < inside - 0.01 || lv < inside + 0.01 && b < bed {
                    if lv < inside - 0.01 { bed = b; } else { bed = min(bed, b); }
                    inside = lv;
                    in_ = s.clone();
                    in_along = u * L2.sqrt();
                    in_d = q;
                }
            } else {
                let slope: f64 = if s.lake.get() { 0.30 } else { s.side.get() as f64 };
                let mut r: f64 = lv + 0.45 + e * slope + e * e * 0.022;
                if e > 9. { r += (e - 9.) * (e - 9.) * 0.085 * gorge; }
                // mountain valleys close towards their rim instead of ending in a sheer wall
                if !s.cliff.peek().is_null() {
                    let back: f64 = (s.cliff.peek().x0.get() as f64 - x) * s.cliff.peek().dx.get() as f64
                        + (s.cliff.peek().z0.get() as f64 - z) * s.cliff.peek().dz.get() as f64;
                    if back > -0.6 { r += (back + 0.6) * 7.; }
                }
                if r < roof { roof = r; }
                if e < out {
                    out = e;
                    lout = lv;
                }
            }
            if e < e0 {
                e0 = e;
                le = lv;
                o.near.set(lv);
                o.ww.set((if s.lake.get() { 99. } else { s.w.get() }) as f64);
            }
        }
        o.edge.set(max(0., e0));
        if !in_.is_null() {
            let sp: f64 = if in_.lake.get() { 0. } else { min(3.4, 0.45 + (in_.slope.get() * 16.) as f64 + in_.w.get() as f64 * 0.05) };
            o.h.set(max(4., bed));
            o.wl.set(inside);
            o.fx.set(in_.dx.get() as f64 * sp);
            o.fz.set(in_.dz.get() as f64 * sp);
            o.foam.set(if in_.lake.get() { 0. } else { Noise::ss(0.035, 0.15, in_.slope.get() as f64) * 0.75 });
            o.river.set(1.);
            for s in t.slice() {
                if s.up.get() > 0. {
                    let d: f64 = hypot(x - s.x0.get() as f64, z - s.z0.get() as f64);
                    if d < s.w.get() as f64 + 5.5 && (s.l0.get() as f64 - inside).abs() < 1.2 {
                        o.foam.set(max(o.foam.get(), 1. - d / (s.w.get() as f64 + 5.5)));
                        o.h.set(min(o.h.get(), inside - s.depth.get() as f64 * 0.5 - 1.3 * (1. - d / (s.w.get() as f64 + 5.5))));
                    }
                }
            }
            for s in t.slice() {
                if s.up.get() > 0. && (s.l0.get() as f64 - inside).abs() < 0.7 {
                    let qx: f64 = x - s.x0.get() as f64;
                    let qz: f64 = z - s.z0.get() as f64;
                    let along: f64 = qx * s.dx.get() as f64 + qz * s.dz.get() as f64;
                    let across: f64 = qz * s.dx.get() as f64 - qx * s.dz.get() as f64;
                    if along < 0. || along > 1.5 || across.abs() > s.w.get() as f64 * 0.97 { continue; }
                    o.fall.set(s.up.get() as f64);
                    o.foam.set(1.);
                    o.fx.set(s.dx.get() as f64 * 2.6);
                    o.fz.set(s.dz.get() as f64 * 2.6);
                }
            }
        } else if e0 < 50. {
            let k: f64 = 2.2;
            let a: f64 = max(0., k - (h - roof).abs()) / k;
            h = min(h, roof) - a * a * k * 0.25;
            let rim: f64 = if out < 3. { lout + 0.30 + min(out, 1.) * 0.3 } else { lout + 0.6 - (out - 3.) * 0.55 };
            o.h.set(max(h, rim));
            if e0 < 1.2 { o.river.set(max(o.river.get(), 0.5)); }
        }
    }
}

/// A straight piece of river (or a round lake when lake is set).
#[derive(Default)]
#[repr(C)]
pub struct Seg {
    pub x0: Var<f32>,
    pub z0: Var<f32>,
    pub x1: Var<f32>,
    pub z1: Var<f32>,
    pub l0: Var<f32>,
    pub l1: Var<f32>,
    pub w: Var<f32>,
    pub slope: Var<f32>,
    /// Water level above the fall this piece starts with, or 0.
    pub up: Var<f32>,
    pub depth: Var<f32>,
    pub edge: Var<i64>,
    pub size: Var<f32>,
    pub lake: Var<bool>,
    pub river: Var<i32>,
    /// Direction of the current.
    pub dx: Var<f32>,
    pub dz: Var<f32>,
    /// Set below a tall fall: the cliff it drops from.
    pub cliff: Var<Ref<Seg>>,
    /// Steepness of the valley sides.
    pub side: Var<f32>,
}
impl rt::Obj for Seg {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 360, name: "hp.Rivers$Seg", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.cliff, to); }
}
#[allow(dead_code)]
impl Seg {
    pub fn new() -> Ref<Seg> {
        let it = Ref::<Seg>::alloc(); it.construct(); it
    }
    pub fn construct(&self) { self.side.set(0.52); }
}

/// The way from one resting point of the water to the next lower one.
#[derive(Default)]
#[repr(C)]
pub struct Edge {
    pub to: Var<i64>,
    pub cells: Var<Arr<i32>>,
    pub flooded: Var<i32>,
    pub end: Var<bool>,
}
impl rt::Obj for Edge {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 361, name: "hp.Rivers$Edge", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.cells, to); }
}
#[allow(dead_code)]
impl Edge {
    pub fn new() -> Ref<Edge> {
        let it = Ref::<Edge>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

/// Shared by all generator threads.
#[derive(Default)]
#[repr(C)]
pub struct Data {
    pub heights: Fin<Map<i64, Arr<f32>>>,
    pub edges: Fin<Map<i64, Ref<Edge>>>,
    pub rivers: Fin<Map<i64, List<Ref<Seg>>>>,
    pub tiles: Fin<Map<i64, Arr<Ref<Seg>>>>,
}
impl rt::Obj for Data {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 362, name: "hp.Rivers$Data", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.heights, to);
        rt::cycles::see(&self.edges, to);
        rt::cycles::see(&self.rivers, to);
        rt::cycles::see(&self.tiles, to);
    }
}
#[allow(dead_code)]
impl Data {
    pub fn new() -> Ref<Data> {
        let it = Ref::<Data>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        Fin::init(&self.heights, Map::new());
        Fin::init(&self.edges, Map::new());
        Fin::init(&self.rivers, Map::new());
        Fin::init(&self.tiles, Map::new());
    }
}

