//! Creatures: one record for each, which Rust owns and Java reads and writes through engine/phys/Body.java. Every number
//! has eight bytes; whole numbers and yes or no are i64. Body.java names the same slots in the same order: change both.
use crate::body::Mover;
use std::collections::VecDeque;
use std::sync::Mutex;

/// Slots of a record, more than have names.
const NUMBERS: usize = 160;
/// A place is not used again before this many others are free: Java may still look at a record it has just let go of.
const REST: usize = 1024;
const PAGE: usize = 256;

macro_rules! creature {
    ($($name:ident: $kind:ty = $java:literal,)*) => {
        #[repr(C)]
        pub struct Creature {
            pub body: Mover,
            $(pub $name: $kind,)*
        }
        /// What the slots are, in order, as Java calls them.
        const SLOTS: &str = concat!("x y z vx vy vz w h step tall drift wet marks wallX wallZ fell slope nx ny nz", $(" ", $java,)* "\0");
    };
}
creature! {
    hp: f64 = "hp",
    max: f64 = "max",
    yaw: f64 = "yaw",
    hurt: f64 = "hurt",
    scale: f64 = "scale",
    size: f64 = "size",
    stun: f64 = "stun",
    frozen: f64 = "frozen",
    burning: f64 = "burning",
    bleeding: f64 = "bleeding",
    age: f64 = "age",
    die_age: f64 = "dieAge",
    hurt_by: f64 = "hurtBy",
    poison: f64 = "poison",
    webbed: f64 = "webbed",
    scorched: i64 = "scorched",
    mask: i64 = "mask",
    cuts: i64 = "cuts",
    fit: i64 = "fit",
    dead: i64 = "dead",
    might: f64 = "might",
    vis: f64 = "vis",
    rest: f64 = "rest",
    emerging: f64 = "emerging",
    rise: f64 = "rise",
    want_hop: f64 = "wantHop",
    seed: i64 = "seed",
    gauss: f64 = "gauss",
    gaussed: i64 = "gaussed",
    kind: i64 = "kind",
    target: i64 = "target",
    hx: f64 = "hx",
    hy: f64 = "hy",
    hz: f64 = "hz",
    marked: f64 = "marked",
    pause: f64 = "pause",
    goal: f64 = "goal",
    tx: f64 = "tx",
    tz: f64 = "tz",
    cool: f64 = "cool",
    think: f64 = "think",
    calmed: f64 = "calmed",
    last_x: f64 = "lastX",
    last_z: f64 = "lastZ",
    sound: f64 = "sound",
    stuck: f64 = "stuck",
    side: i64 = "side",
    scared: f64 = "scared",
    thrower: i64 = "thrower",
    last: i64 = "last",
    routed: i64 = "routed",
    hop_t: f64 = "hopT",
    flee: f64 = "flee",
    mate: i64 = "mate",
    chat: f64 = "chat",
    trust: f64 = "trust",
    npc_key: i64 = "npcKey",
    jump_cd: f64 = "jumpCd",
    role: i64 = "role",
    cast_t: f64 = "castT",
    furious: i64 = "furious",
    outlaw: i64 = "outlaw",
    left: i64 = "left",
    rooted: i64 = "rooted",
    slumber: f64 = "slumber",
    fed_by: i64 = "fedBy",
    nap: f64 = "nap",
    lizard: i64 = "lizard",
    bow: f64 = "bow",
    turn_t: f64 = "turnT",
    fed: f64 = "fed",
    lured: f64 = "lured",
    warned: f64 = "warned",
    watched: i64 = "watched",
    bend: f64 = "bend",
    bend_t: f64 = "bendT",
    crossing: i64 = "crossing",
    called: i64 = "called",
    lord: i64 = "lord",
    leap: i64 = "leap",
    power: f64 = "power",
    feat: f64 = "feat",
    haste: f64 = "haste",
    hits: i64 = "hits",
    bit: i64 = "bit",
    combo: i64 = "combo",
    throw_t: f64 = "throwT",
    leap_x: f64 = "leapX",
    leap_z: f64 = "leapZ",
    swim_in: i64 = "swim_in",
    swim_under: f64 = "swim_under",
    swim_bite: f64 = "swim_bite",
    swim_look: f64 = "swim_look",
    swim_shore_x: f64 = "swim_shoreX",
    swim_shore_z: f64 = "swim_shoreZ",
    swim_splash: f64 = "swim_splash",
}
const _: () = assert!(size_of::<Creature>() <= NUMBERS * 8 && size_of::<Mover>() == 20 * 8);

type Record = [u64; NUMBERS];
#[derive(Default)]
struct Records {
    /// Addresses of places nobody has had yet, and of those that were given back, the oldest first.
    new: Vec<usize>,
    free: VecDeque<usize>,
}
static ALL: Mutex<Records> = Mutex::new(Records { new: Vec::new(), free: VecDeque::new() });
impl Records {
    /// An empty record. Pages stay until the end.
    fn make(&mut self) -> usize {
        if self.free.len() > REST {
            if let Some(at) = self.free.pop_front() {
                // SAFETY: it came from a page below and nobody has it.
                unsafe { (at as *mut Record).write([0; NUMBERS]) };
                return at;
            }
        }
        if self.new.is_empty() {
            let page = Box::leak(vec![[0u64; NUMBERS]; PAGE].into_boxed_slice());
            self.new.extend(page.iter_mut().rev().map(|r| r as *mut Record as usize));
        }
        self.new.pop().unwrap_or(0)
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn hp_creature() -> usize {
    ALL.lock().unwrap_or_else(|e| e.into_inner()).make()
}
/// Nobody needs this record any more.
#[unsafe(no_mangle)]
pub extern "C" fn hp_creature_gone(at: usize) {
    ALL.lock().unwrap_or_else(|e| e.into_inner()).free.push_back(at);
}
#[unsafe(no_mangle)]
pub extern "C" fn hp_creature_slots() -> *const u8 {
    SLOTS.as_ptr()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_place_rests_before_it_is_used_again() {
        let mut r = Records::default();
        let first = r.make();
        // SAFETY: just made.
        unsafe { (*(first as *mut Record))[3] = 7 };
        r.free.push_back(first);
        let others: Vec<usize> = (0..REST).map(|_| r.make()).collect();
        assert!(!others.contains(&first));
        r.free.extend(others);
        assert_eq!(r.make(), first);
        assert_eq!(unsafe { (*(first as *const Record))[3] }, 0);
    }
}
