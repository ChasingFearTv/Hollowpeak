#[allow(unused_imports)]
use crate::prelude::*;
use crate::engine::anim::skinned::{self as k3, mix, mul, Skinned, T, V};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

/// The new body of the hero (art/player_character): a man and a woman on one skeleton, with their own clips. What happens in the game is still decided by the
/// old skeleton, which also carries all clothes. Every frame the clips (or, where there are none yet, the old pose) turn the new bones; then the old bones are
/// laid along the new ones, so that clothes, armour, shields, blows and falling bodies fit what is seen. Options.hero switches back to the old body.
pub struct Avatar;

/// What a figure in the world does: weights of these add up to one.
const RELAXED: usize = 0;
const READY: usize = 1;
const RUN: usize = 2;
const CROUCH: usize = 3;
const SNEAK: usize = 4;
const JUMP: usize = 5;
const WORLD: [&str; 6] = ["Idle_Relaxed", "Idle_Ready", "Run_Stride", "Crouch_Idle", "Sneak_Walk", "Jump_Airborne"];
/// How things are held.
pub const GRIP: usize = 0;
const TWO: usize = 1;
const POLE: usize = 2;
const STAFF: usize = 3;
const PALM: usize = 4;
const HOLDS: [&str; 5] = ["Hold_Grip", "Hold_TwoHanded", "Hold_Polearm", "Hold_Staff", "Hold_PalmUp"];
const SEEN: [&str; 7] = ["1P_Hold_Grip", "1P_Hold_TwoHanded", "1P_Hold_Polearm", "1P_Hold_Staff", "1P_Hold_PalmUp", "1P_Idle", "1P_Combat_Ready"];
/// Metres a second at which the ground passes below these clips.
const RUN_SPEED: f64 = 3.3;
const SNEAK_SPEED: f64 = 0.85;
const HEAD_ZONE: i32 = 7;
/// Zones of the bands, which the old body does not have.
const BELT: i32 = 12;
const WRISTS: i32 = 13;
const ANKLES: i32 = 14;
/// Count this up when the way the sheet is painted changes: kept sheets are then painted again.
const PAINTED: i64 = 2;
/// Kinds of surface that only the new body has, see res/shaders/avatar.glsl: painted skin that lives, and its eyes.
const HIDE: i32 = 25;
const EYES: i32 = 26;
/// A corner with this cap is followed by a second one that says where it belongs on the old body, and how it moves and is coloured there.
const MORE: i32 = 31;
/// The round of the left and the right shoulder: parts of the trunk, but the arms bring them along where only arms are drawn.
const ROUND: i32 = 10;
/// For every part that can be cut off, the one it hangs on, see Biped.rig.
const HANGS: [i32; 10] = [0, 0, 0, 2, 0, 4, 0, 6, 0, 8];
/// The shapes as they were made, for the checks: a mesh forgets its own once it is on the graphics card.
#[cfg(feature = "tests")]
static SHAPES: std::sync::LazyLock<Mutex<HashMap<usize, (Arr<i32>, Arr<i32>)>>> = std::sync::LazyLock::new(|| Mutex::new(HashMap::new()));
/// Side of a picture sheet, as in Models.
const SHEET: i32 = Models::S;

/// Numbers of the joints that are asked for by name, left and right.
struct Joints {
    hips: usize,
    spine: usize,
    chest: usize,
    neck: usize,
    head: usize,
    camera: usize,
    float: usize,
    second: usize,
    clav: [usize; 2],
    arm: [usize; 2],
    arm_half: [usize; 2],
    fore: [usize; 2],
    fore_half: [usize; 2],
    fore_full: [usize; 2],
    hand: [usize; 2],
    grip: [usize; 2],
    leg: [usize; 2],
    shin: [usize; 2],
    foot: [usize; 2],
    toe: [usize; 2],
    fingers: [Vec<usize>; 2],
}

pub struct Kit {
    sk: Arc<Skinned>,
    j: Joints,
    world: [usize; 6],
    holds: [usize; 5],
    seen: [usize; 7],
    reach: usize,
    seen_reach: usize,
    /// For the man and the woman: body without its head near and far, hair, and heads with each kind of ears near and far.
    body: [[Ref<bodies::Mesh>; 2]; 2],
    hair: [Ref<bodies::Mesh>; 2],
    /// For both sexes, near and far: what closes the cut through every joint, on both sides of it. The neck of a head without its body lies apart.
    wounds: [[Vec<Ref<bodies::Mesh>>; 2]; 2],
    napes: [[Ref<bodies::Mesh>; 2]; 2],
    heads: [[[Ref<bodies::Mesh>; 2]; 3]; 2],
    /// The way from the head of the old body to the new one.
    /// For both sexes and every kind of ears: where they were on the old head, how much further than the head around them they moved and which way they look
    /// there; the box around them.
    ears: [[(Vec<[[f32; 3]; 3]>, V, V); 3]; 2],
    /// For both sexes the bare skin of the body at rest, place and way, and what lies in every cube of 3 cm.
    skin: [(Vec<[V; 2]>, HashMap<[i32; 3], Vec<u32>>); 2],
    warp: [Warp; 2],
    /// For both sexes, in cubes of 8 mm of the old head: places of the skin and how much further than the warp they moved.
    skins: [HashMap<[i32; 3], Vec<[[f32; 3]; 2]>>; 2],
    /// Places on the old heads and how jaw and lids move them there, for beards and jewellery.
    moves: [Vec<([f32; 3], i32)>; 2],
    /// Muscles and other soft parts, which have bones of their own after all joints.
    soft: Vec<Soft>,
    shells: Mutex<HashMap<usize, Arc<Shell>>>,
}

/// A soft part of the old body where it lies on the new one.
struct Soft {
    /// The joint it hangs on.
    up: usize,
    /// Place at rest, and its tip, on the old body; the place on the new one.
    c: V,
    e: V,
    at: V,
    reach: f64,
}

/// A smooth way from some places to others (made by art/player_character/scripts/face_map.py).
struct Warp {
    a: Vec<[f32; 3]>,
    c: Vec<[f32; 3]>,
}
impl Warp {
    fn at(&self, p: &V) -> V {
        let q = p.map(|x| x as f32);
        let n = self.a.len();
        let mut o = [0f32; 3];
        for (a, c) in self.a.iter().zip(&self.c) {
            let d = [q[0] - a[0], q[1] - a[1], q[2] - a[2]];
            let r = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            for k in 0..3 { o[k] += r * c[k]; }
        }
        let m = &self.c[n..];
        [0, 1, 2].map(|k| p[k] + (o[k] + m[0][k] + q[0] * m[1][k] + q[1] * m[2][k] + q[2] * m[3][k]) as f64)
    }
    /// The place that comes to p.
    fn back(&self, p: &V) -> V {
        let mut x = k3::sub(p, &k3::sub(&self.at(p), p));
        for _ in 0..5 { x = k3::add(&x, &k3::sub(p, &self.at(&x))); }
        x
    }
    /// How a small piece at p is turned and stretched: where x, y and z go.
    fn way(&self, p: &V, at: &V) -> [V; 3] {
        const E: f64 = 0.0015;
        [0, 1, 2].map(|k| {
            let mut q = *p;
            q[k] += E;
            k3::times(&k3::sub(&self.at(&q), at), 1. / E)
        })
    }
}

/// A part of a head as the file has it: 0 skin, 1 eye, 2 lashes, 3 mouth. ear: which kind of ears it is, or -1.
struct Piece {
    kind: i32,
    ear: i32,
    p: Vec<f32>,
    n: Vec<f32>,
    a: Vec<f32>,
    uv: Vec<f32>,
    /// How lids and jaw move it; red of the lips and rim of the lids; stretch; brightness or colour.
    own: Vec<i32>,
    red: Vec<i32>,
    long: Vec<i32>,
    gain: Vec<i32>,
    j: Vec<i32>,
    w: Vec<i32>,
    t: Vec<i32>,
}

/// Reads export/player_head.bin.
struct Heads {
    names: Vec<String>,
    warp: Vec<Warp>,
    /// Man near, man far, woman near, woman far.
    of: Vec<Vec<Piece>>,
}
impl Heads {
    fn read(a: &Arr<i8>) -> Result<Heads, String> {
        let bad = || "player_head.bin is broken".to_string();
        if a.len() < 12 || &a.as_u8()[..4] != b"HPH1" { return Err(bad()); }
        let word = |b: &[u8], i: usize| i32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
        let size = word(a.as_u8(), 4);
        let i = Inflater::new();
        i.set_input(a, 8, a.len() - 8);
        let d = Arr::<i8>::new(size);
        let mut at = 0;
        while at < size {
            let k = i.inflate(&d, at, size - at);
            if k <= 0 { return Err(bad()); }
            at += k;
        }
        let b = d.as_u8();
        let n = word(b, 0) as usize;
        if n + 4 > b.len() { return Err(bad()); }
        let names = String::from_utf8_lossy(&b[4..4 + n]).split('\n').map(|s| s.to_string()).collect();
        let mut at = 4 + n;
        let mut ints = |n: usize| -> Result<Vec<i32>, String> {
            if at + n * 4 > b.len() { return Err(bad()); }
            let v = (0..n).map(|k| word(b, at + k * 4)).collect();
            at += n * 4;
            Ok(v)
        };
        let real = |v: Vec<i32>| -> Vec<f32> { v.into_iter().map(|x| f32::from_bits(x as u32)).collect() };
        let three = |v: Vec<f32>| -> Vec<[f32; 3]> { v.chunks(3).map(|c| [c[0], c[1], c[2]]).collect() };
        let (mut warp, mut of) = (Vec::new(), Vec::new());
        for k in 0..4 {
            if k % 2 == 0 {
                let n = ints(1)?[0] as usize;
                let a = three(real(ints(n * 3)?));
                warp.push(Warp { a, c: three(real(ints(n * 3 + 12)?)) });
            }
            let mut all = Vec::new();
            for _ in 0..ints(1)?[0] {
                let h = ints(4)?;
                let n = h[2] as usize;
                all.push(Piece { kind: h[0], ear: h[1], p: real(ints(n * 3)?), n: real(ints(n * 3)?), a: real(ints(n * 3)?), uv: real(ints(n * 2)?), own: ints(n)?,
                    red: ints(n)?, long: ints(n)?, gain: ints(n)?, j: ints(n)?, w: ints(n)?, t: ints(h[3] as usize * 3)? });
            }
            of.push(all);
        }
        Ok(Heads { names, warp, of })
    }
}

/// Where the painted clothes end. They are modelled 4 mm thick: the small wall at their end would show as a line on bare skin.
struct Hems {
    at: Vec<V>,
    nor: Vec<V>,
    covered: Vec<bool>,
    /// How far it is from every corner to the nearest one of the other kind, covered or bare; at most CELL.
    far: Vec<f64>,
    cells: HashMap<[i32; 3], Vec<usize>>,
}
impl Hems {
    const CELL: f64 = 0.03;
    fn new(g: &Skinned, on: f64, covered: &dyn Fn(f64, f64) -> i32) -> Hems {
        let mut h = Hems { at: Vec::new(), nor: Vec::new(), covered: Vec::new(), far: Vec::new(), cells: HashMap::new() };
        for p in &g.prims {
            let m = if p.material < 0 { "" } else { g.materials[p.material as usize].name.as_str() };
            if !["body_torso", "body_arms", "body_legs"].contains(&m) { continue; }
            for c in 0..p.pos.len() {
                let n = k3::add(&p.nor[c], &k3::times(&p.key_nor[c], on));
                h.at.push(k3::add(&p.pos[c], &k3::times(&p.key_pos[c], on)));
                h.nor.push(k3::times(&n, 1. / k3::len(&n).max(1e-9)));
                h.covered.push(covered((p.uv[c][0] + on) / 2., p.uv[c][1] / 2.) > 0);
            }
        }
        for (i, a) in h.at.iter().enumerate() { h.cells.entry(Hems::cell(a)).or_default().push(i); }
        h.far = (0..h.at.len()).map(|i| h.edge(&h.at[i], h.covered[i])).collect();
        h
    }
    fn cell(a: &V) -> [i32; 3] { [0, 1, 2].map(|k| (a[k] / Hems::CELL).floor() as i32) }
    fn around(&self, a: &V, mut f: impl FnMut(usize, f64)) {
        let c = Hems::cell(a);
        for x in -1..2 { for y in -1..2 { for z in -1..2 {
            for &i in self.cells.get(&[c[0] + x, c[1] + y, c[2] + z]).map_or(&[][..], |v| &v[..]) {
                let d = k3::len(&k3::add(&self.at[i], &k3::times(a, -1.)));
                if d < Hems::CELL { f(i, d); }
            }
        } } }
    }
    fn edge(&self, a: &V, covered: bool) -> f64 {
        let mut far = Hems::CELL;
        self.around(a, |i, d| if self.covered[i] != covered && d < far { far = d; });
        far
    }
    /// The way bare skin looks at a place, taken from what lies around it, and how much of that is needed: 1 at the end of the clothes, 0 away from it.
    fn at(&self, a: &V, covered: bool) -> (V, f64) {
        let near = ((0.016 - self.edge(a, covered)) / 0.009).clamp(0., 1.);
        if near <= 0. { return ([0.; 3], 0.); }
        let (mut way, mut sum) = ([0.; 3], [0.; 3]);
        self.around(a, |i, d| if d < 0.012 { way = k3::add(&way, &self.nor[i]); });
        let size = k3::len(&way).max(1e-9);
        self.around(a, |i, d| {
            // not the wall itself, and nothing of the other leg or the arm beside it
            if self.far[i] < 0.007 || k3::dot(&self.nor[i], &way) < 0.3 * size { return; }
            sum = k3::add(&sum, &k3::times(&self.nor[i], (1. - d / Hems::CELL).powi(2)));
        });
        let size = k3::len(&sum);
        if size < 1e-6 { ([0.; 3], 0.) } else { (k3::times(&sum, 1. / size), near) }
    }
}

