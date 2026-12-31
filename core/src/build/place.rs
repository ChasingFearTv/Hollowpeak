//! Buildings that stand alone in the land: castles that are lived in and castles that have fallen, watchtowers, lighthouses, inns, mills
//! with their fields, houses inside mushrooms, tea houses and stepped shrines. Place.java does the same: change both.
use super::blueprint::Blueprint;
use super::facts::{Facts, at, sh};
use super::houses::{self, Houses, Roof};
use super::ids::Place as Type;
use super::ids::*;
use super::plan::{About, Gen, Plan, Spot};
use super::sites::state;
use super::{deepwell, forsaken, lair};
use crate::cover::{BADLANDS, ELDER, FIELDS, GLADE, MARSH, MOOR};
use crate::exact::{atan2, cos, exp, hypot, pow, sin};
use crate::gen_rng::Rng;
use crate::grove::round;
use crate::java_random::Random;
use crate::land::clamp;
use crate::world::Cell;
use std::collections::HashMap;
use std::f64::consts::PI;

impl Type {
    pub fn reach(self) -> i32 {
        Self::FACTS[self as usize].1
    }
    pub fn rough(self) -> f64 {
        Self::FACTS[self as usize].2
    }
    /// Who rules a lair.
    pub fn lord(self) -> Option<Kind> {
        Self::FACTS[self as usize].3
    }
    pub fn bios(self) -> &'static [i32] {
        Self::FACTS[self as usize].4
    }
    /// How many names there are for one.
    pub fn titles(self) -> i32 {
        Self::FACTS[self as usize].5
    }
}

/// A building before it is planned: Place.Site.
#[derive(Clone, Copy)]
pub struct Site {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub seed: i32,
    pub bio: i32,
    pub turns: i32,
    pub kind: Type,
    /// What Place.title makes a name of.
    pub names: [i32; 4],
    /// The two colours of its state.
    pub colors: [i32; 2],
}

/// What the game knows about a building besides its blocks.
pub struct Place {
    pub site: Site,
    /// The best chest, something to read, the telescope and the way in.
    pub marks: [Option<[i32; 4]>; 4],
    /// Seat of the lord or lady, and the foot of the waterfall.
    pub seats: [Option<[f64; 4]>; 2],
    /// Where people meet, and where foes stand.
    pub stands: [Vec<[f64; 4]>; 2],
    /// Numbers for the words in the book, see Place.words.
    pub page: Vec<i32>,
    /// How many houses of a forsaken village found ground to stand on.
    pub houses: i32,
}

impl Place {
    /// In the order in which Place.java reads them.
    pub fn numbers(&self, o: &mut Vec<f64>) {
        let s = &self.site;
        o.extend([s.x, s.y, s.z, s.seed, s.bio, s.turns, s.kind as i32].map(f64::from));
        o.extend(s.names.map(f64::from));
        for m in &self.marks {
            o.push(m.map_or(0., |_| 1.));
            o.extend(m.unwrap_or_default().map(f64::from));
        }
        for m in &self.seats {
            o.push(m.map_or(0., |_| 1.));
            o.extend(m.unwrap_or_default());
        }
        for l in &self.stands {
            o.push(l.len() as f64);
            o.extend(l.as_flattened());
        }
        o.push(self.page.len() as f64);
        o.extend(self.page.iter().map(|&v| f64::from(v)));
        o.push(self.houses as f64);
    }
}

/// A building while it is planned. Everything ending in 0 is counted from the middle, before the turn.
pub struct Draft<'a, 'g> {
    pub g: &'g mut Gen<'a>,
    pub f: &'a Facts,
    pub p: Plan,
    pub site: Site,
    /// The first free layer inside.
    pub top: i32,
    pub r: Rng,
    dice: Random,
    pub b: Blueprint,
    /// What stands on the grass above the lizard folk, and how high over their lowest floor that is.
    pub arch: Blueprint,
    pub arch_y: i32,
    folk: Vec<([i32; 7], Job)>,
    pub chest0: Option<[i32; 3]>,
    pub book0: Option<[i32; 3]>,
    pub scope0: Option<[i32; 3]>,
    pub gate0: Option<[i32; 3]>,
    pub seat0: Option<[f64; 4]>,
    pub fall0: Option<[f64; 4]>,
    pub spots0: Vec<[f64; 4]>,
    foes0: Vec<[f64; 4]>,
    /// What a forsaken village has found out about the land already.
    pub chest: Option<[i32; 4]>,
    pub foes: Vec<[f64; 4]>,
    pub houses: i32,
    pub page: Vec<i32>,
    stone: i32,
    base: i32,
    trim: i32,
    roof: i32,
    beam: i32,
    pub dye_a: i32,
    pub dye_b: i32,
}

pub const CELL: i32 = 620;
const A: i32 = 18;
/// A lighthouse gets slimmer in clear steps, so that every ring of it stays round.
pub fn girth(y: i32) -> f64 {
    4.5 - ((0_i32).max(y) / 8) as f64 * 0.5
}
/// How often a drawing that looks to +z has to be turned to look that way.
fn turns_to(way: (i32, i32)) -> i32 {
    (0..4).find(|&t| super::blueprint::spin(0, 1, t) == way).unwrap_or(0)
}

impl Gen<'_> {
    /// Kind 8.
    pub fn place(&mut self, k: Cell) -> Option<Plan> {
        self.place_site(k).map(|s| self.build(s))
    }

    /// Lowest and highest land on rings around a place.
    pub fn range(&mut self, x: i32, z: i32, h: f64, reach: i32) -> (f64, f64) {
        let (mut lo, mut hi) = (h, h);
        for k in 0..12 {
            for q in [0.5, 1.] {
                let v = self.column(x as f64 + cos(k as f64 * 0.5236) * reach as f64 * q, z as f64 + sin(k as f64 * 0.5236) * reach as f64 * q).h;
                (lo, hi) = (lo.min(v), hi.max(v));
            }
        }
        (lo, hi)
    }
    /// Does a hole in the land come this close?
    pub fn torn(&mut self, x: i32, z: i32, far: i32, reach: f64) -> bool {
        let (x, z) = (x as f64, z as f64);
        self.w.chasms_near(self.m, x, z, far as f64).iter().any(|q| hypot(q[0] - x, q[1] - z) < q[2] + reach)
    }

    fn place_site(&mut self, (gx, gz): Cell) -> Option<Site> {
        let w = self.w;
        if w.n.hash(gx, gz, 770) > 0.90 {
            return None;
        }
        let mut r = Rng::of((w.n.hash(gx, gz, 771) * 4e9) as i64 as i32);
        let mut best = None;
        let mut bs: f64 = 1e9;
        let sea = SEA as f64;
        for i in 0..16 {
            let x = ((gx as f64 + 0.1 + 0.8 * r.next()) * CELL as f64) as i32;
            let z = ((gz as f64 + 0.1 + 0.8 * r.next()) * CELL as f64) as i32;
            let roll = r.next();
            let luck = r.next();
            let c = *self.column(x as f64 + 0.5, z as f64 + 0.5);
            let h = c.h;
            if h < sea + 3.5 || x.wrapping_mul(x).wrapping_add(z.wrapping_mul(z)) < 120 * 120 || h > sea + 190. {
                continue;
            }
            let pick = |l: &[(f64, Type)]| l.iter().find(|q| roll < q.0).unwrap_or(&l[l.len() - 1]).1;
            let t = if c.land < 0.995 && h < sea + 26. && roll < 0.75 {
                Type::Light
            } else if luck < 0.17 {
                pick(&[(0.56, Type::Castle), (1., Type::Fallen)])
            } else if w.style.wilds && luck < 0.205 && c.mm < 0.08 {
                Type::Forsaken
            } else if c.mm > 0.12 {
                pick(&[(0.72, Type::Watch), (1., Type::Shrine)])
            } else {
                match c.bio {
                    0 | 5 | FIELDS | 2 => pick(&[(0.36, Type::Farm), (0.62, Type::Inn), (0.84, Type::Watch), (1., Type::Shrine)]),
                    3 | GLADE => pick(&[(0.52, Type::Villa), (0.74, Type::Shroom), (1., Type::Inn)]),
                    1 | ELDER | MARSH => pick(&[(0.5, Type::Shroom), (0.8, Type::Shrine), (1., Type::Watch)]),
                    4 | 6 | BADLANDS => pick(&[(0.55, Type::Shrine), (0.82, Type::Watch), (1., Type::Inn)]),
                    _ => pick(&[(0.42, Type::Watch), (0.72, Type::Inn), (1., Type::Shrine)]),
                }
            };
            let reach = t.reach();
            if c.edge < reach as f64 * 0.8 + 5. || w.near_site(self.m, x as f64, z as f64, (reach + 34) as f64) || w.ruins_near(self.m, x as f64, z as f64, (reach + 34) as f64) || w.trail_near(self.m, x as f64, z as f64, (reach + 12) as f64) {
                continue;
            }
            let (lo, hi) = self.range(x, z, h, reach);
            let rough = (hi - lo) / t.rough();
            if lo < sea + 1.4 || rough > 1.9 || w.door(self.m, x as f64, z as f64, (reach + 26) as f64) || w.vaults_near(self.m, x as f64, z as f64, (reach + 106) as f64, 2) || self.torn(x, z, reach + 70, reach as f64 + 12.) {
                continue;
            }
            let wanted = match t {
                Type::Castle | Type::Fallen => -1.0,
                Type::Light => -0.7,
                Type::Watch => 0.75,
                Type::Shrine => 0.05,
                Type::Shroom => -0.1,
                _ => -0.75,
            };
            let score = rough + i as f64 * 0.05 + wanted;
            if score >= bs {
                continue;
            }
            bs = score;
            let y = ((lo + hi) * 0.25 + h * 0.5 - 0.5).floor() as i32;
            best = Some(Site { x, y, z, seed: 0, bio: c.bio, turns: 0, kind: t, names: [0; 4], colors: [0; 2] });
        }
        let mut s = best?;
        s.seed = (r.next() * 4e9) as i64 as i32;
        let mut q = Rng::of(s.seed);
        s.colors = state(&w.n, s.x as f64, s.z as f64);
        s.names = [q.n(FIRST_NAMES), q.n(NAMES), 0, 0];
        self.turn(&mut s);
        for (o, n) in s.names[2..].iter_mut().zip(match s.kind {
            Type::Forsaken => [4, 0],
            Type::Castle | Type::Fallen => [5, 0],
            Type::Inn => [6, 7],
            _ => [0, 0],
        }) {
            *o = if n > 0 { q.n(n) } else { 0 };
        }
        Some(s)
    }
    /// The front looks down the slope.
    pub fn turn(&mut self, s: &mut Site) {
        let mut low = 1e9;
        let far = s.kind.reach() + 6;
        for d in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
            let v = self.column((s.x + d.0 * far) as f64, (s.z + d.1 * far) as f64).h;
            if v < low && v > SEA as f64 + 1.5 {
                low = v;
                s.turns = turns_to(d);
            }
        }
    }

    /// The whole building.
    pub fn build(&mut self, s: Site) -> Plan {
        let w = self.w;
        let mut d = Draft {
            f: &w.facts,
            p: Plan::new([s.x, s.y, s.z], super::dressing::or_ruin(Type::FACTS[s.kind as usize].0)),
            site: s,
            top: s.y + 1,
            r: Rng::of(s.seed.wrapping_mul(13).wrapping_add(5)),
            dice: Random::new(s.seed as i64 * 77),
            b: Blueprint::default(),
            arch: Blueprint::default(),
            arch_y: 0,
            folk: vec![],
            chest0: None,
            book0: None,
            scope0: None,
            gate0: None,
            seat0: None,
            fall0: None,
            spots0: vec![],
            foes0: vec![],
            chest: None,
            foes: vec![],
            houses: 0,
            page: vec![],
            stone: 0,
            base: 0,
            trim: 0,
            roof: 0,
            beam: 0,
            dye_a: houses::dye(s.colors[0]),
            dye_b: houses::dye(s.colors[1]),
            g: self,
        };
        d.draw();
        d.finish()
    }
}

