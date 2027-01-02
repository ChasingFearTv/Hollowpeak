#[allow(unused_imports)]
use crate::prelude::*;

/// Furniture with a model of its own from art/models. Such pieces are left out of the ground's mesh and drawn one by one instead:
/// laid onto the game's shape, turned the way the block looks, finely near the camera and simply far away.
pub struct Furniture;
/// What all of `Furniture` share.
#[derive(Default)]
pub struct FurnitureStatics {
    /// Which blocks have a model.
    pub OWN: Fin<Arr<bool>>,
    pub any: Var<bool>,
    pub LOOK: Fin<Arr<Ref<gear::Look>>>,
    /// Scale and lowest point of the game's own shape as an item.
    pub K: Fin<Arr<f64>>,
    pub LOW: Fin<Arr<f64>>,
    /// Pieces made for exactly their place in a block: drawn in the size their model has, the middle of the block's floor at its origin.
    pub TRUE: Fin<Arr<bool>>,
    /// Pieces a town has thousands of. Far away the ground's mesh shows a simple stand-in for them, which mesh.vert hides up to NEAR metres.
    pub MASS: Fin<Arr<bool>>,
    pub bracket: Var<Ref<gear::Look>>,
    pub TRADE: Fin<Arr<Ref<gear::Look>>>,
    pub TRUES: Fin<Arr<i32>>,
    pub MANY: Fin<Arr<i32>>,
    pub TURN: Fin<Arr<Arr<f64>>>,
    pub lids: Fin<Map<Ref<gear::Look>, Ref<openings::Lid>>>,
}
static FURNITURE_STATICS: rt::shared::Statics<FurnitureStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Furniture {
    pub const NEAR: f64 = 48.;
    #[inline]
    pub fn st() -> &'static FurnitureStatics { FURNITURE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static FurnitureStatics) {
        Fin::init(&st.OWN, Arr::<bool>::new(256));
        Fin::init(&st.LOOK, Arr::<Ref<gear::Look>>::new(256));
        Fin::init(&st.K, Arr::<f64>::new(256));
        Fin::init(&st.LOW, Arr::<f64>::new(256));
        Fin::init(&st.TRUE, Arr::<bool>::new(256));
        Fin::init(&st.MASS, Arr::<bool>::new(256));
        Fin::init(&st.TRADE, Arr::<Ref<gear::Look>>::new(16));
        Fin::init(&st.TRUES, arr![Blocks::DOOR, Blocks::LADDER, Blocks::TORCH, Props::CRATE, Props::EASEL, Props::VASES, Props::SIGN, Props::BANNER,
            Props::FLOWERBOX, Props::RUG, Props::CANDLES, Props::TELESCOPE, Props::DOLLS, Props::SHRUB, Props::STATUE, Props::BELL, Props::WEB,
            Props::BONEPILE, Props::CHAIN, Props::BARS, Props::SPIKES, Props::HARP, Props::MAPTABLE, Props::BOTTLES, Props::SHUTTERS, Props::WINDOWBOX,
            Props::BRACE, Props::BRACE_L, Props::BRACE_R, Props::STUD, Props::IVY, Props::CORBEL, Props::RAILING, Props::FINIAL, Props::VANE,
            Props::CHIMNEYPOT, Props::PENNANT, Props::PALISADE, Props::PALISADE_TOP, Props::REEDWALL, Props::WALL_LAMP]);
        Fin::init(&st.MANY, arr![Blocks::LADDER, Props::BRACE, Props::BRACE_L, Props::BRACE_R, Props::STUD, Props::IVY, Props::PALISADE, Props::PALISADE_TOP,
            Props::BARS, Props::CHAIN]);
        Fin::init(&st.TURN, Arr::<Arr<f64>>::new(4));
        {
            for s in 0..4 { Furniture::st().TURN.set(s, Q::axis(0., 1., 0., -Props::turns(s) as f64 * PI / 2.)); }
        }
        Fin::init(&st.lids, Map::new());
    }
    /// Whether this is one of them, model or not.
    pub fn exact(id: i32) -> bool {
        for t in Furniture::st().TRUES.iter() {
            if t == id { return true; }
        }
        false
    }
    /// The model file of a piece, where it is not called like the piece itself.
    pub fn file(id: i32) -> Str {
        if id == Props::SIGN { s!("Hanging Sign") } else if id == Props::BRACE_L { s!("BRACE_L") } else if id == Props::BRACE_R { s!("BRACE_R") } else { Items::st().DEF[id].clone().name.clone() }
    }
    /// Whether a piece takes a dye.
    pub fn dyed(id: i32) -> bool {
        id == Props::BANNER || id == Props::PENNANT || id == Props::RUG || id == Props::SHUTTERS || id == Props::WINDOWBOX || id == Props::VASES
            || id == Props::SHRUB || id == Props::FLOWERBOX
    }
    pub fn can(id: i32) -> bool {
        id > 0 && id < 256 && !Items::st().DEF[id].is_null() && (Blocks::st().KIND[id] as i32 == Blocks::K_FIX as i32 || id == Blocks::BENCH
            || id == Blocks::FURNACE || id == Blocks::CHEST || id == Blocks::BED)
    }
    /// What everything is called that may have a model.
    pub fn names() -> List<Str> {
        let s: Set<Str> = Set::sorted();
        for i in 1..256 {
            if Furniture::can(i) { s.add(Items::st().DEF[i].clone().name.clone()); }
        }
        List::copy_all(&s)
    }
    /// Finds the models; once, before the first world is built.
    pub fn prepare(g: &Ref<Gear>) {
        Furniture::st().any.set(Den::count() > 0);
        for id in Furniture::st().TRUES.iter() {
            if Furniture::can(id) && Models::has(&Furniture::file(id)) {
                let l: Ref<gear::Look> = g.kit(&Furniture::file(id));
                if l.is_null() { continue; }
                Furniture::st().LOOK.set(id, l.clone());
                Furniture::st().TRUE.set(id, Furniture::st().OWN.put(id, Furniture::st().any.put(true)));
                Blocks::open(id);
            }
        }
        for id in Furniture::st().MANY.iter() { Furniture::st().MASS.set(id, Furniture::st().TRUE[id]); }
        Furniture::st().bracket.set(if Models::has(&s!("Sign Bracket")) { g.kit(&s!("Sign Bracket")) } else { Ref::NULL });
        for id in 1..256 {
            if Den::is(id) || Furniture::st().TRUE[id] { continue; }
            Furniture::st().OWN.set(id, false);
            if !Furniture::can(id) || !Models::has(&Items::st().DEF[id].name) { continue; }
            let l: Ref<gear::Look> = g.item(id);
            if l.is_null() || l.far.peek().is_null() { continue; }
            Furniture::st().LOOK.set(id, l.clone());
            Furniture::st().K.set(id, if id == Blocks::TORCH { 1.5 } else if id == Blocks::LANTERN { 1.55 } else if id == Blocks::DOOR
                || id == Blocks::LADDER { 1.25 } else if Props::is(id) { 1. / Gear::shrink(id) } else { 1. });
            if id == Blocks::BED { Furniture::st().K.set(id, 0.98 / l.dx.get()); }
            if id == Props::LECTERN { Furniture::st().K.mul(id, 1.25); }
            Furniture::st().LOW.set(id, if Props::is(id) && Props::hangs(id) { -0.5 } else { l.cy.get() as f64 - l.dy.get() / 2. });
            Furniture::st().OWN.set(id, Furniture::st().any.put(true));
            Blocks::open(id);
        }
        for i in 1..16 { Furniture::st().TRADE.set(i, Furniture::st().LOOK[Props::st().SHOWN[i]].clone()); }
        Furniture::st().LOOK.set(Props::WEB, Gear::web());
        Furniture::st().LOOK.set(Blocks::GLASS, Gear::window());
        Furniture::st().OWN.set(Blocks::GLASS, Furniture::st().any.put(true));
        Furniture::st().K.set(Blocks::GLASS, 1.);
        Furniture::st().lids.clear();
        for i in 1..256 {
            if !Den::is(i) && Openings::storage(i) { Furniture::lid(&Furniture::st().LOOK[i], Home::is(i) && Home::st().OF[i].h > 1.15); }
        }
        for d in arr![Den::CHEST, Den::BEADS, Den::PANTRY].iter() { Furniture::lid(&Den::look(d.voxel(3)), d != Den::CHEST); }
        if Furniture::st().any.get() {
            let mut n: i32 = 0;
            for b in Furniture::st().OWN.iter() {
                if b { n += 1; }
            }
            Log::info(&cat!(n, " kinds of furniture have a model"));
        }
    }
    /// The pieces in a chunk (the middle one of nine) as x, y, z, voxel; null when there are none. Any thread.
    pub fn find(n: &Arr<Ref<Chunk>>) -> Arr<i32> {
        if !Furniture::st().any.get() { return Arr::NULL; }
        let t: Arr<i16> = n[4].t();
        let mut a: Arr<i32> = Arr::<i32>::new(64);
        let mut c: i32 = 0;
        for i in 0..t.len() {
            let v: i32 = t[i] as i32 & 0xffff;
            let id: i32 = v & 255;
            if !Furniture::st().OWN[id] || id == Blocks::GLASS && !Openings::window(v) || id == Blocks::DOOR && v >> 8 & 8 != 0 { continue; }
            let y: i32 = i & Blocks::H - 1;
            let x: i32 = i >> Blocks::HB & 31;
            let z: i32 = i >> Blocks::HB + 5;
            if c + 4 > a.len() { a = a.copy_of(c * 2); }
            a.set(c, n[4].cx.get() * 32 + x);
            a.set(c + 1, y);
            a.set(c + 2, n[4].cz.get() * 32 + z);
            a.set(c + 3, v | (if Props::is(id) || Blocks::st().KIND[id] as i32 == Blocks::K_FIX as i32 { 0 } else { Furniture::front(n, x, y, z) << 16 }));
            if id == Props::REEDWALL {
                {
                    let was = a[c + 3]; a.set(c + 3, was | ((if Furniture::reed(n, x - 1, y, z) { 1_i32 << 16 } else { 0 }) | (if Furniture::reed(n, x + 1, y,
                        z) { 1_i32 << 17 } else { 0 }) | (if Furniture::reed(n, x, y, z - 1) { 1_i32 << 18 } else { 0 }) | (if Furniture::reed(n, x, y, z
                        + 1) { 1_i32 << 19 } else { 0 })));
                };
            }
            if id == Blocks::BED {
                let s: i32 = a[c + 3] >> 16 & 3;
                if Furniture::free(n, x + (if s == 1 { 1 } else if s == 0 { -1 } else { 0 }), y, z
                    + (if s == 3 { 1 } else if s == 2 { -1 } else { 0 })) { a.or(c + 3, 1_i32 << 18); }
            }
            c += 4;
        }
        if c == 0 { Arr::NULL } else { a.copy_of(c) }
    }
    /// Whether a reed wall goes on into this block.
    pub fn reed(n: &Arr<Ref<Chunk>>, x: i32, y: i32, z: i32) -> bool {
        let c: i32 = 4 + (if x < 0 { -1 } else if x > 31 { 1 } else { 0 }) + (if z < 0 { -3 } else if z > 31 { 3 } else { 0 });
        let v: i32 = n[c].t()[y + Blocks::H * ((x & 31) + 32 * (z & 31))] as i32 & 0xffff;
        v & 255 == Props::REEDWALL || Blocks::st().KIND[v & 255] as i32 == Blocks::K_CUBE as i32
    }
    /// Which way something without a direction looks: into the open, with a wall behind it.
    pub fn front(n: &Arr<Ref<Chunk>>, x: i32, y: i32, z: i32) -> i32 {
        let mut best: i32 = 3;
        let mut most: i32 = -1;
        let d: Arr<Arr<i32>> = arr![arr![-1, 0], arr![1, 0], arr![0, -1], arr![0, 1]];
        for k in (0..=3).rev() {
            let s: i32 = (if Furniture::solid(n, x + d[k][0], y, z + d[k][1]) { 0 } else { 2 }) + (if Furniture::solid(n, x - d[k][0], y,
                z - d[k][1]) { 1 } else { 0 });
            if s > most {
                most = s;
                best = k;
            }
        }
        best
    }
    pub fn free(n: &Arr<Ref<Chunk>>, x: i32, y: i32, z: i32) -> bool {
        let c: i32 = 4 + (if x < 0 { -1 } else if x > 31 { 1 } else { 0 }) + (if z < 0 { -3 } else if z > 31 { 3 } else { 0 });
        let v: i32 = n[c].t()[y + Blocks::H * ((x & 31) + 32 * (z & 31))] as i32 & 255;
        v == Blocks::AIR || v == Props::RUG
    }
    pub fn solid(n: &Arr<Ref<Chunk>>, x: i32, y: i32, z: i32) -> bool {
        let c: i32 = 4 + (if x < 0 { -1 } else if x > 31 { 1 } else { 0 }) + (if z < 0 { -3 } else if z > 31 { 3 } else { 0 });
        Blocks::st().FOP[n[c].t()[y + Blocks::H * ((x & 31) + 32 * (z & 31))] as i32 & 0xffff]
    }
    pub fn side(g: &Ref<Game>, x: i32, y: i32, z: i32) -> i32 {
        let c: Ref<Chunk> = g.world.peek().chunk(x >> 5, z >> 5);
        if !c.is_null() && !c.fixed.get().is_null() {
            {
                let mut i: i32 = 0;
                while i < c.fixed.get().len() {
                    if c.fixed.get()[i] == x && c.fixed.get()[i + 1] == y && c.fixed.get()[i + 2] == z { return c.fixed.get()[i + 3] >> 16 & 3; }
                    i += 4;
                }
            }
        }
        3
    }
    pub fn rug(w: &Ref<World>, x: i32, y: i32, z: i32, v: i32) -> bool { w.get(x, y, z) & 0x7cff == v & 0x7cff }
    pub fn row(w: &Ref<World>, x: i32, y: i32, z: i32, v: i32, width: i32) -> bool {
        if Furniture::rug(w, x - 1, y, z, v) || Furniture::rug(w, x + width, y, z, v) { return false; }
        for k in 0..width {
            if !Furniture::rug(w, x + k, y, z, v) { return false; }
        }
        true
    }
    /// Matching runs on successive rows form a single sheet, including across chunk borders.
    pub fn carpet(g: &Ref<Game>, l: &Ref<gear::Look>, bx: i32, by: i32, bz: i32, v: i32, x: f64, y: f64, z: f64) {
        let w: Ref<World> = g.world.get();
        if Furniture::rug(&w, bx - 1, by, bz, v) { return; }
        let mut width: i32 = 1;
        let mut depth: i32 = 1;
        while Furniture::rug(&w, bx + width, by, bz, v) { width += 1; }
        if Furniture::row(&w, bx, by, bz - 1, v, width) { return; }
        while Furniture::row(&w, bx, by, bz + depth, v, width) { depth += 1; }
        let dye: i32 = v >> 10 & 15;
        let s: i32 = v >> 8 & 3;
        let wide: f64 = (if s < 2 { depth } else { width }) as f64;
        let deep: f64 = (if s < 2 { width } else { depth }) as f64;
        g.gear.carpet(l, x + (width - 1) as f64 * 0.5, y + 0.002, z + (depth - 1) as f64 * 0.5, &Furniture::st().TURN[s], wide, deep,
            if dye == 0 { 0xffffff } else { Props::st().DYE[dye] });
    }
    pub fn hinge(g: &Ref<Game>, l: &Ref<gear::Look>, bx: i32, by: i32, bz: i32, v: i32, x: f64, y: f64, z: f64, near: bool) {
        let door: bool = v & 255 == Blocks::DOOR;
        let live: i32 = g.world.peek().get(bx, by, bz);
        let meta: i32 = live >> 8 & 127;
        let s: i32 = if door { meta & 3 } else { Openings::facing(meta, v >> 16 & 3) };
        let t: f64 = g.openings.value(g, bx, by, bz, if door { meta & 4 != 0 } else { meta >= 122 });
        let closed: Arr<f64> = Furniture::st().TURN[s].clone();
        if !door {
            let q: Arr<f64> = Q::mul(&closed, &Q::axis(0., 1., 0., -t * PI * 0.48));
            let a: Arr<f64> = Q::rot(&closed, -0.475, 0., 0.);
            let b: Arr<f64> = Q::rot(&q, -0.475, 0., 0.);
            g.gear.stand(l, x + a[0] - b[0], y, z + a[2] - b[2], &q, 1., near);
            return;
        }
        // Rotate around the meeting corner of the two collision boxes.
        let a: Arr<f64> = Q::rot(&closed, 0., 0., 0.41);
        let b: Arr<f64> = Q::rot(&Furniture::st().TURN[s ^ 2], 0., 0., 0.41);
        let turn: f64 = (PI * 0.5).copysign(b[2] * a[0] - b[0] * a[2]);
        let q: Arr<f64> = Q::mul(&Q::axis(0., 1., 0., turn * t), &closed);
        let offset: Arr<f64> = Q::rot(&Q::mul(&q, &Q::inv(&closed)), -b[0], 0., -b[2]);
        g.gear.stand(l, x + a[0] + b[0] + offset[0], y, z + a[2] + b[2] + offset[2], &q, 1., near);
    }
    pub fn lid(l: &Ref<gear::Look>, drawer: bool) {
        if !l.is_null() && !l.mesh.peek().v.peek().is_null() { Furniture::st().lids.put_quiet(l.clone(), openings::Lid::new(l, drawer)); }
    }
    pub fn draw(g: &Ref<Game>) {
        g.openings.tick(g);
        if !Furniture::st().any.get() { return; }
        let c: Ref<Camera> = g.cam.clone();
        let fx: f64 = c.fx();
        let fy: f64 = c.fy();
        let fz: f64 = c.fz();
        let X: i32 = c.x.get().floor() as i32 >> 5;
        let Z: i32 = c.z.get().floor() as i32 >> 5;
        for cz in Z - 4..=Z + 4 {
            for cx in X - 4..=X + 4 {
                let h: Ref<Chunk> = g.world.peek().chunk(cx, cz);
                let f: Arr<i32> = if h.is_null() { Arr::NULL } else { h.fixed.get() };
                if f.is_null() { continue; }
                for i in (0..f.len()).step_by(4) {
                    let mut x: f64 = f[i] as f64 + 0.5 - c.x.get();
                    let y: f64 = f[i + 1] as f64 - c.y.get();
                    let mut z: f64 = f[i + 2] as f64 + 0.5 - c.z.get();
                    let d: f64 = x * x + y * y + z * z;
                    let v: i32 = f[i + 3];
                    let id: i32 = v & 255;
                    if id != Props::RUG && (d > (110 * 110) as f64 || x * fx + y * fy + z * fz < -3.5) { continue; }
                    let den: bool = Den::is(id);
                    let l: Ref<gear::Look> = if den { Den::look(v) } else { Furniture::st().LOOK[id].clone() };
                    if l.is_null() || id != Props::RUG && !den && l.dy.get() * Furniture::st().K[id] < 0.5 && d > (60 * 60) as f64 { continue; }
                    if id == Props::RUG {
                        Furniture::carpet(g, &l, f[i], f[i + 1], f[i + 2], v, x, y, z);
                        continue;
                    }
                    if id == Blocks::DOOR || id == Blocks::GLASS {
                        Furniture::hinge(g, &l, f[i], f[i + 1], f[i + 2], v, x, y, z, d < 225.);
                        continue;
                    }
                    if d < (18 * 18) as f64 && Furniture::st().lids.contains_key(&l) {
                        let t: f64 = g.openings.value(g, f[i], f[i + 1], f[i + 2], false);
                        if t > 0. {
                            let k: f64 = if den || Furniture::st().TRUE[id] { 1. } else { Furniture::st().K[id] };
                            let side: i32 = if den || Props::is(id) { v >> 8 & 3 } else { v >> 16 & 3 };
                            let offset: f64 = if Props::is(id) { Furniture::lift(g, f[i], f[i + 1], f[i + 2], id) } else { 0. };
                            Furniture::st().lids.get(&l).draw(g, x, y + offset - Furniture::st().LOW[id] * k, z, &Furniture::st().TURN[side], k, t);
                            continue;
                        }
                    }
                    if den {
                        g.gear.stand(&l, x, y, z, &Furniture::st().TURN[v >> 8 & 3], 1., d < (18 * 18) as f64);
                        continue;
                    }
                    if Furniture::st().TRUE[id] {
                        Furniture::exact_10(g, &l, f[i], f[i + 1], f[i + 2], v, x, y, z, d);
                        continue;
                    }
                    let m: i32 = v >> 8 & 127;
                    let mut s: i32 = v >> 16 & 3;
                    if id == Blocks::DOOR || id == Blocks::LADDER {
                        s = if m & 4 != 0 && id == Blocks::DOOR { m & 3 ^ 2 } else { m & 3 };
                        let e: f64 = if id == Blocks::DOOR { 0.42 } else { 0.44 };
                        if s == 0 { x -= e; } else if s == 1 { x += e; } else if s == 2 { z -= e; } else { z += e; }
                    } else if Props::is(id) { s = m & 3; } else if id == Blocks::TORCH || id == Blocks::LANTERN { s = 3; }
                    let q: Arr<f64> = Furniture::st().TURN[s].clone();
                    let mut k: f64 = Furniture::st().K[id];
                    if id == Blocks::BED {
                        // a whole bed reaches into the next block, where there is room
                        if v >> 18 & 1 == 0 { k = 0.98 / l.dz.get(); } else {
                            let o: f64 = (l.dz.get() * k - 0.98) / 2.;
                            if s == 0 { x -= o; } else if s == 1 { x += o; } else if s == 2 { z -= o; } else { z += o; }
                        }
                    }
                    let lift: f64 = if Props::is(id) && !Props::hangs(id) || id == Blocks::TORCH || id == Blocks::LANTERN { Furniture::lift(g, f[i], f[i + 1],
                        f[i + 2], id) } else { 0. };
                    g.gear.stand(&l, x, y + lift - Furniture::st().LOW[id] * k, z, &q, k, d < (15 * 15) as f64);
                    if id == Props::BRAZIER && d < (45 * 45) as f64 {
                        let bowl: f64 = f[i + 1] as f64 + lift + l.dy.get() * k - 0.06;
                        Furniture::fire(g, f[i] as f64 + 0.5, bowl, f[i + 2] as f64 + 0.5);
                        g.magic.flame(f[i] as f64 + 0.5, bowl, f[i + 2] as f64 + 0.5, 0.62, d);
                    }
                    if id == Blocks::LANTERN && d < (30 * 30) as f64 {
                        // in front of the pane, as if seen through it
                        let (wx, wz) = (f[i] as f64 + 0.5, f[i + 2] as f64 + 0.5);
                        let (ex, ez) = (c.x.get() - wx, c.z.get() - wz);
                        let o: f64 = min(0.24, l.dx.get() * k * 0.5) / hypot(ex, ez).max(0.1);
                        g.magic.flame(wx + ex * o, f[i + 1] as f64 + lift + l.dy.get() * k * 0.22, wz + ez * o, 0.2, d);
                    }
                }
            }
        }
    }
    /// One of the pieces that fit their block exactly.
    pub fn exact_10(g: &Ref<Game>, l: &Ref<gear::Look>, bx: i32, by: i32, bz: i32, v: i32, mut x: f64, y: f64, mut z: f64, d: f64) {
        let id: i32 = v & 255;
        let m: i32 = v >> 8 & 127;
        let mut s: i32 = m & 3;
        if Furniture::st().MASS[id] && d > (Furniture::NEAR + 1.) * (Furniture::NEAR + 1.) { return; }
        let near: bool = d < (14 * 14) as f64;
        if id == Blocks::TORCH { s = 3; }
        if id == Blocks::DOOR || id == Blocks::LADDER {
            if id == Blocks::DOOR && m & 4 != 0 { s ^= 2; }
            let e: f64 = if id == Blocks::DOOR { 0.41 } else { 0.43 };
            if s == 0 { x -= e; } else if s == 1 { x += e; } else if s == 2 { z -= e; } else { z += e; }
        } else if id == Props::REEDWALL {
            let k: i32 = v >> 16 & 15;
            if k & 12 == 0 || k & 3 != 0 && k & 12 != 0 {
                if k & 12 == 0 { g.gear.stand(l, x, y, z, &Furniture::st().TURN[3], 1., near); } else {
                    for e in 0..4 {
                        if k >> e & 1 != 0 {
                            let o: f64 = if e % 2 == 0 { -0.25 } else { 0.25 };
                            g.gear.stand_9(l, x + (if e < 2 { o } else { 0. }), y, z + (if e < 2 { 0. } else { o }),
                                &Furniture::st().TURN[if e < 2 { 3 } else { 1 }], 0.5, 1., near, 0xffffff);
                        }
                    }
                }
            } else { g.gear.stand(l, x, y, z, &Furniture::st().TURN[1], 1., near); }
            return;
        } else if id == Props::SIGN && m >> 2 & 15 > 0 {
            // the thing a trade is known for hangs from the bracket, to be seen from both ends of the street
            let k: i32 = m >> 2 & 15;
            let t: Ref<gear::Look> = Furniture::st().TRADE[k].clone();
            if Furniture::st().bracket.peek().is_null() || t.is_null() { return; }
            g.gear.stand(Furniture::st().bracket.peek(), x, y, z, &Furniture::st().TURN[s], 1., near);
            let q: f64 = 0.56 / max(t.dy.get(), max(t.dx.get(), t.dz.get()) * 0.8);
            let o: f64 = 0.05;
            if s == 0 { x -= o; } else if s == 1 { x += o; } else if s == 2 { z -= o; } else { z += o; }
            g.gear.stand(&t, x, y + 0.66 - (t.cy.get() as f64 + t.dy.get() / 2.) * q, z, &Furniture::st().TURN[(s + 2) % 4], q, near);
            return;
        }
        let lift: f64 = if Props::is(id) && !Props::hangs(id) || id == Blocks::TORCH { Furniture::lift(g, bx, by, bz, id) } else { 0. };
        g.gear.stand_9(l, x, y + lift, z, &Furniture::st().TURN[s], 1., 1., near, if Furniture::dyed(id)
            && m >> 2 & 15 > 0 { Props::st().DYE[m >> 2 & 15] } else { 0xffffff });
        if id == Blocks::TORCH { g.magic.flame(bx as f64 + 0.5, by as f64 + lift + l.dy.get() - 0.1, bz as f64 + 0.5, 0.36, d); }
    }
    /// The fire in a bowl whose model has none.
    pub fn fire(g: &Ref<Game>, x: f64, y: f64, z: f64) {
        let r: Random = Random::ours();
        if r.next_double() > 60. * g.frame.get() { return; }
        let a: f64 = r.next_double() * 6.28;
        let d: f64 = r.next_double().sqrt() * 0.20;
        g.fx.add(Fx::PUFF, x + a.sin() * d, y, z + a.cos() * d, -a.sin() * d * 0.8, 0.7 + r.next_double() * 0.6, -a.cos() * d * 0.8, 0.17 - d * 0.3, 0.42
            + r.next_double() * 0.25, if r.next_int_below(3) == 0 { 0xc0ffc050_u32 as i32 } else { 0xc0ff7a22_u32 as i32 }, 5., -0.6, 0.4);
        if r.next_int_below(14) == 0 {
            g.fx.add(Fx::SPARK, x, y + 0.2, z, r.next_gaussian() * 0.3, 1.4, r.next_gaussian() * 0.3, 0.04, 0.9, 0xffffa040_u32 as i32, 5., -1., 0.6);
        }
    }
    /// Things stand on tables, not above them.
    pub fn lift(g: &Ref<Game>, x: i32, y: i32, z: i32, id: i32) -> f64 {
        let t: f64 = Props::top(g.world.peek().get(x, y - 1, z) & 255);
        if t > 0. && id != Props::TABLE { t - 1. } else { 0. }
    }
}

