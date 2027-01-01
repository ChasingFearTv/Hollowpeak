//! Every surface in one form, LabPBR: `<name>.png` colour and opacity, `<name>_n.png` slope across and up, occlusion, height, and `<name>_s.png`
//! smoothness, reflectance or metal, porosity or light inside, glow. Painted layers, the material library and packs all end up here, so a new
//! pack needs pictures and no code.
//!
//! Each material lies in the graphics memory once at 256 pixels. Those close to the player also get a place among a few large ones, prepared
//! on a thread of its own and faded in. The pictures in art/ stay as they are; what is made of them is kept next to the other finished work.
use crate::engine::gfx::bcn;
use crate::prelude::*;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};

/// Side of the small copy of every material.
pub const BASE: usize = 256;
/// How many materials can be there in full size.
const SLOTS: usize = 64;
/// Where the numbers of the water plants start, see look[] in the shaders.
pub const PLANTS: usize = 256;
const BC7: i32 = 0x8E8C;
const BC5: i32 = 0x8DBD;
/// Raise this when the code below makes something else of the same pictures.
const EDITION: u64 = 3;

/// Metals with numbers of their own in the second channel of `_s`; 255 takes its colour from the picture.
pub const IRON: u8 = 230;
pub const GOLD: u8 = 231;
pub const COPPER: u8 = 234;
pub const METAL: u8 = 255;

/// What the pictures do not say about a surface: holes, reflectance, and porosity (0 to 64) or light inside (65 to 255).
#[derive(Clone, Copy, Default)]
pub struct Body {
    pub holes: bool,
    /// The fourth channel of the colour means something else and stays.
    pub mask: bool,
    pub f0: u8,
    pub inside: u8,
}

#[derive(Clone)]
pub enum Source {
    /// Painted by the game: colour with height or opacity, then slope across, slope down, roughness and glow at 256 pixels.
    Painted(Arr<i8>, Arr<i8>, Body),
    /// basecolor, height, orm, normal and perhaps emissive in one folder.
    Library(PathBuf, Body),
    /// Colour, `_n` and `_s`, as they are.
    Lab([PathBuf; 3], Body),
}

/// One picture at all its sizes, the largest first.
type Chain = Vec<Vec<u8>>;
struct Maps {
    colour: Chain,
    relief: Chain,
    spec: Chain,
}

fn side(px: &[u8]) -> usize {
    ((px.len() / 4) as f64).sqrt().round() as usize
}

fn read(p: &std::path::Path) -> Result<Vec<u8>, String> {
    let b = std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?;
    let q = pic::read(&b).map_err(|e| format!("{}: {e}", p.display()))?;
    if q.w != q.h || !q.w.is_power_of_two() || q.w < 64 {
        return Err(format!("{}: {} x {}, but a material is square with 256, 512 or 1024 pixels", p.display(), q.w, q.h));
    }
    Ok(q.px)
}

/// Twice the size, running on over the border.
fn twice(a: &[u8]) -> Vec<u8> {
    let n = side(a);
    let m = n * 2;
    let mut o = vec![0; m * m * 4];
    for y in 0..m {
        let (y0, fy) = ((y + m - 1) / 2 % n, if y & 1 == 0 { 3 } else { 1 });
        let y1 = (y0 + 1) % n;
        for x in 0..m {
            let (x0, fx) = ((x + m - 1) / 2 % n, if x & 1 == 0 { 3 } else { 1 });
            let x1 = (x0 + 1) % n;
            for c in 0..4 {
                let g = |x: usize, y: usize| a[(x + y * n) * 4 + c] as u32;
                o[(x + y * m) * 4 + c] = ((g(x0, y0) * (4 - fx) * (4 - fy) + g(x1, y0) * fx * (4 - fy) + g(x0, y1) * (4 - fx) * fy + g(x1, y1) * fx * fy + 8) >> 4) as u8;
            }
        }
    }
    o
}

fn linear() -> &'static [f32; 256] {
    static T: std::sync::OnceLock<[f32; 256]> = std::sync::OnceLock::new();
    T.get_or_init(|| std::array::from_fn(|i| (i as f32 / 255.).powf(2.2)))
}

/// Back from light to numbers, for 4096 steps of its square root.
fn encoded() -> &'static [u8] {
    static T: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    T.get_or_init(|| (0..=4096).map(|i| ((i as f32 / 4096.).powi(2).powf(1. / 2.2) * 255. + 0.5) as u8).collect())
}

/// Opacity above which a texel with holes around it is drawn, as in the shaders.
const CUT: u8 = 107;

