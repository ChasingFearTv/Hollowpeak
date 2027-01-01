//! Turns the blocks of a chunk into geometry: Mesher.mesh. Natural ground becomes blocks or a smooth surface, building blocks
//! keep crisp shapes, and plants, leaves, grass, water and crystals are added on top.
//! A region is the chunk with 16 blocks around it: 64 by 64 columns of 512. A place in it is y + 512 * (x + 64 * z).
use super::cube::{Cube, CubeRegion, cube};
use super::light::{self, Light, Tables};
use super::mesh_stage::{C, H, LIGHT, REGION, RS, WINDOW};
use super::noise::Noise;
use super::rules::{Rules, library};
use super::writer::*;
use super::{ground, mesh_detail, mesh_finish, mesh_stage, water_mesh};

const P: usize = 16;
const CS: usize = 32;
const RZ: usize = RS * H;
const SEEN: usize = REGION - 1;
/// Neighbours of a place: +x -x +y -y +z -z.
const N6: [isize; 6] = [H as isize, -(H as isize), 1, -1, RZ as isize, -(RZ as isize)];
const DX8: [i32; 9] = [0, 1, -1, 0, 0, 1, 1, -1, -1];
const DZ8: [i32; 9] = [0, 0, 0, 1, -1, 1, -1, 1, -1];

// kinds of blocks
const SMOOTH: u8 = 1;
const FLUID: u8 = 2;
const TRUNK: u8 = 3;
const LEAF: u8 = 4;
const PLANT: u8 = 5;
const CUBE: u8 = 6;
const FIX: u8 = 7;
// blocks
const GRASS: usize = 1;
const STONE: usize = 3;
const SNOW: usize = 5;
const SLATE: usize = 8;
const COAL: usize = 12;
const WATER_: usize = 30;
const LAVA: usize = 31;
const T_OAK: usize = 32;
const CACTUS: usize = 38;
const L_PINE: usize = 42;
const L_AUTUMN: usize = 43;
const L_CHERRY: usize = 44;
const L_ANCIENT: usize = 47;
const TORCH: usize = 75;
const LANTERN: usize = 76;
const DOOR: usize = 77;
const GLASS: usize = 99;
const BENCH: usize = 108;
const CHEST: usize = 110;
const BED: usize = 111;
const PROPS: usize = 128;
const TABLE: usize = 131;
const SIGN: usize = 140;
// texture layers
const X_CACTUS: u32 = 25;
const X_P_OAK: u32 = 26;
const X_BENCH_TOP: u32 = 43;
const X_BENCH_SIDE: u32 = 44;
pub const X_LEAF: u32 = 61;
pub const X_NEEDLE: u32 = 62;
pub const X_BLOSSOM: u32 = 63;
const X_TALLGRASS: u32 = 64;
const X_FL_RED: u32 = 65;
const X_REED: u32 = 69;
const X_FERN: u32 = 70;
const X_DEADBUSH: u32 = 71;
const X_FROND: u32 = 72;
const X_SAPLING: u32 = 73;
const X_LILY: u32 = 74;
const X_DOOR_LO: u32 = 75;
const X_DOOR_HI: u32 = 76;
const X_LADDER: u32 = 77;
const X_MOONBLOOM: u32 = 78;
const X_HEATHER: u32 = 79;
const X_LEAFB: u32 = 80;
const X_NEEDLEB: u32 = 81;
const X_BLOSSOMB: u32 = 82;
const BARK: [u32; 7] = [18, 19, 20, 21, 22, 18, X_CACTUS];
const THICK: [f64; 7] = [0.34, 0.24, 0.3, 0.21, 0.32, 0.56, 0.36];
// shapes
const S_SLAB: usize = 1;
const S_SLOPE: usize = 7;
const S_PANEL_X: usize = 12;
const S_PANEL_Z: usize = 13;
const S_FENCE: usize = 14;
const S_CORNER: usize = 19;
const S_VALLEY: usize = 23;
/// Shapes up to here are boxes, those behind it lists of faces.
const S_COUNT: usize = 27;
const S_ROUND: usize = 96;
const S_DOME: usize = 106;
const S_BALL: usize = 107;
const S_END: usize = 108;
/// Glass in a window, see Blocks.WINDOW.
const WINDOW_GLASS: u32 = 7;
const WHITE: u32 = 0xffffff;
const DOORS: [[f32; 6]; 4] = [[0., 0., 0., 0.16, 1., 1.], [0.84, 0., 0., 1., 1., 1.], [0., 0., 0., 1., 1., 0.16], [0., 0., 0.84, 1., 1., 1.]];
const BED_BOX: [f32; 6] = [0., 0., 0., 1., 0.55, 1.];
const CHEST_BOX: [f32; 6] = [0.06, 0., 0.06, 0.94, 0.86, 0.94];
/// Times to turn a furnishing for each side it can look to.
const TURNS: [usize; 4] = [1, 3, 2, 0];
/// Numbers of a waterfall.
const FALL: usize = 8;
/// Lamplight reaches 15 blocks up, and nothing else looks further.
const MARGIN: usize = 20;

fn room<T: Copy + Default, const N: usize>() -> Box<[T; N]> {
    vec![T::default(); N].into_boxed_slice().try_into().ok().unwrap()
}

/// The region a mesh is made from.
struct Area {
    r: Box<[u16; REGION]>,
    rd: Box<[i8; REGION]>,
    sky: Box<[u8; REGION]>,
    warm: Box<[u8; REGION]>,
    cool: Box<[u8; REGION]>,
    top: Box<[i32; RS * RS]>,
    low: Box<[i32; RS * RS]>,
    tints: Vec<u8>,
    /// by column: level of open water (0 is dry), its current and white water
    water: [Vec<f32>; 4],
    bio: [u8; CS * CS],
    falls: Vec<f32>,
    /// Height below which everything lies that a mesh depends on: the highest block or water of the region and a margin for light.
    /// Three quarters of a chunk are empty sky, and moving them through memory cost more than all the rest.
    lid: usize,
}

/// What Java asks for in one go: everything here belongs to one worker thread at a time.
pub struct Mesher {
    area: Area,
    pub w: Writer,
    ed: Box<[f32; WINDOW]>,
    vi: Vec<i32>,
    ids: Vec<i32>,
    spots: Vec<f64>,
    surfaces: Vec<f64>,
    patches: Vec<u32>,
    maps: Vec<u32>,
    pub done: Finished,
}
/// A finished mesh: what daylight reaches, and the rest.
#[derive(Default)]
pub struct Finished {
    pub day: [Vec<u32>; 2],
    pub deep: [Vec<u32>; 2],
    pub grass: Vec<u32>,
    pub leaves: Vec<u32>,
    pub light: Vec<u16>,
    /// the light goes up to this height
    pub lid: usize,
    /// solid indices of the lit part, cut-out, water, panes, panes in water, lowest and highest point of both parts, highest leaf
    pub counts: [i32; 10],
}

