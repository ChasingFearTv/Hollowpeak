//! Tests that make whole pieces of new worlds without the game. They need the folder that test/RealmDump.java writes, named by the
//! variable REALM_DUMP; without it they do nothing. Pictures and tables go to REALM_OUT.
use crate::build::facts::Facts;
use crate::build::ids::*;
use crate::build::plan::{Gen, Plan};
use crate::chunk::Chunk;
use crate::land::Style;
use crate::noise::Noise;
use crate::rules::Rules;
use crate::world::{Col, World};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub const SEEDS: [i32; 20] = [1, 42, 731, 2026, 7777, 12001, 24567, 45678, 68191, 100003, 111117, 135790, 180021, 214365, 271828, 314159, 400009, 555551, 700001, 999983];

pub fn dump() -> Option<PathBuf> {
    std::env::var_os("REALM_DUMP").map(PathBuf::from)
}
pub fn out(name: &str) -> PathBuf {
    let p = PathBuf::from(std::env::var_os("REALM_OUT").unwrap_or_else(|| "target/realm".into()));
    std::fs::create_dir_all(&p).unwrap();
    p.join(name)
}
/// A number from the surroundings, for tests that show one thing.
pub fn env(name: &str, or: i32) -> i32 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or)
}
fn doubles(b: &[u8]) -> Vec<f64> {
    b.chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect()
}
fn ints(b: &[u8]) -> Vec<i32> {
    b.chunks_exact(4).map(|c| i32::from_le_bytes(c.try_into().unwrap())).collect()
}
pub fn world_of(name: &str) -> World {
    let d = dump().unwrap();
    let b = std::fs::read(d.join(format!("{name}.bin"))).unwrap();
    let (p, b) = b.split_at(2048);
    let (gx, b) = b.split_at(2048);
    let (gy, b) = b.split_at(2048);
    let (g3, b) = b.split_at(3072);
    let (mix, style) = b.split_at(8);
    let n = Noise::new(&ints(p), &doubles(gx), &doubles(gy), &ints(g3), ints(mix)[0]);
    World::new(n, Style::read(&doubles(style)), Facts::read(&std::fs::read(d.join("facts.bin")).unwrap()))
}
pub fn world(seed: i32) -> World {
    world_of(&seed.to_string())
}
pub fn rules() -> Rules {
    let b = std::fs::read(dump().unwrap().join("rules.bin")).unwrap();
    let (v, n) = b.split_at(4 * 65536);
    Rules::read(v, &doubles(n))
}
/// Runs a piece of work for each number on several threads.
pub fn each(n: usize, work: impl Fn(usize) + Sync) {
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..env("THREADS", 10) {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= n {
                        break;
                    }
                    work(i);
                }
            });
        }
    });
}

/// Finished chunks.
pub struct Piece {
    pub c: HashMap<(i32, i32), Chunk>,
}
impl Piece {
    pub fn make(w: &World, r: &Rules, x0: i32, z0: i32, x1: i32, z1: i32) -> Piece {
        Piece::of(w, r, x0, z0, x1, z1, true)
    }
    pub fn of(w: &World, r: &Rules, x0: i32, z0: i32, x1: i32, z1: i32, cubic: bool) -> Piece {
        let l: Vec<(i32, i32)> = (x0 >> 5..=x1 >> 5).flat_map(|i| (z0 >> 5..=z1 >> 5).map(move |j| (i, j))).collect();
        let done = Mutex::new(HashMap::new());
        each(l.len(), |i| {
            let mut c = Chunk::new();
            w.walk(|m| {
                c.ground(w, m, r, l[i].0, l[i].1, cubic);
                c.build(w, m);
                c.grow(w, m);
            });
            done.lock().unwrap().insert(l[i], c);
        });
        Piece { c: done.into_inner().unwrap() }
    }
    pub fn get(&self, x: i32, y: i32, z: i32) -> i32 {
        if !(0..H).contains(&y) {
            return AIR;
        }
        self.c.get(&(x >> 5, z >> 5)).map_or(AIR, |c| c.t[(y + H * ((x & 31) + 32 * (z & 31))) as usize] as i32)
    }
}

pub struct Colors(Vec<[f64; 3]>);
impl Colors {
    pub fn read() -> Colors {
        let s = std::fs::read_to_string(dump().unwrap().join("colors.txt")).unwrap();
        Colors(s.lines().map(|l| { let v: Vec<f64> = l.split(' ').skip(1).map(|v| v.parse().unwrap()).collect(); [v[0], v[1], v[2]] }).collect())
    }
    pub fn of(&self, v: i32) -> [f64; 3] {
        let id = crate::build::facts::what(v);
        match id {
            GRASS => [104., 150., 66.],
            WATER => [60., 110., 180.],
            GLASS => [150., 205., 225.],
            LANTERN | TORCH | LAMP => [255., 225., 120.],
            DOOR => [150., 60., 30.],
            BED => [210., 40., 70.],
            L_OAK..=L_ELDER => [70., 120., 50.],
            _ => self.0.get(id as usize).copied().unwrap_or([200., 0., 200.]),
        }
    }
}
pub fn picture(name: &str, w: usize, h: usize, p: &[[u8; 3]]) {
    let mut o = format!("P6 {w} {h} 255\n").into_bytes();
    o.extend_from_slice(p.as_flattened());
    std::fs::write(out(name), o).unwrap();
}

/// A view from the south, slightly from above; turns looks from another side. Leaves can be left out, and everything above a height.
pub fn view(p: &Piece, f: &Facts, c: &Colors, name: &str, [cx, cz]: [i32; 2], half: i32, [y0, y1]: [i32; 2], s: i32, turns: i32, leaves: bool) {
    let (w, h) = ((2 * half + 1) * s, (2 * half + 1) * s / 2 + (y1 - y0 + 2) * s);
    let mut o = vec![[190u8, 210, 235]; (w * h) as usize];
    let at = |u: i32, v: i32| match turns & 3 { 0 => (cx + u, cz + v), 1 => (cx + v, cz - u), 2 => (cx - u, cz - v), _ => (cx - v, cz + u) };
    for v in -half..=half {
        for u in -half..=half {
            let (x, z) = at(u, v);
            for y in y0..=y1 {
                let q = p.get(x, y, z);
                if f.is(q, K_AIR) || !leaves && (f.is(q, K_LEAF) || f.is(q, K_TRUNK)) {
                    continue;
                }
                let up = p.get(x, y + 1, z);
                let mut k = c.of(q);
                let shade = 1. - 0.06 * ((x * 7 + y * 13 + z * 5) & 1) as f64;
                k = k.map(|v| v * shade);
                let small = f.prop(q) || f.is(q, K_PLANT) || (f.shape(q) != 0 && !(S_STAIR..S_PILLAR).contains(&f.shape(q)) && !(S_CORNER..S_SLOPE_TOP).contains(&f.shape(q)));
                let (px, py) = ((u + half) * s, h - 1 - ((half - v) * s / 2 + (y - y0) * s));
                let (a, b) = if small { (s / 4, s - s / 4) } else { (0, s) };
                let mut dot = |x: i32, y: i32, m: f64| {
                    if x >= 0 && y >= 0 && x < w && y < h {
                        o[(x + y * w) as usize] = k.map(|v| (v * m).min(255.) as u8);
                    }
                };
                for i in a..b {
                    for j in 0..s {
                        dot(px + i, py - j, 0.72);
                    }
                    if f.is(up, K_AIR) || !f.full(up) {
                        for j in 0..s / 2 {
                            dot(px + i, py - s - j, 1.05);
                        }
                    }
                }
            }
        }
    }
    picture(name, w as usize, h as usize, &o);
}
/// The plan seen from above. With a height everything over it is cut away.
pub fn above(p: &Piece, f: &Facts, c: &Colors, name: &str, [cx, cz]: [i32; 2], half: i32, cut: Option<i32>, s: i32, leaves: bool) {
    let w = (2 * half + 1) * s;
    let mut o = vec![[0u8; 3]; (w * w) as usize];
    let top = |x: i32, z: i32| {
        let mut y = cut.unwrap_or(H - 1);
        while y > 1 {
            let q = p.get(x, y, z);
            if !(f.is(q, K_AIR) || !leaves && (f.is(q, K_LEAF) || f.is(q, K_TRUNK))) {
                break;
            }
            y -= 1;
        }
        y
    };
    for v in -half..=half {
        for u in -half..=half {
            let y = top(cx + u, cz + v);
            let q = p.get(cx + u, y, cz + v);
            let mut m = 1. + 0.07 * (y - top(cx + u - 1, cz + v - 1)).clamp(-5, 5) as f64;
            if let Some(cut) = cut {
                m = if y == cut { 0.35 } else { (1. - (cut - y) as f64 * 0.05).max(0.3) };
            }
            let k = c.of(q).map(|v| (v * m).clamp(0., 255.) as u8);
            for i in 0..s {
                for j in 0..s {
                    o[(((u + half) * s + i) + ((v + half) * s + j) * w) as usize] = k;
                }
            }
        }
    }
    picture(name, w as usize, w as usize, &o);
}

/// Where the hero starts: x and z.
pub fn start(w: &World) -> [f64; 2] {
    let s = w.walk(|m| w.spawn(m, false));
    [s[0], s[1]]
}

/// Nearest of everything in twenty worlds.
#[test]
fn survey() {
    if dump().is_none() {
        return;
    }
    let lines = Mutex::new(vec![]);
    each(SEEDS.len(), |i| {
        let t = std::time::Instant::now();
        let w = world(SEEDS[i]);
        let [x, z] = start(&w);
        let spawned = t.elapsed().as_millis();
        let mut best = [9e9f64; 7];
        let (mut n, mut folk, mut kinds) = ([0; 4], [0; 6], [0; 6]);
        w.walk(|m| {
            let mut o = Col::DRY;
            w.column(m, x, z, &mut o);
            let far = |k: &mut f64, a: i32, b: i32| {
                let d = ((a as f64 - x).powi(2) + (b as f64 - z).powi(2)).sqrt();
                *k = k.min(d);
                d < 2800.
            };
            let c = w.spacing();
            for a in ((x - 3000.) as i32).div_euclid(c)..=((x + 3000.) as i32).div_euclid(c) {
                for b in ((z - 3000.) as i32).div_euclid(c)..=((z + 3000.) as i32).div_euclid(c) {
                    if let Some(s) = w.site(m, (a, b)) {
                        if far(&mut best[s.size as usize], s.x, s.z) {
                            n[s.size as usize] += 1;
                            folk[s.folk as usize] += 1;
                        }
                    }
                }
            }
            for (slot, size) in [(4, super::region::RUINS), (5, super::region::VAULTS[0]), (6, super::region::VAULTS[1])] {
                for a in ((x - 3000.) as i32).div_euclid(size)..=((x + 3000.) as i32).div_euclid(size) {
                    for b in ((z - 3000.) as i32).div_euclid(size)..=((z + 3000.) as i32).div_euclid(size) {
                        if slot == 4 {
                            if let Some(s) = w.ruin(m, (a, b)) {
                                far(&mut best[4], s.x, s.z);
                            }
                        } else if let Some(d) = w.den(m, slot - 2, (a, b)) {
                            if far(&mut best[slot as usize], d.x, d.z) {
                                kinds[d.kind as usize - Den::Catacomb as usize] += 1;
                            }
                        }
                    }
                }
            }
        });
        lines.lock().unwrap().push((i, format!("{:>7} start {x:>5} {z:>5} {spawned:>5} ms, all {:>5} ms | nearest hamlet {:.0} village {:.0} town {:.0} large {:.0} ruin {:.0} dungeon {:.0} bunker {:.0} | sizes {n:?} folk {folk:?} deep {kinds:?}", SEEDS[i], t.elapsed().as_millis(), best[0], best[1], best[2], best[3], best[4], best[5], best[6])));
    });
    let mut l = lines.into_inner().unwrap();
    l.sort();
    let goals = [(1, 600.), (2, 1400.), (3, 2800.), (4, 1500.), (5, 1200.), (6, 2200.)];
    let _ = goals;
    l.iter().for_each(|q| println!("{}", q.1));
}
#[allow(dead_code)]
pub fn plan_of(w: &World, t: i32, k: (i32, i32)) -> Option<Arc<Plan>> {
    w.walk(|m| w.plan(m, t, k))
}