/// Smaller and smaller copies. Light is averaged, not numbers; what cannot be seen adds no colour; and things with holes keep the share of
/// texels that is drawn, so that leaves do not thin out with distance.
fn colours(px: Vec<u8>, holes: bool) -> Chain {
    let (lin, enc) = (linear(), encoded());
    let share = |p: &[u8], k: f32| p.iter().skip(3).step_by(4).filter(|&&a| a as f32 * k > CUT as f32).count() as f32 / (p.len() / 4) as f32;
    let want = if holes { share(&px, 1.) } else { 1. };
    let mut all = vec![px];
    while side(all.last().unwrap()) > 1 {
        let p = all.last().unwrap();
        let n = side(p);
        let s = n / 2;
        let mut q = vec![0; s * s * 4];
        for y in 0..s {
            for x in 0..s {
                let (mut c, mut w, mut a) = ([0f32; 3], 0f32, 0u32);
                for k in 0..4 {
                    let i = (x * 2 + (k & 1) + (y * 2 + (k >> 1)) * n) * 4;
                    let v = p[i + 3] as f32 + 0.5;
                    (0..3).for_each(|j| c[j] += lin[p[i + j] as usize] * v);
                    w += v;
                    a += p[i + 3] as u32;
                }
                let o = (x + y * s) * 4;
                (0..3).for_each(|j| q[o + j] = enc[((c[j] / w).sqrt() * 4096.) as usize]);
                q[o + 3] = ((a + 2) / 4) as u8;
            }
        }
        all.push(q);
    }
    if holes {
        for q in &mut all[1..] {
            let (mut lo, mut hi) = (0.5f32, 6f32);
            for _ in 0..12 {
                let k = (lo + hi) / 2.;
                if share(q, k) < want { lo = k } else { hi = k }
            }
            q.iter_mut().skip(3).step_by(4).for_each(|a| *a = (*a as f32 * hi).min(255.) as u8);
        }
    }
    all
}

/// Slopes are averaged as directions and made whole again; where they disagree, the smaller copy is rougher instead. Metals never turn into other
/// metals, and porous texels never into glowing flesh: each copy takes the kind that most of its texels have.
fn surfaces(n: Vec<u8>, s: Vec<u8>) -> (Chain, Chain) {
    let mut w = side(&n);
    debug_assert_eq!(w, side(&s));
    let mut dir: Vec<[f32; 3]> = n
        .chunks_exact(4)
        .map(|p| {
            let (x, y) = (p[0] as f32 / 127.5 - 1., p[1] as f32 / 127.5 - 1.);
            [x, y, (1. - x * x - y * y).max(0.).sqrt()]
        })
        .collect();
    // roughness squared, before any slope was lost
    let mut rough: Vec<f32> = s.chunks_exact(4).map(|p| (1. - p[0] as f32 / 255.).powi(2)).collect();
    let (mut relief, mut spec) = (vec![n], vec![s]);
    while w > 1 {
        let h = w / 2;
        let (p, q) = (relief.last().unwrap(), spec.last().unwrap());
        let (mut a, mut b) = (vec![0; h * h * 4], vec![0; h * h * 4]);
        let (mut d2, mut r2) = (vec![[0f32; 3]; h * h], vec![0f32; h * h]);
        for y in 0..h {
            for x in 0..h {
                let from: [usize; 4] = std::array::from_fn(|k| x * 2 + (k & 1) + (y * 2 + (k >> 1)) * w);
                let o = x + y * h;
                let v: [f32; 3] = std::array::from_fn(|c| from.iter().map(|&i| dir[i][c]).sum::<f32>() / 4.);
                let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-4);
                d2[o] = v;
                r2[o] = from.iter().map(|&i| rough[i]).sum::<f32>() / 4.;
                let mean = |t: &[u8], c: usize| ((from.iter().map(|&i| t[i * 4 + c] as u32).sum::<u32>() + 2) / 4) as u8;
                a[o * 4] = ((v[0] / l * 0.5 + 0.5) * 255. + 0.5) as u8;
                a[o * 4 + 1] = ((v[1] / l * 0.5 + 0.5) * 255. + 0.5) as u8;
                a[o * 4 + 2] = mean(p, 2);
                a[o * 4 + 3] = mean(p, 3);
                // the spread of the slopes, which the light now has to get from roughness
                let spread = ((1. - l) / l).clamp(0., 0.5);
                b[o * 4] = ((1. - (r2[o] + spread).min(1.).sqrt()) * 255. + 0.5) as u8;
                b[o * 4 + 1] = kind(from.map(|i| q[i * 4 + 1]), 230);
                b[o * 4 + 2] = kind(from.map(|i| q[i * 4 + 2]), 65);
                b[o * 4 + 3] = mean(q, 3);
            }
        }
        // glass-smooth things stay so close by: only what was flattened counts
        relief.push(a);
        spec.push(b);
        (dir, rough, w) = (d2, r2, h);
    }
    (relief, spec)
}

/// Four values of which those from `edge` on mean something else than those below: the side with more of them wins. Metals are numbers, not amounts.
fn kind(v: [u8; 4], edge: u8) -> u8 {
    let high = v.iter().filter(|&&q| q >= edge).count();
    let mine: Vec<u8> = v.into_iter().filter(|&q| (q >= edge) == (high >= 2)).collect();
    if high >= 2 && edge == 230 {
        return *mine.iter().max_by_key(|&&q| (mine.iter().filter(|&&r| r == q).count(), q)).unwrap();
    }
    (mine.iter().map(|&q| q as u32).sum::<u32>() / mine.len() as u32) as u8
}

/// Brings `_s` of any pack to what the shaders expect: glow 255 means none, like 0, and reserved numbers count as the nearest thing they can be.
fn tidy(s: &mut [u8]) {
    for p in s.chunks_exact_mut(4) {
        if p[3] == 255 {
            p[3] = 0;
        }
        if (238..255).contains(&p[1]) {
            p[1] = METAL;
        }
    }
}

