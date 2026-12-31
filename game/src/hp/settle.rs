#[allow(unused_imports)]
use crate::prelude::*;

/// Makes buildings sit flush with the ground, smooth or made of blocks. The soil next to a building is raised or lowered to meet its base and
/// eases back into the natural slope a few blocks out. Where the land falls away too far for that, foundations go down
/// until they are buried. Used by quick building, single blocks and generated villages.
pub struct Settle;
#[allow(dead_code)]
impl Settle {
    /// The soil laps this far up the base so no line of light shows through.
    pub const LAP: f64 = 0.05;
    pub const DOWN: i32 = 14;
    pub const UP: i32 = 9;
    pub fn key(x: i32, z: i32) -> i64 { (x as i64) << 32 | z as i64 & 0xffffffff }
    /// Height of the smooth ground surface of a column near height y, or NaN when there is none (water, blocks, a hole).
    pub fn surface(w: &Fun<dyn Land>, x: i32, y: i32, z: i32) -> f64 {
        let mut q: i32 = y + Settle::UP;
        if Blocks::smooth(w.get(x, q, z)) { return f64::NAN; }
        while q > y - Settle::DOWN && q > 1 {
            let v: i32 = w.get(x, q - 1, z);
            if Blocks::smooth(v) {
                if w.blocks() { return q as f64; }
                let in_: f64 = max(1, w.raw(x, q - 1, z)) as f64;
                let out: f64 = min(-1, max(-127, w.raw(x, q, z))) as f64;
                return q as f64 - 0.5 + in_ / (in_ - out);
            }
            let k: i32 = Blocks::kind(v);
            if k != Blocks::K_AIR as i32 && k != Blocks::K_PLANT as i32 && k != Blocks::K_LEAF as i32 { return f64::NAN; }
            q -= 1;
        }
        f64::NAN
    }
    pub fn ease(a: f64, b: f64, x: f64) -> f64 {
        let t: f64 = max(0., min(1., (x - a) / (b - a)));
        t * t * (3. - 2. * t)
    }
    /// The height a column should have at distance d from a building whose base is at height base.
    pub fn target(h: f64, base: f64, d: f64, reach: Reach) -> f64 {
        let t: f64 = base + Settle::LAP;
        let u: f64 = max(0., d - 1.);
        let low: f64 = t - (if reach == Reach::HOUSE { 0.10 * u + 0.16 * u * u } else { 0.35 * u + 0.45 * u * u });
        let high: f64 = t + 0.12 * u + 0.20 * u * u;
        if h < low {
            let f: f64 = low - h;
            return h + f * (1. - Settle::ease(reach.fill.get(), reach.fill.get() * 1.9, f));
        }
        if reach.cut.get() > 0. && h > high {
            let f: f64 = h - high;
            return h - f * (1. - Settle::ease(reach.cut.get(), reach.cut.get() * 1.9, f));
        }
        h
    }
    pub fn distance(foot: &Set<i64>, x: i32, z: i32, r: i32) -> f64 {
        let mut best: f64 = 99.;
        for dz in -r..=r {
            for dx in -r..=r {
                let a: f64 = max(0., dx.abs() as f64 - 0.5);
                let b: f64 = max(0., dz.abs() as f64 - 0.5);
                let d: f64 = hypot(a, b);
                if d < best && foot.contains(&Settle::key(x + dx, z + dz)) { best = d; }
            }
        }
        best
    }
    /// New surface height for every column around the footprint (footprint columns are left out).
    pub fn heights(w: &Fun<dyn Land>, foot: &Set<i64>, base: i32, reach: Reach) -> Map<i64, f64> {
        let out: Map<i64, f64> = Map::new();
        for k in foot.iter() {
            let x: i32 = (k >> 32) as i32;
            let z: i32 = k as i32;
            {
                let mut dz: i32 = -reach.r.get();
                while dz <= reach.r.get() {
                    {
                        let mut dx: i32 = -reach.r.get();
                        while dx <= reach.r.get() {
                            'c1: {
                                let q: i64 = Settle::key(x + dx, z + dz);
                                if foot.contains(&q) || out.contains_key(&q) { break 'c1; }
                                let h: f64 = Settle::surface(w, x + dx, base, z + dz);
                                out.put_quiet(q, if h.is_nan() || w.blocks() && reach != Reach::HOUSE { h } else { Settle::target(h, base as f64,
                                    Settle::distance(foot, x + dx, z + dz, reach.r.get()), reach) });
                            }
                            dx += 1;
                        }
                    }
                    dz += 1;
                }
            }
        }
        out
    }
    /// Voxel changes {x, y, z, voxel, density} that bring one column to height h.
    pub fn column(w: &Fun<dyn Land>, x: i32, z: i32, base: i32, h: f64, out: &List<Arr<i32>>) {
        let old: f64 = Settle::surface(w, x, base, z);
        if h.is_nan() || old.is_nan() || (h - old).abs() < 0.02 { return; }
        let y0: i32 = min(h, old).floor() as i32 - 1;
        let y1: i32 = max(h, old).floor() as i32 + 1;
        let top: i32 = (old - 0.5).floor() as i32;
        for y in y0..=y1 {
            let k: i32 = Blocks::kind(w.get(x, y, z));
            if k != Blocks::K_SMOOTH as i32 && k != Blocks::K_AIR as i32 && k != Blocks::K_PLANT as i32 { return; }
        }
        let skin: i32 = w.get(x, top, z);
        let mut soil: i32 = w.get(x, top - 1, z);
        if !Blocks::smooth(skin) { return; }
        if !Blocks::smooth(soil) { soil = skin; }
        let crest: i32 = (h - 0.5).floor() as i32;
        for y in y0..=y1 {
            let mut d: i32 = round(max(-1., min(1., h - y as f64 - 0.5)) * 110.) as i32;
            let was: i32 = w.get(x, y, z);
            let in_: bool = y <= crest;
            if d == 0 { d = if in_ { 1 } else { -1 }; }
            let mut v: i32 = if !in_ { if Blocks::smooth(was) { Blocks::AIR } else { was } } else if y == crest { skin } else if Blocks::smooth(was)
                && y < top { was } else { soil };
            if !in_ && Blocks::kind(was) == Blocks::K_PLANT as i32 && y != crest + 1 { v = Blocks::AIR; }
            out.add(arr![x, y, z, v, d]);
        }
    }
    /// How many foundation blocks a column needs below base so that its foot is buried on every side.
    pub fn depth(w: &Fun<dyn Land>, foot: &Set<i64>, around: &Map<i64, f64>, x: i32, z: i32, base: i32, limit: i32) -> i32 {
        if Blocks::kind(w.get(x, base - 1, z)) == Blocks::K_CUBE as i32 { return 0; }
        let mut low: f64 = if Blocks::smooth(w.get(x, base - 1, z)) { base as f64 } else { Settle::surface(w, x, base, z) };
        if low.is_nan() { low = Settle::below(w, x, base, z); }
        for dz in -1..=1 {
            for dx in -1..=1 {
                let q: i64 = Settle::key(x + dx, z + dz);
                if foot.contains(&q) { continue; }
                let h: Option<f64> = around.get(&q);
                if h.is_none() { continue; }
                low = min(low, if h.unwrap_or_else(|| rt::shared::null()).is_nan() { Settle::below(w, x + dx, base, z
                    + dz) } else { h.unwrap_or_else(|| rt::shared::null()) });
            }
        }
        let mut n: i32 = 0;
        while n < limit && low < (base - n) as f64 - 0.03 { n += 1; }
        if n >= limit && low < (base - limit - 1) as f64 { 0 } else { n }
    }
    /// First solid voxel at or under base when a column has no plain ground surface (under water, beside blocks).
    pub fn below(w: &Fun<dyn Land>, x: i32, base: i32, z: i32) -> f64 {
        let mut q: i32 = base;
        while q > base - Settle::DOWN && q > 1 {
            let k: i32 = Blocks::kind(w.get(x, q - 1, z));
            if k == Blocks::K_SMOOTH as i32 || k == Blocks::K_CUBE as i32 { return q as f64; }
            q -= 1;
        }
        (base - Settle::DOWN) as f64
    }
}