/// Corners and triangles of a mesh that is being made.
#[derive(Default)]
struct Net {
    v: Vec<i32>,
    t: Vec<i32>,
}
impl Net {
    /// One corner; returns its number. word: how it is painted.
    fn corner(&mut self, p: &V, n: &V, col: i32, bones: i32, pull: i32, flags: i32, word: i32) -> i32 {
        let at = (self.v.len() / 9) as i32;
        self.v.extend([(p[0] as f32).to_bits() as i32, (p[1] as f32).to_bits() as i32, (p[2] as f32).to_bits() as i32, Sculpt::oct(n[0], n[1], n[2]), col, bones, pull, flags,
            word]);
        at
    }
    /// What the corner before this is on the old body. soft: soft parts that take it along, and how much of each.
    fn more(&mut self, a: &V, own: i32, red: i32, long: i32, gain: i32, soft: (i32, i32)) {
        self.v.extend([(a[0] as f32).to_bits() as i32, (a[1] as f32).to_bits() as i32, (a[2] as f32).to_bits() as i32, own, red, long, gain, soft.0, soft.1]);
    }
    fn part(&self, c: i32) -> i32 { self.v[c as usize * 9 + 7] & 31 }
    fn at(&self, c: i32) -> V { [0, 1, 2].map(|k| f32::from_bits(self.v[c as usize * 9 + k] as u32) as f64) }
    /// A triangle between two parts goes with the outer one, so that a cut leaves no gap and runs along a row of corners instead of zigzagging between two.
    /// made: corners that are there twice.
    fn whole(&mut self, t: [i32; 3], made: &mut HashMap<(i32, i32), i32>) -> [i32; 3] {
        let p = t.map(|c| self.part(c));
        if p[0] == p[1] && p[0] == p[2] { return t; }
        let all = p.into_iter().max_by_key(|p| if *p < ROUND { *p } else { 0 }).unwrap();
        t.map(|c| if self.part(c) == all { c } else {
            *made.entry((c, all)).or_insert_with(|| {
                let (n, from) = ((self.v.len() / 9) as i32, c as usize * 9);
                self.v.extend_from_within(from..from + 18);
                self.v[n as usize * 9 + 7] = self.v[n as usize * 9 + 7] & !31 | all;
                n
            })
        })
    }
    /// The rings of corners where the triangles with these parts end, in the direction of their edges. open: where nothing follows at all, otherwise only where
    /// other parts do.
    fn rims(&self, tri: &[i32], of: &dyn Fn(i32) -> bool, open: bool) -> Vec<Vec<i32>> {
        let cell = |c: i32| self.at(c).map(|x| (x / 2e-5).round() as i32);
        let mut edges = HashMap::<([i32; 3], [i32; 3]), (bool, i32)>::new();
        for t in tri.chunks(3) {
            let mine = of(self.part(t[0]));
            for k in 0..3 { edges.insert((cell(t[k]), cell(t[(k + 1) % 3])), (mine, t[k])); }
        }
        let mut next = HashMap::<[i32; 3], Vec<([i32; 3], i32)>>::new();
        let mut order = Vec::new();
        for t in tri.chunks(3) {
            for k in 0..3 {
                let (a, b) = (cell(t[k]), cell(t[(k + 1) % 3]));
                if a == b || !edges[&(a, b)].0 { continue; }
                if match edges.get(&(b, a)) { Some(o) => !open && !o.0, None => open } { next.entry(a).or_default().push((b, t[k])); order.push(a); }
            }
        }
        let mut rings = Vec::new();
        for start in order {
            let (mut way, mut a) = (Vec::<([i32; 3], i32)>::new(), start);
            while let Some((b, c)) = next.get_mut(&a).and_then(|v| v.pop()) {
                way.push((a, c));
                a = b;
                // a ring that touches itself is two rings
                if let Some(i) = way.iter().position(|x| x.0 == a) {
                    let ring: Vec<i32> = way.drain(i..).map(|x| x.1).collect();
                    if ring.len() > 2 { rings.push(ring); }
                }
            }
        }
        rings
    }
    /// Flesh and bone across such a ring, for this part. Its outermost corners are those of the skin and move with them in every way. back: how far the bone lies
    /// behind the middle, as a share of the size.
    fn close(&mut self, from: &Net, ring: &[i32], part: i32, back: f64) {
        // around a ring: how far inside, where that is in the picture (bone inside 0.30 and its skin up to 0.40, see body.frag), how high, colour
        const LAYERS: [(f64, f64, f64, i32); 9] = [(1., 1., 0., 0x8ca4dc), (0.95, 0.95, 0.03, 0x6878c8), (0.86, 0.86, 0.06, 0x443ab8), (0.66, 0.72, 0., 0x352c98), (0.46, 0.56, 0.04, 0x3c34a8),
            (0.28, 0.41, 0.02, 0x352c98), (0.21, 0.31, 0.04, 0xffffff), (0.19, 0.29, 0.14, 0xffffff), (0.10, 0.14, 0.11, 0xffffff)];
        let n = ring.len();
        let ring: Vec<&[i32]> = ring.iter().rev().map(|c| &from.v[*c as usize * 9..*c as usize * 9 + 18]).collect();
        let place = |c: &[i32], o: usize| [0, 1, 2].map(|k| f32::from_bits(c[o + k] as u32) as f64);
        let byte = |v: i32, k: usize| (v as u32 >> (k * 8) & 255) as f64;
        let mid = |o: usize| k3::times(&ring.iter().fold([0.; 3], |s, c| k3::add(&s, &place(c, o))), 1. / n as f64);
        let (m, m_old) = (mid(0), mid(9));
        let out = (0..n).fold([0.; 3], |s, i| k3::add(&s, &k3::cross(&k3::sub(&place(ring[i], 0), &m), &k3::sub(&place(ring[(i + 1) % n], 0), &m))));
        let out = k3::times(&out, 1. / k3::len(&out).max(1e-12));
        let size = ring.iter().map(|c| k3::len(&k3::sub(&place(c, 0), &m))).sum::<f64>() / n as f64;
        let share = |c: &[i32], by: f64, all: &mut Vec<(i32, f64)>| for k in 0..4 {
            let (j, w) = (byte(c[5], k) as i32, byte(c[6], k) / 255. * by);
            if w <= 0. { continue; }
            match all.iter_mut().find(|x| x.0 == j) { Some(x) => x.1 += w, None => all.push((j, w)) }
        };
        let mut middle = Vec::new();
        for c in &ring { share(c, 1. / n as f64, &mut middle); }
        let bone = [0., 0., -back * size];
        let (start, first) = (self.v.len() / 9, self.t.len());
        for (r, seen, high, col) in LAYERS.iter().copied().chain([(0., 0., 0.10, 0xffffff)]) {
            for (i, c) in ring.iter().enumerate() {
                let turn = i as f64 / n as f64 * std::f64::consts::TAU;
                let torn = if r > 0.25 && r < 0.99 { 0.022 * ((turn * 5. + r * 9.).sin() + (turn * 11. - r * 23.).sin()) } else { 0. };
                let go = |a: &V, m: &V| k3::add(&k3::add(&k3::lerp(m, a, r), &k3::times(&bone, 1. - r)), &k3::times(&out, (high + torn) * size));
                let (at, old) = if r == 1. { (place(c, 0), place(c, 9)) } else { (go(&place(c, 0), &m), go(&place(c, 9), &m_old)) };
                let (bones, pull) = if r == 1. { (c[5], c[6]) } else {
                    let mut all: Vec<(i32, f64)> = middle.iter().map(|x| (x.0, x.1 * (1. - r))).collect();
                    share(c, r, &mut all);
                    all.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
                    all.resize(4, (0, 0.));
                    (bytes4([0, 1, 2, 3].map(|k| all[k].0)), pulls(&[0, 1, 2, 3].map(|k| all[k].1)))
                };
                self.corner(&at, &out, col, bones, pull, part | MORE << 5 | Sculpt::STUMP << 16, word(0.5 + 0.5 * seen * turn.cos(), 0.5 + 0.5 * seen * turn.sin()));
                let soft = bytes4([0, 1, 2, 3].map(|k| (byte(c[17], k) * r).round() as i32));
                self.more(&old, 0, 0x8000, c[14], PLAIN_LONG, (c[16], soft));
            }
        }
        for l in 0..LAYERS.len() {
            for i in 0..n {
                let [a, b] = [i, (i + 1) % n].map(|k| (start + (l * n + k) * 2) as i32);
                let under = n as i32 * 2;
                self.t.extend([a, b, b + under]);
                if l + 1 < LAYERS.len() { self.t.extend([a, b + under, a + under]); }
            }
        }
        // light falls on it as it lies
        let mut way = vec![[0.; 3]; (self.v.len() / 9 - start) / 2];
        for t in self.t[first..].chunks(3) {
            let p = [0, 1, 2].map(|k| self.at(t[k]));
            let q = k3::cross(&k3::sub(&p[1], &p[0]), &k3::sub(&p[2], &p[0]));
            for c in t { let k = (*c as usize - start) / 2; way[k] = k3::add(&way[k], &q); }
        }
        for (k, q) in way.iter().enumerate() {
            let q = if k >= LAYERS.len() * n || k3::len(q) < 1e-14 { out } else { k3::times(q, 1. / k3::len(q)) };
            self.v[(start + k * 2) * 9 + 3] = Sculpt::oct(q[0], q[1], q[2]);
        }
    }
    fn done(self, bones: usize) -> Ref<bodies::Mesh> { bodies::Mesh::new(&Arr::from_vec(self.v), &Arr::from_vec(self.t), bones as i32) }
}
/// Nothing special: full size and plain brightness, as Net.more has them (half of a byte is 1).
const PLAIN_LONG: i32 = 0x808080;
fn bytes4(a: [i32; 4]) -> i32 { a[0] | a[1] << 8 | a[2] << 16 | a[3] << 24 }
/// Four weights as bytes that add up to 255.
fn pulls(w: &[f64; 4]) -> i32 {
    let all: f64 = w.iter().sum::<f64>().max(1e-9);
    let mut pull = w.map(|x| (x / all * 255.).round() as i32);
    let most = (0..4).max_by_key(|k| pull[*k]).unwrap();
    pull[most] += 255 - pull.iter().sum::<i32>();
    bytes4(pull)
}
fn word(x: f64, y: f64) -> i32 { (x * 16384.).round() as i32 & 0xffff | ((y * 16384.).round() as i32 & 0xffff) << 16 }

/// How the old skeleton lies in the new one.
struct Shell {
    /// For every old bone its new joint and the turn from the old rest pose (arms hanging at a slant) to the new one (arms stretched out).
    of: Vec<Option<(usize, T)>>,
    /// For every new joint the old bone it follows when there is no clip.
    from: Vec<Option<(usize, T)>>,
    size: [Arr<Arr<f64>>; 2],
    /// The soft parts in the order of Kit.soft, as bones of the old skeleton; below 0 where it has none.
    soft: Vec<i32>,
}
/// Soft parts of the hero, see Biped.soft; all but the first on both sides.
const SOFT: [&str; 10] = ["belly", "breast", "lat", "delt", "biceps", "triceps", "forearm", "butt", "thigh", "calf"];

impl Soft {
    fn all(rig: &Ref<Rig>, sh: &Shell, old: &Old) -> Vec<Soft> {
        sh.soft.iter().filter(|i| **i >= 0).map(|i| {
            let b = rig.get(*i);
            let (k, _) = sh.of[b.parent.get() as usize].unwrap();
            let c = [b.x.get(), b.y.get(), b.z.get()];
            Soft { up: k, c, e: [b.tx.get(), b.ty.get(), b.tz.get()], at: old.forth(k, &c), reach: b.reach.get() }
        }).collect()
    }
}

/// Where a place on the new body at rest was on the old one.
struct Old {
    /// For every new joint: the joint that stands for it, or none.
    up: Vec<Option<usize>>,
    /// For those: joint there, joint here, the turn from there to here, the way along the bone there and how much longer the bone is there.
    of: Vec<Option<(V, V, T, V, f64)>>,
}
impl Old {
    fn new(sk: &Skinned, j: &Joints, rig: &Ref<Rig>, sh: &Shell) -> Old {
        let n = sk.nodes.len();
        let mut up = vec![None; n];
        let mut of = vec![None; n];
        let there = |k: usize| sh.from[k].map(|(o, _)| { let b = rig.get(o as i32); [b.x.get(), b.y.get(), b.z.get()] });
        for i in 0..n {
            up[i] = if sh.from[i].is_some() { Some(i) } else if i == j.neck { Some(j.chest) } else if sk.nodes[i].parent >= 0 { up[sk.nodes[i].parent as usize] } else { None };
            let Some((_, a)) = sh.from[i] else { continue; };
            let (was, is) = (there(i).unwrap(), sk.nodes[i].wp);
            let next = if i == j.hips { Some(j.spine) } else if i == j.spine { Some(j.chest) } else if i == j.chest { Some(j.arm[0]) } else {
                (0..2).find_map(|s| [(j.arm[s], j.fore[s]), (j.fore[s], j.hand[s]), (j.leg[s], j.shin[s]), (j.shin[s], j.foot[s])].iter().find(|x| x.0 == i).map(|x| x.1))
            };
            let (mut way, mut more) = ([0., 1., 0.], 1.);
            if let Some(k) = next {
                let mut d = k3::sub(&there(k).unwrap(), &was);
                let mut e = k3::sub(&sk.nodes[k].wp, &is);
                if i == j.hips || i == j.spine || i == j.chest { d = [0., d[1], 0.]; e = [0., e[1], 0.]; }
                way = k3::times(&d, 1. / k3::len(&d).max(1e-9));
                more = k3::len(&d) / k3::len(&e).max(1e-9);
            }
            of[i] = Some((was, is, a, way, more));
        }
        // the forearm turns in three steps: there all three start at the elbow, here they lie one behind the other
        for s in 0..2 { for k in [j.fore_half[s], j.fore_full[s]] { of[k] = of[j.fore[s]]; } }
        Old { up, of }
    }
    fn through(&self, k: usize, p: &V) -> Option<V> {
        let (was, is, a, way, more) = self.of[self.up[k]?]?;
        let v = k3::rot(&k3::inv(&a), &k3::sub(p, &is));
        Some(k3::add(&was, &k3::add(&v, &k3::times(&way, k3::dot(&v, &way) * (more - 1.)))))
    }
    /// The other way round, along with one joint.
    fn forth(&self, k: usize, p: &V) -> V {
        let Some((was, is, a, way, more)) = self.of[k] else { return *p; };
        let v = k3::sub(p, &was);
        k3::add(&is, &k3::rot(&a, &k3::add(&v, &k3::times(&way, k3::dot(&v, &way) * (1. / more - 1.)))))
    }
    /// How the strongest joint of a place is turned between there and here.
    fn turn(&self, w: &[f64; 4], j: &[usize; 4]) -> Option<T> {
        let k = (0..4).max_by(|a, b| w[*a].total_cmp(&w[*b]))?;
        Some(self.of[self.up[j[k]]?]?.2)
    }
    fn place(&self, p: &V, w: &[f64; 4], j: &[usize; 4]) -> V {
        let (mut o, mut all) = ([0.; 3], 0.);
        for k in 0..4 {
            if w[k] <= 0. { continue; }
            if let Some(v) = self.through(j[k], p) { o = k3::add(&o, &k3::times(&v, w[k])); all += w[k]; }
        }
        if all > 1e-6 { k3::times(&o, 1. / all) } else { *p }
    }
    /// Which soft parts take a place along, as Sculpt.weigh shares it: numbers of their bones, and how much of each. a: the place on the old body.
    fn pull(&self, a: &V, w: &[f64; 4], j: &[usize; 4], soft: &[Soft], first: usize) -> (i32, i32) {
        let near: Vec<f64> = soft.iter().map(|s| {
            let d = k3::sub(&s.e, &s.c);
            let t = (k3::dot(&k3::sub(a, &s.c), &d) / k3::dot(&d, &d).max(1e-9)).clamp(0., 1.);
            let v = 1. - k3::len(&k3::sub(a, &k3::add(&s.c, &k3::times(&d, t)))) / s.reach;
            if v <= 0. { 0. } else { v * v * (3. - 2. * v) }
        }).collect();
        let mut all: Vec<(usize, f64)> = soft.iter().enumerate().filter(|(i, _)| near[*i] > 0.).map(|(i, s)| {
            let sum: f64 = soft.iter().zip(&near).filter(|(o, _)| o.up == s.up).map(|(_, v)| v).sum();
            let on: f64 = (0..4).filter(|k| self.up[j[*k]] == Some(s.up)).map(|k| w[k]).sum();
            (i, on * near[i] / sum.max(1.))
        }).filter(|x| x.1 > 0.004).collect();
        all.sort_by(|a, b| b.1.total_cmp(&a.1));
        let (mut id, mut share) = ([0; 4], [0; 4]);
        for (k, (i, v)) in all.iter().take(4).enumerate() { id[k] = (first + i) as i32; share[k] = (v * 255.).round() as i32; }
        (bytes4(id), bytes4(share))
    }
}

/// How this person's body differs from the one that was modelled: everything here is against a person with all sliders in the middle.
struct Build {
    key: u64,
    /// For every old bone: wider, longer, deeper.
    wide: Vec<[f64; 3]>,
    /// For every old bone that is a soft part: size and way.
    soft: Vec<Option<[f64; 6]>>,
    /// Joints of the new skeleton that lie elsewhere, in their parents.
    joint: Vec<(usize, V)>,
}
impl Build {
    fn key(p: &Ref<Person>, r: &Ref<Rig>) -> u64 {
        let mut k = r.ref_id() as u64 ^ p.female.get() as u64;
        let mut mix = |v: f64| { k = (k ^ v.to_bits()).wrapping_mul(0x9e3779b97f4a7c15).rotate_left(23); };
        for v in [p.build.get(), p.shoulders.get(), p.hips.get()] { mix(v); }
        for v in p.part.iter() { mix(v); }
        k
    }
    fn of(k: &Kit, sh: &Shell, p: &Ref<Person>, r: &Ref<Rig>) -> Build {
        let plain = Person::new();
        plain.female.set(p.female.get());
        let (g, g0) = (p.girth(r), plain.girth(r));
        let (s, s0) = (p.shape(r), plain.shape(r));
        let (t, t0) = (p.joints(r), plain.joints(r));
        let n = r.size();
        let wide = (0..n).map(|i| [0, 1, 2].map(|c| g[i][c] / g0[i][c])).collect();
        let soft = (0..n).map(|i| if s[i].is_null() { None } else { Some([s[i][0] / s0[i][0], s[i][1] / s0[i][1], s[i][2] / s0[i][2], s[i][3] - s0[i][3], s[i][4] - s0[i][4], s[i][5] - s0[i][5]]) }).collect();
        let mut joint = Vec::new();
        for i in 0..n {
            if t[i].is_null() { continue; }
            let d = [0, 1, 2].map(|c| t[i][c] - t0[i][c]);
            let Some((k_, _)) = sh.of[i as usize] else { continue; };
            if k3::len(&d) < 1e-6 { continue; }
            let up = k.sk.nodes[k_].parent;
            joint.push((k_, if up < 0 { d } else { k3::rot(&k3::inv(&k.sk.nodes[up as usize].wq), &d) }));
        }
        Build { key: Build::key(p, r), wide, soft, joint }
    }
}
/// The three directions in which a bone of the old skeleton grows: across, along and deep (see Pose.lean_2).
fn grows(r: &Ref<Rig>, i: i32) -> [V; 3] {
    let n = Pose::lean_2(r, &r.get(i));
    if n.is_null() { [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]] } else { [[n[0], n[1], 0.], [n[1], -n[0], 0.], [0., 0., 1.]] }
}
/// Writes a bone: what is at rest at b comes to at, turned by q and s times as large, after the body around c was stretched by long.
#[allow(clippy::too_many_arguments)]
fn lay(m: &Arr<f32>, i: usize, q: &T, at: &V, b: &V, c: &V, long: Option<&[V; 3]>, s: f64, eye: &V) {
    let one = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
    let l = long.unwrap_or(&one);
    let go = |v: &V| -> V { [0, 1, 2].map(|r| l[0][r] * v[0] + l[1][r] * v[1] + l[2][r] * v[2]) };
    let col = [0, 1, 2].map(|k| k3::times(&k3::rot(q, &l[k]), s));
    let off = k3::times(&k3::rot(q, &k3::sub(&k3::sub(c, &go(c)), b)), s);
    for r in 0..3 {
        for k in 0..3 { m.set((i * 12 + r * 4 + k) as i32, col[k][r] as f32); }
        m.set((i * 12 + r * 4 + 3) as i32, (at[r] + off[r] - eye[r]) as f32);
    }
}
/// Columns of what makes a thing longer by k along these directions.
fn stretch(e: &[V; 3], k: &[f64; 3]) -> [V; 3] {
    [0, 1, 2].map(|c| [0, 1, 2].map(|r| (0..3).map(|d| k[d] * e[d][r] * e[d][c]).sum()))
}

/// The new skeleton of one figure as it is right now.
pub struct State {
    begun: bool,
    /// Turn in the parent and place in the parent, then the same in the body.
    q: Vec<T>,
    p: Vec<V>,
    wq: Vec<T>,
    wp: Vec<V>,
    kept: Vec<T>,
    w: [f64; 6],
    hold: [f64; 5],
    seen: [f64; 7],
    time: f64,
    /// How much of trunk, right arm, left arm and legs follows the old pose.
    old: [f64; 4],
    reach: f64,
    reach_at: f64,
    gait: f64,
    way: f64,
    back: bool,
    land: f64,
    fell: bool,
    /// Where everything is in the world: turned from the rest pose, and the joint.
    sq: Vec<T>,
    sp: Vec<V>,
    size: f64,
    hands: [(V, T); 2],
    woman: bool,
    /// How far the empty left hand is out of the own view, 0 to 1.
    away: f64,
    low: f64,
    build: Option<Arc<Build>>,
}

/// Keeps a State next to an old pose.
#[derive(Default)]
#[repr(C)]
pub struct Body {
    pub s: Mutex<Option<Box<State>>>,
    /// Hands and bones in there are of this moment.
    pub live: Var<bool>,
}
impl rt::Obj for Body {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 60004, name: "hp.Avatar$Body", above: &[] };
}

static KIT: OnceLock<Option<Kit>> = OnceLock::new();
/// Bones for the next figure that is drawn, see show() and take().
static NEXT: Mutex<Option<(Arr<f32>, bool)>> = Mutex::new(None);