/// A field of buildings on flat ground, for looking at them: every people from top to bottom.
#[test]
fn houses() {
    if dump().is_none() {
        return;
    }
    let f = Facts::read(&std::fs::read(dump().unwrap().join("facts.bin")).unwrap());
    let c = Colors::read();
    for folk in 0..6 {
        let mut p = Piece { c: HashMap::new() };
        let a = super::arch::Arch { f: &f, folk, dye: [2 + folk, 8] };
        let mut n = 0;
        let mut bad = 0;
        let mut show = |h: crate::build::houses::House, name: &str| {
            let (x, z) = ((n % 7) * 28 + 20, (n / 7) * 28 + 26);
            n += 1;
            if !h.sound || h.beds.is_empty() {
                bad += 1;
                println!("folk {folk} {name}: sound {} beds {} work {:?} rooms {}", h.sound, h.beds.len(), h.work, h.rooms);
            }
            for q in &h.b.cells {
                p.put(x + q[0], 20 + q[1], z + q[2], q[3]);
            }
        };
        for i in 0..10 {
            show(a.home(100 + i as i64 * 7, i), &format!("home {i}"));
        }
        for (i, j) in Job::ALL.into_iter().enumerate() {
            if !matches!(j, Job::Elder | Job::Guard | Job::Innkeeper | Job::Villager | Job::Ruler) {
                show(a.shop(500 + i as i64 * 13, j, i), &format!("{j:?}"));
            }
        }
        println!("folk {folk}: {n} buildings, {bad} bad");
        assert_eq!(bad, 0);
        view(&p, &f, &c, &format!("houses{folk}.ppm"), [100, 100], 100, [17, 50], 8, env("TURN", 0), true);
    }
}
impl Piece {
    pub fn put(&mut self, x: i32, y: i32, z: i32, v: i32) {
        let c = self.c.entry((x >> 5, z >> 5)).or_insert_with(|| Chunk::new());
        c.t[(y + H * ((x & 31) + 32 * (z & 31))) as usize] = v as u16;
    }
}

/// Air from outside must not get to a bed while doors are shut: where it does, a roof or a wall has a hole.
#[test]
fn tight() {
    if dump().is_none() {
        return;
    }
    use super::civic::Civic::*;
    let f = Facts::read(&std::fs::read(dump().unwrap().join("facts.bin")).unwrap());
    let (mut all, mut open) = (0, 0);
    // barns, watchtowers, domes and cloisters are open on purpose
    let meant = ["Farmer", "Stargazer", "public 6 ", "public 11 ", "public 12 "];
    let mut look = |h: crate::build::houses::House, name: String| {
        if h.beds.is_empty() || env("EVERY", 0) == 0 && meant.iter().any(|q| name.contains(q)) {
            return;
        }
        all += 1;
        let shut: std::collections::HashSet<[i32; 3]> = h.b.cells.iter().filter(|q| q[3] != AIR && !f.prop(q[3]) && !matches!(f.k(q[3]), K_AIR | K_PLANT) && q[3] & 255 != LADDER).map(|q| [q[0], q[1], q[2]]).collect();
        let lo: Vec<i32> = (0..3).map(|i| h.b.cells.iter().map(|q| q[i]).min().unwrap() - 1).collect();
        let hi: Vec<i32> = (0..3).map(|i| h.b.cells.iter().map(|q| q[i]).max().unwrap() + 1).collect();
        let (mut seen, mut next) = (std::collections::HashMap::new(), vec![[lo[0], hi[1], lo[2]]]);
        seen.insert(next[0], next[0]);
        while let Some(c) = next.pop() {
            for [x, y, z] in [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]] {
                let q = [c[0] + x, c[1] + y, c[2] + z];
                if (0..3).all(|i| q[i] >= lo[i].max(if i == 1 { 0 } else { -999 }) && q[i] <= hi[i]) && !shut.contains(&q) && !seen.contains_key(&q) {
                    seen.insert(q, c);
                    next.push(q);
                }
            }
        }
        if let Some(b) = h.beds.iter().find(|b| seen.contains_key(&[b[0], b[1] + 1, b[2]])) {
            open += 1;
            if open <= env("LIST", 8) {
                // the way out, until nothing is overhead
                let roof = |c: &[i32; 3]| (c[1] + 1..=hi[1]).any(|y| shut.contains(&[c[0], y, c[2]]));
                let mut way = vec![[b[0], b[1] + 1, b[2]]];
                while let Some(&c) = way.last().filter(|c| roof(c) && way.len() < 200) {
                    way.push(seen[&c]);
                }
                println!("{name}: bed {b:?} has air from outside by {:?}", &way[way.len().max(5) - 5..]);
            }
        }
    };
    for folk in 0..6 {
        let a = super::arch::Arch { f: &f, folk, dye: [2 + folk, 8] };
        for i in 0..env("PER", 200) {
            look(a.home(100 + i as i64 * 7, i as usize), format!("folk {folk} home {i}"));
        }
        for n in 0..env("PER", 200) / 20 {
            for (i, j) in Job::ALL.into_iter().enumerate() {
                if !matches!(j, Job::Elder | Job::Guard | Job::Innkeeper | Job::Villager | Job::Ruler) {
                    look(a.shop(500 + i as i64 * 13 + n as i64 * 1000, j, i + n as usize), format!("folk {folk} {j:?} {n}"));
                }
            }
            for k in [Great, Second, Guild, Hall, Manor, Inn, Watch, Shrine, Exchange, Granary, Archive, Baths, Infirmary] {
                look(a.civic(40 + n as i64 * 77, k), format!("folk {folk} public {} number {n}", k as i32));
            }
        }
    }
    println!("{open} of {all} buildings with beds are open to the sky");
    assert_eq!(open, 0);
}

/// The same for public buildings and landmarks.
#[test]
fn landmarks() {
    if dump().is_none() {
        return;
    }
    use super::civic::Civic::{self, *};
    let f = Facts::read(&std::fs::read(dump().unwrap().join("facts.bin")).unwrap());
    let c = Colors::read();
    let l: [Civic; 13] = [Great, Second, Guild, Hall, Manor, Inn, Watch, Shrine, Exchange, Granary, Archive, Baths, Infirmary];
    for folk in 0..6 {
        let mut p = Piece { c: HashMap::new() };
        let a = super::arch::Arch { f: &f, folk, dye: [2 + folk, 8] };
        for (n, &kind) in l.iter().enumerate() {
            let n = n as i32;
            let h = a.civic(40 + n as i64, kind);
            let (x, z) = (if n < 5 { n * 42 + 24 } else { (n - 5) % 7 * 30 + 16 }, if n < 5 { 46 } else { 82 + (n - 5) / 7 * 34 });
            let top = h.b.cells.iter().map(|q| q[1]).max().unwrap();
            assert!(h.sound, "folk {folk} {kind:?}: not everything can be reached");
            println!("folk {folk} {kind:?}: {} beds {} work {} rooms {} height {top} area {}x{}", if h.sound { "sound" } else { "BAD" }, h.beds.len(), h.work.is_some(), h.rooms, h.x1 - h.x0 + 1, h.z1 - h.z0 + 1);
            for q in &h.b.cells {
                p.put(x + q[0], 20 + q[1], z + q[2], q[3]);
            }
        }
        view(&p, &f, &c, &format!("marks{folk}.ppm"), [105, 75], 105, [17, 66], 7, env("TURN", 0), true);
    }
}

/// Plans of the settlements around the start of each seed: how many buildings they really have.
#[test]
fn towns() {
    if dump().is_none() {
        return;
    }
    let n = env("SEEDS", 20) as usize;
    let far = env("FAR", 1500) as f64;
    let lines = Mutex::new(vec![]);
    each(n, |i| {
        let w = world(SEEDS[i]);
        let [x, z] = start(&w);
        let c = w.spacing();
        for a in ((x - far) as i32).div_euclid(c)..=((x + far) as i32).div_euclid(c) {
            for b in ((z - far) as i32).div_euclid(c)..=((z + far) as i32).div_euclid(c) {
                let Some(s) = w.walk(|m| w.site(m, (a, b))) else { continue };
                let t = std::time::Instant::now();
                let Some(p) = plan_of(&w, 0, (a, b)) else { continue };
                let ms = t.elapsed().as_millis();
                let crate::build::plan::About::Town(o) = &p.about else { continue };
                let r = o.realm.as_ref().unwrap();
                let [lo, hi] = super::region::COUNT[s.size as usize];
                let bad: Vec<String> = o.lots.iter().filter(|l| l.p.rooms > 0 && !l.p.sound).map(|l| format!("{:?}", l.p.job)).collect();
                let idle = p.folk.iter().filter(|f| f[4] < 0 && f[7] != Job::Child as i32 && f[7] != Job::Guard as i32).count();
                let ok = r.buildings as usize >= lo && r.buildings as usize <= hi;
                lines.lock().unwrap().push((s.size, format!("{} size {} folk {} at {} {}: {} buildings, {} rooms, {} people, {idle} idle, {} stalls, {} traders, gates {}, unsound {bad:?}, {ms} ms, {} cells{}", SEEDS[i], s.size, s.folk, s.x, s.z, r.buildings, r.rooms, p.folk.len(), o.lots.iter().filter(|l| l.p.rooms == 0 && l.p.work.is_some()).count(), p.folk.iter().filter(|f| f[7] == Job::Merchant as i32).count(), o.ward.as_ref().map_or(-1, |w| w.gates.len() as i32), p.cells.len(), if ok { "" } else { " WRONG" })));
            }
        }
    });
    let mut l = lines.into_inner().unwrap();
    l.sort();
    for t in 0..4 {
        let all = l.iter().filter(|q| q.0 == t).count();
        println!("size {t}: {all}, wrong {}", l.iter().filter(|q| q.0 == t && q.1.ends_with("WRONG")).count());
    }
    l.iter().filter(|q| env("ALL", 0) != 0 || q.1.ends_with("WRONG") || !q.1.contains("unsound []") || q.0 == 3).for_each(|q| println!("{}", q.1));
    let bad = l.iter().filter(|q| q.1.ends_with("WRONG") || !q.1.contains("unsound []")).count();
    println!("{bad} of {} settlements have too few buildings or one that is not whole", l.len());
}