impl Source {
    fn files(&self) -> Vec<PathBuf> {
        match self {
            Source::Painted(..) => vec![],
            Source::Library(d, _) => ["basecolor", "height", "orm", "normal", "emissive"].iter().map(|n| d.join(format!("{n}.png"))).filter(|p| p.is_file()).collect(),
            Source::Lab(f, _) => f.to_vec(),
        }
    }
    /// Colour with opacity, slope with occlusion and height, and `_s`, in the size they come in.
    fn open(&self) -> Result<([Vec<u8>; 3], bool), String> {
        match self {
            Source::Painted(px, map, b) => {
                let mut c = px.as_u8().to_vec();
                let m = map.as_u8();
                // height at the size of the slopes
                let n = side(&c);
                let mut h: Vec<u8> = c.clone();
                let mut w = n;
                while w > BASE {
                    w /= 2;
                    h = (0..w * w)
                        .flat_map(|i| {
                            let (x, y) = (i % w * 2, i / w * 2);
                            let v = (0..4).map(|k| h[(x + (k & 1) + (y + (k >> 1)) * w * 2) * 4 + 3] as u32).sum::<u32>();
                            [0, 0, 0, (v / 4) as u8]
                        })
                        .collect();
                }
                let slopes: Vec<u8> = m.chunks_exact(4).zip(h.chunks_exact(4)).flat_map(|(p, h)| [p[0], 255 - p[1], 255, if b.holes || b.mask { 255 } else { h[3] }]).collect();
                let spec: Vec<u8> = m.chunks_exact(4).flat_map(|p| [255 - p[2], b.f0, b.inside, p[3].min(254)]).collect();
                if !b.holes && !b.mask {
                    c.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255);
                }
                Ok(([c, slopes, spec], b.holes))
            }
            Source::Library(d, b) => {
                let f = |n: &str| read(&d.join(format!("{n}.png")));
                let mut m = vec![f("basecolor")?, f("height")?, f("orm")?, f("normal")?];
                if d.join("emissive.png").is_file() {
                    m.push(f("emissive")?);
                }
                // some maps are finer than others
                let w = m.iter().map(|q| side(q)).max().unwrap();
                m.iter_mut().for_each(|q| while side(q) < w { *q = twice(q) });
                let e = if m.len() > 4 { m.pop() } else { None };
                let (mut n, o, h, mut c) = (m.pop().unwrap(), m.pop().unwrap(), m.pop().unwrap(), m.pop().unwrap());
                // what is black lies open: its height is too uneven to tell
                let open: Vec<u8> = if b.holes {
                    let w = side(&c);
                    let dark = |x: usize, y: usize| { let i = (x % w + y % w * w) * 4; c[i].max(c[i + 1]).max(c[i + 2]) as i32 };
                    (0..w * w).map(|i| { let (x, y) = (i % w + w, i / w + w); let v: i32 = (0..25).map(|k| dark(x + k % 5 - 2, y + k / 5 - 2)).sum::<i32>() / 25; ((v - 30) * 9 + 107).clamp(0, 255) as u8 }).collect()
                } else { vec![] };
                let mut s = vec![0; c.len()];
                for i in (0..c.len()).step_by(4) {
                    c[i + 3] = if b.holes { open[i / 4] } else { 255 };
                    (n[i + 2], n[i + 3]) = (o[i], if b.holes { 255 } else { h[i] });
                    // only bare copper is metal; what has turned green is not
                    let metal = o[i + 2] > 127 && (b.f0 != COPPER || c[i] as u32 * 20 > c[i + 1] as u32 * 23);
                    s[i] = 255 - o[i + 1];
                    s[i + 1] = if !metal { 10 } else if b.f0 >= 230 { b.f0 } else { IRON };
                    s[i + 2] = if metal { 0 } else { b.inside };
                    s[i + 3] = e.as_ref().map_or(0, |e| e[i].max(e[i + 1]).max(e[i + 2]).min(254));
                }
                Ok(([c, n, s], b.holes))
            }
            Source::Lab(f, b) => {
                let (c, n, mut s) = (read(&f[0])?, read(&f[1])?, read(&f[2])?);
                tidy(&mut s);
                Ok(([c, n, s], b.holes))
            }
        }
    }
    /// All sizes, from `large` (colour) and `half` (the rest) down.
    fn maps(&self, large: usize, half: usize) -> Result<Maps, String> {
        let ([mut c, mut n, mut s], holes) = self.open()?;
        while side(&c) < large {
            c = twice(&c);
        }
        while side(&n) < half.max(side(&s)) {
            n = twice(&n);
        }
        while side(&s) < side(&n) {
            // numbers of metals must not be mixed
            let w = side(&s);
            s = (0..w * w * 4).flat_map(|i| { let p = (i % (w * 2) / 2 + i / (w * 2) / 2 * w) * 4; [s[p], s[p + 1], s[p + 2], s[p + 3]] }).collect();
        }
        let mut colour = colours(c, holes);
        let (mut relief, mut spec) = surfaces(n, s);
        colour.retain(|p| side(p) <= large);
        relief.retain(|p| side(p) <= half);
        spec.retain(|p| side(p) <= half);
        Ok(Maps { colour, relief, spec })
    }
}

/// One material ready for the graphics card: colour, slope, occlusion with height, `_s`; each at all sizes.
type Ready = [Chain; 4];

fn pack(m: &Maps) -> Ready {
    let all = |c: &Chain, f: &dyn Fn(&[u8], usize) -> Vec<u8>| c.iter().map(|p| f(p, side(p))).collect();
    [
        all(&m.colour, &|p, w| bcn::colour(p, w, w)),
        all(&m.relief, &|p, w| bcn::pair(p, w, w, 0, 1)),
        all(&m.relief, &|p, w| bcn::pair(p, w, w, 2, 3)),
        m.spec.clone(),
    ]
}