fn v3(a: &Arr<f64>) -> V { [a[0], a[1], a[2]] }
fn t4(a: &Arr<f64>) -> T { [a[0], a[1], a[2], a[3]] }
fn to(a: &T) -> Arr<f64> { arr![a[0], a[1], a[2], a[3]] }
fn soft(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn ease(x: &mut f64, to: f64, rate: f64, dt: f64) { *x += (to - *x) * (1. - (-dt * rate).exp()); }
fn euler(x: f64, y: f64, z: f64) -> T { t4(&Q::euler(x, y, z)) }

/// Two pictures in a sheet: colours, and relief with shine at half the size.
struct Sheet {
    c: Vec<u8>,
    m: Vec<u8>,
}
impl Sheet {
    /// Puts a picture down at x, y, w by h large, its edge drawn out over g more on all sides. repeat: how often it goes round across.
    fn lay(&mut self, base: &Ref<pictures::Img>, normal: &Ref<pictures::Img>, orm: &Ref<pictures::Img>, rough: f64, mask: u8, at: [i32; 4], g: i32, repeat: i32,
        paint: &dyn Fn(i32, i32, [f64; 3]) -> [f64; 3]) {
        let [x, y, w, h] = at;
        let one = w / repeat;
        let b = Pictures::scale(base, one, h);
        let (n, o) = (if normal.is_null() { Ref::NULL } else { Pictures::scale(normal, one / 2, h / 2) },
            if orm.is_null() { Ref::NULL } else { Pictures::scale(orm, one / 2, h / 2) });
        let round = |i: i32, n: i32| if repeat > 1 { i.rem_euclid(n) } else { i.clamp(0, n - 1) };
        let bp = b.p.slice();
        for j in (y - g).max(0)..(y + h + g).min(SHEET) {
            for i in (x - g).max(0)..(x + w + g).min(SHEET) {
                let (u, v) = (round(i - x, one), (j - y).clamp(0, h - 1));
                let c = bp[(u + v * one) as usize];
                let c = paint(u, v, [(c >> 16 & 255) as f64, (c >> 8 & 255) as f64, (c & 255) as f64]);
                let at = ((i + j * SHEET) * 4) as usize;
                for k in 0..3 { self.c[at + k] = c[k].clamp(0., 255.) as u8; }
                self.c[at + 3] = 0;
            }
        }
        let (S, x, y, w, h, one, g) = (SHEET / 2, x / 2, y / 2, w / 2, h / 2, one / 2, g / 2);
        for j in (y - g).max(0)..(y + h + g).min(S) {
            for i in (x - g).max(0)..(x + w + g).min(S) {
                let from = (round(i - x, one) + (j - y).clamp(0, h - 1) * one) as usize;
                let at = ((i + j * S) * 4) as usize;
                let (mut sx, mut sy) = (0., 0.);
                if !n.is_null() {
                    let c = n.p.slice()[from];
                    let z = ((c & 255) as f64 / 127.5 - 1.).max(0.25);
                    sx = -((c >> 16 & 255) as f64 / 127.5 - 1.) / z / 0.75;
                    sy = ((c >> 8 & 255) as f64 / 127.5 - 1.) / z / 0.75;
                }
                let r = rough * if o.is_null() { 1. } else { (o.p.slice()[from] >> 8 & 255) as f64 / 255. };
                self.m[at] = Models::slope(sx) as u8;
                self.m[at + 1] = Models::slope(sy) as u8;
                self.m[at + 2] = mask;
                self.m[at + 3] = ((1. - r).max(0.).powf(1.1) * 0.75 * 255.) as u8;
            }
        }
    }
    /// A picture with how much there is of it in every place: red, green, blue, share.
    fn open(a: &Arr<i8>) -> Result<(i32, i32, Buf), String> {
        let b: Buf = Buf::new(a.len());
        b.put_bytes(a).flip();
        let (w, h, c) = (Arr::<i32>::new(1), Arr::<i32>::new(1), Arr::<i32>::new(1));
        let o: Buf = pic::load(&b, &w, &h, &c);
        if o.is_null() { Err("a picture of the skin is not PNG".into()) } else { Ok((w[0], h[0], o)) }
    }
    /// Puts skin below the painted clothes at x; how bright the cloth over it is goes where other things keep their light (see skin_map.py).
    fn bare(&mut self, a: &Arr<i8>, x: i32) -> Result<(), String> {
        let (w, h, o) = Sheet::open(a)?;
        if w != 2048 || h != 2048 { return Err("the picture of the clothes has the wrong size".into()); }
        for i in 0..w * h {
            let on = o.get_at(i * 4 + 3) as u8;
            if on == 0 { continue; }
            let at = ((x + i % w + i / w * SHEET) * 4) as usize;
            if on >= 64 { for k in 0..3 { self.c[at + k] = o.get_at(i * 4 + k as i32) as u8; } }
            self.c[at + 3] = on;
        }
        Ok(())
    }
    /// The tattoos lie below and beside the hair.
    fn ink(&mut self, a: &Arr<i8>) -> Result<(), String> {
        let (w, h, o) = Sheet::open(a)?;
        if w != SHEET || h != SHEET - INK { return Err("the picture of the tattoos has the wrong size".into()); }
        for i in 0..w * h {
            if o.get_at(i * 4 + 3) == 0 { continue; }
            let at = ((i + INK * SHEET) * 4) as usize;
            for k in 0..4 { self.c[at + k] = o.get_at(i * 4 + k as i32) as u8; }
        }
        Ok(())
    }
    fn plain(&mut self, colour: [f64; 3], shine: f64, mask: u8, x: i32, y: i32) {
        let img = pictures::Img::new(4, 4);
        self.lay(&img, &Ref::NULL, &Ref::NULL, 1., mask, [x, y, 16, 16], 8, 1, &|_, _, _| colour);
        for j in y / 2 - 4..y / 2 + 12 { for i in (x / 2 - 4).max(0)..x / 2 + 12 { self.m[((i + j * SHEET / 2) * 4 + 3) as usize] = (shine * 255.) as u8; } }
    }
}
/// A linear colour as the sheets have it, 0 to 255.
fn seen(c: f64) -> f64 { 255. * if c < 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1. / 2.4) - 0.055 } }
fn bytes(v: Vec<u8>) -> Arr<i8> { Arr::from_vec(v.into_iter().map(|b| b as i8).collect::<Vec<i8>>()) }
fn lum(c: [f64; 3]) -> f64 { (c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11) / 255. }

/// Where the pictures lie in the sheet: x, y, width, height.
const LEATHER: [i32; 4] = [0, 2080, 4096, 176];
const HAIR: [i32; 4] = [16, 2288, 512, 512];
const EYE: [i32; 4] = [560, 2288, 256, 256];
const PLAIN: [i32; 2] = [16, 2840];
const INK: i32 = 2288;
/// Nearer to a cut than this is on it.
const EDGE: f64 = 0.0002;
/// Where a leg ends: how far above its joint, and how much higher for every metre outwards.
const HIP: [f64; 2] = [-0.01, 0.25];
/// The same for the line between the legs.
const MIDDLE: f64 = 0.00001;
/// The bone of a neck lies behind its middle.
const NAPE: f64 = 0.30;
/// Mean brightness of hair, so that the colours of the old hair look alike on it.
const STRAND: f64 = 0.46;

impl Avatar {
    /// Reads the body and returns its picture sheet (colours, then relief), or nothing when there is none. sheet: the number it will have.
    pub fn load(dir: &Path, sheet: i32) -> List<Buf> {
        let out: List<Buf> = List::new();
        if rt::text::setting_or(&s!("hp.body"), &s!("new")).equals(&s!("old")) || sheet > 255 { return out; }
        KIT.get_or_init(|| {
            let t = std::time::Instant::now();
            let end = std::cell::RefCell::new(None);
            let way = attempt(|| -> Flow<()> {
                match Avatar::build(dir, sheet, &out) {
                    Ok(k) => { *end.borrow_mut() = Some(k); }
                    Err(e) => { Ex::text(ExKind::Io, &Str::from(e)).throw(); }
                }
                #[allow(unreachable_code)] Flow::On
            });
            match way {
                Ok(_) => {}
                Err(e) if e.is(Catch::Exception) => { Log::error(&s!("player character"), &e); }
                Err(e) => e.throw(),
            }
            let k: Option<Kit> = end.into_inner();
            if let Some(k) = &k { println!("player character: {} joints, {} clips, {} ms", k.sk.nodes.len(), k.sk.clips.len(), t.elapsed().as_millis()); }
            k
        });
        out
    }
    /// The sheet with the tattoos for the page where they are chosen: on white, half as large. Reads it the first time.
    pub fn designs() -> i32 {
        static DRAWN: OnceLock<i32> = OnceLock::new();
        *DRAWN.get_or_init(|| {
            let a = Files::read_all_bytes(&Pictures::st().dir.peek().resolve(&s!("player_character")).resolve(&s!("export")).resolve(&s!("player_tattoos.png")));
            let Ok((w, h, o)) = Sheet::open(&a) else { return 0; };
            let b = Buf::new(w / 2 * (h / 2) * 4);
            for j in 0..h / 2 { for i in 0..w / 2 {
                let mut c = [0; 3];
                for e in [0, 1, w, w + 1] {
                    let at = (i * 2 + j * 2 * w + e) * 4;
                    let on = o.get_at(at + 3) as u8 as i32;
                    for k in 0..3 { c[k] += 255 * 255 - on * (255 - o.get_at(at + k as i32) as u8 as i32); }
                }
                for k in c { b.put((k / 1020) as i8); }
                b.put(-1);
            } }
            b.flip();
            let t = Gpu::tex(glc::GL_RGBA8, w / 2, h / 2, 4, glc::GL_LINEAR_MIPMAP_LINEAR, glc::GL_CLAMP_TO_EDGE);
            Gl::gl_texture_sub_image2_d(t, 0, 0, 0, w / 2, h / 2, glc::GL_RGBA, glc::GL_UNSIGNED_BYTE, &b);
            Gl::gl_generate_texture_mipmap(t);
            t
        })
    }
    pub fn kit() -> Option<&'static Kit> { KIT.get().and_then(|k| k.as_ref()) }