/// Pictures of a settlement: SEED, TX, TZ (a place in it), HALF, LEAVES.
#[test]
fn town_picture() {
    if dump().is_none() {
        return;
    }
    let w = world(env("SEED", 1));
    let (f, c, r) = (Facts::read(&std::fs::read(dump().unwrap().join("facts.bin")).unwrap()), Colors::read(), rules());
    let (tx, tz, half) = (env("TX", 0), env("TZ", 0), env("HALF", 60));
    let t = std::time::Instant::now();
    let p = Piece::make(&w, &r, tx - half, tz - half, tx + half, tz + half);
    println!("{} chunks in {} ms", p.c.len(), t.elapsed().as_millis());
    let mut y = 0;
    for k in 0..25 {
        y += (0..H).rev().find(|&y| f.full(p.get(tx + (k % 5 - 2) * half / 3, y, tz + (k / 5 - 2) * half / 3))).unwrap_or(0) / 25;
    }
    let leaves = env("LEAVES", 0) != 0;
    let name = std::env::var("NAME").unwrap_or("town".into());
    above(&p, &f, &c, &format!("{name}-top.ppm"), [tx, tz], half, None, env("SCALE", 3), leaves);
    view(&p, &f, &c, &format!("{name}-side.ppm"), [tx, tz], half, [y - 24, y + 60], env("SCALE", 3) + 1, env("TURN", 0), leaves);
}

/// Everybody in a settlement goes to work, to the square and home again on the way the game itself would find, over real chunks.
/// SIZES: which sizes (as digits), PER: how many of each, SEEDS.
#[test]
fn walks() {
    if dump().is_none() {
        return;
    }
    let sizes = std::env::var("SIZES").unwrap_or("0123".into());
    let mut all: Vec<(i32, usize, (i32, i32))> = vec![];
    // ONLY=seed:x:z,... walks these places alone
    let only: Option<Vec<Vec<i32>>> = std::env::var("ONLY").ok().map(|o| o.split(',').map(|q| q.split(':').map(|v| v.parse().unwrap()).collect()).collect());
    for i in 0..env("SEEDS", 6) as usize {
        if only.as_ref().is_some_and(|l| l.iter().all(|o| o[0] != SEEDS[i])) {
            continue;
        }
        let w = world(SEEDS[i]);
        let [x, z] = start(&w);
        let c = w.spacing();
        for a in ((x - 1500.) as i32).div_euclid(c)..=((x + 1500.) as i32).div_euclid(c) {
            for b in ((z - 1500.) as i32).div_euclid(c)..=((z + 1500.) as i32).div_euclid(c) {
                if let Some(s) = w.walk(|m| w.site(m, (a, b)))
                    && only.as_ref().is_none_or(|l| l.iter().any(|o| o[0] == SEEDS[i] && (o[1] - s.x).abs() < 9 && (o[2] - s.z).abs() < 9))
                {
                    all.push((s.size, i, (a, b)));
                }
            }
        }
    }
    let per = env("PER", 4) as usize;
    let mut pick = vec![];
    for t in 0..4 {
        if sizes.contains(&t.to_string()) {
            let l: Vec<_> = all.iter().filter(|q| q.0 == t).collect();
            pick.extend((0..per.min(l.len())).map(|k| *l[k * l.len() / per.min(l.len())]));
        }
    }
    let total = Mutex::new([0usize; 4]);
    for (t, i, k) in pick {
        let w = std::sync::Arc::new(world(SEEDS[i]));
        let r = std::sync::Arc::new(rules());
        let p = plan_of(&w, 0, k).unwrap();
        let crate::build::plan::About::Town(o) = &p.about else { panic!() };
        let rad = o.site.radius as i32 + 40;
        let mut s = crate::stream::Stream::new(1);
        s.open(w.clone());
        s.look(r.clone(), false);
        let q = Piece::of(&w, &r, o.site.x - rad, o.site.z - rad, o.site.x + rad, o.site.z + rad, false);
        for mut c in q.c.into_values() {
            s.s.put(&mut c);
        }
        let gates: Vec<[i32; 3]> = o.ward.iter().flat_map(|w| &w.gates).flat_map(|g| g.bars.iter().map(|b| [b[0], b[1], b[2]])).collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let bad = Mutex::new(vec![]);
        std::thread::scope(|e| {
            for _ in 0..env("THREADS", 8) {
                e.spawn(|| {
                    let l = crate::body::Land::new(&s.s).unwrap();
                    let go = |a: [f64; 3], b: [f64; 3]| crate::route::find(&l, a, b, &gates).is_some_and(|w| w.last().is_some_and(|q| (q[0] - b[0]).abs() < 1.6 && (q[2] - b[2]).abs() < 1.6 && (q[1] - b[1]).abs() < 1.8));
                    loop {
                        let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(f) = p.folk.get(n) else { break };
                        let at = |i: usize| [f[i] as f64 + 0.5, f[i + 1] as f64, f[i + 2] as f64 + 0.5];
                        let bed = at(0);
                        let far = |q: &[f64; 3]| (q[0] - bed[0]).abs().max((q[2] - bed[2]).abs());
                        let square = *o.spots.iter().min_by(|a, b| far(a).total_cmp(&far(b))).unwrap();
                        let mut why = String::new();
                        if f[4] >= 0 {
                            why += if go(bed, at(3)) { "" } else { " bed-work" };
                            why += if go(at(3), bed) { "" } else { " work-bed" };
                        }
                        why += if go(bed, square) { "" } else { " bed-square" };
                        why += if go(square, bed) { "" } else { " square-bed" };
                        let heart = o.spots[0];
                        if t < 3 && !go(bed, heart) {
                            why += " bed-heart";
                        }
                        if !why.is_empty() {
                            bad.lock().unwrap().push(format!("  {:?} bed {:?} work {:?}:{why}", Job::ALL[f[7] as usize], &f[..3], &f[3..6]));
                        }
                    }
                });
            }
        });
        let bad = bad.into_inner().unwrap();
        let mut n = total.lock().unwrap();
        n[t as usize] += p.folk.len();
        println!("seed {} size {t} folk {} at {} {}: {} people, {} with a way that is blocked", SEEDS[i], o.site.folk, o.site.x, o.site.z, p.folk.len(), bad.len());
        bad.iter().take(env("SHOW", 6) as usize).for_each(|b| println!("{b}"));
        s.close();
    }
}
/// Where somebody would stand.
pub fn ground(l: &crate::body::Land, x: i32, z: i32) -> f64 {
    let mut y = 200.;
    while y > 2. && !l.solid(x as f64 + 0.5, y, z as f64 + 0.5) {
        y -= 0.25;
    }
    y + 0.25
}

/// Floors of real chunks as letters: SEED, TX, TY, TZ, HALF.
#[test]
fn floor_plan() {
    if dump().is_none() || std::env::var("TY").is_err() {
        return;
    }
    let w = world(env("SEED", 1));
    let r = rules();
    let (x, y, z, h) = (env("TX", 0), env("TY", 0), env("TZ", 0), env("HALF", 12));
    let q = Piece::of(&w, &r, x - h, z - h, x + h, z + h, false);
    let names = std::fs::read_to_string(dump().unwrap().join("colors.txt")).unwrap();
    let mut seen = std::collections::BTreeMap::new();
    for y in [y - 1, y, y + 1] {
        println!("y {y}, z {} down to {}", z - h, z + h);
        for c in z - h..=z + h {
            let l: Vec<String> = (x - h..=x + h).map(|a| {
                let v = q.get(a, y, c);
                let k = &q.c[&(a >> 5, c >> 5)];
                let d = k.d[(y + H * ((a & 31) + 32 * (c & 31))) as usize];
                *seen.entry(v & 255).or_insert(0) += 1;
                if a == x && c == z { format!("[{:02x}]", v & 255) } else if v == 0 && d <= 0 { "  . ".into() } else { format!("{:02x}{} ", v & 255, if v >> 8 != 0 { "'" } else if d > 0 { "+" } else { " " }) }
            }).collect();
            println!("{c:6} {}", l.concat());
        }
    }
    for k in seen.keys() {
        println!("{k:02x} {}", names.lines().nth(*k as usize).unwrap_or(""));
    }
}

/// Everything whose parts lie at a place: SEED, TX, TY, TZ.
#[test]
fn what_stands() {
    if dump().is_none() || std::env::var("TY").is_err() {
        return;
    }
    let w = world(env("SEED", 1));
    let (x, y, z) = (env("TX", 0), env("TY", 0), env("TZ", 0));
    w.walk(|m| {
        for t in 0..16 {
            let c = if t == 0 { w.spacing() } else { crate::build::sites::CELLS[t as usize] };
            for i in (x - 500).div_euclid(c)..=(x + 500).div_euclid(c) {
                for j in (z - 500).div_euclid(c)..=(z + 500).div_euclid(c) {
                    let Some(p) = w.plan(m, t, (i, j)) else { continue };
                    let n = p.cells.iter().filter(|q| (q[0] - x).abs() < 6 && (q[1] - y).abs() < 6 && (q[2] - z).abs() < 6).count();
                    if env("LIST", 0) != 0 { p.cells.iter().filter(|q| (q[0] - x).abs() <= env("LIST", 0) && (q[1] - y).abs() < 6 && (q[2] - z).abs() <= env("LIST", 0)).for_each(|q| println!("  kind {t} {:?} id {} shape {}", q, q[3] & 255, q[3] >> 8 & 127)); }
                    let v = p.vol.as_ref().is_some_and(|v| (v.x0..v.x0 + v.w).contains(&x) && (v.z0..v.z0 + v.d).contains(&z) && (v.y0..v.y0 + v.h).contains(&y));
                    if n > 0 || v {
                        println!("kind {t} at {:?} look {}: {n} cells, box {v}", p.at, p.look);
                        println!("  own {:?}", p.cells.iter().filter(|q| q[0] == x && q[2] == z && (q[1] - y).abs() < 4).collect::<Vec<_>>());
                    }
                }
            }
        }
    });
}

/// Heights somebody can stand on, as steps above TY: SEED, TX, TY, TZ, HALF.
#[test]
fn heights() {
    if dump().is_none() || std::env::var("TY").is_err() {
        return;
    }
    let w = std::sync::Arc::new(world(env("SEED", 1)));
    let r = std::sync::Arc::new(rules());
    let (x, y, z, h) = (env("TX", 0), env("TY", 0), env("TZ", 0), env("HALF", 12));
    let mut s = crate::stream::Stream::new(1);
    s.open(w.clone());
    s.look(r.clone(), false);
    for mut c in Piece::of(&w, &r, x - h, z - h, x + h, z + h, false).c.into_values() {
        s.s.put(&mut c);
    }
    {
        let l = crate::body::Land::new(&s.s).unwrap();
        for c in z - h..=z + h {
            let row: Vec<String> = (x - h..=x + h).map(|a| {
                let mut q = y as f64 + 1.6;
                while q > y as f64 - 5. && !l.solid(a as f64 + 0.5, q, c as f64 + 0.5) {
                    q -= 0.05;
                }
                if q > y as f64 + 1.55 { "  ## ".into() } else { format!("{}{:4.1}", if a == x && c == z { ">" } else { " " }, q - y as f64) }
            }).collect();
            println!("{c:6} {}", row.concat());
        }
    }
    s.close();
}