impl Draft<'_, '_> {
    fn draw(&mut self) {
        let s = self.site;
        self.p.clear = (s.kind.reach()
            + match s.kind {
                Type::Castle | Type::Fallen | Type::Forsaken => 1,
                Type::Light => 12,
                Type::Watch => 7,
                Type::Shroom => 6,
                _ => if s.kind.lord().is_some() { 8 } else { 3 },
            }) as f64;
        if s.kind == Type::Deepwell {
            // nothing of it but the arch is part of the land: what is drawn replaces the rock, block by block
            self.p.clear = 9.;
            deepwell::draw(self);
            for c in self.b.rotated(self.f, s.turns).cells {
                let k = self.f.k(c[3]);
                if self.f.hangs(c[3]) || k == K_PLANT || k == K_LEAF {
                    // such things only ever take the place of air
                    self.p.add(s.x + c[0], self.top + c[1], s.z + c[2], AIR, 0);
                }
                self.p.add(s.x + c[0], self.top + c[1], s.z + c[2], c[3], 0);
            }
            self.g.stamp(&mut self.p, &self.arch, s.x, self.top + self.arch_y, s.z, s.turns);
            return;
        }
        [self.stone, self.base, self.trim, self.roof, self.beam] = match s.bio {
            4 | 5 | BADLANDS => [BR_SAND, BR_CLAY, BR_CLAY, ROOF_TEAL, P_PALM],
            7 | 8 | 9 | MOOR => [BR_STONE, BR_SLATE, BR_SLATE, ROOF_BLUE, LOG_PINE],
            3 | GLADE => [MARBLE, BR_STONE, BR_SLATE, ROOF_BLUE, LOG_CHERRY],
            1 | 6 | ELDER | MARSH => [BR_STONE, BR_MOSSY, COBBLE, ROOF_TEAL, LOG_OAK],
            _ => [BR_STONE, COBBLE, BR_SLATE, if self.r.next() < 0.5 { ROOF_RED } else { ROOF_BLUE }, LOG_OAK],
        };
        match s.kind {
            Type::Castle | Type::Fallen => self.castle(),
            Type::Watch => self.watch(),
            Type::Light => self.light(),
            Type::Farm => self.farm(),
            Type::Inn => self.inn(),
            Type::Shroom => self.shroom(),
            Type::Villa => self.villa(),
            Type::Shrine => self.shrine(),
            Type::Forsaken => forsaken::draw(self),
            _ => lair::draw(self),
        }
        if s.kind == Type::Fallen {
            self.fall();
        }
        self.clearing();
        self.g.stamp(&mut self.p, &self.b, s.x, self.top, s.z, s.turns);
    }
    /// Takes away what the hill would push into rooms and yards.
    fn clearing(&mut self) {
        let mut low: HashMap<Spot, i32> = HashMap::new();
        for c in self.b.rotated(self.f, self.site.turns).cells {
            if c[3] & 255 != AIR && !self.f.hangs(c[3]) {
                low.entry((c[0], c[2])).and_modify(|l| *l = c[1].min(*l)).or_insert(c[1]);
            }
        }
        for ((x, z), l) in low {
            if l < 0 {
                let (x, z) = (self.site.x + x, self.site.z + z);
                let h = self.g.column(x as f64 + 0.5, z as f64 + 0.5).h + 3.;
                for y in (self.top..).take_while(|&y| (y as f64) < h) {
                    self.p.add(x, y, z, AIR, 0);
                }
            }
        }
    }
    pub fn spin(&self, x: i32, y: i32, z: i32, mut s: i32) -> [i32; 4] {
        let (x, z) = super::blueprint::spin(x, z, self.site.turns);
        for _ in 0..self.site.turns {
            s = [2, 3, 1, 0][s as usize];
        }
        [self.site.x + x, self.top + y, self.site.z + z, s]
    }
    fn spun(&self, [mut x, y, mut z, mut a]: [f64; 4]) -> [f64; 4] {
        for _ in 0..self.site.turns {
            (x, z) = (-z, x);
            a -= PI / 2.;
        }
        [self.site.x as f64 + 0.5 + x, self.top as f64 + y, self.site.z as f64 + 0.5 + z, a]
    }
    fn finish(mut self) -> Plan {
        for &(q, job) in &self.folk {
            let a = self.spin(q[0], q[1], q[2], 0);
            let w = if q[4] == -99 { [a[0], -1, a[2], 0] } else { self.spin(q[3], q[4], q[5], q[6]) };
            self.p.folk.push([a[0], a[1], a[2], w[0], w[1], w[2], w[3], job as i32, self.dice.index(1 << 20)]);
        }
        let mark = |q: Option<[i32; 3]>| q.map(|q| self.spin(q[0], q[1], q[2], 0));
        let marks = [mark(self.chest0).or(self.chest), mark(self.book0), mark(self.scope0), mark(self.gate0)];
        let seats = [self.seat0, self.fall0].map(|q| q.map(|q| self.spun(q)));
        let mut foes = std::mem::take(&mut self.foes);
        foes.extend(self.foes0.iter().map(|&q| self.spun(q)));
        if let Some(g) = marks[3] {
            self.p.at = [g[0], g[1], g[2]];
        }
        let stands = [self.spots0.iter().map(|&q| self.spun(q)).collect(), foes];
        self.p.about = About::Place(Place { site: self.site, marks, seats, stands, page: self.page, houses: self.houses });
        self.p
    }
    /// Somebody lives here: bed, place of work and the side they look to.
    #[allow(clippy::too_many_arguments)]
    pub fn lives(&mut self, j: Job, bx: i32, by: i32, bz: i32, wx: i32, wy: i32, wz: i32, side: i32) {
        self.folk.push(([bx, by, bz, wx, wy, wz, side], j));
    }
    pub fn foe(&mut self, x: f64, y: f64, z: f64, yaw: f64) {
        self.foes0.push([x, y, z, yaw]);
    }
    pub fn prop(&mut self, x: i32, y: i32, z: i32, id: i32, side: i32) {
        self.dyed(x, y, z, id, side, 0);
    }
    pub fn dyed(&mut self, x: i32, y: i32, z: i32, id: i32, side: i32, dye: i32) {
        self.b.set(x, y, z, at(id, side, dye));
    }
    /// Masonry with a stone of another colour here and there.
    pub fn wall(&mut self, x: i32, y: i32, z: i32) -> i32 {
        let q = self.g.w.n.hash(self.site.x + x * 7 + y * 131, self.site.z + z * 13 + y * 17, 772);
        if q < 0.07 { if self.base == BR_SLATE { COBBLE } else { self.base } } else if q < 0.10 && self.stone == BR_STONE { BR_MOSSY } else { self.stone }
    }
    /// Puts another drawing in.
    pub fn put(&mut self, o: &Blueprint, x: i32, y: i32, z: i32, turns: i32) {
        for c in o.rotated(self.f, turns).cells.clone() {
            self.b.set(x + c[0], y + c[1], z + c[2], c[3]);
        }
    }
    /// Puts a house of the region in, with everybody who lives there.
    pub fn house(&mut self, job: Job, x: i32, z: i32, turns: i32) {
        let [a, b] = self.site.colors;
        let mut draw = Houses::new(self.f, houses::style(self.site.bio, false), std::mem::replace(&mut self.dice, Random::new(0)), a, b);
        let p = draw.build(job).turned(self.f, turns);
        self.dice = draw.r;
        self.put(&p.b, x, 0, z, 0);
        for (i, (q, &who)) in p.beds.iter().zip(&p.folk).enumerate() {
            let [wx, wy, wz, side] = p.work.filter(|_| i == 0).map_or([0, -99, 0, 0], |w| [x + w[0], w[1], z + w[2], w[3]]);
            self.lives(who, x + q[0], q[1], z + q[2], wx, wy, wz, side);
        }
    }
    pub fn tree(&mut self, x: i32, z: i32, log: i32, leaf: i32, h: i32) {
        for y in 0..h {
            self.b.set(x, y, z, log | PLACED);
        }
        for y in h - 2..=h + 2 {
            for c in -3..=3_i32 {
                for a in -3..=3_i32 {
                    if ((a * a + c * c) as f64 + ((y - h) * (y - h)) as f64 * 1.8).sqrt() < 2.9 + 0.5 * self.g.w.n.n3((x + a) as f64 * 0.5, y as f64 * 0.5, (z + c) as f64 * 0.5) && self.b.get(x + a, y, z + c) == 0 {
                        self.b.set(x + a, y, z + c, leaf);
                    }
                }
            }
        }
    }
    /// A round tower: a foot that runs out, a crown on corbels, and a pointed roof or battlements.
    pub fn round(&mut self, cx: i32, cz: i32, q: f64, y0: i32, h: i32, pointed: bool, step: i32) {
        let n = (q + 2.).ceil() as i32;
        for z in -n..=n {
            for x in -n..=n {
                let d = hypot(x as f64, z as f64);
                let xx = cx + x;
                let zz = cz + z;
                if d < q + 0.35 {
                    let inside = d < q - 0.8;
                    for y in y0 - 1..=h {
                        let v1 = if y == y0 - 1 { if inside { if self.beam == LOG_OAK { P_OAK } else { COBBLE } } else { self.base } } else if inside { if step > 0 && y > y0 && (y - y0) % step == 0 && y < h { P_OAK } else { AIR } } else if y == h { self.trim } else { self.wall(xx, y, zz) };
                        self.b.set(xx, y, zz, v1);
                    }
                } else if y0 == 0 && d < q + 1.15 {
                    self.b.set(xx, -1, zz, self.base);
                    let s = if x.abs() > z.abs() { if x > 0 { 1 } else { 0 } } else if z > 0 { 3 } else { 2 };
                    if self.b.get(xx, 0, zz) == 0 || self.b.get(xx, 0, zz) == AIR {
                        self.b.set(xx, 0, zz, sh(self.base, S_SLOPE + s));
                    }
                }
                if d < q + 1.3 {
                    let edge = d >= q + 0.3;
                    if edge {
                        self.b.set(xx, h, zz, sh(self.trim, S_SLAB_TOP));
                        self.b.set(xx, h + 1, zz, self.stone);
                        if !pointed {
                            self.b.set(xx, h + 2, zz, if round(atan2(z as f64, x as f64) * (q + 1.) / 1.7).rem_euclid(2) == 0 { self.stone } else { sh(self.trim, S_SLAB) });
                        }
                    } else if h > 0 {
                        self.b.set(xx, h, zz, if d < q - 0.8 { P_OAK } else { self.trim });
                        for y in 1..=2 {
                            self.b.set(xx, h + y, zz, AIR);
                        }
                    }
                }
            }
        }
        if pointed {
            for z in -n..=n {
                for x in -n..=n {
                    let d = hypot(x as f64, z as f64);
                    if d < q + 1.3 && d >= q + 0.3 {
                        for y in 2..=3 {
                            self.b.set(cx + x, h + y, cz + z, if y == 2 && (x == 0 || z == 0) { sh(GLASS, if x == 0 { S_PANEL_X } else { S_PANEL_Z }) } else { self.stone });
                        }
                    } else if d < q + 0.3 {
                        self.b.set(cx + x, h + 3, cz + z, AIR);
                    }
                }
            }
            houses::cone(self.f, &mut self.b, cx, cz, q + 1., h + 4, if q > 3. { 0.8 } else { 0.72 }, self.roof, at(prop::PENNANT, 3, self.dye_a));
        }
        for y in (y0 + 2..h - 1).step_by(4) {
            for s in 0..4 {
                let d = round(q - 0.1);
                let x = if s == 0 { -d } else if s == 1 { d } else { 0 };
                let z = if s == 2 { -d } else if s == 3 { d } else { 0 };
                if q > 3. {
                    self.b.set(cx + x, y, cz + z, sh(GLASS, if s < 2 { S_PANEL_Z } else { S_PANEL_X }));
                }
            }
        }
    }
    pub fn ladder(&mut self, x: i32, z: i32, y0: i32, y1: i32, side: i32) {
        for y in y0..=y1 {
            self.b.set(x, y, z, LADDER | side << 8);
        }
    }
    pub fn castle(&mut self) {
        let fallen = self.site.kind == Type::Fallen;
        let yard = if self.site.bio == 4 || self.site.bio == BADLANDS { SAND | PLACED } else if self.site.bio == 7 { SNOW | PLACED } else { GRASS | PLACED };
        for z in -A..=A {
            for x in -A..=A {
                let _way = ((x.abs() - 2) as f64).min(6. - hypot(x as f64, (z - 3) as f64));
                let q = self.g.w.n.n2((self.site.x + x) as f64 * 0.2, (self.site.z + z) as f64 * 0.2);
                self.b.set(x, -1, z, if z > -4 && (x.abs() as f64) < 2.6 + q || hypot(x as f64, (z - 3) as f64) < 6. + q || z < 1 && z > -5 && x.abs() < 11 { if q > 0.1 { COBBLE } else if self.base == BR_CLAY { BR_CLAY } else { BR_STONE } } else { yard });
            }
        }
        // curtain wall: a sloping foot, a walk along the top, battlements that lean out on corbels
        for s in 0..4 {
            for k in -A - 1..=A + 1 {
                for w in -1..=3_i32 {
                    let d = A - 1 + w;
                    let x = if s == 0 { -d } else if s == 1 { d } else { k };
                    let z = if s == 2 { -d } else if s == 3 { d } else { k };
                    let inside = s ^ 1;
                    if w == 3 {
                        self.b.set(x, -1, z, self.base);
                        self.b.set(x, 0, z, sh(self.base, S_SLOPE + inside));
                        if k.rem_euclid(2) == 0 {
                            self.prop(x, 6, z, prop::CORBEL, s);
                        }
                        self.b.set(x, 7, z, self.stone);
                        if k.rem_euclid(3) != 0 {
                            self.b.set(x, 8, z, self.stone);
                        } else {
                            self.b.set(x, 8, z, sh(self.trim, S_SLAB));
                        }
                        continue;
                    }
                    for y in -1..=6_i32 {
                        let v1 = if y < 1 { self.base } else if y == 6 { self.trim } else { self.wall(x, y, z) };
                        self.b.set(x, y, z, v1);
                    }
                    self.b.set(x, 7, z, AIR);
                    self.b.set(x, 8, z, AIR);
                    if w == -1 && k.rem_euclid(2) == 0 && k.abs() < A - 5 {
                        self.b.set(x, 7, z, sh(self.beam, S_FENCE));
                    }
                    if w == 2 && k.rem_euclid(6) == 0 && k.abs() > 7 {
                        for y in 0..6 {
                            self.b.set(if s == 0 { x - 1 } else if s == 1 { x + 1 } else { x }, y, if s == 2 { z - 1 } else if s == 3 { z + 1 } else { z }, if y == 5 { sh(self.stone, S_SLOPE + inside) } else { self.stone });
                        }
                    }
                }
            }
        }
        for i in 0..4 {
            let x = if i % 2 == 0 { -A } else { A };
            let z = if i < 2 { -A } else { A };
            self.round(x, z, 4.2, 0, 11 + (if i == self.site.seed % 3 { 3 } else { 0 }), i + self.site.seed & 1 == 0 || i < 2, 7);
            let ix = if x > 0 { -1 } else { 1 };
            let iz = if z > 0 { -1 } else { 1 };
            self.b.set(x + ix * 4, 0, z, AIR);
            self.b.set(x + ix * 4, 1, z, AIR);
            for y in 7..=8 {
                self.b.set(x + ix * 4, y, z, AIR);
                self.b.set(x, y, z + iz * 4, AIR);
                self.b.set(x + ix * 4, y, z + iz, AIR);
                self.b.set(x + ix, y, z + iz * 4, AIR);
            }
            self.ladder(x, z - 3, 0, 10, 2);
            self.b.set(x + 2, 0, z + 1, BED);
            self.b.set(x - 2, 0, z + 1, BED);
            self.b.set(x + 1, 0, z + 2, at(prop::RACK, 2, 0));
            self.b.set(x - 1, 0, z + 2, at(prop::BARREL, 2, 0));
            self.b.set(x + 2, 2, z - 1, at(prop::WALL_LAMP, 0, 0));
            if !fallen {
                self.lives(Job::Guard, x + 1, 0, z + 1, if i < 2 { if i == 0 { -3 } else { 3 } } else if i == 2 { -4 } else { 4 }, 0, if i < 2 { -2 } else { A + 4 }, 3);
                self.lives(Job::Guard, x - 1, 0, z + 1, if i % 2 == 0 { -A + 1 } else { A - 1 }, 7, if i < 2 { -7 } else { 7 }, i % 2);
            }
        }
        self.gatehouse(fallen);
        self.keep(fallen);
        // the yard: smithy, stable, exercise ground, a well and a few trees
        for z in 1..=8 {
            for x in 12..=16 {
                self.b.set(x, -1, z, COBBLE);
                self.b.set(x, 3 + (if x > 13 { 1 } else { 0 }), z, sh(self.roof, if x == 13 || x == 15 { S_SLAB_TOP } else if x == 12 || x == 14 { S_SLAB } else { S_SLAB_TOP }));
            }
        }
        for z in (1..=8).step_by(7) {
            for y in 0..3 {
                self.b.set(12, y, z, sh(self.beam, S_PILLAR));
            }
        }
        self.b.set(15, 0, 3, FURNACE);
        self.b.set(16, 0, 3, BR_STONE);
        self.b.set(16, 1, 3, BR_STONE);
        self.prop(14, 0, 5, prop::ANVIL, 0);
        self.prop(16, 0, 6, prop::RACK, 0);
        self.prop(16, 0, 7, prop::RACK, 0);
        self.prop(13, 0, 2, prop::TROUGH, 0);
        self.prop(15, 0, 8, prop::GRINDSTONE, 2);
        self.b.set(16, 0, 1, BED);
        self.prop(16, 2, 5, prop::WALL_LAMP, 0);
        if !fallen {
            self.lives(Job::Smith, 15, 0, 1, 15, 0, 5, 0);
        }
        for z in 1..=9 {
            for x in -16..=-12_i32 {
                self.b.set(x, 3 + (if x < -13 { 1 } else { 0 }), z, sh(self.roof, if x == -13 || x == -15 { S_SLAB_TOP } else if x == -12 || x == -14 { S_SLAB } else { S_SLAB_TOP }));
            }
        }
        for z in (1..=9).step_by(4) {
            for y in 0..3 {
                self.b.set(-12, y, z, sh(self.beam, S_PILLAR));
            }
        }
        for z in (1..=9).step_by(4) {
            for x in -16..-12_i32 {
                self.b.set(x, 0, z, sh(self.beam, S_FENCE));
            }
        }
        self.prop(-16, 0, 3, prop::HAY, 1);
        self.prop(-16, 0, 7, prop::HAY, 1);
        self.prop(-15, 0, 3, prop::TROUGH, 1);
        self.prop(-15, 0, 7, prop::TROUGH, 1);
        self.prop(-13, 0, 10, prop::HAY, 1);
        self.prop(-14, 0, 10, prop::SACKS, 1);
        self.prop(9, 0, 12, prop::DUMMY, 0);
        self.prop(9, 0, 14, prop::DUMMY, 0);
        self.prop(12, 0, 13, prop::RACK, 0);
        self.prop(-9, 0, 13, prop::LOGPILE, 1);
        self.prop(-10, 0, 14, prop::CRATE, 1);
        self.prop(-9, 0, 14, prop::CRATE, 1);
        self.prop(-9, 1, 14, prop::CRATE, 2);
        self.put(&Blueprint::well(self.f), -6, 0, 9, 0);
        for i in 0..4 {
            let x = if i % 2 == 0 { -5 } else { 5 };
            let z = if i < 2 { 0 } else { 7 };
            if i == 2 {
                continue;
            }
            self.prop(x, 0, z, prop::LAMPPOST, 3);
        }
        if yard != SAND | PLACED {
            self.tree(-10, -6, if self.site.bio == 3 { LOG_CHERRY } else { LOG_OAK }, if self.site.bio == 3 { L_CHERRY } else if self.site.bio == 2 { L_AUTUMN } else { L_OAK }, 5);
            self.tree(12, -8, LOG_OAK, if self.site.bio == 3 { L_CHERRY } else if self.site.bio == 2 { L_AUTUMN } else { L_OAK }, 6);
            for _i in 0..120 {
                let x = self.r.n(33) - 16;
                let z = self.r.n(33) - 16;
                if self.b.get(x, -1, z) == yard && self.b.get(x, 0, z) == 0 {
                    self.b.set(x, 0, z, if self.r.next() < 0.3 { FL_WHITE } else if self.r.next() < 0.4 { FL_RED } else { TALLGRASS });
                }
            }
        }
        if fallen {
            for q in [[-3., 0., 10., 0.], [4., 0., 9., 0.], [-8., 0., 3., 1.], [9., 0., 2., -1.], [0., 0., 0., 0.], [-3., 0., -8., 0.], [3., 0., -9., 0.], [0., 7., -10., 0.]] {
                self.foe(q[0], q[1], q[2], q[3]);
            }
            self.foe(0., 0., -12., 0.);
        }
        let who = self.r.n(NAMES);
        let other = self.r.n(NAMES);
        let years = 40 + self.r.n(200);
        self.page = vec![who, other, years];
        if fallen {
            let winters = 3 + self.r.n(6);
            self.page.push(winters);
        }
    }
    pub fn gatehouse(&mut self, _fallen: bool) {
        for s in (-1..=1).step_by(2) {
            for x in 2..=6 {
                for z in A - 3..=A + 3 {
                    let edge = x == 2 || x == 6 || z == A - 3 || z == A + 3;
                    for y in -1..=11_i32 {
                        let v1 = if y < 1 { self.base } else if y == 11 { self.trim } else if edge { self.wall(s * x, y, z) } else if y == 6 { P_OAK } else { AIR };
                        self.b.set(s * x, y, z, v1);
                    }
                    let out = x == 6 || z == A - 3 || z == A + 3 || x == 2;
                    self.b.set(s * x, 12, z, if out { if x + z & 1 == 0 { self.stone } else { sh(self.trim, S_SLAB) } } else { AIR });
                }
            }
        }
        for x in -7..=7_i32 {
            for z in [A - 4, A + 4] {
                if x.abs() > 1 {
                    self.b.set(x, 11, z, sh(self.trim, S_SLAB_TOP));
                    self.b.set(x, 12, z, if x & 1 == 0 { self.stone } else { sh(self.trim, S_SLAB) });
                    if x & 1 == 0 {
                        self.prop(x, 10, z, prop::CORBEL, if z > A { 3 } else { 2 });
                    }
                    if z > A {
                        self.b.set(x, -1, z, self.base);
                        self.b.set(x, 0, z, sh(self.base, S_SLOPE + 3 - 1));
                    }
                }
            }
        }
        // the way through: an arch, a raised gate, a room above
        for z in A - 3..=A + 3 {
            for x in -1..=1_i32 {
                self.b.set(x, -1, z, COBBLE);
                for y in 0..=11 {
                    let v2 = if y < 4 { AIR } else if y == 4 { if x == 0 { AIR } else { sh(self.stone, S_STAIR_TOP + (if x < 0 { 1 } else { 0 })) } } else if y == 5 { self.trim } else if y < 10 { if (z - A).abs() == 3 { if y == 7 && x == 0 { sh(GLASS, S_PANEL_X) } else { self.wall(x, y, z) } } else { AIR } } else if y == 10 { self.trim } else { AIR };
                    self.b.set(x, y, z, v2);
                }
                if (z - A).abs() == 3 {
                    self.b.set(x, 11, z, if x == 0 { self.stone } else { sh(self.trim, S_SLAB) });
                }
            }
        }
        for x in -1..=1_i32 {
            self.prop(x, 4, A + 1, prop::BARS, 3);
        }
        for s in (-1..=1).step_by(2) {
            self.dyed(s * 4, 4, A + 4, prop::BANNER, 3, if s < 0 { self.dye_a } else { self.dye_b });
            self.prop(s * 2, 2, A + 4, prop::WALL_LAMP, 3);
            self.dyed(s * 4, 13, A, prop::PENNANT, 3, self.dye_a);
            self.b.set(s * 4, 12, A, self.trim);
            self.prop(s * 3, 0, A + 6, prop::BRAZIER, 3);
            self.b.set(s * 4, 8, A + 3, sh(GLASS, S_PANEL_X));
            for y in 7..=8 {
                for z in A - 1..=A + 1 {
                    self.b.set(s * 6, y, z, AIR);
                }
            }
            for y in 0..2 {
                self.b.set(s * 4, y, A - 3, AIR);
            }
            self.ladder(s * 5, A - 2, 0, 11, 2);
        }
        // the road to the gate: wide at the bridge, then it winds away and thins out into the land
        for z in A + 5..=A + 13 {
            for x in -5..=5_i32 {
                let k = (z - A - 5) as f64 / 8.0;
                let mid = sin(k * 2.6 + (self.site.seed % 7) as f64) * 2.2 * k;
                let wide = 2.9 - 1.3 * k;
                let edge = wide - (x as f64 - mid).abs();
                if edge > 0.8 || edge > 0. && self.g.w.n.hash(x + self.site.x, z + self.site.z, 773) < 0.75 - 0.35 * k {
                    let v3 = self.spin(x, 0, z, 0)[0];
                    let v4 = self.floor(x, z);
                    let v5 = self.spin(x, 0, z, 0)[2];
                    self.p.paint(v3, v4, v5, PATH, 0, 0);
                }
            }
        }
    }
    pub fn floor(&mut self, x: i32, z: i32) -> i32 {
        let q = self.spin(x, 0, z, 0);
        self.g.ground_y(q[0] as f64 + 0.5, q[2] as f64 + 0.5)
    }
    pub fn keep(&mut self, fallen: bool) {
        let x0: i32 = -9;
        let x1: i32 = 9;
        let z0: i32 = -15;
        let z1: i32 = -4;
        for y in -1..=11_i32 {
            for z in z0..=z1 {
                for x in x0..=x1 {
                    let ex = x == x0 || x == x1;
                    let ez = z == z0 || z == z1;
                    let e = ex || ez;
                    let v = if y == -1 { if e { self.base } else if x + z & 1 == 0 && x.abs() < 4 { MARBLE } else { P_OAK } } else if y == 6 { if e { self.trim } else { P_OAK } } else if y == 11 { if e { self.trim } else { COBBLE } } else if e { self.wall(x, y, z) } else { AIR };
                    self.b.set(x, y, z, v);
                }
            }
        }
        // pillars that stand out from the wall, tall windows between them
        for s in 0..4 {
            let n = if s < 2 { z1 - z0 } else { x1 - x0 };
            for k in 0..=n {
                let x = if s == 0 { x0 } else if s == 1 { x1 } else { x0 + k };
                let z = if s == 2 { z0 } else if s == 3 { z1 } else { z0 + k };
                let ox = x + (if s == 0 { -1 } else if s == 1 { 1 } else { 0 });
                let oz = z + (if s == 2 { -1 } else if s == 3 { 1 } else { 0 });
                let u = (k - n / 2).rem_euclid(4);
                let door = s == 3 && x.abs() < 3;
                if u == 2 && !door {
                    for y in -1..=9_i32 {
                        self.b.set(ox, y, oz, if y < 1 { self.base } else if y == 9 { sh(self.trim, S_SLOPE + (s ^ 1)) } else { self.stone });
                    }
                } else {
                    self.b.set(ox, -1, oz, self.base);
                    if !door {
                        self.b.set(ox, 0, oz, sh(self.base, S_SLOPE + (s ^ 1)));
                    }
                    if u == 0 && k > 1 && k < n - 1 && !door {
                        for y in 2..=4 {
                            self.b.set(x, y, z, sh(GLASS, if s < 2 { S_PANEL_Z } else { S_PANEL_X }));
                        }
                        for y in 8..=9 {
                            self.b.set(x, y, z, sh(GLASS, if s < 2 { S_PANEL_Z } else { S_PANEL_X }));
                        }
                        self.b.set(ox, 1, oz, sh(self.trim, S_SLAB_TOP));
                        self.b.set(ox, 5, oz, sh(self.trim, S_SLAB));
                    }
                }
                self.b.set(ox, 11, oz, self.stone);
                self.b.set(ox, 12, oz, if k & 1 == 0 { self.stone } else { sh(self.trim, S_SLAB) });
                if u % 2 == 0 {
                    self.prop(ox, 10, oz, prop::CORBEL, s);
                }
            }
        }
        for s in (-1..=1).step_by(2) {
            self.round(s * 9, z1, 2.1, 7, 15, true, 0);
            self.round(s * 9, z0, 2.1, 7, 15, true, 0);
        }
        // the great tower rises out of the middle
        for y in 11..=23 {
            for z in -14..=-8_i32 {
                for x in -3..=3_i32 {
                    let e = x.abs() == 3 || z == -14 || z == -8;
                    let cor = x.abs() == 3 && (z == -14 || z == -8);
                    let v1 = if y == 11 || y == 17 { if e { self.trim } else { P_OAK } } else if e { if cor { self.trim } else { self.wall(x, y, z) } } else { AIR };
                    self.b.set(x, y, z, v1);
                }
            }
        }
        for y in [14, 15, 20, 21] {
            for s in (-1..=1).step_by(2) {
                self.b.set(s * 3, y, -11, sh(GLASS, S_PANEL_Z));
                self.b.set(0, y, if s < 0 { -14 } else { -8 }, sh(GLASS, S_PANEL_X));
            }
        }
        for z in -15..=-7_i32 {
            for x in -4..=4_i32 {
                if x.abs() == 4 || z == -15 || z == -7 {
                    self.b.set(x, 24, z, self.stone);
                    if x + z & 1 == 0 {
                        self.prop(x, 23, z, prop::CORBEL, if x.abs() == 4 { if x > 0 { 1 } else { 0 } } else if z == -7 { 3 } else { 2 });
                    }
                } else {
                    self.b.set(x, 24, z, P_OAK);
                }
            }
        }
        houses::cover(self.f, &mut self.b, Roof::Hip, [-4, 4, -15, -7], 25, self.roof, self.trim, self.stone);
        self.dyed(0, 30, -11, prop::PENNANT, 3, self.dye_a);
        self.b.set(0, 12, -8, AIR);
        self.b.set(0, 13, -8, AIR);
        // the door, with banners and steps
        for x in -1..=1_i32 {
            for y in 0..4 {
                self.b.set(x, y, z1, if y == 3 && x != 0 { sh(self.stone, S_STAIR_TOP + (if x < 0 { 1 } else { 0 })) } else { AIR });
            }
        }
        for s in (-1..=1).step_by(2) {
            for y in -1..=4_i32 {
                self.b.set(s * 2, y, z1 + 1, if y < 0 { self.base } else if y == 4 { sh(self.trim, S_SLAB) } else { sh(self.trim, S_PILLAR) });
            }
            self.dyed(s * 4, 3, z1 + 1, prop::BANNER, 3, if s < 0 { self.dye_a } else { self.dye_b });
            self.prop(s * 3, 0, z1 + 2, prop::BRAZIER, 3);
        }
        self.b.fill([-1, 4, z1 + 1], [1, 4, z1 + 1], sh(self.trim, S_SLAB));
        // the great hall
        for s in (-1..=1).step_by(2) {
            for z in (-13..=-6).step_by(7) {
                for y in 0..=5 {
                    self.b.set(s * 4, y, z, if y == 0 || y == 5 { self.trim } else { sh(self.stone, S_PILLAR) });
                }
            }
            for z in -11..=-8_i32 {
                self.prop(s * 5, 0, z, prop::TABLE, if s > 0 { 0 } else { 1 });
            }
            self.prop(s * 5, 1, -10, prop::CANDLES, 3);
            self.dyed(s * 5, 1, -8, prop::VASES, 3, self.dye_b);
            for z in -11..=-8_i32 {
                self.dyed(s * 6, 0, z, prop::CHAIR, if s > 0 { 0 } else { 1 }, self.dye_a);
            }
            self.dyed(s * 8, 3, -9, prop::BANNER, if s > 0 { 0 } else { 1 }, self.dye_a);
            self.prop(s * 8, 0, -14, prop::BRAZIER, 3);
            self.prop(s * 2, 0, -14, prop::STATUE, 3);
            self.dyed(s * 3, 3, -14, prop::BANNER, 3, self.dye_b);
            self.prop(s * 8, 3, -6, prop::WALL_LAMP, if s > 0 { 0 } else { 1 });
        }
        for z in -13..=-6_i32 {
            self.dyed(0, 0, z, prop::RUG, 3, self.dye_a);
        }
        self.b.set(0, 0, -14, self.trim);
        self.dyed(0, 1, -14, prop::THRONE, 3, self.dye_a);
        for x in -1..=1_i32 {
            self.b.set(x, 0, -13, sh(MARBLE, S_SLAB));
        }
        self.seat0 = Some([0., 1., -13., 0.]);
        self.b.set(3, 5, -10, sh(self.beam, S_FENCE));
        self.b.set(3, 4, -10, LANTERN);
        self.b.set(-3, 5, -10, sh(self.beam, S_FENCE));
        self.b.set(-3, 4, -10, LANTERN);
        self.ladder(8, -11, 0, 5, 1);
        self.b.set(8, 6, -11, LADDER | 1 << 8);
        self.b.set(8, 5, -11, LADDER | 1 << 8);
        // above: books, beds and what the castle keeps under lock
        for z in -14..=-11_i32 {
            self.b.set(-8, 7, z, SHELF);
            self.b.set(-8, 8, z, if z == -12 { LANTERN } else { SHELF });
        }
        self.dyed(-6, 7, -12, prop::LECTERN, 1, self.dye_a);
        self.book0 = Some([-6, 7, -12]);
        self.prop(-4, 7, -14, prop::MAPTABLE, 3);
        self.prop(-8, 7, -7, prop::HARP, 1);
        self.prop(-7, 7, -5, prop::SHRUB, 2);
        self.b.set(0, 7, -14, CHEST);
        self.chest0 = Some([0, 7, -14]);
        self.b.set(1, 7, -14, CHEST);
        self.dyed(-1, 7, -14, prop::GOODS, 3, self.dye_b);
        self.dyed(2, 7, -14, prop::VASES, 3, self.dye_a);
        self.dyed(0, 7, -10, prop::RUG, 3, self.dye_b);
        self.b.set(5, 7, -14, BED);
        self.b.set(6, 7, -14, at(prop::CANDLES, 3, 0));
        self.b.set(4, 7, -14, SHELF);
        self.b.set(7, 7, -5, BED);
        self.b.set(5, 7, -5, BED);
        self.b.set(6, 7, -5, at(prop::CRATE, 2, 0));
        self.ladder(-8, -9, 7, 11, 1);
        self.ladder(2, -13, 12, 22, 2);
        if !fallen {
            self.lives(Job::Elder, 5, 7, -13, 0, 1, -13, 3);
            self.lives(Job::Scribe, 7, 7, -6, -5, 7, -12, 0);
            self.lives(Job::Innkeeper, 5, 7, -6, 6, 0, -6, 3);
        }
    }
    /// Time: what stands high comes down, walls get gaps, green things move in.
    pub fn fall(&mut self) {
        let nn = self.g.w.n.clone();
        let mut cut: HashMap<Spot, i32> = HashMap::new();
        for i in 0..self.b.cells.len() {
            let c = self.b.cells[i];
            let x = c[0];
            let y = c[1];
            let z = c[2];
            let v = c[3];
            let id = v & 255;
            if y < 0 {
                if id != COBBLE && nn.n2(x as f64 * 0.16 + 5., z as f64 * 0.16) > 0.2 && id == P_OAK {
                    self.b.cells[i][3] = GRASS | PLACED;
                }
                continue;
            }
            let site = &self.site;
            let t = *cut.entry((x, z)).or_insert_with(|| {
                    let n = nn.n2((site.x + x) as f64 * 0.075, (site.z + z) as f64 * 0.075);
                    let m = nn.n2(x as f64 * 0.4, z as f64 * 0.4);
                    (7.5 + n * 17. + m * 2.4 + (if x.abs() < 5 && z < -6 { 7. } else { 0. })) as i32
            });
            if id == AIR {
                continue;
            }
            if y > t || y > 0 && nn.hash(x + y * 57, z + y * 91, 774) < 0.05 {
                self.b.cells[i][3] = AIR;
                continue;
            }
            if y == t && self.f.k(id) == K_CUBE {
                self.b.cells[i][3] = if nn.hash(x, z, 775) < 0.5 { sh(id, S_SLAB) } else { v };
            } else if id == self.stone && nn.hash(x + y * 13, z + y * 7, 776) < 0.4 {
                self.b.cells[i][3] = v & !255 | (if self.stone == BR_SAND { BR_CLAY } else { BR_MOSSY });
            }
            if id == GLASS && nn.hash(x, z + y, 777) < 0.7 {
                self.b.cells[i][3] = AIR;
            }
            if id == prop::WALL_LAMP || id == LANTERN || id == prop::LAMPPOST || id == prop::CANDLES {
                if nn.hash(x, z, 778) < 0.6 {
                    self.b.cells[i][3] = AIR;
                }
            }
            if id == BED || id == prop::DUMMY || id == prop::SHRUB || id == prop::VASES {
                self.b.cells[i][3] = if id == BED { at(prop::WEB, 1, 0) } else { AIR };
            }
            if y == 0 && id == TALLGRASS {
                self.b.cells[i][3] = FERN;
            }
        }
        for _i in 0..40 {
            let x = self.r.n(35) - 17;
            let z = self.r.n(35) - 17;
            if self.b.get(x, 0, z) == 0 || self.b.get(x, 0, z) == AIR {
                self.b.set(x, 0, z, if self.r.next() < 0.3 { at(prop::BONEPILE, self.r.n(4), 0) } else if self.r.next() < 0.4 { sh(self.stone, S_SLAB) } else if self.site.bio == 4 { DEADBUSH } else { FERN });
            }
        }
        for s in 0..4 {
            for k in -A + 5..A - 4 {
                let q = nn.n2(k as f64 * 0.21 + (s * 40) as f64, (self.site.seed % 100) as f64);
                if q < 0. || self.site.bio == 4 || self.site.bio == BADLANDS {
                    continue;
                }
                let d = A - 3;
                let x = if s == 0 { -d } else if s == 1 { d } else { k };
                let z = if s == 2 { -d } else if s == 3 { d } else { k };
                {
                    let mut y: i32 = 0;
                    while (y as f64) < 1. + q * 9. {
                        if self.b.get(x, y, z) == 0 && self.b.get(if s == 0 { x - 1 } else if s == 1 { x + 1 } else { x }, y, if s == 2 { z - 1 } else if s == 3 { z + 1 } else { z }) > 79 {
                            self.prop(x, y, z, prop::IVY, s ^ 1);
                        }
                        y += 1;
                    }
                }
            }
        }
    }
    pub fn watch(&mut self) {
        let h1 = 11 + self.r.n(4);
        let taken = self.r.next() < 0.42;
        for y in -1..=h1 {
            for z in -3..=3_i32 {
                for x in -3..=3_i32 {
                    let e = x.abs() == 3 || z.abs() == 3;
                    let cor = x.abs() == 3 && z.abs() == 3;
                    let v1 = if y == -1 { self.base } else if y == 5 { if e { self.trim } else { P_OAK } } else if cor { self.trim } else if e { if y < 1 { self.base } else { self.wall(x, y, z) } } else { AIR };
                    self.b.set(x, y, z, v1);
                }
            }
        }
        for s in 0..4 {
            for k in -4..=4_i32 {
                let x = if s == 0 { -4 } else if s == 1 { 4 } else { k };
                let z = if s == 2 { -4 } else if s == 3 { 4 } else { k };
                self.b.set(x, -1, z, self.base);
                if k.abs() == 4 {
                    self.b.set(x, 0, z, sh(self.base, S_SLAB));
                    continue;
                }
                self.b.set(x, 0, z, sh(self.base, S_SLOPE + (s ^ 1)));
                if k.abs() == 3 {
                    for y in 1..5 {
                        self.b.set(x, y, z, if y == 4 { sh(self.trim, S_SLOPE + (s ^ 1)) } else { 0 });
                    }
                }
            }
        }
        self.b.fill([-1, 0, 4], [1, 0, 4], AIR);
        self.b.door(0, 0, 3, 3);
        self.b.set(0, -1, 5, COBBLE);
        for y in (3..h1 - 2).step_by(4) {
            for s in (-1..=1).step_by(2) {
                self.b.set(s * 3, y, 0, sh(GLASS, S_PANEL_Z));
                self.b.set(0, y, -3, sh(GLASS, S_PANEL_X));
                if y > 3 {
                    self.b.set(0, y, 3, sh(GLASS, S_PANEL_X));
                }
            }
        }
        // a wooden room that is wider than the tower, on braces
        let y0 = h1 + 1;
        for z in -5..=5_i32 {
            for x in -5..=5_i32 {
                let e = x.abs() == 5 || z.abs() == 5;
                let cor = x.abs() == 5 && z.abs() == 5;
                self.b.set(x, y0 - 1, z, if e { self.beam } else { P_OAK });
                for y in y0..y0 + 3 {
                    self.b.set(x, y, z, if cor { self.beam } else if e { if y == y0 { P_OAK } else if y == y0 + 1 && (x + z).rem_euclid(2) == 1 { sh(GLASS, if x.abs() == 5 { S_PANEL_Z } else { S_PANEL_X }) } else if y == y0 + 2 { P_OAK } else { TIMBER } } else { AIR });
                }
            }
        }
        for s in 0..4 {
            for k in (-3..=3).step_by(3) {
                self.prop(if s == 0 { -4 } else if s == 1 { 4 } else { k }, y0 - 2, if s == 2 { -4 } else if s == 3 { 4 } else { k }, prop::CORBEL, s);
            }
        }
        houses::cover(self.f, &mut self.b, Roof::Hip, [-5, 5, -5, 5], y0 + 3, if self.roof == ROOF_TEAL { THATCH } else { self.roof }, self.beam, TIMBER);
        self.dyed(0, y0 + 9, 0, prop::PENNANT, 3, self.dye_a);
        self.ladder(0, -2, 0, y0 - 1, 2);
        self.prop(0, y0, 3, prop::TELESCOPE, 3);
        self.scope0 = Some([0, y0, 3]);
        for x in -1..=1_i32 {
            self.b.set(x, y0 + 1, 5, AIR);
        }
        self.prop(3, y0, -3, prop::MAPTABLE, 3);
        self.b.set(-4, y0, -4, CHEST);
        self.chest0 = Some([-4, y0, -4]);
        self.prop(-4, y0, 0, prop::TABLE, 1);
        self.b.set(-4, y0 + 1, 0, LANTERN);
        self.dyed(4, y0, 2, prop::CHAIR, 0, self.dye_a);
        self.dyed(0, y0, 0, prop::RUG, 3, self.dye_b);
        self.b.set(-2, 0, -2, BED);
        self.prop(2, 0, -2, prop::RACK, 3);
        self.prop(2, 0, 0, prop::BARREL, 0);
        self.prop(-2, 0, 1, prop::CRATE, 1);
        self.prop(-2, 1, 1, prop::CANDLES, 1);
        self.prop(4, 0, 6, prop::CAULDRON, 3);
        self.prop(6, 0, 5, prop::LOGPILE, 2);
        self.prop(-4, 0, 6, prop::HAY, 2);
        self.dyed(-2, 3, 4, prop::BANNER, 3, self.dye_a);
        self.prop(2, 2, 4, prop::WALL_LAMP, 3);
        if taken {
            self.foe(3., 0., 8., 0.);
            self.foe(-3., 0., 8., 0.);
            self.foe(6., 0., 7., -1.);
            self.foe(0., y0 as f64, 0., 0.);
        } else {
            self.lives(Job::Guard, -1, 0, -2, 2, y0, 3, 3);
            self.lives(Job::Hunter, -1, 0, -1, 3, 0, 5, 3);
        }
    }
    pub fn light(&mut self) {
        let h: i32 = 21;
        for y in -1..h {
            let q = girth(y);
            for z in -5..=5_i32 {
                for x in -5..=5_i32 {
                    let d = hypot(x as f64, z as f64);
                    if d > q + 0.3 {
                        if y < 1 && d < q + 1.2 {
                            self.b.set(x, y, z, if y < 0 { self.base } else { sh(self.base, S_SLAB) });
                        }
                        continue;
                    }
                    let inside = d < q - 0.75;
                    self.b.set(x, y, z, if y == -1 { self.base } else if inside { if y % 7 == 6 { P_OAK } else { AIR } } else if y < 1 { self.base } else if y > 7 && y % 8 == 0 { self.trim } else if y / 4 % 2 == 0 { PLASTER } else if self.site.seed % 2 == 0 { BR_CLAY } else { BR_SLATE });
                }
            }
        }
        for z in -5..=5_i32 {
            for x in -5..=5_i32 {
                let d = hypot(x as f64, z as f64);
                if d < 5.3 {
                    self.b.set(x, h, z, if d > 4.4 { self.trim } else { P_OAK });
                }
                if d >= 4.4 && d < 5.3 {
                    self.prop(x, h + 1, z, prop::RAILING, if x.abs() > z.abs() { if x > 0 { 1 } else { 0 } } else if z > 0 { 3 } else { 2 });
                } else if d >= 2.3 && d < 3.2 {
                    for y in 1..=4 {
                        self.b.set(x, h + y, z, if y == 4 { self.trim } else if x.abs() == z.abs() { self.trim } else { GLASS });
                    }
                } else if d < 2.3 {
                    self.b.set(x, h + 4, z, P_OAK);
                }
            }
        }
        self.b.set(0, h + 1, 0, LAMP);
        self.b.set(0, h + 2, 0, LAMP);
        self.b.set(0, h + 3, 0, LAMP);
        self.b.set(3, h + 1, 0, AIR);
        self.b.set(3, h + 2, 0, AIR);
        houses::cone(self.f, &mut self.b, 0, 0, 3., h + 5, 0.7, ROOF_RED, at(prop::VANE, 3, 0));
        self.ladder(0, -3, 0, h, 2);
        for y in 0..h {
            if self.b.get(0, y, -4) == 0 || self.b.get(0, y, -4) == AIR {
                self.b.set(0, y, -4, PLASTER);
            }
        }
        self.b.fill([0, 0, 4], [0, 1, 5], AIR);
        self.b.door(0, 0, 4, 3);
        for y in (3..h - 2).step_by(6) {
            let d = (girth(y) + 0.3) as i32;
            self.b.set(d, y, 0, sh(GLASS, S_PANEL_Z));
            self.b.set(-d, y, 0, sh(GLASS, S_PANEL_Z));
            self.b.set(0, y, d, sh(GLASS, S_PANEL_X));
        }
        self.prop(0, h + 1, 4, prop::TELESCOPE, 3);
        self.scope0 = Some([0, h + 1, 4]);
        self.b.set(-2, 0, -1, BED);
        self.b.set(2, 0, -1, CHEST);
        self.chest0 = Some([2, 0, -1]);
        self.prop(2, 0, 1, prop::TABLE, 0);
        self.b.set(2, 1, 1, LANTERN);
        self.prop(-2, 0, 1, prop::BARREL, 1);
        self.prop(5, 0, 4, prop::FISHRACK, 3);
        self.prop(-5, 0, 4, prop::CRATE, 3);
        self.prop(-4, 0, 5, prop::BARREL, 3);
        self.prop(-6, 0, 3, prop::LAMPPOST, 3);
        self.lives(Job::Fisher, -1, 0, -1, 4, 0, 5, 3);
        self.lives(Job::Stargazer, -1, 0, 0, 0, h + 1, 3, 3);
    }
    pub fn field(&mut self, x0: i32, z0: i32, x1: i32, z1: i32, crop: i32) {
        for z in z0..=z1 {
            for x in x0..=x1 {
                let e = x == x0 || x == x1 || z == z0 || z == z1;
                let q = self.spin(x, 0, z, 0);
                let y = self.g.ground_y(q[0] as f64 + 0.5, q[2] as f64 + 0.5);
                if e {
                    if !(z == z1 && x == (x0 + x1) / 2) {
                        self.p.paint(q[0], y, q[2], 0, sh(self.beam, S_FENCE), 0);
                    }
                    continue;
                }
                let furrow = (z - z0) % 3 == 0;
                self.p.paint(q[0], y, q[2], TILTH, if furrow { 0 } else if x == (x0 + x1) / 2 && z == (z0 + z1) / 2 + ((z0 + z1) / 2 - z0) % 3 % 2 { at(prop::SCARECROW, 3, self.dye_a) } else { crop }, 0);
            }
        }
    }
    pub fn road(&mut self, x0: i32, z0: i32, x1: i32, z1: i32) {
        let n = (x1 - x0).abs().max((z1 - z0).abs());
        for i in 0..=n {
            for dz in -1..=1_i32 {
                for dx in -1..=1_i32 {
                    let x = x0 + (x1 - x0) * i / (1_i32).max(n) + dx;
                    let z = z0 + (z1 - z0) * i / (1_i32).max(n) + dz;
                    if self.g.w.n.hash(self.site.x + x, self.site.z + z, 779) < 0.8 {
                        let q = self.spin(x, 0, z, 0);
                        self.p.paint(q[0], self.g.ground_y(q[0] as f64 + 0.5, q[2] as f64 + 0.5), q[2], PATH, 0, 0);
                    }
                }
            }
        }
    }
    pub fn farm(&mut self) {
        self.house(Job::Miller, -7, 2, 0);
        self.house(Job::Farmer, 8, 3, 0);
        self.road(-7, 4, 8, 5);
        self.road(0, 5, 0, 17);
        let crop = [prop::WHEAT, prop::CABBAGE, prop::PUMPKIN, prop::CARROT];
        let a = self.r.n(4);
        self.field(-16, 7, -3, 17, crop[a as usize]);
        let v1 = crop[((a + 1 + self.r.n(3)) % 4) as usize];
        self.field(3, 7, 16, 17, v1);
        self.prop(0, 0, -8, prop::HAY, 3);
        self.prop(1, 0, -9, prop::HAY, 3);
        self.prop(-1, 0, -7, prop::HAY, 0);
        self.prop(1, 0, 4, prop::LAMPPOST, 3);
        self.prop(-2, 0, 4, prop::TROUGH, 3);
        for i in 0..3 {
            self.prop(13 + i % 2, 0, -3 - i, prop::HIVE, 3);
        }
    }
    pub fn inn(&mut self) {
        self.house(Job::Innkeeper, 0, 1, 0);
        self.road(0, 2, 0, 13);
        self.prop(-3, 0, 5, prop::LAMPPOST, 3);
        self.prop(3, 0, 9, prop::LAMPPOST, 3);
        self.prop(4, 0, 4, prop::TABLE, 3);
        self.dyed(5, 0, 4, prop::CHAIR, 0, self.dye_a);
        self.dyed(3, 0, 4, prop::CHAIR, 1, self.dye_b);
        self.prop(-5, 0, 4, prop::BARREL, 3);
        self.prop(-6, 0, 4, prop::BARREL, 3);
        self.prop(-5, 1, 4, prop::CANDLES, 3);
        self.house(Job::Merchant, -9, 8, 3);
        self.put(&Blueprint::well(self.f), 9, 0, 8, 0);
        self.prop(9, 0, 2, prop::HAY, 3);
        self.prop(10, 0, 2, prop::TROUGH, 3);
        for x in 8..=12 {
            self.b.set(x, 0, 3, sh(self.beam, S_FENCE));
        }
        self.lives(Job::Bard, 0, 4, -4, 5, 0, 6, 3);
        self.b.set(0, 4, -5, BED);
    }
    pub fn shroom(&mut self) {
        let q: f64 = 3.7;
        let h: i32 = 6;
        let _cut = [[0, 1]];
        for y in -3..=14_i32 {
            for z in -10..=10_i32 {
                for x in -10..=10_i32 {
                    let w = self.g.w.n.n3(x as f64 * 0.16 + self.site.x as f64, y as f64 * 0.16, z as f64 * 0.16) * 0.35;
                    let d = hypot(x as f64, z as f64);
                    let a = atan2(z as f64, x as f64);
                    let foot = exp(-(0_i32).max(y + 1) as f64 * 0.5) * (1.1 + 0.5 * cos(a * 5.));
                    let mut stem = if y > h + 1 { -9. } else { (q + foot + w - d).min(d - (q - 1.35)) };
                    if y < 0 {
                        stem = q + foot + w - d;
                    }
                    let cy = h as f64 + 1.2;
                    let up = (y as f64 - cy) / 6.3;
                    let rr = d / 8.6;
                    let mut cap = (1. - (rr * rr + up * up).sqrt()) * 5.6 + w;
                    if (y as f64) < cy - 0.6 {
                        cap = cap.min(y as f64 - cy + 1.6 + d * 0.05);
                    }
                    let hollow = (1. - (pow(d / 6.1, 2.) + pow((y as f64 - cy - 0.6) / 4., 2.)).sqrt()) * 4.;
                    if y as f64 > cy {
                        cap = cap.min(-hollow);
                    }
                    let v = stem.max(cap);
                    if v <= -1. {
                        continue;
                    }
                    let door = z > 1 && x.abs() <= 1 && y >= 0 && y < 3;
                    let win = y >= h + 3 && y <= h + 4 && d > 4.5 && (x.abs() < 1 || z.abs() < 1);
                    let hole = x.abs() < 1 && z == -2 && y >= 0 && (y as f64) <= cy + 1.;
                    if door || win || hole && y > h {
                        continue;
                    }
                    let id = if stem > cap { STEMFLESH } else if self.g.w.n.n2(a * 2.2 + 9., y as f64 * 0.45) > 0.28 && y as f64 > cy { STEMFLESH } else { CAPFLESH };
                    let p = self.spin(x, y, z, 0);
                    self.p.add(p[0], p[1], p[2], id, round(clamp(v, -0.99, 1.) * 127.) | 1);
                }
            }
        }
        for s in (-1..=1).step_by(2) {
            for y in 0..3 {
                self.b.set(s, y, 4, sh(self.beam, S_PILLAR));
            }
        }
        self.b.set(-1, 3, 4, self.beam);
        self.b.set(0, 3, 4, self.beam);
        self.b.set(1, 3, 4, self.beam);
        self.b.set(0, 2, 4, self.beam);
        self.b.door(0, 0, 4, 3);
        self.b.set(0, -1, 4, COBBLE);
        self.b.set(0, -1, 5, COBBLE);
        for z in -2..=2_i32 {
            for x in -2..=2_i32 {
                self.b.set(x, -1, z, P_BIRCH);
            }
        }
        for z in -5..=5_i32 {
            for x in -5..=5_i32 {
                if hypot(x as f64, z as f64) < 5.4 {
                    self.b.set(x, h + 1, z, if x == 0 && z == -2 { AIR } else { P_BIRCH });
                }
            }
        }
        self.ladder(0, -2, 0, h + 1, 2);
        self.prop(2, 0, 0, prop::CAULDRON, 0);
        self.prop(-2, 0, 0, prop::BOTTLES, 1);
        self.prop(2, 0, 1, prop::TABLE, 0);
        self.b.set(2, 1, 1, LANTERN);
        self.b.set(-2, 0, 1, SHELF);
        self.b.set(-2, 1, 1, SHELF);
        self.dyed(0, 0, 0, prop::RUG, 3, self.dye_a);
        self.b.set(-3, h + 2, 1, BED);
        self.prop(-3, h + 2, -1, prop::SHRUB, 1);
        self.b.set(3, h + 2, 1, SHELF);
        self.b.set(3, h + 3, 1, LANTERN);
        self.b.set(3, h + 2, -1, CHEST);
        self.chest0 = Some([3, h + 2, -1]);
        self.dyed(0, h + 2, 2, prop::RUG, 3, self.dye_b);
        self.dyed(2, 1, 5, prop::SIGN, 3, 6);
        self.prop(-3, 0, 6, prop::LAMPPOST, 3);
        self.lives(Job::Herbalist, -2, h + 2, 1, 1, 0, 0, 1);
        for _i in 0..26 {
            let a = self.r.next() * 6.283;
            let d = 6. + self.r.next() * 4.5;
            let x = round(cos(a) * d);
            let z = round(sin(a) * d);
            if x.abs() < 2 && z > 0 {
                continue;
            }
            let p = self.spin(x, 0, z, 0);
            self.p.paint(p[0], self.g.ground_y(p[0] as f64 + 0.5, p[2] as f64 + 0.5), p[2], 0, if self.r.next() < 0.3 { GLOWCAP } else if self.r.next() < 0.5 { MUSHROOM } else { FERN }, 0);
        }
    }
    pub fn villa(&mut self) {
        let w: i32 = 13;
        for z in -w..=w {
            for x in -w..=w {
                let e = x.abs() == w || z.abs() == w;
                let way = x.abs() <= 1 && z > -2;
                self.b.set(x, -1, z, if e { BR_STONE } else if way && z & 1 == 0 { MARBLE } else { GRASS | PLACED });
                if e && !(z == w && x.abs() <= 2) {
                    let post = (x + z) % 6 == 0;
                    self.b.set(x, 0, z, BR_STONE);
                    self.b.set(x, 1, z, if post { LOG_CHERRY } else { PLASTER });
                    self.b.set(x, 2, z, sh(ROOF_TEAL, S_SLAB));
                }
            }
        }
        // the gate: two posts and two beams
        for s in (-1..=1).step_by(2) {
            self.b.set(s * 3, 0, w, BR_SLATE);
            for y in 1..6 {
                self.b.set(s * 3, y, w, sh(LOG_CHERRY, S_PILLAR));
            }
            self.prop(s * 3, 0, w - 2, prop::LAMPPOST, 3);
        }
        for x in -4..=4_i32 {
            self.b.set(x, 6, w, sh(ROOF_RED, if x.abs() == 4 { S_SLAB_TOP } else { S_CUBE }));
            if x.abs() <= 3 {
                self.b.set(x, 4, w, LOG_CHERRY);
            }
        }
        self.b.set(-5, 7, w, sh(ROOF_RED, S_SLAB));
        self.b.set(5, 7, w, sh(ROOF_RED, S_SLAB));
        self.dyed(0, 5, w, prop::SIGN, 3, 2);
        // the house: two roofs, the lower one wide enough to sit under
        for z in -11..=-3_i32 {
            for x in -7..=7_i32 {
                self.b.set(x, -1, z, BR_STONE);
                self.b.set(x, 0, z, if x.abs() == 7 || z == -11 || z == -3 { sh(MARBLE, S_SLAB) } else { P_CHERRY });
            }
        }
        for x in -1..=1_i32 {
            self.b.set(x, 0, -2, sh(MARBLE, S_SLAB));
            self.b.set(x, -1, -2, BR_STONE);
        }
        for y in 1..=3 {
            for z in -10..=-5_i32 {
                for x in -5..=5_i32 {
                    let ex = x.abs() == 5;
                    let ez = z == -10 || z == -5;
                    if !ex && !ez {
                        self.b.set(x, y, z, AIR);
                        continue;
                    }
                    let post = ex && ez || !ex && x.abs() == 2;
                    self.b.set(x, y, z, if post { LOG_CHERRY } else if y == 2 { sh(GLASS, if ex { S_PANEL_Z } else { S_PANEL_X }) } else if y == 1 { P_BIRCH } else { PLASTER });
                }
            }
        }
        for s in (-1..=1).step_by(2) {
            for z in [-11, -3] {
                for y in 1..4 {
                    self.b.set(s * 6, y, z, sh(LOG_CHERRY, S_PILLAR));
                }
            }
        }
        for s in (-1..=1).step_by(2) {
            for y in 1..4 {
                self.b.set(s * 2, y, -3, sh(LOG_CHERRY, S_PILLAR));
            }
        }
        self.b.door(0, 1, -5, 3);
        self.b.set(0, 3, -5, LOG_CHERRY);
        self.b.hip(self.f, [-7, 7, -11, -3], 4, ROOF_TEAL, true);
        for y in 7..=9 {
            for z in -9..=-5_i32 {
                for x in -4..=4_i32 {
                    let e = x.abs() == 4 || z == -9 || z == -5;
                    let cor = x.abs() == 4 && (z == -9 || z == -5);
                    self.b.set(x, y, z, if cor { LOG_CHERRY } else if e { if y == 8 && x & 1 == 0 { sh(GLASS, if x.abs() == 4 { S_PANEL_Z } else { S_PANEL_X }) } else { PLASTER } } else { AIR });
                }
            }
        }
        for z in -8..=-6_i32 {
            for x in -3..=3_i32 {
                self.b.set(x, 6, z, P_CHERRY);
            }
        }
        self.b.hip(self.f, [-4, 4, -9, -5], 10, ROOF_TEAL, true);
        self.prop(0, 1, -7, prop::TABLE, 3);
        self.dyed(0, 2, -7, prop::VASES, 3, self.dye_a);
        self.dyed(-1, 1, -7, prop::RUG, 3, self.dye_a);
        self.dyed(1, 1, -7, prop::RUG, 3, self.dye_a);
        self.prop(4, 1, -9, prop::CAULDRON, 0);
        self.b.set(-4, 1, -9, BED);
        self.b.set(-4, 1, -7, BED);
        self.b.set(4, 1, -7, SHELF);
        self.b.set(4, 2, -7, LANTERN);
        self.dyed(-4, 1, -6, prop::VASES, 1, 6);
        self.prop(3, 1, -9, prop::BOTTLES, 3);
        self.b.set(2, 1, -9, CHEST);
        self.chest0 = Some([2, 1, -9]);
        self.prop(4, 1, -6, prop::HARP, 0);
        for s in (-1..=1).step_by(2) {
            self.b.set(s * 2, 3, -2, LANTERN);
        }
        // the garden: a pond with a little bridge, stones, blossom
        for z in 1..=9 {
            for x in 4..=11 {
                let d = hypot((x as f64 - 7.5) / 3.7, (z - 5) as f64 / 4.2);
                if d < 1. {
                    self.b.set(x, -1, z, if d > 0.8 { COBBLE } else { WATER });
                    self.b.set(x, -2, z, if d > 0.8 { COBBLE } else { SAND | PLACED });
                }
                if d < 0.7 && self.r.next() < 0.22 {
                    self.b.set(x, 0, z, LILY);
                }
            }
        }
        for x in 4..=11 {
            self.b.set(x, if x == 4 || x == 11 { 0 } else { 0 }, 5, sh(P_CHERRY, if x == 4 || x == 11 { S_SLAB } else { S_SLAB_TOP }));
        }
        self.tree(-8, 4, LOG_CHERRY, L_CHERRY, 5);
        self.tree(10, -9, LOG_CHERRY, L_CHERRY, 4);
        self.tree(-10, -8, LOG_CHERRY, L_CHERRY, 5);
        self.prop(-4, 0, 8, prop::STATUE, 1);
        for _i in 0..190 {
            let x = self.r.n(25) - 12;
            let z = self.r.n(25) - 12;
            if self.b.get(x, 0, z) == 0 && self.b.get(x, -1, z) == GRASS | PLACED {
                self.b.set(x, 0, z, [FL_WHITE, FL_RED, TALLGRASS, TALLGRASS, FL_BLUE, FERN][self.r.n(6) as usize]);
            }
        }
        self.lives(Job::Innkeeper, -3, 1, -9, 1, 1, -8, 2);
        self.lives(Job::Bard, -3, 1, -7, -4, 0, 3, 1);
        self.seat0 = Some([1., 1., -8., 0.]);
    }
    pub fn shrine(&mut self) {
        let m = if self.site.bio == 4 || self.site.bio == BADLANDS { BR_SAND } else { BR_MOSSY };
        let q = if m == BR_SAND { BR_CLAY } else { COBBLE };
        let half = [12_i32, 9, 6, 4];
        for t in 0..4 {
            for y in t * 3 - 1..t * 3 + 2 {
                for z in -half[t as usize]..=half[t as usize] {
                    for x in -half[t as usize]..=half[t as usize] {
                        let e = x.abs().max(z.abs());
                        if t < 3 && e < half[(t + 1) as usize] - 1 && y > t * 3 + 9 {
                            continue;
                        }
                        let lip = y == t * 3 + 1 && e == half[t as usize];
                        if x.abs() == half[t as usize] && z.abs() == half[t as usize] && y > t * 3 {
                            self.b.set(x, y, z, if y == t * 3 + 1 { RUNESTONE } else { m });
                            continue;
                        }
                        self.b.set(x, y, z, if lip { q } else if self.g.w.n.hash(self.site.x + x * 3 + y, self.site.z + z * 5 + y * 9, 780) < 0.16 { q } else { m });
                    }
                }
            }
        }
        for k in 0..11 {
            for x in -2..=2_i32 {
                let z = 14 - k;
                let y = k;
                let rail = x.abs() == 2;
                self.b.set(x, y, z, if rail { q } else { sh(m, S_STAIR + 3) });
                for v in -1..y {
                    self.b.set(x, v, z, m);
                }
                if !rail {
                    for v in 1..4 {
                        self.b.set(x, y + v, z, AIR);
                    }
                }
                if rail && k % 3 == 2 {
                    self.prop(x, y + 1, z, prop::BRAZIER, 3);
                }
            }
        }
        let y0: i32 = 11;
        for s in (-1..=1).step_by(2) {
            for z in (-3..=3).step_by(6) {
                for y in 0..5 {
                    self.b.set(s * 3, y0 + y, z, if y == 0 || y == 4 { RUNESTONE } else { sh(m, S_PILLAR) });
                }
            }
        }
        for z in -4..=4_i32 {
            for x in -4..=4_i32 {
                let e = x.abs().max(z.abs());
                if self.g.w.n.hash(self.site.x + x, self.site.z + z, 781) < 0.12 {
                    continue;
                }
                self.b.set(x, y0 + 5, z, if e == 4 { sh(q, S_SLAB_TOP) } else { m });
                if e < 4 {
                    self.b.set(x, y0 + 6, z, if e == 3 { sh(q, S_SLAB) } else if e < 2 { RUNESTONE } else { m });
                }
            }
        }
        self.b.set(0, y0, -1, CHEST);
        self.chest0 = Some([0, y0, -1]);
        self.dyed(-2, y0, -2, prop::LECTERN, 1, 6);
        self.book0 = Some([-2, y0, -2]);
        self.prop(2, y0, -2, prop::STATUE, 3);
        self.b.set(0, y0 + 4, 0, LANTERN);
        for s in (-1..=1).step_by(2) {
            self.prop(s * 4, 0, 14, prop::STATUE, 3);
            self.b.set(s * 4, -1, 14, m);
        }
        let dry = m == BR_SAND;
        if !dry {
            for t in 0..3 {
                for _i in 0..26 {
                    let s = self.r.n(4);
                    let k = self.r.n(half[t as usize] * 2) - half[t as usize];
                    let d = half[t as usize] + (half[(t + 1) as usize] - half[t as usize]) / 2;
                    let x = if s == 0 { -d } else if s == 1 { d } else { k };
                    let z = if s == 2 { -d } else if s == 3 { d } else { k };
                    if z > 0 && x.abs() < 4 || self.b.get(x, t * 3 + 2, z) != 0 {
                        continue;
                    }
                    self.b.set(x, t * 3 + 2, z, if self.r.next() < 0.4 { FERN } else if self.r.next() < 0.3 { FL_WHITE } else { TALLGRASS });
                }
            }
            for s in 0..4 {
                for t in 0..4 {
                    for k in -half[t as usize] + 1..half[t as usize] {
                        let n = self.g.w.n.n2(k as f64 * 0.3 + (s * 20) as f64 + (t * 50) as f64, (self.site.seed % 90) as f64);
                        if n < 0.1 {
                            continue;
                        }
                        let d = half[t as usize] + 1;
                        let x = if s == 0 { -d } else if s == 1 { d } else { k };
                        let z = if s == 2 { -d } else if s == 3 { d } else { k };
                        for y in (t * 3 - (if t == 0 { 0 } else { 1 }) + (if n > 0.3 { 0 } else { 1 })..=t * 3 + 1).rev() {
                            if self.b.get(x, y, z) == 0 {
                                self.prop(x, y, z, prop::IVY, s);
                            }
                        }
                    }
                }
            }
            self.tree(-8, -8, LOG_OAK, L_JUNGLE, 6);
        }
        self.foe(-4., 0., 16., 0.);
        self.foe(4., 0., 16., 0.);
        self.foe(6., 5., 7., 0.);
        self.foe(-6., 5., 7., 0.);
        self.foe(0., y0 as f64, 2., 0.);
        let who = self.r.n(NAMES);
        self.page = vec![who, 11 + self.r.n(4)];
    }
}