/// Bytes of one level of map `k`.
fn bytes(k: usize, w: usize) -> usize {
    if k == 3 { w * w * 4 } else { w.div_ceil(4).pow(2) * 16 }
}

fn upload(t: &[i32], layer: usize, r: &Ready) {
    for (&t, c) in t.iter().zip(r) {
        let w = c.len();
        for (l, p) in c.iter().enumerate() {
            let n = 1i32 << (w - 1 - l);
            unsafe {
                crate::native::vk_texture_put(t, l as _, 0, 0, layer as _, n as _, n as _, 1, glc::GL_RGBA as _, glc::GL_UNSIGNED_BYTE as _, 4, p.as_ptr() as _)
            };
        }
    }
}

fn arrays(large: usize, half: usize, layers: usize) -> [i32; 4] {
    [(BC7, large), (BC5, half), (BC5, half), (glc::GL_RGBA8, half)].map(|(f, n)| {
        let t = Gpu::tex3(glc::GL_TEXTURE_2D_ARRAY, f, n as i32, n as i32, layers as i32, n.ilog2() as i32 + 1, glc::GL_LINEAR, glc::GL_REPEAT);
        Gl::gl_texture_parameterf(t, glc::GL_TEXTURE_MAX_ANISOTROPY, 8.);
        t
    })
}

/// A place among the large ones.
#[derive(Clone, Copy, Default)]
struct Slot {
    /// Number of the material plus one.
    of: usize,
    fade: u8,
}

pub struct Labs {
    /// Goes up with every new set, so that late answers of the thread are not mistaken for current ones.
    turn: usize,
    list: Arc<Vec<Source>>,
    large: usize,
    half: usize,
    base: [i32; 4],
    hi: Option<[i32; 4]>,
    slots: Vec<Slot>,
    asked: HashMap<usize, bool>,
    /// What is close by, the nearest first.
    close: Vec<usize>,
    ask: mpsc::Sender<(usize, usize, Arc<Vec<Source>>, usize, usize)>,
    answer: mpsc::Receiver<(usize, usize, Result<Ready, String>)>,
    /// What the shaders get: for each number of a material its large copy plus one, how far that is faded in, and the layer of the small one.
    table: Vec<i32>,
    first_plant: usize,
    beat: u32,
    /// Layers by block, from the numbers of Blocks.what.
    faces: Vec<Vec<u16>>,
    pub loaded: usize,
}

static LABS: Mutex<Option<Labs>> = Mutex::new(None);

fn hash(h: u64, b: &[u8]) -> u64 {
    let mut c = b.chunks_exact(8);
    let h = c.by_ref().fold(h, |h, q| (h ^ u64::from_le_bytes(q.try_into().unwrap())).wrapping_mul(0x9E3779B97F4A7C15).rotate_left(23));
    c.remainder().iter().fold(h, |h, &q| (h ^ q as u64).wrapping_mul(0x100000001b3))
}

/// Length and last bytes of a picture. A PNG ends with the checksum of its pixels, so this tells one from another without reading it, and
/// unlike its time it is still the same after unpacking.
fn tail(f: &std::path::Path) -> Vec<u8> {
    use std::io::{Read, Seek, SeekFrom};
    let mut o = vec![];
    if let Ok(mut f) = std::fs::File::open(f) {
        let n = f.metadata().map_or(0, |m| m.len());
        o.extend(n.to_le_bytes());
        let _ = f.seek(SeekFrom::Start(n.saturating_sub(4096))).and_then(|_| f.read_to_end(&mut o));
    }
    o
}

/// Does `f` for 0 to n - 1 on all processors.
fn each<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let (next, out) = (AtomicUsize::new(0), Mutex::new((0..n).map(|_| None).collect::<Vec<Option<T>>>()));
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()).min(n.max(1)) {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= n {
                        break;
                    }
                    let v = f(i);
                    out.lock().unwrap()[i] = Some(v);
                }
            });
        }
    });
    out.into_inner().unwrap().into_iter().map(|v| v.unwrap()).collect()
}

