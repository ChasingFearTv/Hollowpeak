//! What every block, shape and furnishing looks like, as Core.java hands it over from Blocks, Shapes, Props and Library.
//! The order in which the numbers are read is the order of Core.rules.
pub const VOX: usize = 65536;
pub const IDS: usize = 640;

pub struct ShapeFace {
    pub side: i32,
    pub lay: usize,
    /// for every corner: place, normal, place on the texture
    pub corners: Vec<[f64; 8]>,
}
pub struct Part {
    pub kind: i32,
    pub n: usize,
    pub tex: u32,
    pub col: u32,
    pub glow: f64,
    pub dye: i32,
    pub p: Vec<f64>,
}
pub struct Rules {
    /// by voxel: its kind, whether it holds light back, whether it hides what is behind it, its shape
    pub kind: Box<[u8; VOX]>,
    pub solid: Box<[u8; VOX]>,
    pub full: Box<[u8; VOX]>,
    pub shape: Box<[u8; VOX]>,
    /// by block or material of the library
    pub face: Vec<Option<[u32; 4]>>,
    pub mat: Vec<[f64; 3]>,
    pub glow: Vec<f64>,
    pub crystal: Vec<Option<[f64; 4]>>,
    pub fade: Box<[i8; IDS]>,
    pub warm: Box<[i8; IDS]>,
    pub cool: Box<[i8; IDS]>,
    /// by block
    pub leaf: Vec<u32>,
    pub own: Vec<bool>,
    pub mass: Vec<bool>,
    pub hangs: Vec<bool>,
    pub top: Vec<f64>,
    /// smooth ground: colour, surface and glow, eight for each
    pub ground: Vec<f32>,
    /// by texture layer: 2 turned, 1 mirrored, 0 neither
    pub turns: Vec<u8>,
    /// by material of the library
    pub see: Vec<u32>,
    pub body: Vec<f64>,
    pub tint: Vec<u32>,
    pub picture: Vec<bool>,
    pub boxes: Vec<Vec<[f32; 6]>>,
    pub shapes: Vec<Vec<ShapeFace>>,
    pub props: Vec<Option<Vec<Part>>>,
    pub dye: Vec<u32>,
    /// cosine and sine of the corners of a circle with n corners, 0 to n
    pub round: Vec<Vec<[f64; 2]>>,
    /// half a corner further on a circle of five, and the four rings of a dome
    pub five: Vec<[f64; 2]>,
    pub ring: Vec<[f64; 2]>,
    /// by block: is it a furnishing
    pub prop: Vec<bool>,
    /// what one bumps into, and which of these a voxel has
    pub bumps: Vec<Vec<[f32; 6]>>,
    pub bump: Vec<u16>,
}

struct Numbers<'a>(std::slice::Iter<'a, f64>);
impl Numbers<'_> {
    fn f(&mut self) -> f64 {
        *self.0.next().expect("rules end too early")
    }
    fn i(&mut self) -> i32 {
        self.f() as i32
    }
    fn u(&mut self) -> u32 {
        self.i() as u32
    }
    fn n(&mut self) -> usize {
        self.i() as usize
    }
    fn yes(&mut self) -> bool {
        self.i() != 0
    }
    fn many<T>(&mut self, n: usize, mut one: impl FnMut(&mut Self) -> T) -> Vec<T> {
        (0..n).map(|_| one(self)).collect()
    }
    fn bytes(&mut self) -> Box<[i8; IDS]> {
        self.many(IDS, |r| r.i() as i8).into_boxed_slice().try_into().unwrap()
    }
}

impl Rules {
    pub fn read(voxels: &[u8], numbers: &[f64]) -> Rules {
        let table = |k: usize| -> Box<[u8; VOX]> { voxels[k * VOX..(k + 1) * VOX].to_vec().into_boxed_slice().try_into().unwrap() };
        let r = &mut Numbers(numbers.iter());
        let pair = |r: &mut Numbers| [r.f(), r.f()];
        let rules = Rules {
            kind: table(0),
            solid: table(1),
            full: table(2),
            shape: table(3),
            face: r.many(IDS, |r| {
                let there = r.yes();
                let f = std::array::from_fn(|_| r.u());
                there.then_some(f)
            }),
            mat: r.many(IDS, |r| std::array::from_fn(|_| r.f())),
            glow: r.many(IDS, |r| r.f()),
            crystal: r.many(IDS, |r| {
                let there = r.yes();
                let c = std::array::from_fn(|_| r.f());
                there.then_some(c)
            }),
            fade: r.bytes(),
            warm: r.bytes(),
            cool: r.bytes(),
            leaf: r.many(256, |r| r.u()),
            own: r.many(256, |r| r.yes()),
            mass: r.many(256, |r| r.yes()),
            hangs: r.many(256, |r| r.yes()),
            top: r.many(256, |r| r.f()),
            ground: r.many(256 * 8, |r| r.f() as f32),
            turns: r.many(256, |r| r.i() as u8),
            see: r.many(128, |r| r.u()),
            body: r.many(128, |r| r.f()),
            tint: r.many(128, |r| r.u()),
            picture: r.many(128, |r| r.yes()),
            boxes: r.many(27, |r| {
                let n = r.n();
                r.many(n, |r| std::array::from_fn(|_| r.f() as f32))
            }),
            shapes: r.many(128, |r| {
                let n = r.n();
                r.many(n, |r| {
                    let (side, lay, n) = (r.i(), r.n(), r.n());
                    ShapeFace { side, lay, corners: r.many(n, |r| std::array::from_fn(|_| r.f())) }
                })
            }),
            // the blocks, then the sixteen emblems of a sign
            props: r.many(256 + 16, |r| {
                let n = r.i();
                (n >= 0).then(|| {
                    r.many(n as usize, |r| {
                        let (kind, n, tex, col, glow, dye, len) = (r.i(), r.n(), r.u(), r.u(), r.f(), r.i(), r.n());
                        Part { kind, n, tex, col, glow, dye, p: r.many(len, |r| r.f()) }
                    })
                })
            }),
            dye: r.many(16, |r| r.u()),
            round: (0..=32).map(|n| if n == 0 { Vec::new() } else { r.many(n + 1, pair) }).collect(),
            five: r.many(5, pair),
            ring: r.many(5, pair),
            prop: r.many(256, |r| r.yes()),
            bumps: {
                let n = r.n();
                r.many(n, |r| {
                    let n = r.n();
                    r.many(n, |r| std::array::from_fn(|_| r.f() as f32))
                })
            },
            bump: r.many(VOX, |r| r.n() as u16),
        };
        assert!(r.0.next().is_none(), "rules are too long");
        rules
    }
    /// The block or material a voxel is made of.
    pub fn what(&self, v: u16) -> usize {
        let id = (v & 255) as usize;
        if library(id) { 512 + (v >> 8 & 127) as usize } else { id }
    }
}
pub fn library(id: usize) -> bool {
    id == 79 || id == 252 || id == 253
}
