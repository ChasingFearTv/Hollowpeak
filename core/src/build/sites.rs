//! Where towns and dungeons lie, long before anybody plans them: Town.place, Dungeon.lair, wild and cave, and what Gen knows
//! about them. Quick, because whatever stands in the land asks first whether one of them is near.
use super::houses::{self, Style};
use super::ids::*;
use super::plan::{About, Gen, Plan};
use super::{deepwell, lair, place, summit};
use crate::chasms::cave;
use crate::cover::{BADLANDS, ELDER, GLADE, MARSH};
use crate::exact::{cos, hypot, sin};
use crate::gen_rng::Rng;
use crate::noise::Noise;
use crate::realm::{region, trail};
use crate::world::{Cell, Col, Walker, World};
use std::f64::consts::PI;
use std::ops::RangeInclusive;
use std::sync::Arc;

/// A town before it is planned: Town.Site.
#[derive(Clone, PartialEq, Debug)]
pub struct Site {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    /// 0 to 2, or LARGE.
    pub size: i32,
    pub bio: i32,
    pub radius: f64,
    pub seed: i32,
    pub style: Style,
    /// The two colours of its state.
    pub colors: [i32; 2],
    /// Who troubles the town, and the way to where they live, as an angle from east over south.
    pub foe: Kind,
    pub lair: f64,
    /// Who builds here in the worlds of realm/, see region.rs; -1 elsewhere.
    pub folk: i32,
}
/// The size of a large town: districts inside ring roads, seventy houses and more.
pub const LARGE: i32 = 3;

/// A dungeon before it is planned: Dungeon.Site.
#[derive(Clone, PartialEq, Debug)]
pub struct Den {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub seed: i32,
    pub kind: super::ids::Den,
    /// Which of the first names of towns, of the names of people, and the number of a shelter.
    pub names: [i32; 3],
    /// 0 for the first steps of a hero, 1 and more far out.
    pub might: f64,
    pub foe: Kind,
    /// The town that suffers from it.
    pub town: Option<Arc<Site>>,
    /// Landmark type and grid cell.
    pub cell: [i32; 3],
    /// Entered from a cave, not from the open land.
    pub deep: bool,
}
impl Site {
    /// In the order in which Gen.site reads them.
    pub fn numbers(&self) -> Vec<f64> {
        [self.x, self.y, self.z, self.size, self.bio].map(f64::from).into_iter().chain([self.radius, self.seed as f64, self.style.number() as f64, self.foe as i32 as f64, self.lair, self.folk as f64]).collect()
    }
}
impl Den {
    /// In the order in which Gen.deep reads them.
    pub fn numbers(&self) -> Vec<f64> {
        let [a, b, c] = self.names;
        [self.x, self.y, self.z, self.seed, self.kind as i32, a, b, c].map(f64::from).into_iter().chain([self.might, self.foe as i32 as f64]).collect()
    }
}
/// Size of a cell with an old place in the open land, and with one under the ground.
const WILD: i32 = 640;
/// How far a dungeon may reach from its entrance: Dungeon.REACH.
const REACH: f64 = 78.;
const CAVES: i32 = 560;

const STATE: f64 = 3700.;
const COLORS: [[i32; 2]; 12] = [
    [0x2f5fa8, 0xf0d070],
    [0xa83232, 0xf2e6cc],
    [0x2f7d4f, 0xe8e0b0],
    [0x6a3f98, 0xe8c860],
    [0xc8782c, 0x2c3440],
    [0x2b8a92, 0xf4f0e0],
    [0x3a3f4c, 0xd84c3c],
    [0xe0b43c, 0x5a2f22],
    [0x8a2f58, 0xb8d8e0],
    [0x5c7a34, 0xf0c090],
    [0x20466a, 0xa8e0d8],
    [0xd8d4c8, 0x3860a0],
];
/// The colours of the state that claims a place: Planet.state.
pub fn state(n: &Noise, x: f64, z: f64) -> [i32; 2] {
    let warp = |o: f64| 460. * n.n2(x * 0.00082 + o, z * 0.00082 - o) + 110. * n.n2(x * 0.0041 - o, z * 0.0041 + o);
    let (wx, wz) = (x + warp(13.), z + warp(87.));
    let (ci, cj) = ((wx / STATE).floor() as i32, (wz / STATE).floor() as i32);
    let (mut best, mut at) = (1e18, (0, 0));
    for i in ci - 1..=ci + 1 {
        for j in cj - 1..=cj + 1 {
            let dx = (i as f64 + 0.5 + 0.76 * (n.hash(i, j, 621) - 0.5)) * STATE - wx;
            let dz = (j as f64 + 0.5 + 0.76 * (n.hash(i, j, 622) - 0.5)) * STATE - wz;
            let d = (dx * dx + dz * dz).sqrt();
            if d < best {
                (best, at) = (d, (i, j));
            }
        }
    }
    COLORS[(n.hash(at.0, at.1, 624) * COLORS.len() as f64) as usize]
}