/// The way from A to B (x,y,z each), as the game would walk it.
#[test]
fn one_way() {
    let get = |n: &str| std::env::var(n).ok().map(|s| { let v: Vec<f64> = s.split(',').map(|v| v.parse().unwrap()).collect(); [v[0] + 0.5, v[1], v[2] + 0.5] });
    let (Some(a), Some(b), true) = (get("A"), get("B"), dump().is_some()) else { return };
    let w = std::sync::Arc::new(world(env("SEED", 1)));
    let r = std::sync::Arc::new(rules());
    let mut s = crate::stream::Stream::new(1);
    s.open(w.clone());
    s.look(r.clone(), false);
    let f = |v: f64, d: i32| v as i32 + d;
    for mut c in Piece::of(&w, &r, f(a[0].min(b[0]), -70), f(a[2].min(b[2]), -70), f(a[0].max(b[0]), 70), f(a[2].max(b[2]), 70), false).c.into_values() {
        s.s.put(&mut c);
    }
    {
        let l = crate::body::Land::new(&s.s).unwrap();
        println!("{:?}", crate::route::find(&l, a, b, &[]).map(|w| w.iter().map(|q| [q[0].floor(), (q[1] * 10.).round() / 10., q[2].floor()]).collect::<Vec<_>>()));
    }
    s.close();
}

/// Furnishings one can be in but not walk through: kit.rs has to know them.
#[test]
fn furnishings() {
    if dump().is_none() {
        return;
    }
    let (f, r) = (Facts::read(&std::fs::read(dump().unwrap().join("facts.bin")).unwrap()), rules());
    let mut l = vec![];
    for id in 1..256 {
        if f.prop(id) && !f.solid(id) {
            let b: &[_] = &r.bumps[r.bump[id as usize] as usize];
            if b.iter().any(|b| (0.05..0.95).contains(&b[1]) && b[4] > 0.21 || b[0] < 0.5 && b[3] > 0.5 && b[2] < 0.5 && b[5] > 0.5 && b[4] > 0.21) {
                l.push(id);
            }
        }
    }
    println!("walls for walkers: {l:?}");
}

/// Every lattice in every position, on real ground: does it fit, can it be finished?
#[test]
fn lattices() {
    if dump().is_none() {
        return;
    }
    use crate::build::ids::Den as D;
    let only = std::env::var("FAMILY").unwrap_or_default();
    for seed in [1, 42] {
        let w = world(seed);
        w.walk(|m| {
            let mut sites = vec![];
            for i in -2..=2 {
                for j in -2..=2 {
                    sites.extend(w.den(m, 1, (i, j)).filter(|_| sites.len() < 3));
                }
            }
            for kind in [D::Catacomb, D::Abbey, D::Mint, D::Refuge, D::Ember, D::Signal] {
                if !only.is_empty() && format!("{kind:?}") != only {
                    continue;
                }
                let mut why: std::collections::BTreeMap<String, i32> = Default::default();
                let (mut ok, mut all) = (0, 0);
                for s in &sites {
                    for n in 0..16 {
                        let mut q = (**s).clone();
                        q.kind = kind;
                        q.seed ^= n * 7919;
                        all += 1;
                        let mut g = Gen::new(&w, m);
                        match g.vault_as(&Arc::new(q), n as usize & 1, n >> 1 & 1 == 1, n >> 2) {
                            Ok(p) => {
                                ok += 1;
                                if let crate::build::plan::About::Vault(v) = &p.about && n < 2 {
                                    println!("{kind:?} graph {}: {} rooms, {} acts, way {}, {} states, {} dwellers, {} cells", v.graph, v.rooms(), v.acts.len(), v.way.len(), v.states, v.dungeon.dwellers.len(), v.cells.len());
                                }
                            },
                            Err(e) => *why.entry(format!("graph {}: {e}", n & 1)).or_default() += 1,
                        }
                    }
                }
                println!("{kind:?}: {ok} of {all}");
                for (e, n) in why {
                    println!("   {n} x {e}");
                }
            }
        });
    }
}

/// Walks through one deep place in its real chunks and lists what is wrong with it.
fn deep_walk(name: &str, seed: i32, t: i32, k: (i32, i32)) -> Option<(Arc<Plan>, Vec<String>)> {
    let w = Arc::new(world(seed));
    let r = Arc::new(rules());
    let Some(p) = plan_of(&w, t, k) else {
        println!("{name} seed {} {k:?}: NOTHING STANDS THERE", seed);
        return None;
    };
    let crate::build::plan::About::Vault(v) = &p.about else { return None };
    let mut s = crate::stream::Stream::new(1);
    s.open(w.clone());
    s.look(r.clone(), false);
    let e = p.reach;
    let mut q = Piece::of(&w, &r, e[0] - 8, e[2] - 8, e[1] + 8, e[3] + 8, false);
    for c in q.c.values_mut() {
        s.s.put(c);
    }
    // what else is down there
    for (t, c) in crate::build::sites::CELLS.iter().enumerate() {
        let c = if t == 0 { w.spacing() } else { *c };
        for a in (p.at[0] - 300).div_euclid(c)..=(p.at[0] + 300).div_euclid(c) {
            for b in (p.at[2] - 300).div_euclid(c)..=(p.at[2] + 300).div_euclid(c) {
                let Some(o) = plan_of(&w, t as i32, (a, b)) else { continue };
                let (r, q) = (o.reach, p.reach);
                if o.at != p.at && r[0] < q[1] && q[0] < r[1] && r[2] < q[3] && q[2] < r[3] && t < 13 && t > 0 && (t < 1 || t > 3) {
                    println!("      {name} shares ground with plan {t} at {:?}, {} away", o.at, (((o.at[0] - p.at[0]).pow(2) + (o.at[2] - p.at[2]).pow(2)) as f64).sqrt() as i32);
                }
            }
        }
    }
    let mut state = v.puzzle.start();
    let mut out = vec![];
    let show = |q: &mut Piece, state: &[u8]| {
        let mut hit = std::collections::HashSet::new();
        for c in v.show(state) {
            if q.get(c.at[0], c.at[1], c.at[2]) != c.v {
                q.put(c.at[0], c.at[1], c.at[2], c.v);
                hit.insert((c.at[0] >> 5, c.at[2] >> 5));
            }
        }
        for k in hit {
            s.s.put(q.c.get_mut(&k).unwrap());
        }
    };
    let mid = |p: [i32; 3]| [p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5];
    let go = |a: [i32; 3], b: [i32; 3]| {
        let l = crate::body::Land::new(&s.s).unwrap();
        let (a, b) = (mid(a), mid(b));
        crate::route::find(&l, a, b, &[]).is_some_and(|w| w.last().is_some_and(|q| (q[0] - b[0]).abs() < 1.6 && (q[2] - b[2]).abs() < 1.6 && (q[1] - b[1]).abs() < 1.8))
    };
    // room by room, as somebody walks who looks around first
    let hall = |p: [i32; 3]| v.halls.iter().position(|h| !h.well && (h.x - p[0]).abs() <= h.hx && (h.z - p[2]).abs() <= h.hz && p[1] >= h.y - 5 && p[1] < h.y + h.h && h.name != "cloister").or_else(|| v.halls.iter().position(|h| h.name == "cloister" && p[1] == h.y && (h.x - p[0]).abs() <= h.hx && (h.z - p[2]).abs() <= h.hz)).unwrap_or(if v.exit == Some(p) { v.halls.iter().position(|h| h.name == "out").unwrap() } else { 0 });
    let go = |a: [i32; 3], b: [i32; 3], state: &[u8]| {
        let (from, to) = (hall(a), hall(b));
        let mut by = vec![None; v.halls.len()];
        let mut todo = std::collections::VecDeque::from([from]);
        while let Some(i) = todo.pop_front() {
            for (k, t) in v.ties.iter().enumerate() {
                if (t.0 == i || t.1 == i) && v.puzzle.open(state, t.2) && by[t.0 + t.1 - i].is_none() && t.0 + t.1 - i != from {
                    by[t.0 + t.1 - i] = Some(k);
                    todo.push_back(t.0 + t.1 - i);
                }
            }
        }
        let mut l = vec![b];
        let mut i = to;
        while i != from {
            let Some(k) = by[i] else { return false };
            let d = v.doors[k];
            let (near, other) = if v.ties[k].0 == i { (d[0], d[1]) } else { (d[1], d[0]) };
            l.extend([near, other]);
            i = v.ties[k].0 + v.ties[k].1 - i;
            let mut q = v.halls[i].rests.clone();
            if i == from && b != a {
                q.clear();
            }
            if other[1] < v.halls[i].up - 3 {
                q.reverse();
            }
            l.extend(q);
        }
        if from == 0 || v.halls[from].well {
            let mut q = v.halls[from].rests.clone();
            if l.last().unwrap()[1] < v.halls[from].up - 3 {
                q.reverse();
            }
            l.extend(q);
        }
        if to == 0 || v.halls[to].well {
            let mut q = v.halls[to].rests.clone();
            if b[1] < v.halls[to].up - 3 {
                q.reverse();
            }
            l.splice(1..1, q);
        }
        l.push(a);
        l.reverse();
        l.windows(2).all(|w| w[0] == w[1] || go(w[0], w[1]) || { println!("      {name} {} breaks from {:?} to {:?}", w[0].len(), w[0], w[1]); false })
    };
    let d = &v.dungeon;
    let door = d.marks[3].unwrap();
    let beside = |q: &Piece, p: [i32; 3]| [[1, 0], [-1, 0], [0, 1], [0, -1]].map(|s| [p[0] + s[0], p[1], p[2] + s[1]]).into_iter().find(|c| q.get(c[0], c[1], c[2]) == 0).unwrap_or(p);
    let chest = beside(&q, d.marks[2].unwrap());
    if go(door, chest, &state) {
        out.push("the goal is open from the start".into());
    }
    let mut at = door;
    for a in &v.way {
        if !go(at, a.stand, &state) {
            out.push(format!("{:?} in {} cannot be reached from {at:?}", a.what, v.halls[a.room].name));
        }
        state = v.puzzle.act(&state, a.what).state;
        show(&mut q, &state);
        at = a.stand;
    }
    if !v.puzzle.done(&state) {
        out.push("not done".into());
    }
    if !go(at, chest, &state) {
        out.push(format!("no way to the goal from {at:?} to {chest:?}"));
    }
    if let Some(e) = v.exit {
        if !go(chest, e, &state) {
            out.push(format!("no way out from {chest:?} to {e:?}"));
        }
    } else if let Some(a) = v.acts.iter().find(|a| a.what == super::puzzle::Do::Back) {
        if !go(chest, a.stand, &state) {
            out.push("no way to the lever of the shortcut".into());
        }
        state = v.puzzle.act(&state, a.what).state;
        show(&mut q, &state);
    }
    if !go(chest, door, &state) {
        out.push("no way back".into());
    }
    if let Some(a) = v.acts.iter().find(|a| a.what == super::puzzle::Do::Weight) {
        state = v.puzzle.act(&state, a.what).state;
        show(&mut q, &state);
    }
    for h in v.halls.iter().filter(|h| !h.well && h.name != "east_floor") {
        let c = (0..60).map(|k| [h.x + (k % 7) - 3, h.y - if h.name == "west_floor" { 5 } else { 0 }, h.z + k / 7 - 3]).find(|c| (0..2).all(|y| q.get(c[0], c[1] + y, c[2]) == 0) && q.get(c[0], c[1] - 1, c[2]) != 0);
        match c {
            None => out.push(format!("{} has no free floor", h.name)),
            Some(c) => if !go(at, c, &state) { out.push(format!("{} {c:?} cannot be reached", h.name)) },
        }
    }
    for a in &v.acts {
        if !go(at, a.stand, &state) && !matches!(a.what, super::puzzle::Do::Die) {
            out.push(format!("{:?} in {} {:?} is out of reach", a.what, v.halls[a.room].name, a.stand));
        }
    }
    for c in &d.dwellers {
        if q.get(c.at[0].floor() as i32, c.at[1] as i32, c.at[2].floor() as i32) != 0 {
            out.push(format!("a dweller stands in a block at {:?}", c.at));
        }
    }
    println!("{name} seed {} at {} {} {} graph {}: {} rooms, {} uses, {}", seed, p.at[0], p.at[1], p.at[2], v.graph, v.rooms(), v.way.len(), if out.is_empty() { "walked".into() } else { format!("{} PROBLEMS\n    {}", out.len(), out[..out.len().min(8)].join("\n    ")) });
    s.close();
    drop(q);
    Some((p.clone(), out))
}

