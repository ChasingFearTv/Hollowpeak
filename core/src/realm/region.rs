//! Where the settlements, ruins and deep places of a new world lie. Every answer depends only on the seed and on cells a fixed distance
//! away, never on which chunk asked first.
use crate::build::houses;
use crate::build::ids::{Den as D, Kind, SEA};
use crate::build::plan::Gen;
use crate::build::sites::{Den, LARGE, Site, state};
use crate::cover::{BADLANDS, ELDER, FIELDS, GLADE, MARSH, MOOR};
use crate::exact::{cos, hypot, sin};
use crate::gen_rng::Rng;
use crate::world::{Cell, Col, Walker, World};
use std::sync::Arc;

/// The four sizes of a settlement, as Site.size has them.
pub const HAMLET: i32 = 0;
pub const VILLAGE: i32 = 1;
pub const TOWN: i32 = 2;
/// Fewest and most finished buildings by size.
pub const COUNT: [[usize; 2]; 4] = [[4, 7], [12, 20], [32, 52], [80, 120]];
/// How far a settlement reaches from its middle, fields left out.
pub const RADIUS: [f64; 4] = [50., 84., 132., 226.];

/// The ways of building, by Site.folk.
pub const GREENWAKE: i32 = 0;
pub const STARFALL: i32 = 1;
pub const THORNWATCH: i32 = 2;
pub const ASHENVEIL: i32 = 3;
pub const BLACKHARBOR: i32 = 4;
pub const FROSTBELL: i32 = 5;
pub const FOLK_NAMES: [&str; 6] = ["Greenwake", "Starfall", "Thornwatch", "Ashenveil", "Blackharbor", "Frostbell"];

/// Kinds of deep places by the kinds of World::den: 3 dungeons, 4 bunkers. 13 is the plan of a ruin.
pub const DUNGEONS: i32 = 3;
pub const BUNKERS: i32 = 4;
pub const RUIN: i32 = 13;
/// Size of the cells that hold one dungeon, one bunker and one ruin.
pub const VAULTS: [i32; 2] = [820, 1180];
pub const RUINS: i32 = 1060;
/// How people built where a ruin is now, by what happened to it.
pub const FALLEN: [i32; 3] = [BLACKHARBOR, ASHENVEIL, THORNWATCH];
/// How far the rooms of a deep place may reach from its entrance.
pub const DEPTH: f64 = 118.;

fn floor(v: f64) -> i32 {
    v.floor() as i32
}

/// How people build in this land. sea: share of water around the place.
pub fn folk(bio: i32, y: f64, mm: f64, sea: f64) -> i32 {
    if sea > 0.09 {
        return BLACKHARBOR;
    }
    match bio {
        7 | 8 => FROSTBELL,
        9 | MOOR | BADLANDS => ASHENVEIL,
        1 | 6 | ELDER | MARSH => THORNWATCH,
        3 | 4 | 22 | 28 | 30 => STARFALL,
        10 => BLACKHARBOR,
        20 | 21 | 23 | 25 => ASHENVEIL,
        GLADE | 26 | 27 => THORNWATCH,
        29 => FROSTBELL,
        _ if y > (SEA + 66) as f64 || mm > 0.1 => if bio == FIELDS { STARFALL } else { ASHENVEIL },
        _ => GREENWAKE,
    }
}
/// The older style whose names, clothes and gates go with it.
pub(super) fn dress(folk: i32) -> houses::Style {
    [houses::VALE, houses::COURT, houses::GROVE, houses::HILL, houses::FEN, houses::PINE][folk as usize]
}