/// The small copies of all materials and their mean colours, from the last time if nothing changed.
fn small(list: &[Source]) -> Vec<(Vec<u8>, [u8; 3])> {
    let keys = each(list.len(), |i| {
        let mut h = hash(EDITION, &(i as u64).to_le_bytes());
        if let Source::Painted(a, b, _) = &list[i] {
            h = hash(hash(h, a.as_u8()), b.as_u8());
        }
        let (Source::Painted(_, _, b) | Source::Library(_, b) | Source::Lab(_, b)) = &list[i];
        h = hash(h, &[b.holes as u8 | (b.mask as u8) << 1, b.f0, b.inside]);
        for f in list[i].files() {
            h = hash(h, &tail(&f));
        }
        h
    });
    let one: usize = (0..4).map(|k| (0..=BASE.ilog2()).map(|l| bytes(k, BASE >> l)).sum::<usize>()).sum();
    let row = one + 11;
    let file = if Store::dir().is_null() { None } else { Some(Store::dir().resolve(&s!("labpbr.bin")).real().to_path_buf()) };
    let old: HashMap<u64, Vec<u8>> = file
        .as_ref()
        .and_then(|f| std::fs::read(f).ok())
        .filter(|b| b.len() % row == 0)
        .map(|b| b.chunks_exact(row).map(|r| (u64::from_le_bytes(r[..8].try_into().unwrap()), r[8..].to_vec())).collect())
        .unwrap_or_default();
    let fresh = AtomicUsize::new(0);
    let made = each(list.len(), |i| {
        if let Some(r) = old.get(&keys[i]) {
            return r.clone();
        }
        fresh.fetch_add(1, Ordering::Relaxed);
        let m = list[i].maps(BASE, BASE).unwrap_or_else(|e| {
            Log::info(&cat!("material without its pictures: ", &*e));
            // plain grey, and plain to see
            let flat = |v: [u8; 4]| v.repeat(BASE * BASE);
            let (relief, spec) = surfaces(flat([128, 128, 255, 255]), flat([40, 10, 0, 0]));
            Maps { colour: colours(flat([150, 146, 140, 255]), false), relief, spec }
        });
        let mean = m.colour.last().unwrap();
        // as the map and the small things on the ground know it: with its crevices
        let ao = m.relief.last().unwrap()[2] as u32;
        let mut r: Vec<u8> = (0..3).map(|c| (mean[c] as u32 * (140 + ao * 115 / 255) / 255) as u8).collect();
        pack(&m).iter().flatten().for_each(|p| r.extend(p));
        r
    });
    if fresh.load(Ordering::Relaxed) > 0 {
        if let Some(f) = file {
            let mut all = Vec::with_capacity(row * made.len());
            keys.iter().zip(&made).for_each(|(k, r)| {
                all.extend(k.to_le_bytes());
                all.extend(r);
            });
            let t = f.with_extension(format!("{}.tmp", std::process::id()));
            if let Err(e) = std::fs::write(&t, all).and_then(|_| std::fs::rename(&t, &f)) {
                let _ = std::fs::remove_file(&t);
                Log::info(&cat!("could not keep the small materials (", &*e.to_string(), ")"));
            }
        }
    }
    Log::info(&cat!("materials: ", list.len() as i32, ", newly prepared ", fresh.load(Ordering::Relaxed) as i32));
    made.into_iter().map(|r| (r[3..].to_vec(), [r[0], r[1], r[2]])).collect()
}

fn cut_up(r: &[u8]) -> Ready {
    let mut at = 0;
    std::array::from_fn(|k| {
        (0..=BASE.ilog2())
            .map(|l| {
                let n = bytes(k, BASE >> l);
                at += n;
                r[at - n..at].to_vec()
            })
            .collect()
    })
}

impl Labs {
    /// Hands all materials to the renderer and returns their mean colours. Those from `plants` on are only used in water.
    pub fn install(r: &Ref<Renderer>, list: Vec<Source>, beds: usize, plants: usize, want: usize) -> Vec<[u8; 3]> {
        let all = small(&list);
        let base = arrays(BASE, BASE, list.len());
        for (i, (px, _)) in all.iter().enumerate() {
            upload(&base, i, &cut_up(px));
        }
        let mut keep = LABS.lock().unwrap();
        let turn = keep.as_ref().map_or(0, |l| l.turn) + 1;
        if let Some(l) = keep.as_mut() {
            l.base.into_iter().chain(l.hi.take().into_iter().flatten()).for_each(Gl::gl_delete_textures);
        }
        let (large, half) = (want.max(BASE), (want / 2).max(BASE));
        let hi = (large > BASE).then(|| arrays(large, half, SLOTS));
        let mut table = vec![0; 512];
        for (i, _) in all.iter().enumerate() {
            let m = if i < plants { i } else { PLANTS + i - plants };
            table[m] = (i as i32) << 16;
        }
        let (ask, work) = mpsc::channel::<(usize, usize, Arc<Vec<Source>>, usize, usize)>();
        let (done, answer) = mpsc::channel();
        // three at a time; they end by themselves when the other end of the channel is gone
        let work = Arc::new(Mutex::new(work));
        for _ in 0..3 {
            let (work, done) = (work.clone(), done.clone());
            std::thread::Builder::new()
                .name("materials".into())
                .spawn(move || {
                    loop {
                        let next = work.lock().unwrap().recv();
                        let Ok((turn, m, list, large, half)) = next else { break };
                        if done.send((turn, m, list[m].maps(large, half).map(|m| pack(&m)))).is_err() {
                            break;
                        }
                    }
                })
                .expect("a thread for materials");
        }
        r.set_materials(base, hi.unwrap_or(base));
        r.material_slots(&table);
        let mut means = vec![0; 512];
        for (i, (_, c)) in all.iter().enumerate() {
            means[if i < plants { i } else { PLANTS + i - plants }] = (c[0] as i32) << 16 | (c[1] as i32) << 8 | c[2] as i32;
        }
        // the last one says where the beds of the waters start
        means[511] = beds as i32;
        r.material_means(&means);
        *keep = Some(Labs { turn, list: Arc::new(list), large, half, base, hi, slots: vec![Slot::default(); SLOTS], asked: HashMap::new(), close: vec![], ask, answer, table, first_plant: plants, beat: 0, faces: vec![], loaded: 0 });
        all.into_iter().map(|(_, m)| m).collect()
    }

    /// The pictures the water itself is drawn with: colour with opacity, and slope.
    pub fn effects(r: &Ref<Renderer>) {
        let list = waterbeds::effects();
        let all = each(list.len(), |i| list[i].maps(512, 512).map(|m| pack(&m)));
        let t = [BC7, BC5].map(|f| {
            let t = Gpu::tex3(glc::GL_TEXTURE_2D_ARRAY, f, 512, 512, list.len() as i32, 10, glc::GL_LINEAR, glc::GL_REPEAT);
            Gl::gl_texture_parameterf(t, glc::GL_TEXTURE_MAX_ANISOTROPY, 8.);
            t
        });
        for (i, m) in all.iter().enumerate() {
            match m {
                Ok(m) => upload(&t, i, m),
                Err(e) => Log::info(&cat!("waters: ", &**e)),
            }
        }
        r.water_pictures.set(t);
    }

