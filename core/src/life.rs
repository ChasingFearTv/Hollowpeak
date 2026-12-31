//! What creatures are, and how they walk, swim, hop and fall. Mob.go, Mob.hopping, Swim.java and Actor.physics do the same: change both.
//! Java says what only Java knows (the facts and the scene) and does what is to be seen and heard (the events).
use crate::body::Land;
use crate::creature::Creature;
use crate::exact::{atan2, cos, exp, hypot, ln, sin};
use std::f64::consts::PI;
use std::sync::OnceLock;

macro_rules! kinds {
    ($($name:ident,)*) => {
        #[allow(non_camel_case_types, dead_code, clippy::upper_case_acronyms)]
        #[derive(Clone, Copy)]
        #[repr(i64)]
        enum Order { $($name,)* }
        /// The kinds of creatures in the order of Actor.Kind.
        #[allow(dead_code)]
        pub mod kind { $(pub const $name: i64 = super::Order::$name as i64;)* }
        const KINDS: &[&str] = &[$(stringify!($name),)*];
    };
}
kinds! {
    HERO, FOLK, SHEEP, BOAR, DEER, HEN, WOLF, GLOB, GRUK, BONELING,
    GOLEM, COW, PIG, RABBIT, GATOR, DONKEY, HORSE, CAMEL, BEAR, CAT,
    OGRE, TROLL, BULL, MIMIC, WEAVER, SKITTER, QUEEN, WRAITH, GARGOYLE, DRAGON,
    HOUND, LYNX, BARROW, COLOSSUS, TOLLKEEPER, LICH, HAG, SEXTON, GUTTER, WAX,
    WIDOW, SALT, TOAD, BASILISK, DRAKE, MANTICORE, HYDRA, MOON, PAL,
}

/// What Actor.Kind and Wilds say about a kind. The flags are HUNTER and so on.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Kind {
    pub walk: f64,
    pub run: f64,
    /// How far it sees the hero, and how far it follows.
    pub reach: f64,
    pub chase: f64,
    /// How near the hero may come: running, walking, sneaking up.
    pub wary: [f64; 3],
    /// Those who fight side by side have the same.
    pub side: f64,
    flags: f64,
}
static ALL: OnceLock<Vec<Kind>> = OnceLock::new();
const HUNTER: i64 = 1;
const PREY: i64 = 2;
const PROUD: i64 = 4;
const LARGE: i64 = 8;
impl Kind {
    pub fn hunter(&self) -> bool {
        self.flags as i64 & HUNTER != 0
    }
    pub fn beast(&self) -> bool {
        self.flags as i64 & (HUNTER | PREY) != 0
    }
    pub fn proud(&self) -> bool {
        self.flags as i64 & PROUD != 0
    }
    pub fn large(&self) -> bool {
        self.flags as i64 & LARGE != 0
    }
}
/// Java's kinds, once at the start. 0 when they are not the ones this was made for.
pub fn learn(names: &str, stats: &[Kind]) -> i32 {
    if !names.split(' ').eq(KINDS.iter().copied()) || stats.len() != KINDS.len() {
        return 0;
    }
    ALL.get_or_init(|| stats.to_vec());
    1
}

/// What Java knows about a creature, see Minds.java.
pub mod fact {
    pub const FOE: i64 = 1;
    /// Belongs to the hero.
    pub const OWN: i64 = 2;
    /// Made of stone at the moment, or asleep in its own way.
    pub const STILL: i64 = 4;
    pub const SWIMS: i64 = 8;
    pub const PREY: i64 = 16;
    pub const MARCH: i64 = 32;
    /// Follows a way somebody looked up.
    pub const GUIDED: i64 = 64;
    /// Its dungeon has made peace.
    pub const PEACE: i64 = 128;
    /// Somebody of the road who is going away.
    pub const LEAVING: i64 = 256;
    pub const RAID: i64 = 512;
    /// Lives in a place, and that is angry with the hero.
    pub const HOME: i64 = 1024;
    pub const ANGRY: i64 = 2048;
    pub const GUARD: i64 = 4096;
    /// Its town hunts the hero.
    pub const HUNTED: i64 = 8192;
    /// Moves on four legs.
    pub const QUAD: i64 = 1 << 14;
    /// In the middle of a blow.
    pub const STRIKES: i64 = 1 << 15;
}