impl World {
    /// Large settlements first, so that nobody has to ask what a smaller neighbour decided.
    fn draft(&self, m: &mut Walker, k: Cell) -> Option<Arc<Site>> {
        self.drafts.get(k).unwrap_or_else(|| {
            let s = Gen::new(self, m).candidate(k).map(Arc::new);
            self.drafts.put(k, s, usize::MAX)
        })
    }
    /// The cell in a block of four by four that may hold its large town. They never lie at the rim, so two of them never meet.
    fn seat(&self, m: &mut Walker, b: Cell) -> Option<Cell> {
        self.seats.get(b).unwrap_or_else(|| {
            let mut l = [(1, 1), (1, 2), (2, 1), (2, 2)];
            l.sort_by(|a, c| self.n.hash(b.0 * 4 + a.0, b.1 * 4 + a.1, 1720).total_cmp(&self.n.hash(b.0 * 4 + c.0, b.1 * 4 + c.1, 1720)));
            let k = l.into_iter().map(|q| (b.0 * 4 + q.0, b.1 * 4 + q.1)).find(|&k| Gen::new(self, m).wide(k, LARGE).is_some());
            self.seats.put(b, k, usize::MAX)
        })
    }
    /// Does a deep place or a ruin of realm/ lie this close?
    pub fn realm_near(&self, m: &mut Walker, x: f64, z: f64, rad: f64) -> bool {
        if !self.style.realms {
            return false;
        }
        let near = |c: i32| {
            let (c, r) = (c as f64, rad + 40.);
            (floor((x - r) / c)..=floor((x + r) / c)).flat_map(move |i| (floor((z - r) / c)..=floor((z + r) / c)).map(move |j| (i, j)))
        };
        for kind in 0..2 {
            for k in near(VAULTS[kind as usize]) {
                if self.den(m, DUNGEONS + kind, k).is_some_and(|d| hypot(d.x as f64 - x, d.z as f64 - z) < rad + 22.) {
                    return true;
                }
            }
        }
        near(RUINS).any(|k| self.ruin(m, k).is_some_and(|s| hypot(s.x as f64 - x, s.z as f64 - z) < rad + s.radius))
    }
    /// The ruin of a cell: a settlement that lost everybody.
    pub fn ruin(&self, m: &mut Walker, k: Cell) -> Option<Arc<Site>> {
        self.fallen.get(k).unwrap_or_else(|| {
            let s = Gen::new(self, m).fallen(k).map(Arc::new);
            self.fallen.put(k, s, usize::MAX)
        })
    }
}

