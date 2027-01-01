#[allow(unused_imports)]
use crate::prelude::*;

/// Streams chunks around the camera, applies edits, and answers questions about blocks, ground and light.
#[derive(Default)]
#[repr(C)]
pub struct World {
    pub shared: Fin<Ref<gen_::Shared>>,
    pub jobs: Fin<Ref<Jobs>>,
    pub R: Fin<Ref<Renderer>>,
    pub chunks: Fin<Map<i64, Ref<Chunk>>>,
    pub main: Fin<Ref<Gen>>,
    pub closed: Vol<bool>,
    pub done: Fin<Deque<Ref<Done>>>,
    pub tiles: Fin<Deque<Ref<Tile>>>,
    pub wait: Fin<Deque<Ref<Done>>>,
    pub tile_wait: Fin<Deque<Ref<Tile>>>,
    pub tile_obj: Fin<Map<i64, i32>>,
    pub order: Var<Arr<Arr<i32>>>,
    pub view: Var<i32>,
    pub meshing: Var<i32>,
    pub generating: Var<i32>,
    pub in_gen: Fin<Count<i32>>,
    pub in_mesh: Fin<Count<i32>>,
    pub groups: Fin<Map<i32, Arr<i32>>>,
    pub group_no: Var<i32>,
    pub held: Fin<Map<i32, List<Ref<Done>>>>,
    pub edits: Fin<Map<i64, Map<i32, i32>>>,
    pub loaded: Var<i32>,
    pub meshed: Var<i32>,
    pub scx: Var<i32>,
    pub scz: Var<i32>,
    /// Rust makes and keeps the chunks, or null when all of this happens here: stream.rs does the same, change both.
    pub S: Fin<Ref<core::Stream>>,
    pub home: Fin<Thread>,
    pub last: Var<Ref<Chunk>>,
    /// Cells of town gates, which people pass even when they are shut.
    pub gates: Fin<Set<i64>>,
    // ---- edits
    pub pending: Fin<List<Arr<i32>>>,
    pub depth: Var<i32>,
    pub ccx: Var<i32>,
    pub ccz: Var<i32>,
    // ---- memory: builders are shared, and chunks nobody is near are packed
    pub builders: Fin<Sema>,
    pub idle: Fin<Deque<Ref<Mesher>>>,
    pub calm: Var<i32>,
    pub packed: Fin<Deque<Ref<Cold>>>,
    pub beat: Var<i32>,
    pub borders: Fin<Deque<Ref<Chunk>>>,
    /// Chunks that Java had to make, on their way back.
    pub later: Fin<Deque<Ref<Chunk>>>,
    pub todo: Fin<List<Ref<Far>>>,
    pub flying: Fin<Count<i32>>,
    // ---- saving: only what differs from the generated world
    /// Blocks of the material library were among the edits last saved.
    pub library: Var<bool>,
}
impl rt::Obj for World {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 437, name: "hp.World", above: &[] };
    const WATCHED: bool = true;
    const WALL: u8 = 1;
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.shared, to);
        rt::cycles::see(&self.jobs, to);
        rt::cycles::see(&self.R, to);
        rt::cycles::see(&self.chunks, to);
        rt::cycles::see(&self.main, to);
        rt::cycles::see(&self.done, to);
        rt::cycles::see(&self.tiles, to);
        rt::cycles::see(&self.wait, to);
        rt::cycles::see(&self.tile_wait, to);
        rt::cycles::see(&self.tile_obj, to);
        rt::cycles::see(&self.order, to);
        rt::cycles::see(&self.in_gen, to);
        rt::cycles::see(&self.in_mesh, to);
        rt::cycles::see(&self.groups, to);
        rt::cycles::see(&self.held, to);
        rt::cycles::see(&self.edits, to);
        rt::cycles::see(&self.S, to);
        rt::cycles::see(&self.home, to);
        rt::cycles::see(&self.last, to);
        rt::cycles::see(&self.gates, to);
        rt::cycles::see(&self.pending, to);
        rt::cycles::see(&self.builders, to);
        rt::cycles::see(&self.idle, to);
        rt::cycles::see(&self.packed, to);
        rt::cycles::see(&self.borders, to);
        rt::cycles::see(&self.later, to);
        rt::cycles::see(&self.todo, to);
        rt::cycles::see(&self.flying, to);
    }
}
impl settle::Land for Ref<World> {
    fn seen_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(self, to) }
    fn get(&self, x: i32, y: i32, z: i32) -> i32 { (**self).get(x, y, z) }
    fn raw(&self, x: i32, y: i32, z: i32) -> i32 { (**self).raw(x, y, z) }
}
/// What all of `World` share.
#[derive(Default)]
pub struct WorldStatics {
    /// The generator of each thread. A thread keeps only the one of the latest world, so closed worlds can be forgotten.
    pub OWN: Fin<Local<Ref<Gen>>>,
    pub LISTED: Fin<Arr<bool>>,
    /// Runs once per frame on the main thread.
    pub FACES: Fin<Arr<Arr<i32>>>,
}
static WORLD_STATICS: rt::shared::Statics<WorldStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl World {
    /// Up to this distance in chunks, the parts of the ground that no daylight reaches are kept on the graphics card.
    pub const DEEP: i32 = 6;
    pub const WARM: i32 = 4;
    pub const COLD: i32 = 6;
    #[inline]
    pub fn st() -> &'static WorldStatics { WORLD_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static WorldStatics) {
        Fin::init(&st.OWN, Local::new());
        Fin::init(&st.LISTED, Arr::<bool>::new(256));
        {
            Library::ready();
            World::st().LISTED.set(Blocks::LIB, World::st().LISTED.put(Blocks::LIB_X, World::st().LISTED.put(Blocks::LIB_Z, true)));
            for i in arr![Blocks::TORCH, Blocks::LANTERN, Blocks::LAMP, Blocks::GLOWFRUIT, Blocks::BIGGLOW, Blocks::GLOWCAP, Blocks::RUNESTONE,
                Blocks::CRYSTAL_CYAN, Blocks::CRYSTAL_PINK, Blocks::MOONBLOOM, Blocks::LUMINITE, Blocks::EMBERITE,
                Blocks::STARMETAL].iter() { World::st().LISTED.set(i, true); }
        }
        Fin::init(&st.FACES, arr![arr![1, 0, 0], arr![-1, 0, 0], arr![0, 0, 1], arr![0, 0, -1], arr![0, 1, 0], arr![0, -1, 0]]);
    }
    pub fn new(seed: i32, r: &Ref<Renderer>, j: &Ref<Jobs>) -> Ref<World> {
        let it = Ref::<World>::alloc(); it.construct(seed, r, j); it
    }
    pub fn construct(&self, seed: i32, r: &Ref<Renderer>, j: &Ref<Jobs>) { self.construct_4(seed, Lands::WILD, r, j); }
    pub fn new_4(seed: i32, style: Lands, r: &Ref<Renderer>, j: &Ref<Jobs>) -> Ref<World> {
        let it = Ref::<World>::alloc(); it.construct_4(seed, style, r, j); it
    }
    pub fn construct_4(&self, seed: i32, style: Lands, r: &Ref<Renderer>, j: &Ref<Jobs>) { self.construct_5(seed, style, r, j, gen_::Generation::WILDS); }
    pub fn new_5(seed: i32, style: Lands, r: &Ref<Renderer>, j: &Ref<Jobs>, generation: gen_::Generation) -> Ref<World> {
        let it = Ref::<World>::alloc(); it.construct_5(seed, style, r, j, generation); it
    }
    pub fn construct_5(&self, seed: i32, style: Lands, r: &Ref<Renderer>, j: &Ref<Jobs>, generation: gen_::Generation) {
        Fin::init(&self.chunks, Map::new());
        Fin::init(&self.done, Deque::new());
        Fin::init(&self.tiles, Deque::new());
        Fin::init(&self.wait, Deque::new());
        Fin::init(&self.tile_wait, Deque::new());
        Fin::init(&self.tile_obj, Map::new());
        self.order.set(Arr::<Arr<i32>>::new(0));
        Fin::init(&self.in_gen, Count::<i32>::new(0));
        Fin::init(&self.in_mesh, Count::<i32>::new(0));
        Fin::init(&self.groups, Map::new());
        Fin::init(&self.held, Map::new());
        Fin::init(&self.edits, Map::new());
        self.scx.set(1_i32 << 30);
        Fin::init(&self.home, Thread::current());
        Fin::init(&self.gates, Set::new());
        Fin::init(&self.pending, List::new());
        Fin::init(&self.builders, Sema::new(18));
        Fin::init(&self.idle, Deque::new());
        Fin::init(&self.packed, Deque::new());
        Fin::init(&self.borders, Deque::new());
        Fin::init(&self.later, Deque::new());
        Fin::init(&self.todo, List::new());
        Fin::init(&self.flying, Count::<i32>::new(0));
        Fin::init(&self.shared, gen_::Shared::new_3(seed, style, generation));
        Fin::init(&self.R, r.clone());
        Fin::init(&self.jobs, j.clone());
        Fin::init(&self.main, Gen::new(&self.shared));
        Fin::init(&self.S, if Core::st().on.get() { core::Stream::new(j.threads.get()) } else { Ref::NULL });
        if !r.is_null() {
            r.vox.palette(&World::palette());
            r.blocky.set(Blocks::st().CUBIC.get());
        }
    }
    pub fn own(&self) -> Ref<Gen> {
        let mut o: Ref<Gen> = World::st().OWN.get();
        if o.is_null() || o.S != self.shared {
            World::st().OWN.set({ o = Gen::new(&self.shared); o.clone() });
        }
        o
    }
    pub fn palette() -> Arr<i32> {
        let p: Arr<i32> = Arr::<i32>::new(2 * (256 + Blocks::LIBS));
        for at in 0..256 + Blocks::LIBS {
            let i: i32 = if at < 256 { at } else { Blocks::LIB0 + at - 256 };
            let k: i32 = Blocks::st().KIND[i] as i32;
            let mut t: i32 = if k == Blocks::K_SMOOTH as i32 { if Blocks::st().CUBIC.get() { 2 } else { 1 } } else if k == Blocks::K_CUBE as i32 { 2 } else if k == Blocks::K_LEAF as i32 { 3 } else if k == Blocks::K_TRUNK as i32 { 2 } else { 0 };
            if i == Blocks::GLASS { t = 0; }
            let m: Arr<i32> = Blocks::st().MAT[i].clone();
            let mut c: i32 = if m.is_null() { 0x808080 } else { m[0] | m[1] << 8 | m[2] << 16 };
            if i == Blocks::GRASS { c = 0x6f | 0x9c_i32 << 8 | 0x3c_i32 << 16; }
            let mut e: i32 = 0;
            let mut lv: i32 = max(Blocks::st().EMW[i] as i32, Blocks::st().EMC[i] as i32);
            if lv > 0 {
                e = if Blocks::st().EMW[i] as i32 >= Blocks::st().EMC[i] as i32 { 0xff | 0xb0_i32 << 8 | 0x5a_i32 << 16 } else { 0x7a | 0xee_i32 << 8 | 0xff_i32 << 16 };
                if i == Blocks::CRYSTAL_PINK { e = 0xf0 | 0x80_i32 << 8 | 0xff_i32 << 16; }
                if i == Blocks::MOONSILVER { e = 0xc0 | 0xa0_i32 << 8 | 0xff_i32 << 16; }
                if i == Blocks::STARMETAL { e = 0x90 | 0x70_i32 << 8 | 0xff_i32 << 16; }
                if i == Blocks::RUBY { e = 0xff | 0x40_i32 << 8 | 0x50_i32 << 16; }
                if i == Blocks::LAVA { e = 0xff | 0x78_i32 << 8 | 0x20_i32 << 16; }
                if t == 0 { t = 4; }
                if !Blocks::st().CRYSTAL[i].is_null() { lv = lv / 2; }
            }
            p.set(at * 2, c & 0xffffff | t << 24 | (if i < 256 { Grounds::of(i) << 27 } else { 0 }));
            p.set(at * 2 + 1, e | lv << 24);
            if at >= 256 && Blocks::st().SEE[at - 256] as i32 > 0 {
                let s: i32 = Blocks::st().SEE[at - 256] as i32;
                let q: i32 = Blocks::st().TINT[at - 256];
                p.set(at * 2, c & 0xffffff | (if s == Blocks::GRATE { 2 } else { 0 }) << 24 | (if Blocks::st().PANE[at - 256] { 1_i32 << 27 } else { 0 }) | s << 28);
                if lv == 0 { p.set(at * 2 + 1, q >> 16 & 255 | q & 0xff00 | (q & 255) << 16); }
            }
        }
        p
    }
    /// This thread's own generator.
    pub fn gen_(&self) -> Ref<Gen> { self.own() }
    // ---- queries
    pub fn chunk(&self, cx: i32, cz: i32) -> Ref<Chunk> { self.chunks.get(&Chunk::key(cx, cz)) }
    pub fn at(&self, x: i32, z: i32) -> Ref<Chunk> {
        if !self.S.is_null() && Thread::current() != self.home { return self.chunk(x >> 5, z >> 5); }
        let cx: i32 = x >> 5;
        let cz: i32 = z >> 5;
        let mut c: Ref<Chunk> = self.last.get();
        if !c.is_null() && c.cx.get() == cx && c.cz.get() == cz && c.state.get() == Chunk::READY { return c; }
        c = self.chunk(cx, cz);
        if c.is_null() || c.state.get() != Chunk::READY { return Ref::NULL; }
        self.last.set(c.clone());
        c.used.set(true);
        if !self.S.is_null() { c.t_at.set(c.d_at.put(c.light_at.put(0))); }
        // asks anew, which says that it is used
        c
    }
    /// Voxel | density << 16, or -1 where there is no chunk. y lies in the world. Any thread.
    pub fn both(&self, x: i32, y: i32, z: i32) -> i32 {
        if !self.S.is_null() && Thread::current() != self.home { return self.S.get(x, y, z); }
        let c: Ref<Chunk> = self.at(x, z);
        if c.is_null() { return -1; }
        let i: i32 = Chunk::idx(x & 31, y, z & 31);
        c.cell(i) | (c.dens(i) & 255) << 16
    }
    /// Level of the natural water in a column, 0 when it is dry.
    pub fn level(&self, x: i32, z: i32) -> f32 {
        let c: Ref<Chunk> = self.at(x, z);
        if c.is_null() { return 0.; }
        let i: i32 = (x & 31) + (z & 31) * Blocks::CS;
        if c.level[i] as i32 <= 0 && !self.S.is_null() && Thread::current() != self.home {
            return if self.id(x, Blocks::SEA - 1, z) == Blocks::WATER && self.id(x, Blocks::SEA, z) != Blocks::WATER { Blocks::SEA as f32 - 0.12 } else { 0. };
        }
        c.surface(i)
    }
    /// Current at a point: along x and z in m/s; the third value is 1 inside a waterfall.
    pub fn current(&self, x: i32, z: i32, y: f64, out: &Arr<f64>) {
        out.set(0, out.put(1, out.put(2, 0.)));
        let c: Ref<Chunk> = self.at(x, z);
        if c.is_null() { return; }
        let i: i32 = (x & 31) + (z & 31) * Blocks::CS;
        if c.level[i] as i32 <= 0 { return; }
        out.set(0, c.flow_x[i] as f64 / 32.);
        out.set(1, c.flow_z[i] as f64 / 32.);
        let f: Arr<f32> = c.falls.get();
        {
            let mut k: i32 = 0;
            while k < f.len() {
                let qx: f64 = x as f64 + 0.5 - f[k] as f64;
                let qz: f64 = z as f64 + 0.5 - f[k + 1] as f64;
                let a: f64 = qx * f[k + 2] as f64 + qz * f[k + 3] as f64;
                let s: f64 = qz * f[k + 2] as f64 - qx * f[k + 3] as f64;
                if a > -0.4 && a < 1.9 && s.abs() < f[k + 4] as f64 && y > f[k + 6] as f64 + 0.2 && y < f[k + 5] as f64 { out.set(2, 1.); }
                k += Chunk::FALL;
            }
        }
    }
    pub fn ready(&self, x: f64, z: f64) -> bool { !self.at(x.floor() as i32, z.floor() as i32).is_null() }
    pub fn get(&self, x: i32, y: i32, z: i32) -> i32 {
        if y < 0 { return Blocks::BEDROCK; }
        if y >= Blocks::H { return Blocks::AIR; }
        if !self.S.is_null() && Thread::current() != self.home {
            let q: i32 = self.S.get(x, y, z);
            return if q < 0 { Blocks::BEDROCK | Blocks::PLACED } else { q & 0xffff };
        }
        let c: Ref<Chunk> = self.at(x, z);
        if c.is_null() { Blocks::BEDROCK | Blocks::PLACED } else { c.cell(Chunk::idx(x & 31, y, z & 31)) }
    }
    pub fn id(&self, x: i32, y: i32, z: i32) -> i32 { self.get(x, y, z) & 255 }
    /// Stored density, used to undo edits exactly.
    pub fn raw(&self, x: i32, y: i32, z: i32) -> i32 {
        if y < 0 || y >= Blocks::H { return 0; }
        let q: i32 = self.both(x, y, z);
        (if q < 0 { 0 } else { (q >> 16) as i8 }) as i32
    }
    pub fn den(&self, x: i32, y: i32, z: i32) -> f32 {
        if y < 0 { return 127.; }
        if y >= Blocks::H { return -127.; }
        let q: i32 = self.both(x, y, z);
        if q < 0 { return -1.; }
        let d: i32 = (q >> 16) as i8 as i32;
        if Blocks::st().KV[q & 0xffff] as i32 == Blocks::K_SMOOTH as i32 { return (if d < 1 { 1 } else { d }) as f32; }
        (if d < -127 { -127 } else if d > -1 { -1 } else { d }) as f32
    }
    /// Smooth ground density at a point: positive inside the ground.
    pub fn density(&self, mut x: f64, mut y: f64, mut z: f64) -> f64 {
        if Blocks::st().CUBIC.get() { return -1.; }
        x -= 0.5;
        y -= 0.5;
        z -= 0.5;
        let ix: i32 = x.floor() as i32;
        let iy: i32 = y.floor() as i32;
        let iz: i32 = z.floor() as i32;
        let fx: f64 = x - ix as f64;
        let fy: f64 = y - iy as f64;
        let fz: f64 = z - iz as f64;
        let mut r: f64 = 0.;
        for k in 0..8 {
            let w: f64 = (if k & 1 != 0 { fx } else { 1. - fx }) * (if k & 2 != 0 { fy } else { 1. - fy }) * (if k & 4 != 0 { fz } else { 1. - fz });
            if w > 0. { r += w * self.den(ix + (k & 1), iy + (k >> 1 & 1), iz + (k >> 2)) as f64; }
        }
        r
    }
    pub fn normal(&self, x: f64, y: f64, z: f64) -> Arr<f64> {
        if Blocks::st().CUBIC.get() { return arr![0., 1., 0.]; }
        let e: f64 = 0.35;
        let a: f64 = self.density(x - e, y, z) - self.density(x + e, y, z);
        let b: f64 = self.density(x, y - e, z) - self.density(x, y + e, z);
        let c: f64 = self.density(x, y, z - e) - self.density(x, y, z + e);
        let l: f64 = (a * a + b * b + c * c).sqrt();
        if l < 1e-6 { arr![0., 1., 0.] } else { arr![a / l, b / l, c / l] }
    }
    /// Is this point inside something solid (ground or block)?
    pub fn solid_at(&self, x: f64, y: f64, z: f64) -> bool {
        let ix: i32 = x.floor() as i32;
        let iy: i32 = y.floor() as i32;
        let iz: i32 = z.floor() as i32;
        let v: i32 = self.get(ix, iy, iz);
        for b in Blocks::boxes(v).iter() {
            if x - ix as f64 >= b[0] as f64 && x - ix as f64 <= b[3] as f64 && y - iy as f64 >= b[1] as f64 && y - iy as f64 <= b[4] as f64
                && z - iz as f64 >= b[2] as f64 && z - iz as f64 <= b[5] as f64 { return true; }
        }
        self.density(x, y, z) > 0.
    }
    /// Height of the first solid surface at or below y, or -1.
    pub fn floor(&self, x: f64, y: f64, z: f64) -> f64 {
        let ix: i32 = x.floor() as i32;
        let iz: i32 = z.floor() as i32;
        {
            let mut q: f64 = y;
            while q > 0. {
                if self.solid_at(x, q, z) {
                    let mut a: f64 = q;
                    let mut b: f64 = q + 0.25;
                    for k in 0..6 {
                        let m: f64 = (a + b) / 2.;
                        if self.solid_at(x, m, z) { a = m; } else { b = m; }
                    }
                    return b;
                }
                q -= 0.25;
            }
        }
        -1.
    }
    /// Sky, warm and cool light, 0 to 1.
    pub fn light(&self, x: f64, y: f64, z: f64) -> Arr<f64> {
        let ix: i32 = x.floor() as i32;
        let iy: i32 = y.floor() as i32;
        let iz: i32 = z.floor() as i32;
        let c: Ref<Chunk> = self.at(ix, iz);
        if c.is_null() || iy >= Blocks::H || !c.bright() { return arr![1., 0., 0.]; }
        if iy < 0 { return Arr::<f64>::new(3); }
        let l: i32 = c.lit(Chunk::idx(ix & 31, iy, iz & 31));
        arr![(l >> 12) as f64 / 15., (l >> 8 & 15) as f64 / 15., (l >> 4 & 15) as f64 / 15.]
    }
    pub fn biome(&self, x: f64, z: f64) -> i32 {
        let c: Ref<Chunk> = self.at(x.floor() as i32, z.floor() as i32);
        (if c.is_null() { -1 } else { c.bio[(x.floor() as i32 & 31) + (z.floor() as i32 & 31) * Blocks::CS] }) as i32
    }
    pub fn begin(&self) {
        if !self.S.is_null() { self.heed(&self.S.group(true)); } else { self.depth.add(1); }
    }
    pub fn end(&self) {
        if !self.S.is_null() { self.heed(&self.S.group(false)); } else if self.depth.dec() - 1 == 0 { self.flush(); }
    }
    /// density: 0 keeps the natural value, -128 marks dug-out space.
    pub fn set(&self, x: i32, y: i32, z: i32, v: i32, density: i32) {
        crate::weather_live::invalidate(x,z);
        if !self.S.is_null() {
            self.heed(&self.S.set(x, y, z, v, density));
            return;
        }
        if y < 1 || y >= Blocks::H { return; }
        let c: Ref<Chunk> = self.at(x, z);
        if c.is_null() { return; }
        let i: i32 = Chunk::idx(x & 31, y, z & 31);
        let ct: Arr<i16> = c.t();
        let cd: Arr<i8> = c.d();
        ct.set(i, v as i16);
        if density != 0 { cd.set(i, density as i8); }
        self.edits.compute_if_absent(Chunk::key(c.cx.get(), c.cz.get()), |&k: &i64| {
            let k = Some(k);
            Map::new()
        });
        let e: Map<i32, i32> = self.edits.get(&Chunk::key(c.cx.get(), c.cz.get()));
        {
            let _in = rt::threads::lock_of(e.ref_id()).enter(); e.put_quiet(i, v & 0xffff | (cd[i] as i32 & 255) << 16);
        }
        self.pending.add(arr![x, z]);
        if v & 255 == Blocks::WATER || v & 255 == Blocks::LAVA {
            self.begin();
            for d in World::st().FACES.iter() {
                let a: i32 = x + d[0];
                let b: i32 = y + d[1];
                let f: i32 = z + d[2];
                if v & 255 == Blocks::WATER && self.id(a, b, f) == Blocks::LAVA { self.set(a, b, f, Blocks::OBSIDIAN, 0); }
                if v & 255 == Blocks::LAVA && self.id(a, b, f) == Blocks::WATER {
                    self.set(x, y, z, Blocks::OBSIDIAN, 0);
                    break;
                }
            }
            self.end();
        }
        if self.depth.get() == 0 { self.flush(); }
    }
    pub fn flush(&self) {
        if self.pending.is_empty() { return; }
        let cs: Set<i64> = Set::sorted();
        for p in self.pending.look() {
            {
                let mut cz: i32 = p[1] - 16 >> 5;
                while cz <= p[1] + 16 >> 5 {
                    {
                        let mut cx: i32 = p[0] - 16 >> 5;
                        while cx <= p[0] + 16 >> 5 {
                            cs.add(Chunk::key(cx, cz));
                            cx += 1;
                        }
                    }
                    cz += 1;
                }
            }
        }
        let direct: Set<i64> = Set::new();
        for p in self.pending.look() { direct.add(Chunk::key(p[0] >> 5, p[1] >> 5)); }
        self.pending.clear();
        let g: i32 = self.group_no.inc() + 1;
        let mut n: i32 = 0;
        for k in cs.iter() {
            let c: Ref<Chunk> = self.chunks.get(&k);
            if c.is_null() || c.state.get() != Chunk::READY { continue; }
            c.version.add(1);
            if c.obj.get() < 0 { continue; }
            if self.mesh(&c, 0, g) { n += 1; }
        }
        if n > 0 { self.groups.put_quiet(g, arr![n]); }
        for k in direct.iter() {
            let c: Ref<Chunk> = self.chunks.get(&k);
            if !c.is_null() && !self.R.is_null() && self.R.vox.has(c.cx.get(), c.cz.get()) {
                self.R.vox.upload(c.cx.get(), c.cz.get(), &c.t(), &(if Blocks::st().CUBIC.get() { Arr::NULL } else { c.d() }), &Arr::NULL);
            }
        }
    }
    // ---- streaming
    pub fn order(&self, v: i32) {
        self.view.set(v);
        let l: List<Arr<i32>> = List::new();
        for z in -v - 1..=v + 1 {
            for x in -v - 1..=v + 1 {
                if (x * x + z * z) as f64 <= (v as f64 + 1.5) * (v as f64 + 1.5) { l.add(arr![x, z, x * x + z * z]); }
            }
        }
        l.sort(rt::list::by_int(|a: &Arr<i32>| a[2]));
        self.order.set(l.to_arr());
    }
    pub fn generate(&self, c: &Ref<Chunk>, prio: i32) {
        c.state.set(Chunk::GENERATING);
        (self.in_gen.step(1) + 1);
        self.jobs.submit_3(prio, &{
            let c = c.clone();
            let this = me(self);
            fun!(move || {
                {
                    let end = attempt(|| -> Flow<()> {
                        if this.closed.get() { return Flow::Return(()); }
                        this.own().generate(&c);
                        let e: Map<i32, i32> = this.edits.get(&Chunk::key(c.cx.get(), c.cz.get()));
                        if !e.is_null() {
                            {
                                let _in = rt::threads::lock_of(e.ref_id()).enter(); for q in e.entries().iter() {
                                    c.T.get().set(q.get_key(), q.get_value() as i16);
                                    c.D.get().set(q.get_key(), (q.get_value() >> 16) as i8);
                                }
                            }
                        }
                        World::cool(&c);
                        c.state.set(Chunk::READY);
                        this.borders.add(c.clone());
                        #[allow(unreachable_code)] Flow::On
                    });
                    (this.in_gen.step(-1) - 1);
                    match end {
                        Ok(Flow::On) => {}
                        Ok(Flow::Return(_)) => { return; }
                        #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                        Err(e) => e.throw(),
                    }
                }
            })
        }, &Any::of(me(self)));
    }
    pub fn mesh(&self, c: &Ref<Chunk>, prio: i32, group: i32) -> bool {
        let n: Arr<Ref<Chunk>> = Arr::<Ref<Chunk>>::new(9);
        for k in 0..9 {
            n.set(k, self.chunk(c.cx.get() - 1 + k % 3, c.cz.get() - 1 + k / 3));
            if n[k].is_null() || n[k].state.get() != Chunk::READY { return false; }
        }
        let v: i32 = c.version.get();
        let deep: bool = hypot((c.cx.get() - self.ccx.get()) as f64, (c.cz.get() - self.ccz.get()) as f64) <= (World::DEEP + 1) as f64;
        c.job_version.set(v);
        c.job_deep.set(deep);
        (self.in_mesh.step(1) + 1);
        self.jobs.submit_3(prio, &{
            let n = n.clone();
            let c = c.clone();
            let this = me(self);
            fun!(move || {
                let mut m: Ref<MeshData> = Ref::NULL;
                let mut li: Arr<i32> = Arr::<i32>::new(0);
                {
                    let end = attempt(|| -> Flow<()> {
                        if this.closed.get() { return Flow::Return(()); }
                        let me: Ref<Mesher> = this.mesher();
                        {
                            let end = attempt(|| -> Flow<()> {
                                m = me.mesh_2(&n, deep);
                                #[allow(unreachable_code)] Flow::On
                            });
                            this.free(&me);
                            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                        }
                        c.fixed.set(Furniture::find(&n));
                        let ct: Arr<i16> = c.t();
                        let a: Arr<i32> = Arr::<i32>::new(4 * 96);
                        let mut cn: i32 = 0;
                        let mut seen: i32 = 0;
                        {
                            let mut i: i32 = 0;
                            while i < Blocks::VOX && cn < 96 {
                                'c1: {
                                    let mut id: i32 = ct[i] as i32 & 255;
                                    if id > 15 && World::st().LISTED[id] && Blocks::lib(id) && Blocks::st().EMW[{ id = Blocks::what(ct[i] as i32); id }] as i32
                                        + Blocks::st().EMC[id] as i32 == 0 { break 'c1; }
                                    if id > 15 && (id >= Blocks::LIB0 || World::st().LISTED[id]) && (id != Blocks::GLOWCAP && id != Blocks::MOONBLOOM
                                        && id != Blocks::LUMINITE || rt::num::inc(&mut seen) % 3 == 0) {
                                        let y: i32 = i & Blocks::H - 1;
                                        let x: i32 = i >> Blocks::HB & 31;
                                        let z: i32 = i >> Blocks::HB + 5;
                                        let lv: i32 = max(Blocks::st().EMW[id] as i32, Blocks::st().EMC[id] as i32);
                                        let col: i32 = if Blocks::st().EMW[id] as i32 >= Blocks::st().EMC[id] as i32 { 0xff | 0xa8_i32 << 8 | 0x54_i32 << 16 } else if id == Blocks::CRYSTAL_PINK { 0xf0 | 0x80_i32 << 8 | 0xff_i32 << 16 } else { 0x74 | 0xec_i32 << 8 | 0xff_i32 << 16 };
                                        a.set(cn * 4, c.cx.get() * Blocks::CS + x);
                                        a.set(cn * 4 + 1, if id == Blocks::BIGGLOW { y + 2 } else { y });
                                        a.set(cn * 4 + 2, c.cz.get() * Blocks::CS + z);
                                        a.set(cn * 4 + 3, col | lv << 24);
                                        cn += 1;
                                    }
                                }
                                i += 1;
                            }
                        }
                        li = a.copy_of(cn * 4);
                        #[allow(unreachable_code)] Flow::On
                    });
                    (this.in_mesh.step(-1) - 1);
                    this.done.add(Done::new(&c, &m, v, &li, group, deep));
                    match end {
                        Ok(Flow::On) => {}
                        Ok(Flow::Return(_)) => { return; }
                        #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                        Err(e) => e.throw(),
                    }
                }
            })
        }, &Any::of(me(self)));
        true
    }
    pub fn bit(&self, x: i32, z: i32, b: i32, on: bool) {
        let i: i32 = (x & 63) + (z & 63) * 64;
        let o: i8 = self.R.mask[i];
        self.R.mask.set(i, (if on { o as i32 | b } else { o as i32 & !b }) as i8);
        if o as i32 != self.R.mask[i] as i32 { self.R.mask_dirty.set(true); }
    }
    pub fn drop_deep(&self, c: &Ref<Chunk>) {
        if c.deep_obj.get() >= 0 { self.R.scene.peek().remove(c.deep_obj.get()); }
        c.deep_obj.set(-1);
        c.deep.set(c.job_deep.put(false));
    }
    pub fn apply(&self, d: &Ref<Done>) -> bool {
        let c: Ref<Chunk> = d.c.clone();
        if d.m.is_null() || self.chunks.get(&Chunk::key(c.cx.get(), c.cz.get())) != c { return true; }
        if d.version < c.meshed_version.get() { return true; }
        // A distant mesh contains opaque plugs across dark passages. Replace it in full
        // when approaching, otherwise the plugs survive in front of the detailed interior.
        if d.version == c.meshed_version.get() && c.obj.get() >= 0 && (!d.deep || c.deep.get()) { return true; }
        let id: i32 = self.R.scene.peek().add(&d.m, c.cx.get() * Blocks::CS, 0, c.cz.get() * Blocks::CS, 1024., 0);
        let mut low: i32 = -1;
        if id < 0 { return false; }
        if !d.m.deep.peek().is_null() && ({
            low = self.R.scene.peek().force(d.m.deep.peek(), c.cx.get() * Blocks::CS, 0, c.cz.get() * Blocks::CS, 1024., 0); low
        }) < 0 {
            self.R.scene.peek().remove(id);
            return false;
        }
        if c.deep_obj.get() >= 0 { self.R.scene.peek().remove(c.deep_obj.get()); }
        c.deep_obj.set(low);
        c.deep.set(d.deep);
        if c.obj.get() >= 0 { self.R.scene.peek().remove(c.obj.get()); } else {
            self.bit(c.cx.get(), c.cz.get(), 1, true);
            self.meshed.add(1);
        }
        c.obj.set(id);
        c.meshed_version.set(d.version);
        c.set_light(d.m.light.peek());
        c.lights.set(d.lights.clone());
        if self.R.vox.has(c.cx.get(), c.cz.get()) {
            self.R.vox.light(c.cx.get(), c.cz.get(), &c.light());
            self.R.vox.set_lights(c.cx.get(), c.cz.get(), c.lights.peek());
        }
        true
    }
    pub fn mesher(&self) -> Ref<Mesher> {
        self.builders.acquire();
        let m: Ref<Mesher> = self.idle.poll();
        if !m.is_null() { m.clone() } else { Mesher::new(&Gen::new(&self.shared)) }
    }
    pub fn free(&self, m: &Ref<Mesher>) {
        if !self.closed.get() { self.idle.add_first(m.clone()); }
        self.builders.release();
    }
    pub fn finished(&self, cx: i32, cz: i32, px: i32, pz: i32) -> bool {
        let dx: i32 = cx - px;
        let dz: i32 = cz - pz;
        if dx * dx + dz * dz > self.view.get() * self.view.get() { return true; }
        let c: Ref<Chunk> = self.chunk(cx, cz);
        !c.is_null() && c.meshed_version.get() == c.version.get()
    }
    pub fn thrift(&self, px: i32, pz: i32) {
        let mut q: Ref<Cold> = Default::default();
        while !({ q = self.packed.poll(); q.clone() }).is_null() {
            q.c.packing.set(false);
            if !q.z.is_null() && q.c.version.get() == q.version && self.chunks.get(&Chunk::key(q.c.cx.get(), q.c.cz.get())) == q.c
                && max((q.c.cx.get() - px).abs(), (q.c.cz.get() - pz).abs()) > World::WARM { q.c.cool(&q.z); }
        }
        if self.jobs.pending() == 0 && self.in_mesh.get() == 0 {
            if self.calm.inc() + 1 == 600 {
                while self.idle.size() > 3 { self.idle.poll_last(); }
            }
        } else { self.calm.set(0); }
        if (self.beat.inc() + 1) % 12 != 0 { return; }
        let mut room: i32 = 48;
        for c in self.chunks.values().iter() {
            if c.state.get() != Chunk::READY || c.packing.get() { continue; }
            let d: i32 = max((c.cx.get() - px).abs(), (c.cz.get() - pz).abs());
            if d <= World::WARM {
                if c.cold() {
                    c.packing.set(true);
                    self.jobs.submit_3(4, &{
                        let c = c.clone();
                        let this = me(self);
                        fun!(move || {
                            c.warm();
                            this.packed.add(Cold::new(&c, &Arr::NULL, 0));
                        })
                    }, &Any::of(me(self)));
                }
                continue;
            }
            if c.used.get() {
                c.used.set(false);
                continue;
            }
            if d <= World::COLD || c.cold() || room <= 0 { continue; }
            let mut all: bool = true;
            {
                let mut k: i32 = 0;
                while k < 9 && all {
                    all = self.finished(c.cx.get() - 1 + k % 3, c.cz.get() - 1 + k / 3, px, pz);
                    k += 1;
                }
            }
            if !all { continue; }
            room -= 1;
            c.packing.set(true);
            let v: i32 = c.version.get();
            self.jobs.submit_3(6, &{
                let c = c.clone();
                let this = me(self);
                fun!(move || { this.packed.add(Cold::new(&c, &c.pack(), v)); })
            }, &Any::of(me(self)));
        }
    }
    /// For tests: how many chunks are packed, and their mean size in bytes.
    pub fn packing(&self) -> Arr<i64> {
        if !self.S.is_null() {
            let q: Arr<i32> = self.S.counts(true);
            return arr![q[3] as i64, q[1] as i64, q[4] as i64];
        }
        let mut n: i64 = 0;
        let mut s: i64 = 0;
        for c in self.chunks.values().iter() {
            if c.cold() {
                n += 1;
                s += c.cold_size() as i64;
            }
        }
        arr![n, self.chunks.size() as i64, if n == 0 { 0 } else { s / n }]
    }
    // The generator owns this array until READY. Other chunks are touched only on the main thread.
    pub fn cool(c: &Ref<Chunk>) {
        let t: Arr<i16> = c.T.get();
        for i in 0..t.len() {
            if t[i] as i32 & 255 == Blocks::LAVA {
                let x: i32 = i >> Blocks::HB & 31;
                let y: i32 = i & Blocks::H - 1;
                let z: i32 = i >> Blocks::HB + 5;
                if x > 0 && t[i - Blocks::H] as i32 & 255 == Blocks::WATER || x < 31 && t[i + Blocks::H] as i32 & 255 == Blocks::WATER || z > 0
                    && t[i - Blocks::H * 32] as i32 & 255 == Blocks::WATER || z < 31 && t[i + Blocks::H * 32] as i32 & 255 == Blocks::WATER || y > 0
                    && t[i - 1] as i32 & 255 == Blocks::WATER || y < Blocks::H - 1 && t[i + 1] as i32 & 255 == Blocks::WATER { t.set(i,
                    Blocks::OBSIDIAN as i16); }
            }
        }
    }
    pub fn cool_borders(&self) {
        {
            let mut c: Ref<Chunk> = Default::default();
            while !({ c = self.borders.poll(); c.clone() }).is_null() {
                'c2: {
                    if self.chunk(c.cx.get(), c.cz.get()) != c { break 'c2; }
                    for f in 0..4 {
                        let dx: i32 = World::st().FACES[f][0];
                        let dz: i32 = World::st().FACES[f][2];
                        let n: Ref<Chunk> = self.chunk(c.cx.get() + dx, c.cz.get() + dz);
                        if n.is_null() || n.state.get() != Chunk::READY { continue; }
                        let a: Arr<i16> = c.t();
                        let b: Arr<i16> = n.t();
                        for s in 0..32 {
                            let x: i32 = if dx == 0 { s } else if dx > 0 { 31 } else { 0 };
                            let z: i32 = if dz == 0 { s } else if dz > 0 { 31 } else { 0 };
                            let u: i32 = Chunk::idx(x, 0, z);
                            let v: i32 = Chunk::idx(x + dx & 31, 0, z + dz & 31);
                            for y in 1..Blocks::H {
                                let A: i32 = a[u + y] as i32 & 255;
                                let B: i32 = b[v + y] as i32 & 255;
                                if A == Blocks::LAVA && B == Blocks::WATER { self.set(32 * c.cx.get() + x, y, 32 * c.cz.get() + z, Blocks::OBSIDIAN, 0); }
                                if B == Blocks::LAVA && A == Blocks::WATER { self.set(32 * c.cx.get() + x + dx, y, 32 * c.cz.get() + z + dz, Blocks::OBSIDIAN,
                                    0); }
                            }
                        }
                    }
                }
            }
        }
    }
    /// Does what Rust asks for, see event in stream.rs.
    pub fn heed(&self, e: &Arr<i32>) {
        if !e.is_null() {
            {
                let mut i: i32 = 0;
                while i < e.len() {
                    'c3: {
                        let what: i32 = e[rt::num::inc(&mut i)];
                        if what == 1 {
                            self.R.scene.peek().remove(e[rt::num::inc(&mut i)]);
                            break 'c3;
                        }
                        let cx: i32 = e[rt::num::inc(&mut i)];
                        let cz: i32 = e[rt::num::inc(&mut i)];
                        let c: Ref<Chunk> = self.chunk(cx, cz);
                        match what {
                            2 => { self.bit(cx, cz, e[rt::num::inc(&mut i)], e[rt::num::inc(&mut i)] != 0); }
                            3 => {
                                if !c.is_null() { c.t_at.set(c.d_at.put(c.light_at.put(0))); }
                                self.R.vox.drop_lights(cx, cz);
                                self.chunks.remove(&Chunk::key(cx, cz));
                                if self.last.get() == c { self.last.set(Ref::NULL); }
                            }
                            4 => {
                                if !c.is_null() { c.t_at.set(c.d_at.put(c.light_at.put(0))); }
                            }
                            5 => {
                                if !c.is_null() && self.R.vox.has(cx, cz) && self.S.cells(&c) {
                                    self.R.vox.upload_5(cx, cz, &Core::bytes(c.t_at.get(), Blocks::VOX as i64 * 2),
                                        &(if Blocks::st().CUBIC.get() { Default::default() } else { Core::bytes(c.d_at.get(), Blocks::VOX as i64) }),
                                        &Default::default());
                                }
                            }
                            6 => {
                                let n: Ref<Chunk> = self.S.chunk(cx, cz);
                                if !n.is_null() { self.chunks.put_quiet(Chunk::key(cx, cz), n.clone()); }
                            }
                            7 => {
                                Log::info(&cat!("chunk ", cx, " ", cz, " is filled with Java"));
                                self.jobs.submit_3(5, &{
                                    let this = me(self);
                                    fun!(move || {
                                        let n: Ref<Chunk> = Chunk::new(cx, cz);
                                        this.own().in_java(&n);
                                        this.later.add(n.clone());
                                    })
                                }, &Any::of(me(self)));
                            }
                            _ => {
                                Log::error(&cat!(if what == 8 { s!("the mesh of chunk ") } else { s!("the far land at ") }, cx, " ", cz,
                                    " could not be built"), &Ex::NULL);
                            }
                        }
                    }
                }
            }
        }
    }
    /// For tests without a renderer: takes over the chunks that Rust has now.
    pub fn known(&self, x: f64, z: f64, r: i32) {
        self.chunks.clear();
        self.last.set(Ref::NULL);
        let cx: i32 = x.floor() as i32 >> 5;
        let cz: i32 = z.floor() as i32 >> 5;
        for a in cx - r..=cx + r {
            for b in cz - r..=cz + r {
                let c: Ref<Chunk> = self.S.chunk(a, b);
                if !c.is_null() { self.chunks.put_quiet(Chunk::key(a, b), c.clone()); }
            }
        }
    }
    /// The same as below when Rust keeps the chunks: it says what to do, and this hands meshes to the renderer.
    pub fn stream(&self, x: f64, z: f64, upload_bytes: i64) {
        self.S.ready(&self.shared);
        {
            let mut c: Ref<Chunk> = Default::default();
            while !({ c = self.later.poll(); c.clone() }).is_null() { self.S.give(&c); }
        }
        if self.view.get() != self.R.q.view_chunks.get() { self.order(self.R.q.view_chunks.get()); }
        let cx: i32 = x.floor() as i32 >> 5;
        let cz: i32 = z.floor() as i32 >> 5;
        self.ccx.set(cx);
        self.ccz.set(cz);
        self.R.scene.peek().begin_frame(upload_bytes);
        self.heed(&self.S.update(x, z, self.view.get()));
        {
            let mut n: Ref<core::Next> = Default::default();
            'l4: while !({ n = self.S.next(); n.clone() }).is_null() {
                'c5: {
                    let lod: i32 = n.lod;
                    let size: i32 = if lod == 0 { Blocks::CS } else { 64_i32 << 2 * lod };
                    let X: i32 = n.x * size;
                    let Z: i32 = n.z * size;
                    let scale: i32 = if lod == 0 { 1024 } else if lod == 1 { 240 } else if lod == 2 { 60 } else { 15 };
                    let mut id: i32 = self.R.scene.peek().add(&n.m, X, 0, Z, scale as f32, lod);
                    let mut low: i32 = -1;
                    if id >= 0 && !n.m.deep.peek().is_null() && ({ low = self.R.scene.peek().force(n.m.deep.peek(), X, 0, Z, scale as f32, lod); low }) < 0 {
                        self.R.scene.peek().remove(id);
                        id = -1;
                    }
                    self.heed(&self.S.taken(id, low));
                    if id < 0 { break 'l4; }
                    if lod > 0 { break 'c5; }
                    let c: Ref<Chunk> = self.chunk(n.x, n.z);
                    if c.is_null() { break 'c5; }
                    c.obj.set(id);
                    c.lights.set(self.S.lights());
                    c.fixed.set(self.S.pieces());
                    if self.R.vox.has(c.cx.get(), c.cz.get()) && self.S.cells(&c) {
                        self.R.vox.light_3(c.cx.get(), c.cz.get(), &Core::bytes(c.light_at.get(), Blocks::VOX as i64 * 2));
                        self.R.vox.set_lights(c.cx.get(), c.cz.get(), c.lights.peek());
                    }
                }
            }
        }
        self.heed(&self.S.plan(x, z, self.R.q.far_tiles.get(), self.R.q.horizon.get()));
        let mut up: i32 = 0;
        for o in self.order.peek().slice() {
            if o[2] > 50 { break; }
            if o[0] < -4 || o[0] > 3 || o[1] < -4 || o[1] > 3 { continue; }
            let c: Ref<Chunk> = self.chunk(cx + o[0], cz + o[1]);
            if !c.is_null() && c.obj.get() >= 0 && !self.R.vox.has(c.cx.get(), c.cz.get()) && self.S.cells(&c) && c.light_at.get() != 0 {
                self.R.vox.upload_5(c.cx.get(), c.cz.get(), &Core::bytes(c.t_at.get(), Blocks::VOX as i64 * 2),
                    &(if Blocks::st().CUBIC.get() { Default::default() } else { Core::bytes(c.d_at.get(), Blocks::VOX as i64) }),
                    &Core::bytes(c.light_at.get(), Blocks::VOX as i64 * 2));
                self.R.vox.set_lights(c.cx.get(), c.cz.get(), c.lights.peek());
                if ({ up += 1; up }) >= (if o[2] <= 2 { 3 } else { 1 }) { break; }
            }
        }
        let n: Arr<i32> = self.S.counts(false);
        self.meshed.set(n[0]);
        self.loaded.set(n[1]);
    }
    pub fn update(&self, x: f64, z: f64, upload_bytes: i64) {
        if !self.S.is_null() {
            self.stream(x, z, upload_bytes);
            return;
        }
        self.cool_borders();
        if self.view.get() != self.R.q.view_chunks.get() { self.order(self.R.q.view_chunks.get()); }
        let cx: i32 = x.floor() as i32 >> 5;
        let cz: i32 = z.floor() as i32 >> 5;
        self.ccx.set(cx);
        self.ccz.set(cz);
        self.R.scene.peek().begin_frame(upload_bytes);
        self.loaded.set(self.chunks.size());
        self.thrift(cx, cz);
        // edits first, whole groups at once so no seam ever shows
        let mut d: Ref<Done> = Default::default();
        while !({ d = self.done.poll(); d.clone() }).is_null() {
            if d.group > 0 {
                self.held.compute_if_absent(d.group, |&k: &i32| {
                    let k = Some(k);
                    List::new()
                }).add(d.clone());
            } else { self.wait.add(d.clone()); }
        }
        {
            let it: Walk<Entry<i32, List<Ref<Done>>>> = Walk::of_entries(&self.held.entries());
            while it.has_next() {
                'c6: {
                    let e: Entry<i32, List<Ref<Done>>> = it.next();
                    let want: Arr<i32> = self.groups.get(&e.get_key());
                    if want.is_null() || e.get_value().size() < want[0] { break 'c6; }
                    let mut ok: bool = true;
                    {
                        let i: Walk<Ref<Done>> = Walk::new(&e.get_value());
                        while i.has_next() {
                            if self.apply(&i.next()) { i.remove(); } else {
                                ok = false;
                                break;
                            }
                        }
                    }
                    if ok {
                        self.groups.remove(&e.get_key());
                        it.remove();
                    } else { want.set(0, e.get_value().size()); }
                }
            }
        }
        while !self.wait.is_empty() && self.apply(&self.wait.peek()) { self.wait.poll(); }
        let mut t: Ref<Tile> = Default::default();
        while !({ t = self.tiles.poll(); t.clone() }).is_null() { self.tile_wait.add(t.clone()); }
        while !self.tile_wait.is_empty() {
            t = self.tile_wait.peek();
            if !self.tile_obj.contains_key(&t.key) {
                self.tile_wait.poll();
                continue;
            }
            let id: i32 = self.R.scene.peek().add(&t.m, t.x, 0, t.z, (if t.lod == 1 { 240 } else if t.lod == 2 { 60 } else { 15 }) as f32, t.lod);
            if id < 0 { break; }
            self.tile_obj.put_quiet(t.key, id);
            if t.lod == 1 { self.bit(t.x >> 8, t.z >> 8, 2, true); }
            if t.lod == 2 { self.bit(t.x >> 10, t.z >> 10, 4, true); }
            self.tile_wait.poll();
        }
        let back: i32 = self.wait.size() + self.done.size();
        let lim_g: i32 = if back > 60 { 0 } else { self.jobs.threads.get() * 4 };
        let lim_m: i32 = max(0, self.jobs.threads.get() * 3 - back);
        for o in self.order.get().iter() {
            let a: i32 = cx + o[0];
            let b: i32 = cz + o[1];
            let k: i64 = Chunk::key(a, b);
            let mut c: Ref<Chunk> = self.chunks.get(&k);
            if c.is_null() {
                if self.in_gen.get() >= lim_g { break; }
                c = Chunk::new(a, b);
                self.chunks.put_quiet(k, c.clone());
                self.generate(&c, 10 + o[2]);
            } else if c.state.get() == Chunk::READY && o[2] <= self.view.get() * self.view.get() && (c.job_version.get() != c.version.get()
                || !c.job_deep.get() && o[2] <= World::DEEP * World::DEEP) && self.in_mesh.get() < lim_m { self.mesh(&c, 8 + o[2], 0); }
        }
        let mut up: i32 = 0;
        for o in self.order.peek().slice() {
            if o[2] > 50 { break; }
            if o[0] < -4 || o[0] > 3 || o[1] < -4 || o[1] > 3 { continue; }
            let c: Ref<Chunk> = self.chunk(cx + o[0], cz + o[1]);
            if !c.is_null() && c.obj.get() >= 0 && !c.light().is_null() && !self.R.vox.has(c.cx.get(), c.cz.get()) {
                self.R.vox.upload(c.cx.get(), c.cz.get(), &c.t(), &(if Blocks::st().CUBIC.get() { Arr::NULL } else { c.d() }), &c.light());
                self.R.vox.set_lights(c.cx.get(), c.cz.get(), c.lights.peek());
                if ({ up += 1; up }) >= (if o[2] <= 2 { 3 } else { 1 }) { break; }
            }
        }
        if cx != self.scx.get() || cz != self.scz.get() {
            self.scx.set(cx);
            self.scz.set(cz);
            let keep: i32 = (self.view.get() + 3) * (self.view.get() + 3);
            for c in self.chunks.values().iter() {
                let dx: i32 = c.cx.get() - cx;
                let dz: i32 = c.cz.get() - cz;
                if dx * dx + dz * dz > (World::DEEP + 2) * (World::DEEP + 2) { self.drop_deep(&c); }
                if dx * dx + dz * dz > keep && c.state.get() != Chunk::GENERATING {
                    if c.obj.get() >= 0 {
                        self.R.scene.peek().remove(c.obj.get());
                        c.obj.set(-1);
                        self.bit(c.cx.get(), c.cz.get(), 1, false);
                        self.meshed.sub(1);
                    }
                    self.R.vox.drop_lights(c.cx.get(), c.cz.get());
                    self.chunks.remove(&Chunk::key(c.cx.get(), c.cz.get()));
                    if self.last.get() == c { self.last.set(Ref::NULL); }
                }
            }
            self.far(x, z);
        }
        self.pump();
    }
    pub fn pump(&self) {
        let mut n: i32 = 0;
        while n < self.todo.size() && self.flying.get() + self.tiles.size() + self.tile_wait.size() < 40 {
            let f: Ref<Far> = self.todo.get(rt::num::inc(&mut n));
            if !self.tile_obj.contains_key(&f.key) { continue; }
            (self.flying.step(1) + 1);
            self.jobs.submit_3(f.prio, &f.r, &Any::of(me(self)));
        }
        if n > 0 { self.todo.drop_range(0, n); }
    }
    pub fn far(&self, x: f64, z: f64) {
        let want: Set<i64> = Set::new();
        let fr: i32 = self.R.q.far_tiles.get();
        for lod in 1..=3 {
            let size: i32 = if lod == 1 { 256 } else if lod == 2 { 1024 } else { 4096 };
            let r: i32 = if lod == 1 { 5 } else if lod == 2 { fr } else { self.R.q.horizon.get() };
            let tx: i32 = (x / size as f64).floor() as i32;
            let tz: i32 = (z / size as f64).floor() as i32;
            for dz in -r..=r {
                for dx in -r..=r {
                    if (dx * dx + dz * dz) as f64 > (r as f64 + 0.5) * (r as f64 + 0.5) { continue; }
                    let X: i32 = (tx + dx) * size;
                    let Z: i32 = (tz + dz) * size;
                    let L: i32 = lod;
                    let k: i64 = (lod as i64) << 60 | ((tx + dx & 0x3fffff) as i64) << 24 | (tz + dz & 0xffffff) as i64;
                    want.add(k);
                    if self.tile_obj.contains_key(&k) { continue; }
                    self.tile_obj.put_quiet(k, -1);
                    self.todo.add(Far::new(40 + (dx * dx + dz * dz) * (if lod == 1 { 4 } else if lod == 2 { 10 } else { 20 }), k, &{
                        let this = me(self);
                        fun!(move || {
                            {
                                let end = attempt(|| -> Flow<()> {
                                    if this.closed.get() { return Flow::Return(()); }
                                    let me: Ref<Mesher> = this.mesher();
                                    {
                                        let end = attempt(|| -> Flow<()> {
                                            this.tiles.add(Tile::new(k, &me.lod(X, Z, if L == 1 { 4 } else if L == 2 { 16 } else { 64 }, 64, L == 1), L, X, Z));
                                            #[allow(unreachable_code)] Flow::On
                                        });
                                        this.free(&me);
                                        match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                                    }
                                    #[allow(unreachable_code)] Flow::On
                                });
                                (this.flying.step(-1) - 1);
                                match end {
                                    Ok(Flow::On) => {}
                                    Ok(Flow::Return(_)) => { return; }
                                    #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                                    Err(e) => e.throw(),
                                }
                            }
                        })
                    }));
                }
            }
        }
        self.todo.sort(rt::list::by_int(|a0: &Ref<Far>| a0.prio));
        // the nearest first
        {
            let it: Walk<Entry<i64, i32>> = Walk::of_entries(&self.tile_obj.entries());
            while it.has_next() {
                'c7: {
                    let e: Entry<i64, i32> = it.next();
                    if want.contains(&e.get_key()) { break 'c7; }
                    let id: i32 = e.get_value();
                    if id >= 0 { self.R.scene.peek().remove(id); }
                    if ((e.get_key() as u64 >> 60) as i64) < 3 {
                        let tx: i32 = (e.get_key() << 18 >> 42) as i32;
                        let tz: i32 = (e.get_key() << 40 >> 40) as i32;
                        self.bit(tx, tz, if (e.get_key() as u64 >> 60) as i64 == 1 { 2 } else { 4 }, false);
                    }
                    it.remove();
                }
            }
        }
    }
    /// The renderer's geometry memory was rebuilt (view distance changed): queue everything again.
    pub fn remesh_all(&self) {
        self.R.mask.fill(0_i8);
        self.R.mask_dirty.set(true);
        self.meshed.set(0);
        if !self.S.is_null() { self.S.again(); }
        for c in self.chunks.values().iter() {
            c.obj.set(c.deep_obj.put(-1));
            c.deep.set(c.job_deep.put(false));
            c.job_version.set(-1);
            c.meshed_version.set(-1);
        }
        self.tile_obj.clear();
        self.todo.clear();
        self.wait.clear();
        self.tile_wait.clear();
        self.held.clear();
        self.groups.clear();
        self.scx.set(1_i32 << 30);
    }
    /// Shows the ground as blocks or as a smooth surface. Call it before the renderer's scene is made anew and everything is meshed again.
    pub fn look(&self, blocks: bool) {
        Blocks::look(blocks);
        self.R.vox.palette(&World::palette());
        self.R.blocky.set(blocks);
        for c in self.chunks.values().iter() { self.R.vox.forget(c.cx.get(), c.cz.get()); }
    }
    pub fn settled(&self) -> bool {
        if !self.S.is_null() { return self.S.counts(true)[2] != 0 && self.later.is_empty() && self.jobs.pending() == 0; }
        self.in_gen.get() == 0 && self.in_mesh.get() == 0 && self.done.is_empty() && self.wait.is_empty() && self.tile_wait.is_empty() && self.tiles.is_empty()
            && self.todo.is_empty() && self.flying.get() == 0 && self.jobs.pending() == 0 && self.meshed.get() > 0
    }
    pub fn all(&self) -> List<Ref<Chunk>> { self.chunks.values() }
    /// Stops all work for this world and lets go of everything big, even if somebody still knows the world.
    pub fn close(&self) {
        self.closed.set(true);
        if !self.S.is_null() { self.S.close(); }
        self.jobs.drop_(&Any::of(me(self)));
        self.chunks.clear();
        self.idle.clear();
        if !World::st().OWN.get().is_null() && World::st().OWN.get().S == self.shared { World::st().OWN.remove(); }
        self.jobs.each(&fun!(move || { World::st().OWN.remove(); }));
    }
    /// What differs from the generated world, by chunk and cell: voxel | density << 16.
    pub fn edits(&self) -> Map<i64, Map<i32, i32>> {
        if !self.S.is_null() { return self.S.changes(); }
        let m: Map<i64, Map<i32, i32>> = Map::new();
        self.edits.for_each(|&k: &i64, e: &Map<i32, i32>| {
            let k = Some(k);
            m.put(k.unwrap_or_else(|| rt::shared::null()), e.copy());
        });
        m
    }
    /// Chunks somebody has changed.
    pub fn edited(&self) -> Set<i64> { if !self.S.is_null() { self.S.changed() } else { Set::copy(&self.edits.keys()) } }
    pub fn save(&self, f: &Path) {
        if !self.S.is_null() {
            self.library.set(self.S.save(f, self.shared.seed.get()));
            return;
        }
        self.library.set(false);
        let t: Path = f.resolve_sibling(&cat!(f.get_file_name(), ".tmp"));
        {
            let end = attempt(|| -> Flow<()> {
                let o: Output = Output::create(&t).packed();
                let end = attempt(|| -> Flow<()> {
                    o.write_int(0x48504b31);
                    o.write_int(self.shared.seed.get());
                    o.write_int(self.edits.size());
                    for e in self.edits.entries().iter() {
                        {
                            let _in = rt::threads::lock_of(e.get_value().ref_id()).enter(); o.write_long(e.get_key());
                            o.write_int(e.get_value().size());
                            for q in e.get_value().entries().iter() {
                                o.write_int(q.get_key());
                                o.write_int(q.get_value());
                                self.library.set(self.library.get() | Blocks::lib(q.get_value()));
                            }
                        }
                    }
                    #[allow(unreachable_code)] Flow::On
                });
                o.close();
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                #[allow(unreachable_code)] Flow::On
            });
            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
        }
        Files::replace(&t, f);
    }
    pub fn load(&self, f: &Path) {
        if !self.S.is_null() {
            self.S.load(f, self.shared.seed.get());
            return;
        }
        {
            let end = attempt(|| -> Flow<()> {
                let i: Input = Input::open(f).unpacked();
                let end = attempt(|| -> Flow<()> {
                    if i.read_int() != 0x48504b31 { Ex::text(ExKind::Io, &s!("not a Hollowpeak world")).throw(); }
                    if i.read_int() != self.shared.seed.get() { Ex::text(ExKind::Io, &s!("Mismatched terrain and player seeds")).throw(); }
                    let n: i32 = i.read_int();
                    for k in 0..n {
                        let key: i64 = i.read_long();
                        let m: i32 = i.read_int();
                        let e: Map<i32, i32> = Map::with_room(m * 2);
                        for q in 0..m { e.put_quiet(i.read_int(), i.read_int()); }
                        self.edits.put_quiet(key, e.clone());
                    }
                    #[allow(unreachable_code)] Flow::On
                });
                i.close();
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                #[allow(unreachable_code)] Flow::On
            });
            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
        }
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Done {
    pub c: Ref<Chunk>,
    pub m: Ref<MeshData>,
    pub version: i32,
    pub lights: Arr<i32>,
    pub group: i32,
    pub deep: bool,
}
impl rt::Obj for Done {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 438, name: "hp.World$Done", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.c, to);
        rt::cycles::see(&self.m, to);
        rt::cycles::see(&self.lights, to);
    }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.c, &o.c) && rt::Key::same(&self.m, &o.m) && rt::Key::same(&self.version, &o.version) && rt::Key::same(&self.lights, &o.lights)
            && rt::Key::same(&self.group, &o.group) && rt::Key::same(&self.deep, &o.deep))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.c)), rt::Key::hash(&self.m)),
            rt::Key::hash(&self.version)), rt::Key::hash(&self.lights)), rt::Key::hash(&self.group)), rt::Key::hash(&self.deep)))
    }
}
#[allow(dead_code)]
impl Done {
    pub fn new(c: &Ref<Chunk>, m: &Ref<MeshData>, version: i32, lights: &Arr<i32>, group: i32, deep: bool) -> Ref<Done> {
        Ref::new(Done { c: c.clone(), m: m.clone(), version, lights: lights.clone(), group, deep })
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Tile {
    pub key: i64,
    pub m: Ref<MeshData>,
    pub lod: i32,
    pub x: i32,
    pub z: i32,
}
impl rt::Obj for Tile {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 439, name: "hp.World$Tile", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.m, to); }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.key, &o.key) && rt::Key::same(&self.m, &o.m) && rt::Key::same(&self.lod, &o.lod) && rt::Key::same(&self.x, &o.x)
            && rt::Key::same(&self.z, &o.z))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.key)), rt::Key::hash(&self.m)), rt::Key::hash(&self.lod)),
            rt::Key::hash(&self.x)), rt::Key::hash(&self.z)))
    }
}
#[allow(dead_code)]
impl Tile {
    pub fn new(key: i64, m: &Ref<MeshData>, lod: i32, x: i32, z: i32) -> Ref<Tile> { Ref::new(Tile { key, m: m.clone(), lod, x, z }) }
}

