//! What the game has of its own that Java gave it before.
use crate::prelude::*;

/// Hands out the records of creatures (true) or of things, see core/src/creature.rs.
pub struct Pool0(pub bool);
impl crate::engine::phys::body::Maker for Pool0 {
    fn make(&self) -> i64 {
        (if self.0 { crate::native::hp_creature() } else { crate::native::hp_thing() }) as i64
    }
    fn give(&self, at: i64) {
        if self.0 { crate::native::hp_creature_gone(at as usize) } else { crate::native::hp_thing_gone(at as usize) }
    }
}

/// One line of a file of settings.
pub trait Setting {
    fn show(&self) -> Str;
    fn read(&self, v: &Str);
}
macro_rules! settings { ($($t:ty = $read:expr),*) => { $(impl Setting for Var<$t> {
    fn show(&self) -> Str { cat!(self.get()) }
    fn read(&self, v: &Str) { self.set($read(v)) }
})* } }
settings!(i32 = parse_int, f32 = parse_float, bool = parse_boolean, Str = |v: &Str| v.clone());
pub fn save(f: &Path, l: &[(&str, &dyn Setting)], wrong: &'static str) {
    let r = attempt(|| {
        Files::create_directories(&f.to_absolute_path().get_parent());
        Files::write_lines(f, l.iter().map(|x| cat!(x.0, "=", x.1.show())))
    });
    if let Err(e) = r {
        Log::error(&Str::lit(wrong), &e)
    }
}
/// What is not known, or not a number, is passed over.
pub fn load(f: &Path, l: &[(&str, &dyn Setting)], wrong: &'static str) {
    if !Files::exists(f) {
        return;
    }
    let r = attempt(|| {
        for s in Files::read_all_lines(f).iter() {
            if let Some((name, v)) = s.as_str().split_once('=')
                && let Some(x) = l.iter().find(|x| x.0 == name)
            {
                let _ = attempt(|| x.1.read(&Str::from(v).trim()));
            }
        }
    });
    if let Err(e) = r {
        Log::error(&Str::lit(wrong), &e)
    }
}

/// Turns a value into a part of the number by which finished sculptures are found again.
pub trait Summed {
    fn sum(&self, h: i64) -> i64;
}
fn mix(h: i64, v: i64) -> i64 {
    let h = (h ^ v).wrapping_mul(1099511628211);
    h ^ (h as u64 >> 29) as i64
}
macro_rules! summed { ($($t:ty: $s:ident $h:ident => $e:expr),* $(,)?) => { $(impl Summed for $t { fn sum(&self, $h: i64) -> i64 { let $s = self; $e } })* } }
summed! {
    f64: s h => mix(h, s.to_bits() as i64), f32: s h => mix(h, s.to_bits() as i32 as i64), i32: s h => mix(h, *s as i64), i64: s h => mix(h, *s), bool: s h => mix(h, if *s { 1 } else { 2 }),
    Str: s h => mix(h, if s.is_null() { -3 } else { s.hash_code() as i64 }),
    Arr<i32>: s h => if s.is_null() { mix(h, -3) } else { s.iter().fold(h, |h, v| mix(h, v as i64)) },
    Arr<f64>: s h => if s.is_null() { mix(h, -3) } else { s.iter().fold(mix(h, s.len() as i64), |h, v| v.sum(h)) },
    Arr<Arr<f64>>: s h => if s.is_null() { mix(h, -3) } else { s.iter().fold(h, |h, q| q.iter().fold(h, |h, v| v.sum(h))) },
    Ref<crate::engine::anim::body::Body>: s h => mix(h, if s.is_null() { -3 } else { s.sum.get() }),
    Ref<Visage>: s h => mix(h, if s.is_null() { -3 } else { s.sum.get() }),
    Ref<sculpt::Group>: s h => if s.is_null() { mix(h, -3) } else { s.less.iter().fold(s.ps.iter().fold(mix(h, 5), |h, p| Sculpt::add(h, &Any::of(p))), |h, p| Sculpt::add(h, &Any::of(p))) },
    Fun<dyn Fn(f64, f64, f64) -> f64>: s h => if s.is_null() { mix(h, -3) } else { (0..400).fold(h, |h, i| { let i = i as f64; s((i * 2.4).sin() * 0.1, 1.45 + i * 0.0008, (i * 2.4).cos() * 0.1).sum(h) }) },
}
impl<T: Clone + 'static> Summed for List<T> {
    fn sum(&self, h: i64) -> i64 {
        mix(h, self.size() as i64)
    }
}
impl<T: Summed + Clone + Default> Summed for Var<T> {
    fn sum(&self, h: i64) -> i64 {
        self.get().sum(h)
    }
}
impl<T: Summed> Summed for Fin<T> {
    fn sum(&self, h: i64) -> i64 {
        (**self).sum(h)
    }
}