impl Gen<'_> {
    /// Kind 0 of a new world: a settlement gives way to any larger one next door.
    pub fn realm_site(&mut self, k: Cell) -> Option<Site> {
        let s = self.w.draft(self.m, k)?;
        let rank = |s: &Site| (s.size, s.seed);
        for i in -1..=1 {
            for j in -1..=1 {
                if (i, j) != (0, 0)
                    && let Some(o) = self.w.draft(self.m, (k.0 + i, k.1 + j))
                    && rank(&o) > rank(&s)
                    && hypot((o.x - s.x) as f64, (o.z - s.z) as f64) < o.radius + s.radius + 40.
                {
                    return None;
                }
            }
        }
        Some((*s).clone())
    }

    fn candidate(&mut self, k: Cell) -> Option<Site> {
        let b = (k.0.div_euclid(4), k.1.div_euclid(4));
        let mut size = if self.w.seat(self.m, b) == Some(k) {
            LARGE
        } else {
            let h = self.w.n.hash(k.0, k.1, 1703);
            if h < 0.03 {
                return None;
            }
            if h < 0.22 { HAMLET } else if h < 0.62 { VILLAGE } else { TOWN }
        };
        // where the land is too narrow for a town there may still be room for a few farms
        loop {
            if let Some(s) = self.wide(k, size) {
                return Some(s);
            }
            if size == 0 {
                return None;
            }
            size -= 1;
        }
    }

    /// The best piece of gentle, dry land of the cell for a settlement of this size.
    pub fn wide(&mut self, (gx, gz): Cell, size: i32) -> Option<Site> {
        let w = self.w;
        let cc = w.spacing() as f64;
        let sea = SEA as f64;
        let radius = RADIUS[size as usize];
        let mut r = Rng::of((w.n.hash(gx, gz, 1723 + size) * 4e9) as i64 as i32);
        let (edge, tries) = [(0.10, 26), (0.12, 30), (0.16, 34), (0.22, 44)][size as usize];
        let mut best = None;
        let mut score = [9., 8., 7.5, 7.][size as usize];
        'next: for t in 0..tries {
            if t > 14 && score < 1.6 {
                break;
            }
            let x = ((gx as f64 + edge + (1. - 2. * edge) * r.next()) * cc).floor();
            let z = ((gz as f64 + edge + (1. - 2. * edge) * r.next()) * cc).floor();
            let c = *self.column(x, z);
            if c.h < sea + 3.5 || c.edge < 12. || c.mm > 0.12 {
                continue;
            }
            let (mut sum, mut wet, mut open) = (0., 0, 0);
            for ring in 0..4 {
                let d = [16f64.min(radius * 0.3), radius * 0.36, radius * 0.62, radius * 0.88][ring];
                for i in 0..10 {
                    let a = i as f64 * 0.62832 + ring as f64 * 0.31;
                    let o = *self.column(x + cos(a) * d, z + sin(a) * d);
                    if o.h < sea + 1.8 || o.edge < 3. {
                        if ring == 0 {
                            continue 'next;
                        }
                        wet += 1;
                        open += 1;
                    } else {
                        let k = (o.h - c.h).abs();
                        if ring == 0 && k > 5. {
                            continue 'next;
                        }
                        sum += k / (10. * (1. + ring as f64 * 0.35));
                    }
                }
            }
            let s = sum * 0.42 + wet as f64 * 0.4;
            if wet > 9 || s >= score {
                continue;
            }
            if w.chasms_near(self.m, x, z, radius + 60.).iter().any(|q| hypot(q[0] - x, q[1] - z) < q[2] + radius + 5.) {
                continue;
            }
            // a needle of rock slips through so few points
            let (mut steep, mut seen) = (0, 0);
            let mut d = 22.;
            while d < radius * 0.95 {
                let n = (d * 6.283 / 15.) as i32;
                for i in 0..n {
                    let q = i as f64 * 6.283 / n as f64;
                    let y = self.column(x + cos(q) * d, z + sin(q) * d).h;
                    seen += 1;
                    steep += i32::from(y > c.h + 6. + d * 0.075 || y < c.h - 8. - d * 0.075);
                }
                d += 15.;
            }
            let share = steep as f64 / seen as f64;
            if share > 0.17 {
                continue;
            }
            let s = s + share * 14.;
            if s >= score {
                continue;
            }
            score = s;
            best = Some((x as i32, z as i32, c, open));
        }
        let (x, z, c, mut open) = best?;
        // the water may begin behind the last house
        for i in 0..20 {
            let a = i as f64 * 0.31416;
            let o = self.column(x as f64 + cos(a) * (radius + 30.), z as f64 + sin(a) * (radius + 30.));
            open += i32::from(o.h < sea - 1. || o.edge <= 0.);
        }
        let folk = folk(c.bio, c.h, c.mm, open as f64 / 50.);
        let seed = (w.n.hash(gx, gz, 1704) * 2e9) as i32;
        let s = Site { x, y: floor(c.h - 0.5), z, size, bio: c.bio, radius, seed, style: dress(folk), colors: [0; 2], foe: Kind::Gruk, lair: 0., folk };
        Some(self.settled(s))
    }

    /// A settlement of the past, at least as large as a village, away from the living.
    fn fallen(&mut self, (gx, gz): Cell) -> Option<Site> {
        let w = self.w;
        let sea = SEA as f64;
        let mut r = Rng::of((w.n.hash(gx, gz, 1750) * 4e9) as i64 as i32);
        let radius = 76.;
        let (mut best, mut shore) = (None, None);
        let (mut score, mut low) = (9., 9.);
        for _ in 0..40 {
            let x = ((gx as f64 + 0.1 + 0.8 * r.next()) * RUINS as f64).floor();
            let z = ((gz as f64 + 0.1 + 0.8 * r.next()) * RUINS as f64).floor();
            let c = *self.column(x, z);
            if c.h < sea + 3. || c.edge < 8. || c.mm > 0.2 || hypot(x, z) < 170. || w.near_site(self.m, x, z, radius + 40.) {
                continue;
            }
            let (mut sum, mut wet) = (0., 0);
            for i in 0..24 {
                let (a, d) = (i as f64 * 0.7854 + (i / 8) as f64 * 0.26, [14., 38., 64.][i / 8]);
                let o = *self.column(x + cos(a) * d, z + sin(a) * d);
                if o.h < sea + 1.5 || o.edge < 2. {
                    wet += 1;
                } else {
                    sum += (o.h - c.h).abs() / 24.;
                }
            }
            let s = sum * 0.8 + (wet as f64 - 4.).max(0.) * 0.7;
            // a town can only sink where it lies low
            let sinks = wet > 0 && c.h < sea + 11.;
            if wet > 9 || s >= score && !(sinks && s < low) || w.chasms_near(self.m, x, z, 170.).iter().any(|q| hypot(q[0] - x, q[1] - z) < q[2] + radius) {
                continue;
            }
            // nobody should have to swim there
            let sea_around = (0..16).filter(|&i| { let a = i as f64 * 0.3927; let o = *self.column(x + cos(a) * 125., z + sin(a) * 125.); o.h < sea + 0.5 || o.edge <= 0. }).count();
            if sea_around > 9 {
                continue;
            }
            if sinks && s < low {
                low = s;
                shore = Some((x as i32, z as i32, c));
            }
            if s < score {
                score = s;
                best = Some((x as i32, z as i32, c));
            }
        }
        // which way it ended: water where there is some, the forest where trees stand, else the great bell
        let roll = w.n.hash(gx, gz, 1751);
        let sunk = shore.filter(|_| roll < 0.72);
        let (x, z, c) = sunk.or(best)?;
        let roll = if shore.is_some() && sunk.is_none() { (roll - 0.72) / 0.28 } else { roll };
        let event = if sunk.is_some() { 0 } else if c.tree > 0.25 || matches!(c.bio, 1 | 2 | 6 | 8 | ELDER | MARSH | GLADE) { if roll < 0.75 { 2 } else { 1 } } else if roll < 0.68 { 1 } else { 2 };
        let folk = FALLEN[event as usize];
        let s = Site { x, y: floor(c.h - 0.5), z, size: event, bio: c.bio, radius, seed: (r.next() * 2e9) as i32, style: dress(folk), colors: state(&w.n, x as f64, z as f64), foe: Kind::Boneling, lair: 0., folk };
        Some(s)
    }

    /// The entrance of a dungeon (0) or a bunker (1) of realm/.
    pub fn realm_den(&mut self, kind: i32, (gx, gz): Cell) -> Option<Den> {
        let w = self.w;
        let size = VAULTS[kind as usize] as f64;
        let mut r = Rng::of((w.n.hash(gx, gz, 1760 + kind) * 4e9) as i64 as i32);
        let mut best: Option<(i32, i32, Col, D)> = None;
        let mut score = 1e9;
        for t in 0..46 {
            if t > 20 && best.is_some() {
                break;
            }
            let x = ((gx as f64 + 0.14 + 0.72 * r.next()) * size).floor();
            let z = ((gz as f64 + 0.14 + 0.72 * r.next()) * size).floor();
            let c = *self.column(x, z);
            // enough ground below for all decks, and none of them close to the bottom of the world
            if c.h < (SEA + 5) as f64 || c.edge < 16. || c.mm > 0.6 || hypot(x, z) < 130. || w.near_site(self.m, x, z, 96.) || self.w.ruins_near(self.m, x, z, 96.) {
                continue;
            }
            let (mut rough, mut low): (f64, i32) = (0., 0);
            for i in 0..16 {
                let (a, d) = (i as f64 * 0.7854 + (i / 8) as f64 * 0.39, [8., 15.][i / 8]);
                let o = *self.column(x + cos(a) * d, z + sin(a) * d);
                rough = rough.max((o.h - c.h).abs() / if i < 8 { 1. } else { 1.6 });
                low += i32::from(o.edge < 6. || o.h < (SEA + 2) as f64);
            }
            if rough > 3.2 || low > 0 || w.chasms_near(self.m, x, z, 210.).iter().any(|q| hypot(q[0] - x, q[1] - z) < q[2] + DEPTH) {
                continue;
            }
            // a dungeon goes before a shelter
            if kind == 1 && w.vaults_near(self.m, x, z, 2. * DEPTH - 20., 1) {
                continue;
            }
            let mut deepest = 1e9f64;
            for i in 0..24 {
                let (a, d) = (i as f64 * 0.7854 + (i / 8) as f64 * 0.2, [34., 62., 92.][i / 8]);
                deepest = deepest.min(self.column(x + cos(a) * d, z + sin(a) * d).h);
            }
            if deepest < c.h - 30. || deepest < (SEA - 24) as f64 {
                continue;
            }
            let s = rough + (c.h - deepest).max(0.) * 0.05 + r.next() * 1.5;
            if s < score {
                let roll = r.next();
                score = s;
                best = Some((x as i32, z as i32, c, family(kind, &c, roll)));
            }
        }
        let (x, z, c, kind) = best?;
        let seed = (r.next() * 2e9) as i32;
        let foe = match kind {
            D::Catacomb | D::Mint => Kind::Boneling,
            D::Abbey => Kind::Glob,
            D::Ember => Kind::Gruk,
            _ => Kind::Boneling,
        };
        let might = (0.25 + r.next() * 0.35 + hypot(x as f64, z as f64) / 12000.).min(1.3);
        let names = [r.n(crate::build::ids::FIRST_NAMES), r.n(crate::build::ids::NAMES), 2 + r.n(97)];
        Some(Den { x, y: floor(c.h - 0.5), z, seed, kind, names, might, foe, town: None, cell: [0; 3], deep: false })
    }
}