    /// Which layers a block can show, by the number of Blocks.what.
    fn layers_of(id: i32) -> Vec<u16> {
        let b = Blocks::st();
        let mut l: Vec<i32> = vec![];
        if !b.FACE[id].is_null() {
            l.extend(&b.FACE[id].slice()[..3]);
        }
        let kind = b.KIND[id] as i32;
        if kind == Blocks::K_TRUNK as i32 {
            l.extend([Blocks::X_BARK_OAK + (id - Blocks::T_OAK).clamp(0, 5), Blocks::X_LOGTOP]);
        } else if kind == Blocks::K_LEAF as i32 {
            l.extend([Blocks::X_LEAF, Blocks::X_NEEDLE, Blocks::X_BLOSSOM, Blocks::X_LEAFB, Blocks::X_NEEDLEB, Blocks::X_BLOSSOMB]);
        } else if kind == Blocks::K_PLANT as i32 {
            l.extend(Blocks::X_TALLGRASS..=Blocks::X_LILY);
            l.extend([Blocks::X_MOONBLOOM, Blocks::X_HEATHER]);
        } else if kind == Blocks::K_FIX as i32 {
            l.extend(Blocks::X_BENCH_TOP..=Blocks::X_METAL);
            l.extend([Blocks::X_P_OAK, Blocks::X_DOOR_LO, Blocks::X_DOOR_HI, Blocks::X_LADDER, Blocks::X_WOOL]);
        }
        l.sort();
        l.dedup();
        l.into_iter().filter(|&l| l > 0).map(|l| l as u16).collect()
    }

    /// Once a picture: takes what the thread has finished, and now and then looks which materials are close to the eye.
    pub fn tick(r: &Ref<Renderer>, w: &Ref<World>, x: f64, y: f64, z: f64) {
        let mut keep = LABS.lock().unwrap();
        let Some(l) = keep.as_mut() else { return };
        let Some(hi) = l.hi else { return };
        let mut changed = false;
        for s in l.slots.iter_mut().filter(|s| s.of > 0 && s.fade < 255) {
            s.fade = s.fade.saturating_add(16);
            changed = true;
        }
        l.beat += 1;
        if l.beat % 12 == 1 {
            if l.faces.is_empty() {
                l.faces = (0..Blocks::IDS).map(Labs::layers_of).collect();
            }
            l.close = l.near(w, x, y, z);
            l.close.truncate(SLOTS);
        }
        // at most one in two pictures, so that a new place does not make the picture wait
        if l.beat % 2 == 0 {
            if let Ok((turn, m, a)) = l.answer.try_recv() {
                if turn == l.turn {
                    l.asked.remove(&m);
                    match a {
                        Ok(a) => {
                            let free = l.slots.iter().position(|s| s.of == 0).or_else(|| l.slots.iter().position(|s| !l.close.contains(&(s.of - 1))));
                            if let Some(k) = free.filter(|_| l.close.contains(&m)) {
                                upload(&hi, k, &a);
                                l.slots[k] = Slot { of: m + 1, fade: 1 };
                                l.loaded += 1;
                                changed = true;
                            }
                        }
                        Err(e) => {
                            Log::info(&cat!("material: ", &*e));
                            l.asked.insert(m, false);
                        }
                    }
                }
            }
            while l.asked.values().filter(|&&v| v).count() < 6 {
                let Some(&m) = l.close.iter().find(|m| !l.asked.contains_key(m) && !l.slots.iter().any(|s| s.of == **m + 1)) else { break };
                l.asked.insert(m, true);
                let _ = l.ask.send((l.turn, m, l.list.clone(), l.large, l.half));
            }
        }
        if changed {
            for v in &mut l.table {
                *v &= 0xffff0000u32 as i32;
            }
            for (k, s) in l.slots.iter().enumerate().filter(|(_, s)| s.of > 0) {
                let i = s.of - 1;
                let m = if i < l.first_plant { i } else { PLANTS + i - l.first_plant };
                l.table[m] |= k as i32 + 1 | (s.fade as i32) << 8;
            }
            r.material_slots(&l.table);
        }
    }

    /// Materials within ten metres, the nearest first.
    fn near(&self, w: &Ref<World>, x: f64, y: f64, z: f64) -> Vec<usize> {
        let (bx, by, bz) = (x.floor() as i32, y.floor() as i32, z.floor() as i32);
        let mut ids: HashMap<i32, i32> = HashMap::new();
        for dy in -7..=6 {
            for dz in -10..=10 {
                for dx in -10..=10 {
                    let v = w.get(bx + dx, by + dy, bz + dz);
                    if v != 0 {
                        let d = dx * dx + dy * dy + dz * dz;
                        let e = ids.entry(if v & 255 == Blocks::WATER as i32 { -(v >> 8 & 127) } else if (70..=72).contains(&(v & 255)) { 48 - (v & 255) } else { Blocks::what(v) }).or_insert(d);
                        *e = d.min(*e);
                    }
                }
            }
        }
        let mut l: HashMap<usize, i32> = HashMap::new();
        for (id, d) in ids {
            let mut add = |m: usize| {
                let e = l.entry(m).or_insert(d);
                *e = d.min(*e);
            };
            if id > 0 {
                self.faces.get(id as usize).into_iter().flatten().for_each(|&m| add(m as usize));
            } else if id < 0 {
                add(self.first_plant + (-id) as usize - 1);
            }
        }
        let mut o: Vec<(i32, usize)> = l.into_iter().filter(|&(m, _)| m < self.list.len()).map(|(m, d)| (d, m)).collect();
        o.sort();
        o.into_iter().map(|(_, m)| m).collect()
    }

