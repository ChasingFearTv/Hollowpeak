//! A village nobody lives in any more: houses taken down by the years around an overgrown square. Forsaken.java does the same: change both.
use super::blueprint::{Blueprint, spin};
use super::facts::{Facts, at, sh};
use super::houses::{self, House, Houses};
use super::ids::*;
use super::place::Draft;
use super::plan::Spot;
use crate::exact::{cos, hypot, sin};
use crate::grove::round;
use crate::java_random::Random;
use crate::noise::Noise;
use std::collections::{HashMap, VecDeque};

struct Yard {
    x0: i32,
    z0: i32,
    x1: i32,
    z1: i32,
}

pub fn draw(p: &mut Draft) {
    let s = p.site;
    let mut draw = Houses::new(p.f, houses::style(s.bio, false), Random::new((s.seed as i64 * 55) + 9), s.colors[0], s.colors[1]);
    let reach = s.kind.reach();
    let want = 6 + p.r.n(4);
    let years = 1 + p.r.n(4);
    let mut yards: Vec<Yard> = Vec::new();
    let jobs = [Job::Smith, Job::Innkeeper, Job::Baker, Job::Carpenter, Job::Villager, Job::Villager, Job::Villager, Job::Hunter, Job::Villager, Job::Potter];
    let hoard = p.r.n(want);
    let held = p.r.next() < 0.55;
    for n in 0..want {
        let mut plan = draw.build(jobs[n as usize]);
        let mut turned: [Option<House>; 4] = Default::default();
        for i in 0..160 {
            let a = p.r.next() * 6.2832;
            let d = 9. + p.r.next() * (reach - 13) as f64 * (0.55 + i as f64 / 350.);
            let x = round(cos(a) * d);
            let z = round(sin(a) * d);
            let t = if x.abs() > z.abs() {
                if x > 0 { 1 } else { 3 }
            } else if z > 0 {
                2
            } else {
                0
            };
            let q = turned[t as usize].get_or_insert_with(|| plan.turned(p.f, t));
            let y = Yard { x0: x + q.x0, z0: z + q.z0, x1: x + q.x1, z1: z + q.z1 };
            if (-y.x0).max(y.x1).max((-y.z0).max(y.z1)) > reach || y.x0 < 6 && y.x1 > -6 && y.z0 < 6 && y.z1 > -6 {
                continue;
            }
            if yards.iter().any(|o| y.x0 < o.x1 + 3 && y.x1 > o.x0 - 3 && y.z0 < o.z1 + 3 && y.z1 > o.z0 - 3) {
                continue;
            }
            let (mut lo, mut hi, mut wet) = (1e9_f64, -1e9_f64, false);
            for e in 0..=2 {
                for k in 0..=2 {
                    let c = p.g.column((s.x + y.x0) as f64 + ((y.x1 - y.x0) * e) as f64 / 2. + 0.5, (s.z + y.z0) as f64 + ((y.z1 - y.z0) * k) as f64 / 2. + 0.5);
                    lo = lo.min(c.h);
                    hi = hi.max(c.h);
                    wet |= c.h < SEA as f64 + 1.4 || c.edge < 3.;
                }
            }
            if wet || hi - lo > 4.2 {
                continue;
            }
            let h = p.g.column((s.x + x) as f64 + 0.5, (s.z + z) as f64 + 0.5).h;
            let yy = (lo.max(hi.min((lo + hi) * 0.3 + h * 0.4)) - 0.5).floor() as i32 + 1;
            yards.push(y);
            let mut level = (years + p.r.n(3) - 1).clamp(1, 5);
            let best = n == hoard;
            if best {
                level = level.min(2);
            }
            let chest = age(p.f, &p.g.w.n, s.bio, &mut plan.b, level, s.seed.wrapping_add(n * 977), best);
            let b = plan.b.rotated(p.f, t);
            p.g.stamp(&mut p.p, &b, s.x + x, yy, s.z + z, 0);
            if let Some(c) = chest {
                let (cx, cz) = spin(c[0], c[2], t);
                p.chest = Some([s.x + x + cx, yy + c[1], s.z + z + cz, 0]);
            }
            way(p, x, z, &yards);
            if held && p.houses % 2 == 0 {
                let (fx, fz) = (s.x + x - x.signum() * 2, s.z + z - z.signum() * 2);
                let y = p.g.ground_y(fx as f64 + 0.5, fz as f64 + 0.5) + 1;
                let yaw = p.r.next() * 6.28;
                p.foes.push([(s.x + x) as f64 + 0.5 - (x.signum() * 2) as f64, y as f64, (s.z + z) as f64 + 0.5 - (z.signum() * 2) as f64, yaw]);
            }
            p.houses += 1;
            break;
        }
    }
    square(p);
    if p.chest.is_none() {
        p.b.set(4, 0, 1, CHEST);
        p.b.set(4, -1, 1, COBBLE);
        p.chest0 = Some([4, 0, 1]);
    }
    if held && !p.foes.is_empty() {
        p.foe(3., 0., 3., 0.);
    }
    let who = p.r.n(NAMES);
    let other = p.r.n(NAMES);
    p.page = vec![who, other, p.r.n(4)];
}
/// Overgrown square with the old well, a bench and a stand with what the last one wrote.
fn square(p: &mut Draft) {
    p.b.cells.extend(Blueprint::well(p.f).cells);
    p.dyed(4, 0, -1, prop::LECTERN, 1, 6);
    p.book0 = Some([4, 0, -1]);
    for q in [[4, -1, -1], [-4, -1, 1]] {
        p.b.set(q[0], q[1], q[2], COBBLE);
    }
    let id = if p.r.next() < 0.5 { prop::CRATE } else { prop::BARREL };
    let side = p.r.n(4);
    p.prop(-4, 0, 1, id, side);
}
/// The way from a door to the well. Grass has taken parts of it.
fn way(p: &mut Draft, x: i32, z: i32, yards: &[Yard]) {
    let s = p.site;
    let d = hypot(x as f64, z as f64);
    let mut t: f64 = 0.;
    while t < d - 3. {
        for dx in -1..=1 {
            for dz in -1..=1 {
                let xx = (x as f64 * (1. - t / d)).floor() as i32 + dx;
                let zz = (z as f64 * (1. - t / d)).floor() as i32 + dz;
                if p.g.w.n.n2((s.x + xx) as f64 * 0.19, (s.z + zz) as f64 * 0.19) > 0.22 {
                    continue;
                }
                if !yards.iter().any(|y| xx > y.x0 && xx < y.x1 && zz > y.z0 && zz < y.z1) {
                    let y = p.g.ground_y((s.x + xx) as f64 + 0.5, (s.z + zz) as f64 + 0.5) + 1;
                    p.p.paint(s.x + xx, y, s.z + zz, PATH, 0, 0);
                }
            }
        }
        t += 0.7;
    }
}
/// Takes a finished house down as far as its years ask: 1 has holes in the roof, 5 is little more than its foundations. The way in stays
/// open. Returns where the chest stands.
fn age(f: &Facts, nn: &Noise, bio: i32, b: &mut Blueprint, level: i32, seed: i32, hoard: bool) -> Option<[i32; 3]> {
    let top = b.cells.iter().filter(|c| c[3] != AIR).fold(0, |t, c| t.max(c[1]));
    let keep = [1.02, 0.82, 0.58, 0.36, 0.20][level as usize - 1] * top as f64;
    let ox = (seed % 997) as f64;
    let oz = (seed % 881) as f64;
    for c in &mut b.cells {
        let [x, y, z, v] = *c;
        let id = v & 255;
        if y < 0 || id == AIR {
            continue;
        }
        let hash = |a: i32, b: i32, salt: i32| nn.hash(a, b, salt);
        let lane = x.abs() < 2 && y < 3 && z > -5;
        let cut = keep + (nn.n2(x as f64 * 0.13 + ox, z as f64 * 0.13 + oz) * 0.8 + nn.n2(x as f64 * 0.45 + oz, z as f64 * 0.45 + ox) * 0.25) * top as f64 * 0.42;
        let cube = f.k(id) == K_CUBE;
        if y as f64 > cut.max(0.4)
            // a branch came through here
            || y > 2 && nn.n3(x as f64 * 0.33 + ox, y as f64 * 0.33, z as f64 * 0.33 + oz) > 0.52 - level as f64 * 0.05
            || id == DOOR
            || lane && !cube
            || id == GLASS && hash(x.wrapping_add(seed), z + y * 7, 791) < 0.55 + level as f64 * 0.1
            || [LANTERN, prop::WALL_LAMP, prop::CANDLES, prop::LAMPPOST, prop::BRAZIER, TORCH, CHEST].contains(&id)
        {
            c[3] = AIR;
        } else if id == BED {
            c[3] = at(prop::WEB, 1, 0);
        } else if !cube && hash((x * 3).wrapping_add(seed), z * 5 + y, 792) < 0.18 * level as f64 {
            c[3] = AIR;
        } else if (id == BR_STONE || id == COBBLE) && hash(x + y * 13, (z + y * 7).wrapping_add(seed), 793) < 0.4 {
            c[3] = v & !255 | BR_MOSSY;
        }
    }
    fall(f, b);
    // inside: what came down, and what grew since
    let mut floor: Vec<Spot> = Vec::new();
    for c in b.cells.clone() {
        if c[1] == -1 && c[2] < -1 && f.k(c[3]) == K_CUBE && b.get(c[0], 0, c[2]) == AIR && !(c[0].abs() < 2 && c[2] > -5) {
            floor.push((c[0], c[2]));
        }
    }
    let mut chest = None;
    for &(x, z) in &floor {
        let open = (1..=top).all(|y| matches!(b.get(x, y, z), 0 | AIR));
        let h = nn.hash(x.wrapping_add(seed), z, 794);
        if hoard && chest.is_none() && !open {
            b.set(x, 0, z, CHEST);
            chest = Some([x, 0, z]);
        } else if open && h < 0.30 {
            b.set(
                x,
                0,
                z,
                if bio == 4 {
                    DEADBUSH
                } else if h < 0.2 {
                    FERN
                } else {
                    TALLGRASS
                },
            );
        } else if h > 0.93 {
            b.set(x, 0, z, sh(COBBLE, S_SLAB));
        }
    }
    if hoard && chest.is_none() && !floor.is_empty() {
        let (x, z) = floor[floor.len() / 2];
        b.set(x, 0, z, CHEST);
        chest = Some([x, 0, z]);
    }
    chest
}
/// Whatever no longer holds on to the ground by a chain of blocks is gone.
fn fall(f: &Facts, b: &mut Blueprint) {
    let mut all: HashMap<[i32; 3], usize> = HashMap::new();
    let mut next = VecDeque::new();
    for (i, c) in b.cells.iter().enumerate() {
        if c[3] != AIR && c[3] != 0 {
            all.insert([c[0], c[1], c[2]], i);
            if c[1] <= 0 && f.k(c[3]) == K_CUBE {
                next.push_back([c[0], c[1], c[2]]);
            }
        }
    }
    for c in &next {
        all.remove(c);
    }
    while let Some(c) = next.pop_front() {
        for dy in -1..=1_i32 {
            for dz in -1..=1_i32 {
                for dx in -1..=1_i32 {
                    let o = [c[0] + dx, c[1] + dy, c[2] + dz];
                    if dx.abs() + dy.abs() + dz.abs() < 3 && all.remove(&o).is_some() {
                        next.push_back(o);
                    }
                }
            }
        }
    }
    for (c, i) in all {
        if c[1] >= 0 {
            b.cells[i][3] = AIR;
        }
    }
}