fn court(b: i32) -> bool {
    b == 22 || b == 26
}
/// Blocks of four by four cells may hold one large town, never at their rim, so two never meet.
fn large_cell(w: &World, (gx, gz): Cell) -> bool {
    let (bx, bz) = (gx.div_euclid(4), gz.div_euclid(4));
    let part = |salt: i32| if w.n.hash(bx, bz, salt) < 0.5 { 1 } else { 2 };
    w.style.wilds && w.n.hash(bx, bz, 720) < 0.95 && gx.rem_euclid(4) == part(721) && gz.rem_euclid(4) == part(722)
}
/// Cells of a size that a square around a place touches.
fn cells(x: f64, z: f64, q: f64, size: i32) -> [RangeInclusive<i32>; 2] {
    let c = size as f64;
    [x, z].map(|v| ((v - q) / c).floor() as i32..=((v + q) / c).floor() as i32)
}

/// How many blocks the land of a settlement or ruin of realms may lie beyond the radius of its site. The test `reaches` measures it.
pub const BEYOND: i32 = 60;

impl World {
    pub fn spacing(&self) -> i32 {
        if self.style.frontier { 570 } else { 900 }
    }
    /// How far the ground of a town may reach beyond the cell its middle lies in.
    pub fn town_reach(&self) -> i32 {
        if self.style.wilds { 215 } else { 120 }
    }
    /// The town of a cell: Gen.site.
    pub fn site(&self, m: &mut Walker, k: Cell) -> Option<Arc<Site>> {
        self.sites.get(k).unwrap_or_else(|| {
            let s = Gen::new(self, m).town_site(k).map(Arc::new);
            self.sites.put(k, s, usize::MAX)
        })
    }
    /// The dungeon of a cell: kind 0 is the lair of that cell's town, 1 a place nobody lives near, 2 one that is entered from a cave,
    /// 3 and 4 the dungeons and bunkers of realm/.
    pub fn den(&self, m: &mut Walker, kind: i32, k: Cell) -> Option<Arc<Den>> {
        let key = (k.0 * 8 + kind, k.1);
        self.dens.get(key).unwrap_or_else(|| {
            let town = if kind == 0 { self.site(m, k) } else { None };
            let mut g = Gen::new(self, m);
            let found = match kind {
                0 => town.and_then(|t| g.lair(t, k)),
                1 => g.wild(k),
                2 => g.cave_den(k),
                _ => g.realm_den(kind - region::DUNGEONS, k),
            };
            let found = found.filter(|d| kind > 2 || !self.realm_near(m, d.x as f64, d.z as f64, 175.));
            // corridors reach far: in realms none of them may come up in the cellar of a house
            let found = found.filter(|d| !self.style.realms || !(1..3).contains(&kind) || !self.near_site(m, d.x as f64, d.z as f64, 96.));
            self.dens.put(key, found.map(|d| Arc::new(Den { cell: [den_plan(kind), k.0, k.1], ..d })), usize::MAX)
        })
    }
    /// Dungeons of the first so many kinds whose entrance lies within rad: Gen.deepNear.
    pub fn dens_near(&self, m: &mut Walker, x: f64, z: f64, rad: f64, kinds: i32) -> Vec<Arc<Den>> {
        let mut l = Vec::new();
        for kind in (0..kinds).chain(if self.style.realms { 3..5 } else { 0..0 }) {
            let [a, b] = cells(x, z, rad + if kind == 0 { 360. } else { 0. }, [self.spacing(), WILD, CAVES, region::VAULTS[0], region::VAULTS[1]][kind as usize]);
            for i in a {
                for j in b.clone() {
                    l.extend(self.den(m, kind, (i, j)).filter(|s| hypot(s.x as f64 - x, s.z as f64 - z) < rad));
                }
            }
        }
        l
    }
    /// Is there a door of a dungeon under the open sky?
    pub fn door(&self, m: &mut Walker, x: f64, z: f64, rad: f64) -> bool {
        !self.dens_near(m, x, z, rad, 2).is_empty()
    }
    /// Does a town reach this close?
    pub fn near_site(&self, m: &mut Walker, x: f64, z: f64, margin: f64) -> bool {
        let [a, b] = cells(x, z, (self.town_reach() + 10) as f64, self.spacing());
        a.into_iter().any(|i| b.clone().any(|j| self.site(m, (i, j)).is_some_and(|s| hypot(s.x as f64 - x, s.z as f64 - z) < s.radius + margin)))
    }
}