/// What is to be seen and heard afterwards, in the order in which it happened. Minds.play has the same numbers.
#[repr(i64)]
#[derive(Clone, Copy, PartialEq)]
pub enum Event {
    Swims = 1,
    Splash,
    Ripple,
    Bubble,
    Drown,
    Fell,
    Hop,
    Noticed,
    Warns,
    Shout,
    Unarm,
    Rise,
    Fright,
    Truffle,
    Eats,
    Bump,
    Struck,
    Snaps,
    Press,
    Throw,
    Rock,
    Guard,
    Voice,
}
pub const ROOM: usize = 64;

/// One moment as Java hands it over, see Minds.java for the same slots.
#[repr(C)]
pub struct Scene {
    pub hero: *mut Creature,
    pub mobs: *const *mut Creature,
    pub count: i64,
    pub drops: *const *mut crate::items::Thing,
    pub dropped: i64,
    pub events: *mut [f64; 8],
    pub happened: i64,
    pub dt: f64,
    /// Where to: a speed, and where to look (NaN for straight ahead). On the way back: where a mind wants to go.
    pub go: [f64; 3],
    /// How fast it can run now.
    pub run: f64,
    /// Speed of a step that belongs to a blow.
    pub drive: f64,
    /// How high a horse jumps.
    pub jump: f64,
    pub hero_yaw: f64,
    pub crouch: i64,
    pub hidden: i64,
    pub peaceful: i64,
    /// Share of the usual distance from which foes notice the hero.
    pub quiet: f64,
    /// Quad.State: turn, alert, graze, look, attack, kind, paw.
    pub quad: Quad,
    /// Fighter: seconds into the blow, when it can be cut short, reach, busy with something else, and the same blow of the other one.
    pub time: f64,
    pub cancel: f64,
    pub reach: f64,
    pub busy: i64,
    pub struck_at: i64,
    /// The first time in this moment, or after Java has had its say.
    pub again: i64,
}
#[repr(C)]
pub struct Quad {
    pub turn: f64,
    pub alert: f64,
    pub graze: f64,
    pub look: f64,
    pub attack: f64,
    pub kind: i64,
    pub paw: i64,
}
impl Scene {
    pub fn tell(&mut self, e: Event, a: &[f64]) {
        if self.happened as usize >= ROOM {
            return;
        }
        // SAFETY: Java has room for that many.
        let to = unsafe { &mut *self.events.add(self.happened as usize) };
        *to = [0.; 8];
        to[0] = e as i64 as f64;
        to[1..=a.len()].copy_from_slice(a);
        self.happened += 1;
    }
    /// Everybody but the hero, in Java's order. The one who asks is among them: nobody may hold a reference to them for longer than a look.
    pub fn mobs(&self) -> &'static [*mut Creature] {
        // SAFETY: Java keeps the list as it is until the call is over.
        unsafe { std::slice::from_raw_parts(self.mobs, self.count as usize) }
    }
    pub fn drops(&self) -> &'static [*mut crate::items::Thing] {
        if self.dropped == 0 {
            return &[];
        }
        // SAFETY: as above.
        unsafe { std::slice::from_raw_parts(self.drops, self.dropped as usize) }
    }
}

pub fn wrap(mut a: f64) -> f64 {
    while a > PI {
        a -= 2. * PI;
    }
    while a < -PI {
        a += 2. * PI;
    }
    a
}
fn floor(x: f64) -> i32 {
    x.floor() as i32
}
impl Land<'_> {
    /// Height of the ground under a point, or -1.
    pub fn ground(&self, x: f64, y: f64, z: f64) -> f64 {
        let mut q = y;
        while q > 0. {
            if self.solid(x, q, z) {
                let (mut a, mut b) = (q, q + 0.25);
                for _ in 0..6 {
                    let m = (a + b) / 2.;
                    if self.solid(x, m, z) { a = m } else { b = m }
                }
                return b;
            }
            q -= 0.25;
        }
        -1.
    }
}