    /// Where arms and legs can be cut off on the left side, outer ones first: the part that begins there, its skin, a place and the way outwards. The skin gets
    /// corners along these planes, so that every cut is a clean line. Legs end about where those of clothes do, and between them in the middle of the body.
    fn joints(g: &Skinned) -> Result<[(i32, &'static str, V, V); 4], String> {
        let at = |n: &str, x: f64, y: f64| g.find(n).map(|i| k3::add(&g.nodes[i].wp, &[x, y, 0.])).ok_or(format!("the joint {} is missing", n));
        Ok([(3, "body_arms", at("foreL", 0., 0.)?, [1., 0., 0.]), (2, "body_arms", at("armL", 0.0085, -0.02)?, [1., 0.12, 0.]),
            (7, "body_legs", at("shinL", 0., 0.)?, [0., -1., 0.]), (6, "body_legs", at("legL", 0., HIP[0])?, [HIP[1], -1., 0.])])
    }

    fn build(dir: &Path, sheet: i32, out: &List<Buf>) -> Result<Kit, String> {
        let mut sk = Skinned::read(&dir.resolve(&s!("player_character.glb")))?;
        let mut far = Skinned::read(&dir.resolve(&s!("player_character_lod1.glb")))?;
        for g in [&mut sk, &mut far] {
            let all = Avatar::joints(g)?;
            g.split("body_legs", 0., &[0.; 3], &[1., 0., 0.], MIDDLE);
            for (_, m, p, n) in all { for s in [1., -1.] { g.split(m, s, &[p[0] * s, p[1], p[2]], &[n[0] * s, n[1], n[2]], EDGE); } }
        }
        let need = |n: &str| sk.find(n).ok_or(format!("the joint {} is missing", n));
        let two = |n: &str| -> Result<[usize; 2], String> { Ok([need(&format!("{}R", n))?, need(&format!("{}L", n))?]) };
        let digits = |s: &str| -> Result<Vec<usize>, String> {
            let mut r = Vec::new();
            for f in ["index", "middle", "ring", "little", "thumb"] { for k in ["A", "B", "C"] { r.push(need(&format!("{}{}{}", f, k, s))?); } }
            Ok(r)
        };
        let j = Joints {
            hips: need("hips")?,
            spine: need("spine")?,
            chest: need("chest")?,
            neck: need("neck")?,
            head: need("head")?,
            camera: need("Camera_1P")?,
            float: need("float_socket_R")?,
            second: need("ik_grip_L")?,
            clav: two("clav")?,
            arm: two("arm")?,
            arm_half: two("armHalf")?,
            fore: two("fore")?,
            fore_half: two("foreHalf")?,
            fore_full: two("foreFull")?,
            hand: two("hand")?,
            grip: two("grip_socket_")?,
            leg: two("leg")?,
            shin: two("shin")?,
            foot: two("foot")?,
            toe: two("toe")?,
            fingers: [digits("R")?, digits("L")?],
        };
        let clip = |n: &str| sk.clip(n).ok_or(format!("the clip {} is missing", n));
        let mut world = [0; 6];
        for (i, n) in WORLD.iter().enumerate() { world[i] = clip(n)?; }
        let mut holds = [0; 5];
        for (i, n) in HOLDS.iter().enumerate() { holds[i] = clip(n)?; }
        let mut seen = [0; 7];
        for (i, n) in SEEN.iter().enumerate() { seen[i] = clip(n)?; }
        let (reach, seen_reach) = (clip("Swing_Reach")?, clip("1P_Reach_Swing")?);
        // painting takes seconds: kept from one start to the next, like the sheets of all other models
        let files: Vec<Arr<i8>> = ["basecolor", "normal", "orm"].iter()
            .map(|n| format!("textures_female/body_female_{}.png", n))
            .chain(["player_cloth_male.png", "player_cloth_female.png", "player_tattoos.png"].iter().map(|n| n.to_string()))
            .map(|n| Files::read_all_bytes(&dir.resolve(&Str::from(n)))).collect();
        let head = Files::read_all_bytes(&dir.resolve(&s!("player_head.bin")));
        let sum: Crc = Crc::new();
        for i in &sk.images { sum.update(&bytes(i.clone())); }
        for f in &files { sum.update(f); }
        let wrong = Arc::new(Mutex::new(String::new()));
        let sk = Arc::new(sk);
        let z: Arr<Arr<i8>> = Store::get(&s!("player_character"), PAINTED << 32 | sum.get_value(), &{
            let (wrong, sk) = (wrong.clone(), sk.clone());
            fun!(move || match Avatar::pictures(&sk, &files) {
                Ok([c, m]) => arr![bytes(c), bytes(m)],
                Err(e) => { *wrong.lock().unwrap() = e; Arr::<Arr<i8>>::new(0) }
            })
        });
        if z.len() < 2 { return Err(wrong.lock().unwrap().clone()); }
        for k in 0..2 {
            let b = Buf::new_big(z[k].len());
            b.put_bytes_at(0, &z[k], 0, z[k].len());
            out.add(b);
        }
        let heads = Heads::read(&head)?;
        let rig = Dress::st().HERO.b.rig();
        let shell = Kit::fit(&sk, &j, &rig);
        let old = Old::new(&sk, &j, &rig, &shell);
        let soft = Soft::all(&rig, &shell, &old);
        let bones = sk.nodes.len() + soft.len();
        let covered = |x: f64, y: f64| {
            let at = |v: f64| ((v * SHEET as f64) as i32).clamp(0, SHEET - 1);
            (z[0][(at(x) + at(y) * SHEET) * 4 + 3] as u8 >= 64) as i32 * 255
        };
        let body = [0, 1].map(|w| {
            let flesh = Bare::muscles(w == 1);
            let m = [&sk, &far].map(|g| Avatar::mesh(g, &sk, w == 1, sheet, &old, &soft, bones, Ok((&flesh, &covered))));
            let [(near, n), (far, f)] = m;
            near.lite.set(far.clone());
            ([near, far], [n, f])
        });
        let (body, wounds) = { let [(a, x), (b, y)] = body; ([a, b], [x, y]) };
        let hair = [0, 1].map(|w| Avatar::mesh(&sk, &sk, w == 1, sheet, &old, &soft, bones, Err(&heads.warp[w])).0);
        let node: Vec<i32> = heads.names.iter().map(|n| sk.find(n).unwrap_or(j.head) as i32).collect();
        let faces = [0, 1].map(|w| [0, 1, 2].map(|e| {
            let m = [0, 1].map(|f| Avatar::face(&heads.of[w * 2 + f], e, &node, sheet, w == 1).done(bones));
            m[0].lite.set(m[1].clone());
            m
        }));
        let napes = [0, 1].map(|w| [0, 1].map(|f| {
            // the lowest place where the skin of a head ends; the others are eyes and mouth
            let net = Avatar::face(&heads.of[w * 2 + f], -1, &node, sheet, w == 1);
            let skin: Vec<i32> = net.t.chunks(3).filter(|t| net.v[t[0] as usize * 9 + 7] >> 16 & 255 == HIDE).flatten().copied().collect();
            let low = |r: &Vec<i32>| r.iter().map(|c| net.at(*c)[1]).sum::<f64>() / r.len() as f64;
            let mut end = Net::default();
            if let Some(r) = net.rims(&skin, &|_| true, true).iter().min_by(|a, b| low(a).total_cmp(&low(b))) { end.close(&net, r, 1, NAPE); }
            end.done(bones)
        }));
        let moves = [0, 1].map(|w| heads.of[w * 2 + 1].iter().filter(|p| p.kind == 0 && p.ear < 0).flat_map(|p| (0..p.own.len()).step_by(3).map(|c| ([p.a[c * 3], p.a[c * 3 + 1],
            p.a[c * 3 + 2]], p.own[c]))).filter(|x| x.0[2] > 0. && x.0[1] < 1.56).collect::<Vec<_>>());
        let ears = [0, 1].map(|w| [0, 1, 2].map(|e| {
            let (mut all, mut lo, mut hi) = (Vec::new(), [1e9; 3], [-1e9; 3]);
            for p in heads.of[w * 2].iter().filter(|p| p.kind == 0 && p.ear == e) {
                for c in 0..p.own.len() {
                    let three = |v: &Vec<f32>| [v[c * 3], v[c * 3 + 1], v[c * 3 + 2]];
                    let (a, at) = (three(&p.a), three(&p.p));
                    let went = heads.warp[w].at(&a.map(|x| x as f64));
                    for k in 0..3 { lo[k] = f64::min(lo[k], a[k] as f64); hi[k] = f64::max(hi[k], a[k] as f64); }
                    all.push([a, [0, 1, 2].map(|k| at[k] - went[k] as f32), three(&p.n)]);
                }
            }
            (all, lo, hi)
        }));
        let skins = [0, 1].map(|w| {
            let mut all = HashMap::<[i32; 3], Vec<[[f32; 3]; 2]>>::new();
            for p in heads.of[w * 2].iter().filter(|p| p.kind == 0 && p.ear < 0) {
                for c in 0..p.own.len() {
                    let three = |v: &Vec<f32>| [v[c * 3], v[c * 3 + 1], v[c * 3 + 2]];
                    let (a, at) = (three(&p.a), three(&p.p));
                    // only the face: there the shapes were laid on each other by hand
                    if a[2] < 0.03 || a[1] < 1.47 || a[1] > 1.67 { continue; }
                    let went = heads.warp[w].at(&a.map(|x| x as f64));
                    all.entry(a.map(|x| (x / 0.008).floor() as i32)).or_default().push([a, [0, 1, 2].map(|k| at[k] - went[k] as f32)]);
                }
            }
            all
        });
        let skin = [0., 1.].map(|on| {
            let (mut all, mut near) = (Vec::new(), HashMap::<[i32; 3], Vec<u32>>::new());
            for p in sk.prims.iter().filter(|p| p.material >= 0) {
                let m = sk.materials[p.material as usize].name.as_str();
                if !m.starts_with("body_") || m == "body_head" || p.mesh == "Neck_Lid_1P" { continue; }
                for c in 0..p.pos.len() {
                    let at = k3::add(&p.pos[c], &k3::times(&p.key_pos[c], on));
                    let n = k3::add(&p.nor[c], &k3::times(&p.key_nor[c], on));
                    near.entry(at.map(|x| (x / 0.03).floor() as i32)).or_default().push(all.len() as u32);
                    all.push([at, k3::times(&n, 1. / k3::len(&n).max(1e-9))]);
                }
            }
            (all, near)
        });
        let mut warp = heads.warp.into_iter();
        let warp = [warp.next().unwrap(), warp.next().unwrap()];
        #[cfg(feature = "tests")]
        for w in 0..2 { for f in 0..2 {
            for m in wounds[w][f].iter().chain([&body[w][f], &napes[w][f], &faces[w][0][f]]) { SHAPES.lock().unwrap().insert(m.ref_id(), (m.v.get(), m.i.get())); }
        } }
        Ok(Kit { sk, j, world, holds, seen, reach, seen_reach, body, hair, wounds, napes, heads: faces, warp, ears, skin, skins, moves, soft, shells: Mutex::new(HashMap::new()) })
    }

    /// Paints the sheet: colours, then relief and shine.
    fn pictures(sk: &Skinned, woman: &[Arr<i8>]) -> Result<[Vec<u8>; 2], String> {
        let open = |i: i32| -> Result<Ref<pictures::Img>, String> {
            if i < 0 || i as usize >= sk.images.len() { return Err("a picture is missing".into()); }
            Ok(Models::picture(&bytes(sk.images[i as usize].clone())))
        };
        let mat = |n: &str| sk.materials.iter().find(|m| m.name == n).cloned().ok_or(format!("the material {} is missing", n));
        let mut s = Sheet { c: vec![0; (SHEET * SHEET * 4) as usize], m: vec![0; (SHEET * SHEET) as usize] };
        let as_is = |_: i32, _: i32, c: [f64; 3]| c;
        let skin = mat("body_torso")?;
        let man = open(skin.base)?;
        s.lay(&man, &open(skin.normal)?, &open(skin.orm)?, 1., 0, [0, 0, 2048, 2048], 0, 1, &as_is);
        s.lay(&Models::picture(&woman[0]), &Models::picture(&woman[1]), &Models::picture(&woman[2]), 1., 0, [2048, 0, 2048, 2048], 0, 1, &as_is);
        for w in 0..2 { s.bare(&woman[3 + w], w as i32 * 2048)?; }
        s.ink(&woman[5])?;
        let l = mat("HP_Leather")?;
        s.lay(&open(l.base)?, &open(l.normal)?, &Ref::NULL, l.rough, 0, LEATHER, 8, 6, &as_is);
        let h = mat("HP_Hair")?;
        let base = open(h.base)?;
        let mean: f64 = base.p.slice().iter().map(|c| lum([(c >> 16 & 255) as f64, (c >> 8 & 255) as f64, (c & 255) as f64])).sum::<f64>() / base.p.len() as f64;
        let k = STRAND / mean.max(0.01);
        s.lay(&base, &open(h.normal)?, &Ref::NULL, h.rough, 255, HAIR, 8, 1, &|_, _, c| c.map(|x| x * k));
        // grey as it is: the shader gives it the colour of the eyes
        let e = mat("HP_Eye")?;
        s.lay(&open(e.base)?, &Ref::NULL, &Ref::NULL, e.rough, 0, EYE, 8, 1, &as_is);
        for (i, n) in ["HP_Leather_Dark", "HP_Metal_Buckle", "HP_Brows", "HP_Lashes", "HP_Hair_Under"].iter().enumerate() {
            let m = mat(n)?;
            let (c, mask) = match i {
                2 => ([0.34 * 255.; 3], 255),
                4 => ([STRAND * 0.80 * 255.; 3], 255),
                _ => ([seen(m.colour[0]), seen(m.colour[1]), seen(m.colour[2])], 0),
            };
            s.plain(c, (1. - m.rough).powf(1.1) * (0.75 + 0.35 * m.metal) + 0.1 * m.metal, mask, PLAIN[0] + i as i32 * 40, PLAIN[1]);
        }
        Ok([s.c, s.m])
    }

    /// The body with its bands but without a head, and its wounds; or the hair.
    #[allow(clippy::too_many_arguments)]
    /// of: for the body its muscles and whether painted clothes cover a place of the sheet, for the hair how the old head was bent.
    fn mesh(g: &Skinned, sk: &Skinned, woman: bool, sheet: i32, old: &Old, soft: &[Soft], bones: usize, of: Result<(&Ref<crate::engine::anim::sculpt::Group>, &dyn Fn(f64, f64) -> i32), &Warp>) -> (Ref<bodies::Mesh>, Vec<Ref<bodies::Mesh>>) {
        let hair = of.is_err();
        let mut net = Net::default();
        let (mut flesh, mut made) = (Vec::new(), HashMap::new());
        let node: Vec<usize> = g.nodes.iter().map(|n| sk.find(&n.name).unwrap_or(0)).collect();
        let joints = Avatar::joints(g).unwrap_or([(0, "", [0.; 3], [0.; 3]); 4]);
        let sh = SHEET as f64;
        let on = if woman { 1. } else { 0. };
        let hems = of.as_ref().ok().map(|(_, covered)| Hems::new(g, on, covered));
        for p in &g.prims {
            let m = if p.material < 0 { "" } else { g.materials[p.material as usize].name.as_str() };
            if (p.mesh == "Hair_Short") != hair || p.mesh == "Neck_Lid_1P" || p.mesh == "Eyes" || p.mesh == "Brows_Lashes" || m == "body_head" { continue; }
            let skin = m.starts_with("body_");
            let mut number = Vec::with_capacity(p.pos.len());
            for c in 0..p.pos.len() {
                let at = k3::add(&p.pos[c], &k3::times(&p.key_pos[c], on));
                let n = k3::add(&p.nor[c], &k3::times(&p.key_nor[c], on));
                let (w, j) = (p.weights[c], p.joints[c].map(|k| node[k]));
                let main = sk.nodes[j[(0..4).max_by(|a, b| w[*a].total_cmp(&w[*b])).unwrap()]].name.as_str();
                let left = if at[0] > 0. { 0 } else { 1 };
                let upper = main.starts_with("arm") || main.starts_with("clav") || main == "chest";
                let thigh = main.starts_with("leg") || main == "hips";
                // what lies beyond a joint, however much the others pull there: an arm takes no chest along and a leg no hips
                let side = [p.pos[c][0].abs(), p.pos[c][1], p.pos[c][2]];
                let limb = joints.iter().find(|(_, s, at, n)| *s == m && k3::dot(&k3::sub(&side, at), n) > EDGE * k3::len(n) && side[0] > MIDDLE).map(|x| x.0 + if p.pos[c][0] > 0. { 0 } else { 2 });
                let (part, zone) = match m {
                    "body_torso" => (0, 1),
                    // the round of the shoulder goes with the chest: what covers the one covers the other
                    "body_arms" => (limb.unwrap_or(ROUND + left), if main.starts_with("clav") || main == "chest" { 1 } else if upper { 2 } else { 3 }),
                    "body_hands" => (3 + left * 2, 8),
                    "body_legs" => (limb.unwrap_or(0), if thigh { 4 } else { 5 }),
                    "body_feet" => (7 + left * 2, 6),
                    _ => match p.mesh.as_str() {
                        "Belt_Strap" => (0, BELT),
                        "Wristbands" => (3 + left * 2, WRISTS),
                        "Anklebands" => (7 + left * 2, ANKLES),
                        _ => (1, HEAD_ZONE),
                    },
                };
                let (u, h) = (p.uv[c][0], p.uv[c][1]);
                let plain = |i: i32| ((PLAIN[0] + i * 40 + 8) as f64 / sh, (PLAIN[1] + 8) as f64 / sh);
                let mut tint = 0;
                let (x, y) = match m {
                    "HP_Leather" => (u / 6., (LEATHER[1] as f64 + h * LEATHER[3] as f64) / sh),
                    "HP_Leather_Dark" => plain(0),
                    "HP_Metal_Buckle" => plain(1),
                    "HP_Hair_Under" => { tint = 2; plain(4) }
                    "HP_Hair" => { tint = 2; ((HAIR[0] as f64 + u * HAIR[2] as f64) / sh, (HAIR[1] as f64 + h * HAIR[3] as f64) / sh) }
                    _ => { tint = 1; ((u + on) / 2., h / 2.) }
                };
                let mat = if skin { HIDE } else { Sculpt::PAINTED };
                number.push(net.corner(&at, &n, 0xffffff, bytes4(j.map(|k| k as i32)), pulls(&w), part | MORE << 5 | tint << 10 | zone << 12 | mat << 16 | sheet << 24, word(x, y)));
                match of {
                    Err(f) => net.more(&f.back(&at), 0, 0x8000, PLAIN_LONG, PLAIN_LONG, (0, 0)),
                    Ok((flesh, covered)) => {
                        let a = old.place(&at, &w, &j);
                        let pull = old.pull(&a, &w, &j, soft, sk.nodes.len());
                        // the second normal, of a body with all its muscles: found on the old one
                        let fine = match old.turn(&w, &j) {
                            Some(t) if skin && zone < 6 => {
                                let q = k3::rot(&k3::inv(&t), &n);
                                let q = k3::times(&q, 1. / k3::len(&q).max(1e-9));
                                let q = k3::rot(&t, &Sculpt::unoct(Sculpt::raised(flesh, a[0], a[1], a[2], &Arr::from_vec(q.to_vec()), 0.008)));
                                // on the edge of the painted clothes: the way the skin looks there, see body.vert
                                let e = 0.006;
                                let f = |x: f64, y: f64, z: f64| Sculpt::plain(flesh, a[0] + x, a[1] + y, a[2] + z);
                                let out = k3::rot(&t, &[f(e, 0., 0.) - f(-e, 0., 0.), f(0., e, 0.) - f(0., -e, 0.), f(0., 0., e) - f(0., 0., -e)]);
                                let out = k3::times(&out, 1. / k3::len(&out).max(1e-9));
                                let q = if covered(x, y) > 0 && k3::dot(&out, &n) < 0.6 * k3::len(&n) { out } else { q };
                                Sculpt::oct(q[0], q[1], q[2])
                            }
                            _ => Sculpt::oct(n[0], n[1], n[2]),
                        };
                        // along the end of the painted clothes: the skin as it would be without them
                        let (bare, near) = if skin && zone < 6 { hems.as_ref().unwrap().at(&at, covered(x, y) > 0) } else { ([0.; 3], 0.) };
                        let fine = if near > 0. {
                            let q = k3::add(&k3::times(&Sculpt::unoct(fine), 1. - near), &k3::times(&bare, near));
                            let q = k3::times(&q, 1. / k3::len(&q).max(1e-9));
                            Sculpt::oct(q[0], q[1], q[2])
                        } else { fine };
                        net.more(&a, if skin { covered(x, y) << 24 | ((near * 255.) as i32) << 16 } else { 0 }, fine, PLAIN_LONG, PLAIN_LONG, pull);
                    }
                }
            }
            for t in p.tri.chunks(3) {
                let t = [0, 1, 2].map(|k| number[t[k] as usize]);
                let t = if hair { t } else { net.whole(t, &mut made) };
                net.t.extend(t);
                if skin { flesh.extend(t); }
            }
        }
        let mut wounds = Vec::new();
        if !hair {
            for k in 1..HANGS.len() as i32 {
                let off = |p: i32| p == k || p < ROUND && HANGS[p as usize] == k && p != 0;
                let mut end = Net::default();
                // the head is another mesh, so there the skin simply ends
                for r in net.rims(&flesh, &|p| !off(p), k == 1) { end.close(&net, &r, HANGS[k as usize], if k == 1 { NAPE } else { 0. }); }
                if k > 1 { for r in net.rims(&flesh, &off, false) { end.close(&net, &r, k, 0.); } }
                wounds.push(end.done(bones));
            }
        }
        (net.done(bones), wounds)
    }
    /// A head with one kind of ears, or without any.
    fn face(of: &[Piece], ears: i32, node: &[i32], sheet: i32, woman: bool) -> Net {
        let mut net = Net::default();
        let on = if woman { 1. } else { 0. };
        for p in of {
            if p.ear >= 0 && p.ear != ears { continue; }
            let three = |v: &Vec<f32>, c: usize| [v[c * 3] as f64, v[c * 3 + 1] as f64, v[c * 3 + 2] as f64];
            let mut number = Vec::with_capacity(p.own.len());
            for c in 0..p.own.len() {
                let (u, h) = (p.uv[c * 2] as f64, p.uv[c * 2 + 1] as f64);
                let (mat, tint, layer, w) = match p.kind {
                    0 => (HIDE, 1, sheet, word((u + on) / 2., h / 2.)),
                    1 => (EYES, 0, sheet, word(u.clamp(0., 3.9), h.clamp(0., 3.9))),
                    2 => (Sculpt::LIVING + 2, 0, if p.red[c] >> 16 & 255 > 127 { 1 } else { 0 }, word(u.clamp(0., 1.), h.clamp(0., 1.))),
                    _ => (Sculpt::LIVING + 3, 0, 0, p.gain[c]),
                };
                let b = p.j[c] as u32;
                let j = bytes4([0, 8, 16, 24].map(|s| node[(b >> s & 255) as usize]));
                number.push(net.corner(&three(&p.p, c), &three(&p.n, c), 0xffffff, j, p.w[c], 1 | MORE << 5 | tint << 10 | (if p.ear >= 0 { 11 } else { 0 }) << 12 | mat << 16 | layer << 24, w));
                net.more(&three(&p.a, c), p.own[c], p.red[c], p.long[c], if p.kind == 0 { p.gain[c] } else { PLAIN_LONG }, (0, 0));
            }
            net.t.extend(p.t.iter().map(|i| number[*i as usize]));
        }
        net
    }
    /// Hair, a beard or a piece of jewellery made for the old head, laid onto the new one. Call before it is drawn for the first time.
    /// ears: the kind this one has; what lies around them moves as far as they do.
    pub fn onto(m: &Ref<cast::Model>, man: bool, ears: i32, on_face: bool) {
        let Some(kit) = Avatar::kit() else { return; };
        let w = if man { 0 } else { 1 };
        let moves = &kit.moves[w];
        let warp = &kit.warp[if man { 0 } else { 1 }];
        let (ear, lo, hi) = &kit.ears[if man { 0 } else { 1 }][ears.clamp(0, 2) as usize];
        let rig = m.rig.peek();
        let sh = kit.shell(rig);
        // every old bone gives its work to the nearest one above it that the new body has too
        let bone: Vec<i32> = (0..rig.size()).map(|mut i| loop {
            if let Some((k, _)) = sh.of[i as usize] { break k as i32; }
            i = rig.get(i).parent.get();
            if i < 0 { break kit.j.head as i32; }
        }).collect();
        let lay = |o: &Ref<bodies::Mesh>| -> Ref<bodies::Mesh> {
            if o.is_null() || o.v.peek().is_null() { return o.clone(); }
            let v = o.v.peek().slice();
            let mut net = Net::default();
            net.v.reserve(v.len() * 2);
            for c in v.chunks(9) {
                let a = [0, 1, 2].map(|k| f32::from_bits(c[k] as u32) as f64);
                let mut at = warp.at(&a);
                let way = warp.way(&a, &at);
                if on_face { at = k3::add(&at, &kit.nudge(w, &a)); }
                let round = crate::engine::anim::hair::Hair::round_ear(a[1], a[2]);
                let inside = ((1.05 - round) / 0.25).clamp(0., 1.);
                if (0..3).all(|k| a[k] > lo[k] - 0.020 && a[k] < hi[k] + 0.020) {
                    let (mut by, mut all, mut near, mut off, mut below) = ([0.; 3], 0., 1e9f64, [0.; 3], false);
                    for [p, d, n] in ear {
                        let r = (p[0] as f64 - a[0]).powi(2) + (p[1] as f64 - a[1]).powi(2) + (p[2] as f64 - a[2]).powi(2);
                        // hair in the ear goes into the head, so that its hollow stays free; strands over it keep off it, hair around it stays
                        if r < near {
                            near = r;
                            let side = (0..3).map(|k| (a[k] - p[k] as f64) * n[k] as f64).sum::<f64>();
                            below = !on_face && side < 0.005;
                            off = if on_face || below { [0.; 3] } else { n.map(|x| x as f64 * 0.002) };
                        }
                        if r > 4e-4 { continue; }
                        let w = 1. / (r + 4e-6).powi(2);
                        for k in 0..3 { by[k] += d[k] as f64 * w; }
                        all += w;
                    }
                    // also where a pointed ear lies close to the head above its hollow
                    if below { off[0] = -0.015 * a[0].signum() * inside.max(0.5 * (1.4 - near.sqrt() / 0.003).clamp(0., 1.) * ((2.0 - round) / 0.3).clamp(0., 1.)); }
                    if all > 0. { at = k3::add(&at, &k3::times(&k3::add(&k3::times(&by, 1. / all), &off), (1.9 - near.sqrt() / 0.0074).clamp(0., 1.))); }
                }
                // a surface is turned by what its two directions become
                let n = Sculpt::unoct(c[3]);
                let t = if n[1].abs() < 0.9 { [-n[2], 0., n[0]] } else { [0., n[2], -n[1]] };
                let go = |d: &V| k3::add(&k3::add(&k3::times(&way[0], d[0]), &k3::times(&way[1], d[1])), &k3::times(&way[2], d[2]));
                let across = |a: &V, b: &V| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
                let q = across(&go(&t), &go(&across(&n, &t)));
                let q = k3::times(&q, 1. / k3::len(&q).max(1e-9));
                let long = bytes4([0, 1, 2].map(|k| (k3::len(&way[k]) * 127.5).round().clamp(1., 255.) as i32).into_iter().chain([0]).collect::<Vec<i32>>().try_into().unwrap());
                let b = c[5] as u32;
                let mat = c[7] >> 16 & 255;
                // the short hair of the scalp lies so close to the skin that it needs a little air
                if mat == Sculpt::STUBBLE { at = k3::add(&at, &k3::times(&q, 0.0012)); }
                let living = (Sculpt::LIVING..Sculpt::LIVING + 4).contains(&mat);
                net.corner(&at, &q, c[4], bytes4([0, 8, 16, 24].map(|s| bone[(b >> s & 255) as usize])), c[6], c[7] & !(31 << 5) | MORE << 5, c[8]);
                // what hangs on the chin goes with the jaw
                let own = || {
                    let q = a.map(|x| x as f32);
                    let far = |x: &[f32; 3]| (x[0] - q[0]).powi(2) + (x[1] - q[1]).powi(2) + (x[2] - q[2]).powi(2);
                    moves.iter().min_by(|a, b| far(&a.0).total_cmp(&far(&b.0))).map(|x| x.1 & 0xff0000).unwrap_or(0)
                };
                net.more(&a, if living { c[4] } else if on_face { own() } else { 0 }, 0x8000, long, PLAIN_LONG, (0, 0));
            }
            net.t = o.i.peek().slice().iter().map(|i| i * 2).collect();
            net.done(kit.sk.nodes.len())
        };
        let (near, far) = (lay(m.near.peek()), lay(m.far.peek()));
        m.near.set(near);
        m.far.set(far);
    }
    /// Jewellery for the ears, moved as a whole from the lobe and the rim it was made for to those of these ears. Rings stay round that way.
    pub fn hang(m: &Ref<cast::Model>, man: bool, ears: i32) {
        let Some(kit) = Avatar::kit() else { return; };
        let w = if man { 0 } else { 1 };
        let b = crate::engine::anim::body::Body::of(&(if man { s!("man_head") } else { s!("woman_head") }));
        let was = [v3(&Dress::lobe(&b, -0.32)), v3(&Dress::lobe(&b, 0.34))];
        // on the new ear: its place on the old one and where it is now
        let all: Vec<(V, V, V)> = kit.ears[w][ears.clamp(0, 2) as usize].0.iter().filter(|e| e[0][0] > 0.).map(|[a, d, n]| {
            let a = a.map(|x| x as f64);
            (a, k3::add(&kit.warp[w].at(&a), &d.map(|x| x as f64)), n.map(|x| x as f64))
        }).collect();
        let (lo, hi) = all.iter().fold((1e9f64, -1e9f64), |(l, h), e| (l.min(e.1[1]), h.max(e.1[1])));
        let pick = |from: f64, to: f64| all.iter().filter(|e| e.1[1] >= from && e.1[1] <= to && e.2[0] > 0.2).max_by(|a, b| a.1[0].total_cmp(&b.1[0])).map(|e| (e.0, e.1));
        let (Some(lobe), Some(rim)) = (pick(lo + 0.003, lo + 0.010), pick(lo + (hi - lo) * 0.66, lo + (hi - lo) * 0.78)) else { return; };
        let long = k3::sub(&was[1], &was[0]);
        let lay = |o: &Ref<bodies::Mesh>| -> Ref<bodies::Mesh> {
            if o.is_null() || o.v.peek().is_null() { return o.clone(); }
            let mut net = Net::default();
            for c in o.v.peek().slice().chunks(9) {
                let a = [0, 1, 2].map(|k| f32::from_bits(c[k] as u32) as f64);
                let side = if a[0] < 0. { -1. } else { 1. };
                let p = [a[0] * side, a[1], a[2]];
                let t = (k3::dot(&k3::sub(&p, &was[0]), &long) / k3::dot(&long, &long)).clamp(0., 1.);
                let go = |l: &V, r: &V| {
                    let q = k3::add(&p, &k3::lerp(&k3::sub(l, &was[0]), &k3::sub(r, &was[1]), t));
                    [q[0] * side, q[1], q[2]]
                };
                let head = bytes4([kit.j.head as i32; 4]);
                net.corner(&go(&lobe.1, &rim.1), &Sculpt::unoct(c[3]), c[4], head, c[6], c[7] & !(31 << 5) | MORE << 5, c[8]);
                net.more(&go(&lobe.0, &rim.0), 0, 0x8000, PLAIN_LONG, PLAIN_LONG, (0, 0));
            }
            net.t = o.i.peek().slice().iter().map(|i| i * 2).collect();
            net.done(kit.sk.nodes.len())
        };
        let (near, far) = (lay(m.near.peek()), lay(m.far.peek()));
        m.near.set(near);
        m.far.set(far);
    }
    /// Clothes are divided by the bones that move them, so that a trouser leg reaches far up the hip and a sleeve down the side of the chest. What lies above the
    /// place where a leg is cut off, or below the armpit beside the arm, stays with the trunk: it would hang over the wound or leave a hole.
    /// straps: what lies on the shoulder stays there as well.
    pub fn trim(m: &Ref<cast::Model>, straps: bool) {
        let rig = m.rig.peek();
        let joint = ["legL", "legR", "armL", "armR"].map(|n| rig.find(&Str::from(n)));
        if joint.iter().any(|j| *j < 0) { return; }
        let parts = joint.map(|j| rig.get(j).part.get());
        let lay = |o: &Ref<bodies::Mesh>| -> Ref<bodies::Mesh> {
            if o.is_null() || o.v.peek().is_null() { return o.clone(); }
            let mut v: Vec<i32> = o.v.peek().slice().to_vec();
            let mut t: Vec<i32> = o.i.peek().slice().to_vec();
            let mut made = HashMap::<i32, i32>::new();
            for t in t.chunks_mut(3) {
                let high = t.iter().any(|c| {
                    let c = &v[*c as usize * 9..*c as usize * 9 + 9];
                    let Some(k) = parts.iter().position(|p| *p == c[7] & 31) else { return false; };
                    let b = rig.get(joint[k]);
                    let (x, y) = (f32::from_bits(c[0] as u32) as f64, f32::from_bits(c[1] as u32) as f64);
                    if k < 2 { return y > b.y.get() + HIP[0] + 0.012 + HIP[1] * (x.abs() - b.x.get().abs()); }
                    // how far along the arm, which hangs at a slant here, and how far from it towards the body
                    let way = [b.tx.get().abs() - b.x.get().abs(), b.ty.get() - b.y.get()];
                    let long = hypot(way[0], way[1]).max(1e-6);
                    let (x, y) = (x.abs() - b.x.get().abs(), y - b.y.get());
                    let (along, inside) = ((x * way[0] + y * way[1]) / long, (x * way[1] - y * way[0]) / long);
                    along > 0. && inside > 0.035 + 0.2 * along.min(0.2) || straps && along < 0.015
                });
                if !high { continue; }
                for c in t.iter_mut() {
                    *c = *made.entry(*c).or_insert_with(|| {
                        let (n, at) = ((v.len() / 9) as i32, *c as usize * 9);
                        v.extend_from_within(at..at + 9);
                        if parts.contains(&(v[at + 7] & 31)) { v[n as usize * 9 + 7] &= !31; }
                        n
                    });
                }
            }
            if made.is_empty() { return o.clone(); }
            let n = bodies::Mesh::new(&Arr::from_vec(v), &Arr::from_vec(t), rig.size());
            n.lite.set(o.lite.get());
            n
        };
        let (near, far) = (lay(m.near.peek()), lay(m.far.peek()));
        m.near.set(near);
        m.far.set(far);
    }
    /// Underwear made for the old body: what would lie inside the new one comes out as far as it stood off the old skin.
    pub fn wrap(m: &Ref<cast::Model>, man: bool) {
        let Some(kit) = Avatar::kit() else { return; };
        let w = if man { 0 } else { 1 };
        let (all, cubes) = &kit.skin[w];
        let flesh = Bare::muscles(!man);
        let rig = m.rig.peek();
        let sh = kit.shell(rig);
        // where every old bone puts things on a new body at rest, see Pose.matrices
        let bone: Vec<([V; 3], V)> = (0..rig.size()).map(|mut i| {
            while sh.of[i as usize].is_none() && rig.get(i).parent.get() >= 0 { i = rig.get(i).parent.get(); }
            let (k, t) = sh.of[i as usize].unwrap_or((kit.j.hips, k3::STILL));
            let (b, g) = (rig.get(i), sh.size[w][i].clone());
            let c = [k3::rot(&t, &[g[0], 0., 0.]), k3::rot(&t, &[0., g[1], 0.]), k3::rot(&t, &[0., 0., g[2]])];
            let k = if b.twist.get() > 0. && b.parent.get() >= 0 { sh.of[b.parent.get() as usize].map_or(k, |x| x.0) } else { k };
            let o = k3::sub(&kit.sk.nodes[k].wp, &through(&c, &[b.x.get(), b.y.get(), b.z.get()]));
            (c, o)
        }).collect();
        fn through(c: &[V; 3], p: &V) -> V { k3::add(&k3::add(&k3::times(&c[0], p[0]), &k3::times(&c[1], p[1])), &k3::times(&c[2], p[2])) }
        let across = |a: &V, b: &V| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let lay = |o: &Ref<bodies::Mesh>| -> Ref<bodies::Mesh> {
            if o.is_null() || o.v.peek().is_null() { return o.clone(); }
            let mut v: Vec<i32> = o.v.peek().slice().to_vec();
            for c in v.chunks_mut(9) {
                let a = [0, 1, 2].map(|k| f32::from_bits(c[k] as u32) as f64);
                let (mut d, mut at) = ([[0.; 3]; 3], [0.; 3]);
                for k in 0..4 {
                    let on = (c[6] as u32 >> (k * 8) & 255) as f64 / 255.;
                    let b = &bone[(c[5] as u32 >> (k * 8) & 255) as usize];
                    for i in 0..3 { d[i] = k3::add(&d[i], &k3::times(&b.0[i], on)); }
                    at = k3::add(&at, &k3::times(&b.1, on));
                }
                at = k3::add(&at, &through(&d, &a));
                // everything here hangs on the place alone, so that both sides of a hem go the same way
                let old = |x: f64, y: f64, z: f64| Sculpt::plain(&flesh, a[0] + x, a[1] + y, a[2] + z);
                let (was, e) = (old(0., 0., 0.), 0.006);
                let n = through(&d, &[old(e, 0., 0.) - old(-e, 0., 0.), old(0., e, 0.) - old(0., -e, 0.), old(0., 0., e) - old(0., 0., -e)]);
                let n = k3::times(&n, 1. / k3::len(&n).max(1e-9));
                let cube = at.map(|x| (x / 0.03).floor() as i32);
                let (mut high, mut way, mut sum) = (0., [0.; 3], 0.);
                for i in 0..125 {
                    let Some(l) = cubes.get(&[cube[0] + i % 5 - 2, cube[1] + i / 5 % 5 - 2, cube[2] + i / 25 - 2]) else { continue; };
                    for s in l {
                        let [p, q] = &all[*s as usize];
                        let same = (k3::dot(q, &n) - 0.1).clamp(0., 0.4);
                        if same <= 0. { continue; }
                        let e = k3::sub(&at, p);
                        let on = same / (k3::dot(&e, &e) + 1e-4).powi(3);
                        high += k3::dot(&e, q) * on;
                        way = k3::add(&way, &k3::times(q, on));
                        sum += on;
                    }
                }
                if sum <= 0. { continue; }
                // how far the new skin stands out above the old one here; what hangs loosely has room already
                let loose = ((was - 0.012) / 0.040).clamp(0., 1.);
                let more = (was + 0.004 - high / sum) * (1. - loose * loose * (3. - 2. * loose));
                if more <= 0. { continue; }
                let e = k3::times(&way, more / k3::len(&way).max(1e-9));
                // back through the bones
                let (x, y, z) = (across(&d[1], &d[2]), across(&d[2], &d[0]), across(&d[0], &d[1]));
                let k = 1. / k3::dot(&d[0], &x).max(1e-6);
                for (i, r) in [x, y, z].iter().enumerate() { c[i] = ((a[i] + k3::dot(r, &e) * k) as f32).to_bits() as i32; }
            }
            bodies::Mesh::new(&Arr::from_vec(v), &o.i.peek().clone(), rig.size())
        };
        let (near, far) = (lay(m.near.peek()), lay(m.far.peek()));
        m.near.set(near);
        m.far.set(far);
    }

    /// Every second grown villager has the new body, always the same ones.
    fn one_of(a: &Actor) -> bool {
        let Some(m) = rt::shared::under::<_, Mob>(a) else { return false; };
        (m.seed.get() & 0xfffff).wrapping_mul(0x9e3779b9_u32 as i32) < 0
    }
    /// Whether this one wears the new body right now.
    pub fn on(a: &Actor) -> bool {
        (a.kind.get() == actor::Kind::HERO || a.kind.get() == actor::Kind::FOLK && a.fit() == 0 && Avatar::one_of(a)) && !a.person.peek().is_null()
            && !a.person.peek().child.get() && a.g.opt.hero.get() && Avatar::kit().is_some()
    }
    /// Call before something moves the old skeleton: gives its pose the new body, or takes it away.
    pub fn begin(a: &Actor, p: &Ref<Pose>) -> bool {
        let on = Avatar::on(a);
        if on && p.body.peek().is_null() { p.body.set(Ref::<Body>::alloc()); } else if !on && !p.body.peek().is_null() {
            p.body.set(Ref::NULL);
            p.stretch.set(Arr::NULL);
            a.person.peek().into_(p);
        }
        on
    }
    /// The next figure is drawn with this body, seen from cx, cy, cz. mask: the parts it still has.
    pub fn show(p: &Ref<Pose>, cx: f64, cy: f64, cz: f64, s: f64, woman: bool, mask: i32) {
        let Some(kit) = Avatar::kit() else { return; };
        let n = kit.sk.nodes.len();
        let body = p.body.get();
        let m = Arr::<f32>::new((n + kit.soft.len()) as i32 * 12);
        let sh = kit.shell(&p.rig);
        let state = if body.is_null() { None } else { Some(body.s.lock().unwrap()) };
        let state = state.as_ref().and_then(|s| s.as_ref());
        let build = state.and_then(|s| s.build.clone());
        let (mut q, mut at) = match state {
            Some(st) if body.live.get() => (st.sq.clone(), st.sp.clone()),
            _ => kit.follow(p, s),
        };
        kit.stay(&sh, p, &mut q, &mut at, s, mask);
        // joints, as wide as this person is there
        let mut up: Vec<Option<usize>> = vec![None; n];
        for i in 0..n {
            let node = &kit.sk.nodes[i];
            up[i] = if sh.from[i].is_some() { Some(i) } else if i == kit.j.neck { None } else if node.parent >= 0 { up[node.parent as usize] } else { None };
            let (mut here, mut from, mut long) = (at[i], node.wp, None);
            if let (Some(w), Some(u)) = (&build, up[i]) {
                let (o, a) = sh.from[u].unwrap();
                let g = w.wide[o];
                if g.iter().any(|x| (x - 1.).abs() > 1e-4) {
                    if let Some(h) = (0..2).find(|h| kit.j.fingers[*h].contains(&u)) {
                        // fingers grow from their own joints, which then lie further from the hand
                        let hand = at[kit.j.hand[h]];
                        here = k3::add(&hand, &k3::times(&k3::sub(&here, &hand), g[0]));
                    } else { from = kit.sk.nodes[u].wp; }
                    long = Some(stretch(&grows(&p.rig, o as i32).map(|e| k3::rot(&a, &e)), &g));
                }
            }
            lay(&m, i, &q[i], &here, &node.wp, &from, long.as_ref(), s, &[cx, cy, cz]);
        }
        // soft parts: what they do to the skin before the joints move it
        for (k, f) in kit.soft.iter().enumerate() {
            let o = sh.soft[k];
            let (mut size, mut go) = ([1.; 3], [0.; 3]);
            if o >= 0 {
                let a = sh.from[f.up].map(|x| x.1).unwrap_or(k3::STILL);
                if let Some(x) = build.as_ref().and_then(|b| b.soft[o as usize]) {
                    size = [x[0], x[1], x[2]];
                    go = k3::rot(&a, &[x[3], x[4], x[5]]);
                }
                if !p.swell.peek().is_null() { for x in size.iter_mut() { *x *= p.swell.peek()[o]; } }
                if !p.sway.peek().is_null() && !p.sway.peek()[o].is_null() { go = k3::add(&go, &k3::times(&k3::rot(&k3::inv(&q[f.up]), &v3(&p.sway.peek()[o])), 1. / s)); }
                let long = stretch(&grows(&p.rig, o).map(|e| k3::rot(&a, &e)), &size);
                lay(&m, n + k, &k3::STILL, &k3::add(&f.at, &go), &f.at, &f.at, Some(&long), 1., &[0.; 3]);
            } else { lay(&m, n + k, &k3::STILL, &f.at, &f.at, &f.at, None, 1., &[0.; 3]); }
        }
        kit.first(&m);
        *NEXT.lock().unwrap() = Some((m, woman));
    }
    /// For the checks: how many edges of skin lead nowhere when only these parts are there, for every mask.
    #[cfg(feature = "tests")]
    pub fn gaps(woman: bool, far: bool, masks: &[i32]) -> Vec<usize> {
        let Some(kit) = Avatar::kit() else { return Vec::new(); };
        let (w, f) = (woman as usize, far as usize);
        let has = |mask: i32, p: i32| mask >> p & 1 != 0;
        // every edge with the parts it is there for, and the cut it belongs to (0: skin)
        let mut edges = HashMap::<([i32; 3], [i32; 3]), Vec<(i32, i32)>>::new();
        let shapes = SHAPES.lock().unwrap();
        let mut see = |m: &Ref<bodies::Mesh>, cut: i32, only: i32| {
            let (v, t) = &shapes[&m.ref_id()];
            for t in t.slice().chunks(3) {
                let g = t.iter().map(|c| v[*c * 9 + 7]).collect::<Vec<i32>>();
                let p = if g[0] & 31 >= ROUND { 0 } else { g[0] & 31 };
                assert!(g.iter().all(|x| x & 31 == g[0] & 31), "a triangle between two parts");
                if ![HIDE, Sculpt::STUMP].contains(&(g[0] >> 16 & 255)) || only >= 0 && p != only { continue; }
                let c = [0, 1, 2].map(|k| [0, 1, 2].map(|i| (f32::from_bits(v[t[k] * 9 + i] as u32) as f64 / 2e-5).round() as i32));
                for k in 0..3 { if c[k] != c[(k + 1) % 3] {
                    let e = edges.entry((c[k], c[(k + 1) % 3])).or_default();
                    if !e.contains(&(cut, p)) { e.push((cut, p)); }
                } }
            }
        };
        see(&kit.body[w][f], 0, -1);
        see(&kit.heads[w][0][f], 0, -1);
        for k in 1..HANGS.len() as i32 { see(&kit.wounds[w][f][k as usize - 1], k, -1); }
        see(&kit.napes[w][f], 1, 1);
        let none = Vec::new();
        // those with the same on both sides are never open
        let some: Vec<(&Vec<(i32, i32)>, &Vec<(i32, i32)>)> = edges.iter().map(|(e, a)| (a, edges.get(&(e.1, e.0)).unwrap_or(&none))).filter(|(a, b)| a != b).collect();
        masks.iter().map(|m| {
            let there = |l: &Vec<(i32, i32)>| l.iter().any(|(cut, p)| has(*m, *p) && (*cut == 0 || has(*m, *cut) != has(*m, HANGS[*cut as usize])));
            some.iter().filter(|(a, b)| there(a) && !there(b)).count()
        }).collect()
    }
    pub fn shown() -> Arr<f32> { NEXT.lock().unwrap().as_ref().map(|n| n.0.clone()).unwrap_or(Arr::NULL) }
    pub fn take() -> Option<(Arr<f32>, bool)> { NEXT.lock().unwrap().take() }

    /// Draws body, head and hair, and closes what was cut. hide: zones below clothes.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(B: &Ref<Bodies>, n: &(Arr<f32>, bool), p: &Ref<Person>, looks: &Arr<i32>, mask: i32, cuts: i32, hurt: f32, gone: f32, glow: f32, light: f32,
        mut hide: i32, near: bool, under: bool) {
        let Some(kit) = Avatar::kit() else { return; };
        let w = n.1 as usize;
        let far = if near { 0 } else { 1 };
        let hidden = hide;
        if hide & (Dress::TORSO | Dress::THIGH) != 0 || under { hide |= 1 << BELT; }
        if hide & (Dress::FORE | Dress::HAND) != 0 { hide |= 1 << WRISTS; }
        if hide & (Dress::SHIN | Dress::FOOT) != 0 { hide |= 1 << ANKLES; }
        let base = Person::st().SKINS[1];
        let mut skin = 0xfe000000_u32 as i32;
        for s in [0, 8, 16] {
            let k = (p.skin.get() >> s & 255) as f64 / (base >> s & 255) as f64 / (1.02 * 1.12);
            skin |= ((k * 255.).round().clamp(0., 255.) as i32) << s;
        }
        // 1: the painted vest and shorts in the chosen colour, 2: no painted clothes, other underwear lies over the skin
        let cloth = if under { 2 } else if p.under_color.get() == Bare::st().COLORS[0] { 0 } else { 1 };
        let marks = p.marks() | cloth << 21 | if under { p.under.get() << 23 | (p.female.get() as i32) << 26 } else { 0 };
        let art: Arr<i32> = p.art_bits();
        let has = |p: i32| mask >> p & 1 != 0;
        // the rounds of the shoulders belong to the trunk, or to arms that are drawn alone without being cut off
        let all = [0, 1].iter().fold(mask & ((1 << ROUND) - 1), |m, s| if has(0) || cuts == 0 && has(2 + s * 2) { m | 1 << (ROUND + s) } else { m });
        if cuts != 0 {
            for k in 1..HANGS.len() as i32 {
                if has(k) == has(HANGS[k as usize]) { continue; }
                let m = if k == 1 && has(1) { &kit.napes[w][far] } else { &kit.wounds[w][far][k as usize - 1] };
                B.draw_15(m, &n.0, mask, 0, 0, &Arr::NULL, 0xffffff, 0xffffff, 0xffffff, hurt, gone, glow, light, 0, 0);
            }
        }
        B.draw_15(&kit.body[w][far], &n.0, all, 0, 0, &art, skin, p.under_color.get(), p.ink.get(), hurt, gone, glow, light, hide, marks);
        if mask & 2 == 0 { return; }
        let ears = p.ears.get().clamp(0, 2) as usize;
        B.draw_15(&kit.heads[w][ears][far], &n.0, mask, p.art_face(), 1, looks, skin, p.hair_color.get(), p.ink.get(), hurt, gone, glow, light, hidden, marks);
    }
    /// The painted short hair that was made with this body.
    /// The short painted hair this body came with, after all styles of Dress.HAIR_NAMES.
    pub const SHORT: i32 = 24;
    pub fn short_hair(woman: bool) -> Ref<bodies::Mesh> { Avatar::kit().map(|k| k.hair[woman as usize].clone()).unwrap_or(Ref::NULL) }

