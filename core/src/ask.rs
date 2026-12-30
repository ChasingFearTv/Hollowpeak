//! What Rust still has to ask Java about: the plans of towns, buildings and dungeons. Gen.Shared.answer.
use crate::world::World;

/// (question, x, z, radius, three numbers for the answer) -> 0, 1, or -1 when Java failed.
pub type Ask = extern "C" fn(i32, f64, f64, f64, *mut f64) -> i32;

/// Java looks 32 KB down the stack before it starts a method. Windows opens a stack one page after the other and ends the
/// game when somebody skips a page, so all of them are touched here first: a frame this large does that by itself.
#[inline(never)]
fn open_stack() {
    let room = std::mem::MaybeUninit::<[u8; 1 << 16]>::uninit();
    std::hint::black_box(&room);
}

impl World {
    fn ask(&self, what: i32, x: f64, z: f64, r: f64, out: &mut [f64; 3]) -> bool {
        open_stack();
        match (self.java)(what, x, z, r, out.as_mut_ptr()) {
            0 => false,
            1 => true,
            _ => panic!("Java has no answer"),
        }
    }

    /// Nothing big stands here.
    pub fn clear(&self, x: f64, z: f64, r: f64) -> bool {
        self.ask(0, x, z, r, &mut [0.; 3])
    }
    /// Does a building or town keep a tree of this reach away?
    pub fn built(&self, x: i32, z: i32, r: i32) -> bool {
        self.ask(2, x as f64, z as f64, r as f64, &mut [0.; 3])
    }
    /// The same for the first worlds, which only look at the trunk.
    pub fn taken(&self, x: i32, z: i32) -> bool {
        self.ask(3, x as f64, z as f64, 0., &mut [0.; 3])
    }
    /// Is there no town, no dungeon and no other building where a landmark wants to stand?
    pub fn vacant(&self, x: f64, z: f64) -> bool {
        self.ask(5, x, z, 0., &mut [0.; 3])
    }
}