/// Walks through deep places as they lie in real chunks, uses what the solver used, and looks whether every room can be reached.
/// FAMILY, PER: how many of each family, SEEDS.
#[test]
fn delves() {
    if dump().is_none() {
        return;
    }
    let only = std::env::var("FAMILY").unwrap_or_default();
    let per = env("PER", 2) as usize;
    let found: Mutex<Vec<(String, usize, i32, (i32, i32))>> = Mutex::new(vec![]);
    each(env("SEEDS", 6) as usize, |i| {
        let w = world(SEEDS[i]);
        for (t, kind) in [(11, 3), (12, 4)] {
            for a in -2..=1 {
                for b in -2..=1 {
                    if let Some(s) = w.walk(|m| w.den(m, kind, (a, b))) {
                        found.lock().unwrap().push((format!("{:?}", s.kind), i, t, (a, b)));
                    }
                }
            }
        }
    });
    let mut l = found.into_inner().unwrap();
    l.sort();
    let mut had: HashMap<String, usize> = HashMap::new();
    l.retain(|q| {
        let n = had.entry(q.0.clone()).or_default();
        *n += 1;
        *n <= per && (only.is_empty() || only == q.0)
    });
    println!("found {had:?}");
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|e| {
        for _ in 0..env("THREADS", 6) {
            e.spawn(|| {
                loop {
                    let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some((name, i, t, k)) = l.get(n) else { break };
                    deep_walk(name, SEEDS[*i], *t, *k);
                }
            });
        }
    });
}

/// The decks of deep places from above, with the ceilings off, and what stands over them. FAMILY, GRAPH.
#[test]
fn vault_pictures() {
    if dump().is_none() {
        return;
    }
    use crate::build::ids::Den as D;
    let f = Facts::read(&std::fs::read(dump().unwrap().join("facts.bin")).unwrap());
    let c = Colors::read();
    let only = std::env::var("FAMILY").unwrap_or_default();
    let w = world(env("SEED", 1));
    let r = rules();
    w.walk(|m| {
        for kind in [D::Catacomb, D::Abbey, D::Mint, D::Refuge, D::Ember, D::Signal] {
            let name = format!("{kind:?}").to_lowercase();
            if !only.is_empty() && name != only {
                continue;
            }
            let mut hit = None;
            for a in -4..4 {
                for b in -4..4 {
                    for k in [3, 4] {
                        if hit.is_none() && let Some(s) = w.den(m, k, (a, b)).filter(|s| s.kind == kind) {
                            hit = Some((k + 8, (a, b), s));
                        }
                    }
                }
            }
            let Some((t, k, s)) = hit else { continue };
            let p = plan_of(&w, t, k).unwrap();
            let crate::build::plan::About::Vault(v) = &p.about else { continue };
            let e = p.reach;
            let q = Piece::of(&w, &r, e[0] - 4, e[2] - 4, e[1] + 4, e[3] + 4, false);
            let (cx, cz) = ((e[0] + e[1]) / 2, (e[2] + e[3]) / 2);
            let half = ((e[1] - e[0]).max(e[3] - e[2])) / 2 + 2;
            println!("{name} at {} {} {} graph {} middle {cx} {cz}", s.x, s.y, s.z, v.graph);
            view(&q, &f, &c, &format!("{name}-top.ppm"), [s.x, s.z], 26, [s.y - 6, s.y + 26], 12, env("TURN", 0), true);
            let mut levels: Vec<i32> = v.halls.iter().filter(|h| !h.well).map(|h| h.y).collect();
            levels.sort();
            levels.dedup();
            let mut decks: Vec<i32> = vec![];
            for y in levels {
                if decks.last().is_none_or(|d| y - d > 5) {
                    decks.push(y);
                }
            }
            for (n, y) in decks.iter().enumerate() {
                // only what belongs to the place
                let mut d = Piece { c: HashMap::new() };
                let vol = p.vol.as_ref().unwrap();
                for z in vol.z0..vol.z0 + vol.d {
                    for x in vol.x0..vol.x0 + vol.w {
                        for u in y - 6..=y + 3 {
                            let b = vol.get(x, u, z);
                            if b != crate::build::plan::NONE && (u < y + 3 || q.get(x, u, z) != 0) {
                                d.put(x, u, z, q.get(x, u, z));
                            }
                        }
                    }
                }
                view(&d, &f, &c, &format!("{name}-deck{n}.ppm"), [cx, cz], half, [y - 6, y + 3], 8, 0, true);
            }
        }
    });
}

/// Ruins around the start of each seed, on finished chunks: what still stands, and does the game's own navigation reach the prize?
/// Looks at one ruin in its real chunks: is everything there, and can it be reached?
fn ruin_walk(seed: i32, k: (i32, i32)) -> Option<(Arc<Plan>, bool)> {
    let w = Arc::new(world(seed));
    let r = Arc::new(rules());
    let p = plan_of(&w, super::region::RUIN, k)?;
    let crate::build::plan::About::Ruin(o) = &p.about else { return None };
    let (x, z, rad) = (o.site.x, o.site.z, 150);
    let mut s = crate::stream::Stream::new(1);
    s.open(w.clone());
    s.look(r.clone(), false);
    let piece = Piece::of(&w, &r, x - rad, z - rad, x + rad, z + rad, false);
    let chest = piece.get(o.prize[0], o.prize[1], o.prize[2]) & 255 == CHEST;
    let pages = piece.get(o.book[0], o.book[1], o.book[2]) & 255 == prop::LECTERN;
    for mut c in piece.c.into_values() {
        s.s.put(&mut c);
    }
    let mut why = String::new();
    {
        let l = crate::body::Land::new(&s.s).unwrap();
        let beside = |c: [i32; 3]| [[1, 0], [-1, 0], [0, 1], [0, -1]].map(|d| [(c[0] + d[0]) as f64 + 0.5, c[1] as f64, (c[2] + d[1]) as f64 + 0.5]);
        let way = |a: [f64; 3], b: [f64; 3]| crate::route::find(&l, a, b, &[]).filter(|w| w.last().is_some_and(|q| (q[0] - b[0]).abs() < 1.6 && (q[2] - b[2]).abs() < 1.6 && (q[1] - b[1]).abs() < 1.8));
        // the search has a limit. A way without a step over one block can be walked in both directions
        let go = |a: [f64; 3], b: [f64; 3]| way(a, b).is_some() || way(b, a).is_some_and(|w| w.windows(2).all(|q| (q[0][1] - q[1][1]).abs() < 1.05));
        let from = [o.start[0] as f64 + 0.5, o.start[1] as f64, o.start[2] as f64 + 0.5];
        if !beside(o.prize).iter().any(|b| go(from, *b)) { why += " start-prize"; }
        if !beside(o.prize).iter().any(|b| go(*b, from)) { why += " prize-start"; }
        if !beside(o.book).iter().any(|b| go(from, *b)) { why += " start-pages"; }
        // from outside, along what is left of the roads
        let open = (0..24).filter(|i| {
            let a = *i as f64 * 0.2618;
            let (ox, oz) = (x + (crate::exact::cos(a) * 128.) as i32, z + (crate::exact::sin(a) * 128.) as i32);
            let y = ground(&l, ox, oz);
            y > SEA as f64 && go([ox as f64 + 0.5, y, oz as f64 + 0.5], from)
        }).count();
        why = format!("{open} of 24 ways in{}{why}", if open < 3 { " BAD" } else { "" });
    }
    s.close();
    if why.contains("BAD") || why.contains("start") {
        println!("  from {:?} pages {:?}", o.start, o.book);
    }
    println!("{} seed {} at {x} {} {z}: {} of {} buildings stand, {} rooms, prize {:?}{}{}, {why}", super::ruin::EVENTS[o.site.size as usize], seed, o.site.y, o.buildings, o.planned, o.rooms, o.prize, if chest { "" } else { " NO CHEST" }, if pages { "" } else { " NO PAGES" });
    let fine = chest && pages && !why.contains("BAD") && !why.contains("start");
    Some((p.clone(), fine))
}

