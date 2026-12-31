//! Things that lie on the ground: how they fall, float, come to whoever picks them up and gather in heaps. Game.items does the same: change both.
use crate::body::Land;
use crate::exact::exp;
use crate::life::Scene;

macro_rules! thing {
    ($($(#[$about:meta])* $name:ident: $kind:ty,)*) => {
        /// One thing on the ground. Rust owns it, and Java reads and writes it through engine/phys/Body.java.
        #[repr(C)]
        pub struct Thing { $($(#[$about])* pub $name: $kind,)* }
        /// What the slots are, in order, as Body.THING names them.
        pub const SLOTS: &str = concat!($(stringify!($name), " ",)* "\0");
    };
}
thing! {
    x: f64,
    y: f64,
    z: f64,
    vx: f64,
    vy: f64,
    vz: f64,
    age: f64,
    spin: f64,
    /// From nothing on the ground to hovering above it.
    lift: f64,
    rest: i64,
    /// Only to be looked at.
    show: i64,
    /// What it is, how many, and how many fit in one heap. plain: like every other of its kind, so that heaps can grow together.
    id: i64,
    n: i64,
    max: i64,
    plain: i64,
    /// 1 to all hunters, 2 to bears.
    smells: i64,
    /// Has to go.
    gone: i64,
}
pub const NUMBERS: usize = 24;
const _: () = assert!(size_of::<Thing>() <= NUMBERS * 8);

/// Why Java is asked: does the hero have room for it, or has the hero got it?
pub const ROOM: i32 = 1;
pub const GET: i32 = 2;
/// How to go on with the one Java was asked about.
const NEW: i32 = 0;
const PULL: i32 = 1;
#[allow(dead_code)]
const LIE: i32 = 2;
const PULLED: i32 = 3;

/// Moves all things from the one with this number down to the first. Gives the number of one and why Java has to look at it, as
/// number * 4 + why, or -1 at the end.
pub fn step(l: &Land, s: &Scene, from: i32, mut phase: i32, reach: f64) -> i32 {
    let dt = s.dt;
    // SAFETY: the hero's record stays.
    let (hero, dead) = unsafe { ((*s.hero).body.p, (*s.hero).dead != 0) };
    let all = s.drops();
    for i in (0..=from).rev() {
        // SAFETY: no two things share a record.
        let d = unsafe { &mut *all[i as usize] };
        let phase = std::mem::replace(&mut phase, NEW);
        let delta = [hero[0] - d.x, hero[1] + 0.8 - d.y, hero[2] - d.z];
        let r = (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2]).sqrt();
        if phase == NEW {
            d.age += dt;
            if d.show != 0 {
                d.gone = (d.age > 0.3) as i64;
                continue;
            }
            if d.age > 420. {
                d.gone = 1;
                continue;
            }
            if !l.ready(d.x, d.z) {
                continue;
            }
            if !dead && d.age > 0.45 && r < reach {
                return i * 4 + ROOM;
            }
        }
        let pull = phase == PULL || phase == PULLED;
        if phase == PULL {
            let k = 11. / r.max(0.3);
            let q = (dt * 12.).min(1.);
            d.vx += (delta[0] * k - d.vx) * q;
            d.vy += (delta[1] * k - d.vy) * q;
            d.vz += (delta[2] * k - d.vz) * q;
            d.rest = 0;
            if r < 0.55 {
                return i * 4 + GET;
            }
        } else if !pull {
            d.vy -= 18. * dt;
            match l.medium(d.x, d.y + 0.1, d.z) {
                1 => {
                    d.vy += 26. * dt;
                    d.vy *= 0.92;
                    d.vx *= 0.97;
                    d.vz *= 0.97;
                }
                2 => {
                    d.gone = 2;
                    continue;
                }
                _ => {}
            }
        }
        let (mut nx, mut ny, mut nz) = (d.x + d.vx * dt, d.y + d.vy * dt, d.z + d.vz * dt);
        if !pull {
            if l.solid(nx, d.y + 0.12, d.z) {
                d.vx *= -0.3;
                nx = d.x;
            }
            if l.solid(d.x, d.y + 0.12, nz) {
                d.vz *= -0.3;
                nz = d.z;
            }
            if l.solid(nx, ny, nz) {
                ny = if l.solid(nx, d.y + 0.02, nz) { d.y + dt * 2. } else { d.y };
                d.vy = if d.vy < -3. { -d.vy * 0.3 } else { 0. };
                let f = exp(-dt * 9.);
                d.vx *= f;
                d.vz *= f;
                d.rest = 1;
            } else {
                d.rest = 0;
            }
        }
        d.lift += ((d.rest != 0 && !pull) as i32 as f64 - d.lift) * (dt * 3.2).min(1.);
        (d.x, d.y, d.z) = (nx, ny, nz);
        if d.y < -10. {
            d.gone = 1;
        }
    }
    heaps(all);
    -1
}
/// Things of one kind that lie side by side become one heap. coins stay as they are thrown.
fn heaps(all: &[*mut Thing]) {
    for (i, &a) in all.iter().enumerate() {
        // SAFETY: no two things share a record, and b comes after a.
        let a = unsafe { &mut *a };
        if a.gone != 0 || a.show != 0 || a.rest == 0 || a.plain != 1 {
            continue;
        }
        for &b in all[i + 1..].iter().rev() {
            let b = unsafe { &mut *b };
            if b.gone == 0 && b.rest != 0 && b.plain == 1 && b.id == a.id && a.n + b.n <= a.max && (a.x - b.x).abs() + (a.y - b.y).abs() + (a.z - b.z).abs() < 1.2 {
                a.n += b.n;
                a.age = a.age.min(b.age);
                b.gone = 1;
            }
        }
    }
}