/// Voxel access, so the same code works on the live world and on a chunk that is still being generated.
pub trait Land {
    /// Shows what it holds, see cycles.rs.
    fn seen_(&self, _to: &mut rt::cycles::Trace) {}
    fn get(&self, x: i32, y: i32, z: i32) -> i32;
    fn raw(&self, x: i32, y: i32, z: i32) -> i32;
    /// Does the ground end at whole blocks?
    fn blocks(&self) -> bool { return Blocks::st().CUBIC.get(); }
}

/// How far the ground may be reshaped. fill and cut are the heights up to which gaps are closed completely.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Reach(pub i16);
#[derive(Default)]
pub struct ReachData {
    pub r: Fin<i32>,
    pub fill: Fin<f64>,
    pub cut: Fin<f64>,
}
rt::kinds!(Reach, ReachData, ReachStatics, "hp.Settle.Reach", ["BLOCK", "WALL", "HOUSE"]);
/// What all of `Reach` share.
#[derive(Default)]
pub struct ReachStatics { pub all: rt::shared::Kinds<Reach, ReachData>, }
static REACH_STATICS: rt::shared::Statics<ReachStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Reach {
    pub const BLOCK: Reach = Reach(0);
    pub const WALL: Reach = Reach(1);
    pub const HOUSE: Reach = Reach(2);
    #[inline]
    pub fn st() -> &'static ReachStatics { REACH_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static ReachStatics) {
        st.all.make(3, Reach);
        Reach::BLOCK.construct(2, 0.9, 0.);
        Reach::WALL.construct(3, 1.1, 0.);
        Reach::HOUSE.construct(6, 2.2, 2.4);
    }
    pub fn construct(self, r: i32, fill: f64, cut: f64) {
        Fin::init(&self.r, r);
        Fin::init(&self.fill, fill);
        Fin::init(&self.cut, cut);
    }
}

