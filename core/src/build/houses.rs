//! Furnished buildings: homes, workshops for every trade, main halls, gates and towers, in the building style of a region. Houses.java
//! does the same: change both. The origin is the ground cell in front of the door; a building extends towards -z.
use super::blueprint::{Blueprint, spin};
use super::facts::{Facts, at, sh};
use super::ids::*;
use crate::cover::{BADLANDS, ELDER, GLADE, MARSH, MOOR};
use crate::exact::hypot;
use crate::java_random::Random;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Roof {
    Gable,
    Hip,
    Flat,
    Pagoda,
    Cone,
    Dome,
}

/// What the people of a region build with. Lists are chosen from at random.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub town: &'static str,
    pub posts: &'static [i32],
    pub walls: &'static [i32],
    pub bases: &'static [i32],
    pub floors: &'static [i32],
    pub roofs: &'static [i32],
    pub shapes: &'static [Roof],
    pub hall: Roof,
    pub round: f64,
}
/// In the order of Houses.ALL in Java.
const STYLES: [Style; 10] = [CAMP, COURT, VALE, HILL, PINE, DESERT, BLOSSOM, FEN, STEPPE, GROVE];
impl Style {
    pub fn number(&self) -> i32 {
        STYLES.iter().position(|s| s == self).unwrap() as i32
    }
}
impl PartialEq for Style {
    fn eq(&self, o: &Style) -> bool {
        self.town == o.town
    }
}
pub const CAMP: Style = Style {
    town: "stone camp",
    posts: &[LOG_OAK, COBBLE],
    walls: &[DIRT, COBBLE, LOG_OAK],
    bases: &[STONE],
    floors: &[PATH],
    roofs: &[THATCH],
    shapes: &[Roof::Gable],
    hall: Roof::Gable,
    round: 0.,
};
pub const COURT: Style = Style {
    town: "high court",
    posts: &[MARBLE],
    walls: &[PLASTER, BR_STONE],
    bases: &[BR_SLATE],
    floors: &[P_BIRCH],
    roofs: &[ROOF_BLUE, ROOF_TEAL],
    shapes: &[Roof::Hip, Roof::Dome],
    hall: Roof::Dome,
    round: 0.2,
};
pub const VALE: Style = Style {
    town: "market town",
    posts: &[LOG_OAK, LOG_OAK, LOG_BIRCH],
    walls: &[PLASTER, TIMBER, PLASTER],
    bases: &[COBBLE, BR_STONE],
    floors: &[P_OAK, P_BIRCH],
    roofs: &[ROOF_RED, ROOF_BLUE, THATCH, ROOF_TEAL],
    shapes: &[Roof::Gable, Roof::Gable, Roof::Hip],
    hall: Roof::Gable,
    round: 0.08,
};
pub const HILL: Style = Style {
    town: "stone town",
    posts: &[BR_SLATE, BR_STONE],
    walls: &[BR_STONE, COBBLE, BR_STONE, BR_MOSSY],
    bases: &[BR_SLATE, COBBLE],
    floors: &[P_OAK, P_PINE],
    roofs: &[ROOF_BLUE, ROOF_BLUE, THATCH],
    shapes: &[Roof::Gable, Roof::Hip, Roof::Gable],
    hall: Roof::Hip,
    round: 0.18,
};
pub const PINE: Style = Style {
    town: "timber hold",
    posts: &[LOG_PINE],
    walls: &[P_PINE, LOG_PINE, TIMBER],
    bases: &[COBBLE, BR_SLATE],
    floors: &[P_PINE],
    roofs: &[THATCH, ROOF_BLUE, THATCH],
    shapes: &[Roof::Gable],
    hall: Roof::Gable,
    round: 0.,
};
pub const DESERT: Style = Style {
    town: "oasis town",
    posts: &[BR_SAND, BR_CLAY],
    walls: &[BR_SAND, PLASTER, BR_SAND],
    bases: &[BR_CLAY, BR_SAND],
    floors: &[BR_CLAY, P_PALM],
    roofs: &[BR_SAND, ROOF_TEAL],
    shapes: &[Roof::Flat, Roof::Flat, Roof::Dome],
    hall: Roof::Dome,
    round: 0.12,
};
pub const BLOSSOM: Style = Style {
    town: "garden town",
    posts: &[LOG_CHERRY],
    walls: &[PLASTER, P_CHERRY, PLASTER],
    bases: &[MARBLE, BR_STONE],
    floors: &[P_CHERRY, P_BIRCH],
    roofs: &[ROOF_TEAL, ROOF_RED, ROOF_BLUE],
    shapes: &[Roof::Pagoda, Roof::Pagoda, Roof::Hip],
    hall: Roof::Pagoda,
    round: 0.05,
};
pub const FEN: Style = Style {
    town: "reed village",
    posts: &[LOG_PALM, LOG_BIRCH],
    walls: &[P_PALM, TIMBER, P_BIRCH],
    bases: &[COBBLE, BR_MOSSY],
    floors: &[P_PALM, P_BIRCH],
    roofs: &[THATCH],
    shapes: &[Roof::Hip, Roof::Gable],
    hall: Roof::Gable,
    round: 0.40,
};
pub const STEPPE: Style = Style {
    town: "camp",
    posts: &[LOG_OAK, LOG_PALM],
    walls: &[WOOL, PLASTER, TIMBER],
    bases: &[BR_CLAY, COBBLE],
    floors: &[P_OAK],
    roofs: &[THATCH, WOOL_RED, WOOL_GOLD],
    shapes: &[Roof::Gable, Roof::Hip],
    hall: Roof::Gable,
    round: 0.65,
};
pub const GROVE: Style = Style {
    town: "elder grove",
    posts: &[ANCIENTWOOD | PLACED, LOG_BIRCH],
    walls: &[P_BIRCH, BR_MOSSY, PLASTER],
    bases: &[BR_MOSSY, COBBLE],
    floors: &[P_BIRCH],
    roofs: &[ROOF_TEAL, THATCH],
    shapes: &[Roof::Hip, Roof::Pagoda],
    hall: Roof::Pagoda,
    round: 0.55,
};
/// How a region builds; high is a place in the hills.
pub fn style(bio: i32, high: bool) -> Style {
    match bio {
        3 | GLADE => BLOSSOM,
        4 | BADLANDS => DESERT,
        5 => STEPPE,
        6 | 10 | MARSH => FEN,
        7 | 8 => PINE,
        MOOR | 9 => HILL,
        ELDER | 1 => GROVE,
        _ => if high { HILL } else { VALE },
    }
}

/// A finished building: its blocks, who lives there, where the keeper works (x, y, z, side they face) and the beds. Houses.Plan.
#[derive(Clone)]
pub struct House {
    pub b: Blueprint,
    pub job: Job,
    pub work: Option<[i32; 4]>,
    pub beds: Vec<[i32; 4]>,
    pub folk: Vec<Job>,
    /// Where the guards of the house stand: x, y, z, side.
    pub posts: Vec<[i32; 4]>,
    /// Tops of chimneys.
    pub smoke: Vec<[i32; 4]>,
    /// Cells that shut a gate: x, y, z, voxel.
    pub bars: Vec<[i32; 4]>,
    pub x0: i32,
    pub x1: i32,
    pub z0: i32,
    pub z1: i32,
    /// For realm/: furnished rooms, and whether everybody can get everywhere.
    pub rooms: i32,
    pub sound: bool,
}

impl House {
    pub fn new(job: Job) -> House {
        House { b: Blueprint::default(), job, work: None, beds: vec![], folk: vec![], posts: vec![], smoke: vec![], bars: vec![], x0: 0, x1: 0, z0: 0, z1: 1, rooms: 0, sound: true }
    }
    pub fn turned(&self, f: &Facts, turns: i32) -> House {
        let all = |l: &[[i32; 4]]| l.iter().map(|&q| turn(q, turns)).collect::<Vec<_>>();
        let bar = |q: &[i32; 4]| {
            let w = turn(*q, turns);
            [w[0], w[1], w[2], f.turned(q[3], turns)]
        };
        let (a, c) = (spin(self.x0, self.z0, turns & 3), spin(self.x1, self.z1, turns & 3));
        House {
            b: self.b.rotated(f, turns),
            job: self.job,
            work: self.work.map(|q| turn(q, turns)),
            beds: all(&self.beds),
            folk: self.folk.clone(),
            posts: all(&self.posts),
            smoke: all(&self.smoke),
            bars: self.bars.iter().map(bar).collect(),
            x0: a.0.min(c.0),
            x1: a.0.max(c.0),
            z0: a.1.min(c.1),
            z1: a.1.max(c.1),
            rooms: self.rooms,
            sound: self.sound,
        }
    }
}
/// A place that looks to a side, by quarter turns.
fn turn([x, y, z, mut s]: [i32; 4], turns: i32) -> [i32; 4] {
    let (x, z) = spin(x, z, turns & 3);
    for _ in 0..turns & 3 {
        s = [2, 3, 1, 0][(s & 3) as usize];
    }
    [x, y, z, s]
}
/// The dye closest to a colour: Props.dye.
pub fn dye(c: i32) -> i32 {
    let (mut best, mut bd) = (0, 1e9);
    for (i, d) in DYE.iter().enumerate() {
        let q = |s: i32| ((d >> s & 255) - (c >> s & 255)) as f64;
        let (r, g, b) = (q(16), q(8), q(0));
        let d = r * r * 0.8 + g * g * 1.3 + b * b * 0.7;
        if d < bd {
            (bd, best) = (d, i as i32);
        }
    }
    best
}

pub struct Houses<'a> {
    f: &'a Facts,
    s: Style,
    /// Whoever draws houses goes on with the same numbers.
    pub r: Random,
    dye_a: i32,
    dye_b: i32,
    wool: i32,
    b: Blueprint,
    p: House,
    post: i32,
    wall: i32,
    base: i32,
    floor: i32,
    roof: i32,
    trim: i32,
    /// Does the roof come down over the door?
    eave: bool,
    /// Chooses between plain and pretty furniture without touching the plan of the house.
    own: Random,
    plans: i32,
}

// ------------------------------------------------------------ roofs for others who draw
pub fn cone(f: &Facts, b: &mut Blueprint, cx: i32, cz: i32, q: f64, y: i32, step: f64, id: i32, tip: i32) {
    let mut h = Houses::new(f, VALE, Random::new(1), 0, 0);
    h.b = std::mem::take(b);
    h.cone(cx, cz, q, y, step, id, tip);
    *b = h.b;
}
/// Over x0, x1, z0, z1, with the roof, its edge and the wall below it.
pub fn cover(f: &Facts, b: &mut Blueprint, form: Roof, [x0, x1, z0, z1]: [i32; 4], y: i32, roof: i32, trim: i32, wall: i32) {
    let mut h = Houses::new(f, VALE, Random::new(x0 as i64 * 31 + z0 as i64), 0, 0);
    h.b = std::mem::take(b);
    h.roof = roof;
    h.trim = trim;
    h.post = trim;
    h.wall = wall;
    h.floor = P_OAK;
    h.cover(x0, x1, z0, z1, y, form, wall);
    *b = h.b;
}
pub fn inside(x: i32, z: i32, q: i32) -> bool {
    ((x * x + z * z) as f64) < (q as f64 + 0.45) * (q as f64 + 0.45)
}
/// Does it need more than its own place?
fn wide(id: i32) -> bool {
    home::WIDE.contains(&id)
}