/// Size of a cell by kind of plan: Gen.FC. Towns have their own, see spacing().
pub const CELLS: [i32; 16] = [900, 170, 210, 240, 900, WILD, CAVES, summit::CELL, place::CELL, lair::CELL, deepwell::CELL, region::VAULTS[0], region::VAULTS[1], region::RUINS, 570, region::RUINS];
/// The kind of plan that belongs to a kind of dungeon, and the other way round.
pub fn den_plan(kind: i32) -> i32 {
    if kind < 3 { 4 + kind } else { 8 + kind }
}
pub fn den_kind(plan: i32) -> Option<i32> {
    match plan {
        4..=6 => Some(plan - 4),
        11 | 12 => Some(plan - 8),
        _ => None,
    }
}

impl World {
    pub fn cell(&self, t: i32) -> i32 {
        if t == 0 { self.spacing() } else { CELLS[t as usize] }
    }
    /// Does a summit, a building or a lair stand within rad? Gen.placesNear and summitsNear.
    pub fn stands(&self, m: &mut Walker, t: i32, x: f64, z: f64, rad: f64) -> bool {
        let [a, b] = cells(x, z, rad, self.cell(t));
        a.into_iter().any(|i| b.clone().any(|j| self.plan(m, t, (i, j)).is_some_and(|p| hypot(p.at[0] as f64 - x, p.at[2] as f64 - z) < rad)))
    }
    /// Does a cavern of the lizard folk or its arch lie within rad? Gen.wellsNear.
    fn well(&self, m: &mut Walker, x: f64, z: f64, rad: f64) -> bool {
        let [a, b] = cells(x, z, rad + deepwell::FAR as f64, deepwell::CELL);
        let near = |x0: i32, z0: i32| hypot(x0 as f64 - x, z0 as f64 - z) < rad;
        a.into_iter().any(|i| {
            b.clone().any(|j| {
                self.plan(m, 10, (i, j)).is_some_and(|p| near(p.at[0], p.at[2]) || matches!(&p.about, About::Place(q) if near(q.site.x, q.site.z)))
            })
        })
    }
    /// Is there no town, no dungeon and no other building where a landmark wants to stand?
    pub fn vacant(&self, m: &mut Walker, x: f64, z: f64) -> bool {
        !self.near_site(m, x, z, 24.) && !self.door(m, x, z, 34.) && !self.stands(m, 8, x, z, 46.) && !self.stands(m, 9, x, z, 46.) && !self.well(m, x, z, 30.) && !self.realm_near(m, x, z, 120.) && !self.trail_near(m, x, z, 14.)
    }
    /// Every plan that touches a square of this half width: Gen.featuresNear. deep: dungeons too.
    pub fn plans_near(&self, m: &mut Walker, x: f64, z: f64, rad: f64, deep: bool) -> Vec<Arc<Plan>> {
        let mut out = vec![];
        if self.before.get().is_some_and(|b| b.2) {
            return out;
        }
        let mut take = |p: Option<Arc<Plan>>| {
            if let Some(p) = p
                && x + rad >= p.reach[0] as f64
                && x - rad <= p.reach[1] as f64
                && z + rad >= p.reach[2] as f64
                && z - rad <= p.reach[3] as f64
            {
                out.push(p);
            }
        };
        if deep {
            for s in self.dens_near(m, x, z, rad + if self.style.realms { region::DEPTH } else { REACH }, 3) {
                take(self.plan(m, s.cell[0], (s.cell[1], s.cell[2])));
            }
        }
        let away = |s: &Site| ((s.x as f64 - x).abs()).max((s.z as f64 - z).abs()) - rad;
        // trails first: whatever a town does to the ground goes over them
        for t in [trail::TRAIL, trail::BROKEN, 0, 1, 2, 3, 7, 8, 9, 10, region::RUIN] {
            if t >= region::RUIN && !self.style.realms {
                continue;
            }
            let far = match t {
                region::RUIN => 130,
                trail::TRAIL | trail::BROKEN => trail::FAR,
                0 => self.town_reach(),
                1..=3 => 20,
                7 => 26,
                10 => deepwell::FAR,
                _ => 36,
            };
            let [a, b] = cells(x, z, rad + far as f64, self.cell(t));
            for i in a {
                for j in b.clone() {
                    if t == 0 {
                        let side = |v: i32, o: f64| ((v as f64 - o).abs() - rad).max(0.);
                        let far = |s: &Site| if self.style.realms { away(s) > s.radius + BEYOND as f64 } else { hypot(side(s.x, x), side(s.z, z)) > s.radius + 34. };
                        if self.site(m, (i, j)).is_none_or(|s| far(&s)) {
                            continue;
                        }
                    }
                    if t == region::RUIN && self.ruin(m, (i, j)).is_none_or(|s| away(&s) > s.radius + BEYOND as f64) {
                        continue;
                    }
                    // a trail only counts where it runs
                    if t == trail::TRAIL && !(0..2).any(|d| self.trail(m, (i, j), d).is_some_and(|l| l.near(x, z, rad + 6.))) || t == trail::BROKEN && self.lost(m, (i, j)).is_none_or(|l| !l.line.near(x, z, rad + 6.)) {
                        continue;
                    }
                    take(self.plan(m, t, (i, j)));
                }
            }
        }
        out
    }
    /// Does a building or town keep a tree of this reach away? Gen.built.
    pub fn built(&self, m: &mut Walker, x: i32, z: i32, r: i32) -> bool {
        self.plans_near(m, x as f64, z as f64, (r + 12) as f64, false).iter().any(|p| match p.about {
            About::Town(_) | About::Ruin(_) | About::Trail(_) => ((x - r) >> 1..=(x + r) >> 1).any(|i| ((z - r) >> 1..=(z + r) >> 1).any(|j| p.busy.contains(&(i, j)))),
            _ => {
                let [x0, x1, z0, z1] = p.reach;
                p.clear > 0. && hypot((x - p.at[0]) as f64, (z - p.at[2]) as f64) < p.clear + r as f64 || x + r >= x0 && x - r <= x1 && z + r >= z0 && z - r <= z1
            }
        })
    }
    /// The same for the first worlds, which only look at the trunk.
    pub fn taken(&self, m: &mut Walker, x: i32, z: i32) -> bool {
        self.plans_near(m, x as f64, z as f64, 26., false).iter().any(|p| match p.about {
            About::Town(_) | About::Ruin(_) | About::Trail(_) => p.busy.contains(&(x >> 1, z >> 1)),
            _ => p.clear > 0. && hypot((p.at[0] - x) as f64, (p.at[2] - z) as f64) < p.clear,
        })
    }
    /// Nothing big stands here: Gen.clear.
    pub fn clear(&self, m: &mut Walker, x: f64, z: f64, rad: f64) -> bool {
        self.plans_near(m, x, z, rad, false).is_empty() && !self.door(m, x, z, rad + 20.)
    }
}