/// Unpacks zlib data.
#[derive(Default)]
pub struct Inflater(Var<Vec<u8>>, Var<usize>);
impl Inflater {
    pub fn new() -> Inflater {
        Inflater::default()
    }
    pub fn set_input(&self, a: &Arr<i8>, from: i32, n: i32) {
        self.0.set(hpcore::gzip::unzlib(&a.as_u8()[from as usize..(from + n) as usize]).unwrap_or_else(|_| rt::fail(ExKind::DataFormat, "broken")));
        self.1.set(0)
    }
    pub fn inflate(&self, to: &Arr<i8>, from: i32, n: i32) -> i32 {
        let (all, at) = (self.0.peek(), self.1.get());
        let n = (n as usize).min(all.len() - at);
        for k in 0..n {
            to.set(from + k as i32, all[at + k] as i8)
        }
        self.1.set(at + n);
        n as i32
    }
}

/// A number that changes with the source of these files, see build.rs.
include!(concat!(env!("OUT_DIR"), "/codes.rs"));

/// The letters of a font of Windows, as outlines.
pub struct Font {
    data: Vec<u8>,
}
impl Font {
    /// The first of these files that is there.
    pub fn open(names: &[&str]) -> Font {
        let dir = std::path::PathBuf::from(std::env::var("WINDIR").unwrap_or("C:\\Windows".into())).join("Fonts");
        let data = names.iter().find_map(|n| std::fs::read(dir.join(n)).ok()).unwrap_or_else(|| rt::fail(ExKind::Runtime, "no font"));
        Font { data }
    }
    /// The outline with the pen at 0, 0, and how far the pen moves on.
    pub fn letter(&self, c: u16, px: i32) -> (Contour, f32) {
        struct Out(Contour, f64);
        impl ttf_parser::OutlineBuilder for Out {
            fn move_to(&mut self, x: f32, y: f32) {
                self.0.move_to(x as f64 * self.1, -y as f64 * self.1)
            }
            fn line_to(&mut self, x: f32, y: f32) {
                self.0.line_to(x as f64 * self.1, -y as f64 * self.1)
            }
            fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
                let k = self.1;
                self.0.quad_to(a as f64 * k, -b as f64 * k, x as f64 * k, -y as f64 * k)
            }
            fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
                let k = self.1;
                self.0.curve_to(a as f64 * k, -b as f64 * k, c as f64 * k, -d as f64 * k, x as f64 * k, -y as f64 * k)
            }
            fn close(&mut self) {
                self.0.close()
            }
        }
        let f = ttf_parser::Face::parse(&self.data, 0).unwrap_or_else(|_| rt::fail(ExKind::Runtime, "broken font"));
        let g = char::from_u32(c as u32).and_then(|c| f.glyph_index(c)).unwrap_or_default();
        let k = px as f64 / f.units_per_em() as f64;
        let mut o = Out(Contour::new(), k);
        f.outline_glyph(g, &mut o);
        (o.0, (f.glyph_hor_advance(g).unwrap_or(0) as f64 * k) as f32)
    }
}

pub fn base64(s: &Str) -> Arr<i8> {
    let mut o = vec![];
    let (mut v, mut n) = (0u32, 0);
    for b in s.as_str().bytes().filter(|b| *b != b'=') {
        let k = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => rt::fail(ExKind::IllegalArgument, "not base 64"),
        };
        v = v << 6 | k as u32;
        n += 6;
        if n >= 8 {
            n -= 8;
            o.push((v >> n) as i8);
        }
    }
    Arr::from_vec(o)
}
/// Turns %20 and + in an address back into what they stand for.
pub fn unescape(s: &Str) -> Str {
    let (b, mut o, mut i) = (s.as_str().as_bytes(), vec![], 0);
    while i < b.len() {
        match b[i] {
            b'%' => {
                let h = s.as_str().get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok());
                o.push(h.unwrap_or_else(|| rt::fail(ExKind::IllegalArgument, "a broken address")));
                i += 2
            }
            b'+' => o.push(b' '),
            c => o.push(c),
        }
        i += 1
    }
    Str::from(&*String::from_utf8_lossy(&o))
}

/// Adds rounded ground material; d is its density, positive inside.
pub fn dens(p: &Fun<dyn Fn(i32, i32, i32, i32)>, x: i32, y: i32, z: i32, v: i32, d: f64) {
    if d > 0. {
        p(x, y, z, v)
    }
}

static BEGAN: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
/// The program has begun.
pub fn began() {
    BEGAN.get_or_init(std::time::Instant::now);
}
/// Milliseconds since then.
pub fn age() -> i64 {
    BEGAN.get_or_init(std::time::Instant::now).elapsed().as_millis() as i64
}
/// How much memory the program has asked for, in bytes: what Java's own heap was in the original.
pub fn memory() -> i64 {
    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        size: u32,
        faults: u32,
        sizes: [usize; 9],
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> isize;
        fn K32GetProcessMemoryInfo(p: isize, c: *mut Counters, n: u32) -> i32;
    }
    let mut c = Counters { size: size_of::<Counters>() as u32, ..Default::default() };
    unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, size_of::<Counters>() as u32) };
    c.sizes[8] as i64 // PrivateUsage
}
/// A new folder of its own below this one.
pub fn own_folder(p: &Path, name: &Str) -> Path {
    let q = p.resolve(&cat!(name, nano_time()));
    Files::create_directories(&q);
    q
}