impl Mesher {
    pub fn new() -> Mesher {
        Mesher {
            area: Area { r: room(), rd: room(), sky: room(), warm: room(), cool: room(), top: room(), low: room(), tints: vec![0; 9 * 3 * CS * CS], water: std::array::from_fn(|_| vec![0.; RS * RS]), bio: [0; CS * CS], falls: Vec::new(), lid: 0 },
            w: Writer::default(),
            ed: room(),
            vi: vec![-1; C * C * H],
            ids: vec![0; 1 << 14],
            spots: vec![0.; 6 << 14],
            surfaces: vec![0.; water_mesh::SURFACE_WORDS],
            patches: Vec::new(),
            maps: Vec::new(),
            done: Finished { light: vec![0; LIGHT], ..Default::default() },
        }
    }
    /// Raises the lid over the highest block and water of a chunk. All nine come before the first tile.
    pub fn cover(&mut self, blocks: &[u16], level: &[i16]) {
        let mut lid = self.area.lid;
        for col in blocks.chunks_exact(H) {
            // from the first place that would be too close to the lid
            let low = lid.saturating_sub(MARGIN);
            let top = light::highest(&col[low..]);
            if top >= 0 {
                lid = (low + top as usize + 1 + MARGIN).min(H);
            }
        }
        let water = level.iter().max().map_or(0, |&l| l.max(0) as usize / 64 + 1);
        self.area.lid = lid.max((water + MARGIN).min(H));
    }
    /// Copies the part of a chunk that lies in the region. Chunk 4 of 9 is the one the mesh is for.
    pub fn tile(&mut self, k: usize, blocks: &[u16], density: &[i8], tint: &[u8], level: &[i16], flow: [&[i8]; 2], foam: &[u8]) -> bool {
        let a = &mut self.area;
        let part = |k: usize| [(16, 0, 16), (0, 16, 32), (0, 48, 16)][k];
        let ((x0, dx, xn), (z0, dz, zn)) = (part(k % 3), part(k / 3));
        for z in 0..zn {
            let (s, d) = (H * (x0 + CS * (z0 + z)), H * (dx + RS * (dz + z)));
            for x in 0..xn {
                let (s, d) = (s + H * x, d + H * x);
                a.r[d..d + a.lid].copy_from_slice(&blocks[s..s + a.lid]);
                a.rd[d..d + a.lid].copy_from_slice(&density[s..s + a.lid]);
            }
        }
        let n = 3 * CS * CS;
        a.tints[k * n..(k + 1) * n].copy_from_slice(tint);
        mesh_detail::water_tile(k, blocks, level, flow[0], flow[1], foam, a.water.each_mut().map(Vec::as_mut_slice))
    }
    pub fn start(&mut self, bio: &[u8], falls: &[f32]) {
        self.area.bio.copy_from_slice(bio);
        self.area.falls.clear();
        self.area.falls.extend_from_slice(falls);
        let up = falls.chunks_exact(FALL).fold(0., |a: f32, f| a.max(f[5]));
        self.area.lid = (up as usize + 1 + MARGIN).min(H);
    }
    /// Builds the mesh of chunk (cx, cz). deep: with everything that lies in the dark, which only matters near the camera.
    pub fn mesh(&mut self, t: &Rules, n: &Noise, cx: i32, cz: i32, cubic: bool, deep: bool) -> bool {
        let Mesher { area: a, w, ed, vi, ids, spots, surfaces, patches, maps, done } = self;
        fn signed<const N: usize>(a: &mut [u8; N]) -> &mut [i8; N] {
            // the same bytes, seen with a sign
            unsafe { &mut *std::ptr::from_mut(a).cast() }
        }
        light::light(&a.r, &Tables { solid: &t.solid, fade: &t.fade, warm: &t.warm, cool: &t.cool }, a.lid, Light { sky: signed(&mut a.sky), warm: signed(&mut a.warm), cool: signed(&mut a.cool), top: &mut a.top, low: &mut a.low });
        let mut highest = 0;
        for z in P - 1..=P + CS {
            for x in P - 1..=P + CS {
                highest = highest.max(a.top[x + z * RS]);
            }
        }
        let highest = (highest + 2).min(H as i32 - 2) as usize;
        mesh_stage::packed_light(&a.r[..], &t.solid[..], &a.sky[..], &a.warm[..], &a.cool[..], &a.top[..], a.lid, &mut done.light);
        done.lid = a.lid;

        let mut wet = [0; H];
        if !water_mesh::prepare(cubic, &a.r[..], &a.rd[..], &t.kind[..], &a.top[..], a.water.each_ref().map(Vec::as_slice), surfaces, &mut wet) {
            return false;
        }
        w.begin();
        patches.clear();
        if !cubic {
            mesh_stage::density_window(&a.r[..], &a.rd[..], &t.kind[..], &t.full[..], highest, &mut ed[..]);
            let found = loop {
                match mesh_stage::surface_vertices(&a.r[..], &a.rd[..], &t.kind[..], &ed[..], highest, ids, spots) {
                    Some(n) => break n,
                    None => {
                        let more = ids.len() * 2;
                        ids.resize(more, 0);
                        spots.resize(more * 6, 0.);
                    }
                }
            };
            let region = ground::Region { r: &a.r[..], kind: &t.kind[..], full: &t.full[..], op: &t.solid[..], light: [&a.sky[..], &a.warm[..], &a.cool[..]], tints: &a.tints, mat: &t.ground, ed: &ed[..] };
            ground::ground(&region, &ids[..found], spots, vi, w, patches);
        }
        let winter = a.bio.map(|b| i8::from(b == 7 || b == 29));
        let mut job = Job { a, t, n, w, patches, cubic, shallow: !deep, ox: cx.wrapping_mul(32), oz: cz.wrapping_mul(32), winter, panes: 0, wet_panes: 0 };
        job.objects(surfaces, &wet);
        for f in a.falls.chunks_exact(FALL) {
            job.fall(f);
        }
        if !deep {
            job.plugs();
        }
        let (panes, wet_panes) = (job.panes, job.wet_panes);
        if !mesh_detail::shuffle_leaves(cx, cz, &mut w.l) {
            return false;
        }
        done.grass.resize(patches.len() * 14, 0);
        let Some(tufts) = mesh_detail::grass(cx, cz, cubic, &w.v, &w.vf, patches, &mut done.grass) else { return false };
        done.grass.truncate(tufts);

        // what daylight reaches, and the rest
        maps.resize(w.v.len() / 7 * 2, 0);
        let lists = w.lists.each_ref().map(Vec::as_slice);
        let Some(k) = mesh_finish::plan(!deep, &w.v, lists, maps) else { return false };
        let n = k.map(|x| x as usize);
        let ([dv, di], [ev, ei]) = (&mut done.day, &mut done.deep);
        dv.resize(n[0] * 7, 0);
        di.resize(n[1] + lists[1].len() + lists[2].len(), 0);
        ev.resize(n[2] * 7, 0);
        ei.resize(n[3], 0);
        if !mesh_finish::emit(!deep, &w.v, lists, maps, k, [dv, ev], [di, ei]) {
            return false;
        }
        done.measure(w, [k[1] as i32, lists[1].len() as i32, lists[2].len() as i32], panes, wet_panes);
        true
    }
    /// Finishes a mesh that daylight reaches everywhere.
    pub fn plain(&mut self) {
        let Mesher { w, done, .. } = self;
        std::mem::swap(&mut done.day[0], &mut w.v);
        done.day[1] = w.lists.concat();
        done.deep = Default::default();
        done.grass.clear();
        done.lid = 0;
        done.measure(w, w.lists.each_ref().map(|l| l.len() as i32), 0, 0);
    }
}

impl Finished {
    /// Takes the leaves, and notes what the lists hold and how high everything reaches.
    fn measure(&mut self, w: &mut Writer, [solid, cut, water]: [i32; 3], panes: i32, wet_panes: i32) {
        std::mem::swap(&mut self.leaves, &mut w.l);
        let span = |v: &[u32]| v.chunks_exact(7).fold((0xffff, 0), |(lo, hi), p| ((p[0] >> 16).min(lo), (p[0] >> 16).max(hi)));
        let (day, dark) = (span(&self.day[0]), span(&self.deep[0]));
        let leaf = self.leaves.chunks_exact(5).map(|l| (l[0] >> 16) as i32).max().unwrap_or(-1);
        self.counts = [solid, cut, water, panes, wet_panes, day.0 as i32, day.1 as i32, dark.0 as i32, dark.1 as i32, leaf];
    }
}

/// The colour of leaves of a kind at a place.
pub fn leaf_color(t: &Rules, noise: &Noise, id: usize, x: i32, z: i32, y: i32) -> u32 {
    let c = t.leaf[id];
    let [mut r, mut g, mut b] = [c >> 16 & 255, c >> 8 & 255, c & 255].map(f64::from);
    let t = noise.n2(x as f64 * 0.055 + 3., z as f64 * 0.055);
    if id == L_AUTUMN {
        let k = clamp(t * 0.9 + 0.5, 0., 1.);
        r = 238. - 20. * k;
        g = 178. - 104. * k;
        b = 50. - 12. * k;
    } else if id == L_CHERRY {
        let k = clamp(t * 0.8 + 0.5, 0., 1.);
        r = 255. - 10. * k;
        g = 204. - 62. * k;
        b = 222. - 36. * k;
    } else if id == L_ANCIENT {
        let k = clamp(t + 0.5 + (y & 7) as f64 * 0.03, 0., 1.);
        r = 40. + 60. * k;
        g = 178. + 30. * k;
        b = 170. - 70. * k;
    } else {
        r += t * 26.;
        g += t * 10.;
    }
    let m = 0.92 + noise.hash(x, z, y) * 0.16;
    rgb(r * m, g * m, b * m)
}
pub fn snowy(color: u32, amount: f64) -> u32 {
    mix(color, rgb(235., 246., 255.), amount)
}
fn clamp(v: f64, a: f64, b: f64) -> f64 {
    if v < a { a } else if v > b { b } else { v }
}
/// A number of its own for every block of the world, never 0.
fn seed(x: i32, y: i32, z: i32) -> u32 {
    let (x, y, z) = (x as u32, y as u32, z as u32);
    let mut h = x.wrapping_mul(0x2c1b3c6d) ^ y.wrapping_mul(0x297a2d39) ^ z.wrapping_mul(0x5f356495);
    h = (h ^ h >> 15).wrapping_mul(0x2c1b3c6d);
    h = (h ^ h >> 12).wrapping_mul(0x297a2d39);
    h ^ h >> 15 | 1
}
/// Rounds down.
fn down(x: f64) -> i32 {
    let i = x as i32;
    i - i32::from((i as f64) > x)
}
/// Turns a point of the cell from "looks to +z" to the given side.
fn turn(side: usize, p: &mut [f64]) {
    for _ in 0..TURNS[side] {
        let (x, z) = (p[0] - 0.5, p[2] - 0.5);
        p[0] = 0.5 - z;
        p[2] = 0.5 + x;
    }
}
fn turn_dir(side: usize, p: &mut [f64]) {
    for _ in 0..TURNS[side] {
        let (x, z) = (p[0], p[2]);
        p[0] = -z;
        p[2] = x;
    }
}

/// One block: its place in the chunk and in the region.
#[derive(Clone, Copy)]
struct Spot {
    x: i32,
    y: i32,
    z: i32,
    i: usize,
    /// foot of its column
    rb: usize,
    wx: i32,
    wz: i32,
}
/// How the pieces of a building block look.
#[derive(Clone, Copy)]
struct Look {
    f: [u32; 3],
    col: u32,
    flag: u32,
    em: f64,
}

struct Job<'a> {
    a: &'a Area,
    t: &'a Rules,
    n: &'a Noise,
    w: &'a mut Writer,
    patches: &'a mut Vec<u32>,
    cubic: bool,
    shallow: bool,
    /// corner of the chunk in the world
    ox: i32,
    oz: i32,
    /// by column: 1 snow lies on leaves, 0 not known yet, -1 none
    winter: [i8; CS * CS],
    panes: i32,
    wet_panes: i32,
}