/// SEEDS, FAR, EVENT (one kind only), PER (how many of each are walked).
#[test]
fn ruins() {
    if dump().is_none() {
        return;
    }
    let far = env("FAR", 3000) as f64;
    let found = Mutex::new(vec![]);
    each(env("SEEDS", 20) as usize, |i| {
        let w = world(SEEDS[i]);
        let [x, z] = start(&w);
        let c = super::region::RUINS;
        for a in ((x - far) as i32).div_euclid(c)..=((x + far) as i32).div_euclid(c) {
            for b in ((z - far) as i32).div_euclid(c)..=((z + far) as i32).div_euclid(c) {
                let Some(s) = w.walk(|m| w.ruin(m, (a, b))) else { continue };
                let t = std::time::Instant::now();
                if env("EVENT", -1) >= 0 && env("EVENT", -1) != s.size {
                    continue;
                }
                let p = plan_of(&w, super::region::RUIN, (a, b));
                let ms = t.elapsed().as_millis();
                // a plan that could not follow the land became another kind of ruin
                let now = p.as_ref().map_or(-1, |p| if let crate::build::plan::About::Ruin(o) = &p.about { o.site.size } else { -1 });
                found.lock().unwrap().push((s.size, i, (a, b), ms, now == s.size, crate::exact::hypot(s.x as f64 - x, s.z as f64 - z)));
            }
        }
    });
    let mut l = found.into_inner().unwrap();
    l.sort_by(|a, b| (a.0, a.1, a.2).cmp(&(b.0, b.1, b.2)));
    for t in 0..3 {
        let n: Vec<_> = l.iter().filter(|q| q.0 == t).collect();
        let near = (0..20).filter(|&i| l.iter().any(|q| q.1 == i && q.4 && q.5 < 1500.)).count();
        println!("{}: {} sites, {} became another kind, slowest plan {} ms; seeds with any ruin in reach: {near}", super::ruin::EVENTS[t as usize], n.len(), n.iter().filter(|q| !q.4).count(), n.iter().map(|q| q.3).max().unwrap_or(0));
    }
    let (per, only) = (env("PER", 4) as usize, env("EVENT", -1));
    for t in 0..3 {
        if only >= 0 && only != t {
            continue;
        }
        let n: Vec<_> = l.iter().filter(|q| q.0 == t && q.4).collect();
        for q in (0..per.min(n.len())).map(|k| n[k * n.len() / per.min(n.len())]) {
            ruin_walk(SEEDS[q.1], q.2);
        }
    }
}

/// Trails around the start: how many there are, what they cost, and whether they can be walked from end to end and into the towns.
#[test]
fn trails() {
    if dump().is_none() {
        return;
    }
    let r = std::sync::Arc::new(rules());
    for i in env("FIRST", 0) as usize..env("SEEDS", 4) as usize {
        let w = std::sync::Arc::new(world(SEEDS[i]));
        let t = std::time::Instant::now();
        let s = w.walk(|m| w.spawn(m, false));
        let spawned = t.elapsed().as_millis();
        let c = w.spacing();
        let far = env("FAR", 1300) as f64;
        let cells: Vec<(i32, i32)> = ((s[0] - far) as i32).div_euclid(c).pipe(|a| (a..=((s[0] + far) as i32).div_euclid(c)).flat_map(|i| (((s[1] - far) as i32).div_euclid(c)..=((s[1] + far) as i32).div_euclid(c)).map(move |j| (i, j))).collect());
        let (mut pairs, mut lines, mut slow, mut sum) = (0, vec![], 0, 0);
        for &k in &cells {
            for d in 0..2 {
                if w.walk(|m| w.site(m, k)).is_none() {
                    continue;
                }
                pairs += 1;
                let t = std::time::Instant::now();
                let l = w.walk(|m| w.trail(m, k, d));
                let ms = t.elapsed().as_millis();
                (slow, sum) = (slow.max(ms), sum + ms);
                lines.extend(l.map(|l| (k, l)));
            }
        }
        let near = cells.iter().filter_map(|&k| w.walk(|m| w.site(m, k))).map(|q| (((q.x as f64 - s[0]).powi(2) + (q.z as f64 - s[1]).powi(2)).sqrt() as i32, q.size)).filter(|q| q.1 == 1).min();
        println!("seed {} start {:.0} {:.0} height {:.0} after {spawned} ms, next village {near:?}; {pairs} neighbours, {} trails, {sum} ms, slowest {slow}, points {:?}", w.style.seed, s[0], s[1], s[2], lines.len(), lines.iter().map(|l| l.1.points.len()).collect::<Vec<_>>());
        let first = plan_of(&w, 14, ((s[0] as i32).div_euclid(c), (s[1] as i32).div_euclid(c)));
        if let Some(crate::build::plan::About::Trail(t)) = first.as_ref().map(|p| &p.about) {
            for q in t.posts.iter().take(2) {
                println!("  post {:?}: {:?}", q.at, q.arrows.iter().map(|a| (a.way, a.kind, a.far)).collect::<Vec<_>>());
            }
        }
        for a in -1..=1 {
            for b in -1..=1 {
                let k = ((s[0] as i32).div_euclid(1060) + a, (s[1] as i32).div_euclid(1060) + b);
                if w.walk(|m| w.ruin(m, k)).is_some() {
                    match w.walk(|m| w.lost(m, k)) {
                        Some(l) => println!("  ruin {k:?} has a road of {} points", l.line.points.len()),
                        None => println!("  ruin {k:?} has no road"),
                    }
                }
            }
        }
        lines.retain(|l| l.1.points.len() > 8);
        let per = (env("PER", 3) as usize).min(lines.len());
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|e| {
            for _ in 0..env("THREADS", 8).min(3) {
                e.spawn(|| loop {
                    let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if n >= per {
                        break;
                    }
                    let (k, l) = &lines[n * lines.len() / per];
                    let mut st = crate::stream::Stream::new(1);
                    st.open(w.clone());
                    st.look(r.clone(), false);
                    let mut had = std::collections::HashSet::new();
                    for q in &l.points {
                        for (a, b) in [(-40, -40), (40, 40), (-40, 40), (40, -40), (0, 0)] {
                            had.insert(((q[0] as i32 + a) >> 5, (q[1] as i32 + b) >> 5));
                        }
                    }
                    for k in had {
                        for mut c in Piece::of(&w, &r, k.0 * 32, k.1 * 32, k.0 * 32 + 1, k.1 * 32 + 1, false).c.into_values() {
                            st.s.put(&mut c);
                        }
                    }
                    let up = |q: &[f64; 4]| [q[0], {
                        let land = crate::body::Land::new(&st.s).unwrap();
                        let own = w.walk(|m| { let mut o = Col::DRY; w.column(m, q[0], q[1], &mut o); o.h.max(o.wl).max(SEA as f64) });
                        let free = |y: f64| land.solid(q[0], y, q[1]) && !land.solid(q[0], y + 0.8, q[1]) && !land.solid(q[0], y + 1.6, q[1]);
                        // over water the way is on the bridge, not below it
                        let wet = w.walk(|m| { let mut o = Col::DRY; w.column(m, q[0], q[1], &mut o); o.h < SEA as f64 + 1.2 || o.edge < 1.5 });
                        let deck = (0..50).map(|i| own + 12. - i as f64 * 0.3).find(|&y| wet && free(y));
                        deck.or((0..40).flat_map(|i| [own + i as f64 * 0.3, own - i as f64 * 0.3]).find(|&y| free(y))).unwrap_or(own) + 0.3
                    }, q[1]];
                    let mut bad = vec![];
                    // from the trail through the gate to the middle of the smaller places
                    for cell in [*k, l.to] {
                        let p = plan_of(&w, 0, cell).unwrap();
                        let crate::build::plan::About::Town(o) = &p.about else { panic!() };
                        if o.site.size < 2 {
                            let reach = o.site.radius as i32 + 30;
                            for mut c in Piece::of(&w, &r, o.site.x - reach, o.site.z - reach, o.site.x + reach, o.site.z + reach, false).c.into_values() {
                                st.s.put(&mut c);
                            }
                        }
                    }
                    let land = crate::body::Land::new(&st.s).unwrap();
                    for (q, cell) in [(&l.points[7.min(l.points.len() - 1)], *k), (&l.points[l.points.len().max(8) - 8], l.to)] {
                        let p = plan_of(&w, 0, cell).unwrap();
                        let crate::build::plan::About::Town(o) = &p.about else { panic!() };
                        let gates: Vec<[i32; 3]> = o.ward.iter().flat_map(|w| &w.gates).flat_map(|g| g.bars.iter().map(|b| [b[0], b[1], b[2]])).collect();
                        if o.site.size < 2 {
                            let (a, b) = (up(q), o.spots[0]);
                            let go = |a: [f64; 3], b: [f64; 3]| crate::route::find(&land, a, b, &gates).is_some_and(|w| w.last().is_some_and(|q| (q[0] - b[0]).abs() < 1.6 && (q[2] - b[2]).abs() < 1.6));
                            if !go(a, b) || !go(b, a) {
                                bad.push((999, [a[0] as i32, a[1] as i32, a[2] as i32], [b[0] as i32, b[1] as i32, b[2] as i32], go(a, b), go(b, a)));
                            }
                        }
                    }
                    let mut at = 7.min(l.points.len() - 1);
                    while at + 8 < l.points.len() {
                        let to = (at + 14).min(l.points.len() - 8);
                        let (a, b) = (up(&l.points[at]), up(&l.points[to]));
                        let go = |a: [f64; 3], b: [f64; 3]| crate::route::find(&land, a, b, &[]).is_some_and(|w| w.last().is_some_and(|q| (q[0] - b[0]).abs() < 1.6 && (q[2] - b[2]).abs() < 1.6));
                        let (there, back) = (go(a, b), go(b, a));
                        if !there || !back {
                            bad.push((at, [a[0] as i32, a[1] as i32, a[2] as i32], [b[0] as i32, b[1] as i32, b[2] as i32], there, back));
                        }
                        at = to;
                    }
                    println!("  trail {k:?} to {:?}, {} blocks: {} parts bad {bad:?}", l.to, l.points.len() * 2, bad.len());
                });
            }
        });
    }
}
trait Pipe: Sized {
    fn pipe<R>(self, f: impl FnOnce(Self) -> R) -> R {
        f(self)
    }
}
impl Pipe for i32 {}

/// No settlement and no ruin reaches further than the distance at which chunks ask for it (plans_near).
#[test]
fn reaches() {
    if dump().is_none() || env("REACHES", 0) == 0 {
        return;
    }
    use crate::build::sites::BEYOND;
    let next = std::sync::atomic::AtomicUsize::new(0);
    let most = std::sync::Mutex::new([[-999i32; 3]; 2]);
    std::thread::scope(|e| {
        for _ in 0..env("THREADS", 12) {
            e.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(&seed) = SEEDS.get(i).filter(|_| i < env("SEEDS", 20) as usize) else { return };
                let w = world(seed);
                for a in -2..=1 {
                    for b in -2..=1 {
                        for (n, t) in [(0, super::region::RUIN), (1, 0)] {
                            let Some(s) = w.walk(|m| if n == 0 { w.ruin(m, (a, b)) } else { w.site(m, (a, b)).map(|s| s.clone()) }) else { continue };
                            let Some(p) = plan_of(&w, t, (a, b)) else { continue };
                            let over = [s.x - p.reach[0], p.reach[1] - s.x, s.z - p.reach[2], p.reach[3] - s.z].into_iter().max().unwrap() - s.radius as i32;
                            let c = w.cell(t);
                            let past = [a * c - p.reach[0], p.reach[1] - (a + 1) * c, b * c - p.reach[2], p.reach[3] - (b + 1) * c].into_iter().max().unwrap();
                            let mut q = most.lock().unwrap();
                            q[n] = [q[n][0].max(over), q[n][1].max(0) + 1, q[n][2].max(past)];
                        }
                    }
                }
            });
        }
    });
    let q = *most.lock().unwrap();
    println!("blocks beyond the radius of the site, how many and the furthest beyond the cell: ruins {:?}, settlements {:?}", q[0], q[1]);
    assert!(q[0][0] <= BEYOND && q[1][0] <= BEYOND && q[0][2] <= 130 && q[1][2] <= 215);
}