    /// Where a hand of this pose holds things and how they are turned, when the new body has hands of its own there.
    pub fn hand(p: &Pose, side: i32) -> Option<(V, T)> {
        let b = p.body.peek();
        if b.is_null() || !b.live.get() { return None; }
        b.s.lock().unwrap().as_ref().map(|s| s.hands[side as usize])
    }
}

/// What the body is asked to do in this frame, apart from what the old pose says.
struct Ask {
    dt: f64,
    size: f64,
    at: V,
    face: T,
    woman: bool,
    /// How much trunk, right arm, left arm and legs should follow the old pose, and how things are held (5: nothing).
    old: [f64; 4],
    hold: usize,
    /// Seconds of a reach or a stroke with a tool, from 0 to 1 over the whole of it, 0.5 when it meets something; below 0 none.
    reach: f64,
    /// Fingers close around something, right and left.
    closed: [bool; 2],
    /// Seen with the own eyes.
    own: bool,
}

/// The pose that is being put together.
struct Work<'a> {
    k: &'a Kit,
    q: Vec<T>,
    p: Vec<V>,
    wq: Vec<T>,
    wp: Vec<V>,
    /// Joints that lie elsewhere in this person.
    joint: Vec<(usize, V)>,
}
impl<'a> Work<'a> {
    fn new(k: &'a Kit, b: &Option<Arc<Build>>) -> Work<'a> {
        let n = &k.sk.nodes;
        Work { joint: b.as_ref().map(|b| b.joint.clone()).unwrap_or_default(), k, q: n.iter().map(|n| n.q).collect(), p: n.iter().map(|n| n.t).collect(), wq: n.iter().map(|n| n.wq).collect(), wp: n.iter().map(|n| n.wp).collect() }
    }
    /// Lays clips over each other, each with its time and weight.
    fn layers(&mut self, of: &[(usize, f64, f64)]) {
        let all: f64 = of.iter().map(|c| c.2).sum();
        if all < 1e-6 { return; }
        let n = self.q.len();
        let (mut q, mut p) = (vec![[0.; 4]; n], vec![[0.; 3]; n]);
        let (mut a, mut b) = (self.q.clone(), self.p.clone());
        for (c, t, w) in of {
            if *w < 1e-4 { continue; }
            for (i, n) in self.k.sk.nodes.iter().enumerate() {
                a[i] = n.q;
                b[i] = n.t;
            }
            self.k.sk.clips[*c].sample(*t, &mut a, &mut b);
            for i in 0..n {
                let d: f64 = (0..4).map(|k| q[i][k] * a[i][k]).sum();
                let s = if d < 0. { -*w } else { *w };
                for k in 0..4 { q[i][k] += a[i][k] * s; }
                for k in 0..3 { p[i][k] += b[i][k] * w / all; }
            }
        }
        self.q = q.into_iter().map(k3::unit).collect();
        self.p = p;
    }
    /// Lays one clip over the joints that are in it, or only over some of them.
    fn over(&mut self, c: usize, t: f64, w: f64, only: &dyn Fn(usize) -> bool) {
        if w < 1e-4 { return; }
        let (mut a, mut b) = (self.q.clone(), self.p.clone());
        self.k.sk.clips[c].sample(t, &mut a, &mut b);
        for i in 0..a.len() {
            if !only(i) { continue; }
            self.q[i] = mix(&self.q[i], &a[i], w);
            self.p[i] = k3::lerp(&self.p[i], &b[i], w);
        }
    }
    fn place(&mut self, from: usize) {
        for (i, d) in &self.joint { self.p[*i] = k3::add(&self.p[*i], d); }
        self.k.sk.place_from(from, &self.q, &self.p, &mut self.wq, &mut self.wp);
        for (i, d) in &self.joint { self.p[*i] = k3::sub(&self.p[*i], d); }
    }
    /// Turns a joint in the body, as far as w says.
    fn turn(&mut self, i: usize, to: &T, w: f64) {
        if w < 1e-4 { return; }
        let up = self.k.sk.nodes[i].parent;
        let t = if up < 0 { *to } else { mul(&k3::inv(&self.wq[up as usize]), to) };
        self.q[i] = if w > 0.9999 { t } else { mix(&self.q[i], &t, w) };
        self.place(i);
    }
    /// How a joint is turned from its rest pose.
    fn skin(&self, i: usize) -> T { mul(&self.wq[i], &k3::inv(&self.k.sk.nodes[i].wq)) }
    fn skin_to(&mut self, i: usize, to: &T, w: f64) {
        let t = mul(to, &self.k.sk.nodes[i].wq);
        self.turn(i, &t, w);
    }
    /// Bends a limb of two bones so that its end lies at goal; the middle stays on the side it is on. Keeps the turn of the end.
    fn limb(&mut self, a: usize, b: usize, c: usize, goal: &V, w: f64) {
        if w < 1e-4 { return; }
        let goal = k3::lerp(&self.wp[c], goal, w);
        let end = self.wq[c];
        let (l1, l2) = (k3::len(&k3::sub(&self.wp[b], &self.wp[a])), k3::len(&k3::sub(&self.wp[c], &self.wp[b])));
        let way = k3::sub(&goal, &self.wp[a]);
        let d = k3::len(&way).clamp((l1 - l2).abs() + 1e-4, (l1 + l2) * 0.9998);
        let u = k3::times(&way, 1. / k3::len(&way).max(1e-9));
        let knee = k3::sub(&self.wp[b], &self.wp[a]);
        let mut side = k3::sub(&knee, &k3::times(&u, k3::dot(&knee, &u)));
        if k3::len(&side) < 1e-5 { side = k3::rot(&self.wq[a], &[0., 0., 1.]); }
        let side = k3::times(&side, 1. / k3::len(&side).max(1e-9));
        let along = (l1 * l1 + d * d - l2 * l2) / (2. * d);
        let out = (l1 * l1 - along * along).max(0.).sqrt();
        let to = k3::add(&k3::times(&u, along), &k3::times(&side, out));
        let t = mul(&k3::arc(&knee, &to), &self.wq[a]);
        self.turn(a, &t, 1.);
        let lower = k3::sub(&self.wp[c], &self.wp[b]);
        let to = k3::sub(&k3::add(&self.wp[a], &k3::times(&u, d)), &self.wp[b]);
        let t = mul(&k3::arc(&lower, &to), &self.wq[b]);
        self.turn(b, &t, 1.);
        self.turn(c, &end, 1.);
    }
    /// Brings the fists to where those of the old pose are, as far as it leads each arm.
    fn grips(&mut self, p: &Ref<Pose>, a: &Ask, on: [f64; 2]) {
        let back = k3::inv(&a.face);
        let j = &self.k.j;
        for s in 0..2 {
            if on[s] < 1e-3 { continue; }
            let was = k3::times(&k3::rot(&back, &k3::sub(&v3(&p.grip_old(s as i32, a.size)), &a.at)), 1. / a.size);
            let goal = k3::add(&self.wp[j.hand[s]], &k3::sub(&was, &self.wp[j.grip[s]]));
            self.limb(j.arm[s], j.fore[s], j.hand[s], &goal, on[s]);
        }
    }
    /// The small bones that share the turning of upper arm and hand.
    fn shares(&mut self) {
        for s in 0..2 {
            let j = &self.k.j;
            let (cl, arm, half, fore, hand, fh, ff) = (j.clav[s], j.arm[s], j.arm_half[s], j.fore[s], j.hand[s], j.fore_half[s], j.fore_full[s]);
            let n = &self.k.sk.nodes;
            let d = k3::sub(&n[fore].wp, &n[arm].wp);
            let r = mul(&k3::inv(&self.skin(cl)), &self.skin(arm));
            let t = mul(&self.skin(cl), &mul(&r, &k3::axis(d[0], d[1], d[2], -k3::twist(&r, &d) / 2.)));
            self.skin_to(half, &t, 1.);
            let n = &self.k.sk.nodes;
            let d = k3::sub(&n[hand].wp, &n[fore].wp);
            let f = self.skin(fore);
            let a = k3::twist(&mul(&k3::inv(&f), &self.skin(hand)), &d);
            self.skin_to(fh, &mul(&f, &k3::axis(d[0], d[1], d[2], a * 0.5)), 1.);
            self.skin_to(ff, &mul(&f, &k3::axis(d[0], d[1], d[2], a * 0.96)), 1.);
        }
    }
}

/// The old pose seen from the body itself: turns from its rest pose and joints, in the size of the new body.
struct Past<'a> {
    shell: &'a Shell,
    q: Vec<T>,
    p: Vec<V>,
}
impl Past<'_> {
    /// How the new joint i would be turned from rest.
    fn of(&self, i: usize) -> Option<T> { self.shell.from[i].map(|(o, a)| mul(&self.q[o], &k3::inv(&a))) }
}