/// The chances of a creature: java.util.Random with its seed in the record, see Dice.java.
impl Creature {
    fn bits(&mut self, n: u32) -> i32 {
        self.seed = (self.seed as u64).wrapping_mul(0x5DEECE66D).wrapping_add(0xB) as i64 & ((1 << 48) - 1);
        (self.seed >> (48 - n)) as i32
    }
    pub fn chance(&mut self) -> f64 {
        let high = (self.bits(26) as i64) << 27;
        (high + self.bits(27) as i64) as f64 * (1. / (1u64 << 53) as f64)
    }
    pub fn yes(&mut self) -> bool {
        self.bits(1) != 0
    }
    pub fn index(&mut self, n: i32) -> i32 {
        let mut r = self.bits(31);
        let m = n - 1;
        if n & m == 0 {
            return ((n as i64 * r as i64) >> 31) as i32;
        }
        loop {
            let u = r;
            r = u % n;
            if u.wrapping_sub(r).wrapping_add(m) >= 0 {
                return r;
            }
            r = self.bits(31);
        }
    }
    pub fn gauss(&mut self) -> f64 {
        if self.gaussed != 0 {
            self.gaussed = 0;
            return self.gauss;
        }
        loop {
            let a = 2. * self.chance() - 1.;
            let b = 2. * self.chance() - 1.;
            let s = a * a + b * b;
            if s < 1. && s != 0. {
                let k = (-2. * ln(s) / s).sqrt();
                self.gauss = b * k;
                self.gaussed = 1;
                return a * k;
            }
        }
    }