    /// For tests: materials in full size, and whether the thread has nothing left to do.
    pub fn state() -> (usize, bool) {
        LABS.lock().unwrap().as_ref().map_or((0, true), |l| (l.slots.iter().filter(|s| s.of > 0).count(), !l.close.is_empty() && l.close.iter().all(|m| l.asked.get(m) == Some(&false) || l.slots.iter().any(|s| s.of == m + 1 && s.fade == 255))))
    }
}

/// Names of the painted layers, for packs.
const NAMES: [(&str, i32); 85] = [
    ("dirt", 1),
    ("stone", 2),
    ("sand", 3),
    ("snow", 4),
    ("redrock", 5),
    ("clay", 6),
    ("slate", 7),
    ("moss", 8),
    ("ice", 9),
    ("skystone", 10),
    ("turf_top", 11),
    ("turf_side", 12),
    ("snow_side", 13),
    ("bedrock", 14),
    ("crystal", 15),
    ("ore", 16),
    ("leafcube", 17),
    ("bark_oak", 18),
    ("bark_birch", 19),
    ("bark_pine", 20),
    ("bark_palm", 21),
    ("bark_cherry", 22),
    ("bark_ancient", 23),
    ("logtop", 24),
    ("cactus", 25),
    ("p_oak", 26),
    ("p_birch", 27),
    ("p_pine", 28),
    ("p_palm", 29),
    ("p_cherry", 30),
    ("br_stone", 31),
    ("br_clay", 32),
    ("br_sand", 33),
    ("br_mossy", 34),
    ("br_slate", 35),
    ("marble", 36),
    ("rune", 37),
    ("plaster", 38),
    ("timber", 39),
    ("roof", 40),
    ("thatch", 41),
    ("wool", 42),
    ("bench_top", 43),
    ("bench_side", 44),
    ("furn_front", 45),
    ("furn_side", 46),
    ("chest_side", 47),
    ("chest_top", 48),
    ("bed_top", 49),
    ("bed_side", 50),
    ("lamp", 51),
    ("shelf", 52),
    ("metal", 53),
    ("cobble", 54),
    ("moss_side", 55),
    ("comb", 56),
    ("coins", 57),
    ("glass", 60),
    ("leaf", 61),
    ("needle", 62),
    ("blossom", 63),
    ("tallgrass", 64),
    ("fl_red", 65),
    ("fl_yellow", 66),
    ("fl_blue", 67),
    ("fl_white", 68),
    ("reed", 69),
    ("fern", 70),
    ("deadbush", 71),
    ("frond", 72),
    ("sapling", 73),
    ("lily", 74),
    ("door_lo", 75),
    ("door_hi", 76),
    ("ladder", 77),
    ("moonbloom", 78),
    ("heather", 79),
    ("leafb", 80),
    ("needleb", 81),
    ("blossomb", 82),
    ("path", 83),
    ("tilth", 84),
    ("cap", 85),
    ("stem", 86),
    ("deepore", 87),
];

/// Pictures of packs by the name of the material, from art/packs/<any folder>/<name>.png with _n.png and _s.png next to it.
fn packs() -> HashMap<String, [PathBuf; 3]> {
    let mut o = HashMap::new();
    let d = Pictures::st().dir.peek().resolve(&s!("packs"));
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(d.real()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    dirs.sort();
    for d in dirs {
        for f in std::fs::read_dir(&d).into_iter().flatten().flatten().map(|e| e.path()) {
            let Some(n) = f.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".png")) else { continue };
            let more = ["_n", "_s"].map(|q| d.join(format!("{n}{q}.png")));
            if more.iter().all(|q| q.is_file()) {
                o.insert(n.to_lowercase(), [f.clone(), more[0].clone(), more[1].clone()]);
            }
        }
    }
    o
}

/// What the painted layers are made of. The pictures say how rough they are; this says the rest.
fn painted_body(l: i32, holes: bool) -> Body {
    use Blocks as B;
    let (f0, inside) = match l {
        B::X_METAL | B::X_COINS => (METAL, 0),
        B::X_ICE => (5, 170),
        B::X_SNOW | B::X_SNOW_SIDE => (5, 120),
        B::X_CRYSTAL => (13, 190),
        B::X_COMB => (9, 150),
        B::X_CAP | B::X_STEM | B::X_CACTUS => (9, 130),
        B::X_LAMP | B::X_GLASS => (11, 0),
        B::X_MARBLE => (11, 75),
        B::X_DIRT | B::X_TILTH | B::X_TURF_TOP | B::X_TURF_SIDE | B::X_PATH => (8, 52),
        B::X_SAND => (9, 48),
        B::X_MOSS | B::X_MOSS_SIDE | B::X_THATCH | B::X_WOOL | B::X_BED_TOP => (8, 58),
        B::X_CLAY | B::X_BR_CLAY | B::X_PLASTER | B::X_BR_SAND => (10, 42),
        B::X_BARK_OAK..=B::X_P_CHERRY | B::X_TIMBER | B::X_BENCH_TOP | B::X_BENCH_SIDE | B::X_CHEST_SIDE | B::X_CHEST_TOP | B::X_BED_SIDE | B::X_SHELF => (10, 36),
        B::X_DOOR_LO | B::X_DOOR_HI | B::X_LADDER => (10, 36),
        B::X_LEAF..=B::X_LILY | B::X_MOONBLOOM..=B::X_BLOSSOMB | B::X_LEAFCUBE => (9, 160),
        _ => (10, 20),
    };
    Body { holes, mask: l == B::X_TURF_SIDE, f0, inside }
}