impl Kit {
    /// How much further than the warp the skin of the face moved around here, so that jewellery and beards lie on it exactly.
    fn nudge(&self, w: usize, a: &V) -> V {
        let c = a.map(|x| (x / 0.008).floor() as i32);
        let (mut by, mut all, mut near) = ([0.; 3], 0., 1e9f64);
        for i in 0..27 {
            let Some(l) = self.skins[w].get(&[c[0] + i % 3 - 1, c[1] + i / 3 % 3 - 1, c[2] + i / 9 - 1]) else { continue; };
            for [p, d] in l {
                let r = (0..3).map(|k| (p[k] as f64 - a[k]).powi(2)).sum::<f64>();
                let on = 1. / (r + 1e-6).powi(2);
                for k in 0..3 { by[k] += d[k] as f64 * on; }
                all += on;
                near = near.min(r);
            }
        }
        if all > 0. { k3::times(&by, (1.6 - near.sqrt() / 0.005).clamp(0., 1.) / all) } else { by }
    }
    fn first(&self, m: &Arr<f32>) { for k in 0..12 { m.set(k, m[self.j.hips as i32 * 12 + k]); } }
    fn shell(&self, r: &Ref<Rig>) -> Arc<Shell> {
        self.shells.lock().unwrap().entry(r.ref_id()).or_insert_with(|| Arc::new(Kit::fit(&self.sk, &self.j, r))).clone()
    }
    /// Finds for every old bone the joint of the same name, and how wide old clothes must be to lie around the new body.
    fn fit(sk: &Skinned, j: &Joints, r: &Ref<Rig>) -> Shell {
        let n = r.size() as usize;
        let mut of = vec![None; n];
        let mut from = vec![None; sk.nodes.len()];
        let way = |a: usize, b: usize| k3::sub(&sk.nodes[b].wp, &sk.nodes[a].wp);
        for i in 0..n {
            let b = r.get(i as i32);
            let name = b.name.as_str().to_string();
            let Some(k) = sk.find(&name) else { continue; };
            let s = if name.ends_with('R') { 0 } else { 1 };
            let old = [b.tx.get() - b.x.get(), b.ty.get() - b.y.get(), b.tz.get() - b.z.get()];
            let side = if s == 0 { -1. } else { 1. };
            let a = if name.starts_with("arm") { k3::arc(&old, &way(j.arm[s], j.fore[s])) } else if name.starts_with("fore") {
                k3::arc(&old, &way(j.fore[s], j.hand[s]))
            } else if name.starts_with("hand") || b.digit.get() > 0 { k3::axis(0., 0., side, std::f64::consts::PI / 3.) } else if name.starts_with("leg") {
                k3::arc(&old, &way(j.leg[s], j.shin[s]))
            } else if name.starts_with("shin") { k3::arc(&old, &way(j.shin[s], j.foot[s])) } else { k3::STILL };
            of[i] = Some((k, a));
            from[k] = Some((i, a));
        }
        let size = [0, 1].map(|w| {
            let g: Arr<Arr<f64>> = Arr::<Arr<f64>>::new(n as i32);
            for i in 0..n {
                let b = r.get(i as i32);
                let name = b.name.as_str();
                let long = |a: usize, c: usize| k3::len(&way(a, c));
                let own = k3::len(&[b.tx.get() - b.x.get(), b.ty.get() - b.y.get(), b.tz.get() - b.z.get()]).max(1e-6);
                let s = if name.ends_with('R') { 0 } else { 1 };
                let k = if name == "hips" { [WIDE[w][0][0], 1., WIDE[w][0][1]] } else if name == "spine" { [WIDE[w][1][0], 1., WIDE[w][1][1]] } else if name == "chest" {
                    [WIDE[w][2][0], 1.10, WIDE[w][2][1]]
                } else if name == "head" { [WIDE[w][3][0], 1.06, WIDE[w][3][1]] } else if name.starts_with("arm") {
                    [long(j.arm[s], j.fore[s]) / own, WIDE[w][4][0], WIDE[w][4][1]]
                } else if name.starts_with("fore") && name != "forearmL" && name != "forearmR" {
                    [long(j.fore[s], j.hand[s]) / own, WIDE[w][5][0], WIDE[w][5][1]]
                } else if name.starts_with("leg") { [WIDE[w][6][0], long(j.leg[s], j.shin[s]) / own, WIDE[w][6][1]] } else if name.starts_with("shin") {
                    [WIDE[w][7][0], long(j.shin[s], j.foot[s]) / own, WIDE[w][7][1]]
                } else if name.starts_with("foot") { [WIDE[w][8][0], 1., WIDE[w][8][1]] } else { [1.; 3] };
                g.set(i as i32, arr![k[0], k[1], k[2]]);
            }
            // joints between joints are as wide as the two bones they lie between
            for i in 0..n {
                let b = r.get(i as i32);
                if b.mid.get() > 0 {
                    let (x, y) = (g[b.parent.get()].clone(), g[b.mid.get()].clone());
                    g.set(i as i32, arr![(x[0] + y[0]) / 2., (x[1] + y[1]) / 2., (x[2] + y[2]) / 2.]);
                }
            }
            g
        });
        // what the soft parts are called there
        let soft = SOFT.iter().flat_map(|n| if *n == "belly" { vec![n.to_string()] } else { vec![format!("{}L", n), format!("{}R", n)] }).map(|n| r.find(&Str::from(n))).collect();
        Shell { of, from, size, soft }
    }
    /// Joints of parts that are gone stay where they were at rest beside those that are left, so that no skin is drawn out towards them.
    fn stay(&self, sh: &Shell, p: &Ref<Pose>, q: &mut [T], at: &mut [V], s: f64, mask: i32) {
        let n = &self.sk.nodes;
        let mut here = vec![false; n.len()];
        for i in 0..n.len() {
            here[i] = match sh.from[i] { Some((o, _)) => mask >> p.rig.get(o as i32).part.get() & 1 != 0, None => if i <= self.j.hips || n[i].parent < 0 { mask & 1 != 0 } else { here[n[i].parent as usize] } };
        }
        if here.iter().all(|x| *x) { return; }
        let Some(first) = (0..n.len()).find(|i| here[*i]) else { return; };
        let mut by: Vec<usize> = (0..n.len()).collect();
        for i in 0..n.len() {
            if here[i] { continue; }
            by[i] = if n[i].parent < 0 { first } else { by[n[i].parent as usize] };
            let u = by[i];
            at[i] = k3::add(&at[u], &k3::rot(&q[u], &k3::times(&k3::sub(&n[i].wp, &n[u].wp), s)));
            q[i] = q[u];
        }
    }
    /// The new bones of an old pose that something else moves, such as a falling body.
    fn follow(&self, p: &Ref<Pose>, s: f64) -> (Vec<T>, Vec<V>) {
        let sh = self.shell(&p.rig);
        let n = &self.sk.nodes;
        let (mut q, mut at) = (vec![k3::STILL; n.len()], vec![[0.; 3]; n.len()]);
        let hips = sh.from[self.j.hips].unwrap().0 as i32;
        for i in 0..n.len() {
            if let Some((o, a)) = sh.from[i] {
                q[i] = mul(&t4(&p.wq[o as i32]), &k3::inv(&a));
                at[i] = v3(&p.wp[o as i32]);
                if p.rig.get(o as i32).twist.get() > 0. {
                    let u = n[i].parent as usize;
                    at[i] = k3::add(&at[u], &k3::rot(&q[u], &k3::times(&k3::sub(&n[i].wp, &n[u].wp), s)));
                }
                if i == self.j.head { at[i] = k3::sub(&at[i], &k3::rot(&q[i], &[0., 0., FACE * s])); }
            } else if n[i].parent < 0 || i < self.j.hips {
                q[i] = t4(&p.wq[hips]);
                at[i] = k3::add(&v3(&p.wp[hips]), &k3::rot(&q[i], &k3::times(&k3::sub(&n[i].wp, &n[self.j.hips].wp), s)));
            } else {
                let u = n[i].parent as usize;
                q[i] = q[u];
                at[i] = k3::add(&at[u], &k3::rot(&q[u], &k3::times(&k3::sub(&n[i].wp, &n[u].wp), s)));
            }
        }
        (q, at)
    }
}
/// How much wider and deeper old clothes are on the man and the woman: hips, waist, chest, head, upper arm, forearm, thigh, shin, foot.
const WIDE: [[[f64; 2]; 9]; 2] = [
    [[1.10, 1.22], [1.10, 1.22], [1.10, 1.24], [1.15, 1.08], [1.06, 1.06], [1.06, 1.06], [1.08, 1.16], [1.04, 1.10], [1.04, 1.02]],
    [[1.10, 1.22], [1.10, 1.22], [1.06, 1.24], [1.15, 1.08], [1.04, 1.04], [1.04, 1.04], [1.08, 1.16], [1.04, 1.10], [1.02, 1.00]],
];