/// Where the time goes when a new hero looks for a place to start.
#[test]
fn start_time() {
    if dump().is_none() {
        return;
    }
    let w = world(SEEDS[env("FIRST", 0) as usize]);
    let t = std::time::Instant::now();
    let say = |what: &str| println!("{what}: {} ms", t.elapsed().as_millis());
    if env("ONLY_START", 0) == 1 {
        println!("{:?}", w.walk(|m| w.spawn(m, false)));
        return say("the start");
    }
    w.walk(|m| {
        for k in [(0, 0), (1, 0), (0, 1), (-1, -1)] {
            w.site(m, k);
        }
        say("four settlements");
        for a in -5..=4 {
            for b in -5..=4 {
                w.site(m, (a, b));
            }
        }
        say("a hundred settlements");
        for a in -2..=1 {
            for b in -2..=1 {
                w.ruin(m, (a, b));
            }
        }
        say("sixteen ruins");
        w.missing(m, 0., 0.);
        say("everything near one place");
        for a in -2..=1 {
            for b in -2..=1 {
                w.trail(m, (a, b), 0);
                w.trail(m, (a, b), 1);
            }
        }
        say("32 trails");
        w.wayside(m, 0., 0.);
        say("a signpost to start at");
        w.spawn(m, false);
        say("the start");
    });
}

