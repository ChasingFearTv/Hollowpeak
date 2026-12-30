//! Where trees, rocks and bushes stand: Gen.treesFor and Gen.candidates, in cells of 16 blocks.
use crate::blocks::*;
use crate::chasms::cave;
use crate::cover::{BADLANDS, ELDER, GLADE, MARSH, MOOR};
use crate::ecology::{self, Kind};
use crate::exact::hypot;
use crate::grove::Tree;
use crate::land::{SEA, clamp};
use crate::noise::ss;
use crate::world::{Cell, Col, Walker, World};
use std::sync::Arc;

const FIELDS: i32 = 19;

impl World {
    pub fn trees_for(&self, m: &mut Walker, k: Cell) -> Arc<[Tree]> {
        if !self.style.ecology {
            return self.candidates(m, k);
        }
        if let Some(t) = self.trees.get(k) {
            return t;
        }
        // compare against raw neighbours, never against their survivors
        let local = self.candidates(m, k);
        let mut out = Vec::with_capacity(local.len());
        for t in local.iter() {
            let halo = t.halo();
            let mut wins = true;
            'search: for j in (t.z - halo) >> 4..=(t.z + halo) >> 4 {
                for i in (t.x - halo) >> 4..=(t.x + halo) >> 4 {
                    let rivals = if (i, j) == k { local.clone() } else { self.candidates(m, (i, j)) };
                    if rivals.iter().any(|q| q.beats(t)) {
                        wins = false;
                        break 'search;
                    }
                }
            }
            if wins {
                out.push(*t);
            }
        }
        self.trees.put(k, out.into(), 48000)
    }

    fn slope(&self, m: &mut Walker, x: i32, z: i32, h: f64) -> f64 {
        let (mut a, mut b) = (Col::DRY, Col::DRY);
        self.column(m, (x + 2) as f64, z as f64, &mut a);
        self.column(m, x as f64, (z + 2) as f64, &mut b);
        hypot(a.h - h, b.h - h) / 2.
    }

    fn by_chasm(&self, m: &mut Walker, x: i32, z: i32) -> bool {
        let (x, z) = (x as f64, z as f64);
        self.chasms_near(m, x, z, 20.).iter().any(|c| hypot(c[0] - x, c[1] - z) < c[2] + 6.)
    }

    fn reserved(&self, m: &mut Walker, t: &Tree) -> bool {
        self.frontier_reserved(m, t.x, t.z, t.reach) || self.built(m, t.x, t.z, t.reach)
    }

    fn candidates(&self, m: &mut Walker, k: Cell) -> Arc<[Tree]> {
        if let Some(t) = self.candidates.get(k) {
            return t;
        }
        let mut out = Vec::with_capacity(6);
        // cells that are already wooded get up to eight more places, numbered below zero
        for turn in 0..if self.style.wilds { 18 } else { 10 } {
            if turn == 10 && out.len() < 4 {
                break;
            }
            let t = self.tree(m, k, if turn < 10 { turn } else { 9 - turn }, &out);
            out.extend(t);
        }
        for slot in 0..4 {
            let t = self.scrub(m, k, slot, &out);
            out.extend(t);
        }
        self.candidates.put(k, out.into(), 48000)
    }

    fn place(&self, m: &mut Walker, (cx, cz): Cell, salt: [i32; 2], o: &mut Col) -> (i32, i32) {
        let (x, z) = (cx * 16 + (self.n.hash(cx, cz, salt[0]) * 16.) as i32, cz * 16 + (self.n.hash(cx, cz, salt[1]) * 16.) as i32);
        let half = if self.style.ecology { 0.5 } else { 0. };
        self.column(m, x as f64 + half, z as f64 + half, o);
        (x, z)
    }

    fn tree(&self, m: &mut Walker, c: Cell, k: i32, so_far: &[Tree]) -> Option<Tree> {
        let (n, ecology) = (&self.n, self.style.ecology);
        let mut o = Col::DRY;
        let (x, z) = self.place(m, c, [300 + k, 330 + k], &mut o);
        let h = o.h;
        if h < SEA + 1.1 || o.edge < 1.6 {
            return None;
        }
        let roll = n.hash(c.0, c.1, 360 + k);
        let mut prob = o.tree;
        let beach = h < SEA + 2.6 && o.land < 0.98;
        if !ecology && o.mm > 0.25 {
            prob = if h > SEA + 180. { 0. } else { (if o.wd < 0.3 { 0.34 } else { 0.07 }) * (1. - ss(SEA + 100., SEA + 180., h)) };
        }
        if !ecology && beach {
            prob = if o.t > -0.1 { 0.16 } else { 0. };
        }
        if roll > prob {
            return None;
        }
        let s = self.slope(m, x, z, h);
        if s > 0.75 {
            return None;
        }
        let near = |q: &Tree| (q.x - x).abs() + (q.z - z).abs() < if matches!(q.kind, Kind::Giant | Kind::Shroom) { 8 } else { 4 };
        if !ecology && so_far.iter().any(near) {
            return None;
        }
        let a = o.mm * 5.5 + clamp(s - 0.7, 0., 1.2) * 4.;
        let (px, pz) = (x as f64 + 0.5, z as f64 + 0.5);
        let mut y = h.floor() as i32;
        if a > 0.5 {
            y = (h + a * 0.8).floor() as i32;
            while y as f64 > SEA && h - (y as f64 + 0.5) + a * crate::terrain::over(n, px, y as f64 + 0.5, pz) <= 0. {
                y -= 1;
            }
        } else if h - (y as f64) < 0.5 {
            y -= 1;
        }
        let (fx, fz) = (x as f64, z as f64);
        if cave(self, &o, px, y as f64 - 0.5, pz) < 2.5 || self.in_pool(m, fx, fz) || self.crater_near(m, fx, fz, 1.).is_some() || self.by_chasm(m, x, z) || self.door(m, fx, fz, 17.) || !ecology && self.taken(m, x, z) {
            return None;
        }
        let r = n.hash(x, z, 17);
        let one = |of: &[(f64, Kind)]| of.iter().find(|p| r < p.0).unwrap().1;
        let kind = if ecology {
            ecology::species(&o, r, self.style.wilds)
        } else if beach {
            Kind::Palm
        } else if o.mm > 0.25 && o.wd < 0.3 {
            Kind::Pine
        } else {
            match o.surface_bio {
                0 => one(&[(0.7, Kind::Oak), (2., Kind::Birch)]),
                1 => one(&[(0.62, Kind::Oak), (2., Kind::Birch)]),
                2 => one(&[(0.85, Kind::Autumn), (2., Kind::Birch)]),
                3 => one(&[(0.78, Kind::Cherry), (2., Kind::Birch)]),
                4 => Kind::Cactus,
                5 => Kind::Acacia,
                6 => one(&[(0.3, Kind::Jungle), (0.8, Kind::Joak), (2., Kind::Palm)]),
                MARSH => one(&[(0.82, Kind::Willow), (2., Kind::Birch)]),
                ELDER => one(&[(0.52, Kind::Giant), (0.8, Kind::Joak), (2., Kind::Oak)]),
                BADLANDS => one(&[(0.6, Kind::Cactus), (2., Kind::Acacia)]),
                GLADE => one(&[(0.8, Kind::Shroom), (2., Kind::Birch)]),
                FIELDS => one(&[(0.5, Kind::Birch), (0.85, Kind::Oak), (2., Kind::Cherry)]),
                _ => Kind::Pine,
            }
        };
        let mut t = Tree::new(kind, x, y, z, (r * 1e6) as i32 + k);
        t.snowy = self.snow_tree(&o, fx, fz);
        if ecology {
            t.size(o.surface_bio, o.exposure, n, k, self.style.wilds);
            if self.reserved(m, &t) {
                return None;
            }
        }
        Some(t)
    }

    /// Boulders and bushes between the trees.
    fn scrub(&self, m: &mut Walker, c: Cell, k: i32, so_far: &[Tree]) -> Option<Tree> {
        let (n, ecology, wilds) = (&self.n, self.style.ecology, self.style.wilds);
        let mut o = Col::DRY;
        let (x, z) = self.place(m, c, [400 + k, 420 + k], &mut o);
        let (h, stone) = (o.h, k < 2);
        if h < SEA + 1.5 || o.edge < if stone { 0.3 } else { 1. } {
            return None;
        }
        let mut prob = if stone {
            (match o.bio {
                MOOR => 0.42,
                7 | 8 | 0 | BADLANDS => 0.20,
                ELDER | 2 => 0.15,
                4 | MARSH | FIELDS => 0.05,
                _ => 0.11,
            }) + o.mm * 0.3
        } else if o.bio == 4 || o.bio == 7 || o.mm > 0.4 {
            0.
        } else if o.bio == BADLANDS {
            0.04
        } else {
            0.10 + o.tree * 0.34
        };
        if ecology && !stone {
            prob = match o.surface_bio {
                4 | 7 | 25 | 29 => 0.,
                27 => 0.55,
                20 | 24 | 26 => 0.16,
                28 | 30 => 0.038,
                _ => prob,
            };
        }
        if wilds && !stone && prob > 0. {
            // scrub along the edges of the woods
            prob += 0.5 * o.tree * (0.8 - o.tree).max(0.);
        }
        if n.hash(c.0, c.1, 440 + k) > prob || self.slope(m, x, z, h) > 0.6 {
            return None;
        }
        let near = |q: &Tree| (q.x - x).abs() + (q.z - z).abs() < if stone { 5 } else { 3 };
        let (fx, fz) = (x as f64, z as f64);
        if cave(self, &o, fx + 0.5, h - 1.5, fz + 0.5) < 2.5 || !ecology && so_far.iter().any(near) || self.by_chasm(m, x, z) || self.door(m, fx, fz, 17.) || !ecology && self.taken(m, x, z) {
            return None;
        }
        let kind = match (stone, ecology) {
            (true, true) if o.profile().stone == REDROCK => Kind::Redrock,
            (true, true) if o.moisture > 0.62 => Kind::Mossrock,
            (true, false) if o.wd > 0.3 => Kind::Redrock,
            (true, false) if o.bio == ELDER || o.bio == MARSH => Kind::Mossrock,
            (true, _) => Kind::Rock,
            (false, true) => match ecology::leaf(ecology::species(&o, 0.38, wilds)) {
                L_CHERRY => Kind::BushCherry,
                L_AUTUMN => Kind::BushAutumn,
                L_WILLOW => Kind::BushWillow,
                L_JUNGLE | L_ELDER => Kind::BushJungle,
                L_ACACIA => Kind::BushAcacia,
                _ => Kind::BushOak,
            },
            (false, false) => match o.bio {
                2 => Kind::BushAutumn,
                3 => Kind::BushCherry,
                5 | BADLANDS => Kind::BushAcacia,
                6 | ELDER => Kind::BushJungle,
                MARSH => Kind::BushWillow,
                _ => Kind::BushOak,
            },
        };
        let mut t = Tree::new(kind, x, (h - 0.5).floor() as i32, z, (n.hash(x, z, 23) * 1e6) as i32 + k);
        if ecology {
            t.size(o.surface_bio, o.exposure, n, 10 + k, wilds);
            if self.reserved(m, &t) || self.in_pool(m, fx, fz) || self.crater_near(m, fx, fz, t.reach as f64).is_some() {
                return None;
            }
        }
        Some(t)
    }
}