/// How far the face of the new head is before that of the old one, and the back behind: helmets and capes move by this much.
const FACE: f64 = 0.040;
const BACK: f64 = 0.055;

impl State {
    fn new(k: &Kit) -> State {
        let n = k.sk.nodes.len();
        State {
            begun: false, q: k.sk.nodes.iter().map(|n| n.q).collect(), p: k.sk.nodes.iter().map(|n| n.t).collect(), wq: vec![k3::STILL; n], wp: vec![[0.; 3]; n],
            kept: Vec::new(), w: [1., 0., 0., 0., 0., 0.], hold: [0.; 5], seen: [0., 0., 0., 0., 0., 1., 0.], time: 0., old: [0.; 4], reach: 0., reach_at: 0.,
            gait: 0., way: 0., back: false, land: 9., fell: false, sq: vec![k3::STILL; n], sp: vec![[0.; 3]; n], size: 1., hands: [([0.; 3], k3::STILL); 2],
            woman: false, away: 0., low: 0., build: None,
        }
    }
    fn past<'a>(&self, sh: &'a Shell, p: &Ref<Pose>, a: &Ask) -> Past<'a> {
        let back = k3::inv(&a.face);
        Past {
            shell: sh,
            q: (0..p.wq.len()).map(|i| mul(&back, &t4(&p.wq[i]))).collect(),
            p: (0..p.wp.len()).map(|i| k3::times(&k3::rot(&back, &k3::sub(&v3(&p.wp[i]), &a.at)), 1. / a.size)).collect(),
        }
    }
    /// Takes the measures of this person again when somebody changed them.
    fn build(&mut self, k: &Kit, sh: &Shell, p: &Ref<Person>, r: &Ref<Rig>) {
        let key = Build::key(p, r);
        if self.build.as_ref().is_none_or(|b| b.key != key) { self.build = Some(Arc::new(Build::of(k, sh, p, r))); }
    }
    fn weights(&mut self, a: &Ask) {
        let dt = if self.begun { a.dt } else { 9. };
        for i in 0..4 { let rate = if a.old[i] <= self.old[i] { 13. } else if a.own { 50. } else { 30. }; ease(&mut self.old[i], a.old[i], rate, dt); if self.old[i] < 0.002 { self.old[i] = 0.; } }
        for i in 0..5 { ease(&mut self.hold[i], if a.hold == i { 1. } else { 0. }, 14., dt); if self.hold[i] < 0.002 { self.hold[i] = 0.; } }
        ease(&mut self.reach, if a.reach >= 0. { 1. } else { 0. }, if a.reach >= 0. { 30. } else { 12. }, dt);
        if a.reach >= 0. { self.reach_at = a.reach; }
        self.time += a.dt;
    }
    /// Trunk, arms and fingers as the old pose has them, where there is no clip for what happens.
    fn upper(&self, w: &mut Work, past: &Past, a: &Ask) {
        let j = &w.k.j;
        let [trunk, right, left, _] = self.old;
        for i in [j.spine, j.chest] { if let Some(t) = past.of(i) { w.skin_to(i, &t, trunk); } }
        if let (Some(c), Some(h)) = (past.of(j.chest), past.of(j.head)) {
            w.skin_to(j.neck, &mix(&c, &h, 0.45), trunk);
            w.skin_to(j.head, &h, trunk);
        }
        for s in 0..2 {
            let on = if s == 0 { right } else { left };
            if on < 1e-4 { continue; }
            let n = &w.k.sk.nodes;
            let (Some(c), Some(arm)) = (past.of(j.chest), past.of(j.arm[s])) else { continue; };
            // the shoulder goes a part of the way with the arm
            let d = k3::sub(&n[j.fore[s]].wp, &n[j.arm[s]].wp);
            let to = k3::rot(&mul(&k3::inv(&c), &arm), &d);
            let lift = mix(&k3::STILL, &k3::arc(&d, &to), 0.16);
            let own = w.skin(j.chest);
            w.skin_to(j.clav[s], &mul(&own, &lift), on);
            for i in [j.arm[s], j.fore[s], j.hand[s]] { if let Some(t) = past.of(i) { w.skin_to(i, &t, on); } }
            if a.closed[s] { continue; }
            for i in &j.fingers[s] { if let Some(t) = past.of(*i) { w.skin_to(*i, &t, on); } }
        }
    }
    /// Fingers around a handle are always those of the clips.
    fn fists(&self, w: &mut Work, a: &Ask) {
        for s in 0..2 {
            if !a.closed[s] { continue; }
            let c = if s == 0 { w.k.holds[GRIP] } else { w.k.holds[TWO] };
            let j = w.k.j.fingers[s].clone();
            w.over(c, 0., 1., &|i| j.contains(&i));
        }
        w.place(0);
    }
    /// The left hand stays where it belongs on a weapon for two hands.
    fn second(&self, w: &mut Work) {
        let on = (self.hold[TWO] + self.hold[POLE]) * (1. - self.old[2]) * (1. - self.old[1]);
        if on < 1e-3 { return; }
        let j = &w.k.j;
        let (goal, turn) = (w.wp[j.second], w.wq[j.second]);
        w.limb(j.arm[1], j.fore[1], j.hand[1], &goal, on);
        w.turn(j.hand[1], &turn, on);
    }
    /// No joint jumps, except when all of it starts anew.
    fn calm(&mut self, w: &mut Work, a: &Ask, from: usize) {
        if self.begun && self.kept.len() == w.q.len() && a.dt > 0. {
            let most = (22. + 23. * self.old[1].max(self.old[2])) * a.dt;
            for i in from..w.q.len() {
                let d = k3::between(&self.kept[i], &w.q[i]);
                if d > most { w.q[i] = mix(&self.kept[i], &w.q[i], most / d); }
            }
            w.place(0);
        }
        self.kept = w.q.clone();
    }
    /// What the hands hold: for handles the edge looks along the fingers.
    fn holding(&mut self, w: &Work, p: &Ref<Pose>, a: &Ask) {
        let j = &w.k.j;
        for s in 0..2 {
            let on = self.old[1 + s];
            let edge = if s == 0 { 1. } else { -1. };
            let g = j.grip[s];
            let mut at = w.wp[g];
            let mut q = mul(&w.wq[g], &k3::axis(0., 0., edge, std::f64::consts::FRAC_PI_2));
            if s == 0 && self.hold[PALM] > 0. {
                // things lie above the open hand, upright on it
                let level = w.wq[j.float];
                let up = k3::rot(&level, &[0., 1., 0.]);
                let f = k3::rot(&level, &[0., 0., 1.]);
                let t = self.hold[PALM];
                q = mix(&q, &level, t);
                // from the middle of the palm straight off it; what draws them goes a little up and forward from here, see Game and Hands
                let off = k3::sub(&w.wp[j.float], &w.wp[g]);
                let (out, high, ahead) = if a.own { (0.045, -0.030, 0.) } else { (0.006, 0.10, -0.13) };
                let off = k3::times(&off, out / k3::len(&off).max(1e-9));
                at = k3::lerp(&at, &k3::add(&k3::add(&w.wp[g], &off), &k3::add(&k3::times(&up, high), &k3::times(&f, ahead))), t);
            }
            let was = mul(&k3::inv(&a.face), &t4(&p.held_old(s as i32)));
            self.hands[s] = (k3::add(&a.at, &k3::rot(&a.face, &k3::times(&at, a.size))), mul(&a.face, &mix(&q, &was, on)));
        }
    }
    /// Puts the body into the world and lays the old bones along it.
    fn settle(&mut self, w: Work, sh: &Shell, p: &Ref<Pose>, a: &Ask) {
        let n = &w.k.sk.nodes;
        let w_head = w.k.j.head;
        for i in 0..n.len() {
            self.sq[i] = mul(&a.face, &w.skin(i));
            self.sp[i] = k3::add(&a.at, &k3::rot(&a.face, &k3::times(&w.wp[i], a.size)));
        }
        self.q = w.q;
        self.p = w.p;
        self.wq = w.wq;
        self.wp = w.wp;
        self.size = a.size;
        self.woman = a.woman;
        self.begun = true;
        // old clothes are as wide as this body, and follow what makes it different from others
        match &self.build {
            None => { p.girth.set(sh.size[a.woman as usize].clone()); p.shape.set(Arr::NULL); }
            Some(b) => {
                let g = &sh.size[a.woman as usize];
                p.girth.set(Arr::from_vec((0..g.len()).map(|i| { let w = &b.wide[i as usize]; arr![g[i][0] * w[0], g[i][1] * w[1], g[i][2] * w[2]] }).collect::<Vec<_>>()));
                p.shape.set(Arr::from_vec(b.soft.iter().map(|x| match x { None => Arr::NULL, Some(x) => Arr::from_vec(x.to_vec()) }).collect::<Vec<Arr<f64>>>()));
            }
        }
        p.joint.set(Arr::NULL);
        for i in 0..p.q.len() {
            let b = p.rig.get(i);
            if let Some((k, t)) = sh.of[i as usize] {
                p.wq.set(i, to(&mul(&self.sq[k], &t)));
                let fore = if k == w_head { k3::rot(&self.sq[k], &[0., 0., FACE * a.size]) } else { [0.; 3] };
                // all steps of the old forearm start at the elbow
                let from = if b.twist.get() > 0. && b.parent.get() >= 0 { sh.of[b.parent.get() as usize].map_or(k, |x| x.0) } else { k };
                for c in 0..3 { p.wp[i].set(c, self.sp[from][c as usize] + fore[c as usize]); }
            } else if b.mid.get() > 0 { p.half(i); } else if b.parent.get() >= 0 {
                let u = b.parent.get();
                let o = p.rig.get(u);
                let g = p.girth.peek()[u].clone();
                let v = k3::rot(&t4(&p.wq[u]), &[(b.x.get() - o.x.get()) * a.size * g[0], (b.y.get() - o.y.get()) * a.size * g[1], (b.z.get() - o.z.get()) * a.size * g[2] - if b.name.as_str().starts_with("cape") && !o.name.as_str().starts_with("cape") { BACK * a.size } else { 0. }]);
                for c in 0..3 { p.wp[i].set(c, p.wp[u][c] + v[c as usize]); }
                p.wq.set(i, Q::mul(&p.wq[u], &p.q[i]));
            }
        }
    }
}

/// What a figure does besides what its clips are for.
struct Doing {
    /// The left hand has nothing to do.
    spare: bool,
    /// How far the empty right hand hangs out of the way in the own view, 0 to 1.
    low: f64,
    hold: usize,
    old: [f64; 4],
    reach: f64,
    closed: [bool; 2],
}

impl Avatar {
    /// Chooses between clips and the old pose. seen: for the own eyes.
    fn doing(a: &Actor, f: &Ref<Fighter>, seen: bool) -> Doing {
        let p: Ref<Player> = a.g.player.get();
        let own = !p.is_null() && me(a) == p.a;
        let t = &f.travel;
        let kind = f.weapon.peek().kind.get();
        let tool = a.tool.get();
        let item = if own && tool.is_null() && !a.g.build.on.get() { p.held() } else { Ref::NULL };
        let bow = !item.is_null() && item.id.get() == Items::BOW;
        let moving = hypot(t.left.get(), t.forward.get()) > 0.4;
        let mut hold = 5;
        if !tool.is_null() {
            // a shovel counts as a staff in a fight, but it is held with both hands
            hold = if tool.type_.get() == items::Type::SHOVEL { POLE } else if kind == weapon::Kind::STAFF { STAFF } else if kind == weapon::Kind::SPEAR || kind == weapon::Kind::HALBERD || kind == weapon::Kind::SCYTHE { POLE } else if kind.gun()
                || kind == weapon::Kind::FISTS { 5 } else if kind.two.get() { TWO } else { GRIP };
        } else if !item.is_null() && item.tool.peek().is_null() && !bow { hold = PALM; }
        let pair = kind == weapon::Kind::DAGGERS || !a.second.peek().is_null();
        // the reach is a movement of the open hand: a tool would lie across it, so tools keep the stroke that was made for them
        let work = f.playing(&s!("dig")) && tool.is_null() || f.playing(&s!("place"));
        let free = f.act().is_null() || work;
        let whole = own && (p.riding.mounted() || !p.boat.peek().is_null() || p.climbing.get() || p.gliding.get()) || t.swim.get() || t.climb.get() || t.glide.get()
            || t.seat.get() > 0.01 || f.dodge.get() >= 0. || !a.seat.peek().is_null() && !seen;
        let fight = !f.attack.peek().is_null();
        let aims = f.guard.get() || f.aiming.get() || !tool.is_null() && kind.gun() || bow || pair && !tool.is_null();
        let all = if whole || fight || aims || !free { 1. } else { 0. };
        let legs = if whole || fight || !free && !moving || aims && !moving { 1. } else { 0. };
        let shield = !a.worn[wear::Slot::SHIELD.ordinal()].is_null() && kind.one_hand();
        let reach = if work && all < 0.5 {
            // both halves of a stroke are stretched so that it meets the block when the game says so
            let s = f.play_time();
            let (hit, end) = if f.playing(&s!("place")) { (0.10, 0.24) } else { (0.26, 0.52) };
            if s < hit { 0.5 * s / hit } else { 0.5 + 0.5 * ((s - hit) / (end - hit)).min(1.) }
        } else { -1. };
        let armed = !tool.is_null() && !kind.gun();
        // the left hand is seen only when it does something: climbing, swimming and riding, a shield, a weapon for two hands, a bow or gun, or fists in a fight
        let busy = own && (p.riding.mounted() || !p.boat.peek().is_null() || p.climbing.get() || p.gliding.get()) || t.swim.get() || t.climb.get() || t.glide.get();
        let fists = tool.is_null() && (fight || f.guard.get()) && hold == 5;
        // casting, throwing and gestures may need both hands
        let plain = f.act().is_null() || fight || ["dig", "place", "eat", "hurt"].iter().any(|n| f.playing(&s!(*n)));
        let spare = plain && matches!(hold, GRIP | PALM | 5) && !shield && !(pair && !tool.is_null()) && !busy && !bow && (tool.is_null() || !kind.gun()) && !fists;
        let low = if !spare || hold != 5 || !tool.is_null() || reach >= 0. || !f.act().is_null() { 0. } else if f.ready.get() > 0. { 0.5 } else { 1. };
        Doing {
            spare,
            low,
            hold,
            old: [all, all, if shield { 1. } else { all }, legs],
            reach,
            closed: [armed, armed && (pair || kind.two.get() && (hold != STAFF || all > 0.5) && (all < 0.5 || a.last_chan.peek().is_null() || a.last_chan.peek()[Motion::LON] > 0.5))],
        }
    }
    /// A moment in a reach: starts a little late and ends early, so that the arm is where it belongs at once.
    fn stroke(x: f64, hit: f64, long: f64, from: f64) -> f64 {
        if x < 0.5 { from + (hit - from) * x * 2. } else { hit + (long - 0.06 - hit) * (x - 0.5) * 2. }
    }