/// Looks at one settlement in its real chunks: houses whose blocks are there and whose door can be reached from the way in.
/// Returns the way in, how many houses are there, how many of those can be reached, and whether one gets to the middle.
fn town_walk(seed: i32, k: (i32, i32)) -> Option<(Arc<Plan>, [i32; 3], i32, i32, bool)> {
    let w = Arc::new(world(seed));
    let r = Arc::new(rules());
    let p = plan_of(&w, 0, k)?;
    let crate::build::plan::About::Town(o) = &p.about else { return None };
    let rad = o.site.radius as i32 + 56;
    let mut s = crate::stream::Stream::new(1);
    s.open(w.clone());
    s.look(r.clone(), false);
    let q = Piece::of(&w, &r, o.site.x - rad, o.site.z - rad, o.site.x + rad, o.site.z + rad, false);
    let stands: Vec<_> = o.lots.iter().filter(|l| l.p.rooms > 0 && l.p.sound).filter(|l| {
        let solid: Vec<_> = l.p.b.cells.iter().filter(|c| c[3] != AIR).collect();
        solid.iter().filter(|c| q.get(l.at[0] + c[0], l.at[1] + c[1], l.at[2] + c[2]) & 255 == c[3] & 255).count() * 100 >= solid.len() * 97
    }).collect();
    for mut c in q.c.into_values() {
        s.s.put(&mut c);
    }
    let bars: Vec<[i32; 3]> = o.ward.iter().flat_map(|w| &w.gates).flat_map(|g| g.bars.iter().map(|b| [b[0], b[1], b[2]])).collect();
    let (from, reached, heart) = {
        let l = crate::body::Land::new(&s.s).unwrap();
        let go = |a: [f64; 3], b: [f64; 3]| crate::route::find(&l, a, b, &bars).is_some_and(|w| w.last().is_some_and(|q| (q[0] - b[0]).abs() < 1.6 && (q[2] - b[2]).abs() < 1.6 && (q[1] - b[1]).abs() < 1.8));
        // the ways in: where trails arrive, else in front of a gate
        let mut ways: Vec<[f64; 3]> = w.walk(|m| w.arrivals(m, k)).iter().filter_map(|l| l.last().copied()).filter(|q| (q[0] - o.site.x as f64).abs().max((q[1] - o.site.z as f64).abs()) < rad as f64 - 3.).map(|q| {
            let (x, z) = (q[0].floor(), q[1].floor());
            [x + 0.5, ground(&l, x as i32, z as i32), z + 0.5]
        }).collect();
        ways.extend(o.ward.iter().flat_map(|w| &w.gates).map(|g| {
            let d = [[-1, 0], [1, 0], [0, -1], [0, 1]][g.side];
            let (x, z) = (g.at[0] + d[0] * 9, g.at[2] + d[1] * 9);
            [x as f64 + 0.5, ground(&l, x, z), z as f64 + 0.5]
        }));
        let near = |q: &[f64; 3]| {
            let mut v = o.spots.clone();
            v.sort_by(|a, b| crate::exact::hypot(a[0] - q[0], a[2] - q[2]).total_cmp(&crate::exact::hypot(b[0] - q[0], b[2] - q[2])));
            v
        };
        let way = ways.iter().find(|a| go(**a, o.spots[0]) || near(a).iter().take(6).any(|b| go(**a, *b)));
        let next = std::sync::atomic::AtomicI32::new(0);
        each(stands.len(), |i| {
            let l2 = crate::body::Land::new(&s.s).unwrap();
            let d = [stands[i].at[0] as f64 + 0.5, stands[i].at[1] as f64, stands[i].at[2] as f64 + 0.5];
            let go = |a: [f64; 3], b: [f64; 3]| crate::route::find(&l2, a, b, &bars).is_some_and(|w| w.last().is_some_and(|q| (q[0] - b[0]).abs() < 1.6 && (q[2] - b[2]).abs() < 1.6 && (q[1] - b[1]).abs() < 1.8));
            if near(&d).iter().filter(|b| crate::exact::hypot(b[0] - d[0], b[2] - d[2]) > 2.).take(3).any(|b| go(*b, d) && go(d, *b)) {
                next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
        });
        (way.map(|a| [a[0].floor() as i32, a[1].round() as i32, a[2].floor() as i32]), next.into_inner(), way.is_some())
    };
    let n = stands.len() as i32;
    s.close();
    Some((p.clone(), from.unwrap_or(p.at), n, reached, heart))
}

/// The nearest place of every kind for each seed, looked at in finished chunks: FIRST, SEEDS. Writes coverage-FIRST.csv and a log.
#[test]
fn coverage() {
    if dump().is_none() || std::env::var("COVERAGE").is_err() {
        return;
    }
    use crate::build::plan::About;
    use std::fmt::Write;
    let (mut csv, mut log) = (String::new(), String::new());
    for seed in &SEEDS[env("FIRST", 0) as usize..env("SEEDS", 20) as usize] {
        let w = world(*seed);
        let [sx, sz] = start(&w);
        let dist = |x: i32, z: i32| crate::exact::hypot(x as f64 - sx, z as f64 - sz);
        for (cat, limit, kind) in [("hamlet", 1400., 0), ("village", 600., 0), ("town", 1400., 0), ("large_town", 2800., 0), ("ruin", 1500., 13), ("dungeon", 1200., 11), ("bunker", 2200., 12)] {
            let c = if kind == 0 { w.spacing() } else { crate::build::sites::CELLS[kind as usize] };
            let r = limit as i32 + 300;
            let mut l = vec![];
            for a in (sx as i32 - r).div_euclid(c)..=(sx as i32 + r).div_euclid(c) {
                for b in (sz as i32 - r).div_euclid(c)..=(sz as i32 + r).div_euclid(c) {
                    let at = w.walk(|m| match kind {
                        0 => w.site(m, (a, b)).filter(|s| s.size == ["hamlet", "village", "town", "large_town"].iter().position(|n| *n == cat).unwrap() as i32).map(|s| (s.x, s.z)),
                        13 => w.ruin(m, (a, b)).map(|s| (s.x, s.z)),
                        _ => w.den(m, if kind == 11 { 3 } else { 4 }, (a, b)).map(|s| (s.x, s.z)),
                    });
                    if let Some((x, z)) = at {
                        l.push((dist(x, z), (a, b)));
                    }
                }
            }
            l.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut row = None;
            for (_, k) in l.iter().take(6) {
                let id = format!("{seed}/{cat}/{kind}:{}:{}", k.0, k.1);
                let (at, family, buildings, rooms, wrong) = match kind {
                    0 => {
                        let Some((p, at, n, reached, heart)) = town_walk(*seed, *k) else { writeln!(log, "{id} rejected: no plan").unwrap(); continue };
                        let About::Town(o) = &p.about else { continue };
                        let all = o.realm.as_ref().unwrap();
                        let mut wrong = vec![];
                        if n != all.buildings { wrong.push(format!("{n} of {} houses are complete", all.buildings)); }
                        if reached * 100 < n * 97 { wrong.push(format!("{reached} of {n} doors can be reached")); }
                        if !heart { wrong.push("no way in".into()); }
                        writeln!(log, "{id} {reached} of {n} doors reached, planned {}, middle {:?}, gates {}", all.buildings, p.at, o.ward.as_ref().map_or(0, |w| w.gates.len())).unwrap();
                        (at, super::region::FOLK_NAMES[o.site.folk as usize].to_string(), n, all.rooms, wrong)
                    }
                    13 => {
                        let Some((p, fine)) = ruin_walk(*seed, *k) else { writeln!(log, "{id} rejected: no plan").unwrap(); continue };
                        let About::Ruin(o) = &p.about else { continue };
                        (o.start, super::ruin::EVENTS[o.site.size as usize].to_string(), o.buildings, o.rooms, if fine { vec![] } else { vec!["see the walk".into()] })
                    }
                    _ => {
                        let Some((p, wrong)) = deep_walk(cat, *seed, kind, *k) else { writeln!(log, "{id} rejected: no plan").unwrap(); continue };
                        let About::Vault(v) = &p.about else { continue };
                        let name = format!("{:?}", v.dungeon.site.kind);
                        let full = match name.as_str() { "Catacomb" => "Ashenveil Crypt", "Abbey" => "Rootbound Abbey", "Mint" => "Flooded Mint", "Refuge" => "Silent Refuge", "Ember" => "Emberworks", "Signal" => "White Signal", _ => "?" }.to_string();
                        writeln!(log, "{id} {name}, layout {}, {} uses", v.graph, v.way.len()).unwrap();
                        (v.dungeon.marks[3].unwrap(), full, 0, v.rooms() as i32, wrong)
                    }
                };
                let d = dist(at[0], at[2]);
                if d > limit { writeln!(log, "{id} rejected: {d:.0} blocks away").unwrap(); continue; }
                if !wrong.is_empty() { writeln!(log, "{id} rejected: {}", wrong.join("; ")).unwrap(); continue; }
                writeln!(log, "{id} verified at {at:?}, {d:.0} blocks from the start, {family}").unwrap();
                row = Some(format!("{seed},{cat},{sx:.0},{sz:.0},{},{},{},{family},{buildings},{rooms},verified", at[0], at[1], at[2]));
                break;
            }
            let row = row.unwrap_or(format!("{seed},{cat},{sx:.0},{sz:.0},,,,,,,missing"));
            println!("ROW {row}");
            csv += &(row + "\n");
        }
    }
    let n = env("FIRST", 0);
    std::fs::write(out(&format!("coverage-{n}.csv")), csv).unwrap();
    std::fs::write(out(&format!("coverage-{n}.log")), log).unwrap();
}

/// The same land made forwards, backwards, shuffled and by many threads at once has to be the same, block by block.
/// Around the start and across the middle of the world, where coordinates change their sign: FIRST, SEEDS, HALF in chunks.
#[test]
fn orders() {
    if dump().is_none() || std::env::var("ORDERS").is_err() {
        return;
    }
    let half = env("HALF", 5);
    for seed in &SEEDS[env("FIRST", 0) as usize..env("SEEDS", 1) as usize] {
        let first = world(*seed);
        // the start, the middle of the world and the nearest large town
        let [sx, sz] = start(&first);
        let c = first.spacing();
        let mut big: Vec<(f64, i32, i32)> = (-6..=5).flat_map(|a| (-6..=5).map(move |b| (a, b))).filter_map(|k| first.walk(|m| first.site(m, k))).filter(|s| s.size == 3).map(|s| (crate::exact::hypot(s.x as f64 - sx, s.z as f64 - sz), s.x, s.z)).collect();
        big.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(c > 0);
        for (what, x, z) in [("start", sx as i32, sz as i32), ("middle of the world", 0, 0), ("large town", big[0].1, big[0].2)] {
            let l: Vec<(i32, i32)> = (-half..half).flat_map(|a| (-half..half).map(move |b| ((x >> 5) + a, (z >> 5) + b))).collect();
            let r = rules();
            let made: Vec<(HashMap<(i32, i32), u64>, usize)> = {
                let run = |order: Vec<(i32, i32)>, together: bool| {
                    let w = world(*seed);
                    let done = Mutex::new((HashMap::new(), 0));
                    let one = |i: usize| {
                        let k = order[i];
                        let mut c = Chunk::new();
                        w.walk(|m| {
                            c.ground(&w, m, &r, k.0, k.1, true);
                            c.build(&w, m);
                            c.grow(&w, m);
                        });
                        let mut h = 0xcbf29ce484222325u64;
                        for v in &c.t {
                            h = (h ^ *v as u64).wrapping_mul(0x100000001b3);
                        }
                        let mut o = done.lock().unwrap();
                        o.0.insert(k, h);
                        o.1 += c.t.iter().filter(|v| **v != 0).count();
                    };
                    if together { each(order.len(), one) } else { (0..order.len()).for_each(one) }
                    done.into_inner().unwrap()
                };
                let mut back = l.clone();
                back.reverse();
                let mut mixed = l.clone();
                mixed.sort_by_key(|k| (k.0 as i64 * 73856093 ^ k.1 as i64 * 19349663).wrapping_mul(2654435761) & 0xffffffff);
                std::thread::scope(|s| {
                    let h = [(l.clone(), false), (back, false), (mixed.clone(), false), (mixed, true)].map(|(o, t)| s.spawn(move || run(o, t)));
                    h.map(|h| h.join().unwrap()).into_iter().collect()
                })
            };
            let bad = l.iter().filter(|k| made.iter().any(|m| m.0[*k] != made[0].0[*k])).count();
            println!("seed {seed}, {what} around {x} {z}: {} chunks in 4 orders, {} blocks, {bad} different", l.len(), made[0].1);
            assert_eq!(bad, 0);
        }
    }
}

/// What stands at a place after each step of making its chunk: SEED, TX, TY, TZ, HALF (blocks above and below).
#[test]
fn stages() {
    if dump().is_none() || std::env::var("TY").is_err() {
        return;
    }
    let (w, r) = (world(env("SEED", 1)), rules());
    let (x, y, z, h) = (env("TX", 0), env("TY", 0), env("TZ", 0), env("HALF", 3));
    let mut c = Chunk::new();
    w.walk(|m| {
        for step in 0..3 {
            match step {
                0 => c.ground(&w, m, &r, x >> 5, z >> 5, true),
                1 => c.build(&w, m),
                _ => c.grow(&w, m),
            }
            let l: Vec<String> = (y - h..=y + h).map(|y| (y + H * ((x & 31) + 32 * (z & 31))) as usize).map(|i| format!("{}/{}:{}", c.t[i] & 255, c.t[i] >> 8 & 127, c.d[i])).collect();
            println!("{} {}", ["ground", "build", "grow"][step], l.join(" "));
        }
        for p in w.plans_near(m, ((x >> 5) * 32 + 16) as f64, ((z >> 5) * 32 + 16) as f64, 17., true) {
            let own: Vec<_> = p.cells.iter().filter(|q| q[0] == x && q[2] == z && (q[1] - y).abs() <= h).collect();
            println!("plan at {:?} {}, {} cells, reach {:?}: {own:?} level {:?} paint {:?} busy {}", p.at, p.look, p.cells.len(), p.reach, p.level.get(&(x, z)), p.paint.get(&(x, z)), p.busy.contains(&(x >> 1, z >> 1)));
        }
        println!("bio {}", c.bio[((x & 31) + 32 * (z & 31)) as usize]);
    });
}

/// How wide the regions are, before and with broad(): every STEP blocks over a square of land and sea. Prints for each seed how much the climate
/// is stretched, then how far one walks through a region and how large the regions are.
#[test]
fn regions() {
    if dump().is_none() {
        return;
    }
    let (step, side) = (env("STEP", 48), env("SIDE", 900));
    let all = std::sync::Mutex::new(vec![]);
    each(env("SEEDS", 8) as usize, |i| {
        let mut w = world(SEEDS[i]);
        let mut res = vec![];
        for vast in [false, true] {
            w.style.vast = vast;
            let mut bio = vec![0i32; (side * side) as usize];
            w.walk(|m| {
                let mut o = Col::DRY;
                for j in 0..side {
                    for i in 0..side {
                        w.land(m, ((i - side / 2) * step) as f64, ((j - side / 2) * step) as f64, &mut o);
                        bio[(i + j * side) as usize] = o.bio;
                    }
                }
            });
            let n = side as usize;
            let cross = (0..n * n).filter(|k| k % n > 0 && bio[*k] != bio[k - 1] || *k >= n && bio[*k] != bio[k - n]).count();
            // connected regions that do not touch the edge of the square, with their sizes
            let (mut seen, mut sizes) = (vec![false; n * n], vec![]);
            for k in 0..n * n {
                if seen[k] {
                    continue;
                }
                let (mut l, mut c, mut edge) = (vec![k], 0usize, false);
                seen[k] = true;
                while let Some(q) = l.pop() {
                    c += 1;
                    let (x, z) = (q % n, q / n);
                    edge |= x == 0 || z == 0 || x + 1 == n || z + 1 == n;
                    for (ok, t) in [(x > 0, q.wrapping_sub(1)), (x + 1 < n, q + 1), (z > 0, q.wrapping_sub(n)), (z + 1 < n, q + n)] {
                        if ok && !seen[t] && bio[t] == bio[q] {
                            seen[t] = true;
                            l.push(t)
                        }
                    }
                }
                if c >= 4 {
                    sizes.push((c as f64 * (step * step) as f64, edge, bio[k]));
                }
            }
            let mut share = [0usize; 31];
            bio.iter().for_each(|b| share[*b as usize] += 1);
            res.push(((n * n) as f64 / cross as f64 * step as f64, sizes, share));
        }
        let (mut lo, mut hi, mut sum, mut out) = (9f64, 0f64, 0., 0);
        let k = 40000;
        let mut r = crate::gen_rng::Rng(SEEDS[i] as u32);
        for _ in 0..k {
            let (x, z) = (r.next() * 60000. - 30000., r.next() * 60000. - 30000.);
            let f = |x, z| crate::land::broad(&w.n, x, z);
            let (a, b, c, d) = (f(x + 4., z), f(x - 4., z), f(x, z + 4.), f(x, z - 4.));
            let area = ((a.0 - b.0) * (c.1 - d.1) - (a.1 - b.1) * (c.0 - d.0)) / 64.;
            let s = 1. / area.sqrt();
            lo = lo.min(s);
            hi = hi.max(s);
            sum += s;
            out += (!(2.5..=4.).contains(&s)) as i32;
        }
        println!("seed {}: stretched {lo:.2} to {hi:.2} times, {:.2} on average, {:.2}% outside 2.5 to 4; walk {:.0} -> {:.0} blocks ({:.2} times)",
            SEEDS[i], sum / k as f64, out as f64 * 100. / k as f64, res[0].0, res[1].0, res[1].0 / res[0].0);
        all.lock().unwrap().push(res);
    });
    let all = all.into_inner().unwrap();
    println!("region: share before, now; mean area before, now in chunks, times");
    let mean = |v: usize, b: Option<i32>| {
        let l: Vec<f64> = all.iter().flat_map(|r| &r[v].1).filter(|s| !s.1 && b.is_none_or(|b| b == s.2)).map(|s| s.0 / 256.).collect();
        (l.iter().sum::<f64>() / l.len().max(1) as f64, l.len())
    };
    for b in 0..31 {
        let share = |v: usize| all.iter().map(|r| r[v].2[b]).sum::<usize>() as f64 * 100. / (all.len() as f64 * (side * side) as f64);
        if share(0) + share(1) > 0. {
            let (p, q) = (mean(0, Some(b as i32)), mean(1, Some(b as i32)));
            println!("{b:3}: {:5.2}% {:5.2}%  {:6.0} ({}) {:6.0} ({})  {:.1}", share(0), share(1), p.0, p.1, q.0, q.1, q.0 / p.0);
        }
    }
    let (p, q) = (mean(0, None), mean(1, None));
    println!("all: mean area {:.0} ({}) -> {:.0} ({}) chunks, {:.1} times", p.0, p.1, q.0, q.1, q.0 / p.0);
}

/// Draws the regions of a world, before beside after, SIDE pixels of STEP blocks each: regions-<seed>.ppm in REALM_OUT.
#[test]
fn region_map() {
    if dump().is_none() || std::env::var("MAP").is_err() {
        return;
    }
    let (seed, step, side) = (env("MAP", 1), env("STEP", 8), env("SIDE", 700));
    let mut w = world(seed);
    let mut px = vec![0u8; (side * side * 6) as usize];
    for (k, vast) in [false, true].into_iter().enumerate() {
        w.style.vast = vast;
        w.walk(|m| {
            let mut o = Col::DRY;
            for j in 0..side {
                for i in 0..side {
                    w.land(m, ((i - side / 2) * step) as f64, ((j - side / 2) * step) as f64, &mut o);
                    let c: [u8; 3] = if o.h < crate::land::SEA { [40, 70, 120] } else { let h = (o.bio as u32 + 3).wrapping_mul(2654435761); [90 + (h >> 24) as u8 / 2, 90 + (h >> 16) as u8 / 2, 70 + (h >> 8) as u8 / 2] };
                    let at = ((i + k as i32 * side + j * side * 2) * 3) as usize;
                    px[at..at + 3].copy_from_slice(&c);
                }
            }
        });
    }
    let mut all = format!("P6 {} {side} 255\n", side * 2).into_bytes();
    all.extend(px);
    std::fs::write(out(&format!("regions-{seed}.ppm")), all).unwrap();
}