#[derive(Default)]
#[repr(C)]
pub struct Cold {
    pub c: Ref<Chunk>,
    pub z: Arr<i8>,
    pub version: i32,
}
impl rt::Obj for Cold {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 440, name: "hp.World$Cold", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.c, to);
        rt::cycles::see(&self.z, to);
    }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.c, &o.c) && rt::Key::same(&self.z, &o.z) && rt::Key::same(&self.version, &o.version))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.c)), rt::Key::hash(&self.z)), rt::Key::hash(&self.version)))
    }
}
#[allow(dead_code)]
impl Cold {
    pub fn new(c: &Ref<Chunk>, z: &Arr<i8>, version: i32) -> Ref<Cold> { Ref::new(Cold { c: c.clone(), z: z.clone(), version }) }
}

/// Far land is built bit by bit, never more than the graphics card can take over soon.
#[derive(Default)]
#[repr(C)]
pub struct Far {
    pub prio: i32,
    pub key: i64,
    pub r: Fun<dyn Fn()>,
}
impl rt::Obj for Far {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 441, name: "hp.World$Far", above: &[] };
}
#[allow(dead_code)]
impl Far {
    pub fn new(prio: i32, key: i64, r: &Fun<dyn Fn()>) -> Ref<Far> { Ref::new(Far { prio, key, r: r.clone() }) }
}

