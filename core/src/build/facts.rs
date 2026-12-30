//! What a building has to know about blocks. It never changes while the game runs, unlike rules.rs.
use super::ids::*;

pub struct Facts {
    kind: [u8; 256],
    /// Does it stop somebody who walks into it?
    solid: [bool; 256],
    hangs: [bool; 256],
    prop: [bool; 256],
    /// By material of the library: does it stand as a thin pane?
    pane: [bool; 128],
    shape: Box<[u8]>,
    /// By voxel, eight to a byte: does it fill its place and hide what lies behind?
    full: Box<[u8]>,
    /// Which furniture of the lizard folk has its model.
    ready: [bool; 64],
}

impl Facts {
    pub const SIZE: usize = 4 * 256 + 128 + 65536 + 8192 + 64;

    /// In the order of Core.facts.
    pub fn read(b: &[u8]) -> Facts {
        let yes = |k: usize| std::array::from_fn(|i| b[k * 256 + i] != 0);
        Facts { kind: std::array::from_fn(|i| b[i]), solid: yes(1), hangs: yes(2), prop: yes(3), pane: std::array::from_fn(|i| b[1024 + i] != 0), shape: b[1024 + 128..][..65536].into(), full: b[66688..][..8192].into(), ready: std::array::from_fn(|i| b[74880 + i] != 0) }
    }

    /// Kind of the block alone.
    pub fn block(&self, v: i32) -> u8 {
        self.kind[(v & 255) as usize]
    }
    /// Kind of the block alone, as the K_ numbers have it.
    pub fn k(&self, v: i32) -> i32 {
        self.block(v) as i32
    }
    /// Kind of the voxel: ground that somebody placed is a cube.
    pub fn kind(&self, v: i32) -> u8 {
        let k = self.block(v);
        if k as i32 == K_SMOOTH && v & PLACED != 0 { K_CUBE as u8 } else { k }
    }
    pub fn smooth(&self, v: i32) -> bool {
        self.block(v) as i32 == K_SMOOTH && v & PLACED == 0
    }
    pub fn is(&self, v: i32, kind: i32) -> bool {
        self.block(v) as i32 == kind
    }
    pub fn solid(&self, v: i32) -> bool {
        self.solid[(v & 255) as usize]
    }
    pub fn hangs(&self, v: i32) -> bool {
        self.hangs[(v & 255) as usize]
    }
    /// Is it a furnishing?
    pub fn prop(&self, v: i32) -> bool {
        self.prop[(v & 255) as usize]
    }
    pub fn full(&self, v: i32) -> bool {
        self.full[(v & 0xffff) as usize >> 3] >> (v & 7) & 1 != 0
    }
    pub fn ready(&self, t: Thing) -> bool {
        self.ready[t as usize]
    }
    pub fn shape(&self, v: i32) -> i32 {
        self.shape[(v & 0xffff) as usize] as i32
    }

    /// The voxel of a material of the library in a shape: Blocks.form.
    pub fn form(&self, id: i32, s: i32) -> i32 {
        let m = (id - LIB0) << 8;
        let slab = if s == S_SLAB || s == S_SLAB_TOP { PLACED } else { 0 };
        if self.pane[(id - LIB0) as usize] {
            return match s {
                S_PANEL_X => LIB_X | m,
                S_PANEL_Z => LIB_Z | m,
                _ => LIB | m | slab,
            };
        }
        let d = if (S_STAIR..S_SLOPE + 4).contains(&s) {
            s - S_STAIR & 3
        } else if (S_STAIR_TOP..S_CORNER).contains(&s) {
            s - S_STAIR_TOP
        } else {
            return LIB | m | slab;
        };
        (if d < 2 { LIB_X } else { LIB_Z }) | m | if d & 1 != 0 { PLACED } else { 0 }
    }
    /// A block in a shape: Blueprint.sh.
    pub fn sh(&self, id: i32, shape: i32) -> i32 {
        if (LIB0..IDS).contains(&id) {
            self.form(id, shape)
        } else if lib(id) {
            self.form(what(id), shape)
        } else {
            id | shape << 8 | if id < 30 { PLACED } else { 0 }
        }
    }

    /// Turns what a voxel faces by quarter turns, the way (x, z) becomes (-z, x): Blueprint.rotV.
    pub fn turned(&self, v: i32, turns: i32) -> i32 {
        const TURN: [i32; 4] = [2, 3, 1, 0];
        let n = turns & 3;
        if lib(v) {
            let mut s = self.shape(v);
            if s < S_STAIR {
                return v;
            }
            if s == S_PANEL_X || s == S_PANEL_Z {
                return self.form(what(v), if n & 1 == 0 { s } else { S_PANEL_X + S_PANEL_Z - s });
            }
            for _ in 0..n {
                s = S_STAIR + TURN[(s - S_STAIR) as usize];
            }
            return self.form(what(v), s);
        }
        let (id, mut s) = (v & 255, v >> 8 & 127);
        for _ in 0..n {
            s = if id == DOOR || id == LADDER || self.prop(id) {
                s & !3 | TURN[(s & 3) as usize]
            } else {
                match s {
                    S_CORNER..S_VALLEY => S_CORNER + (s - S_CORNER + 1 & 3),
                    S_VALLEY..S_COUNT => S_VALLEY + (s - S_VALLEY + 1 & 3),
                    S_STAIR..S_SLOPE => S_STAIR + TURN[(s - S_STAIR) as usize],
                    S_SLOPE..S_PILLAR => S_SLOPE + TURN[(s - S_SLOPE) as usize],
                    S_STAIR_TOP..S_CORNER => S_STAIR_TOP + TURN[(s - S_STAIR_TOP) as usize],
                    S_PANEL_X => S_PANEL_Z,
                    S_PANEL_Z => S_PANEL_X,
                    _ => fine(s),
                }
            };
        }
        id | s << 8 | v & PLACED
    }
}

pub fn lib(v: i32) -> bool {
    matches!(v & 255, LIB | LIB_X | LIB_Z)
}
/// The block or material a voxel is made of.
pub fn what(v: i32) -> i32 {
    if lib(v) { LIB0 + (v >> 8 & 127) } else { v & 255 }
}
/// A block in a shape, for everything but the library's materials.
pub fn sh(id: i32, shape: i32) -> i32 {
    debug_assert!(id < LIB0 && !lib(id));
    id | shape << 8 | if id < 30 { PLACED } else { 0 }
}
/// A furnishing that looks to a side, in a colour: Props.at.
pub fn at(id: i32, side: i32, dye: i32) -> i32 {
    id | (side & 3 | (dye & 15) << 2) << 8
}
/// A quarter turn of the finer shapes: Shapes.turned.
fn fine(s: i32) -> i32 {
    const RIGHT: [i32; 4] = [2, 3, 1, 0];
    if !(S_SLOPE_TOP..S_END).contains(&s) {
        return s;
    }
    if s < S_OUTER {
        let k = s - S_SLOPE_TOP;
        return S_SLOPE_TOP + (k & !3) + RIGHT[(k & 3) as usize];
    }
    if s < S_BOARD_FLOOR {
        let k = s - S_OUTER;
        return S_OUTER + (k & !3) + (k + 1 & 3);
    }
    if s == S_POLE + 1 || s == S_ROUND + 1 {
        return s + 1;
    }
    if s == S_POLE + 2 || s == S_ROUND + 2 {
        return s - 1;
    }
    if (S_FRAME..S_POINT).contains(&s) { (s - S_FRAME ^ 1) + S_FRAME } else { s }
}