/// The library names its parts by letter, see Library.
fn library_body(name: &str, kind: u8) -> Body {
    let inside = match name {
        "frostveil_ice" | "fractured_ice" | "blue_ice_crystals" => 180,
        "compressed_snow" => 120,
        "crystal_crust" | "polished_glassroot" | "aether_glass" => 165,
        "shelf_fungus" => 130,
        "pearl_marble" | "rose_marble" | "emerald_marble" | "jade_ceramic" => 80,
        "obsidian" | "midnight_marble" | "polished_granite" | "stained_glass" => 0,
        "forest_moss" | "turquoise_moss" => 58,
        _ => match kind {
            b'E' => 50,
            b'T' => 58,
            b'W' => 36,
            b'S' => 28,
            b'R' => 24,
            b'C' => 12,
            b'H' => 14,
            _ => 0,
        },
    };
    let f0 = match name {
        "gold_inlaid_stone" | "gilded_trim" => GOLD,
        "oxidized_copper" | "bronze_grate" => COPPER,
        "riveted_steel" | "diamond_tread" | "ventilation_slats" | "service_panel" | "bridge_deck" => IRON,
        // painted metal, whose colour belongs to the paint
        "hazard_plating" | "signal_lights" | "stained_glass" => METAL,
        _ => 10,
    };
    Body { holes: name == "bronze_grate", mask: false, f0, inside }
}

/// All materials the blocks use: the painted layers with their slopes, then the library, then the beds of the waters and their plants.
pub fn blocks(px: &Arr<Arr<i8>>, maps: &Arr<Arr<i8>>, library: i32, waters: bool) -> Vec<Source> {
    let packs = packs();
    let mut o: Vec<Source> = vec![];
    for l in 0..px.len() {
        let from = if l < Blocks::LAYERS { l } else { Art::st().from[l] };
        let b = painted_body(from, Art::holes(l));
        let named = NAMES.iter().find(|n| n.1 == l && !b.mask).and_then(|n| packs.get(n.0));
        o.push(match named {
            Some(f) => Source::Lab(f.clone(), b),
            None => Source::Painted(px[l].clone(), maps[l].clone(), b),
        });
    }
    for m in 0..library {
        let row = &Library::st().ROW[m];
        let name = row[0].as_str();
        let b = library_body(name, row[2].as_str().as_bytes()[0]);
        o.push(match packs.get(name) {
            Some(f) => Source::Lab(f.clone(), b),
            None => Source::Library(Library::file(m, &s!("basecolor")).real().parent().unwrap().to_path_buf(), b),
        });
    }
    if waters {
        o.extend(waterbeds::beds());
        o.extend(waterbeds::plants());
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metals_and_bodies_keep_their_kind() {
        assert_eq!(kind([230, 10, 231, 231], 230), 231);
        assert_eq!(kind([10, 10, 10, 231], 230), 10);
        assert_eq!(kind([10, 10, 234, 234], 230), 234);
        assert_eq!(kind([40, 40, 40, 200], 65), 40);
        assert_eq!(kind([64, 100, 120, 20], 65), 110);
    }
    #[test]
    fn smaller_copies_are_sound() {
        // slopes that cancel out become flat and rough
        let n: Vec<u8> = (0..64 * 64).flat_map(|i| [if i & 1 == 0 { 40 } else { 215 }, 128, 200, 90]).collect();
        let s = [230u8, 231, 0, 0].repeat(64 * 64);
        let (r, q) = surfaces(n, s);
        assert_eq!((r.len(), q.len()), (7, 7));
        assert!((r[1][0] as i32 - 128).abs() < 2 && r[1][2] == 200 && r[1][3] == 90);
        assert!(q[1][0] < 170 && q[6][1] == 231, "{:?}", &q[1][..4]);
        // half the texels are holes at every size, and holes bleed no colour
        let c: Vec<u8> = (0..64 * 64).flat_map(|i| if (i / 8 + i / 64 / 8) % 2 == 0 { [20, 200, 30, 255] } else { [255, 0, 255, 0] }).collect();
        let m = colours(c, true);
        for p in &m[1..4] {
            let on = p.iter().skip(3).step_by(4).filter(|&&a| a > CUT).count() as f32 / (p.len() / 4) as f32;
            assert!((on - 0.5).abs() < 0.13, "{on}");
            assert!(p.chunks(4).filter(|q| q[3] > CUT).all(|q| q[1] > 150 && q[0] < 120));
        }
        // black and white make the grey that is half as bright, not the number in the middle
        let g = colours((0..64 * 64).flat_map(|i| [if i & 1 == 0 { 0 } else { 255 }; 3].into_iter().chain([255])).collect(), false);
        assert!((g[1][0] as i32 - 186).abs() < 3 && g[1][3] == 255);
    }
    #[test]
    fn strange_numbers_are_brought_in_line() {
        let mut s = [10, 240, 0, 255, 10, 229, 0, 254];
        tidy(&mut s);
        assert_eq!(s, [10, 255, 0, 0, 10, 229, 0, 254]);
    }
}