#[allow(clippy::too_many_arguments)]
impl Job<'_> {
    fn b(&self, i: usize) -> usize {
        self.a.r[i & SEEN] as usize
    }
    fn near(&self, i: usize, f: usize) -> usize {
        self.b(i.wrapping_add_signed(N6[f]))
    }
    fn kind(&self, i: usize) -> u8 {
        self.t.kind[self.b(i)]
    }
    fn solid(&self, i: usize) -> bool {
        self.t.solid[self.b(i)] != 0
    }
    fn beside(&self, i: usize, q: usize) -> usize {
        i.wrapping_add_signed(DX8[q] as isize * N6[0] + DZ8[q] as isize * N6[4])
    }
    /// Averages the light of the open blocks around a point.
    fn light_at(&mut self, x: f64, y: f64, z: f64) {
        let (x0, y0, z0) = (down(x + 16. - 0.5), down(y - 0.5), down(z + 16. - 0.5));
        let (mut s, mut w, mut c, mut n) = (0u32, 0u32, 0u32, 0u32);
        for k in 0..8 {
            let yy = y0 + (k >> 1 & 1);
            if !(0..H as i32).contains(&yy) {
                continue;
            }
            let i = yy as usize + H * (x0 + (k & 1) + RS as i32 * (z0 + (k >> 2))) as usize & SEEN;
            if !self.solid(i) {
                s += self.a.sky[i] as u32;
                w += self.a.warm[i] as u32;
                c += self.a.cool[i] as u32;
                n += 1;
            }
        }
        let q = if n > 0 { 1. / (n * 15) as f64 } else { 0. };
        self.w.ls = s as f64 * q;
        self.w.lw = w as f64 * q;
        self.w.lc = c as f64 * q;
    }
    fn dn(&self, i: usize) -> f64 {
        let d = self.a.rd[i & SEEN];
        f64::from(if self.kind(i) == SMOOTH { d.max(1) } else { d.clamp(-127, -1) })
    }
    /// Height of the smooth ground just under block y of a column.
    fn ground_y(&self, rb: usize, y: i32) -> f64 {
        if self.cubic {
            return y as f64;
        }
        let (d1, d0) = (self.dn(rb + y as usize - 1), self.dn(rb + y as usize));
        if d1 <= 0. || d0 > 0. { y as f64 } else { y as f64 - 0.5 + d1 / (d1 - d0) }
    }
    /// Colour of the grass in a column of the region.
    fn tint(&self, x: i32, z: i32) -> [f64; 3] {
        let (x, z) = ((x + 32) as usize, (z + 32) as usize);
        let t = (x / 32 + z / 32 * 3) * 3 * CS * CS + (x % 32 + z % 32 * CS) * 3;
        std::array::from_fn(|k| self.a.tints[t + k] as f64)
    }
    fn hash(&self, a: i32, b: i32, c: i32) -> f64 {
        self.n.hash(a, b, c)
    }
    /// Does block y hold the surface of the natural water in a column, or falling water above it?
    fn open(&self, c: usize, y: i32) -> bool {
        let l = self.a.water[0][c & (RS * RS - 1)];
        l > 0. && l.ceil() as i32 - 1 <= y
    }

    fn objects(&mut self, surfaces: &[f64], wet: &[u8; H]) {
        for z in 0..CS as i32 {
            for x in 0..CS as i32 {
                let k = (x + z * 32) as usize;
                self.surface(x, z, surfaces[k * 16..k * 16 + 16].try_into().unwrap());
                let c = (16 + x + 64 * (16 + z)) as usize;
                let rb = H * c;
                for y in 1..=(self.a.top[c] + 1).min(H as i32 - 2) {
                    let i = rb + y as usize;
                    let v = self.b(i);
                    if v == 0 && wet[y as usize] == 0 {
                        continue;
                    }
                    let (id, kind) = (v & 255, self.t.kind[v]);
                    let at = Spot { x, y, z, i, rb, wx: self.ox.wrapping_add(x), wz: self.oz.wrapping_add(z) };
                    if wet[y as usize] != 0 && (kind == FLUID || kind == SMOOTH) {
                        self.fluid(at, v, kind, wet[y as usize]);
                    }
                    if id == WATER_ && self.a.water[0][c] == 0. {
                        self.spill(at);
                    }
                    if id == WATER_ && v >> 8 & 127 != 0 {
                        self.weed(at, v >> 8 & 127, false);
                    }
                    match kind {
                        SMOOTH => {
                            if self.cubic {
                                self.natural(at, id);
                            }
                            if let Some(c) = self.t.crystal[id] {
                                self.crystals(at, id, c);
                            }
                        }
                        TRUNK if self.cubic => {
                            let f = self.t.face[id].unwrap();
                            self.whole(at, id, [f[0], f[1], f[2]], WHITE, 0., seed(at.wx, y, at.wz));
                        }
                        TRUNK => self.trunk(at, id),
                        LEAF if self.cubic => self.foliage(at, id),
                        LEAF => self.leaves(at, id),
                        PLANT => self.plant(at, id),
                        FIX => self.fixture(at, v, id),
                        CUBE => self.block(at, v, id),
                        _ => {}
                    }
                }
            }
        }
    }

    // ------------------------------------------------------------ water
    fn fluid(&mut self, at: Spot, v: usize, kind: u8, has: u8) {
        let Spot { x, y, z, i, .. } = at;
        for f in 1..=2u8 {
            if has & f == 0 {
                continue;
            }
            let id = if f == 1 { WATER_ } else { LAVA };
            let mut there = v & 255 == id && self.b(i + 1) & 255 != id && !(f == 1 && self.open(i / H, y));
            if !there && kind == SMOOTH && !self.cubic {
                for q in 0..49isize {
                    let j = i.wrapping_add_signed((q % 7 - 3) * N6[0] + (q / 7 - 3) * N6[4]);
                    if self.b(j) & 255 == id && self.b(j + 1) & 255 != id && !self.solid(j + 1) && !(f == 1 && self.open(j / H, y)) {
                        there = true;
                        break;
                    }
                }
            }
            if !there {
                continue;
            }
            let yy = y as f64 + if f == 1 { 0.88 } else { 0.8 };
            let mut p = [0; 4];
            for (c, p) in p.iter_mut().enumerate() {
                let (cx, cz) = ((x + i32::from(c == 1 || c == 2)) as f64, (z + i32::from(c < 2)) as f64);
                *p = if f == 1 {
                    self.light_at(cx, y as f64 + 1.5, cz);
                    self.w.at(cx, yy, cz, 0., 1., 0., F_WATER, WHITE, 0., 0, 0, 1., 0., 0.)
                } else {
                    self.w.vertex(cx, yy, cz, 0., 1., 0., F_LAVA, rgb(255., 120., 30.), 1., 0, 0, [0., 1., 0.], 1., 0., 0.)
                };
            }
            let o = self.w.cur;
            if f == 1 {
                self.w.cur = WATER;
            }
            self.w.quad(p[0], p[1], p[2], p[3]);
            self.w.cur = o;
        }
    }
    /// Open water of one column: a gently sloping piece that also reaches a little way under the banks.
    fn surface(&mut self, x: i32, z: i32, s: &[f64; 16]) {
        if s[0] == 0. {
            return;
        }
        let nx = (s[0] + s[12] - s[4] - s[8]) / 2.;
        let nz = (s[8] + s[12] - s[0] - s[4]) / 2.;
        let mut p = [0; 4];
        for (k, p) in p.iter_mut().enumerate() {
            let (cx, cz) = ((x + i32::from(k == 1 || k == 2)) as f64, (z + i32::from(k < 2)) as f64);
            let [h, fx, fz, foam] = s[k * 4..k * 4 + 4].try_into().unwrap();
            self.light_at(cx, h + 1.1, cz);
            *p = self.w.at(cx, h, cz, nx, 1., nz, F_WATER, WHITE, foam, 0, 0, 1., 1. + fx * 0.2, 1. + fz * 0.2);
        }
        let o = std::mem::replace(&mut self.w.cur, WATER);
        self.w.quad(p[0], p[1], p[2], p[3]);
        self.w.cur = o;
    }
    /// A waterfall: two curved sheets that leave the lip, bend over and drop into the pool. Each chunk draws the strips inside it.
    fn fall(&mut self, f: &[f32]) {
        let g = |k: usize| f[k] as f64;
        let (lx, lz) = ((f[0] - self.ox as f32) as f64, (f[1] - self.oz as f32) as f64);
        let (dx, dz, w, up, lo) = (g(2), g(3), g(4) + 0.35, g(5), g(6));
        let tall = up - lo;
        let te = (2. * (tall + 0.4) / 9.8).sqrt();
        let v0 = ((1.45 + tall * 0.012) / te).min(2.3);
        let n = ((w * 2. / 0.7).ceil() as i32).max(3);
        let m = 5 + (tall / 1.4).ceil() as i32;
        // threads for a narrow one, a curtain for a wide one that falls far, see water.frag
        let look = if w < 1.9 { 1 } else if w > 3.4 && tall > 6. { 2 } else { 0 };
        let keep = std::mem::replace(&mut self.w.cur, WATER);
        for lay in 0..2 {
            for i in 0..n {
                let sm = ((i as f64 + 0.5) / n as f64 * 2. - 1.) * w;
                let (mx, mz) = (lx - dz * sm, lz + dx * sm);
                if mx < 0. || mz < 0. || mx >= CS as f64 || mz >= CS as f64 {
                    continue;
                }
                let cy = (up - 0.8) as i32;
                let c = (mx + dx * 0.75) as i32 + 16 + ((mz + dz * 0.75) as i32 + 16) * 64;
                let j = (c * H as i32 + cy) as usize;
                if tall > 2. && f[7] == 0. && self.b(j) & 255 != WATER_ && self.kind(j) != SMOOTH {
                    continue;
                }
                let first = self.w.next();
                for e in 0..2 {
                    let s01 = (i + e) as f64 / n as f64;
                    let s = (s01 * 2. - 1.) * w;
                    let edge = (s01.min(1. - s01) * n as f64 * 0.8).min(1.);
                    let bow = (self.n.n2(g(0) + s * 0.7, (f[1] + (lay * 9) as f32) as f64) * 0.28 - (1. - edge) * 0.25) * if lay == 0 { 1. } else { 1.3 } + lay as f64 * 0.16;
                    for k in 0..=m {
                        let back = [-1.1, -0.3, 0.][k.min(2) as usize];
                        let t = if k < 2 { 0. } else { te * (k as f64 - 1.) / (m - 1) as f64 };
                        let out = back + v0 * t + bow * (t * 2.2).min(1.);
                        let y = up + 0.03 - if k == 0 { 0.04 } else { 0. } - 4.9 * t * t;
                        let (xx, zz) = (lx - dz * s + dx * out, lz + dx * s + dz * out);
                        let len = if k < 2 { 1. + back } else { 1. + up - y };
                        self.light_at(xx + dx * 0.7, y.max(lo + 0.6) + 0.3, zz + dz * 0.7);
                        let ny = 1. / (1. + 3. * t);
                        let white = if k == 0 { 0. } else { 1. } * if lay == 0 { 1. } else { 0.75 } * (0.25 + 0.75 * edge);
                        self.w.at(xx, y, zz, dx * (1. - ny), ny + 0.05, dz * (1. - ny), F_FALL, WHITE, white, look, 255, 1., (s + 16.) / 16. + lay as f64 * 0.37, len / 40.);
                    }
                }
                let m = m as u32;
                for k in 0..m {
                    self.w.quad(first + k, first + k + 1, first + m + 2 + k, first + m + 1 + k);
                }
            }
        }
        self.w.cur = keep;
    }
    /// A plant of the waters, or one beside a fall: two cards that cross, rooted a little way in the ground and never higher than the water.
    fn weed(&mut self, at: Spot, k: usize, dry: bool) {
        let Some(&[wide, high, sway]) = crate::waters::SIZE.get(k - 1) else { return };
        let Spot { x, y, z, i, rb, wx, wz } = at;
        let (r, r2) = (self.hash(wx, wz, 77), self.hash(wx, wz, 78));
        let gy = self.ground_y(rb, y);
        let (mut s, mut lean) = (0.78 + 0.40 * r2, [0.; 2]);
        if !dry {
            let c = i / H;
            let level = self.a.water[0][c] as f64;
            let top = if level > 0. { level } else { y as f64 + (1..48).find(|q| self.b(i + q) & 255 != WATER_).unwrap_or(1) as f64 - 0.12 };
            s = s.min((top - 0.14 - gy) / high);
            if s < 0.25 {
                return;
            }
            // the current lays it down
            lean = [1, 2].map(|q| (self.a.water[q][c] as f64 * 0.16).clamp(-0.5, 0.5) * sway);
        }
        self.light_at(x as f64 + 0.5, y as f64 + 0.7, z as f64 + 0.5);
        let (cx, cz) = (x as f64 + 0.5 + (r - 0.5) * 0.34, z as f64 + 0.5 + (r2 - 0.5) * 0.34);
        self.w.weed([cx, gy - 0.07 * high * s, cz], wide * s, high * s, k as u32 - 1, sway, lean, r * 3.1, dry);
    }
    /// Sides of water that somebody poured out.
    fn spill(&mut self, at: Spot) {
        let Spot { x, y, z, i, .. } = at;
        let (x, y, z) = (x as f64, y as f64, z as f64);
        let hh = if self.b(i + 1) & 255 == WATER_ { 1. } else { 0.88 };
        let mut lit = false;
        for f in [0, 1, 4, 5] {
            let n = self.t.kind[self.near(i, f)];
            if n != 0 && n != PLANT {
                continue;
            }
            if !lit {
                self.light_at(x + 0.5, y + 0.5, z + 0.5);
                lit = true;
            }
            let q: [u32; 4] = std::array::from_fn(|k| {
                let (u, w) = uv(k);
                let c = corner(f, u, w);
                self.w.at(x + c[0], y + c[1] * hh, z + c[2], DIR[f][0] as f64, 0., DIR[f][2] as f64, F_FALL, WHITE, 0., 0, 0, 1., 0., 0.)
            });
            let o = std::mem::replace(&mut self.w.cur, WATER);
            self.w.quad(q[0], q[1], q[2], q[3]);
            self.w.cur = o;
        }
    }

    // ------------------------------------------------------------ natural blocks
    fn whole(&mut self, at: Spot, id: usize, layers: [u32; 3], col: u32, em: f64, seed: u32) {
        let (a, t) = (self.a, self.t);
        let region = CubeRegion { r: &a.r[..], kind: &t.kind[..], full: &t.full[..], op: &t.solid[..], light: [&a.sky[..], &a.warm[..], &a.cool[..]] };
        cube(&region, at.i, &Cube { id, seed, col, em, layers, cubic: self.cubic, shallow: self.shallow }, &t.turns, self.w, self.patches);
    }
    /// A block of natural ground.
    fn natural(&mut self, at: Spot, id: usize) {
        if (0..6).all(|f| self.t.full[self.near(at.i, f)] != 0) {
            return;
        }
        let f = self.t.face[id].unwrap();
        let col = if id == GRASS {
            let [r, g, b] = self.tint(at.x, at.z);
            rgb(r, g, b)
        } else {
            hex(f[3])
        };
        self.whole(at, id, [f[0], f[1], f[2]], col, self.t.glow[id], seed(at.wx, at.y, at.wz));
    }
    fn crystals(&mut self, at: Spot, id: usize, c: [f64; 4]) {
        let Spot { x, y, z, i, wx, wz, .. } = at;
        let (x, yy, z) = (x as f64, y as f64, z as f64);
        let mut done = 0;
        for q in 0..6 {
            if done == 2 {
                break;
            }
            let j = i.wrapping_add_signed(N6[q]);
            if self.b(j) != 0 {
                continue;
            }
            done += 1;
            let [nx, ny, nz] = DIR[q].map(f64::from);
            let (d1, d0) = (self.dn(i), self.dn(j));
            let t = if self.cubic { 0.5 } else { clamp(d1 / (d1 - d0), 0.1, 0.9) };
            self.light_at(x + 0.5 + nx, yy + 0.5 + ny, z + 0.5 + nz);
            let n = 3 + (self.hash(wx, y, wz) * 3.) as i32;
            let k = q as i32;
            for s in 0..n {
                let r1 = self.hash(wx.wrapping_add(s * 31), y, wz.wrapping_add(k)) - 0.5;
                let r2 = self.hash(wx, y + s * 17, wz.wrapping_add(k)) - 0.5;
                let r3 = self.hash(wx, y, wz.wrapping_add(s * 13 + k));
                let (ax, ay, az) = (nx + r2 * 0.9, ny + r3 * 0.5 - 0.1, nz + r1 * 0.9);
                let l = (ax * ax + ay * ay + az * az).sqrt();
                let side = |n: f64, r: f64| if n != 0. { 0. } else { r * 0.75 };
                self.w.shard(self.t, x + 0.5 + nx * (t - 0.12) + side(nx, r1), yy + 0.5 + ny * (t - 0.12) + side(ny, if nx != 0. { r1 } else { r2 }), z + 0.5 + nz * (t - 0.12) + side(nz, r2), ax / l, ay / l, az / l, if id == COAL { 0.24 } else { 0.3 } + r3 * 0.3, 0.08 + r3 * 0.07, [c[0], c[1], c[2]], c[3]);
            }
        }
    }
    fn trunk(&mut self, at: Spot, id: usize) {
        let Spot { x, y, z, i, rb, .. } = at;
        let (cx, y0, cz) = (x as f64 + 0.5, y as f64, z as f64 + 0.5);
        let k = id - T_OAK;
        let (r, la, below) = (THICK[k], BARK[k], self.kind(i - 1));
        self.light_at(cx, y0 + 0.5, cz);
        for q in 0..6 {
            let j = i.wrapping_add_signed(N6[q]) & SEEN;
            if !self.solid(j) {
                self.w.ls = self.w.ls.max(self.a.sky[j] as f64 / 15.);
                self.w.lw = self.w.lw.max(self.a.warm[j] as f64 / 15.);
                self.w.lc = self.w.lc.max(self.a.cool[j] as f64 / 15.);
            }
        }
        let goes_on = (0..9).any(|q| self.kind(self.beside(i + 1, q)) == TRUNK);
        let r1 = if id == CACTUS { r } else if goes_on { r * 0.93 } else { r * 0.45 };
        let gy = if below == SMOOTH { self.ground_y(rb, y) - 0.35 } else { y0 };
        let under = (0..9).find(|&q| self.kind(self.beside(i - 1, q)) == TRUNK);
        let side = (1..5).find(|&q| self.kind(self.beside(i, q)) == TRUNK);
        let t = self.t;
        let mut piece = |a: [f64; 3], b: [f64; 3], r0: f64, r1: f64, n: usize, v0: f64, v1: f64, cap: bool| self.w.frustum(t, a, b, r0, r1, n, la, WHITE, F_BARK, 0., v0, v1, cap);
        if below == TRUNK {
            piece([cx, y0, cz], [cx, y0 + 1., cz], r, r1, 9, 1., 0., !goes_on);
        } else if below == SMOOTH || below == CUBE {
            let m = (gy + 0.5).max(y0 + 0.55);
            piece([cx, gy, cz], [cx, m, cz], if id == CACTUS { r } else { r * 1.75 }, r * 1.02, 9, 1., 0.5, false);
            piece([cx, m, cz], [cx, (gy + 0.9).max(y0 + 1.), cz], r * 1.02, r1, 9, 0.5, 0., !goes_on);
        } else if let Some(q) = under {
            piece([cx + DX8[q] as f64, y0, cz + DZ8[q] as f64], [cx, y0 + 1., cz], r * 0.8, r1 * 0.75, 7, 1., 0., !goes_on);
        } else {
            let (px, pz) = side.map_or((0., 0.), |q| (DX8[q] as f64, DZ8[q] as f64));
            if id == CACTUS || side.is_none() {
                piece([cx + px, y0 + 0.45, cz + pz], [cx, y0 + 0.55, cz], r * 0.9, r * 0.9, 8, 1., 0., false);
                piece([cx, y0 + 0.35, cz], [cx, y0 + 1., cz], r * 0.9, r1 * 0.9, 8, 1., 0., !goes_on);
            } else {
                piece([cx + px, y0 + 0.4, cz + pz], [cx, y0 + 0.6, cz], r * 0.75, r * 0.62, 7, 1., 0., !goes_on);
            }
        }
    }

    // ------------------------------------------------------------ leaves
    /// Looks once per leafy column for snow under it, so planted trees and mountains have it too.
    fn frost(&mut self, at: Spot) -> bool {
        let q = (at.x + 32 * at.z) as usize;
        if self.winter[q] == 0 {
            self.winter[q] = -1;
            for k in 1..=at.y.min(36) as usize {
                let id = self.b(at.i - k);
                if id == SNOW {
                    self.winter[q] = 1;
                    break;
                }
                if self.t.kind[id] == SMOOTH {
                    break;
                }
            }
        }
        self.winter[q] > 0
    }
    fn leaves(&mut self, at: Spot, id: usize) {
        let Spot { x, y, z, i, wx, wz, .. } = at;
        if (0..6).all(|q| matches!(self.t.kind[self.near(i, q)], LEAF | SMOOTH)) {
            return;
        }
        let (mut a, mut b, mut c, mut count) = (0, 0, 0, 0);
        for dz in -2..=2 {
            for dx in -2..=2 {
                for dy in -2..=2 {
                    if y + dy > 0 && y + dy < H as i32 && self.kind(i.wrapping_add_signed(dy as isize + dx as isize * N6[0] + dz as isize * N6[4])) == LEAF {
                        a -= dx;
                        b -= dy;
                        c -= dz;
                        count += 1;
                    }
                }
            }
        }
        let (mut nx, mut ny, mut nz) = (a as f64, b as f64 + 4., c as f64);
        let mut l = (nx * nx + ny * ny + nz * nz).sqrt();
        if l < 1e-3 {
            ny = 1.;
            l = 1.;
        }
        nx /= l;
        ny /= l;
        nz /= l;
        let pine = id == L_PINE;
        let mut col = leaf_color(self.t, self.n, id, wx, wz, y);
        let la = if pine { X_NEEDLE } else if id == L_CHERRY { X_BLOSSOM } else { X_LEAF };
        if self.frost(at) {
            col = snowy(col, clamp(0.57 + 0.41 * ny + 0.12 * (self.hash(wx, wz, y) - 0.5), 0.16, 0.99));
        }
        let (x, yy, z) = (x as f64, y as f64, z as f64);
        self.light_at(x + 0.5 + nx * 0.8, yy + 0.5 + ny * 0.8, z + 0.5 + nz * 0.8);
        let ao = clamp(1.12 - count as f64 / 125., 0.5, 1.) * if ny < -0.2 { 0.8 } else { 1. };
        for s in 0..3 {
            let r1 = self.hash(wx.wrapping_add(s * 57), y, wz);
            let r2 = self.hash(wx, y + s * 31, wz.wrapping_add(7));
            let r3 = self.hash(wx.wrapping_add(3), y, wz.wrapping_add(s * 91));
            self.w.leaf(x + 0.5 + (r1 - 0.5) * 0.9 + nx * 0.15, yy + 0.5 + (r2 - 0.5) * 0.9, z + 0.5 + (r3 - 0.5) * 0.9 + nz * 0.15, nx + (r1 - 0.5) * 0.5, ny + (r2 - 0.5) * 0.5, nz + (r3 - 0.5) * 0.5, r1, col, la, if pine { 1.6 } else { 1.5 } + r2 * 0.5, ao);
        }
    }
    /// A block of leaves: six faces with gaps, and a few twigs that stick out so that crowns look soft.
    fn foliage(&mut self, at: Spot, id: usize) {
        let Spot { x, y, z, i, wx, wz, .. } = at;
        let mut open = 0;
        for f in 0..6 {
            let nb = self.near(i, f);
            if self.t.kind[nb] != LEAF && self.t.full[nb] == 0 {
                open |= 1 << f;
            }
        }
        if open == 0 {
            return;
        }
        let mut col = leaf_color(self.t, self.n, id, wx, wz, y);
        let h = seed(wx, y, wz);
        let (la, twig) = if id == L_PINE { (X_NEEDLEB, X_NEEDLE) } else if id == L_CHERRY { (X_BLOSSOMB, X_BLOSSOM) } else { (X_LEAFB, X_LEAF) };
        let frost = self.frost(at);
        if frost {
            col = snowy(col, if open & 4 != 0 { 0.82 } else { 0.36 });
        }
        let (x, yy, z) = (x as f64, y as f64, z as f64);
        let o = std::mem::replace(&mut self.w.cur, CUT);
        let mut sum = [0; 3];
        for f in 0..6 {
            if open >> f & 1 == 0 {
                continue;
            }
            let d = DIR[f];
            for k in 0..3 {
                sum[k] += d[k];
            }
            let fi = i.wrapping_add_signed(N6[f]);
            let t = h >> (f * 3) & 3;
            let (mut p, mut aos) = ([0; 4], [0.; 4]);
            for q in 0..4 {
                let (u, w) = uv(q);
                let c = corner(f, u, w);
                let side = |c: f64, s: isize| if c > 0.5 { s } else { -s };
                let (sx, sy, sz) = (side(c[0], N6[0]), side(c[1], 1), side(c[2], N6[4]));
                let (a, b) = (if f < 2 { sy } else { sx }, if f < 4 { sz } else { sy });
                let (mut s, mut wa, mut co, mut n, mut full) = (0u32, 0u32, 0u32, 0u32, 0);
                for k in 0..4 {
                    let j = fi.wrapping_add_signed(if k & 1 != 0 { a } else { 0 } + if k > 1 { b } else { 0 }) & SEEN;
                    let solid = self.solid(j);
                    if solid || self.kind(j) == LEAF {
                        full += 1;
                    }
                    if !solid {
                        s += self.a.sky[j] as u32;
                        wa += self.a.warm[j] as u32;
                        co += self.a.cool[j] as u32;
                        n += 1;
                    }
                }
                let k = 1. / (n.max(1) * 15) as f64;
                let ao = (1. - 0.15 * full as f64) * if f == 3 { 0.74 } else if f == 2 { 1. } else { 0.90 };
                aos[q] = ao;
                let g = q as u32 + t & 3;
                let n = |k: usize| d[k] as f64 * 0.8 + (c[k] - 0.5) * 0.7;
                p[q] = self.w.vertex(x + c[0], yy + c[1], z + c[2], n(0), n(1) + 0.25, n(2), F_CUT, if frost && d[1] > 0 { snowy(col, 0.94) } else { col }, 0., la, u8_(0.22), [s as f64 * k, wa as f64 * k, co as f64 * k], ao, if g == 1 || g == 2 { 1. } else { 0. }, if g > 1 { 0. } else { 1. });
            }
            if aos[0] + aos[2] >= aos[1] + aos[3] {
                self.w.quad(p[0], p[1], p[2], p[3]);
            } else {
                self.w.quad(p[1], p[2], p[3], p[0]);
            }
        }
        self.w.cur = o;
        let [mut nx, mut ny, mut nz] = sum.map(f64::from);
        let l = (nx * nx + ny * ny + nz * nz).sqrt();
        if l < 0.5 || h >> 20 & 3 == 0 {
            return;
        }
        nx /= l;
        ny /= l;
        nz /= l;
        self.light_at(x + 0.5 + nx * 0.8, yy + 0.5 + ny * 0.8, z + 0.5 + nz * 0.8);
        let (r1, r2) = ((h >> 8 & 255) as f64 / 255., (h >> 16 & 255) as f64 / 255.);
        self.w.leaf(x + 0.5 + nx * 0.42 + (r1 - 0.5) * 0.5, yy + 0.5 + ny * 0.42 + (r2 - 0.5) * 0.4, z + 0.5 + nz * 0.42 + (r2 - 0.5) * 0.5, nx + (r1 - 0.5) * 0.5, ny + 0.4, nz + (r2 - 0.5) * 0.5, r1, col, twig, 0.95 + r2 * 0.35, 0.95);
    }

    // ------------------------------------------------------------ plants
    fn plant(&mut self, at: Spot, id: usize) {
        let Spot { x: ix, y: iy, z: iz, i, rb, wx, wz } = at;
        let (x, y, z) = (ix as f64, iy as f64, iz as f64);
        let (r, r2) = (self.hash(wx, wz, 77), self.hash(wx, wz, 78));
        let (ox, oz) = (x + 0.5 + (r - 0.5) * 0.4, z + 0.5 + (r2 - 0.5) * 0.4);
        let gy = self.ground_y(rb, iy) - 0.06;
        let rot = r * 3.;
        self.light_at(x + 0.5, y + 0.7, z + 0.5);
        let t = self.t;
        let near = |w: i32, s: i32| w.wrapping_add(s);
        // a round stem
        macro_rules! stem {
            ($a:expr, $b:expr, $r0:expr, $r1:expr, $n:expr, $col:expr, $em:expr, $cap:expr) => {
                self.w.frustum(t, $a, $b, $r0, $r1, $n, 0, $col, F_PLAIN, $em, 0., 0., $cap)
            };
        }
        match id {
            50 => {
                let [a, b, c] = self.tint(ix, iz);
                self.w.cross(ox, gy, oz, 1.1, 0.95 + r2 * 0.5, X_TALLGRASS, 3, 1., rgb(a, b, c), rot);
            }
            59 => {
                let [a, b, c] = self.tint(ix, iz);
                let col = if self.w.ls < 0.3 { rgb(80., 190., 170.) } else { rgb(a * 0.8, b * 0.95, c * 0.8) };
                self.w.cross(ox, gy, oz, 1.35, 0.85 + r2 * 0.3, X_FERN, 3, 0.6, col, rot);
            }
            69 => self.w.cross(ox, gy, oz, 1., 0.72 + r2 * 0.24, X_HEATHER, 3, 0.8, WHITE, rot),
            51..=54 => {
                let la = X_FL_RED + id as u32 - 51;
                self.w.cross(ox, gy, oz, 0.98, 0.80 + r2 * 0.22, la, 2, 0.8, WHITE, rot);
                self.w.cross(x + 1. - (ox - x), gy, z + 1. - (oz - z), 0.86, 0.56 + r * 0.24, la, 1, 0.8, WHITE, rot + 0.8);
            }
            68 => self.w.cross(ox, gy, oz, 0.95, 1.05 + r2 * 0.2, X_MOONBLOOM, 3, 0.7, WHITE, rot),
            58 => self.w.cross(ox, gy - 0.2, oz, 1., 2.1 + r2 * 0.5, X_REED, 3, 0.9, WHITE, rot),
            60 => self.w.cross(ox, gy, oz, 1.1, 1., X_DEADBUSH, 2, 0.2, WHITE, rot),
            64 => self.w.cross(x + 0.5, gy, z + 0.5, 0.9, 0.95, X_SAPLING, 2, 0.6, WHITE, rot),
            // a lily: a raised blossom over the pad, a shallow tent that has a profile from the shore
            65 => {
                let o = std::mem::replace(&mut self.w.cur, CUT);
                let tip = self.w.at(x + 0.5, y + 0.025, z + 0.5, 0., 1., 0., F_CUT, WHITE, 0., X_LILY, 0, 1., 0.5, 0.5);
                let p: [u32; 4] = std::array::from_fn(|c| {
                    let a = rot + c as f64 * std::f64::consts::PI / 2.;
                    let (u, w) = uv(c);
                    self.w.at(x + 0.5 + a.cos() * 0.55, y - 0.1, z + 0.5 + a.sin() * 0.55, 0.32 * a.cos(), 1., 0.32 * a.sin(), F_CUT, WHITE, 0., X_LILY, 0, 0.82, u, w)
                });
                for c in 0..4 {
                    self.w.tri(tip, p[(c + 1) % 4], p[c]);
                }
                self.w.cur = o;
            }
            // mushrooms, and those that glow
            55 | 56 => {
                let glow = id == 56;
                for s in 0..if glow { 4 } else { 3 } {
                    let a = rot + s as f64 * if glow { 1.9 } else { 2.2 };
                    let (d, h, q) = match (glow, s > 0) {
                        (false, true) => (0.24, 0.22, 0.13),
                        (false, false) => (0., 0.38, 0.21),
                        (true, true) => (0.3, 0.2 + r2 * 0.15, 0.13),
                        (true, false) => (0., 0.5, 0.22),
                    };
                    let (px, pz) = (ox + a.cos() * d, oz + a.sin() * d);
                    if glow {
                        stem!([px, gy, pz], [px, gy + h, pz], q * 0.3, q * 0.22, 6, rgb(190., 240., 235.), 0.25, false);
                        self.w.dome(t, px, gy + h * 0.85, pz, q, q * 0.9, rgb(70., 225., 230.), rgb(170., 255., 240.), 0.7);
                    } else {
                        stem!([px, gy, pz], [px, gy + h, pz], q * 0.38, q * 0.3, 6, rgb(240., 226., 200.), 0., false);
                        self.w.dome(t, px, gy + h * 0.85, pz, q, q * 0.85, rgb(216., 92., 58.), rgb(240., 180., 130.), 0.);
                    }
                }
            }
            70..=72 => self.weed(at, id - 48, true),
            // a giant one
            66 => {
                let h = 2.6 + r2 * 1.6;
                let (bx, bz) = (x + 0.5 + (r - 0.5) * 0.8, z + 0.5 + (r2 - 0.5) * 0.8);
                stem!([x + 0.5, gy - 0.2, z + 0.5], [bx, gy + h * 0.55, bz], 0.34, 0.2, 9, rgb(170., 226., 226.), 0.16, false);
                stem!([bx, gy + h * 0.55, bz], [bx, gy + h, bz], 0.2, 0.24, 9, rgb(180., 240., 236.), 0.25, false);
                let (a, b) = if r > 0.6 { (rgb(176., 104., 255.), rgb(236., 178., 255.)) } else { (rgb(46., 196., 226.), rgb(150., 255., 236.)) };
                self.w.dome(t, bx, gy + h - 0.15, bz, 1.5 + r2 * 0.5, 1.05, a, b, 0.62);
            }
            67 => {
                stem!([x + 0.5, y + 0.5, z + 0.5], [x + 0.5, y + 1.4, z + 0.5], 0.03, 0.03, 5, rgb(96., 120., 70.), 0., false);
                self.w.shard(t, x + 0.5, y + 0.75, z + 0.5, 0., -1., 0., 0.62, 0.24, [255., 196., 84.], 0.9);
            }
            // stalagmites and stalactites
            62 | 63 => {
                let m = t.mat[if iy < 30 { SLATE } else { STONE }];
                let col = rgb(m[0], m[1], m[2]);
                let (d1, d0) = (self.dn(i + 1), self.dn(i));
                let ty = if !self.cubic && d1 > 0. && d0 < 0. { y + 1.5 - d1 / (d1 - d0) } else { y + 1. };
                for s in 0..3 {
                    let a = rot + (s * 2) as f64;
                    let (d, h, q) = if s > 0 { (0.26, 0.4 + r2 * 0.3, 0.16) } else { (0., 0.9 + r * 0.8, 0.26) };
                    let (px, pz) = (ox + a.cos() * d, oz + a.sin() * d);
                    if id == 62 {
                        stem!([px, gy - 0.2, pz], [px, gy + h, pz], q, 0.02, 7, col, 0., false);
                    } else {
                        stem!([px, ty - h, pz], [px, ty + 0.25, pz], 0.02, q, 7, col, 0., false);
                    }
                }
            }
            // berries
            57 => {
                for s in 0..9 {
                    let a = s as f64 * 2.4 + r * 6.;
                    let d = if s < 3 { 0.1 } else { 0.32 };
                    let yy = gy + 0.25 + (s % 3) as f64 * 0.2;
                    let (nx, nz) = (a.cos(), a.sin());
                    let rnd = self.hash(near(wx, s), wz, 3);
                    self.w.leaf(ox + nx * d, yy, oz + nz * d, nx * 0.7, 0.6, nz * 0.7, rnd, rgb(78., 140., 60.), X_LEAF, 0.75, 0.9);
                    if s < 7 {
                        self.w.shard(t, ox + nx * 0.42, yy + 0.05, oz + nz * 0.42, nx * 0.8, 0.6, nz * 0.8, 0.13, 0.075, [226., 52., 66.], 0.04);
                    }
                }
            }
            61 => self.palm(x, y, z, wx, wz, rot),
            // wheat
            176 => {
                for s in 0..14 {
                    let (a, b) = (self.hash(near(wx, s), wz, 31), self.hash(wx, near(wz, s), 32));
                    let (px, pz) = (x + 0.06 + a * 0.88, z + 0.06 + b * 0.88);
                    let h = 0.74 + self.hash(near(wx, s), near(wz, s), 33) * 0.26;
                    let (l, k) = ((a - 0.5) * 0.16, (b - 0.5) * 0.16);
                    stem!([px, gy, pz], [px + l, gy + h, pz + k], 0.011, 0.008, 3, rgb(206., 170., 76.), 0., false);
                    self.w.shard(t, px + l, gy + h - 0.04, pz + k, l, 1., k, 0.25, 0.034, [240., 196., 92.], 0.02);
                }
            }
            // cabbage
            177 => {
                self.w.dome(t, ox, gy, oz, 0.20, 0.20, rgb(160., 206., 108.), rgb(96., 152., 74.), 0.);
                for s in 0..6 {
                    let a = rot + s as f64 * 1.047;
                    self.w.leaf(ox + a.cos() * 0.20, gy + 0.11, oz + a.sin() * 0.20, a.cos() * 0.6, 0.8, a.sin() * 0.6, r, rgb(118., 176., 84.), X_LEAF, 0.62, 0.95);
                }
            }
            // pumpkin
            178 => {
                for s in 0..8 {
                    let a = rot + s as f64 * 0.7854;
                    self.w.dome(t, ox + a.cos() * 0.10, gy, oz + a.sin() * 0.10, 0.155, 0.33, rgb(240., 146., 44.), rgb(186., 88., 26.), 0.);
                }
                stem!([ox, gy + 0.29, oz], [ox + 0.05, gy + 0.44, oz + 0.02], 0.035, 0.022, 6, rgb(96., 128., 62.), 0., true);
                for s in 0..3 {
                    let a = rot + 1. + s as f64 * 2.1;
                    self.w.leaf(ox + a.cos() * 0.36, gy + 0.09, oz + a.sin() * 0.36, 0., 1., 0., r2, rgb(92., 142., 64.), X_LEAF, 0.7, 0.95);
                }
            }
            // carrots
            179 => {
                for s in 0..3 {
                    let a = rot + s as f64 * 2.1;
                    let (px, pz) = (ox + a.cos() * 0.22, oz + a.sin() * 0.22);
                    self.w.dome(t, px, gy, pz, 0.05, 0.055, rgb(240., 130., 40.), rgb(206., 96., 30.), 0.);
                    self.w.cross(px, gy + 0.04, pz, 0.34, 0.36, X_FERN, 2, 0.5, rgb(120., 200., 80.), a);
                }
            }
            // grapes
            180 => {
                stem!([x + 0.5, gy, z + 0.5], [x + 0.5, gy + 1.5, z + 0.5], 0.035, 0.03, 6, rgb(122., 86., 54.), 0., true);
                for s in 0..12 {
                    let a = rot + s as f64 * 2.4;
                    let h = 0.35 + s as f64 * 0.095;
                    let (nx, nz) = (a.cos(), a.sin());
                    let rnd = self.hash(near(wx, s), wz, 3);
                    self.w.leaf(x + 0.5 + nx * 0.17, gy + h, z + 0.5 + nz * 0.17, nx * 0.8, 0.5, nz * 0.8, rnd, rgb(98., 156., 62.), X_LEAF, 0.72, 0.92);
                    if s % 3 == 0 {
                        for e in 0..5 {
                            self.w.dome(t, x + 0.5 + nx * 0.28 + ((e % 2) as f64 - 0.5) * 0.06, gy + h - 0.05 - e as f64 * 0.035, z + 0.5 + nz * 0.28 + ((e / 2 % 2) as f64 - 0.5) * 0.06, 0.042, 0.042, rgb(140., 74., 170.), rgb(84., 40., 116.), 0.);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    fn palm(&mut self, x: f64, y: f64, z: f64, wx: i32, wz: i32, rot: f64) {
        let o = std::mem::replace(&mut self.w.cur, CUT);
        let col = rgb(108., 178., 62.);
        for f in 0..9 {
            let a = rot + f as f64 / 9. * std::f64::consts::TAU;
            let ln = 2.7 + self.hash(wx.wrapping_add(f), wz, 4) * 0.8;
            let up = 0.55 + self.hash(wx, wz.wrapping_add(f), 5) * 0.5;
            let (c, s) = (a.cos(), a.sin());
            let (px, pz) = (-s * 0.55, c * 0.55);
            let mut before = (0, 0);
            for q in 0..=4 {
                let t = q as f64 / 4.;
                let rr = ln * t * (1. - 0.12 * t);
                let yy = y + up * t * 1.6 - t * t * 2.6;
                let w = 0.35 + 0.65 * ((t * 1.25 + 0.12).min(1.) * 2.6).sin();
                let sway = u8_(t * 0.6);
                let ao = 0.8 + 0.2 * t;
                let a = self.w.at(x + 0.5 + c * rr + px * w, yy, z + 0.5 + s * rr + pz * w, c * 0.3, 0.95, s * 0.3, F_CUT, col, 0., X_FROND, sway, ao, 0., 1. - t);
                let b = self.w.at(x + 0.5 + c * rr - px * w, yy, z + 0.5 + s * rr - pz * w, c * 0.3, 0.95, s * 0.3, F_CUT, col, 0., X_FROND, sway, ao, 1., 1. - t);
                if q > 0 {
                    self.w.quad(before.0, before.1, b, a);
                }
                before = (a, b);
            }
        }
        self.w.cur = o;
    }

    // ------------------------------------------------------------ building blocks
    /// An axis-aligned box in a cell. Texture coordinates follow the block grid; skip is a bit mask of faces to leave out.
    fn cuboid(&mut self, x: f64, y: f64, z: f64, b: [f64; 6], look: Look, skip: u32, lit: bool) {
        for f in 0..6 {
            if skip >> f & 1 != 0 {
                continue;
            }
            let n = DIR[f].map(f64::from);
            let la = look.f[match f { 2 => 0, 3 => 2, _ => 1 }];
            let q: [u32; 4] = std::array::from_fn(|k| {
                let (u, w) = uv(k);
                let c = corner(f, u, w);
                let [px, py, pz] = std::array::from_fn(|k| b[k] + (b[k + 3] - b[k]) * c[k]);
                let tu = match f { 0 => 1. - pz, 1 => pz, 5 => 1. - px, _ => px };
                let tv = match f { 2 => pz, 3 => 1. - pz, _ => 1. - py };
                if lit {
                    self.light_at(x + px + n[0] * 0.3, y + py + n[1] * 0.3, z + pz + n[2] * 0.3);
                }
                self.w.at(x + px, y + py, z + pz, n[0], n[1], n[2], look.flag, look.col, look.em, la, 0x0f, 1., tu, tv)
            });
            self.w.quad(q[0], q[1], q[2], q[3]);
        }
    }
    fn covered(&self, i: usize) -> u32 {
        (0..6).filter(|&f| self.t.full[self.near(i, f)] != 0).fold(0, |s, f| s | 1 << f)
    }
    fn block(&mut self, at: Spot, v: usize, id: usize) {
        let Spot { x, y, z, i, .. } = at;
        let t = self.t;
        let (fx, fy, fz) = (x as f64, y as f64, z as f64);
        if library(id) {
            let f = t.face[t.what(v as u16)].unwrap();
            let f = [f[0], f[1], f[2]];
            let (s, m) = (t.shape[v] as usize, v >> 8 & 127);
            if t.see[m] > 0 {
                self.pane(at, v, s, f, hex(t.tint[m]), t.see[m], t.body[m], t.picture[m]);
            } else if s == 0 {
                self.whole(at, id, f, WHITE, 0., 0);
            } else {
                self.parts(at, s, Look { f, col: WHITE, flag: F_BLOCK, em: 0. }, self.covered(i));
            }
            return;
        }
        let s = v >> 8 & 127;
        let window = s == 0 || s == S_PANEL_X || s == S_PANEL_Z || s >= 122;
        let Some([f0, f1, f2, tint]) = t.face[id] else { return };
        if t.own[id] && (id != GLASS || window) {
            return;
        }
        let f = [f0, f1, f2];
        let col = if id == GRASS {
            let [r, g, b] = self.tint(x, z);
            rgb(r, g, b)
        } else {
            hex(tint)
        };
        let em = t.glow[id];
        if id == BENCH {
            self.light_at(fx + 0.5, fy + 0.72, fz + 0.5);
            self.prop(at, 0., BENCH | 3 << 8);
            return;
        }
        if id == BED || id == CHEST {
            let b = if id == BED { BED_BOX } else { CHEST_BOX };
            self.cuboid(fx, fy, fz, b.map(f64::from), Look { f, col, flag: F_BLOCK, em: 0. }, 0, true);
            return;
        }
        if id == GLASS && matches!(s, 0 | S_SLAB | S_PANEL_X | S_PANEL_Z) {
            self.pane(at, v, s, f, 0xf6fcf8, WINDOW_GLASS, 0., false); // the gaps in its frame
        }
        if s == 0 {
            self.whole(at, id, f, col, em, 0);
            return;
        }
        let o = self.w.cur;
        if id == GLASS {
            self.w.cur = CUT;
        }
        let look = Look { f, col, flag: if id == GLASS { F_CUT } else { F_BLOCK }, em };
        let skip = self.covered(i);
        match s {
            S_SLOPE..11 => self.slope(fx, fy, fz, s - S_SLOPE, look, skip),
            S_COUNT..S_END => self.shaped(fx, fy, fz, s, look, skip),
            S_CORNER..S_COUNT => self.hip(fx, fy, fz, s - S_CORNER & 3, s >= S_VALLEY, look, skip),
            S_FENCE => {
                self.cuboid(fx, fy, fz, [0.38, 0., 0.38, 0.62, 1., 0.62], look, skip & 12, true);
                for d in [0, 1, 4, 5] {
                    let n = self.near(i, d);
                    if !(n >> 8 & 127 == S_FENCE && t.kind[n] == CUBE) && t.full[n] == 0 {
                        continue;
                    }
                    for h in [0.35, 0.72] {
                        let span = |plus: usize, minus: usize| if d == plus { (0.62, 1.) } else if d == minus { (0., 0.38) } else { (0.44, 0.56) };
                        let (x, z) = (span(0, 1), span(4, 5));
                        self.cuboid(fx, fy, fz, [x.0, h, z.0, x.1, h + 0.14, z.1], look, if d < 2 { 3 } else { 48 }, true);
                    }
                }
            }
            _ => self.parts(at, s, look, skip),
        }
        self.w.cur = o;
    }
    fn parts(&mut self, at: Spot, s: usize, look: Look, skip: u32) {
        for b in &self.t.boxes[if s < S_COUNT { s } else { 0 }] {
            let rim = [b[3] == 1., b[0] == 0., b[4] == 1., b[1] == 0., b[5] == 1., b[2] == 0.];
            let hidden = (0..6).filter(|&f| skip >> f & 1 != 0 && rim[f]).fold(0, |s, f| s | 1 << f);
            self.cuboid(at.x as f64, at.y as f64, at.z as f64, b.map(f64::from), look, hidden, true);
        }
    }
    /// Faces of something that lets light through, see glass.frag. Between two pieces of the same material there are none.
    fn pane(&mut self, at: Spot, v: usize, s: usize, layers: [u32; 3], tint: u32, how: u32, body: f64, picture: bool) {
        let Spot { x, y, z, i, .. } = at;
        let t = self.t;
        let o = std::mem::replace(&mut self.w.cur, WATER);
        let own = t.what(v as u16);
        for b in &t.boxes[s] {
            let rims = [b[3] == 1., b[0] == 0., b[4] == 1., b[1] == 0., b[5] == 1., b[2] == 0.];
            for (f, rim) in rims.into_iter().enumerate() {
                let n = self.near(i, f);
                let other = t.shape[n] as usize;
                if rim && (t.full[n] != 0 || t.what(n as u16) == own && (other == 0 || other == s && !(s == S_SLAB && f == 3))) {
                    continue;
                }
                let r = if rim { 0.5 } else { 0. };
                // the middle is worked out in single precision, as Java does
                let mid = |p: i32, k: usize| (p as f32 + (b[k] + b[k + 3]) / 2.) as f64 + DIR[f][k] as f64 * r;
                self.light_at(mid(x, 0), mid(y, 1), mid(z, 2));
                let wet = rim && n & 255 == WATER_;
                self.wet_panes += i32::from(wet);
                self.panes += 1;
                let q: [u32; 4] = std::array::from_fn(|q| {
                    let (u, w) = uv(q);
                    let c = corner(f, u, w);
                    let [px, py, pz] = std::array::from_fn(|k| b[k] as f64 + c[k] * (b[k + 3] - b[k]) as f64);
                    let d = DIR[f].map(f64::from);
                    let la = layers[match f { 2 => 0, 3 => 2, _ => 1 }];
                    self.w.at(x as f64 + px, y as f64 + py, z as f64 + pz, d[0], d[1], d[2], F_GLASS, tint, body, la, how | if wet { 8 } else { 0 } | if picture { 16 } else { 0 }, 1., if f < 2 { pz } else { px }, if f == 2 || f == 3 { pz } else { 1. - py })
                });
                self.w.quad(q[0], q[1], q[2], q[3]);
            }
        }
        self.w.cur = o;
    }
    /// Anything from Shapes: its faces one after another, without those that lie against a whole block.
    fn shaped(&mut self, x: f64, y: f64, z: f64, s: usize, look: Look, skip: u32) {
        let bevel = if (S_ROUND..S_ROUND + 3).contains(&s) || s == S_DOME || s == S_BALL { 0 } else { 0x0f };
        for a in &self.t.shapes[s] {
            if a.side >= 0 && skip >> a.side & 1 != 0 {
                continue;
            }
            let first = self.w.next();
            for c in &a.corners {
                self.light_at(x + c[0] + c[3] * 0.3, y + c[1] + c[4] * 0.3, z + c[2] + c[5] * 0.3);
                self.w.at(x + c[0], y + c[1], z + c[2], c[3], c[4], c[5], look.flag, look.col, look.em, look.f[a.lay], bevel, 1., c[6], c[7]);
            }
            if a.corners.len() == 4 {
                self.w.quad(first, first + 1, first + 2, first + 3);
            } else {
                self.w.tri(first, first + 1, first + 2);
            }
        }
    }
    fn slope(&mut self, x: f64, y: f64, z: f64, d: usize, look: Look, skip: u32) {
        // u runs up the slope, c runs across it
        let (ux, uz) = [(1., 0.), (-1., 0.), (0., 1.), (0., -1.)][d];
        let (cx, cz) = (-uz, ux);
        let low = |a: f64| if a < 0. { 1. } else { 0. };
        let (ox, oz, r) = (low(ux) + low(cx), low(uz) + low(cz), 0.5f64.sqrt());
        let Look { f, col, flag, em } = look;
        let q = [(0., 0.), (0., 1.), (1., 1.), (1., 0.)].map(|(a, c)| {
            let (px, pz) = (ox + ux * a + cx * c, oz + uz * a + cz * c);
            self.light_at(x + px - ux * 0.3, y + a + 0.4, z + pz - uz * 0.3);
            self.w.at(x + px, y + a, z + pz, -ux * r, r, -uz * r, flag, col, em, f[0], 0x05, 1., c, 1. - a)
        });
        self.w.quad(q[0], q[1], q[2], q[3]);
        let face = |x: f64, z: f64| if x > 0. { 0 } else if x < 0. { 1 } else if z > 0. { 4 } else { 5 };
        self.cuboid(x, y, z, [0., 0., 0., 1., 1., 1.], look, 63 ^ (1 << face(ux, uz) | 8) | skip, true);
        for side in 0..2 {
            let (nx, nz) = if side == 0 { (-cx, -cz) } else { (cx, cz) };
            if skip >> face(nx, nz) & 1 != 0 {
                continue;
            }
            let t = [(0., 0.), (1., 0.), (1., 1.)].map(|(a, h)| {
                let (px, pz) = (ox + ux * a + cx * side as f64, oz + uz * a + cz * side as f64);
                self.light_at(x + px + nx * 0.3, y + h, z + pz + nz * 0.3);
                self.w.at(x + px, y + h, z + pz, nx, 0., nz, flag, col, em, f[1], 0, 1., a, 1. - h)
            });
            if side == 0 { self.w.tri(t[0], t[2], t[1]) } else { self.w.tri(t[0], t[1], t[2]) }
        }
    }
    /// Corner of a roof: a hip where two slopes meet outside, a valley where they meet inside.
    fn hip(&mut self, x: f64, y: f64, z: f64, d: usize, valley: bool, look: Look, skip: u32) {
        let hx: f64 = if d == 0 || d == 3 { 1. } else { 0. };
        let hz: f64 = if d < 2 { 1. } else { 0. };
        let (lx, lz, r, vv) = (1. - hx, 1. - hz, 0.5f64.sqrt(), if valley { 1. } else { 0. });
        let Look { f, col, flag, em } = look;
        // the hip line runs from the low corner to the high one
        for half in 0..2 {
            let along_x = half == 0; // this half rises with x (valley) or with z (hip)
            let (a, b) = ([lx, 0., lz], [hx, 1., hz]);
            let m = if along_x { [hx, vv, lz] } else { [lx, vv, hz] };
            let rises_x = along_x == valley;
            let nx = if rises_x { if hx > 0.5 { -r } else { r } } else { 0. };
            let nz = if rises_x { 0. } else if hz > 0.5 { -r } else { r };
            let q = [a, m, b].map(|p| {
                self.light_at(x + p[0] + nx * 0.4, y + p[1] + 0.4, z + p[2] + nz * 0.4);
                let (run, across) = if rises_x { (if hx > 0.5 { p[0] } else { 1. - p[0] }, p[2]) } else { (if hz > 0.5 { p[2] } else { 1. - p[2] }, p[0]) };
                self.w.at(x + p[0], y + p[1], z + p[2], nx, r, nz, flag, col, em, f[0], 0, 1., across, 1. - run)
            });
            let (ux, uz, wx, wz) = (m[0] - a[0], m[2] - a[2], b[0] - a[0], b[2] - a[2]);
            if uz * wx - ux * wz > 0. { self.w.tri(q[0], q[1], q[2]) } else { self.w.tri(q[0], q[2], q[1]) }
        }
        let (fx, fz) = (if hx > 0.5 { 0 } else { 1 }, if hz > 0.5 { 4 } else { 5 });
        let hidden = if valley { 63 ^ (1 << fx | 1 << fz | 8) } else { 63 ^ 8 };
        self.cuboid(x, y, z, [0., 0., 0., 1., 1., 1.], look, hidden | skip, true);
        // the two sides that are triangles: for a hip those at the high corner, for a valley the opposite ones
        for k in 0..2 {
            let sx = k == 0;
            let side = if sx { fx } else { fz } ^ i32::from(valley);
            if skip >> side & 1 != 0 {
                continue;
            }
            let at = if sx { if valley { lx } else { hx } } else if valley { lz } else { hz };
            let n: f64 = if at > 0.5 { 1. } else { -1. };
            let (lo, h0) = if sx { ([at, 0., lz], [at, 0., hz]) } else { ([lx, 0., at], [hx, 0., at]) };
            let (nx, nz) = if sx { (n, 0.) } else { (0., n) };
            let q = [lo, h0, [h0[0], 1., h0[2]]].map(|p| {
                self.light_at(x + p[0] + if sx { n * 0.3 } else { 0. }, y + p[1], z + p[2] + if sx { 0. } else { n * 0.3 });
                self.w.at(x + p[0], y + p[1], z + p[2], nx, 0., nz, flag, col, em, f[1], 0, 1., if sx { p[2] } else { p[0] }, 1. - p[1])
            });
            let c = if sx { (h0[2] - lo[2]) * -n } else { (h0[0] - lo[0]) * n };
            if c > 0. { self.w.tri(q[0], q[1], q[2]) } else { self.w.tri(q[0], q[2], q[1]) }
        }
    }

    // ------------------------------------------------------------ furnishings
    fn fixture(&mut self, at: Spot, v: usize, id: usize) {
        if self.t.own[id] && !self.t.mass[id] {
            return;
        }
        self.w.stand = if self.t.mass[id] { 128 } else { 0 };
        self.fixed(at, v, id);
        self.w.stand = 0;
    }
    fn fixed(&mut self, at: Spot, v: usize, id: usize) {
        let Spot { x, y, z, i, rb, .. } = at;
        let mut gy = if self.kind(i - 1) == SMOOTH { self.ground_y(rb, y) - y as f64 } else { 0. };
        let (x, y, z) = (x as f64, y as f64, z as f64);
        self.light_at(x + 0.5, y + 0.5, z + 0.5);
        let m = v >> 8 & 127;
        let dark = rgb(84., 80., 92.);
        if self.t.hangs[id] {
            gy = 0.;
        } else {
            let top = self.t.top[self.b(i - 1) & 255];
            if top > 0. && id != TABLE {
                gy = top - 1.;
            }
        }
        if id >= PROPS {
            self.prop(at, gy, v);
            return;
        }
        let plain = |col: u32, em: f64| Look { f: [0; 3], col, flag: F_PLAIN, em };
        if id == TORCH {
            self.cuboid(x, y, z, [0.44, gy - 0.1, 0.44, 0.56, gy + 0.55, 0.56], plain(rgb(140., 96., 58.), 0.), 0, false);
            self.cuboid(x, y, z, [0.4, gy + 0.5, 0.4, 0.6, gy + 0.66, 0.6], plain(rgb(255., 178., 70.), 1.), 0, false);
            self.cuboid(x, y, z, [0.45, gy + 0.66, 0.45, 0.55, gy + 0.8, 0.55], plain(rgb(255., 236., 150.), 1.), 0, false);
        } else if id == LANTERN {
            self.cuboid(x, y, z, [0.3, gy, 0.3, 0.7, gy + 0.08, 0.7], plain(dark, 0.), 0, false);
            self.cuboid(x, y, z, [0.34, gy + 0.08, 0.34, 0.66, gy + 0.46, 0.66], plain(rgb(255., 206., 110.), 1.), 0, false);
            self.cuboid(x, y, z, [0.28, gy + 0.46, 0.28, 0.72, gy + 0.55, 0.72], plain(dark, 0.), 0, false);
            self.cuboid(x, y, z, [0.42, gy + 0.55, 0.42, 0.58, gy + 0.68, 0.58], plain(dark, 0.), 0, false);
        } else if id == DOOR {
            let b = DOORS[if m & 4 != 0 { m & 3 ^ 2 } else { m & 3 }];
            let la = if m & 8 != 0 { X_DOOR_HI } else { X_DOOR_LO };
            for q in 0..6 {
                let j = i.wrapping_add_signed(N6[q]) & SEEN;
                if !self.solid(j) {
                    self.w.ls = self.w.ls.max(self.a.sky[j] as f64 / 15. * 0.9);
                }
            }
            self.cuboid(x, y, z, b.map(f64::from), Look { f: [la; 3], col: WHITE, flag: F_BLOCK, em: 0. }, 0, false);
        } else {
            // a ladder
            let (s, e) = (m & 3, 0.07);
            let o = std::mem::replace(&mut self.w.cur, CUT);
            let q: [u32; 4] = std::array::from_fn(|k| {
                let (u, w) = uv(k);
                let px = [e, 1. - e, u, u][s];
                let pz = [u, u, e, 1. - e][s];
                self.w.at(x + px, y + w, z + pz, [1., -1., 0., 0.][s], 0., [0., 0., 1., -1.][s], F_CUT, WHITE, 0., X_LADDER, 0, 1., u, 1. - w)
            });
            self.w.quad(q[0], q[1], q[2], q[3]);
            self.w.cur = o;
        }
    }
    /// A complete picture on one side of a part.
    fn panel(&mut self, x: f64, y: f64, z: f64, b: &[f64], f: usize, layer: u32, col: u32) {
        let n = DIR[f].map(f64::from);
        let q: [u32; 4] = std::array::from_fn(|k| {
            let (u, w) = uv(k);
            let c = corner(f, u, w);
            let oak = layer == X_P_OAK;
            let (tu, tv) = if oak { (w, 0.25 * (f % 4) as f64 + 0.02 + 0.21 * u) } else { (u, 1. - w) };
            self.w.at(x + b[0] + (b[3] - b[0]) * c[0], y + b[1] + (b[4] - b[1]) * c[1], z + b[2] + (b[5] - b[2]) * c[2], n[0], n[1], n[2], F_BLOCK, col, 0., layer, 0, 1., tu, tv)
        });
        self.w.quad(q[0], q[1], q[2], q[3]);
    }
    /// A furnishing, see Props.
    fn prop(&mut self, at: Spot, gy: f64, v: usize) {
        let (x, y, z) = (at.x as f64, at.y as f64, at.z as f64);
        let t = self.t;
        let id = v & 255;
        let Some(parts) = &t.props[if id == SIGN { 256 + (v >> 10 & 15) } else { id }] else { return };
        let side = v >> 8 & 3;
        for a in parts {
            let p = &a.p;
            let dye = t.dye[v >> 10 & 15];
            let c = match a.dye {
                0 => a.col,
                1 => dye,
                _ => {
                    let part = |s: u32| ((dye >> s & 255) as f64 * 0.62) as u32;
                    part(16) << 16 | part(8) << 8 | part(0)
                }
            };
            let col = hex(c);
            let mut q = [p[0], p[1], p[2], 0., 0., 0.];
            turn(side, &mut q[..3]);
            if id == BENCH && a.tex == X_P_OAK && p[4] - p[1] > 0.6 {
                // upright posts use a single board, with its grain along the leg
                for f in 0..6 {
                    self.panel(x, y, z, p, f, X_P_OAK, col);
                }
                continue;
            }
            if id == BENCH && (a.tex == X_BENCH_TOP || a.tex == X_BENCH_SIDE) {
                let f = if a.tex == X_BENCH_TOP { 2 } else if p[2] < 0.5 { 5 } else { 4 };
                let back = if f == 2 { rgb(212., 200., 170.) } else { rgb(83., 53., 33.) };
                self.cuboid(x, y, z, p[..6].try_into().unwrap(), Look { f: [0; 3], col: back, flag: F_PLAIN, em: 0. }, 1 << f, false);
                self.panel(x, y, z, p, f, a.tex, col);
                continue;
            }
            if a.kind != 2 {
                q[3..].copy_from_slice(&p[3..6]);
            }
            match a.kind {
                0 => {
                    turn(side, &mut q[3..]);
                    let b = [q[0].min(q[3]), q[1], q[2].min(q[5]), q[0].max(q[3]), q[4], q[2].max(q[5])];
                    self.cuboid(x, y + gy, z, b, Look { f: [a.tex; 3], col, flag: if a.tex == 0 { F_PLAIN } else { F_BLOCK }, em: a.glow }, 0, false);
                }
                1 => {
                    turn(side, &mut q[3..]);
                    self.w.frustum(t, [x + q[0], y + gy + q[1], z + q[2]], [x + q[3], y + gy + q[4], z + q[5]], p[6], p[7], a.n, a.tex, col, if a.tex == 0 { F_PLAIN } else { F_BARK }, a.glow, 0., 1., p[7] > 0.02);
                }
                2 => self.w.dome(t, x + q[0], y + gy + q[1], z + q[2], p[3], p[4], col, mix(0, col, 0.75), a.glow),
                _ => {
                    turn_dir(side, &mut q[3..]);
                    let l = (q[3] * q[3] + q[4] * q[4] + q[5] * q[5]).sqrt();
                    self.w.shard(t, x + q[0], y + gy + q[1], z + q[2], q[3] / l, q[4] / l, q[5] / l, p[6], p[7], [c >> 16 & 255, c >> 8 & 255, c & 255].map(f64::from), a.glow);
                }
            }
        }
    }
    /// Where the dark parts are left out, black panes close the holes through which one would look into nothing.
    fn plugs(&mut self) {
        let a = self.a;
        self.w.ls = 1. / 255.;
        self.w.lw = 0.;
        self.w.lc = 0.;
        for z in 0..CS {
            for x in 0..CS {
                let c = P + x + RS * (P + z);
                let b = H * c;
                for y in 1..=(a.top[c] + 1).min(H as i32 - 2) as usize {
                    let i = b + y;
                    if a.sky[i] == 0 || a.sky[i] > 4 || self.solid(i) {
                        continue;
                    }
                    for f in 0..6 {
                        let j = i.wrapping_add_signed(N6[f]);
                        if a.sky[j & SEEN] != 0 || self.solid(j) {
                            continue;
                        }
                        let q: [u32; 4] = std::array::from_fn(|k| {
                            let (u, w) = uv(k);
                            let c = corner(f, u, w);
                            self.w.at(x as f64 + c[0], y as f64 + c[1], z as f64 + c[2], -DIR[f][0] as f64, -DIR[f][1] as f64, -DIR[f][2] as f64, F_PLAIN, 0x101010, 0., 0, 0, 1., 0., 0.)
                        });
                        self.w.quad(q[0], q[3], q[2], q[1]);
                    }
                }
            }
        }
    }
}