impl<'a> Houses<'a> {
    /// a and b are the colours of the state.
    pub fn new(f: &'a Facts, s: Style, r: Random, a: i32, b: i32) -> Houses<'a> {
        let (dye_a, dye_b) = (dye(a), dye(b));
        let wool = match dye_a {
            1 | 13 | 7 => WOOL_RED,
            3 | 0 => WOOL_GOLD,
            _ => WOOL_BLUE,
        };
        let p = House::new(Job::Villager);
        Houses { f, s, r, dye_a, dye_b, wool, b: Blueprint::default(), p, post: 0, wall: 0, base: 0, floor: 0, roof: 0, trim: 0, eave: false, own: Random::new(1), plans: 0 }
    }
    fn any(&mut self, a: &[i32]) -> i32 {
        a[self.r.index(a.len() as i32) as usize]
    }
    fn one(&mut self, l: &[i32]) -> i32 {
        l[self.own.index(l.len() as i32) as usize]
    }
    /// Every home is furnished a little differently: some have what the workshops of Hearthvale make.
    fn alt(&mut self, id: i32) -> i32 {
        if self.own.index(10) < 3 {
            return id;
        }
        return match id {
            CHEST => self.one(&[home::HONEYCOMB_HUTCH, home::PANTRY_CUPBOARD, home::ORCHARD_SIDEBOARD, home::LAVENDER_PRESS]),
            FURNACE => self.one(&[home::ROSEHIP_RANGE, home::ROSEHIP_RANGE, home::INGLENOOK_HEARTH]),
            SHELF => if self.own.index(3) > 0 { id } else { self.one(&[home::BOOK_NOOK, home::CLOVER_DESK]) },
            prop::CHAIR => self.one(&[home::QUILTED_ROCKER, home::PUMPKIN_CHAIR, home::BRAIDED_FOOTSTOOL]),
            prop::BARREL => self.one(&[home::BUTTER_CHURN, home::MOUSE_PANTRY, home::SLIPPER_BENCH]),
            prop::VASES => self.one(&[home::ROSEWOOD_VANITY, home::COTTAGE_CLOCK, home::MOSSY_WASHSTAND]),
            prop::TABLE => self.one(&[home::ROUND_TEA_TABLE, home::BAKERS_ISLAND]),
            prop::CRATE => if self.own.yes() { id } else { self.one(&[home::MOUSE_PANTRY, home::CAT_HEARTH_BASKET]) },
            _ => id,
        };
    }
    /// Hands the building over.
    fn finished(&mut self) -> House {
        let mut p = std::mem::replace(&mut self.p, House::new(Job::Villager));
        p.b = std::mem::take(&mut self.b);
        p
    }
    fn begin(&mut self, job: Job) {
        self.own = Random::new(job as i64 * 7919 + self.dye_a as i64 * 131 + self.dye_b as i64 * 17 + self.plans as i64 * 104729);
        self.plans += 1;
        self.b = Blueprint::default();
        self.p = House::new(job);
        self.post = self.any(&self.s.posts);
        self.wall = self.any(&self.s.walls);
        self.base = self.any(&self.s.bases);
        self.floor = self.any(&self.s.floors);
        self.roof = self.any(&self.s.roofs);
        if self.wall == self.post {
            self.post = LOG_OAK;
        }
        self.trim = if self.s == HILL { P_PINE } else if self.s == DESERT { BR_CLAY } else if self.s == FEN { LOG_PALM } else if self.s == GROVE { LOG_BIRCH } else if self.s == BLOSSOM { LOG_CHERRY } else if self.s == PINE { LOG_PINE } else { LOG_OAK };
    }
    /// Draws the building a trade needs.
    pub fn build(&mut self, job: Job) -> House {
        match job {
            Job::Elder => self.hall(),
            Job::Ruler => self.manor(),
            Job::Smith => self.smithy(),
            Job::Enchanter => self.spire(),
            Job::Miller => self.windmill(),
            Job::Innkeeper => self.inn(),
            Job::Merchant => self.stall(Job::Merchant, true),
            Job::Stargazer => self.observatory(),
            Job::Guard => self.watch(),
            Job::Farmer => self.barn(),
            _ => if self.r.next() < self.s.round { self.round(job, 4, Roof::Cone) } else { self.house(job) },
        }
    }
    /// A weathercock on the ridge: always for those who live by the weather, now and then for others.
    fn vane(&mut self) {
        let must = match self.p.job {
            Job::Farmer | Job::Fisher | Job::Miller | Job::Hunter | Job::Beekeeper | Job::Elder => true,
            _ => false,
        };
        if !must && self.own.index(6) > 0 {
            return;
        }
        let mut best: Option<[i32; 4]> = None;
        let mut least: f64 = 1e9;
        let mut top: i32 = -9;
        for c in self.b.cells.clone() {
            if self.f.k(c[3] & 255) == K_CUBE {
                top = top.max(c[1]);
            }
        }
        if top < 4 {
            return;
        }
        for c in self.b.cells.clone() {
            if c[1] != top || self.f.k(c[3] & 255) != K_CUBE || c[3] & 255 == CRYSTAL_CYAN || self.f.k(self.b.get(c[0], top + 1, c[2]) & 255) != K_AIR {
                continue;
            }
            let d = hypot(c[0] as f64 - (self.p.x0 + self.p.x1) as f64 / 2.0, c[2] as f64 - (self.p.z0 + self.p.z1) as f64 / 2.0);
            if d < least {
                least = d;
                best = Some(c);
            }
        }
        let Some(best) = best else {
            return;
        };
        if self.b.get(best[0], top, best[2]) >> 8 & 127 == S_FENCE {
            return;
        }
        for c in self.b.cells.clone() {
            if c[1] >= top && c[3] & 255 >= prop::VANE && c[3] & 255 <= prop::PENNANT && (c[0] - best[0]).abs() + (c[2] - best[2]).abs() < 3 {
                return;
            }
        }
        self.b.set(best[0], top + 1, best[2], at(prop::VANE, self.own.index(4), 0));
    }
    fn house(&mut self, job: Job) -> House {
        self.begin(job);
        let w = 7 + 2 * self.r.index(if job == Job::Villager { 2 } else { 3 });
        let d = 7 + 2 * self.r.index(2);
        let floors = if self.r.index(5) < (if self.s == PINE || self.s == STEPPE || self.s == FEN { 1 } else { 3 }) { 2 } else { 1 };
        let f = self.s.shapes[self.r.index(self.s.shapes.len() as i32) as usize];
        self.shell(w, d, floors, f);
        let x1 = w / 2;
        if floors == 2 {
            self.stairs(x1 - 1, -d + 1);
        }
        let v1 = &self.trade(job);
        self.room(-x1 + 1, x1 - 1, -d + 1, -2, 0, v1, if floors == 2 { x1 - 1 } else { 99 });
        let porch = floors == 1 && (f == Roof::Gable || f == Roof::Hip) && self.r.index(5) < 3;
        self.front(job, x1, porch);
        if porch {
            self.porch();
        }
        if floors == 2 && f == Roof::Gable && self.r.index(5) < 3 {
            self.balcony();
        }
        self.yard(job, x1, d);
        if f == Roof::Gable || f == Roof::Hip {
            self.shed(x1, d);
        }
        self.beds(job, -x1 + 1, x1 - 1, -d + 1, if job.kind() == 3 { 2 } else { 1 });
        self.done(x1 + 1, d + 1)
    }
    fn done(&mut self, half: i32, deep: i32) -> House {
        self.p.x0 = -half;
        self.p.x1 = half;
        self.p.z0 = -deep;
        self.b.set(0, -1, 0, self.base);
        self.dress();
        self.vane();
        self.finished()
    }
    /// Walls with posts and windows, floors and a roof.
    fn shell(&mut self, w: i32, d: i32, floors: i32, f: Roof) {
        let x1 = w / 2;
        let x0 = -x1;
        let z0 = -d;
        let z1: i32 = -1;
        self.b.fill([x0, -1, z0], [x1, -1, z1], self.base);
        self.b.fill([x0 + 1, -1, z0 + 1], [x1 - 1, -1, z1 - 1], self.floor);
        let up = self.any(&self.s.walls);
        for k in 0..floors {
            let y = k * 4;
            let front = if k == 1 && f != Roof::Flat && f != Roof::Dome { z1 + 1 } else { z1 };
            if k > 0 {
                self.b.fill([x0, y - 1, z0], [x1, y - 1, front], if self.base == MARBLE { MARBLE } else { self.post });
                self.b.fill([x0 + 1, y - 1, z0 + 1], [x1 - 1, y - 1, front - 1], self.floor);
                if front > z1 {
                    {
                        let mut x = x0;
                        while x <= x1 {
                            if x.abs() > 1 {
                                self.b.set(x, y - 2, front, at(prop::CORBEL, 3, 0));
                            }
                            x += (2_i32).max(x1);
                        }
                    }
                }
            }
            self.b.walls([x0, x1, z0, front], y, y + 2, self.post, if k == 0 { self.base } else { 0 }, if k == 0 { self.wall } else { up });
            for x in x0 + 1..x1 {
                if x.abs() % 2 != 0 || x.abs() < 2 && k == 0 {
                    continue;
                }
                self.pane(x, y + 1, front, true);
                if self.r.index(4) > 0 {
                    self.pane(x, y + 1, z0, true);
                }
            }
            for z in (z0 + 2..front).step_by(2) {
                self.pane(x0, y + 1, z, false);
                self.pane(x1, y + 1, z, false);
            }
            if k == 0 && w >= 9 {
                for x in [-1_i32, 1] {
                    self.b.set(x, 0, z1, self.post);
                    self.b.set(x, 1, z1, self.post);
                    self.b.set(x, 2, z1, self.post);
                }
            }
        }
        self.b.fill([-1, 0, 0], [1, 2, 1], AIR);
        self.b.door(0, 0, z1, 3);
        let y = floors * 4 - 1;
        let front = if floors == 2 && f != Roof::Flat && f != Roof::Dome { 0 } else { z1 };
        self.cover(x0, x1, z0, front, y, f, up);
        // a chimney on the side of the hearth
        if f != Roof::Flat && f != Roof::Dome {
            let top = y + (if f == Roof::Gable { x1.min(d / 2) + 1 } else { 3 });
            let cz = z0 + 2 + self.r.index(2);
            let st = if self.base == MARBLE { BR_STONE } else { self.base };
            let wide = floors * 4 - 2;
            for q in 0..=top {
                self.b.set(x0 - 1, q, cz, if q > wide + 1 && q < top { BR_CLAY } else { st });
            }
            // a broad hearth that narrows on the way up
            for q in 0..wide {
                self.b.set(x0 - 1, q, cz + 1, st);
            }
            self.b.set(x0 - 1, wide, cz + 1, sh(st, S_SLOPE + 2));
            self.b.set(x0 - 1, top + 1, cz, at(prop::CHIMNEYPOT, 3, 0));
            self.p.smoke.push([x0 - 1, top + 1, cz, 3]);
        }
    }
    fn pane(&mut self, x: i32, y: i32, z: i32, along_x: bool) {
        self.b.set(x, y, z, sh(GLASS, if along_x { S_PANEL_X } else { S_PANEL_Z }));
    }
    fn cover(&mut self, x0: i32, x1: i32, z0: i32, z1: i32, y: i32, f: Roof, end: i32) {
        self.eave = true;
        match f {
            Roof::Gable => {
                let mut along_x = x1 - x0 > z1 - z0 || x1 - x0 == z1 - z0 && self.r.yes();
                if (if along_x { z1 - z0 } else { x1 - x0 }) % 2 != 0 {
                    along_x = !along_x;
                }
                if (if along_x { z1 - z0 } else { x1 - x0 }) % 2 != 0 {
                    self.hip(x0, x1, z0, z1, y, 1, 99);
                } else {
                    self.eave = along_x;
                    self.gable(x0, x1, z0, z1, y, along_x, end);
                    self.dormers(x0, x1, z0, z1, y, along_x, end);
                }
            },
            Roof::Hip | Roof::Cone => { self.hip(x0, x1, z0, z1, y, 1, 99); },
            Roof::Pagoda => {
                self.eaves(x0, x1, z0, z1, y);
                self.hip(x0, x1, z0, z1, y, 1, 99);
            },
            Roof::Flat => { self.flat(x0, x1, z0, z1, y); },
            Roof::Dome => {
                self.flat(x0, x1, z0, z1, y);
                let q = (x1 - x0).min(z1 - z0) / 2 - 1;
                self.dome(0, (z0 + z1) / 2, q, y + 1, ROOF_TEAL);
            },
        }
    }
    fn gable(&mut self, x0: i32, x1: i32, z0: i32, z1: i32, y: i32, along_x: bool, end: i32) {
        let lo = if along_x { x0 } else { z0 };
        let hi = if along_x { x1 } else { z1 };
        let a = if along_x { z0 } else { x0 };
        let e = if along_x { z1 } else { x1 };
        let half = (e - a) / 2;
        let up = if along_x { 2 } else { 0 };
        for k in -1..=half {
            for u in lo - 1..=hi + 1 {
                // dark boards along the edge, crossed at the ridge
                let rim = u < lo || u > hi;
                let t = if rim { self.trim } else { self.roof };
                if k == half {
                    self.put(along_x, u, y + k, a + half, if rim { at(prop::FINIAL, if along_x { 1 } else { 3 }, 0) } else { sh(self.roof, S_SLAB) });
                } else {
                    self.put(along_x, u, y + k, a + k, sh(t, S_SLOPE + up));
                    self.put(along_x, u, y + k, e - k, sh(t, S_SLOPE + up + 1));
                }
                if k >= 0 && u >= lo && u <= hi {
                    for v in a + k + 1..e - k {
                        self.put(along_x, u, y + k, v, if u == lo || u == hi { if v == a + half && k == 1 && half > 2 { sh(GLASS, if along_x { S_PANEL_Z } else { S_PANEL_X }) } else { end } } else { AIR });
                    }
                }
            }
        }
    }
    /// Small windows with roofs of their own, set into the slopes of a gable roof.
    fn dormers(&mut self, x0: i32, x1: i32, z0: i32, z1: i32, y: i32, along_x: bool, end: i32) {
        let lo = if along_x { x0 } else { z0 };
        let hi = if along_x { x1 } else { z1 };
        let a = if along_x { z0 } else { x0 };
        let e = if along_x { z1 } else { x1 };
        if (e - a) / 2 < 3 || hi - lo < 6 || self.r.index(4) == 0 {
            return;
        }
        let mid = (lo + hi) / 2;
        let at = if hi - lo >= 10 { vec![mid - 3, mid + 3] } else { vec![mid] };
        for &c in &at {
            self.dormer(along_x, c, y, e, 1, end);
            if self.r.yes() {
                self.dormer(along_x, c, y, a, -1, end);
            }
        }
    }
    fn dormer(&mut self, along_x: bool, c: i32, y: i32, e: i32, way: i32, end: i32) {
        let f = if along_x { 0 } else { 2 };
        let face = e - way;
        self.put(along_x, c - 1, y + 1, face, end);
        self.put(along_x, c + 1, y + 1, face, end);
        self.put(along_x, c, y + 1, face, sh(GLASS, if along_x { S_PANEL_X } else { S_PANEL_Z }));
        self.put(along_x, c, y + 2, face, end);
        for k in 0..2 {
            let v = e - k * way;
            let t = if k == 0 { self.trim } else { self.roof };
            self.put(along_x, c - 1, y + 2, v, sh(t, S_SLOPE + f));
            self.put(along_x, c + 1, y + 2, v, sh(t, S_SLOPE + f + 1));
            self.put(along_x, c, y + 3, v, sh(t, S_SLAB));
        }
        self.put(along_x, c, y + 3, e - 2 * way, sh(self.roof, S_SLAB));
    }
    fn put(&mut self, along_x: bool, u: i32, y: i32, v: i32, voxel: i32) {
        if along_x {
            self.b.set(u, y, v, voxel);
        } else {
            self.b.set(v, y, u, voxel);
        }
    }
    /// Four slopes that meet in a ridge or a point, or stop after some rings.
    fn hip(&mut self, x0: i32, x1: i32, z0: i32, z1: i32, y: i32, over: i32, rings: i32) {
        for k in -over..rings {
            let a = x0 + k;
            let e = x1 - k;
            let c = z0 + k;
            let g = z1 - k;
            let yy = y + k;
            if a > e || c > g {
                break;
            }
            if a == e || c == g {
                for z in c..=g {
                    for x in a..=e {
                        self.b.set(x, yy, z, sh(self.roof, S_SLAB));
                    }
                }
                break;
            }
            for x in a..=e {
                self.b.set(x, yy, c, sh(self.roof, if x == a { S_CORNER } else if x == e { S_CORNER + 1 } else { S_SLOPE + 2 }));
                self.b.set(x, yy, g, sh(self.roof, if x == a { S_CORNER + 3 } else if x == e { S_CORNER + 2 } else { S_SLOPE + 3 }));
            }
            for z in c + 1..g {
                self.b.set(a, yy, z, sh(self.roof, S_SLOPE));
                self.b.set(e, yy, z, sh(self.roof, S_SLOPE + 1));
                if k >= 0 {
                    for x in a + 1..e {
                        self.b.set(x, yy, z, AIR);
                    }
                }
            }
        }
    }
    /// The wide, upturned lower edge of a pagoda roof.
    fn eaves(&mut self, x0: i32, x1: i32, z0: i32, z1: i32, y: i32) {
        for x in x0 - 2..=x1 + 2 {
            for z in z0 - 2..=z1 + 2 {
                let ex = x == x0 - 2 || x == x1 + 2;
                let ez = z == z0 - 2 || z == z1 + 2;
                if !ex && !ez {
                    continue;
                }
                self.b.set(x, y - 1, z, sh(self.roof, S_SLAB));
                if ex && ez {
                    self.b.set(x, y - 1, z, sh(self.trim, S_SLAB_TOP));
                    self.b.set(x, y, z, sh(self.roof, S_SLAB));
                }
            }
        }
    }
    fn flat(&mut self, x0: i32, x1: i32, z0: i32, z1: i32, y: i32) {
        let rim = if self.roof == ROOF_TEAL { BR_SAND } else { self.wall };
        self.b.fill([x0, y, z0], [x1, y, z1], rim);
        self.b.fill([x0 + 1, y, z0 + 1], [x1 - 1, y, z1 - 1], self.floor);
        for x in x0..=x1 {
            for z in z0..=z1 {
                if x == x0 || x == x1 || z == z0 || z == z1 {
                    self.b.set(x, y + 1, z, if (x == x0 || x == x1) && (z == z0 || z == z1) { self.post } else if x + z & 1 == 0 { sh(rim, S_SLAB) } else { sh(rim, S_SLAB) });
                }
            }
        }
        for x in (x0 + 1..x1).step_by(2) {
            self.b.set(x, y - 1, z1 + 1, sh(P_PALM, S_SLAB_TOP));
        }
    }
    fn dome(&mut self, cx: i32, cz: i32, q: i32, y: i32, id: i32) {
        let o = (q as f64 + 0.35) * (q as f64 + 0.35);
        let i = (q as f64 - 0.95) * (q as f64 - 0.95);
        let mut l: Vec<_> = Vec::new();
        for dy in 0..=q {
            for dz in -q..=q {
                for dx in -q..=q {
                    let d = (dx * dx + dz * dz) as f64 + (dy * dy) as f64 * 1.02;
                    if d >= o {
                        continue;
                    }
                    if d < i {
                        self.b.set(cx + dx, y + dy, cz + dz, AIR);
                    } else {
                        self.b.set(cx + dx, y + dy, cz + dz, id);
                        l.push([cx + dx, y + dy, cz + dz]);
                    }
                }
            }
        }
        self.bevel(&l, id);
        self.b.set(cx, y + q + 1, cz, sh(M_GOLD, S_PILLAR));
    }
    /// A pointed round roof; steep ones are for wizards.
    fn cone(&mut self, cx: i32, cz: i32, q: f64, y: i32, step: f64, id: i32, tip: i32) {
        let mut l: Vec<_> = Vec::new();
        let mut k: i32 = 0;
        {
            let mut a = q + 1.3;
            while a > 0.3 {
                let n = a.ceil() as i32;
                for dz in -n..=n {
                    for dx in -n..=n {
                        let d = hypot(dx as f64, dz as f64);
                        if d >= a {
                            continue;
                        }
                        if d < a - (1.5_f64).max(step + 0.6) {
                            if k > 0 {
                                self.b.set(cx + dx, y - 1 + k, cz + dz, AIR);
                            }
                        } else if k > 0 || d > q + 0.3 {
                            self.b.set(cx + dx, y - 1 + k, cz + dz, id);
                            l.push([cx + dx, y - 1 + k, cz + dz]);
                        }
                    }
                }
                a -= step;
                k += 1;
            }
        }
        self.bevel(&l, id);
        if tip != 0 {
            self.b.set(cx, y - 1 + k, cz, tip);
        }
    }
    fn open(&mut self, x: i32, y: i32, z: i32) -> bool {
        self.b.get(x, y, z) == AIR
    }
    /// Cuts the steps of a stepped roof into slopes.
    fn bevel(&mut self, l: &[[i32; 3]], id: i32) {
        let mut c: Vec<_> = Vec::new();
        for q in l {
            let x = q[0];
            let y = q[1];
            let z = q[2];
            if !self.open(x, y + 1, z) {
                continue;
            }
            let w = self.open(x - 1, y, z);
            let e = self.open(x + 1, y, z);
            let n = self.open(x, y, z - 1);
            let o = self.open(x, y, z + 1);
            let m = (if w { 1 } else { 0 }) + (if e { 1 } else { 0 }) + (if n { 1 } else { 0 }) + (if o { 1 } else { 0 });
            let f = if m == 1 { if w { S_SLOPE } else if e { S_SLOPE + 1 } else if n { S_SLOPE + 2 } else { S_SLOPE + 3 } } else if m == 2 && w != e { if w { if n { S_CORNER } else { S_CORNER + 3 } } else if n { S_CORNER + 1 } else { S_CORNER + 2 } } else if m == 0 { S_CUBE } else { S_SLAB };
            c.push([x, y, z, sh(id, f)]);
        }
        for q in &c {
            self.b.set(q[0], q[1], q[2], q[3]);
        }
    }
    /// What stands in a workshop; the first thing is the one the keeper works at.
    fn trade(&mut self, j: Job) -> Vec<i32> {
        match j {
            Job::Baker => vec![prop::BREAD, FURNACE, prop::SACKS, home::BAKERS_ISLAND, home::BUTTER_CHURN],
            Job::Tailor => vec![prop::LOOM, prop::DUMMY, home::SPINDLE_WHEEL, prop::DUMMY, home::LAVENDER_PRESS],
            Job::Carpenter => vec![BENCH, prop::LOGPILE, prop::TABLE, prop::CHAIR, prop::CRATE],
            Job::Mason => vec![prop::GRINDSTONE, prop::CRATE, prop::VASES, BENCH, prop::BARREL],
            Job::Herbalist => vec![prop::CAULDRON, home::HERBALISTS_TABLE, prop::SHRUB, prop::BOTTLES, prop::TABLE],
            Job::Hunter => vec![prop::RACK, home::TANNERS_FRAME, prop::TABLE, CHEST, home::FLETCHERS_RACK],
            Job::Gunsmith => vec![BENCH, prop::RACK, prop::ANVIL, prop::RACK, prop::BARREL],
            Job::Jeweller => vec![prop::TABLE, CHEST, SHELF, prop::CANDLES, CHEST],
            Job::Fisher => vec![prop::BARREL, prop::FISHRACK, prop::SACKS, prop::TABLE, prop::CRATE],
            Job::Miner => vec![prop::GRINDSTONE, prop::CRATE, prop::BARREL, prop::CRATE, FURNACE],
            Job::Florist => vec![prop::TABLE, prop::SHRUB, prop::FLOWERBOX, prop::SHRUB, prop::VASES],
            Job::Painter => vec![prop::EASEL, prop::EASEL, SHELF, prop::TABLE, prop::EASEL],
            Job::Potter => vec![prop::WHEEL, prop::VASES, FURNACE, prop::VASES, prop::TABLE],
            Job::Bard => vec![prop::HARP, prop::LECTERN, SHELF, prop::CHAIR, prop::BARREL],
            Job::Beekeeper => vec![prop::TABLE, prop::BARREL, prop::CANDLES, prop::CRATE, SHELF],
            Job::Candlemaker => vec![prop::CAULDRON, prop::CANDLES, prop::TABLE, prop::CANDLES, prop::BARREL],
            Job::Dollmaker => vec![prop::TABLE, prop::DOLLS, prop::WHEEL, prop::DOLLS, FURNACE],
            Job::Scribe => vec![prop::LECTERN, SHELF, home::CLOVER_DESK, SHELF, home::BOOK_NOOK],
            _ => vec![prop::TABLE, FURNACE, prop::CHAIR, SHELF, prop::BARREL, prop::VASES],
        }
    }
    fn dye(&mut self) -> i32 {
        if self.r.index(3) == 0 { self.dye_b } else if self.r.index(3) == 0 { [0, 1, 2, 4, 6, 8][self.r.index(6) as usize] } else { self.dye_a }
    }
    /// One thing against a wall, looking to the given side. Tables get something on top, shelves go up the wall.
    fn thing(&mut self, mut id: i32, x: i32, y: i32, z: i32, side: i32) {
        id = self.alt(id);
        if !self.f.prop(id) {
            self.b.set(x, y, z, id);
            if id == SHELF {
                self.b.set(x, y + 1, z, if self.r.index(3) == 0 { LANTERN } else { SHELF });
            }
            return;
        }
        let v1 = at(id, side, self.dye());
        self.b.set(x, y, z, v1);
        if id == prop::TABLE || id == prop::CRATE || id == prop::BARREL && self.r.index(3) == 0 {
            let k = self.r.index(5);
            if k < 2 {
                self.b.set(x, y + 1, z, at(prop::CANDLES, side, 0));
            } else if k == 2 {
                let v2 = at(prop::VASES, side, self.dye());
                self.b.set(x, y + 1, z, v2);
            } else if k == 3 {
                self.b.set(x, y + 1, z, LANTERN);
            }
        }
    }
    /// Next to something that is wider than its place there is no room.
    fn tight(&mut self, q: &[i32], y: i32) -> bool {
        for s in (-1..=1).step_by(2) {
            if wide(self.b.get(q[0] + (if q[2] > 1 { s } else { 0 }), y, q[1] + (if q[2] > 1 { 0 } else { s })) & 255) {
                return true;
            }
        }
        false
    }
    /// Furnishes a room along its walls. The bed corner and the way in stay free. x and z are the inner cells; skipX is a column taken by the stairs.
    fn room(&mut self, x0: i32, x1: i32, z0: i32, z1: i32, y: i32, l: &[i32], skip_x: i32) {
        let cx: i32 = 0;
        if l.len() as i32 > 0 {
            self.thing(l[0], cx, y, z0, 3);
            self.p.work = Some([cx, y, z0 + 1, 2]);
        }
        let mut places: Vec<_> = Vec::new();
        for k in 1..=x1 {
            if cx + k <= x1 {
                places.push([cx + k, z0, 3]);
            }
            if cx - k > x0 {
                places.push([cx - k, z0, 3]);
            }
        }
        for z in z0 + 1..=z1 {
            if x1 != skip_x {
                places.push([x1, z, 0]);
            }
            if z > z0 + 1 {
                places.push([x0, z, 1]);
            }
        }
        places.retain(|q| !(skip_x != 99 && q[0] == skip_x || self.b.get(q[0], y, q[1]) != AIR));
        let mut n: i32 = 1;
        {
            let mut i: i32 = 0;
            while i < (places.len() as i32) && n < l.len() as i32 {
                'next1: {
                    if (places.len() as i32) - i > l.len() as i32 - n && self.r.index(3) == 0 {
                        break 'next1;
                    }
                    let q = places[i as usize];
                    if self.tight(&q, y) {
                        break 'next1;
                    }
                    self.thing(l[n as usize], q[0], y, q[1], q[2]);
                    n += 1;
                }
                i += 1;
            }
        }
        if z1 - z0 >= 4 && x1 - x0 >= 4 {
            let v3 = at(prop::RUG, 3, self.dye());
            self.b.set(cx, y, z1 - 1, v3);
        }
        if self.b.get(x0, y, z1) == AIR {
            self.b.set(x0, y, z1, sh(if self.post < 80 || self.post >= 90 { LOG_OAK } else { self.post }, S_FENCE));
            self.b.set(x0, y + 1, z1, LANTERN);
        }
    }
    fn beds(&mut self, j: Job, x0: i32, _x1: i32, z0: i32, n: i32) {
        for i in 0..n {
            let z = z0 + i * 2;
            let x = x0;
            if self.b.get(x, 0, z) != AIR && self.b.get(x, 0, z) != BED {
                self.b.set(x, 1, z, AIR);
            }
            self.b.set(x, 0, z, BED);
            self.p.beds.push([x + 1, 0, z, 1]);
            if self.b.get(x + 1, 0, z) != AIR {
                self.b.set(x + 1, 0, z, AIR);
                self.b.set(x + 1, 1, z, AIR);
            }
            self.p.folk.push(if i == 0 { j } else if j == Job::Villager && self.r.yes() { Job::Child } else { Job::Villager });
        }
    }
    /// A ladder to the upper floor, which is a small bedroom with a view.
    fn stairs(&mut self, x: i32, z: i32) {
        for y in 0..=3 {
            self.b.set(x, y, z, LADDER | 2 << 8);
        }
        self.b.set(x, 4, z, AIR);
        let o = -x;
        self.b.set(o, 4, z, BED);
        let v1 = at(prop::VASES, 3, self.dye());
        self.b.set(o + 1, 4, z, v1);
        self.b.set(o, 4, z + 2, CHEST);
        self.b.set(0, 4, z, SHELF);
        let v2 = at(prop::RUG, 3, self.dye());
        self.b.set(0, 4, -3, v2);
        self.b.set(x, 4, -2, at(prop::TABLE, 0, 0));
        self.b.set(x, 5, -2, LANTERN);
        let v3 = at(prop::SHRUB, 1, self.dye());
        self.b.set(o, 4, -2, v3);
    }
    /// Sign, lantern, flower boxes and sometimes an awning.
    fn plain_front(&mut self, job: Job, x1: i32) {
        self.front(job, x1, false);
    }
    /// A little roof on two posts over the door.
    fn porch(&mut self) {
        for x in [-2_i32, 2] {
            for y in 0..2 {
                self.b.set(x, y, 1, sh(if self.trim == P_PINE || self.trim == BR_CLAY { LOG_OAK } else { self.trim }, S_PILLAR));
            }
        }
        for z in 0..=2 {
            for m in 0..2 {
                let t = if z == 2 { self.trim } else { self.roof };
                let v = self.eave && z == 0;
                self.b.set(if m == 0 { -2 } else { 2 }, 2, z, sh(t, if v { S_VALLEY + 3 - m } else { S_SLOPE + m }));
                self.b.set(if m == 0 { -1 } else { 1 }, 3, z, sh(t, S_SLOPE + m));
                self.b.set(if m == 0 { -1 } else { 1 }, 2, z, if z == 1 { sh(self.trim, S_SLAB_TOP) } else { AIR });
            }
        }
        for z in 0..=2 {
            self.b.set(0, 4, z, if z == 2 { at(prop::FINIAL, 3, 0) } else { sh(self.roof, S_SLAB) });
            self.b.set(0, 3, z, if z == 1 { self.wall } else { AIR });
            self.b.set(0, 2, z, if z == 1 { sh(self.trim, S_SLAB_TOP) } else { AIR });
        }
        if self.eave {
            self.b.set(-1, 3, -1, sh(self.roof, S_VALLEY + 3));
            self.b.set(1, 3, -1, sh(self.roof, S_VALLEY + 2));
            self.b.set(0, 4, -1, sh(self.roof, S_SLAB));
        }
        for x in -2..=2 {
            for z in 0..=1 {
                self.b.set(x, -1, z, self.base);
            }
        }
    }
    /// A door on the upper floor that opens onto a small balcony.
    fn balcony(&mut self) {
        if self.b.get(0, 5, 0) == AIR {
            return;
        }
        self.b.door(0, 4, 0, 3);
        for x in -2..=2 {
            self.b.set(x, 3, 1, sh(self.floor, S_SLAB_TOP));
            self.b.set(x, 4, 1, at(prop::RAILING, 3, 0));
        }
        for x in [-2_i32, 2] {
            self.b.set(x, 2, 0, at(prop::CORBEL, 3, 0));
        }
    }
    /// Firewood, tools and barrels under a lean-to beside the house.
    fn shed(&mut self, x1: i32, d: i32) {
        if self.r.index(5) < 2 || d < 7 {
            return;
        }
        let z0 = -d + 1;
        let z1 = z0 + 4;
        let k = [prop::LOGPILE, prop::LOGPILE, prop::BARREL, prop::CRATE, prop::HAY, prop::SACKS, prop::TROUGH];
        for z in z0..=z1 {
            let e = z == z0 || z == z1;
            self.b.set(x1 + 1, 2, z, sh(if e { self.trim } else { self.roof }, S_SLOPE + 1));
            self.b.set(x1 + 2, 1, z, sh(if e { self.trim } else { self.roof }, S_SLOPE + 1));
            if e {
                self.b.set(x1 + 2, 0, z, sh(LOG_OAK, S_FENCE));
            }
            if self.b.get(x1 + 1, 0, z) == AIR && self.r.index(4) > 0 {
                self.b.set(x1 + 1, 0, z, at(k[self.r.index(k.len() as i32) as usize], 1, 0));
            }
        }
        // a mat of reeds keeps the rain off, and nobody ever sweeps up there
        if self.s == FEN || self.s == STEPPE || self.s == GROVE || self.s == DESERT || self.own.index(3) == 0 {
            for z in z0 + 1..z0 + 3 {
                if self.b.get(x1 + 2, 0, z) == AIR {
                    self.b.set(x1 + 2, 0, z, at(prop::REEDWALL, 1, 0));
                }
            }
        }
        if self.own.index(3) == 0 && self.b.get(x1 + 1, 1, z0 + 1) == AIR {
            self.b.set(x1 + 1, 1, z0 + 1, at(prop::WEB, 1, 0));
        }
    }
    fn beam(&mut self, v: i32) -> bool {
        let id = v & 255;
        id == self.post || id == self.trim
    }
    /// Goes over the outside of a finished building: shutters and flower boxes, timber framing, ivy, plants along the walls, patched stone.
    fn dress(&mut self) {
        let frame = self.s != DESERT && self.s != HILL;
        let shut = if self.r.index(3) == 0 { self.dye_b } else { self.dye_a };
        let mood = self.r.index(4);
        let all = self.b.cells.clone();
        let mut low: Vec<_> = Vec::new();
        for c in &all {
            if c[1] == 0 && self.f.k(c[3] & 255) == K_CUBE && c[3] >> 8 & 127 == S_CUBE {
                for d in 0..4 {
                    if d != 3 && !self.b.has(c[0] + (if d == 0 { -1 } else if d == 1 { 1 } else { 0 }), 0, c[2] + (if d == 2 { -1 } else { 0 })) {
                        low.push([c[0], c[2], d]);
                    }
                }
            }
        }
        let ivy = if low.is_empty() { 0 } else if self.s == DESERT { 0 } else if self.s == GROVE || self.s == FEN { 2 + self.r.index(2) } else { self.r.index(3) };
        for _ in 0..ivy {
            let q = low[self.r.index(low.len() as i32) as usize];
            let d = q[2];
            let n = 1 + self.r.index(2);
            let top = 2 + self.r.index(5);
            for w in -n..=n {
                let x = q[0] + (if d > 1 { w } else { 0 });
                let z = q[1] + (if d < 2 { w } else { 0 });
                let ox = x + (if d == 0 { -1 } else if d == 1 { 1 } else { 0 });
                let oz = z + (if d == 2 { -1 } else { 0 });
                {
                    let mut y: i32 = 0;
                    while y <= top - w.abs() - self.r.index(2) {
                        let v = self.b.get(x, y, z);
                        if self.b.has(ox, y, oz) || self.f.k(v & 255) != K_CUBE || v >> 8 & 127 != S_CUBE || v & 255 == GLASS {
                            break;
                        }
                        self.b.set(ox, y, oz, at(prop::IVY, d, 0));
                        y += 1;
                    }
                }
            }
        }
        if self.s != DESERT {
            for q in &low {
                let d = q[2];
                let ox = q[0] + (if d == 0 { -1 } else if d == 1 { 1 } else { 0 });
                let oz = q[1] + (if d == 2 { -1 } else { 0 });
                if self.r.index(3) == 0 && !self.b.has(ox, 0, oz) {
                    self.b.set(ox, 0, oz, [FERN, FERN, FL_RED, FL_WHITE, FL_BLUE, FL_YELLOW][self.r.index(6) as usize]);
                }
            }
        }
        for c in &all {
            let x = c[0];
            let y = c[1];
            let z = c[2];
            let v = c[3];
            let id = v & 255;
            let form = v >> 8 & 127;
            if y < 0 {
                continue;
            }
            if y < 1 && id == self.base && form == S_CUBE && self.r.index(4) == 0 {
                self.b.set(x, y, z, if self.base == COBBLE { BR_STONE } else if self.base == BR_STONE { if self.r.yes() { BR_MOSSY } else { COBBLE } } else if self.base == BR_SLATE { BR_STONE } else if self.base == BR_MOSSY { COBBLE } else { self.base });
            }
            let pane = id == GLASS && (form == S_PANEL_X || form == S_PANEL_Z);
            let plain = frame && form == S_CUBE && (id == PLASTER || id == WOOL && self.s == STEPPE);
            if !pane && !plain {
                continue;
            }
            for d in 0..4 {
                let ox = x + (if d == 0 { -1 } else if d == 1 { 1 } else { 0 });
                let oz = z + (if d == 2 { -1 } else if d == 3 { 1 } else { 0 });
                if self.b.has(ox, y, oz) {
                    continue;
                }
                if pane {
                    if (form == S_PANEL_X) == (d > 1) && self.s != DESERT && !(self.s == HILL && mood == 0) {
                        self.b.set(ox, y, oz, at(if y > 3 && mood != 1 || mood == 2 { prop::WINDOWBOX } else { prop::SHUTTERS }, d, if y > 3 && mood != 1 || mood == 2 { [1, 3, 8, 10][self.r.index(4) as usize] } else { shut }));
                    }
                    continue;
                }
                let tx = if d == 3 { 1 } else if d == 2 { -1 } else { 0 };
                let tz = if d == 0 { 1 } else if d == 1 { -1 } else { 0 };
                let l = self.b.get(x - tx, y, z - tz);
                let q = self.b.get(x + tx, y, z + tz);
                let glass = l & 255 == GLASS || q & 255 == GLASS;
                let row = y & 3;
                let o = if y < 3 { if !glass && row > 0 && x + z & 1 == 0 { prop::STUD } else { 0 } } else if row == 0 { prop::BRACE } else if self.beam(l) { prop::BRACE_R } else if self.beam(q) { prop::BRACE_L } else if !glass && x + z & 1 == 0 { prop::STUD } else { 0 };
                if o != 0 {
                    self.b.set(ox, y, oz, at(o, d, 0));
                }
            }
        }
    }
    fn front(&mut self, job: Job, x1: i32, porch: bool) {
        if job.sign() >= 0 {
            if porch {
                self.b.set(2, 1, 2, at(prop::SIGN, 3, job.sign()));
            } else if self.f.k(self.b.get(2, 2, 0) & 255) == K_AIR {
                self.b.set(2, 2, 0, at(prop::SIGN, 3, job.sign()));
            } else {
                self.b.set(x1, 1, 0, at(prop::SIGN, 3, job.sign()));
            }
        }
        self.b.set(-2, 0, 0, sh(LOG_OAK, S_FENCE));
        self.b.set(-2, 1, 0, if self.own.index(if self.s == PINE || self.s == STEPPE || self.s == GROVE || self.s == FEN { 2 } else { 4 }) == 0 { TORCH } else { LANTERN });
        let k = self.r.index(3);
        for x in [-x1 + 1, x1 - 1] {
            if x.abs() >= 2 && self.b.get(x, 0, 0) == AIR {
                let v1 = if k == 0 { at(prop::BARREL, 3, 0) } else { at(if k == 1 { prop::SHRUB } else { prop::FLOWERBOX }, 3, self.dye()) };
                self.b.set(x, 0, 0, v1);
            }
        }
        if !porch && job.kind() < 3 && self.r.index(3) == 0 {
            for x in -1..=1 {
                self.b.set(x, 2, 0, sh(if x & 1 == 0 { WOOL } else { self.wool }, S_SLOPE + 3));
            }
        }
    }
    /// The trade spills out beside the house.
    fn yard(&mut self, job: Job, x1: i32, d: i32) {
        let _x = x1 + 2;
        let z = -d / 2;
        let l = match job {
            Job::Carpenter => vec![prop::LOGPILE, prop::LOGPILE, prop::CRATE],
            Job::Fisher => vec![prop::FISHRACK, prop::FISHRACK, prop::BARREL],
            Job::Beekeeper => vec![prop::HIVE, prop::HIVE, prop::HIVE],
            Job::Mason => vec![prop::CRATE, prop::GRINDSTONE, prop::VASES],
            Job::Miner => vec![prop::CRATE, prop::BARREL, prop::LOGPILE],
            Job::Potter => vec![prop::VASES, prop::VASES, prop::VASES],
            Job::Florist => vec![prop::FLOWERBOX, prop::FLOWERBOX, prop::FLOWERBOX],
            Job::Hunter => vec![prop::FISHRACK, prop::LOGPILE, prop::BONEPILE],
            Job::Baker => vec![prop::SACKS, prop::LOGPILE],
            _ => if self.r.index(3) == 0 { vec![prop::LOGPILE] } else { vec![0; 0] },
        };
        for i in 0..l.len() as i32 {
            let v1 = at(l[i as usize], 1, self.dye());
            self.b.set(x1 + 1, 0, z - 1 + i, v1);
        }
        let gz = z + l.len() as i32 + 1;
        if self.own.index(10) < 6 && gz < 0 && self.b.get(x1 + 1, 0, gz) == AIR && self.b.get(x1 + 1, 0, gz - 1) == AIR {
            let v2 = at(if job == Job::Beekeeper { home::BEE_BATH } else if job == Job::Fisher { home::OTTER_DOCK } else if job == Job::Farmer { self.one(&[home::DUCK_HOUSE, home::BERRY_BARROW, home::APPLE_ARBOR]) } else { self.one(&[home::BERRY_BARROW, home::BEE_BATH, home::PIGEON_LOFT, home::GARDEN_SWING, home::DUCK_HOUSE, home::APPLE_ARBOR, home::MOONFLOWER_LANTERN]) }, 1, 0);
            self.b.set(x1 + 1, 0, gz, v2);
        }
    }
    fn drum(&mut self, q: i32, cz: i32, y0: i32, y1: i32, id: i32, ground: i32) {
        for y in y0..=y1 {
            for z in -q..=q {
                for x in -q..=q {
                    if !inside(x, z, q) {
                        continue;
                    }
                    let edge = !inside(x - 1, z, q) || !inside(x + 1, z, q) || !inside(x, z - 1, q) || !inside(x, z + 1, q);
                    self.b.set(x, y, cz + z, if edge { if y == y0 && ground != 0 { ground } else { id } } else { AIR });
                }
            }
        }
    }
    fn disc(&mut self, q: i32, cz: i32, y: i32, rim: i32, id: i32) {
        for z in -q..=q {
            for x in -q..=q {
                if inside(x, z, q) {
                    let edge = !inside(x - 1, z, q) || !inside(x + 1, z, q) || !inside(x, z - 1, q) || !inside(x, z + 1, q);
                    self.b.set(x, y, cz + z, if edge { rim } else { id });
                }
            }
        }
    }
    fn round(&mut self, job: Job, q: i32, _f: Roof) -> House {
        self.begin(job);
        let cz = -q - 1;
        self.disc(q, cz, -1, self.base, self.floor);
        self.drum(q, cz, 0, 2, self.wall, self.base);
        self.cone(0, cz, q as f64, 3, if self.s == STEPPE { 1.6 } else { 1. }, self.roof, if self.s == STEPPE { sh(LOG_OAK, S_FENCE) } else { sh(self.roof, S_PILLAR) });
        self.b.door(0, 0, -1, 3);
        self.pane(-q, 1, cz, false);
        self.pane(q, 1, cz, false);
        self.pane(0, 1, cz - q, true);
        let l = self.trade(job);
        let k = q - 1;
        self.thing(l[0], 0, 0, cz - k, 3);
        self.p.work = Some([0, 0, cz - k + 1, 2]);
        if l.len() as i32 > 1 {
            self.thing(l[1], k, 0, cz, 0);
        }
        if l.len() as i32 > 2 {
            self.thing(l[2], k, 0, cz + 1, 0);
        }
        if l.len() as i32 > 3 {
            self.thing(l[3], 2, 0, cz - k + 1, 3);
        }
        let v1 = at(prop::RUG, 3, self.dye());
        self.b.set(0, 0, cz + 1, v1);
        self.b.set(-2, 0, cz + 2, sh(LOG_OAK, S_FENCE));
        self.b.set(-2, 1, cz + 2, LANTERN);
        self.beds(job, -k, k, cz, 1);
        self.plain_front(job, q);
        self.done(q + 1, 2 * q + 2)
    }
    /// The enchanter's tower: study, library and a room full of light under a steep roof.
    fn spire(&mut self) -> House {
        self.begin(Job::Enchanter);
        let q: i32 = 4;
        let cz: i32 = -5;
        let top = 14 + self.r.index(3);
        let stone = if self.s == DESERT { BR_SAND } else if self.s == BLOSSOM { MARBLE } else { BR_SLATE };
        self.roof = if self.r.yes() { ROOF_BLUE } else { ROOF_TEAL };
        self.disc(q, cz, -1, stone, self.floor);
        self.drum(q, cz, 0, top - 1, stone, BR_STONE);
        for y in (5..top - 2).step_by(5) {
            self.disc(q, cz, y, RUNESTONE, self.floor);
            for a in [[-q, 0], [q, 0], [0, -q]] {
                self.pane(a[0], y + 2, cz + a[1], a[0] == 0);
                self.pane(a[0], y + 3, cz + a[1], a[0] == 0);
            }
            self.pane(0, y + 2, cz + q, true);
        }
        self.disc(q, cz, top, RUNESTONE, RUNESTONE);
        self.cone(0, cz, q as f64, top + 1, 0.62, self.roof, CRYSTAL_CYAN | PLACED);
        for y in 0..top {
            self.b.set(0, y, cz - q, stone);
            self.b.set(0, y, cz - q + 1, if y <= (top - 3) / 5 * 5 { LADDER | 2 << 8 } else { AIR });
        }
        self.b.door(0, 0, -1, 3);
        self.pane(-q, 2, cz, false);
        self.pane(q, 2, cz, false);
        self.b.set(2, 0, cz - 1, at(prop::ALTAR, 0, 0));
        self.p.work = Some([1, 0, cz - 1, 1]);
        self.b.set(3, 0, cz + 1, at(prop::BOTTLES, 0, 0));
        self.b.set(-2, 0, cz + 2, at(prop::CAULDRON, 1, 0));
        self.b.set(2, 0, cz + 2, at(prop::CANDLES, 0, 0));
        self.b.set(0, 0, cz + 1, at(prop::RUG, 3, 5));
        for y in (6..top - 2).step_by(5) {
            self.b.set(3, y, cz, SHELF);
            self.b.set(3, y + 1, cz, SHELF);
            self.b.set(3, y, cz + 1, SHELF);
            self.b.set(-3, y, cz, SHELF);
            self.b.set(-3, y + 1, cz, SHELF);
            self.b.set(-3, y, cz - 1, SHELF);
            self.b.set(0, y, cz + 2, at(prop::LECTERN, 2, 5));
            self.b.set(2, y, cz + 2, at(prop::CANDLES, 0, 0));
            self.b.set(-2, y, cz + 2, if y > 6 { CRYSTAL_PINK | PLACED } else { at(prop::TELESCOPE, 3, 0) });
        }
        self.beds(Job::Enchanter, -3, 3, cz - 1, 1);
        self.b.set(2, 2, 0, at(prop::SIGN, 3, 2));
        self.b.set(-2, 0, 0, CRYSTAL_CYAN | PLACED);
        self.done(q + 1, 2 * q + 2)
    }
    fn observatory(&mut self) -> House {
        self.begin(Job::Stargazer);
        let q: i32 = 4;
        let cz: i32 = -5;
        self.roof = ROOF_BLUE;
        self.disc(q, cz, -1, self.base, self.floor);
        self.drum(q, cz, 0, 7, BR_STONE, self.base);
        self.disc(q, cz, 4, self.post, self.floor);
        self.disc(q, cz, 8, BR_STONE, P_OAK);
        self.drum(q, cz, 9, 9, sh(BR_STONE, S_SLAB), 0);
        for y in 0..=8 {
            self.b.set(0, y, cz - q + 1, LADDER | 2 << 8);
        }
        self.b.door(0, 0, -1, 3);
        for y in [1_i32, 6] {
            self.pane(-q, y, cz, false);
            self.pane(q, y, cz, false);
        }
        self.pane(0, 6, cz + q, true);
        self.b.set(0, 9, cz, at(prop::TELESCOPE, 3, 0));
        self.b.set(2, 9, cz + 1, at(prop::CANDLES, 3, 0));
        self.b.set(-2, 9, cz + 1, at(prop::CHAIR, 1, 2));
        self.b.set(2, 0, cz - 1, at(prop::MAPTABLE, 0, 0));
        self.p.work = Some([1, 0, cz - 1, 1]);
        self.b.set(3, 0, cz + 1, SHELF);
        self.b.set(3, 1, cz + 1, LANTERN);
        self.b.set(0, 0, cz + 1, at(prop::RUG, 3, 2));
        self.b.set(3, 5, cz, SHELF);
        self.b.set(-3, 5, cz, SHELF);
        self.b.set(-3, 6, cz, SHELF);
        self.b.set(0, 5, cz + 2, at(prop::LECTERN, 2, 2));
        self.b.set(2, 5, cz + 2, LANTERN);
        self.beds(Job::Stargazer, -3, 3, cz - 1, 1);
        self.plain_front(Job::Stargazer, q);
        self.done(q + 1, 2 * q + 2)
    }
    fn windmill(&mut self) -> House {
        self.begin(Job::Miller);
        let cz: i32 = -5;
        self.disc(4, cz, -1, self.base, self.floor);
        self.drum(4, cz, 0, 3, self.base, 0);
        self.disc(4, cz, 4, self.post, self.floor);
        self.drum(3, cz, 4, 9, PLASTER, self.post);
        self.disc(3, cz, 4, self.post, self.floor);
        self.roof = if self.s == DESERT { ROOF_TEAL } else { THATCH };
        self.cone(0, cz, 3., 10, 0.9, self.roof, 0);
        self.b.door(0, 0, -1, 3);
        for y in [2_i32, 6] {
            self.pane(if y > 4 { -3 } else { -4 }, y, cz, false);
            self.pane(if y > 4 { 3 } else { 4 }, y, cz, false);
        }
        self.b.set(0, 8, cz + 4, LOG_OAK);
        self.b.set(0, 8, cz + 5, sh(M_COPPER, S_PILLAR));
        for k in 1..=5 {
            let c = if k % 3 == 0 { sh(WOOL_RED, S_PANEL_X) } else { sh(WOOL, S_PANEL_X) };
            self.b.set(k, 8, cz + 5, sh(P_OAK, S_PANEL_X));
            self.b.set(-k, 8, cz + 5, sh(P_OAK, S_PANEL_X));
            self.b.set(0, 8 + k, cz + 5, sh(P_OAK, S_PANEL_X));
            self.b.set(0, 8 - k, cz + 5, sh(P_OAK, S_PANEL_X));
            if k > 1 {
                self.b.set(k, 9, cz + 5, c);
                self.b.set(-k, 7, cz + 5, c);
                self.b.set(-1, 8 + k, cz + 5, c);
                self.b.set(1, 8 - k, cz + 5, c);
            }
        }
        self.b.set(0, 0, cz, at(prop::GRINDSTONE, 3, 0));
        self.p.work = Some([0, 0, cz + 1, 2]);
        self.b.set(3, 0, cz, at(prop::SACKS, 0, 0));
        self.b.set(3, 0, cz + 1, at(prop::SACKS, 0, 0));
        self.b.set(2, 0, cz - 2, at(prop::BARREL, 0, 0));
        self.b.set(0, 0, cz - 3, at(prop::HAY, 3, 0));
        self.b.set(-2, 0, cz + 2, sh(LOG_OAK, S_FENCE));
        self.b.set(-2, 1, cz + 2, LANTERN);
        self.beds(Job::Miller, -3, 3, cz - 1, 1);
        self.b.set(3, 0, 0, at(prop::SACKS, 3, 0));
        self.b.set(-3, 0, 0, at(prop::HAY, 3, 0));
        self.done(6, 10)
    }
    fn watch(&mut self) -> House {
        self.p = House::new(Job::Guard);
        self.b = Blueprint::tower();
        self.base = BR_STONE;
        self.b.set(-2, 0, -4, BED);
        self.b.set(-2, 0, -5, at(prop::RACK, 1, 0));
        self.b.set(2, 0, -3, at(prop::BARREL, 0, 0));
        self.b.set(2, 7, -3, at(prop::CHAIR, 0, self.dye_a));
        self.b.set(2, 3, 0, at(prop::BANNER, 3, self.dye_a));
        self.b.set(-2, 3, 0, at(prop::BANNER, 3, self.dye_a));
        self.p.beds.push([-1, 0, -4, 1]);
        self.p.folk.push(Job::Guard);
        self.p.work = Some([2, 0, 2, 3]);
        self.done(4, 8)
    }
    /// An open forge under a roof on posts with the smith's home behind it.
    fn smithy(&mut self) -> House {
        self.begin(Job::Smith);
        if self.roof == THATCH {
            self.roof = ROOF_BLUE;
        }
        let x1: i32 = 5;
        let x0: i32 = -5;
        let z0: i32 = -11;
        let mid: i32 = -6;
        self.b.fill([x0, -1, z0], [x1, -1, -1], COBBLE);
        self.b.fill([x0 + 1, -1, z0 + 1], [x1 - 1, -1, mid - 1], self.floor);
        self.b.walls([x0, x1, z0, mid], 0, 2, self.post, self.base, self.wall);
        self.b.fill([x0, 0, mid + 1], [x1, 2, -1], AIR);
        for x in [x0, x1] {
            for y in 0..3 {
                self.b.set(x, y, -1, sh(self.post, S_PILLAR));
            }
        }
        self.b.door(-2, 0, mid, 3);
        self.pane(1, 1, mid, true);
        self.pane(x0, 1, -9, false);
        self.pane(x1, 1, -9, false);
        self.pane(0, 1, z0, true);
        self.cover(x0, x1, z0, -1, 3, if self.s == DESERT { Roof::Flat } else if self.s == BLOSSOM { Roof::Pagoda } else { Roof::Gable }, self.wall);
        // the forge: a stone hearth with a tall chimney
        for y in 0..3 {
            self.b.set(4, y, -5, BR_STONE);
            self.b.set(5, y, -5, BR_STONE);
            self.b.set(5, y, -4, BR_STONE);
            self.b.set(5, y, -3, BR_STONE);
        }
        self.b.set(4, 0, -4, FURNACE);
        self.b.set(4, 1, -4, FURNACE);
        for y in 0..12 {
            self.b.set(6, y, -4, BR_STONE);
        }
        self.b.set(6, 12, -4, at(prop::BRAZIER, 3, 0));
        // chains on a beam over the forge, for whatever is too hot or too heavy to hold
        for x in x0 + 1..x1 {
            if self.b.get(x, 3, -4) == AIR {
                self.b.set(x, 3, -4, sh(if self.post < 80 || self.post > 89 { LOG_OAK } else { self.post }, S_SLAB_TOP));
            }
        }
        for x in [-3_i32, 0, 3] {
            self.b.set(x, 2, -4, at(prop::CHAIN, 3, 0));
        }
        self.b.set(1, 0, -3, at(prop::ANVIL, 3, 0));
        self.p.work = Some([1, 0, -4, 3]);
        self.b.set(3, 0, -2, at(prop::TROUGH, 0, 0));
        self.b.set(-3, 0, -5, at(prop::RACK, 3, 0));
        self.b.set(-4, 0, -5, at(prop::RACK, 3, 0));
        self.b.set(-4, 0, -3, at(prop::GRINDSTONE, 1, 0));
        self.b.set(-4, 0, -2, at(prop::CRATE, 1, 0));
        self.b.set(-4, 1, -2, LANTERN);
        self.b.set(5, 0, -2, at(prop::LOGPILE, 1, 0));
        self.b.set(3, 0, -9, at(prop::TABLE, 0, 0));
        self.b.set(3, 1, -9, LANTERN);
        self.b.set(3, 0, -8, at(prop::CHAIR, 2, self.dye_a));
        self.b.set(1, 0, -10, CHEST);
        self.b.set(-1, 0, -10, SHELF);
        self.b.set(0, 0, -8, at(prop::RUG, 3, self.dye_a));
        self.beds(Job::Smith, -4, 4, -10, 1);
        self.b.set(0, 2, 0, at(prop::SIGN, 3, 0));
        self.done(7, 12)
    }
    fn barn(&mut self) -> House {
        self.begin(Job::Farmer);
        if self.s == VALE {
            self.wall = WOOL_RED;
            self.wall = P_OAK;
            self.roof = if self.r.yes() { ROOF_RED } else { THATCH };
        }
        let w: i32 = 11;
        let d: i32 = 9;
        self.shell(w, d, 1, if self.s == DESERT { Roof::Flat } else { Roof::Gable });
        self.room(-4, 4, -8, -2, 0, &[prop::TABLE, FURNACE, prop::SACKS, prop::BARREL, prop::CHAIR, SHELF], 99);
        self.beds(Job::Farmer, -4, 4, -8, 2);
        self.plain_front(Job::Farmer, 5);
        self.b.set(4, 0, 0, at(prop::HAY, 3, 0));
        self.b.set(3, 0, 0, at(prop::HAY, 3, 0));
        self.b.set(4, 1, 0, at(prop::HAY, 3, 0));
        self.b.set(-5, 0, 0, at(prop::TROUGH, 3, 0));
        self.done(6, 10)
    }
    fn inn(&mut self) -> House {
        self.begin(Job::Innkeeper);
        let w: i32 = 13;
        let d: i32 = 11;
        let _x1: i32 = 6;
        let f = self.s.shapes[0];
        self.shell(w, d, 2, f);
        // a bar across the back, tables in front
        for x in -2..=3 {
            self.b.set(x, 0, -8, if x == 0 { at(prop::BREAD, 3, 0) } else { at(prop::TABLE, 3, 0) });
        }
        self.b.set(2, 1, -8, at(prop::CANDLES, 3, 0));
        self.b.set(-2, 1, -8, at(prop::VASES, 3, self.dye_a));
        for x in 0..=4 {
            self.b.set(x, 0, -10, if x == 2 { at(prop::BOTTLES, 3, 0) } else { at(prop::BARREL, 3, 0) });
            self.b.set(x, 1, -10, if x == 2 { AIR } else if x == 0 { LANTERN } else { at(prop::BARREL, 3, 0) });
        }
        self.p.work = Some([1, 0, -9, 3]);
        for t in [[-4, -3], [4, -3], [4, -5], [-4, -6]] {
            self.b.set(t[0], 0, t[1], at(prop::TABLE, 3, 0));
            self.b.set(t[0], 1, t[1], if self.r.yes() { LANTERN } else { at(prop::CANDLES, 3, 0) });
            self.b.set(t[0] - 1, 0, t[1], at(prop::CHAIR, 1, self.dye_a));
            self.b.set(t[0] + 1, 0, t[1], at(prop::CHAIR, 0, self.dye_a));
        }
        self.b.set(0, 0, -4, at(prop::RUG, 3, self.dye_a));
        self.b.set(0, 0, -3, at(prop::RUG, 3, self.dye_a));
        self.b.set(5, 0, -8, FURNACE);
        self.b.set(5, 1, -8, FURNACE);
        for y in 0..=3 {
            self.b.set(-5, y, -9, LADDER | 2 << 8);
            self.b.set(-5, y, -10, self.wall);
        }
        self.b.set(-5, 4, -9, AIR);
        for x in (-3..=3).step_by(2) {
            self.b.set(x, 4, -10, BED);
            self.b.set(x + 1, 4, -10, CHEST);
            let v1 = at(prop::RUG, 3, self.dye());
            self.b.set(x, 4, -8, v1);
        }
        self.b.set(5, 4, -2, LANTERN);
        self.b.set(-5, 4, -2, LANTERN);
        self.b.set(5, 4, -6, SHELF);
        self.b.set(5, 5, -6, SHELF);
        self.b.set(-3, 0, -10, BED);
        self.p.beds.push([-3, 0, -9, 3]);
        self.p.folk.push(Job::Innkeeper);
        self.b.set(-1, 0, -10, AIR);
        self.plain_front(Job::Innkeeper, 6);
        self.b.set(4, 0, 0, at(prop::BARREL, 3, 0));
        self.b.set(5, 0, 0, at(prop::BARREL, 3, 0));
        self.b.set(5, 1, 0, at(prop::BARREL, 3, 0));
        self.done(7, 12)
    }
    /// A market stall under a striped awning; a tent for a travelling merchant stands behind the counter.
    pub fn stall(&mut self, job: Job, tent: bool) -> House {
        self.begin(job);
        let a = if tent { self.wool } else { [WOOL_RED, WOOL_BLUE, WOOL_GOLD][self.r.index(3) as usize] };
        let d = if tent { 5 } else { 3 };
        self.b.fill([-2, 0, -d], [2, 2, -1], AIR);
        self.b.fill([-2, -1, -d], [2, -1, -1], P_OAK);
        for x in [-2_i32, 2] {
            for z in [-1, -d] {
                for y in 0..2 {
                    self.b.set(x, y, z, sh(LOG_OAK, S_FENCE));
                }
            }
        }
        for x in -2..=2 {
            let c = if x & 1 == 0 { a } else { WOOL };
            self.b.set(x, 2, -1, sh(c, S_SLOPE + 3));
            for z in (-d + 1..=-2).rev() {
                self.b.set(x, 3, z, sh(c, S_SLAB));
            }
            self.b.set(x, 2, -d, sh(c, S_SLOPE + 2));
        }
        let v1 = at(prop::GOODS, 3, self.dye());
        self.b.set(-1, 0, -1, v1);
        let v2 = at(prop::GOODS, 3, self.dye());
        self.b.set(1, 0, -1, v2);
        self.b.set(0, 0, -1, at(prop::GOODS, 3, self.r.index(16)));
        if tent {
            for z in -4..=-3 {
                self.b.set(-2, 0, z, sh(a, S_PANEL_Z));
                self.b.set(-2, 1, z, sh(a, S_PANEL_Z));
            }
            for x in -1..=1 {
                self.b.set(x, 0, -5, sh(a, S_PANEL_X));
                self.b.set(x, 1, -5, sh(a, S_PANEL_X));
            }
            self.b.set(-1, 0, -4, BED);
            self.b.set(1, 0, -4, CHEST);
            self.b.set(1, 0, -3, LANTERN);
            self.p.beds.push([0, 0, -4, 3]);
            self.p.folk.push(job);
        }
        self.p.work = Some([0, 0, -2, 3]);
        self.b.set(2, 2, 0, at(prop::SIGN, 3, if job.sign() < 0 { 15 } else { job.sign() }));
        self.done(3, d)
    }
    /// What a town's walls are made of.
    fn masonry(&mut self) {
        self.wall = if self.s == HILL { BR_SLATE } else if self.s == DESERT { BR_SAND } else if self.s == BLOSSOM { PLASTER } else if self.s == FEN || self.s == GROVE { BR_MOSSY } else if self.s == STEPPE { BR_CLAY } else if self.s == PINE { COBBLE } else { BR_STONE };
        self.base = if self.s == BLOSSOM { BR_STONE } else if self.s == HILL { BR_STONE } else if self.s == DESERT { BR_CLAY } else { COBBLE };
        self.roof = if self.s == DESERT || self.s == BLOSSOM || self.s == GROVE { ROOF_TEAL } else if self.s == HILL { ROOF_BLUE } else if self.s == VALE { ROOF_RED } else { THATCH };
    }
    /// A gate; the road runs along z and leaves towards +z. The origin is the middle of the passage.
    pub fn gate(&mut self, level: i32) -> House {
        self.begin(Job::Guard);
        self.masonry();
        if level == 2 {
            self.b.fill([-7, -1, -2], [7, -1, 2], self.base);
            for m in [-1_i32, 1] {
                let a = if m < 0 { -7 } else { 3 };
                let e = a + 4;
                for y in 0..=8 {
                    for z in -2..=2 {
                        for x in a..=e {
                            let rim = x == a || x == e || z == -2 || z == 2;
                            self.b.set(x, y, z, if rim { if y == 0 { self.base } else { self.wall } } else if y == 4 { self.floor } else if y == 8 { self.floor } else { AIR });
                        }
                    }
                }
                let c = a + 2;
                self.b.door(c, 0, -2, 2);
                for y in 0..=8 {
                    self.b.set(c + m, y, 1, LADDER | 2 << 8);
                }
                for y in 5..7 {
                    self.b.set(if m < 0 { a } else { e }, y, 0, AIR);
                    self.b.set(if m < 0 { e } else { a }, y, 0, AIR);
                }
                self.pane(c, 6, 2, true);
                self.pane(c, 6, -2, true);
                self.pane(c, 2, 2, true);
                if self.s == DESERT {
                    self.crown(a, e, -2, 2, 9);
                    self.dome(c, 0, 1, 9, ROOF_TEAL);
                } else if self.s == HILL || self.s == VALE {
                    self.crown(a, e, -2, 2, 9);
                } else {
                    self.b.fill([a, 9, -2], [e, 9, 2], AIR);
                    for x in [a, e] {
                        for z in [-2_i32, 2] {
                            self.b.set(x, 9, z, sh(self.post, S_PILLAR));
                            self.b.set(x, 10, z, sh(self.post, S_PILLAR));
                        }
                    }
                    self.hip(a, e, -2, 2, 11, 1, 99);
                }
                self.b.set(c, if self.s == HILL || self.s == VALE { 9 } else { 14 }, 0, at(prop::PENNANT, 1, self.dye_a | 0));
                self.b.set(c, 4, 3, at(prop::BANNER, 3, self.dye_a));
                self.b.set(c - m, 1, 3, at(prop::WALL_LAMP, 3, 0));
            }
            for x in -2..=2 {
                for z in -2..=2 {
                    for y in 0..4 {
                        self.b.set(x, y, z, AIR);
                    }
                    self.b.set(x, 4, z, if z.abs() == 2 { self.wall } else { self.floor });
                    if z.abs() == 2 {
                        self.b.set(x, 5, z, self.wall);
                        if z == 2 && x & 1 == 0 {
                            self.b.set(x, 6, z, self.wall);
                        } else {
                            self.b.set(x, 6, z, AIR);
                        }
                    } else {
                        self.b.set(x, 5, z, AIR);
                        self.b.set(x, 6, z, AIR);
                    }
                }
            }
            for z in (-2..=2).step_by(4) {
                self.b.set(-2, 3, z, sh(self.wall, S_STAIR_TOP + 0));
                self.b.set(2, 3, z, sh(self.wall, S_STAIR_TOP + 1));
            }
            for x in -2..=2 {
                self.b.set(x, 3, 1, at(prop::BARS, 3, 0));
                for y in 0..3 {
                    self.p.bars.push([x, y, 1, at(prop::BARS, 3, 0)]);
                }
            }
            self.b.set(-2, 2, -1, at(prop::WALL_LAMP, 1, 0));
            self.b.set(2, 2, -1, at(prop::WALL_LAMP, 0, 0));
            for x in [-2_i32, 2] {
                for y in 2..4 {
                    self.b.set(x, y, 0, at(prop::CHAIN, 3, 0));
                }
            }
            self.p.x0 = -7;
            self.p.x1 = 7;
            self.p.z0 = -3;
            self.p.z1 = 3;
        } else if level == 1 {
            let stone = self.s == HILL || self.s == DESERT || self.s == BLOSSOM;
            let leg = if stone { self.wall } else if self.post < 80 || self.post > 89 { LOG_OAK } else { self.post };
            self.b.fill([-5, -1, -1], [5, -1, 1], self.base);
            for m in [-1_i32, 1] {
                for y in 0..5 {
                    for x in 3..=5 {
                        for z in -1..=1 {
                            self.b.set(m * x, y, z, if stone { if y == 0 { self.base } else { self.wall } } else if x == 4 && z == 0 || y == 0 { if y == 0 { self.base } else { P_OAK } } else if x == 4 { P_OAK } else if z == 0 { P_OAK } else { leg });
                        }
                    }
                }
            }
            for x in -2..=2 {
                for z in -1..=1 {
                    for y in 0..4 {
                        self.b.set(x, y, z, AIR);
                    }
                    self.b.set(x, 4, z, self.floor);
                }
            }
            for x in -5..=5 {
                for z in -1..=1 {
                    let rim = (x == 5 || x == -5) || z != 0;
                    self.b.set(x, 5, z, if rim { sh(LOG_OAK, S_FENCE) } else { AIR });
                    self.b.set(x, 6, z, AIR);
                    if z != 0 && x.abs() < 3 {
                        self.b.set(x, 3, z, sh(leg, S_SLAB_TOP));
                    }
                }
            }
            for x in [-5_i32, 5] {
                for z in [-1_i32, 1] {
                    self.b.set(x, 5, z, sh(if stone { LOG_OAK } else { leg }, S_PILLAR));
                    self.b.set(x, 6, z, sh(if stone { LOG_OAK } else { leg }, S_PILLAR));
                }
            }
            self.gable(-5, 5, -1, 1, 7, true, 0);
            for x in -4..=4 {
                self.b.set(x, 7, 0, AIR);
            }
            self.b.set(4, 5, 0, LADDER | 1 << 8);
            for m in [-1_i32, 1] {
                self.b.set(m * 4, 2, 2, at(prop::BANNER, 3, self.dye_a));
                self.b.set(m * 3, 3, 2, at(prop::WALL_LAMP, 3, 0));
                self.b.set(m * 3, 2, -2, at(prop::WALL_LAMP, 2, 0));
            }
            for y in 0..5 {
                self.b.set(4, y, -2, LADDER | 2 << 8);
            }
            self.b.set(4, 5, -1, AIR);
            self.b.set(4, 5, 0, AIR);
            for x in -2..=2 {
                for y in 0..3 {
                    self.p.bars.push([x, y, 0, sh(P_OAK, S_PANEL_X)]);
                }
            }
            self.p.x0 = -5;
            self.p.x1 = 5;
            self.p.z0 = -2;
            self.p.z1 = 2;
        } else {
            let leg = if self.s == HILL || self.s == DESERT || self.s == BLOSSOM { self.wall } else { LOG_OAK };
            for m in [-1_i32, 1] {
                self.b.set(3 * m, -1, 0, self.base);
                self.b.set(2 * m, -1, 0, self.base);
                for y in 0..3 {
                    self.b.set(2 * m, y, 0, leg);
                }
                self.b.set(3 * m, 0, 0, if leg == LOG_OAK { sh(leg, S_FENCE) } else { leg });
                self.b.set(2 * m, 1, 1, at(prop::WALL_LAMP, 3, 0));
            }
            for x in -3..=3 {
                self.b.set(x, 3, 0, sh(if self.s == BLOSSOM { ROOF_TEAL } else { self.trim }, S_SLAB));
            }
            for x in -1..=1 {
                self.b.set(x, -1, 0, self.base);
                for y in 0..3 {
                    self.b.set(x, y, 0, AIR);
                }
                self.p.bars.push([x, 0, 0, sh(LOG_OAK, S_FENCE)]);
            }
            self.p.x0 = -3;
            self.p.x1 = 3;
            self.p.z1 = 0;
            self.p.z0 = self.p.z1;
        }
        self.finished()
    }
    fn crown(&mut self, x0: i32, x1: i32, z0: i32, z1: i32, y: i32) {
        for x in x0..=x1 {
            for z in z0..=z1 {
                let e = x == x0 || x == x1 || z == z0 || z == z1;
                self.b.set(x, y, z, if e { self.wall } else { AIR });
                self.b.set(x, y + 1, z, if e && x + z & 1 == 0 { self.wall } else { AIR });
            }
        }
    }
    /// A tower at a corner of the wall, with the door towards -z; h is the height of the walkway.
    pub fn turret(&mut self, level: i32, h: i32) -> House {
        self.begin(Job::Guard);
        self.masonry();
        if level == 2 {
            self.disc(2, 0, -1, self.base, self.base);
            self.drum(2, 0, 0, h + 3, self.wall, self.base);
            self.disc(2, 0, h - 1, self.wall, self.floor);
            self.disc(2, 0, h + 3, self.wall, self.floor);
            self.b.door(0, 0, -2, 2);
            for y in 0..=h + 3 {
                self.b.set(-1, y, 1, LADDER | 2 << 8);
            }
            for q in [[-2, 0], [2, 0], [0, -2]] {
                self.b.set(q[0], h, q[1], AIR);
                self.b.set(q[0], h + 1, q[1], AIR);
            }
            self.pane(0, h + 1, 2, true);
            for y in (2..h - 1).step_by(3) {
                self.pane(0, y, 2, true);
            }
            self.b.set(1, 1, 1, AIR);
            self.b.set(1, h, 1, LANTERN);
            self.b.set(1, 0, 1, at(prop::BARREL, 0, 0));
            if self.r.yes() {
                self.cone(0, 0, 2., h + 4, 0.8, self.roof, at(prop::PENNANT, 1, self.dye_a));
            } else {
                for z in -2..=2 {
                    for x in -2..=2 {
                        if inside(x, z, 2) && (!inside(x - 1, z, 2) || !inside(x + 1, z, 2) || !inside(x, z - 1, 2) || !inside(x, z + 1, 2)) {
                            self.b.set(x, h + 4, z, if x + z & 1 == 0 { self.wall } else { sh(self.wall, S_SLAB) });
                        }
                    }
                }
                self.b.set(0, h + 4, 0, at(prop::PENNANT, 1, self.dye_b));
            }
        } else {
            let mut leg = LOG_OAK;
            let y1 = h + 1;
            if self.post >= 80 && self.post <= 89 {
                leg = self.post;
            }
            for x in [-1_i32, 1] {
                for z in [-1_i32, 1] {
                    self.b.set(x, -1, z, self.base);
                    for y in 0..y1 + 3 {
                        self.b.set(x, y, z, sh(leg, S_PILLAR));
                    }
                }
            }
            for x in -1..=1 {
                for z in -1..=1 {
                    self.b.set(x, y1, z, self.floor);
                    if x != 0 && z != 0 {
                        continue;
                    }
                    for y in 0..y1 {
                        self.b.set(x, y, z, AIR);
                    }
                    self.b.set(x, y1 + 1, z, if x == 0 && z == 0 { AIR } else { sh(leg, S_FENCE) });
                    self.b.set(x, y1 + 2, z, AIR);
                }
            }
            for y in 0..=y1 {
                self.b.set(0, y, 0, LADDER | 3 << 8);
            }
            for y in 0..=y1 {
                self.b.set(0, y, 1, sh(leg, if y % 2 == 0 { S_SLAB_TOP } else { S_SLAB }));
            }
            self.hip(-1, 1, -1, 1, y1 + 3, 1, 99);
            self.b.set(0, y1 + 1, 0, AIR);
            self.b.set(1, y1, -2, at(prop::WALL_LAMP, 2, 0));
        }
        self.p.z0 = -3;
        self.p.x0 = self.p.z0;
        self.p.z1 = 3;
        self.p.x1 = self.p.z1;
        self.finished()
    }
    /// Where the guards sleep: rows of beds, weapon racks and a yard with straw men to fight.
    pub fn barracks(&mut self, n: i32) -> House {
        self.begin(Job::Guard);
        let half = n / 2;
        let d: i32 = 9;
        let w = (9_i32).max(half * 4 + 1);
        let x1 = w / 2;
        self.shell(w, d, 1, if self.s == DESERT { Roof::Flat } else { Roof::Gable });
        for i in 0..n {
            let mut x = -x1 + 1 + i % half * 4;
            let z = if i < half { -d + 1 } else { -3 };
            if x.abs() < 1 && z == -3 {
                x += 1;
            }
            self.b.set(x, 0, z, BED);
            self.b.set(x + 1, 0, z, AIR);
            self.b.set(x + 1, 1, z, AIR);
            self.p.beds.push([x + 1, 0, z, 1]);
            self.p.folk.push(Job::Guard);
            if x + 2 < x1 && self.b.get(x + 2, 0, z) == AIR && z != -3 {
                self.b.set(x + 2, 0, z, if self.r.yes() { CHEST } else { at(prop::RACK, 3, 0) });
            }
        }
        self.b.set(0, 0, -5, at(prop::TABLE, 3, 0));
        self.b.set(0, 1, -5, LANTERN);
        self.b.set(-1, 0, -5, at(prop::CHAIR, 1, self.dye_a));
        self.b.set(1, 0, -5, at(prop::CHAIR, 0, self.dye_a));
        self.plain_front(Job::Guard, x1);
        self.b.set(x1, 1, 0, at(prop::BANNER, 3, self.dye_a));
        self.b.set(-x1, 1, 0, at(prop::BANNER, 3, self.dye_a));
        for z in (-6..=-2).step_by(2) {
            self.b.set(x1 + 1, 0, z, at(if z == -4 { prop::RACK } else { prop::DUMMY }, 1, 11));
        }
        self.done(x1 + 1, d + 1)
    }
    /// The seat of the village: elder, scribe and guards live here. Every region has its own kind.
    fn hall(&mut self) -> House {
        self.begin(Job::Elder);
        let _w: i32 = 15;
        let d: i32 = 17;
        let x1: i32 = 7;
        let h: i32 = 5;
        let f = self.s.hall;
        if f == Roof::Gable && self.roof == THATCH && self.s == VALE {
            self.roof = ROOF_RED;
        }
        if self.s == STEPPE {
            self.wall = TIMBER;
            self.roof = WOOL_RED;
        }
        let x0 = -x1;
        let z0 = -d;
        let z1: i32 = -1;
        self.b.fill([x0, -1, z0], [x1, -1, z1], self.base);
        self.b.fill([x0 + 1, -1, z0 + 1], [x1 - 1, -1, z1 - 1], if self.base == MARBLE { MARBLE } else { self.floor });
        self.b.walls([x0, x1, z0, z1], 0, h - 1, self.post, self.base, self.wall);
        for z in (z0 + 4..z1).step_by(4) {
            for x in [x0, x1] {
                for y in 0..h {
                    self.b.set(x, y, z, self.post);
                }
            }
        }
        for x in [-3_i32, 3] {
            for y in 0..h {
                self.b.set(x, y, z1, self.post);
                self.b.set(x, y, z0, self.post);
            }
        }
        for z in (z0 + 2..z1 - 1).step_by(4) {
            for x in [x0, x1] {
                self.pane(x, 2, z, false);
                self.pane(x, 3, z, false);
            }
        }
        for x in [-5_i32, 5] {
            self.pane(x, 2, z1, true);
            self.pane(x, 3, z1, true);
            self.pane(x, 2, z0, true);
        }
        match f {
            Roof::Gable => {
                self.gable(x0, x1, z0, z1, h, false, self.wall);
                for x in [-1_i32, 0, 1] {
                    for y in h + 1..h + 4 - x.abs() {
                        self.pane(x, y, z1, true);
                    }
                }
                for z in (z0 + 4..z1).step_by(4) {
                    for x in x0 + 1..x1 {
                        self.b.set(x, h, z, sh(self.post, S_SLAB_TOP));
                    }
                }
            },
            Roof::Pagoda => {
                self.eaves(x0, x1, z0, z1, h);
                self.hip(x0, x1, z0, z1, h, 1, 3);
                let a = x0 + 3;
                let c = z0 + 3;
                let g = z1 - 3;
                for y in h + 2..h + 5 {
                    for z in c..=g {
                        for x in a..=-a {
                            let ex = x == a || x == -a;
                            let ez = z == c || z == g;
                            self.b.set(x, y, z, if ex && ez { self.post } else if ex || ez { if y == h + 3 && x + z & 1 == 0 { sh(GLASS, if ex { S_PANEL_Z } else { S_PANEL_X }) } else { self.wall } } else { AIR });
                        }
                    }
                }
                self.eaves(a, -a, c, g, h + 5);
                self.hip(a, -a, c, g, h + 5, 1, 99);
            },
            Roof::Hip => {
                self.flat(x0, x1, z0, z1, h);
                for cx in [x0, x1] {
                    for cz in [z0, z1] {
                        for y in -1..h + 4 {
                            for z in -1..=1 {
                                for x in -1..=1 {
                                    self.b.set(cx + x, y, cz + z, if x == 0 && z == 0 && y > h { AIR } else { BR_STONE });
                                }
                            }
                        }
                        self.hip(cx - 1, cx + 1, cz - 1, cz + 1, h + 4, 1, 99);
                        self.pane(cx, h + 2, cz + (if cz == z1 { 1 } else { -1 }), true);
                    }
                }
                let a: i32 = -4;
                let c: i32 = -13;
                let g: i32 = -5;
                for y in h + 1..h + 4 {
                    for z in c..=g {
                        for x in a..=-a {
                            let ex = x == a || x == -a;
                            let ez = z == c || z == g;
                            self.b.set(x, y, z, if ex || ez { if y == h + 2 && (x + z) % 2 == 0 && !(ex && ez) { sh(GLASS, if ex { S_PANEL_Z } else { S_PANEL_X }) } else { BR_STONE } } else { AIR });
                        }
                    }
                }
                self.hip(a, -a, c, g, h + 4, 1, 99);
                self.b.fill([a + 1, h, c + 1], [-a - 1, h, g - 1], AIR);
            },
            _ => {
                self.flat(x0, x1, z0, z1, h);
                let cz = (z0 + z1) / 2;
                self.disc(6, cz, h, BR_SAND, AIR);
                self.drum(6, cz, h + 1, h + 2, self.wall, 0);
                for a in [[-6, 0], [6, 0], [0, -6], [0, 6]] {
                    self.pane(a[0], h + 1, cz + a[1], a[0] == 0);
                }
                self.dome(0, cz, 6, h + 3, ROOF_TEAL);
                for cx in [x0, x1] {
                    for z in [z0, z1] {
                        for y in 0..h + 3 {
                            self.b.set(cx, y, z, self.post);
                        }
                        self.dome(cx, z, 1, h + 3, ROOF_TEAL);
                    }
                }
            },
        }
        // porch, banners and lamps
        self.b.fill([-3, 0, 0], [3, h - 1, 3], AIR);
        self.b.fill([-3, -1, 0], [3, -1, 3], self.base);
        for x in [-3_i32, 3] {
            for y in 0..4 {
                self.b.set(x, y, 3, sh(if self.base == MARBLE || self.s == DESERT { MARBLE } else { self.post }, S_PILLAR));
            }
        }
        for x in -4..=4 {
            for z in 0..=4 {
                self.b.set(x, 4, z, sh(if z == 4 || x.abs() == 4 { self.roof } else { self.floor }, S_SLAB));
            }
        }
        self.b.door(0, 0, z1, 3);
        for x in [-1_i32, 1] {
            self.b.set(x, 1, z1, sh(GLASS, S_PANEL_X));
            self.b.set(x, 0, z1, self.post);
        }
        for x in [-5_i32, 5] {
            self.b.set(x, 1, 0, at(prop::BANNER, 3, self.dye_a));
        }
        for x in [-2_i32, 2] {
            self.b.set(x, 0, 3, at(prop::BRAZIER, 3, 0));
        }
        // inside: a red carpet to the high seat, long tables, a map table, and chambers at the back
        for z in (z0 + 3..=-2).rev() {
            self.b.set(0, 0, z, at(prop::RUG, 3, self.dye_a));
        }
        self.b.set(0, 0, z0 + 1, at(prop::THRONE, 3, self.dye_a));
        self.p.work = Some([0, 0, z0 + 2, 3]);
        for x in [-2_i32, 2] {
            self.b.set(x, 0, z0 + 1, at(prop::BRAZIER, 3, 0));
            self.b.set(x, 2, z0 + 1, at(prop::BANNER, 3, if x < 0 { self.dye_a } else { self.dye_b }));
        }
        for x in [-4_i32, 4] {
            for z in -9..=-4 {
                self.b.set(x, 0, z, at(prop::TABLE, 3, 0));
                self.b.set(x - 1, 0, z, at(prop::CHAIR, 1, self.dye_a));
                self.b.set(x + 1, 0, z, at(prop::CHAIR, 0, self.dye_a));
                if z % 2 == 0 {
                    self.b.set(x, 1, z, if z == -6 { at(prop::CANDLES, 3, 0) } else { LANTERN });
                }
            }
        }
        self.b.set(-6, 0, -2, at(prop::LECTERN, 3, self.dye_b));
        self.b.set(6, 0, -2, at(prop::MAPTABLE, 3, 0));
        self.b.set(-6, 2, -8, at(prop::BANNER, 1, self.dye_b));
        self.b.set(6, 2, -8, at(prop::BANNER, 0, self.dye_b));
        let q = z0 + 5;
        for x in 3..=6 {
            for y in 0..3 {
                if x != 4 || y > 1 {
                    self.b.set(x, y, q, if y == 2 { sh(self.post, S_CUBE) } else { self.wall });
                    self.b.set(-x, y, q, if y == 2 { self.post } else { self.wall });
                }
            }
        }
        for z in z0 + 1..q {
            for y in 0..3 {
                self.b.set(3, y, z, self.wall);
                self.b.set(-3, y, z, self.wall);
            }
        }
        for x in [-6_i32, 6] {
            self.b.set(x, 0, z0 + 1, BED);
            self.b.set(x, 0, z0 + 3, BED);
            let o = if x < 0 { 1 } else { -1 };
            self.p.beds.push([x + o, 0, z0 + 1, if x < 0 { 1 } else { 0 }]);
            self.p.beds.push([x + o, 0, z0 + 3, if x < 0 { 1 } else { 0 }]);
            self.b.set(x + 2 * o, 0, z0 + 1, if x < 0 { SHELF } else { CHEST });
            self.b.set(x + 2 * o, 1, z0 + 1, LANTERN);
        }
        self.p.folk.extend([Job::Elder, Job::Scribe, Job::Guard, Job::Guard]);
        self.p.z1 = 4;
        self.done(9, 18)
    }
    /// Where the ruler of a big town lives: two tall floors between two towers, a terrace on pillars, a great room with a stair, chambers, a library and a study.
    fn manor(&mut self) -> House {
        self.begin(Job::Ruler);
        if self.roof == THATCH {
            self.roof = if self.s == PINE { ROOF_BLUE } else if self.s == FEN || self.s == GROVE { ROOF_TEAL } else if self.s == STEPPE { WOOL_RED } else { ROOF_RED };
        }
        if self.wall == WOOL || self.wall == LOG_PINE {
            self.wall = if self.s == PINE { P_PINE } else { PLASTER };
        }
        self.base = if self.s == DESERT { BR_SAND } else if self.s == PINE || self.s == STEPPE { BR_STONE } else if self.s == HILL { BR_SLATE } else { MARBLE };
        let f = if self.s == DESERT { Roof::Flat } else if self.s == BLOSSOM || self.s == GROVE { Roof::Pagoda } else if self.s == HILL { Roof::Hip } else { Roof::Gable };
        let x1: i32 = 8;
        let z0: i32 = -13;
        let fz = if f == Roof::Flat { -1 } else { 0 };
        self.shell(17, 13, 2, f);
        // two towers at the front corners, with a lamp behind their slits
        let t = if self.s == DESERT { BR_SAND } else if self.s == PINE || self.s == FEN { COBBLE } else { BR_STONE };
        for c in [-x1, x1] {
            for y in -1..9 {
                for z in -2..=0 {
                    for x in c - 1..=c + 1 {
                        self.b.set(x, y, z, if y == 3 || y == 8 { self.base } else { t });
                    }
                }
            }
            for y in [1_i32, 5] {
                self.b.set(c, y, -1, LANTERN);
                self.pane(c, y, 0, true);
                self.b.set(c + (if c < 0 { -1 } else { 1 }), y, -1, sh(GLASS, S_PANEL_Z));
            }
            if f == Roof::Flat {
                self.b.fill([c - 1, 9, -2], [c + 1, 9, 0], self.base);
                self.dome(c, -1, 1, 10, ROOF_TEAL);
            } else {
                self.hip(c - 1, c + 1, -2, 0, 9, 1, 99);
            }
        }
        // the terrace on pillars, with a door from the floor above
        self.b.fill([-3, -1, 0], [3, -1, 3], self.base);
        for x in [-3_i32, 3] {
            for y in 0..3 {
                self.b.set(x, y, 3, sh(if self.base == BR_SLATE { BR_STONE } else { self.base }, S_PILLAR));
            }
        }
        for z in fz + 1..=3 {
            for x in -3..=3 {
                let e = z == 3 || x == 3 || x == -3;
                self.b.set(x, 3, z, sh(if e { self.base } else { self.floor }, S_SLAB_TOP));
                self.b.set(x, 4, z, if e { sh(LOG_OAK, S_FENCE) } else { AIR });
            }
        }
        for x in [-3_i32, 3] {
            self.b.set(x, 5, 3, LANTERN);
        }
        self.b.door(0, 4, fz, 3);
        for x in [-2_i32, 2] {
            let v1 = at(prop::SHRUB, 3, self.dye());
            self.b.set(x, 4, 2, v1);
        }
        // hedges, flowers and banners along the front
        for o in [-1_i32, 1] {
            for x in 4..=8 {
                for z in 1..=3 {
                    self.b.set(o * x, -1, z, GRASS);
                }
            }
            let leaf = if self.s == BLOSSOM { L_CHERRY } else if self.s == PINE { L_PINE } else { L_OAK };
            if self.s != DESERT {
                for x in 4..=8 {
                    self.b.set(o * x, 0, 3, leaf);
                }
            }
            for x in 4..=7 {
                self.b.set(o * x, 0, 1, [FL_RED, FL_WHITE, FL_YELLOW, FL_BLUE][(x + (if o > 0 { 1 } else { 0 }) & 3) as usize]);
            }
            self.b.set(o * 5, 1, 0, at(prop::BANNER, 3, if o < 0 { self.dye_a } else { self.dye_b }));
            self.b.set(o * 3, 0, 1, at(prop::BRAZIER, 3, 0));
            self.p.posts.push([o * 2, 0, 3, 3]);
        }
        // the great room: a carpet to the high seat between two walls of chambers
        self.b.fill([-2, -1, z0 + 1], [2, -1, -2], if self.base == BR_SLATE { BR_STONE } else { self.base });
        for z in (z0 + 3..=-2).rev() {
            self.b.set(0, 0, z, at(prop::RUG, 3, self.dye_a));
        }
        self.b.set(0, 0, z0 + 1, at(prop::THRONE, 3, self.dye_a));
        self.p.work = Some([0, 0, z0 + 2, 3]);
        for x in [-2_i32, 2] {
            self.b.set(x, 0, z0 + 1, at(prop::BRAZIER, 3, 0));
            self.b.set(x, 2, z0 + 1, at(prop::BANNER, 3, if x < 0 { self.dye_a } else { self.dye_b }));
        }
        for o in [-1_i32, 1] {
            for y in 0..3 {
                for z in z0 + 1..=-8 {
                    self.b.set(o * 3, y, z, if z == -8 { self.post } else { self.wall });
                }
                for x in 4..=7 {
                    if x != 5 || y > 1 {
                        self.b.set(o * x, y, -8, if y == 2 { self.post } else { self.wall });
                    }
                }
            }
            self.b.set(o * 2, 1, -8, AIR);
        }
        for o in [-1_i32, 1] {
            self.b.set(o * 7, 0, -12, BED);
            self.b.set(o * 7, 0, -10, BED);
            self.p.beds.push([o * 6, 0, -12, if o < 0 { 1 } else { 0 }]);
            self.p.beds.push([o * 6, 0, -10, if o < 0 { 1 } else { 0 }]);
            self.b.set(o * 4, 0, -12, if o < 0 { SHELF } else { CHEST });
            self.b.set(o * 4, 1, -12, LANTERN);
            if o < 0 {
                self.b.set(-5, 0, -12, CHEST);
            } else {
                self.b.set(4, 0, -10, at(prop::RACK, 1, 0));
            }
        }
        self.p.folk.extend([Job::Ruler, Job::Villager, Job::Guard, Job::Guard]);
        // a long table on one side, a stair and books on the other
        for z in -6..=-3 {
            self.b.set(5, 0, z, at(prop::TABLE, 3, 0));
            self.b.set(4, 0, z, at(prop::CHAIR, 1, self.dye_a));
            self.b.set(6, 0, z, at(prop::CHAIR, 0, self.dye_a));
            self.b.set(5, 1, z, if z == -3 { at(prop::VASES, 3, self.dye_b) } else if z == -5 { at(prop::CANDLES, 3, 0) } else if z == -6 { LANTERN } else { at(prop::BREAD, 3, 0) });
        }
        for k in 0..4 {
            self.b.set(-7, k, -3 - k, sh(self.floor, S_STAIR + 3));
            for y in 0..k {
                self.b.set(-7, y, -3 - k, self.floor);
            }
            if k == 1 || k == 2 {
                self.b.set(-7, 3, -3 - k, AIR);
            }
            if k < 3 {
                self.b.set(-6, 4, -3 - k, sh(LOG_OAK, S_FENCE));
            }
        }
        self.b.set(-7, 4, -2, sh(LOG_OAK, S_FENCE));
        self.b.set(-6, 0, -7, SHELF);
        self.b.set(-6, 1, -7, SHELF);
        self.b.set(-4, 0, -7, SHELF);
        self.b.set(-4, 1, -7, LANTERN);
        self.b.set(-4, 0, -3, at(prop::MAPTABLE, 3, 0));
        // upstairs: a study, a harp and what the town has saved
        for x in -2..=2 {
            for z in -7..=-5 {
                self.b.set(x, 4, z, at(prop::RUG, 3, self.dye_b));
            }
        }
        self.b.set(0, 4, -12, SHELF);
        self.b.set(0, 5, -12, SHELF);
        self.b.set(-2, 4, -12, SHELF);
        self.b.set(-2, 5, -12, LANTERN);
        self.b.set(2, 4, -12, SHELF);
        self.b.set(2, 5, -12, SHELF);
        self.b.set(0, 4, -9, at(prop::TABLE, 3, 0));
        self.b.set(0, 5, -9, at(prop::CANDLES, 3, 0));
        self.b.set(0, 4, -10, at(prop::CHAIR, 3, self.dye_a));
        self.b.set(6, 4, -12, CHEST);
        self.b.set(4, 4, -12, CHEST);
        self.b.set(7, 4, -9, at(prop::HARP, 0, 0));
        self.b.set(-7, 4, -12, at(prop::VASES, 1, self.dye_a));
        self.b.set(-6, 4, -10, at(prop::LECTERN, 1, self.dye_b));
        self.b.set(6, 4, -4, at(prop::TABLE, 0, 0));
        self.b.set(6, 5, -4, LANTERN);
        self.b.set(5, 4, -4, at(prop::CHAIR, 1, self.dye_b));
        let v2 = at(prop::SHRUB, 3, self.dye());
        self.b.set(4, 4, -2, v2);
        self.p.z1 = 4;
        self.done(10, 14)
    }
    /// What stands on the village square: a well, a fountain, the founder's statue, a bell or a garden.
    pub fn centre(&mut self, kind: i32) -> House {
        self.begin(Job::Villager);
        let q: i32 = 5;
        for z in -q..=q {
            for x in -q..=q {
                if inside(x, z, q) {
                    self.b.set(x, -1, z, if x * x + z * z > 17 && x * x + z * z < 24 { if self.base == COBBLE { BR_STONE } else { COBBLE } } else { self.base });
                    for y in 0..4 {
                        self.b.set(x, y, z, AIR);
                    }
                }
            }
        }
        match kind {
            0 => {
                self.b.fill([-1, 0, -1], [1, 0, 1], BR_STONE);
                self.b.set(0, 0, 0, WATER);
                self.b.set(0, -1, 0, WATER);
                self.b.set(0, -2, 0, BR_STONE);
                for x in [-1_i32, 1] {
                    for y in 1..3 {
                        self.b.set(x, y, 0, sh(LOG_OAK, S_FENCE));
                    }
                }
                self.hip(-1, 1, -1, 1, 3, 0, 9);
                self.b.set(0, 3, 0, sh(LOG_OAK, S_SLAB_TOP));
                for y in 1..3 {
                    self.b.set(0, y, 0, at(prop::CHAIN, 3, 0));
                }
            },
            1 => {
                for z in -3..=3 {
                    for x in -3..=3 {
                        if inside(x, z, 3) {
                            let e = !inside(x - 1, z, 3) || !inside(x + 1, z, 3) || !inside(x, z - 1, 3) || !inside(x, z + 1, 3);
                            self.b.set(x, 0, z, if e { sh(MARBLE, S_SLAB) } else { WATER });
                            self.b.set(x, -1, z, MARBLE);
                        }
                    }
                }
                self.b.set(0, 0, 0, MARBLE);
                self.b.set(0, 1, 0, sh(MARBLE, S_PILLAR));
                self.b.set(0, 2, 0, MARBLE);
                self.b.set(0, 3, 0, CRYSTAL_CYAN | PLACED);
            },
            2 => {
                self.b.set(0, 0, 0, at(prop::STATUE, 3, self.dye_a));
                for a in [[-3, 0, 1], [3, 0, 0], [0, -3, 2], [0, 3, 3]] {
                    self.b.set(a[0], 0, a[1], at(prop::FLOWERBOX, a[2], self.dye_a));
                }
            },
            3 => {
                self.b.fill([-1, 0, -1], [1, 0, 1], sh(self.base, S_SLAB));
                self.b.set(0, 0, 0, self.base);
                self.b.set(0, 1, 0, at(prop::BELL, 3, 0));
                for x in [-1_i32, 1] {
                    self.b.set(x, 0, 0, self.base);
                }
            },
            _ => {
                for a in [[-3, -3], [3, -3], [-3, 3], [3, 3]] {
                    self.b.set(a[0], 0, a[1], MARBLE);
                    let v1 = at(prop::SHRUB, 3, self.dye());
                    self.b.set(a[0], 1, a[1], v1);
                }
                for x in -1..=1 {
                    for z in -1..=1 {
                        if x != 0 || z != 0 {
                            let v2 = at(prop::FLOWERBOX, if x == -1 { 0 } else if x == 1 { 1 } else if z < 0 { 2 } else { 3 }, self.dye());
                            self.b.set(x, 0, z, v2);
                        }
                    }
                }
                self.b.set(0, 0, 0, MARBLE);
                self.b.set(0, 1, 0, at(prop::BRAZIER, 3, 0));
            },
        }
        let mut k: i32 = 0;
        for a in [[-4, -2, 1], [4, 2, 0], [-2, 4, 2], [2, -4, 3]] {
            self.b.set(a[0], 0, a[1], if ({ let t3 = k; k += 1; t3 }) % 2 == 0 { at(prop::LAMPPOST, a[2], 0) } else { at(prop::CHAIR, a[2] ^ 1, self.dye_a) });
        }
        self.p.z0 = -q;
        self.p.x0 = self.p.z0;
        self.p.z1 = q;
        self.p.x1 = self.p.z1;
        self.finished()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Draws every house that hp.HouseLog drew with Java: HP_HOUSES names its file.
    #[test]
    fn same_as_java() {
        let Ok(file) = std::env::var("HP_HOUSES") else { return };
        let all = std::fs::read(file).unwrap();
        let (facts, log) = all.split_at(Facts::SIZE);
        let f = &Facts::read(facts);
        let styles = [CAMP, COURT, VALE, HILL, PINE, DESERT, BLOSSOM, FEN, STEPPE, GROVE];
        let (mut n, mut bad) = (0, 0);
        for l in log.chunks_exact(12) {
            let (s, kind, arg, seed) = (l[0] as usize, l[1], l[2] as i32, l[3] as i32);
            let want = i64::from_be_bytes(l[4..].try_into().unwrap());
            let (a, b) = (seed.wrapping_mul(0x3f1d57) & 0xffffff, seed.wrapping_mul(0x91c2a3) & 0xffffff);
            let mut w = Houses::new(f, styles[s], Random::new(seed as i64 * 977 + arg as i64), a, b);
            let mut h = 1469598103934665603i64;
            let mut mix = |v: i32| h = (h ^ v as i64).wrapping_mul(1099511628211);
            for _ in 0..2 {
                let p = match kind {
                    0 => w.build(Job::ALL[arg as usize]),
                    1 => w.gate(arg),
                    2 => w.turret(arg, 4 + seed % 4),
                    3 => w.barracks(arg + 2),
                    4 => w.centre(arg),
                    _ => w.stall(Job::ALL[seed as usize % Job::ALL.len()], arg > 0),
                };
                let p = p.turned(f, seed);
                for l in [&p.b.cells, &p.beds, &p.posts, &p.smoke, &p.bars] {
                    mix(l.len() as i32);
                    l.as_flattened().iter().for_each(|&v| mix(v));
                }
                p.folk.iter().for_each(|&j| mix(j as i32));
                p.work.iter().flatten().for_each(|&v| mix(v));
                [p.job as i32, p.x0, p.x1, p.z0, p.z1].map(&mut mix);
            }
            n += 1;
            if h != want {
                bad += 1;
                if seed == 1 {
                    println!("{} kind {kind} argument {arg} seed {seed} is different", styles[s].town);
                }
            }
        }
        println!("{n} houses, {bad} different");
        assert_eq!(bad, 0);
    }
}
