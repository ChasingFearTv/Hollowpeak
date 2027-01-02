#[allow(unused_imports)]
use crate::prelude::*;
use std::collections::HashMap;

/// A body made elsewhere that brings its own skeleton: a GLB with four weights for every corner, shape keys and clips. Models reads things without bones;
/// this reads the player character (art/player_character). Nothing here knows about the game, see hp::avatar for that.
pub type V = [f64; 3];
/// A turn: x, y, z, w, as in Q.
pub type T = [f64; 4];
pub const STILL: T = [0., 0., 0., 1.];

pub fn mul(a: &T, b: &T) -> T {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}
pub fn inv(a: &T) -> T { [-a[0], -a[1], -a[2], a[3]] }
pub fn rot(q: &T, v: &V) -> V {
    let t = [2. * (q[1] * v[2] - q[2] * v[1]), 2. * (q[2] * v[0] - q[0] * v[2]), 2. * (q[0] * v[1] - q[1] * v[0])];
    [
        v[0] + q[3] * t[0] + q[1] * t[2] - q[2] * t[1],
        v[1] + q[3] * t[1] + q[2] * t[0] - q[0] * t[2],
        v[2] + q[3] * t[2] + q[0] * t[1] - q[1] * t[0],
    ]
}
pub fn unit(q: T) -> T {
    let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if l < 1e-12 { STILL } else { [q[0] / l, q[1] / l, q[2] / l, q[3] / l] }
}
pub fn axis(x: f64, y: f64, z: f64, a: f64) -> T {
    let l = (x * x + y * y + z * z).sqrt().max(1e-12);
    let s = (a / 2.).sin() / l;
    [x * s, y * s, z * s, (a / 2.).cos()]
}
/// From a to b the short way.
pub fn mix(a: &T, b: &T, t: f64) -> T {
    let d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    let s = if d < 0. { -t } else { t };
    unit([a[0] * (1. - t) + b[0] * s, a[1] * (1. - t) + b[1] * s, a[2] * (1. - t) + b[2] * s, a[3] * (1. - t) + b[3] * s])
}
/// How far apart two turns are, in radians.
pub fn between(a: &T, b: &T) -> f64 { 2. * (a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]).abs().min(1.).acos() }
pub fn add(a: &V, b: &V) -> V { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn sub(a: &V, b: &V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn times(a: &V, k: f64) -> V { [a[0] * k, a[1] * k, a[2] * k] }
pub fn lerp(a: &V, b: &V, t: f64) -> V { [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t] }
pub fn dot(a: &V, b: &V) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn cross(a: &V, b: &V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
pub fn len(a: &V) -> f64 { dot(a, a).sqrt() }
/// The smallest turn that takes the way of a into the way of b.
pub fn arc(a: &V, b: &V) -> T {
    let (la, lb) = (len(a), len(b));
    if la < 1e-9 || lb < 1e-9 { return STILL; }
    let c = cross(a, b);
    let w = la * lb + dot(a, b);
    if w < 1e-9 * la * lb {
        let side = if a[0].abs() < 0.8 * la { cross(a, &[1., 0., 0.]) } else { cross(a, &[0., 1., 0.]) };
        return axis(side[0], side[1], side[2], std::f64::consts::PI);
    }
    unit([c[0], c[1], c[2], w])
}
/// How far q turns around the line n.
pub fn twist(q: &T, n: &V) -> f64 {
    let a = 2. * ((q[0] * n[0] + q[1] * n[1] + q[2] * n[2]) / len(n)).atan2(q[3]);
    if a > std::f64::consts::PI { a - std::f64::consts::TAU } else if a < -std::f64::consts::PI { a + std::f64::consts::TAU } else { a }
}

/// A joint. Parents always come before their children. q and t lie in the parent, wq and wp are where it rests in the body.
pub struct Node {
    pub name: String,
    pub parent: i32,
    pub t: V,
    pub q: T,
    pub wp: V,
    pub wq: T,
}

/// A piece of one material. Corners as in the file; the shape key is given as what it adds.
#[derive(Default)]
pub struct Prim {
    pub mesh: String,
    pub material: i32,
    pub pos: Vec<V>,
    pub nor: Vec<V>,
    pub uv: Vec<[f64; 2]>,
    pub key_pos: Vec<V>,
    pub key_nor: Vec<V>,
    /// Numbers of nodes, and how much each pulls.
    pub joints: Vec<[usize; 4]>,
    pub weights: Vec<[f64; 4]>,
    pub tri: Vec<u32>,
}

impl Prim {
    /// A new corner on the way from a to b; returns its number.
    fn between(&mut self, a: usize, b: usize, t: f64) -> u32 {
        for l in [&mut self.pos, &mut self.key_pos, &mut self.nor, &mut self.key_nor] { let v = lerp(&l[a], &l[b], t); l.push(v); }
        self.uv.push([0, 1].map(|k| self.uv[a][k] + (self.uv[b][k] - self.uv[a][k]) * t));
        let mut all: Vec<(usize, f64)> = Vec::new();
        for (c, by) in [(a, 1. - t), (b, t)] {
            for k in 0..4 {
                let (j, w) = (self.joints[c][k], self.weights[c][k] * by);
                if w <= 0. { continue; }
                match all.iter_mut().find(|x| x.0 == j) { Some(x) => x.1 += w, None => all.push((j, w)) }
            }
        }
        all.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        all.resize(4, (0, 0.));
        let sum = all.iter().map(|x| x.1).sum::<f64>().max(1e-9);
        self.joints.push([0, 1, 2, 3].map(|k| all[k].0));
        self.weights.push([0, 1, 2, 3].map(|k| all[k].1 / sum));
        self.pos.len() as u32 - 1
    }
}

#[derive(Default, Clone)]
pub struct Material {
    pub name: String,
    pub colour: [f64; 4],
    pub metal: f64,
    pub rough: f64,
    pub base: i32,
    pub normal: i32,
    pub orm: i32,
}

/// Turns and places of some joints at 30 pictures a second; the last picture is at the very end.
pub struct Clip {
    pub name: String,
    pub seconds: f64,
    pub turns: Vec<(usize, Vec<T>)>,
    pub places: Vec<(usize, Vec<V>)>,
}
impl Clip {
    pub const RATE: f64 = 30.;
    fn at(n: usize, t: f64) -> (usize, usize, f64) {
        let x = (t * Clip::RATE).clamp(0., (n - 1) as f64);
        let i = x as usize;
        (i, (i + 1).min(n - 1), x - i as f64)
    }
    /// Writes the pose at t seconds over q and p and leaves joints without keys alone.
    pub fn sample(&self, t: f64, q: &mut [T], p: &mut [V]) {
        for (j, k) in &self.turns {
            let (a, b, f) = Clip::at(k.len(), t);
            q[*j] = mix(&k[a], &k[b], f);
        }
        for (j, k) in &self.places {
            let (a, b, f) = Clip::at(k.len(), t);
            p[*j] = lerp(&k[a], &k[b], f);
        }
    }
    pub fn moves(&self, node: usize) -> bool { self.turns.iter().any(|(j, _)| *j == node) }
}

pub struct Skinned {
    pub nodes: Vec<Node>,
    pub prims: Vec<Prim>,
    pub materials: Vec<Material>,
    pub images: Vec<Vec<u8>>,
    pub clips: Vec<Clip>,
    names: HashMap<String, usize>,
}

fn whole(a: &Any, other: i32) -> i32 { Json::in_(a, other) }
fn of(m: &Map<Str, Any>, k: &str) -> Any { m.get(&Str::from(k.to_string())) }
fn text(a: &Any) -> String { if a.is_null() { String::new() } else { a.take::<Str>().as_str().to_string() } }
fn many(a: &Any) -> Vec<f64> { Json::list(a).iter().map(|x| Json::num(&x, 0.)).collect() }

/// What stands between the outer brackets of a JSON text, cut at its commas.
fn cut(s: &str) -> Vec<&str> {
    let s = s.trim();
    if s.len() < 2 { return Vec::new(); }
    let s = &s[1..s.len() - 1];
    let (mut r, mut from, mut deep, mut word, mut skip) = (Vec::new(), 0, 0, false, false);
    for (i, c) in s.bytes().enumerate() {
        if skip { skip = false; continue; }
        match c {
            b'\\' if word => skip = true,
            b'"' => word = !word,
            _ if word => {}
            b'{' | b'[' => deep += 1,
            b'}' | b']' => deep -= 1,
            b',' if deep == 0 => { r.push(&s[from..i]); from = i + 1; }
            _ => {}
        }
    }
    if !s[from..].trim().is_empty() { r.push(&s[from..]); }
    r
}
/// The same as Json::read, but in small pieces: that one looks through its whole text for every letter, which took 2.7 s for this file.
fn json(s: &str) -> Map<Str, Any> {
    let read = |s: &str| Json::read(&Str::from(s.trim().to_string()));
    let g: Map<Str, Any> = Map::linked();
    for p in cut(s) {
        let Some((k, v)) = p.split_once(':') else { continue };
        let v = if v.trim().starts_with('[') {
            let l: List<Any> = List::new();
            for e in cut(v) { l.add(read(e)); }
            Any::of(l)
        } else { read(v) };
        g.put_quiet(Str::from(k.trim().trim_matches('"').to_string()), v);
    }
    g
}

struct File {
    bin: Vec<u8>,
    acc: Vec<Map<Str, Any>>,
    views: Vec<Map<Str, Any>>,
}
impl File {
    fn part(&self, view: i32) -> (usize, usize, usize) {
        let v = &self.views[view as usize];
        (whole(&of(v, "byteOffset"), 0) as usize, whole(&of(v, "byteLength"), 0) as usize, whole(&of(v, "byteStride"), 0) as usize)
    }
    fn number(&self, o: usize, kind: i32, norm: bool) -> f64 {
        let b = &self.bin;
        let k = |x: f64, most: f64| if norm { (x / most).max(-1.) } else { x };
        match kind {
            5120 => k(b[o] as i8 as f64, 127.),
            5121 => k(b[o] as f64, 255.),
            5122 => k(i16::from_le_bytes([b[o], b[o + 1]]) as f64, 32767.),
            5123 => k(u16::from_le_bytes([b[o], b[o + 1]]) as f64, 65535.),
            5125 => u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as f64,
            _ => f32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as f64,
        }
    }
    fn size(kind: i32) -> usize { match kind { 5120 | 5121 => 1, 5122 | 5123 => 2, _ => 4 } }
    /// All numbers of an accessor, also of a sparse one, which only lists the places where it is not zero.
    fn numbers(&self, i: i32) -> Result<(Vec<f64>, usize), String> {
        if i < 0 || i as usize >= self.acc.len() { return Err("a list of numbers is missing".into()); }
        let a = &self.acc[i as usize];
        let n = whole(&of(a, "count"), 0) as usize;
        let kind = whole(&of(a, "componentType"), 5126);
        let norm = of(a, "normalized") == Any::of(true);
        let k = match text(&of(a, "type")).as_str() { "SCALAR" => 1, "VEC2" => 2, "VEC3" => 3, "VEC4" => 4, "MAT4" => 16, _ => return Err("odd numbers".into()) };
        let mut r = vec![0.; n * k];
        let wide = File::size(kind);
        let view = whole(&of(a, "bufferView"), -1);
        if view >= 0 {
            let (from, _, step) = self.part(view);
            let from = from + whole(&of(a, "byteOffset"), 0) as usize;
            let step = if step == 0 { wide * k } else { step };
            if n > 0 && from + (n - 1) * step + wide * k > self.bin.len() { return Err("numbers lie outside the file".into()); }
            for e in 0..n { for c in 0..k { r[e * k + c] = self.number(from + e * step + c * wide, kind, norm); } }
        }
        let sparse = of(a, "sparse");
        if !sparse.is_null() {
            let s = Json::map(&sparse);
            let (at, to) = (Json::map(&of(&s, "indices")), Json::map(&of(&s, "values")));
            let m = whole(&of(&s, "count"), 0) as usize;
            let ik = whole(&of(&at, "componentType"), 5123);
            let io = self.part(whole(&of(&at, "bufferView"), 0)).0 + whole(&of(&at, "byteOffset"), 0) as usize;
            let vo = self.part(whole(&of(&to, "bufferView"), 0)).0 + whole(&of(&to, "byteOffset"), 0) as usize;
            if io + m * File::size(ik) > self.bin.len() || vo + m * k * wide > self.bin.len() { return Err("numbers lie outside the file".into()); }
            for e in 0..m {
                let t = self.number(io + e * File::size(ik), ik, false) as usize;
                if t >= n { return Err("a sparse list points outside itself".into()); }
                for c in 0..k { r[t * k + c] = self.number(vo + (e * k + c) * wide, kind, norm); }
            }
        }
        Ok((r, k))
    }
    fn threes(&self, i: i32) -> Result<Vec<V>, String> {
        let (r, k) = self.numbers(i)?;
        if k != 3 { return Err("three numbers were expected".into()); }
        Ok(r.chunks(3).map(|c| [c[0], c[1], c[2]]).collect())
    }
}

impl Skinned {
    /// Gives the surface of one material corners along a plane (place and way), on the side of the body where x has the sign of side (0: both). Its shape stays the same.
    /// near: what lies nearer to the plane is on it.
    pub fn split(&mut self, material: &str, side: f64, at: &V, way: &V, near: f64) {
        let way = times(way, 1. / len(way));
        let of: Vec<bool> = self.materials.iter().map(|m| m.name == material).collect();
        for p in self.prims.iter_mut().filter(|p| p.material >= 0 && of[p.material as usize]) {
            let far: Vec<f64> = p.pos.iter().map(|q| { let d = dot(&sub(q, at), &way); if d.abs() <= near { 0. } else { d } }).collect();
            let mut made = HashMap::<(u32, u32), u32>::new();
            let mut tri = Vec::with_capacity(p.tri.len());
            for t in std::mem::take(&mut p.tri).chunks(3) {
                let d = [0, 1, 2].map(|k| far[t[k] as usize]);
                if t.iter().any(|c| p.pos[*c as usize][0] * side < -1e-5) || d.iter().all(|x| *x >= 0.) || d.iter().all(|x| *x <= 0.) { tri.extend(t); continue; }
                let mut ends = [Vec::new(), Vec::new()];
                for k in 0..3 {
                    let (a, b) = (t[k], t[(k + 1) % 3]);
                    let (x, y) = (d[k], d[(k + 1) % 3]);
                    if x >= 0. { ends[0].push(a); }
                    if x <= 0. { ends[1].push(a); }
                    if x * y < 0. {
                        let c = *made.entry((a.min(b), a.max(b))).or_insert_with(|| {
                            // the same way round on both sides of a seam, so that it stays closed
                            let (a, b, x, y) = if p.pos[a as usize].partial_cmp(&p.pos[b as usize]) == Some(std::cmp::Ordering::Greater) { (b, a, y, x) } else { (a, b, x, y) };
                            p.between(a as usize, b as usize, x / (x - y))
                        });
                        ends[0].push(c);
                        ends[1].push(c);
                    }
                }
                for e in &ends { for k in 1..e.len().max(1) - 1 { tri.extend([e[0], e[k], e[k + 1]]); } }
            }
            p.tri = tri;
        }
    }
    pub fn read(f: &Path) -> Result<Skinned, String> {
        let bytes: Vec<u8> = Files::read_all_bytes(f).slice().iter().map(|b| *b as u8).collect();
        let word = |o: usize| u32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]) as usize;
        if bytes.len() < 28 || word(0) != 0x46546c67 { return Err("not a GLB file (a Git LFS pointer?)".into()); }
        let l = word(12);
        if 28 + l > bytes.len() { return Err("the file is cut short".into()); }
        let g = json(&String::from_utf8_lossy(&bytes[20..20 + l]));
        let maps = |k: &str| -> Vec<Map<Str, Any>> { Json::list(&of(&g, k)).iter().map(|x| Json::map(&x)).collect() };
        let file = File { bin: bytes[28 + l..].to_vec(), acc: maps("accessors"), views: maps("bufferViews") };

        // joints, parents first
        let raw = maps("nodes");
        let mut up = vec![-1i32; raw.len()];
        for (i, n) in raw.iter().enumerate() { for c in Json::list(&of(n, "children")).iter() { up[whole(&c, 0) as usize] = i as i32; } }
        let mut order: Vec<usize> = (0..raw.len()).filter(|i| up[*i] < 0).collect();
        let mut i = 0;
        while i < order.len() {
            for c in Json::list(&of(&raw[order[i]], "children")).iter() { order.push(whole(&c, 0) as usize); }
            i += 1;
        }
        let mut place = vec![0usize; raw.len()];
        for (k, o) in order.iter().enumerate() { place[*o] = k; }
        let mut nodes: Vec<Node> = Vec::new();
        let mut names = HashMap::new();
        for o in &order {
            let n = &raw[*o];
            let t = many(&of(n, "translation"));
            let q = many(&of(n, "rotation"));
            let t = if t.len() == 3 { [t[0], t[1], t[2]] } else { [0.; 3] };
            let q = if q.len() == 4 { unit([q[0], q[1], q[2], q[3]]) } else { STILL };
            let parent = if up[*o] < 0 { -1 } else { place[up[*o] as usize] as i32 };
            let (wp, wq) = if parent < 0 { (t, q) } else {
                let p = &nodes[parent as usize];
                (add(&p.wp, &rot(&p.wq, &t)), mul(&p.wq, &q))
            };
            let name = text(&of(n, "name"));
            names.insert(name.clone(), nodes.len());
            nodes.push(Node { name, parent, t, q, wp, wq });
        }

        let image = |m: &Any| -> i32 {
            if m.is_null() { return -1; }
            let t = whole(&of(&Json::map(m), "index"), -1);
            let all = Json::list(&of(&g, "textures"));
            if t < 0 || t >= all.size() { -1 } else { whole(&of(&Json::map(&all.get(t)), "source"), -1) }
        };
        let materials = maps("materials").iter().map(|m| {
            let p = Json::map(&of(m, "pbrMetallicRoughness"));
            let c = many(&of(&p, "baseColorFactor"));
            Material {
                name: text(&of(m, "name")),
                colour: if c.len() == 4 { [c[0], c[1], c[2], c[3]] } else { [1.; 4] },
                metal: Json::num(&of(&p, "metallicFactor"), 1.),
                rough: Json::num(&of(&p, "roughnessFactor"), 1.),
                base: image(&of(&p, "baseColorTexture")),
                normal: image(&of(m, "normalTexture")),
                orm: image(&of(&p, "metallicRoughnessTexture")),
            }
        }).collect();
        let mut images = Vec::new();
        for m in maps("images") {
            let (o, n, _) = file.part(whole(&of(&m, "bufferView"), 0));
            if o + n > file.bin.len() { return Err("a picture lies outside the file".into()); }
            images.push(file.bin[o..o + n].to_vec());
        }

        // what hangs on the bones
        let meshes = maps("meshes");
        let skins = maps("skins");
        let mut prims = Vec::new();
        for n in &raw {
            let m = whole(&of(n, "mesh"), -1);
            let s = whole(&of(n, "skin"), -1);
            if m < 0 || s < 0 { continue; }
            let joints: Vec<usize> = Json::list(&of(&skins[s as usize], "joints")).iter().map(|x| place[whole(&x, 0) as usize]).collect();
            let name = text(&of(n, "name"));
            for p in Json::list(&of(&meshes[m as usize], "primitives")).iter() {
                let p = Json::map(&p);
                let a = Json::map(&of(&p, "attributes"));
                let at = |k: &str| whole(&of(&a, k), -1);
                let mut o = Prim { mesh: name.clone(), material: whole(&of(&p, "material"), -1), ..Default::default() };
                o.pos = file.threes(at("POSITION"))?;
                o.nor = file.threes(at("NORMAL"))?;
                let c = o.pos.len();
                o.uv = if at("TEXCOORD_0") < 0 { vec![[0., 0.]; c] } else { file.numbers(at("TEXCOORD_0"))?.0.chunks(2).map(|u| [u[0], u[1]]).collect() };
                let (j, w) = (file.numbers(at("JOINTS_0"))?.0, file.numbers(at("WEIGHTS_0"))?.0);
                if j.len() != c * 4 || w.len() != c * 4 || o.nor.len() != c || o.uv.len() != c { return Err(format!("{} has corners without numbers", name)); }
                for e in 0..c {
                    let mut at = [0usize; 4];
                    let mut pull = [0.; 4];
                    let all: f64 = w[e * 4..e * 4 + 4].iter().sum();
                    for k in 0..4 {
                        let b = j[e * 4 + k] as usize;
                        if b >= joints.len() { return Err(format!("{} hangs on a bone that is not there", name)); }
                        at[k] = joints[b];
                        pull[k] = if all > 1e-6 { w[e * 4 + k] / all } else if k == 0 { 1. } else { 0. };
                    }
                    o.joints.push(at);
                    o.weights.push(pull);
                }
                let keys = Json::list(&of(&p, "targets"));
                if keys.size() > 0 {
                    let k = Json::map(&keys.get(0));
                    o.key_pos = file.threes(whole(&of(&k, "POSITION"), -1))?;
                    o.key_nor = if whole(&of(&k, "NORMAL"), -1) >= 0 { file.threes(whole(&of(&k, "NORMAL"), -1))? } else { vec![[0.; 3]; c] };
                    if o.key_pos.len() != c || o.key_nor.len() != c { return Err(format!("the shape key of {} does not fit", name)); }
                } else {
                    o.key_pos = vec![[0.; 3]; c];
                    o.key_nor = vec![[0.; 3]; c];
                }
                o.tri = file.numbers(whole(&of(&p, "indices"), -1))?.0.iter().map(|x| *x as u32).collect();
                if o.tri.iter().any(|t| *t as usize >= c) { return Err(format!("{} has triangles without corners", name)); }
                prims.push(o);
            }
        }

        let mut clips = Vec::new();
        for a in maps("animations") {
            let s: Vec<Map<Str, Any>> = Json::list(&of(&a, "samplers")).iter().map(|x| Json::map(&x)).collect();
            let mut c = Clip { name: text(&of(&a, "name")), seconds: 0., turns: Vec::new(), places: Vec::new() };
            let mut keys = Vec::new();
            for h in Json::list(&of(&a, "channels")).iter() {
                let h = Json::map(&h);
                let to = Json::map(&of(&h, "target"));
                let way = text(&of(&to, "path"));
                let node = whole(&of(&to, "node"), -1);
                if node < 0 || way != "rotation" && way != "translation" { continue; }
                let s = &s[whole(&of(&h, "sampler"), 0) as usize];
                let (t, _) = file.numbers(whole(&of(s, "input"), -1))?;
                let (v, k) = file.numbers(whole(&of(s, "output"), -1))?;
                let how = text(&of(s, "interpolation"));
                if how == "CUBICSPLINE" || t.is_empty() || v.len() != t.len() * k { return Err(format!("clip {} is written in a way that cannot be read", c.name)); }
                c.seconds = f64::max(c.seconds, *t.last().unwrap());
                keys.push((place[node as usize], way == "rotation", how == "STEP", t, v, k));
            }
            let n = (c.seconds * Clip::RATE).round() as usize + 1;
            for (node, turn, step, t, v, k) in keys {
                let mut e = 0;
                let mut q = Vec::with_capacity(n);
                let mut p = Vec::with_capacity(n);
                for i in 0..n {
                    let x = i as f64 / Clip::RATE;
                    while e + 1 < t.len() && t[e + 1] <= x + 1e-4 { e += 1; }
                    let b = (e + 1).min(t.len() - 1);
                    let f = if b == e || step { 0. } else { ((x - t[e]) / (t[b] - t[e])).clamp(0., 1.) };
                    let (g, h) = (&v[e * k..e * k + k], &v[b * k..b * k + k]);
                    if turn { q.push(mix(&unit([g[0], g[1], g[2], g[3]]), &unit([h[0], h[1], h[2], h[3]]), f)); } else {
                        p.push(lerp(&[g[0], g[1], g[2]], &[h[0], h[1], h[2]], f));
                    }
                }
                if turn { c.turns.push((node, q)); } else { c.places.push((node, p)); }
            }
            clips.push(c);
        }
        Ok(Skinned { nodes, prims, materials, images, clips, names })
    }
    pub fn find(&self, n: &str) -> Option<usize> { self.names.get(n).copied() }
    pub fn clip(&self, n: &str) -> Option<usize> { self.clips.iter().position(|c| c.name == n) }
    /// Where all joints are in the body, from how each is turned in its parent.
    pub fn place(&self, q: &[T], p: &[V], wq: &mut [T], wp: &mut [V]) { self.place_from(0, q, p, wq, wp); }
    pub fn place_from(&self, first: usize, q: &[T], p: &[V], wq: &mut [T], wp: &mut [V]) {
        for i in first..self.nodes.len() {
            let u = self.nodes[i].parent;
            if u < 0 {
                wq[i] = q[i];
                wp[i] = p[i];
            } else {
                let u = u as usize;
                wq[i] = mul(&wq[u], &q[i]);
                wp[i] = add(&wp[u], &rot(&wq[u], &p[i]));
            }
        }
    }
}