impl Gen<'_> {
    /// Those that would touch a large town next door give way to it: Town.place.
    fn town_site(&mut self, (gx, gz): Cell) -> Option<Site> {
        let w = self.w;
        if w.style.realms {
            return self.realm_site((gx, gz));
        }
        if large_cell(w, (gx, gz))
            && let Some(s) = self.large((gx, gz))
        {
            return Some(s);
        }
        let s = self.small((gx, gz))?;
        for i in -1..=1 {
            for j in -1..=1 {
                let k = (gx + i, gz + j);
                if (i != 0 || j != 0)
                    && large_cell(w, k)
                    && let Some(b) = w.site(self.m, k)
                    && b.size == LARGE
                    && hypot((b.x - s.x) as f64, (b.z - s.z) as f64) < b.radius + s.radius + 45.
                {
                    return None;
                }
            }
        }
        Some(s)
    }

    /// The widest piece of gentle, dry land in the middle of the cell.
    fn large(&mut self, (gx, gz): Cell) -> Option<Site> {
        let w = self.w;
        let cc = w.spacing() as f64;
        let sea = SEA as f64;
        let mut r = Rng::of((w.n.hash(gx, gz, 723) * 4e9) as i64 as i32);
        let mut score = 7.;
        let mut best = None;
        'next: for _ in 0..44 {
            let x = ((gx as f64 + 0.22 + 0.56 * r.next()) * cc).floor();
            let z = ((gz as f64 + 0.22 + 0.56 * r.next()) * cc).floor();
            let c = *self.column(x, z);
            if c.h < sea + 4. || c.edge < 14. || c.mm > 0.06 {
                continue;
            }
            let h = c.h;
            let (mut sum, mut wet) = (0., 0);
            for ring in 0..4 {
                for i in 0..8 {
                    let a = i as f64 * 0.7854 + ring as f64 * 0.39;
                    let d = [20., 62., 105., 150.][ring];
                    let c = *self.column(x + cos(a) * d, z + sin(a) * d);
                    if c.h < sea + 2. || c.edge < 4. {
                        if ring == 0 {
                            continue 'next;
                        }
                        wet += 1;
                    } else {
                        let k = (c.h - h).abs();
                        if ring == 0 && k > 5. {
                            continue 'next;
                        }
                        sum += k / (8. * (1. + ring as f64 * 0.35));
                    }
                }
            }
            let mut s = sum * 0.42 + wet as f64 * 0.5;
            if wet > 7 || s >= score {
                continue;
            }
            if w.chasms_near(self.m, x, z, 230.).iter().any(|q| hypot(q[0] - x, q[1] - z) < q[2] + 175.) {
                continue;
            }
            // a needle of rock slips through so few points: look again, every fourteen metres
            let mut steep = 0;
            let mut d = 28.;
            while d < 165. {
                let n = (d * 6.283 / 14.) as i32;
                for i in 0..n {
                    let q = i as f64 * 6.283 / n as f64;
                    let y = self.column(x + cos(q) * d, z + sin(q) * d).h;
                    if y > h + 7. + d * 0.07 || y < h - 9. - d * 0.07 {
                        steep += if d < 90. { 2 } else { 1 };
                    }
                }
                d += 14.;
            }
            if steep > 100 {
                continue;
            }
            s += steep as f64 * 0.05;
            if s >= score {
                continue;
            }
            score = s;
            best = Some((x as i32, z as i32, c.bio, h));
        }
        let (x, z, bio, top) = best?;
        let y = (top - 0.5).floor() as i32;
        let mut style = if court(bio) { houses::COURT } else { houses::style(bio, y > SEA + 62) };
        if style == houses::STEPPE || style == houses::CAMP {
            style = houses::VALE;
        }
        Some(self.settled(Site { x, y, z, size: LARGE, bio, radius: 170., seed: (w.n.hash(gx, gz, 704) * 2e9) as i32, style, colors: [0; 2], foe: Kind::Gruk, lair: 0., folk: -1 }))
    }

    fn small(&mut self, (gx, gz): Cell) -> Option<Site> {
        let w = self.w;
        let cc = w.spacing() as f64;
        let sea = SEA as f64;
        let frontier = w.style.frontier;
        let mut r = Rng::of((w.n.hash(gx, gz, 700) * 4e9) as i64 as i32);
        if w.n.hash(gx, gz, 705) > if frontier { 0.97 } else { 0.84 } {
            return None;
        }
        let mut best = None;
        let mut score = 7.5;
        for _ in 0..w.style.villages * if frontier { 2 } else { 1 } {
            if score <= 2.4 {
                break;
            }
            let x = ((gx as f64 + 0.14 + 0.72 * r.next()) * cc).floor();
            let z = ((gz as f64 + 0.14 + 0.72 * r.next()) * cc).floor();
            let c = *self.column(x, z);
            if c.h < sea + 3. || c.edge < 9. || c.mm > 0.12 {
                continue;
            }
            let h = c.h;
            let (mut rough, mut far, mut wet): (f64, f64, i32) = (0., 0., 0);
            for i in 0..8 {
                if rough >= 6. {
                    break;
                }
                let a = i as f64 * 0.7854;
                let y = self.column(x + cos(a) * 18., z + sin(a) * 18.).h;
                if y < sea + 1.5 {
                    rough = 99.;
                }
                rough = rough.max((y - h).abs());
            }
            if rough > 5.5 {
                continue;
            }
            for i in 0..8 {
                let a = i as f64 * 0.7854 + 0.39;
                let c = self.column(x + cos(a) * 44., z + sin(a) * 44.);
                if c.h < sea + 2. || c.edge < 3. {
                    wet += 1;
                } else {
                    far += (c.h - h).abs() / 8.;
                }
            }
            let s = rough + far * 0.55 + wet as f64 * 0.45;
            if s >= score || wet > 3 {
                continue;
            }
            if w.chasms_near(self.m, x, z, 90.).iter().any(|q| hypot(q[0] - x, q[1] - z) < q[2] + 60.) {
                continue;
            }
            // craters and the pools of floating islands keep away from villages themselves
            score = s;
            best = Some((x as i32, z as i32, c.bio, h));
        }
        let (x, z, bio, h) = best?;
        let y = (h - 0.5).floor() as i32;
        let k = w.n.hash(gx, gz, 703);
        let mut size = if score > 5.5 || k < 0.12 {
            0
        } else if k < 0.52 {
            1
        } else {
            2
        };
        let mut style = houses::style(bio, y > SEA + 62);
        if frontier {
            if k < 0.19 {
                style = houses::CAMP;
                size = 0;
            } else if k > 0.80 || court(bio) {
                style = houses::COURT;
            }
        }
        let radius = (64 + size * 18) as f64;
        Some(self.settled(Site { x, y, z, size, bio, radius, seed: (w.n.hash(gx, gz, 704) * 2e9) as i32, style, colors: [0; 2], foe: Kind::Gruk, lair: 0., folk: -1 }))
    }
    /// Its state and who troubles it.
    pub fn settled(&self, mut s: Site) -> Site {
        let n = &self.w.n;
        s.colors = state(n, s.x as f64, s.z as f64);
        let danger = n.hash(s.x, s.z, 709);
        let (most, first, other) = match s.bio {
            7..=9 => (0.6, Kind::Wolf, Kind::Boneling),
            4 | BADLANDS => (0.5, Kind::Boneling, Kind::Gruk),
            MARSH | ELDER | 1 | 6 => (0.5, Kind::Glob, Kind::Boneling),
            _ => (0.7, Kind::Gruk, Kind::Boneling),
        };
        s.foe = if danger < most { first } else { other };
        s.lair = n.hash(s.x, s.z, 710) * PI * 2.;
        s
    }

    // ------------------------------------------------------------ dungeons
    /// The lair behind the trouble of a town: a few hundred steps away on the side its people point to.
    fn lair(&mut self, t: Arc<Site>, (gx, gz): Cell) -> Option<Den> {
        use super::ids::Den as D;
        for i in 0..30 {
            let a = t.lair + if i & 1 == 0 { 1. } else { -1. } * (i / 5) as f64 * 0.16;
            let d = t.radius + 105. + (i * 37 % 5 * 33) as f64;
            let x = (t.x as f64 + cos(a) * d) as i32;
            let z = (t.z as f64 + sin(a) * d) as i32;
            if !self.fits(x, z) {
                continue;
            }
            let mut near = false;
            for q in -1..=1 {
                for p in -1..=1 {
                    if (p != 0 || q != 0)
                        && let Some(o) = self.w.site(self.m, (gx + p, gz + q))
                    {
                        near |= hypot((o.x - x) as f64, (o.z - z) as f64) < d + 110.;
                    }
                }
            }
            if near {
                continue;
            }
            let seed = t.seed ^ 0x5bd1e995;
            let mut r = Rng::of(seed);
            let bio = self.column(x as f64, z as f64).bio;
            let cold = bio == 7 || bio == 8;
            let kind = match t.foe {
                Kind::Wolf => D::Den,
                Kind::Boneling if cold => D::Ice,
                Kind::Boneling => if bio == 4 || bio == MARSH || r.next() < 0.3 { D::Temple } else { D::Crypt },
                Kind::Glob => D::Roots,
                _ => if r.next() < 0.55 { D::Fort } else { D::Mine },
            };
            let might = (0.12 + t.size as f64 * 0.13 + r.next() * 0.2 + hypot(x as f64, z as f64) / 16000.).min(1.3);
            return Some(self.done(kind, seed, might, t.foe, x, z, &mut r, Some(t)));
        }
        None
    }

    /// Old places that trouble nobody because nobody lives near.
    fn wild(&mut self, (gx, gz): Cell) -> Option<Den> {
        use super::ids::Den as D;
        let w = self.w;
        if w.n.hash(gx, gz, 730) > 0.74 {
            return None;
        }
        let mut r = Rng::of((w.n.hash(gx, gz, 731) * 4e9) as i64 as i32);
        'next: for _ in 0..9 {
            let x = ((gx as f64 + 0.1 + 0.8 * r.next()) * WILD as f64) as i32;
            let z = ((gz as f64 + 0.1 + 0.8 * r.next()) * WILD as f64) as i32;
            if x.wrapping_mul(x).wrapping_add(z.wrapping_mul(z)) < 40000 || !self.fits(x, z) {
                continue;
            }
            let [a, b] = cells(x as f64, z as f64, 560., w.spacing());
            for p in a {
                for q in b.clone() {
                    if w.den(self.m, 0, (p, q)).is_some_and(|o| hypot((o.x - x) as f64, (o.z - z) as f64) < 175.) {
                        continue 'next;
                    }
                }
            }
            let c = *self.column(x as f64, z as f64);
            let l: &[D] = match if c.mm > 0.3 { 9 } else { c.bio } {
                7 | 8 => &[D::Ice, D::Ice, D::Crypt, D::Fort, D::Tower],
                9 => &[D::Mine, D::Crystal, D::Forge, D::Tower, D::Crystal],
                4 | 5 | BADLANDS => &[D::Temple, D::Hive, D::Forge, D::Mine, D::Crypt, D::Temple],
                1 | 6 | ELDER => &[D::Roots, D::Roots, D::Temple, D::Crypt, D::Crystal],
                MARSH => &[D::Temple, D::Crypt, D::Roots],
                GLADE | 3 => &[D::Crystal, D::Roots, D::Tower, D::Temple],
                _ => &[D::Fort, D::Crypt, D::Mine, D::Tower, D::Forge, D::Crystal],
            };
            let mut kind = l[r.index(l.len())];
            let seed = (r.next() * 2e9) as i32;
            if w.style.wilds && !w.style.realms && w.n.hash(x, z, 795) < 0.15 {
                kind = D::Bunker;
            }
            let foe = match kind {
                D::Den => Kind::Wolf,
                D::Crypt | D::Temple | D::Ice | D::Tower => Kind::Boneling,
                D::Fort | D::Mine => Kind::Gruk,
                D::Hive => Kind::Skitter,
                _ => Kind::Glob,
            };
            let might = (0.22 + r.next() * 0.5 + hypot(x as f64, z as f64) / 12000.).min(1.4);
            return Some(self.done(kind, seed, might, foe, x, z, &mut r, None));
        }
        None
    }

    /// Places under places: the way in lies on the floor of a cave, so only those who go down find it.
    fn cave_den(&mut self, (gx, gz): Cell) -> Option<Den> {
        use super::ids::Den as D;
        let w = self.w;
        if w.n.hash(gx, gz, 740) > 0.86 {
            return None;
        }
        let mut r = Rng::of((w.n.hash(gx, gz, 741) * 4e9) as i64 as i32);
        for _ in 0..18 {
            let x = ((gx as f64 + 0.13 + 0.74 * r.next()) * CAVES as f64) as i32;
            let z = ((gz as f64 + 0.13 + 0.74 * r.next()) * CAVES as f64) as i32;
            if x.wrapping_mul(x).wrapping_add(z.wrapping_mul(z)) < 150 * 150 {
                continue;
            }
            let (fx, fz) = (x as f64, z as f64);
            let c: Col = *self.column(fx + 0.5, fz + 0.5);
            let lo = 38;
            let n = (c.h - 26.).min(330.) as i32 - lo;
            if n < 3 || c.h < (SEA + 4) as f64 || c.edge < 10. {
                continue;
            }
            let from = r.n(n);
            let open = |y: f64| cave(w, &c, fx + 0.5, y, fz + 0.5);
            let Some(y) = (0..n).map(|k| lo + (from + k) % n).find(|&q| {
                let q = q as f64;
                open(q + 1.5) < -0.8 && open(q - 0.5) > 0. && open(q + 0.5) < 0. && open(q + 4.) < 0.
            }) else {
                continue;
            };
            let around = (0..8).filter(|&k| cave(w, &c, fx + cos(k as f64 * 0.7854) * 6., y as f64 + 2., fz + sin(k as f64 * 0.7854) * 6.) < 0.).count();
            if around < 3 || w.chasms_near(self.m, fx, fz, 150.).iter().any(|q| hypot(q[0] - fx, q[1] - fz) < 130.) || w.door(self.m, fx, fz, 175.) {
                continue;
            }
            let bio = if c.mm > 0.3 { 9 } else { c.bio };
            let l: &[D] = match bio {
                9 => &[D::Hive, D::Hive, D::Crystal, D::Mine, D::Forge, D::Crypt],
                7 | 8 => &[D::Hive, D::Ice, D::Crypt, D::Ice],
                6 | MARSH | ELDER => &[D::Hive, D::Roots, D::Crypt, D::Temple],
                4 | BADLANDS => &[D::Hive, D::Hive, D::Forge, D::Temple],
                _ => &[D::Hive, D::Hive, D::Mine, D::Crystal, D::Crypt, D::Forge],
            };
            let kind = l[r.index(l.len())];
            let seed = (r.next() * 2e9) as i32;
            let foe = match kind {
                D::Crypt | D::Temple | D::Ice => Kind::Boneling,
                D::Mine => Kind::Gruk,
                D::Hive => Kind::Skitter,
                _ => Kind::Glob,
            };
            let might = (0.28 + r.next() * 0.45 + hypot(fx, fz) / 12000. + (c.h - y as f64) / 900.).min(1.4);
            let s = self.done(kind, seed, might, foe, x, z, &mut r, None);
            return Some(Den { y: y - 1, deep: true, ..s });
        }
        None
    }

    fn done(&mut self, kind: super::ids::Den, seed: i32, might: f64, foe: Kind, x: i32, z: i32, r: &mut Rng, town: Option<Arc<Site>>) -> Den {
        let y = (self.column(x as f64, z as f64).h - 0.5).floor() as i32;
        let names = [r.n(FIRST_NAMES), r.n(NAMES), if kind == super::ids::Den::Bunker { 2 + r.n(97) } else { 0 }];
        Den { x, y, z, seed, kind, names, might, foe, town, cell: [0; 3], deep: false }
    }

    /// Level ground for the entrance, away from water, chasms and towns, and a hill to dig into.
    fn fits(&mut self, x: i32, z: i32) -> bool {
        let w = self.w;
        let (x, z) = (x as f64, z as f64);
        let c = *self.column(x, z);
        let h = c.h;
        if h < (SEA + 6) as f64 || c.edge < 17. || c.mm > 0.75 || w.near_site(self.m, x, z, 30.) || w.ruins_near(self.m, x, z, 30.) {
            return false;
        }
        for i in 0..8 {
            let a = i as f64 * 0.7854;
            let c = self.column(x + cos(a) * 8., z + sin(a) * 8.);
            if (c.h - h).abs() > 2.6 || c.edge < 8. {
                return false;
            }
        }
        let low = (0..16)
            .filter(|&i| {
                let (a, d) = (i as f64 * 0.7854, if i < 8 { 30. } else { 52. });
                self.column(x + cos(a) * d, z + sin(a) * d).h < h - 9.
            })
            .count();
        low <= 5 && !w.chasms_near(self.m, x, z, 150.).iter().any(|q| hypot(q[0] - x, q[1] - z) < 130.)
        // craters and the pools of floating islands keep away themselves
    }
}