    /// The figure in the world. Call after the old pose was solved with the same place, turn and size.
    pub fn world(a: &Actor, p: &Ref<Pose>, f: &Ref<Fighter>, dt: f64, at: V, face: &Arr<f64>, size: f64, lift: &Arr<f64>, alone: bool) {
        let Some(kit) = Avatar::kit() else { return; };
        let body = p.body.get();
        if body.is_null() { return; }
        let mut lock = body.s.lock().unwrap();
        let st = lock.get_or_insert_with(|| Box::new(State::new(kit)));
        let sh = kit.shell(&p.rig);
        let d = Avatar::doing(a, f, false);
        let ask = Ask { dt, size, at, face: t4(face), woman: a.person.peek().female.get(), old: d.old, hold: d.hold, reach: d.reach, closed: d.closed, own: false };
        let past = st.past(&sh, p, &ask);
        st.weights(&ask);
        st.build(kit, &sh, &a.person.get(), &p.rig);
        let t = &f.travel;
        let first = !st.begun;
        let quick = if first { 9. } else { dt };
        // ---------------------------------------------------- which clips
        let (left, ahead) = if alone { (0., 0.) } else { (t.left.get(), t.forward.get()) };
        let v = hypot(left, ahead);
        let go = soft(0.05, 0.7, v);
        let low = if alone { 0. } else { t.crouch.get().clamp(0., 1.) };
        let air = !t.ground.get() && !alone;
        let ready = if f.ready.get() > 0. || f.guard.get() || d.reach >= 0. { 1. } else { 0. };
        if air { st.fell = true; st.land = 9.; } else if st.fell { st.fell = false; st.land = 0.; }
        st.land += dt;
        let landing = !air && st.land < 0.30 && v < 1.2 && low < 0.3;
        let jump = if air || landing { 1. } else { 0. };
        let want = [(1. - low) * (1. - go) * (1. - ready), (1. - low) * (1. - go) * ready, (1. - low) * go, low * (1. - go), low * go];
        ease(&mut st.w[JUMP], jump, if air { 16. } else { 11. }, quick);
        for i in 0..5 { ease(&mut st.w[i], want[i] * (1. - jump), 13., quick); }
        let all: f64 = st.w.iter().sum();
        for x in st.w.iter_mut() { *x /= all.max(1e-6); if *x < 0.002 { *x = 0.; } }
        // ---------------------------------------------------- stride: the ground passes as fast as the feet go back
        let on = st.w[RUN] + st.w[SNEAK];
        let slow = if on > 1e-4 { (st.w[RUN] * RUN_SPEED + st.w[SNEAK] * SNEAK_SPEED) / on } else { RUN_SPEED };
        let x = v / slow;
        let long = if x < 1. { x.max(0.02).sqrt() } else { x / (1. + (x - 1.) * 0.55) };
        let mut way = left.atan2(ahead);
        if v > 0.3 { st.back = way.abs() > if st.back { 1.50 } else { 1.72 }; }
        if st.back { way += if way > 0. { -PI } else { PI }; }
        if v < 0.2 { way = 0.; }
        if first || (way - st.way).abs() > 2.4 { st.way = way; } else { ease(&mut st.way, way, 14., dt); }
        let (run, sneak) = (&kit.sk.clips[kit.world[RUN]], &kit.sk.clips[kit.world[SNEAK]]);
        let cycle = if on > 1e-4 { (st.w[RUN] * RUN_SPEED * run.seconds + st.w[SNEAK] * SNEAK_SPEED * sneak.seconds) / on } else { RUN_SPEED * run.seconds };
        if v > 0.05 { st.gait = (st.gait + dt * v / (cycle * long) * if st.back { -1. } else { 1. }).rem_euclid(1.); }
        let gait = st.gait;
        // rising and falling choose the picture of the jump, landing plays its end
        let leap = if air { let y = t.vy.get() / size; if y > 0. { 0.64 - 0.20 * (y / 7.).min(1.) } else { 0.64 + 0.22 * (-y / 7.).min(1.) } } else { 0.93 + st.land * 1.55 };
        let time = |c: usize| st.time % kit.sk.clips[c].seconds;
        let mut w = Work::new(kit, &st.build);
        w.layers(&[(kit.world[RELAXED], time(kit.world[RELAXED]), st.w[RELAXED]), (kit.world[READY], time(kit.world[READY]), st.w[READY]),
            (kit.world[RUN], gait * run.seconds, st.w[RUN]), (kit.world[CROUCH], time(kit.world[CROUCH]), st.w[CROUCH]),
            (kit.world[SNEAK], gait * sneak.seconds, st.w[SNEAK]), (kit.world[JUMP], leap, st.w[JUMP])]);
        let j = &kit.j;
        // ---------------------------------------------------- arms: reaching, then what they hold
        let strike = Avatar::stroke(st.reach_at, 0.433, 0.933, 0.14);
        let still = (1. - go) * (1. - low) * (1. - st.w[JUMP]);
        let high = j.spine;
        let legs: Vec<usize> = (0..2).flat_map(|s| [j.leg[s], j.shin[s], j.foot[s], j.toe[s]]).chain([j.hips]).collect();
        w.over(kit.reach, strike, st.reach, &|i| i >= high && !legs.contains(&i));
        w.over(kit.reach, strike, st.reach * still, &|i| legs.contains(&i));
        let arm = [j.clav[0], j.arm[0], j.arm_half[0], j.fore[0], j.fore_half[0], j.fore_full[0], j.hand[0]];
        for h in 0..5 {
            let c = kit.holds[h];
            w.over(c, 0., st.hold[h] * (1. - st.reach), &|i| arm.contains(&i));
            w.over(c, 0., st.hold[h], &|i| !arm.contains(&i) && kit.sk.clips[c].moves(i) && (h > GRIP && h != PALM || i != j.arm[1]));
        }
        w.place(0);
        // ---------------------------------------------------- legs
        let mut feet = [0, 1].map(|s| (w.wp[j.foot[s]], w.wq[j.foot[s]]));
        // the ball of the foot is what stands still, the heel rises early
        let balls = [0, 1].map(|s| w.wp[j.toe[s]]);
        let gone = st.way * on;
        let (turn, path) = (k3::axis(0., 1., 0., gone * 0.5), k3::axis(0., 1., 0., st.way));
        if gone.abs() > 1e-3 {
            let (sp, ch) = (w.wq[j.spine], w.wq[j.chest]);
            let t = mul(&turn, &w.wq[j.hips]);
            w.turn(j.hips, &t, 1.);
            w.turn(j.spine, &mul(&k3::axis(0., 1., 0., gone * 0.22), &sp), 1.);
            w.turn(j.chest, &ch, 1.);
        }
        for s in 0..2 {
            let (p, q) = &mut feet[s];
            let b = balls[s];
            let to = k3::lerp(&b, &k3::rot(&path, &[b[0], b[1], b[2] * long]), on);
            let twist = k3::axis(0., 1., 0., gone * 0.8);
            *p = k3::sub(&to, &k3::rot(&twist, &k3::sub(&b, p)));
            *q = mul(&twist, q);
            if !lift.is_null() { p[1] += lift[if s == 0 { 1 } else { 0 }]; }
        }
        let o = st.old[3];
        let old_hips = sh.from[j.hips].unwrap().0;
        let mut root = w.wp[j.hips];
        if !lift.is_null() { root[1] += lift[0].min(lift[1]).min(0.) * 0.92; }
        if o > 0. {
            let h = past.p[old_hips];
            root = k3::lerp(&root, &[h[0] * 0.93, h[1] * 0.925, h[2] * 0.93], o);
            if let Some(t) = past.of(j.hips) { w.skin_to(j.hips, &t, o); }
            for s in 0..2 {
                for i in [j.leg[s], j.shin[s]] { if let Some(t) = past.of(i) { w.skin_to(i, &t, o); } }
                let k = sh.from[j.foot[s]].unwrap().0;
                let to = past.p[k];
                feet[s].0 = k3::lerp(&feet[s].0, &[to[0], to[1], to[2] * 0.96], o);
                if let Some(t) = past.of(j.foot[s]) { feet[s].1 = mix(&feet[s].1, &mul(&t, &kit.sk.nodes[j.foot[s]].wq), o); }
                w.q[j.toe[s]] = mix(&w.q[j.toe[s]], &kit.sk.nodes[j.toe[s]].q, o);
            }
        }
        // a long step is paid for with the height of the hips
        let reach = k3::len(&kit.sk.nodes[j.shin[0]].t) + k3::len(&kit.sk.nodes[j.foot[0]].t);
        let mut drop: f64 = 0.;
        for s in 0..2 {
            let hip = k3::add(&root, &k3::sub(&w.wp[j.leg[s]], &w.wp[j.hips]));
            let (dx, dz) = (feet[s].0[0] - hip[0], feet[s].0[2] - hip[2]);
            let most = (reach * reach * 0.997 - dx * dx - dz * dz).max(0.).sqrt() + feet[s].0[1];
            drop = drop.max(hip[1] - most);
        }
        root[1] -= drop.min(0.16) * (1. - st.w[JUMP]);
        let up = kit.sk.nodes[j.hips].parent as usize;
        w.p[j.hips] = k3::rot(&k3::inv(&w.wq[up]), &k3::sub(&root, &w.wp[up]));
        w.place(0);
        for s in 0..2 {
            w.limb(j.leg[s], j.shin[s], j.foot[s], &feet[s].0, 1.);
            w.turn(j.foot[s], &feet[s].1, 1.);
        }
        // ---------------------------------------------------- the rest
        st.upper(&mut w, &past, &ask);
        st.fists(&mut w, &ask);
        if !a.face.peek().is_null() {
            let c = a.face.peek();
            let k = (1. - st.old[0]) * (1. - st.w[JUMP] * 0.5);
            let (x, y, z) = (c.nod.get() * k, c.turn.get() * k, c.lean.get() * k);
            let t = mul(&euler(x * 0.4, y * 0.4, z * 0.4), &w.wq[j.neck]);
            w.turn(j.neck, &t, 1.);
            let t = mul(&euler(x * 0.6, y * 0.6, z * 0.6), &w.wq[j.head]);
            w.turn(j.head, &t, 1.);
        }
        st.calm(&mut w, &ask, high);
        for s in 0..2 {
            w.limb(j.leg[s], j.shin[s], j.foot[s], &feet[s].0, 1.);
            w.turn(j.foot[s], &feet[s].1, 1.);
        }
        st.second(&mut w);
        // both hands stay on a weapon for two
        if d.closed[1] || !a.tool.peek().is_null() && f.weapon.peek().kind.get().gun() { w.grips(p, &ask, [st.old[1], st.old[2]]); }
        w.shares();
        st.holding(&w, p, &ask);
        st.settle(w, &sh, p, &ask);
        std::mem::drop(lock);
        body.live.set(true);
    }

    /// The own arms as the eyes see them. at and q: where the old arms were put, view: the way the camera looks.
    pub fn eyes(h: &Hands, a: &Actor, p: &Ref<Pose>, dt: f64) {
        let Some(kit) = Avatar::kit() else { return; };
        let body = p.body.get();
        if body.is_null() { return; }
        let mut lock = body.s.lock().unwrap();
        let st = lock.get_or_insert_with(|| Box::new(State::new(kit)));
        let sh = kit.shell(&p.rig);
        let f = a.f.get();
        let d = Avatar::doing(a, &f, true);
        let size = h.size();
        let t = &f.travel;
        let mut old = d.old;
        // sprinting arms come from the old pose, which knows that
        if h.f.run.get() > 0.5 && d.reach < 0. && d.hold == 5 { old[1] = 1.; old[2] = 1.; }
        let look = h.q.get();
        let mut ask = Ask { dt, size, at: v3(h.at.peek()), face: t4(&look), woman: a.person.peek().female.get(), old, hold: d.hold, reach: d.reach, closed: d.closed, own: true };
        let past = st.past(&sh, p, &ask);
        st.weights(&ask);
        st.build(kit, &sh, &a.person.get(), &p.rig);
        let quick = if st.begun { dt } else { 9. };
        let base = if d.hold < 5 { d.hold } else if f.ready.get() > 0. && a.tool.peek().is_null() { 6 } else { 5 };
        for i in 0..7 { ease(&mut st.seen[i], if i == base { 1. } else { 0. }, 13., quick); if st.seen[i] < 0.002 { st.seen[i] = 0.; } }
        let mut w = Work::new(kit, &st.build);
        let list: Vec<(usize, f64, f64)> = (0..7).map(|i| (kit.seen[i], st.time % kit.sk.clips[kit.seen[i]].seconds, st.seen[i])).collect();
        w.layers(&list);
        let j = &kit.j;
        let strike = Avatar::stroke(st.reach_at, 0.333, 0.8, 0.10);
        let fingers = &j.fingers[0];
        let held = d.hold < 5;
        w.over(kit.seen_reach, strike, st.reach, &|i| !(held && fingers.contains(&i)));
        w.place(0);
        // the camera of the clip comes to the eyes
        let cam = mul(&kit.sk.nodes[j.camera].wq, &k3::inv(&w.wq[j.camera]));
        let eye = w.wp[j.camera];
        st.upper(&mut w, &past, &ask);
        st.fists(&mut w, &ask);
        st.calm(&mut w, &ask, j.hips);
        st.second(&mut w);
        w.shares();
        let on = st.old[1];
        let clip_face = mul(&t4(&look), &cam);
        let face = mix(&clip_face, &t4(&look), on);
        // steps, landing and taking something new in hand
        let ph = t.phase.get() * std::f64::consts::TAU;
        let step = h.f.on.get() * (0.009 + 0.011 * h.f.run.get());
        let fresh = h.f.fresh.get();
        let mut sway = [-ph.sin() * step * 1.2, (2. * ph + 0.5).cos() * step * 0.8 - 0.34 * fresh * fresh - 0.03 * h.f.run.get(), 0.];
        for k in 0..3 { sway[k] += h.f.push[k as i32]; }
        let clip_at = k3::add(&k3::times(&k3::rot(&clip_face, &eye), -size), &k3::times(&k3::rot(&t4(&look), &sway), size));
        // where the old pose leads, the shoulders stay where the old ones were and the hands hold things exactly where they always did
        let mut off = [0.; 3];
        for s in 0..2 { if let Some((o, _)) = sh.from[j.arm[s]] { off = k3::add(&off, &k3::times(&k3::sub(&past.p[o], &w.wp[j.arm[s]]), 0.5)); } }
        // behind sights the shoulders would stand in the picture
        if f.aiming.get() { off = k3::add(&off, &k3::times(&[0., -0.10, -0.10], h.f.aim.get())); }
        let old_at = k3::add(&ask.at, &k3::times(&k3::rot(&t4(&look), &off), size));
        ask.face = face;
        ask.at = k3::lerp(&clip_at, &old_at, on);
        w.grips(p, &ask, [st.old[1], st.old[2]]);
        w.shares();
        // an empty left hand only stands in the picture, and the right one waits at its lower edge
        // both are back at once when they are needed: a punch lands a tenth of a second after it began
        ease(&mut st.away, if d.spare { 1. } else { 0. }, if d.spare { 12. } else { 50. }, quick);
        let rate = if d.low > st.low { 7. } else { 50. };
        ease(&mut st.low, d.low, rate, quick);
        // an empty hand that reaches goes to the middle of the view
        let to = if held { 0. } else { 0.05 * st.reach };
        for (s, aside, by) in [(0, to, 0.13 * st.low), (1, 0., 0.6 * st.away)] {
            if aside + by < 1e-3 { continue; }
            let down = k3::rot(&k3::inv(&face), &k3::rot(&t4(&look), &[aside, -by, 0.]));
            let mut arm = vec![false; w.wp.len()];
            for i in 0..arm.len() {
                let u = kit.sk.nodes[i].parent;
                arm[i] = i == j.clav[s] || u >= 0 && arm[u as usize];
                if arm[i] { w.wp[i] = k3::add(&w.wp[i], &down); }
            }
        }
        st.holding(&w, p, &ask);
        st.settle(w, &sh, p, &ask);
        std::mem::drop(lock);
        body.live.set(true);
    }
    /// From where to where a part of an old model goes in its rest pose; for the checks.
    pub fn span(m: &Ref<cast::Model>, part: i32) -> String {
        if m.is_null() { return "not there".into(); }
        let b = m.bounds();
        let mut t = if b.is_null() { String::new() } else { format!("all {:?}", b.slice()) };
        let v = m.near.peek().v.get();
        if v.is_null() { return t + ", corners are gone"; }
        let (mut lo, mut hi) = ([9f32; 3], [-9f32; 3]);
        for c in v.slice().chunks(9).filter(|c| c[7] & 15 == part) {
            for k in 0..3 { let x = f32::from_bits(c[k] as u32); lo[k] = lo[k].min(x); hi[k] = hi[k].max(x); }
        }
        t += &format!(", part {:?} {:?}", lo, hi);
        t
    }
    /// How far the empty left hand is out of the own view, 0 to 1; for the checks.
    pub fn away(p: &Ref<Pose>) -> f64 {
        let b = p.body.get();
        if b.is_null() { return 0.; }
        b.s.lock().unwrap().as_ref().map(|s| s.away).unwrap_or(0.)
    }
    /// Where the ball of a foot is in the world, 0 right, 1 left; for the checks.
    pub fn foot(p: &Ref<Pose>, side: usize) -> V {
        let b = p.body.get();
        if b.is_null() { return [0.; 3]; }
        let s = b.s.lock().unwrap();
        match (s.as_ref(), Avatar::kit()) { (Some(s), Some(k)) => s.sp[k.j.toe[side]], _ => [0.; 3] }
    }
    /// The step the hero is in, 0 to 1, for the sound of the feet; below 0 when the old body walks.
    pub fn gait(a: &Actor) -> f64 {
        let b = a.pose.peek().body.get();
        if b.is_null() || !b.live.get() { return -1.; }
        b.s.lock().unwrap().as_ref().map(|s| if s.old[3] > 0.5 { -1. } else if s.back {
            // going backwards the clip runs the other way, and a foot lands where it lifted off
            (0.32 - s.gait).rem_euclid(1.)
        } else { s.gait }).unwrap_or(-1.)
    }
}