/// Which family suits the land. Every family still turns up everywhere now and then.
fn family(kind: i32, c: &Col, roll: f64) -> D {
    let wet = c.edge < 60. || matches!(c.bio, MARSH | 10 | 6);
    let green = matches!(c.bio, 1 | 2 | 3 | 6 | ELDER | GLADE) || c.tree > 0.35;
    let l: [(D, f64); 3] = if kind == 0 {
        [(D::Catacomb, if green || wet { 0.7 } else { 1.2 }), (D::Abbey, if green { 1.7 } else { 0.8 }), (D::Mint, if wet { 1.9 } else { 0.8 })]
    } else {
        let high = c.mm > 0.12 || c.h > (SEA + 60) as f64;
        [(D::Refuge, 1.15), (D::Ember, if matches!(c.bio, 4 | 5 | 9 | BADLANDS) { 1.6 } else { 0.9 }), (D::Signal, if high { 1.6 } else { 0.85 })]
    };
    let mut at = roll * (l[0].1 + l[1].1 + l[2].1);
    for (d, w) in l {
        if at < w {
            return d;
        }
        at -= w;
    }
    l[2].0
}

impl World {
    /// A journey should begin with something of everything within reach. Gives how much of it is missing around a place, 0 for nothing.
    pub fn missing(&self, m: &mut Walker, x: f64, z: f64) -> f64 {
        let cells = |c: i32, r: f64| {
            let c = c as f64;
            (floor((x - r) / c)..=floor((x + r) / c)).flat_map(move |i| (floor((z - r) / c)..=floor((z + r) / c)).map(move |j| (i, j)))
        };
        let near = |s: &Site, r: f64| hypot(s.x as f64 - x, s.z as f64 - z) < r;
        let mut lack = 0.;
        for (size, r, worth) in [(VILLAGE, 560., 1.4), (TOWN, 1300., 0.8), (LARGE, 2600., 1.4)] {
            if !cells(self.spacing(), r).any(|k| self.site(m, k).is_some_and(|s| s.size == size && near(&s, r))) {
                lack += worth;
            }
        }
        if !cells(RUINS, 1400.).any(|k| self.ruin(m, k).is_some_and(|s| near(&s, 1400.))) {
            lack += 0.8;
        }
        for (kind, r) in [(0, 1100.), (1, 2000.)] {
            if !cells(VAULTS[kind as usize], r).any(|k| self.den(m, DUNGEONS + kind, k).is_some_and(|d| hypot(d.x as f64 - x, d.z as f64 - z) < r)) {
                lack += 0.8;
            }
        }
        lack
    }
    /// Is there a deep place of realm/ within reach? Of the first kind only, or of both.
    pub fn vaults_near(&self, m: &mut Walker, x: f64, z: f64, far: f64, kinds: i32) -> bool {
        self.style.realms && (0..kinds).any(|k| {
            let c = VAULTS[k as usize] as f64;
            (floor((x - far) / c)..=floor((x + far) / c)).any(|i| (floor((z - far) / c)..=floor((z + far) / c)).any(|j| self.den(m, 3 + k, (i, j)).is_some_and(|s| hypot(s.x as f64 - x, s.z as f64 - z) < far)))
        })
    }
    pub fn ruins_near(&self, m: &mut Walker, x: f64, z: f64, margin: f64) -> bool {
        let (c, r) = (RUINS as f64, 80. + margin);
        (floor((x - r) / c)..=floor((x + r) / c)).any(|i| (floor((z - r) / c)..=floor((z + r) / c)).any(|j| self.ruin(m, (i, j)).is_some_and(|s| hypot(s.x as f64 - x, s.z as f64 - z) < s.radius + margin)))
    }
}