    pub fn sort(&self) -> &'static Kind {
        &ALL.get().expect("Java has not said what kinds there are")[self.kind as usize]
    }
    pub fn is(&self, f: i64) -> bool {
        self.facts & f != 0
    }
    /// Hostile to people.
    pub fn foe(&self) -> bool {
        self.is(fact::FOE) && (self.kind != kind::WAX || self.last != 0 || self.target != 0)
    }
    /// One of the people, who are not to be hurt.
    pub fn civil(&self) -> bool {
        self.kind == kind::FOLK && self.outlaw == 0
    }
    pub fn cat(&self) -> bool {
        self.kind == kind::CAT || self.kind == kind::LYNX
    }
    pub fn far(&self, x: f64, z: f64) -> f64 {
        hypot(self.body.p[0] - x, self.body.p[2] - z)
    }
    pub fn dist(&self, o: &Creature) -> f64 {
        let (a, b) = (self.body.p, o.body.p);
        let sq = |v: f64| v * v;
        (sq(a[0] - b[0]) + sq(a[1] - b[1]) + sq(a[2] - b[2])).sqrt()
    }
    pub fn yaw_to(&self, x: f64, z: f64) -> f64 {
        atan2(x - self.body.p[0], z - self.body.p[2])
    }
    pub fn turn_to(&mut self, t: f64, rate: f64) {
        let d = wrap(t - self.yaw);
        self.yaw = wrap(self.yaw + (-rate).max(rate.min(d)));
    }
    pub fn steer(&mut self, x: f64, z: f64, accel: f64, dt: f64) {
        let k = 1. - exp(-accel * dt);
        let v = &mut self.body.v;
        v[0] += (x - v[0]) * k;
        v[2] += (z - v[2]) * k;
    }

    // ------------------------------------------------------------ water
    /// How deep the water is at a place, counted from its surface; 0 on dry land.
    pub fn depth(&self, l: &Land, x: f64, z: f64) -> f64 {
        let mut top = -1;
        let y0 = floor(self.body.p[1] + 1.3);
        let mut y = y0;
        while y > y0 - 9 {
            if l.medium(x, y as f64 + 0.2, z) == 1 {
                if top < 0 {
                    top = y;
                }
            } else if l.solid(x, y as f64 + 0.5, z) {
                return if top < 0 { 0. } else { (top - y) as f64 };
            } else if top >= 0 {
                return (top - y) as f64;
            }
            y -= 1;
        }
        if top < 0 { 0. } else { 9. }
    }
    fn deep(&self, l: &Land, x: f64, z: f64) -> bool {
        self.depth(l, x, z) > self.body.h * 0.62 + 0.15
    }
    fn feared(&self, l: &Land, x: f64, z: f64) -> bool {
        !self.is(fact::SWIMS) && self.deep(l, x, z)
    }
    /// Dry land on the other side of the water in that direction.
    pub fn across(&self, l: &Land, dx: f64, dz: f64, far: f64) -> Option<[f64; 2]> {
        let [px, py, pz] = self.body.p;
        let mut wet = false;
        let mut r = 2.;
        while r < far {
            let (x, z) = (px + dx * r, pz + dz * r);
            if !l.ready(x, z) {
                return None;
            }
            if self.deep(l, x, z) {
                wet = true;
            } else if wet && self.depth(l, x, z) < 0.5 && (l.ground(x, py + 3., z) - py).abs() < 3. {
                return Some([x + dx * 1.5, z + dz * 1.5]);
            }
            r += 1.5;
        }
        None
    }
    fn shore(&mut self, l: &Land) {
        self.shore_x = f64::NAN;
        let mut best = 1e9f64;
        let [px, py, pz] = self.body.p;
        for i in 0..16 {
            let a = i as f64 * 0.3927;
            let (sx, sz) = (sin(a), cos(a));
            let mut r = 1.;
            while r < best.min(34.) {
                let (x, z) = (px + sx * r, pz + sz * r);
                if !self.deep(l, x, z) && l.ground(x, py + 2.6, z) < py + 2.4 {
                    best = r;
                    self.shore_x = x + sx * 0.8;
                    self.shore_z = z + sz * 0.8;
                    break;
                }
                r += if r < 6. { 0.75 } else { 2. };
            }
        }
    }
    /// One moment in deep water. None on land and in the shallows, where everybody walks; otherwise what Mob.go gives.
    fn swim(&mut self, l: &Land, s: &mut Scene) -> Option<i32> {
        let dt = s.dt;
        let was = self.swim_in != 0;
        let [x, y, z] = self.body.p;
        let wet = self.body.wet;
        let now = if was { !(self.body.ground() && wet < 0.6) && (wet > 0.2 || self.deep(l, x, z) && l.ground(x, y + 0.5, z) < y - 0.8) } else { wet > 0.55 };
        self.swim_in = now as i64;
        if now != was {
            s.tell(Event::Swims, &[now as i64 as f64]);
        }
        if !now {
            self.under = (self.under - dt).max(0.);
            return None;
        }
        let able = self.is(fact::SWIMS);
        if !was && self.age < 0.6 && !able {
            // came into the world under water
            self.left = 1;
            return Some(1);
        }
        if !was {
            s.tell(Event::Splash, &[]);
            self.look = 0.;
        }
        if !able {
            return Some(self.drown(l, s));
        }
        let gator = self.kind == kind::GATOR;
        let [mut wx, mut wz, face] = s.go;
        let mut sp = hypot(wx, wz);
        let run = self.sort().run * 0.45;
        self.look -= dt;
        let own = self.target != 0 || self.flee > 0. || self.is(fact::OWN) || self.crossing != 0;
        if !own && !gator || sp < 0.1 && !gator && !self.is(fact::OWN) {
            if self.look <= 0. {
                self.look = 1.5;
                self.shore(l);
            }
            if !self.shore_x.is_nan() {
                let (dx, dz) = (self.shore_x - x, self.shore_z - z);
                let far = hypot(dx, dz).max(0.01);
                wx = dx / far * run;
                wz = dz / far * run;
                sp = run;
            }
        }
        let v = if gator { self.sort().run * 0.8 } else { 1.5f64.max(3.4f64.min(run)) };
        if sp > v {
            wx *= v / sp;
            wz *= v / sp;
            sp = v;
        }
        if self.stun > 0. {
            (wx, wz) = (0., 0.);
        }
        self.steer(wx, wz, 3.5, dt);
        if sp > 0.15 || !face.is_nan() {
            self.turn_to(if sp > 0.15 { atan2(wx, wz) } else { face }, dt * 4.);
        }
        let up = if wet > 0.95 {
            1.3
        } else if wet > 0.6 {
            0.35
        } else {
            -0.5
        };
        let out = wet < 0.2;
        let b = &mut self.body;
        if !out {
            b.v[1] += (up - b.v[1]) * (dt * 5.).min(1.);
        }
        if sp > 0.3 && b.wall() && !out && wet < 0.95 {
            b.v[1] = 6.4; // up over the edge
        }
        b.fell = 0.;
        s.go[0] = sp;
        if self.fall(l, s, if out { 22. } else { 0. }) {
            return Some(2);
        }
        self.swum(s);
        Some(1)
    }
    /// The end of a moment in the water, after the fall.
    pub fn swum(&mut self, s: &mut Scene) {
        self.body.fell = 0.;
        if !self.is(fact::SWIMS) {
            return self.drowned(s);
        }
        self.splash -= s.dt;
        if self.splash < 0. && s.go[0] > 0.5 {
            self.splash = 0.8 + self.chance() * 0.5;
            // SAFETY: the hero is somebody else and stays until the call is over.
            if self.dist(unsafe { &*s.hero }) < 24. {
                s.tell(Event::Ripple, &[]);
            }
        }
    }
    /// Thrashes, sinks and is gone after about five seconds.
    fn drown(&mut self, l: &Land, s: &mut Scene) -> i32 {
        let dt = s.dt;
        self.under += dt;
        self.look -= dt;
        if self.look <= 0. {
            self.look = 1.;
            self.shore(l);
        }
        let a = if self.shore_x.is_nan() { self.yaw } else { atan2(self.shore_x - self.body.p[0], self.shore_z - self.body.p[2]) };
        self.steer(sin(a) * 0.8, cos(a) * 0.8, 2., dt);
        self.turn_to(a + sin(self.age * 9.) * 0.5, dt * 6.);
        let up = if self.under < 1.6 && self.body.wet > 0.6 { 0.5 } else { -0.9 };
        let kick = up + sin(self.age * 11.) * 0.5;
        let b = &mut self.body;
        b.v[1] += (kick - b.v[1]) * (dt * 5.).min(1.);
        b.fell = 0.;
        if self.fall(l, s, 0.) {
            return 2;
        }
        self.swum(s);
        1
    }
    fn drowned(&mut self, s: &mut Scene) {
        if self.dead != 0 {
            return;
        }
        if self.chance() < s.dt * 14. {
            let a = self.gauss();
            let b = self.gauss();
            s.tell(Event::Bubble, &[a, b]);
        }
        self.bite -= s.dt;
        if self.under > 0.8 && self.bite <= 0. {
            self.bite = 0.5;
            s.tell(Event::Drown, &[]);
        }
    }

    // ------------------------------------------------------------ land
    /// Actor.physics up to what a fall does. True when Java has to go on with that.
    fn fall(&mut self, l: &Land, s: &mut Scene, gravity: f64) -> bool {
        let was = self.body.ground();
        self.body.go(l, s.dt, gravity, 38.);
        let b = &self.body;
        if b.ground() && !was && b.fell < -5. || b.lava() && self.age % 0.5 < s.dt || b.p[1] < -20. {
            s.tell(Event::Fell, &[was as i64 as f64]);
            return true;
        }
        false
    }
    /// Is there a wall that way, too high to hop over?
    fn shut(&self, l: &Land, dx: f64, dz: f64) -> bool {
        let [x0, y0, z0] = self.body.p;
        let w = self.body.w;
        let mut far = w + 0.5;
        while far < w + 1.4 {
            for s in -1..=1 {
                let s = s as f64;
                let x = x0 + dx * far - dz * s * w * 0.7;
                let z = z0 + dz * far + dx * s * w * 0.7;
                if l.solid(x, y0 + 1.3, z) || s == 0. && self.feared(l, x, z) {
                    return true;
                }
            }
            far += 0.7;
        }
        false
    }
    /// Turns away from walls: the smallest turn that leads somewhere, to the same side as before when it can.
    fn detour(&mut self, l: &Land, dt: f64, wx: f64, wz: f64, sp: f64) -> f64 {
        self.bend_t -= dt;
        if self.bend_t > 0. {
            return self.bend;
        }
        // SAFETY: a target is somebody else, and its record stays.
        let near = self.target != 0 && self.dist(unsafe { &*(self.target as *const Creature) }) < 1.6;
        if near || !self.shut(l, wx / sp, wz / sp) {
            self.bend_t = if self.bend == 0. { 0.12 } else { 0.35 };
            self.bend = 0.;
            return 0.;
        }
        for i in 1..6 {
            for k in 0..2 {
                let a = i as f64 * 0.5 * self.side as f64 * if k == 0 { 1. } else { -1. };
                let (c, s) = (cos(a), sin(a));
                if self.shut(l, (wx * c - wz * s) / sp, (wx * s + wz * c) / sp) {
                    continue;
                }
                if k == 1 {
                    self.side = -self.side;
                }
                self.bend_t = 0.5;
                self.bend = a;
                return a;
            }
        }
        self.bend_t = 0.3;
        self.bend = 0.;
        0.
    }
    /// Mob.go: walks, hops or climbs that way, keeping out of trouble. 1 when done, 2 when Java has to see to a fall first.
    pub fn go(&mut self, l: &Land, s: &mut Scene) -> i32 {
        if let Some(r) = self.swim(l, s) {
            self.stuck = 0.;
            return r;
        }
        let dt = s.dt;
        let [mut wx, mut wz, face] = s.go;
        let sp = hypot(wx, wz);
        if sp > 0.1 && self.body.ground() && !self.is(fact::GUIDED) {
            let a = self.detour(l, dt, wx, wz, sp);
            if a != 0. {
                let (c, s) = (cos(a), sin(a));
                (wx, wz) = (wx * c - wz * s, wx * s + wz * c);
            }
        }
        let [x, y, z] = self.body.p;
        if sp > 0.1 && self.body.ground() {
            let w = self.body.w;
            let (ax, az) = (x + wx / sp * (0.7 + w), z + wz / sp * (0.7 + w));
            let md = l.medium(ax, y - 0.3, az);
            let drop = [0.35, -0.1, -0.6, -1.6, -2.6, -3.4].iter().all(|q| !l.solid(ax, if *q > 0. { y + q } else { y - -q }, az));
            let pool = md == 1 || drop && self.depth(l, ax, az) > 0.;
            let brave = self.target != 0 || self.flee >= 0. || self.crossing != 0 || self.kind == kind::GATOR || self.is(fact::OWN);
            if md == 2 || pool && (self.feared(l, ax, az) || !brave && self.body.wet < 0.2) || !pool && drop && (self.target == 0 || self.index(3) > 0) {
                self.goal = f64::NAN;
                self.crossing = 0;
                (wx, wz) = (0., 0.);
                self.pause = 0.6;
            }
        }
        let me: *const Creature = self;
        for &o in s.mobs() {
            // SAFETY: somebody else, looked at for a moment.
            let o = if std::ptr::eq(o, me) { continue } else { unsafe { &*o } };
            if o.dead != 0 {
                continue;
            }
            let (dx, dz) = (x - o.body.p[0], z - o.body.p[2]);
            let r = self.body.w + o.body.w + 0.12;
            let d = dx * dx + dz * dz;
            if d < r * r && d > 1e-6 && (y - o.body.p[1]).abs() < 1.4 {
                let d = d.sqrt();
                self.body.v[0] += dx / d * (r - d) * 9. * dt * 8.;
                self.body.v[2] += dz / d * (r - d) * 9. * dt * 8.;
            }
        }
        let hops = self.kind == kind::GLOB || self.kind == kind::MIMIC;
        if hops {
            self.hop(s, wx, wz, sp);
        } else {
            let strikes = self.is(fact::STRIKES);
            if s.drive > 0. {
                wx = sin(self.yaw) * s.drive;
                wz = cos(self.yaw) * s.drive;
            } else if strikes {
                wx *= 0.25;
                wz *= 0.25;
            }
            if self.stun > 0. {
                (wx, wz) = (0., 0.);
            }
            self.steer(wx, wz, if self.body.ground() { 8. } else { 1.2 }, dt);
            if sp > 0.15 || !face.is_nan() {
                let rate = match self.kind {
                    _ if strikes => 2.2,
                    kind::GOLEM | kind::DRAGON => 2.4,
                    kind::OGRE | kind::QUEEN => 3.4,
                    _ => 7.,
                };
                self.turn_to(if face.is_nan() { atan2(wx, wz) } else { face }, dt * rate);
            }
            if sp > 0.5 {
                let mv = hypot(x - self.last_x, z - self.last_z);
                self.stuck = if mv < sp * dt * 0.3 { self.stuck + dt } else { (self.stuck - dt * 2.).max(0.) };
                if self.body.wall() && self.body.ground() && self.jump_cd < 0. && self.stuck > 0.12 && self.kind != kind::GOLEM && self.kind != kind::DRAGON {
                    // over one block, also when frames are long
                    self.body.v[1] = s.jump;
                    self.body.lift();
                    self.jump_cd = 0.8;
                }
                if self.stuck > 1.6 {
                    self.lost();
                }
            }
        }
        self.last_x = x;
        self.last_z = z;
        if self.is(fact::QUAD) {
            let grazes = self.pause > 0.4 && self.target == 0 && self.flee < 0. && self.is(fact::PREY) && sin(self.age * 0.37 + self.hz) > -0.2;
            let q = &mut s.quad;
            q.turn = 0.;
            q.alert += ((self.target != 0) as i32 as f64 - q.alert) * (dt * 4.).min(1.);
            q.graze += (grazes as i32 as f64 - q.graze) * (dt * 2.4).min(1.);
            if self.target != 0 {
                // SAFETY: a target is somebody else, and its record stays.
                let o = unsafe { &(*(self.target as *const Creature)).body.p };
                let a = wrap(self.yaw_to(o[0], o[2]) - self.yaw);
                q.look += ((-1f64).max(1f64.min(a)) - q.look) * (dt * 6.).min(1.);
            } else {
                q.look *= 1. - (dt * 2.).min(1.);
            }
        }
        if self.fall(l, s, 22.) { 2 } else { 1 }
    }
    fn lost(&mut self) {
        self.goal = f64::NAN;
        self.stuck = 0.;
        self.side = -self.side;
    }
    /// Moves by leaps. Whether it is stuck shows from one leap to the next, since it rests in between.
    fn hop(&mut self, s: &mut Scene, wx: f64, wz: f64, sp: f64) {
        let dt = s.dt;
        if !self.body.ground() {
            return;
        }
        let k = exp(-dt * 9.);
        self.body.v[0] *= k;
        self.body.v[2] *= k;
        if sp <= 0.1 || self.stun > 0. {
            self.hop_t = 0.;
            self.want_hop = 0.;
            self.leap_x = f64::NAN;
            return;
        }
        let fast = self.target != 0 || self.is(fact::OWN);
        self.turn_to(atan2(wx, wz), dt * 6.);
        self.hop_t += dt * if fast { 2.1 } else { 1.1 };
        self.want_hop = (self.hop_t - 0.45).max(0.) / 0.55;
        if self.hop_t <= 1. {
            return;
        }
        let [x, _, z] = self.body.p;
        if !self.leap_x.is_nan() {
            self.stuck = if hypot(x - self.leap_x, z - self.leap_z) < 0.3 { self.stuck + 0.3 } else { 0. };
            if self.stuck > 1.6 {
                self.lost();
            }
        }
        self.leap_x = x;
        self.leap_z = z;
        self.hop_t = 0.;
        self.want_hop = 0.;
        self.body.v[1] = if fast || self.stuck > 0. { 6.4 } else { 4.6 };
        self.body.lift();
        let k = if fast { 1.45 } else { 1.1 };
        self.body.v[0] = wx * k;
        self.body.v[2] = wz * k;
        s.tell(Event::Hop, &[]);
    }
}
