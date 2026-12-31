//! The homes of the great creatures: what they have built, dug or broken, and around it the thing they are known for. Lair.java does the
//! same: change both.
use super::facts::{at, sh};
use super::ids::Place as Type;
use super::ids::*;
use super::place::{Draft, Site};
use super::plan::{Gen, Plan};
use super::sites::state;
use crate::exact::{cos, hypot, pow, sin};
use crate::gen_rng::Rng;
use crate::grove::round;
use crate::world::{Cell, World};
use std::f64::consts::PI;

pub const CELL: i32 = 430;
const BONE: [i32; 4] = [MARBLE, MARBLE, PLASTER, STEMFLESH];

impl World {
    /// Had somebody changed the land here before such buildings came? 0: before there were lairs, 1: before the lizard folk.
    pub fn used(&self, before: usize, x: i32, z: i32, far: i32) -> bool {
        let l = self.before.get().map(|b| if before == 0 { &b.0 } else { &b.1 });
        l.is_some_and(|l| !l.is_empty() && ((x - far) >> 5..=(x + far) >> 5).any(|i| ((z - far) >> 5..=(z + far) >> 5).any(|k| l.contains(&(i, k)))))
    }
}

impl Gen<'_> {
    /// Kind 9.
    pub fn lair_place(&mut self, k: Cell) -> Option<Plan> {
        self.lair_site(k).map(|s| self.build(s))
    }

    fn lair_site(&mut self, (gx, gz): Cell) -> Option<Site> {
        let w = self.w;
        if w.n.hash(gx, gz, 790) > 0.93 {
            return None;
        }
        let mut r = Rng::of((w.n.hash(gx, gz, 791) * 4e9) as i64 as i32);
        let mut best = None;
        let mut bs: f64 = 1e9;
        let sea = SEA as f64;
        for i in 0..18 {
            let mut x = ((gx as f64 + 0.1 + 0.8 * r.next()) * CELL as f64) as i32;
            let mut z = ((gz as f64 + 0.1 + 0.8 * r.next()) * CELL as f64) as i32;
            let roll = r.next();
            let mut c = *self.column(x as f64 + 0.5, z as f64 + 0.5);
            let mut coast = false;
            if c.land > 0.15 && c.land < 0.985 {
                // near the sea: the nearest beach
                'far: for far in (0..=160).step_by(20) {
                    for k in 0..8 {
                        let bx = x + (cos(k as f64 * 0.7854) * far as f64) as i32;
                        let bz = z + (sin(k as f64 * 0.7854) * far as f64) as i32;
                        let b = *self.column(bx as f64 + 0.5, bz as f64 + 0.5);
                        if b.land < 0.985 && b.h > sea + 0.6 && b.h < sea + 5. {
                            coast = true;
                            (x, z, c) = (bx, bz, b);
                            break 'far;
                        }
                    }
                }
            }
            let h = c.h;
            if h < sea + (if coast { 0.5 } else { 1.2 }) || x.wrapping_mul(x).wrapping_add(z.wrapping_mul(z)) < 170 * 170 || h > sea + 200. {
                continue;
            }
            let bio = if coast { 10 } else { c.bio };
            let l: Vec<Type> = if bio == 10 && !coast { vec![] } else { Type::ALL.into_iter().filter(|t| t.lord().is_some() && t.bios().contains(&bio)).collect() };
            if l.is_empty() {
                continue;
            }
            let t = l[(roll * l.len() as f64) as usize % l.len()];
            if !coast && h < sea + 3.5 {
                continue;
            }
            let (fx, fz, reach) = (x as f64, z as f64, t.reach());
            if !coast && c.edge < reach as f64 * 0.7 + 3. || w.near_site(self.m, fx, fz, (reach + 40) as f64) || w.ruins_near(self.m, fx, fz, (reach + 40) as f64) || w.trail_near(self.m, fx, fz, (reach + 24) as f64) || w.stands(self.m, 8, fx, fz, 80.) || w.stands(self.m, 7, fx, fz, 60.) {
                continue;
            }
            if w.used(0, x, z, reach + 14) {
                continue;
            }
            let (lo, hi) = self.range(x, z, h, reach);
            let rough = (hi - lo) / (if coast { 6. } else { t.rough() });
            if lo < sea + (if coast { -9. } else { 1.4 }) || rough > 1.9 || w.door(self.m, fx, fz, (reach + 26) as f64) || w.vaults_near(self.m, fx, fz, (reach + 106) as f64, 2) || self.torn(x, z, reach + 70, reach as f64 + 12.) {
                continue;
            }
            let score = rough + i as f64 * 0.06 - (if coast { 0.6 } else { 0. });
            if score >= bs {
                continue;
            }
            bs = score;
            let mut y = ((lo + hi) * 0.25 + h * 0.5 - 0.5).floor() as i32;
            if coast {
                y = y.max(SEA);
            }
            best = Some(Site { x, y, z, seed: 0, bio, turns: 0, kind: t, names: [0; 4], colors: [0; 2] });
        }
        let mut s = self.known(best?, &mut r);
        self.turn(&mut s);
        Some(s)
    }
    /// Its number, its state and its name.
    pub fn known(&self, mut s: Site, r: &mut Rng) -> Site {
        s.seed = (r.next() * 4e9) as i64 as i32;
        let mut q = Rng::of(s.seed);
        s.colors = state(&self.w.n, s.x as f64, s.z as f64);
        s.names = [q.n(s.kind.titles()), q.n(FIRST_NAMES), 0, 0];
        s
    }
}

/// Ground of the world becomes a block when somebody puts it there.
pub fn cube(id: i32) -> i32 {
    if id > 0 && id < 30 { id | PLACED } else { id }
}
fn len(x: f64, z: f64) -> f64 {
    hypot(x, z)
}

pub fn draw(p: &mut Draft) {
    let (ox, oz) = (p.site.x, p.site.z);
    Lair { p, ox, oz }.draw();
}

struct Lair<'d, 'a, 'g> {
    p: &'d mut Draft<'a, 'g>,
    ox: i32,
    oz: i32,
}

impl Lair<'_, '_, '_> {
    fn n(&self, x: f64, y: f64, z: f64, f: f64) -> f64 {
        self.p.g.w.n.n3((x + self.ox as f64) * f, y * f + 7., (z + self.oz as f64) * f)
    }
    fn h(&self, x: i32, z: i32, s: i32) -> f64 {
        self.p.g.w.n.hash(self.ox + x, self.oz + z, s)
    }
    fn of(&self, x: i32, y: i32, z: i32, mix: &[i32]) -> i32 {
        cube(mix[((mix.len() - 1) as f64).min((0.0_f64).max((self.n(x as f64, y as f64, z as f64, 0.31) * 0.8 + 0.5 + (self.p.g.w.n.hash(self.ox + x + y * 31, self.oz + z - y * 17, 792) - 0.5) * 0.16) * mix.len() as f64)) as i32 as usize])
    }
    fn ball(&mut self, cx: f64, cy: f64, cz: f64, rx: f64, ry: f64, rz: f64, mix: &[i32]) {
        {
            let mut y = (cy - ry).floor() as i32;
            while (y as f64) <= cy + ry + 1. {
                {
                    let mut z = (cz - rz).floor() as i32;
                    while (z as f64) <= cz + rz + 1. {
                        {
                            let mut x = (cx - rx).floor() as i32;
                            while (x as f64) <= cx + rx + 1. {
                                if y >= -3 && ((x as f64 - cx) * (x as f64 - cx) / (rx * rx) + (y as f64 - cy) * (y as f64 - cy) / (ry * ry) + (z as f64 - cz) * (z as f64 - cz) / (rz * rz)).sqrt() + self.n(x as f64, y as f64, z as f64, 0.4) * 0.06 < 1.02 {
                                    let v1 = if mix[0] == AIR { AIR } else { self.of(x, y, z, mix) };
                                    self.p.b.set(x, y, z, v1);
                                }
                                x += 1;
                            }
                        }
                        z += 1;
                    }
                }
                y += 1;
            }
        }
    }
    /// A limb, horn, rib or tail: a smooth line through points that gets thinner.
    fn curve(&mut self, r0: f64, r1: f64, mix: &[i32], q: &[[f64; 3]]) {
        let n = 26 * (q.len() as i32 - 1);
        for i in 0..=n {
            let mut t = i as f64 / 26.0;
            let k = (q.len() as i32 - 2).min(t as i32);
            t -= k as f64;
            let a = q[(0_i32).max(k - 1) as usize];
            let c = q[k as usize];
            let d = q[(k + 1) as usize];
            let e = q[(q.len() as i32 - 1).min(k + 2) as usize];
            let mut v = [0.; 3];
            for j in 0..3 {
                v[j as usize] = 0.5 * (2. * c[j as usize] + (d[j as usize] - a[j as usize]) * t + (2. * a[j as usize] - 5. * c[j as usize] + 4. * d[j as usize] - e[j as usize]) * t * t + (3. * c[j as usize] - a[j as usize] - 3. * d[j as usize] + e[j as usize]) * t * t * t);
            }
            let w = r0 + (r1 - r0) * i as f64 / n as f64;
            {
                let mut y = (v[1] - w).floor() as i32;
                while (y as f64) <= v[1] + w + 1. {
                    {
                        let mut z = (v[2] - w).floor() as i32;
                        while (z as f64) <= v[2] + w + 1. {
                            {
                                let mut x = (v[0] - w).floor() as i32;
                                while (x as f64) <= v[0] + w + 1. {
                                    if y >= -3 && ((x as f64 - v[0]) * (x as f64 - v[0]) + (y as f64 - v[1]) * (y as f64 - v[1]) + (z as f64 - v[2]) * (z as f64 - v[2])).sqrt() < w + 0.12 {
                                        let v1 = self.of(x, y, z, mix);
                                        self.p.b.set(x, y, z, v1);
                                    }
                                    x += 1;
                                }
                            }
                            z += 1;
                        }
                    }
                    y += 1;
                }
            }
        }
    }
    /// Ground, round and a little frayed at the edge.
    fn ground(&mut self, rr: f64, mix: &[i32]) {
        let n = rr as i32 + 2;
        for z in -n..=n {
            for x in -n..=n {
                if len(x as f64, z as f64) < rr + self.n(x as f64, 0., z as f64, 0.3) * 1.8 {
                    let v1 = self.soil(x, z, mix);
                    self.p.b.set(x, -1, z, v1);
                }
            }
        }
    }
    /// Soft patches several steps wide, never a chequerboard.
    fn soil(&self, x: i32, z: i32, mix: &[i32]) -> i32 {
        let q = self.n(x as f64, 0., z as f64, 0.13) * 0.9 + self.n(x as f64, 5., z as f64, 0.37) * 0.22 + 0.5 + (self.h(x, z, 830) - 0.5) * 0.07;
        cube(mix[((mix.len() - 1) as f64).min((0.0_f64).max(q * mix.len() as f64)) as i32 as usize])
    }
    fn pool(&mut self, cx: f64, cz: f64, rx: f64, rz: f64, deep: i32, bed: i32) {
        {
            let mut z = (cz - rz - 2.) as i32;
            while (z as f64) <= cz + rz + 2. {
                {
                    let mut x = (cx - rx - 2.) as i32;
                    while (x as f64) <= cx + rx + 2. {
                        'next1: {
                            let d = ((x as f64 - cx) * (x as f64 - cx) / (rx * rx) + (z as f64 - cz) * (z as f64 - cz) / (rz * rz)).sqrt() + self.n(x as f64, 3., z as f64, 0.3) * 0.12;
                            if d > 1.22 {
                                break 'next1;
                            }
                            let k = if d < 0.72 { deep } else if d < 1. { 1 } else { 0 };
                            if k == 0 {
                                if self.p.b.get(x, -1, z) == 0 {
                                    self.p.b.set(x, -1, z, cube(bed));
                                }
                                break 'next1;
                            }
                            for y in 1..=k {
                                self.p.b.set(x, -y, z, WATER);
                            }
                            self.p.b.set(x, -k - 1, z, cube(bed));
                            self.p.b.set(x, 0, z, AIR);
                        }
                        x += 1;
                    }
                }
                z += 1;
            }
        }
    }
    /// A hollow rock with a mouth to the front.
    fn cave(&mut self, rx: f64, hi: f64, rz: f64, thick: f64, mouth: f64, tall: f64, mix: &[i32]) {
        let xx = rx as i32 + 2;
        let zz = rz as i32 + 2;
        {
            let mut y: i32 = 0;
            while (y as f64) <= hi + 1. {
                for z in -zz..=zz {
                    for x in -xx..=xx {
                        let e = ((x * x) as f64 / (rx * rx) + (z * z) as f64 / (rz * rz) + (y * y) as f64 / (hi * hi)).sqrt() + self.n(x as f64, y as f64, z as f64, 0.23) * 0.17;
                        if e > 1. {
                            continue;
                        }
                        let inside = e < 1. - thick || z > 0 && (x as f64 + self.n(0., y as f64, z as f64, 0.4) * 1.2).abs() < mouth && (y as f64) < tall - x.abs() as f64 * 0.4;
                        let v1 = if inside { AIR } else { self.of(x, y, z, mix) };
                        self.p.b.set(x, y, z, v1);
                    }
                }
                y += 1;
            }
        }
    }
    /// A needle of rock, ice or root, leaning away from where it stands.
    fn needle(&mut self, cx: f64, cz: f64, q: f64, hi: i32, lx: f64, lz: f64, mix: &[i32]) {
        for y in -1..hi {
            let t = (0_i32).max(y) as f64 / hi as f64;
            let w = q * (1. - t * t * 0.9) + 0.25;
            let x0 = cx + lx * t * t;
            let z0 = cz + lz * t * t;
            {
                let mut z = (z0 - w).floor() as i32;
                while (z as f64) <= z0 + w + 1. {
                    {
                        let mut x = (x0 - w).floor() as i32;
                        while (x as f64) <= x0 + w + 1. {
                            if len(x as f64 - x0, z as f64 - z0) < w + self.n(x as f64, y as f64, z as f64, 0.5) * 0.5 {
                                let v1 = self.of(x, y, z, mix);
                                self.p.b.set(x, y, z, v1);
                            }
                            x += 1;
                        }
                    }
                    z += 1;
                }
            }
        }
    }
    /// An arch from one point of the ground to another.
    fn arch(&mut self, ax: f64, az: f64, cx: f64, cz: f64, hi: f64, w0: f64, w1: f64, mix: &[i32]) {
        let n = (len(cx - ax, cz - az) + hi * 2.) as i32 * 2;
        for i in 0..=n {
            let t = i as f64 / n as f64;
            let x = ax + (cx - ax) * t + self.n(i as f64 * 0.3, 1., 0., 0.4);
            let y = sin(t * PI) * hi - 0.8;
            let z = az + (cz - az) * t + self.n(0., 1., i as f64 * 0.3, 0.4);
            let w = w0 + (w1 - w0) * sin(t * PI);
            {
                let mut yy = (y - w).floor() as i32;
                while (yy as f64) <= y + w {
                    {
                        let mut zz = (z - w).floor() as i32;
                        while (zz as f64) <= z + w + 1. {
                            {
                                let mut xx = (x - w).floor() as i32;
                                while (xx as f64) <= x + w + 1. {
                                    if yy >= -1 && ((xx as f64 - x) * (xx as f64 - x) + (yy as f64 - y) * (yy as f64 - y) + (zz as f64 - z) * (zz as f64 - z)).sqrt() < w + 0.2 {
                                        let v1 = self.of(xx, yy, zz, mix);
                                        self.p.b.set(xx, yy, zz, v1);
                                    }
                                    xx += 1;
                                }
                            }
                            zz += 1;
                        }
                    }
                    yy += 1;
                }
            }
        }
    }
    fn pillar(&mut self, x: i32, z: i32, hi: i32, id: i32, foot: i32) {
        self.p.b.set(x, -1, z, cube(foot));
        for y in 0..hi {
            self.p.b.set(x, y, z, if y == 0 { cube(foot) } else { sh(id, S_PILLAR) });
        }
    }
    /// A thick broken column, two by two.
    fn column(&mut self, x: i32, z: i32, hi: i32, whole: bool, id: i32, foot: i32) {
        for a in 0..2 {
            for c in 0..2 {
                let top = if whole { hi } else { (1_i32).max(hi - (self.h(x + a, z + c, 793) * 3.) as i32) };
                for y in -1..top {
                    self.p.b.set(x + a, y, z + c, if y < 1 || whole && y == hi - 1 { cube(foot) } else { cube(id) });
                }
            }
        }
    }
    fn free(&mut self, x: i32, z: i32) -> bool {
        let g = self.p.b.get(x, -1, z) & 255;
        self.p.b.get(x, 0, z) == 0 && g != 0 && g != WATER && !(x.abs() < 2 && z > 0)
    }
    /// Small things wherever there is room between two circles; the way in stays open.
    fn strew(&mut self, n: i32, r0: f64, r1: f64, ids: &[i32]) {
        {
            let mut i: i32 = 0;
            let mut t: i32 = 0;
            while i < n && t < n * 12 {
                'next1: {
                    let a = self.p.r.next() * 6.2832;
                    let d = r0 + self.p.r.next() * (r1 - r0);
                    let x = round(cos(a) * d);
                    let z = round(sin(a) * d);
                    if !self.free(x, z) {
                        break 'next1;
                    }
                    let id = ids[self.p.r.n(ids.len() as i32) as usize];
                    if self.p.f.prop(id) {
                        let q1 = self.p.r.n(4);
                        self.p.prop(x, 0, z, id, q1);
                    } else {
                        self.p.b.set(x, 0, z, cube(id));
                    }
                    i += 1;
                }
                t += 1;
            }
        }
    }
    fn heap(&mut self, cx: f64, cz: f64, q: f64, hi: f64, mix: &[i32]) {
        {
            let mut z = (cz - q - 1.) as i32;
            while (z as f64) <= cz + q + 1. {
                {
                    let mut x = (cx - q - 1.) as i32;
                    while (x as f64) <= cx + q + 1. {
                        let d = len(x as f64 - cx, z as f64 - cz) / q;
                        let top = ((1. - d * d) * hi + self.n(x as f64, 9., z as f64, 0.7) * 1.2).floor() as i32;
                        if d < 1. {
                            for y in 0..top {
                                let v1 = self.of(x, y, z, mix);
                                self.p.b.set(x, y, z, v1);
                            }
                        }
                        x += 1;
                    }
                }
                z += 1;
            }
        }
    }
    fn hoard(&mut self, x: i32, y: i32, z: i32) {
        self.p.b.set(x, y, z, CHEST);
        self.p.chest0 = Some([x, y, z]);
    }
    /// Its relatives around it, and last the one who rules here.
    fn home(&mut self, n: i32, r0: f64, r1: f64, x: f64, y: f64, z: f64) {
        {
            let mut i: i32 = 0;
            let mut t: i32 = 0;
            while i < n && t < 200 {
                'next1: {
                    let a = self.p.r.next() * 6.2832;
                    let d = r0 + self.p.r.next() * (r1 - r0);
                    let xx = round(cos(a) * d);
                    let zz = round(sin(a) * d);
                    if self.p.b.get(xx, -1, zz) == 0 || self.p.b.get(xx, 0, zz) != 0 && self.p.b.get(xx, 0, zz) != AIR || self.p.b.get(xx, 1, zz) != 0 && self.p.b.get(xx, 1, zz) != AIR {
                        break 'next1;
                    }
                    let q2 = self.p.r.next() * 6.28;
                    self.p.foe(xx as f64, 0., zz as f64, q2);
                    i += 1;
                }
                t += 1;
            }
        }
        self.p.foe(x, y, z, 0.);
    }
    fn lamp(&mut self, x: i32, y: i32, z: i32, id: i32) {
        self.p.b.set(x, y, z, id);
    }
    fn draw(&mut self) {
        match self.p.site.kind {
            Type::Hearth => self.hearth(),
            Type::Stone => self.stone(),
            Type::Maze => self.maze(),
            Type::Strong => self.strong(),
            Type::Hollow => self.hollow(),
            Type::Mire => self.mire(),
            Type::Mound => self.mound(),
            Type::Grove => self.grove(),
            Type::Toll => self.toll(),
            Type::Tomb => self.tomb(),
            Type::Cloister => self.cloister(),
            Type::Crag => self.crag(),
            Type::Belfry => self.belfry(),
            Type::Briar => self.briar(),
            Type::Wreck => self.wreck(),
            Type::Rime => self.rime(),
            Type::Moonring => self.moonring(),
            Type::Acre => self.acre(),
            Type::Rags => self.rags(),
            Type::Chapel => self.chapel(),
            _ => (),
        }
    }
    /// Ogres like fire, meat, and walls that say so.
    fn hearth(&mut self) {
        self.ground(11., &[DIRT, PATH, DIRT, GRASS]);
        for i in 0..46 {
            let a = i as f64 * 6.2832 / 46.;
            let x = round(sin(a) * 11.);
            let z = round(cos(a) * 11.);
            if z > 8 && x.abs() < 4 || self.h(x, z, 794) < 0.12 {
                continue;
            }
            self.p.b.set(x, -1, z, cube(DIRT));
            let t = 2 + (self.h(x, z, 795) * 2.) as i32;
            for y in 0..t {
                self.p.prop(x, y, z, prop::PALISADE, 0);
            }
            self.p.prop(x, t, z, prop::PALISADE_TOP, 0);
        }
        for s in (-1..=1).step_by(2) {
            self.needle(s as f64 * 4.5, 11., 1.0, 7, -s as f64 * 2.4, 0., &[MARBLE, STEMFLESH]);
            self.p.prop(s * 3, 0, 12, prop::SPIKES, 3);
        }
        for z in -2..=2_i32 {
            for x in -2..=2_i32 {
                let d = len(x as f64, z as f64);
                if d > 1.6 && d < 2.7 {
                    self.p.b.set(x, 0, z, sh(COBBLE, S_SLAB));
                } else if d < 1.6 {
                    self.p.b.set(x, -1, z, cube(COAL));
                }
            }
        }
        self.p.prop(0, 0, 0, prop::BRAZIER, 0);
        self.p.prop(1, 0, 0, prop::LOGPILE, 1);
        self.p.prop(-1, 0, 0, prop::LOGPILE, 0);
        self.p.prop(0, 0, -1, prop::LOGPILE, 2);
        for s in (-1..=1).step_by(2) {
            for z in (-9..=-5).step_by(4) {
                for y in 0..(if z < -6 { 6 } else { 5 }) {
                    self.p.b.set(s * 4, y, z, LOG_OAK);
                }
            }
        }
        for z in -10..=-4_i32 {
            for x in -5..=5_i32 {
                let v1 = if self.h(x, z, 796) < 0.08 { AIR } else if z == -6 || z == -10 { THATCH } else { sh(THATCH, S_SLAB) };
                self.p.b.set(x, if z < -6 { 6 } else { 5 }, z, v1);
            }
        }
        for x in -3..=3_i32 {
            for z in -9..=-7_i32 {
                if self.h(x, z, 797) < 0.7 {
                    self.p.b.set(x, -1, z, THATCH);
                }
            }
        }
        self.hoard(-3, 0, -9);
        self.p.prop(3, 0, -9, prop::SACKS, 3);
        self.p.prop(3, 0, -8, prop::BARREL, 3);
        self.p.prop(5, 0, 2, prop::CAULDRON, 0);
        self.p.prop(-6, 0, 3, prop::FISHRACK, 1);
        self.p.prop(-6, 0, -1, prop::FISHRACK, 1);
        self.strew(12, 3.5, 9.5, &[prop::BONEPILE, prop::BONEPILE, prop::LOGPILE, prop::SACKS]);
        self.curve(1.2, 0.8, &BONE, &[[0., 6., -14.], [0., 11., -10.], [0., 13., -2.], [0., 12.5, 6.], [0., 11., 11.]]);
        for i in 0..6 {
            let z = -10. + i as f64 * 3.6;
            let w = 9.6 - (i as f64 - 2.5).abs() * 0.5;
            for s in (-1..=1).step_by(2) {
                self.curve(0.95, 0.6, &BONE, &[[0., 11.5 + (if i > 0 { 1. } else { 0. }), z], [s as f64 * w * 0.75, 11., z + 0.4], [s as f64 * w, 6., z + 1.], [s as f64 * w * 0.84, -1., z + 2.2]]);
            }
        }
        self.ball(0., 11., 13., 3.6, 3.0, 3.8, &BONE);
        self.curve(2.2, 1.5, &BONE, &[[0., 10., 14.], [0., 9., 17.], [0., 8.4, 19.]]);
        for s in (-1..=1).step_by(2) {
            self.ball(s as f64 * 1.8, 11.4, 16.2, 1.1, 1.2, 1.4, &[AIR]);
            self.p.b.set(s * 2, 11, 15, LAMP);
            self.curve(1.3, 0.3, &BONE, &[[(s * 3) as f64, 12.5, 12.], [(s * 7) as f64, 14., 11.], [s as f64 * 9.5, 17.5, 13.], [s as f64 * 8.6, 21., 15.]]);
            self.curve(0.5, 0.3, &BONE, &[[s as f64 * 1.2, 8., 18.5], [s as f64 * 1.3, 6.4, 18.8]]);
        }
        self.home(3, 4., 8., 0., 0., -6.);
    }
    /// A slab of the old hills, propped up long ago. Whatever sleeps under it does not like the sun.
    fn stone(&mut self) {
        self.ground(11., &[MOSS, GRASS, STONE, GRASS]);
        self.cave(9., 9., 8.5, 0.30, 3.2, 6.5, &[STONE, STONE, MOSS, COBBLE, MOSS]);
        for z in -9..=9_i32 {
            for x in -10..=10_i32 {
                for y in (2 + 1..=10).rev() {
                    if self.p.b.get(x, y, z) & 255 != 0 && self.p.b.get(x, y, z) & 255 != AIR {
                        if self.p.b.get(x, y + 1, z) == 0 {
                            self.p.b.set(x, y, z, cube(GRASS));
                            let q = self.h(x, z, 798);
                            if q < 0.45 {
                                self.p.b.set(x, y + 1, z, if q < 0.3 { TALLGRASS } else { FERN });
                            }
                        }
                        break;
                    }
                }
            }
        }
        self.p.tree(5, -4, LOG_PINE, L_PINE, 4);
        self.needle(-10., 7., 1.6, 5, 1., 0., &[STONE, MOSS]);
        self.needle(10., 6., 1.4, 4, -1., 1., &[STONE, MOSS]);
        self.hoard(0, 0, -5);
        self.p.prop(2, 0, -5, prop::BONEPILE, 0);
        self.strew(10, 2., 10., &[prop::BONEPILE, MUSHROOM, FERN, GLOWCAP]);
        self.lamp(-3, 0, -4, GLOWCAP);
        let rock = [STONE, STONE, MOSS];
        self.curve(1.7, 1.7, &rock, &[[-6., 7.4, 6.6], [-3., 8.4, 8.4], [0., 7.6, 9.], [3., 8.4, 8.4], [6., 7.4, 6.6]]);
        self.ball(0., 6.6, 10.2, 1.7, 1.9, 1.7, &[STONE, MOSS]);
        for s in (-1..=1).step_by(2) {
            self.ball(s as f64 * 3.4, 6.2, 8.6, 1.3, 1.0, 1.2, &[AIR]);
            self.p.b.set(s * 3, 6, 7, LUMINITE | PLACED);
            self.p.b.set(s * 4, 6, 7, LUMINITE | PLACED);
            self.curve(1.0, 0.3, &BONE, &[[s as f64 * 3.2, -1., 9.], [s as f64 * 3.0, 2., 9.8], [s as f64 * 2.6, 4., 10.]]);
            self.curve(2.4, 0.5, &rock, &[[(s * 8) as f64, 5., 1.], [(s * 11) as f64, 8., 1.], [(s * 14) as f64, 11.5, 0.]]);
        }
        self.p.tree(-3, -2, LOG_PINE, L_PINE, 15);
        self.p.tree(3, 1, LOG_PINE, L_PINE, 14);
        self.home(2, 3., 9., 0., 0., -1.);
    }
    /// Hedges that were a garden once. Whoever planted them forgot to draw the way out.
    fn maze(&mut self) {
        let rr: i32 = 6;
        let w = rr * 4 + 1;
        let o = w / 2;
        let mut wall = vec![vec![true; w as usize]; w as usize];
        let mut way = Vec::new();
        let mut seen = vec![vec![false; rr as usize]; rr as usize];
        way.push([rr / 2, rr - 1]);
        seen[(rr / 2) as usize][(rr - 1) as usize] = true;
        while let Some(&c) = way.last() {
            for i in 1..4 {
                for k in 1..4 {
                    wall[(c[0] * 4 + i) as usize][(c[1] * 4 + k) as usize] = false;
                }
            }
            let f = self.p.r.n(4);
            let mut n: i32 = 0;
            {
                'cell: while n < 4 {
                    'next1: {
                        let d = [[1, 0], [0, 1], [-1, 0], [0, -1]][((f + n) % 4) as usize];
                        let a = c[0] + d[0];
                        let e = c[1] + d[1];
                        if a < 0 || e < 0 || a >= rr || e >= rr || seen[a as usize][e as usize] {
                            break 'next1;
                        }
                        seen[a as usize][e as usize] = true;
                        for i in 1..4 {
                            wall[(c[0] * 4 + (if d[0] == 0 { i } else if d[0] > 0 { 4 } else { 0 })) as usize][(c[1] * 4 + (if d[1] == 0 { i } else if d[1] > 0 { 4 } else { 0 })) as usize] = false;
                        }
                        way.push([a, e]);
                        break 'cell;
                    }
                    n += 1;
                }
            }
            if n == 4 {
                way.pop();
            }
        }
        for i in 8..17 {
            for k in 8..17 {
                wall[i as usize][k as usize] = (i == 8 || i == 16 || k == 8 || k == 16) && wall[i as usize][k as usize];
            }
        }
        for i in 1..4 {
            wall[(rr / 2 * 4 + i) as usize][(w - 1) as usize] = false;
            wall[(12 + i - 2) as usize][16] = false;
        }
        for i in 0..w {
            for k in 0..w {
                let x = i - o;
                let z = k - o;
                let v2 = self.soil(x, z, &[GRASS, GRASS, PATH, MOSS]);
                self.p.b.set(x, -1, z, v2);
                if !wall[i as usize][k as usize] {
                    continue;
                }
                let t = if self.h(x, z, 799) < 0.10 { 3 } else { 4 };
                for y in 0..t {
                    let v3 = if y == 0 && self.h(x, z, 800) < 0.15 { BR_MOSSY } else if self.h(x + y, z - y, 801) < 0.10 { L_CHERRY } else { L_OAK };
                    self.p.b.set(x, y, z, v3);
                }
                if i % 4 == 0 && k % 4 == 0 {
                    self.p.b.set(x, 0, z, BR_MOSSY);
                    self.p.b.set(x, 1, z, sh(BR_STONE, S_PILLAR));
                    if (i + k) % 16 == 0 {
                        self.p.b.set(x, 4, z, BR_STONE);
                        self.p.b.set(x, 5, z, LANTERN);
                    }
                }
            }
        }
        for s in (-1..=1).step_by(2) {
            let x = rr / 2 * 4 + 2 - o + s * 2;
            for y in 0..5 {
                self.p.b.set(x, y, o, BR_STONE);
            }
            self.p.prop(x, 5, o, prop::STATUE, 3);
        }
        for s in (-1..=1).step_by(2) {
            for z in (-12..=-8).step_by(4) {
                for y in 0..7 {
                    self.p.b.set(s * 4, y, z, if y % 3 == 2 { BR_MOSSY } else { BR_STONE });
                }
            }
            self.curve(1.1, 0.3, &BONE, &[[(s * 4) as f64, 12., -10.], [(s * 8) as f64, 12.5, -10.], [s as f64 * 10.5, 15.5, -9.], [(s * 10) as f64, 19., -8.]]);
        }
        self.ball(0., 10., -10., 5., 4.2, 3.2, &[L_OAK]);
        self.ball(0., 7.6, -7., 2.8, 2.2, 2.4, &[L_OAK, L_BIRCH]);
        for s in (-1..=1).step_by(2) {
            self.p.b.set(s * 2, 11, -7, LAMP);
            self.p.b.set(s * 2, 11, -6, AIR);
            self.ball(s as f64 * 5.6, 11., -10., 1.4, 1., 1., &[L_OAK]);
            self.p.b.set(s, 7, -5, LOG_OAK);
        }
        self.p.prop(0, 5, -5, prop::CHAIN, 3);
        self.hoard(0, 0, -3);
        self.p.prop(-2, 0, -3, prop::STATUE, 3);
        self.p.prop(2, 0, -3, prop::STATUE, 3);
        self.strew(16, 2., 12., &[prop::BONEPILE, FL_WHITE, FL_RED, TALLGRASS, FERN]);
        self.home(0, 5., 11., 0., 0., 0.);
    }
    /// Somebody trusted iron. Then something came that spins it.
    fn strong(&mut self) {
        for z in -9..=9_i32 {
            for x in -9..=9_i32 {
                let e = x.abs().max(z.abs());
                let gone = self.h(x, z, 802);
                let fall = self.n(x as f64, 0., z as f64, 0.14) + (x + z) as f64 * 0.03;
                let gate = z == 9 && x.abs() < 3;
                let v1 = if e == 9 { BR_SLATE } else { self.soil(x, z, &[BR_SLATE, COBBLE, BR_SLATE]) };
                self.p.b.set(x, -1, z, v1);
                if e == 9 && !gate {
                    let rib = (x + z) % 6 == 0;
                    let t = if fall > 0.35 { 2 + (gone * 3.) as i32 } else { 8 };
                    for y in 0..t {
                        self.p.b.set(x, y, z, if rib { M_IRON } else if y == 5 && !rib && (x + z) % 3 == 0 { at(prop::BARS, if z.abs() == 9 { 3 } else { 1 }, 0) } else { BR_SLATE });
                    }
                } else if e < 9 && fall < 0.12 {
                    self.p.b.set(x, 8, z, if x % 6 == 0 || z % 6 == 0 { M_IRON } else { BR_SLATE });
                }
            }
        }
        for s in (-1..=1).step_by(2) {
            for z in (-4..=4).step_by(8) {
                for y in 0..8 {
                    self.p.b.set(s * 5, y, z, if y == 0 || y == 7 { BR_SLATE } else { M_IRON });
                }
                if self.p.b.has(s * 5, 8, z) {
                    self.p.prop(s * 4, 7, z, prop::CHAIN, 0);
                }
                self.p.prop(s * 6, 0, z, prop::WEB, 0);
            }
        }
        for y in 0..5 {
            for x in -3..=3_i32 {
                for z in -8..=-5_i32 {
                    if x.abs() == 3 || z == -5 {
                        let door = z == -5 && x.abs() < 2 && y < 3;
                        self.p.b.set(x, y, z, if door { AIR } else { at(prop::BARS, if z == -5 { 3 } else { 1 }, 0) });
                    }
                }
            }
        }
        for x in -2..=2_i32 {
            self.p.b.set(x, 0, -8, if x == 0 { AIR } else { M_GOLD });
            if x == -2 || x == 2 {
                self.p.b.set(x, 1, -8, M_GOLD);
            }
        }
        self.hoard(0, 0, -8);
        for _i in 0..22 {
            let x = self.p.r.n(17) - 8;
            let z = self.p.r.n(17) - 8;
            let y = self.p.r.n(7);
            if self.p.b.get(x, y, z) == 0 && (x.abs() > 6 || z.abs() > 6) {
                self.p.prop(x, y, z, prop::WEB, 0);
            }
        }
        self.lamp(-8, 3, 8, LANTERN);
        self.strew(14, 3., 8., &[prop::CRATE, prop::BARREL, prop::WEB, prop::BONEPILE, prop::CHAIN]);
        let iron = [M_IRON, M_IRON, BR_SLATE];
        self.ball(0., 12.4, -4., 3.6, 2.8, 5., &iron);
        self.ball(0., 11.6, 3., 2.4, 2., 2.4, &iron);
        for s in (-1..=1).step_by(2) {
            for i in 0..4 {
                let z = 4. - i as f64 * 2.8;
                let far = 7.5 - (i * 5) as f64;
                self.curve(0.9, 0.45, &iron, &[[(s * 2) as f64, 12., z], [(s * 7) as f64, 17.5, (z + far) * 0.5], [(s * 11) as f64, 9., far], [s as f64 * 12.5, -1., far * 1.2]]);
            }
            self.p.b.set(s, 12, 5, RUBY | PLACED);
            self.p.b.set(s * 2, 11, 5, RUBY | PLACED);
            self.curve(0.6, 0.3, &BONE, &[[s as f64, 10.6, 5.], [s as f64 * 1.2, 8.8, 5.6]]);
        }
        self.home(3, 3., 7., 0., 0., -2.);
    }
    /// Sand that was looked at for too long. So were its visitors.
    fn hollow(&mut self) {
        self.ground(12., &[SAND, SAND, SAND]);
        self.cave(9.5, 8., 8.5, 0.22, 3.4, 6., &[SAND, ICE, ICE, REDROCK, CRYSTAL_CYAN]);
        for i in 0..9 {
            let a = i as f64 * 0.698 + 0.35;
            let d = 10.5 + self.p.r.next() * 2.;
            if cos(a) > 0.75 {
                continue;
            }
            let v1 = 0.8 + self.p.r.next();
            let v2 = 3 + self.p.r.n(5);
            self.needle(sin(a) * d, cos(a) * d, v1, v2, sin(a) * 2., cos(a) * 2., &[ICE, CRYSTAL_CYAN, ICE]);
        }
        for q in [[-4., 5.], [4., 6.], [-6., 9.], [6., 10.], [-3., -3.], [4., -2.], [(0 - 5) as f64, 1.]] {
            if self.p.b.get(q[0] as i32, 0, q[1] as i32) == 0 || self.p.b.get(q[0] as i32, 0, q[1] as i32) == AIR {
                let q3 = self.p.r.n(4);
                self.p.prop(q[0] as i32, 0, q[1] as i32, prop::STATUE, q3);
            }
        }
        self.lamp(5, 0, -4, CRYSTAL_CYAN | PLACED);
        self.lamp(-5, 0, -5, CRYSTAL_CYAN | PLACED);
        self.lamp(-5, 1, -5, CRYSTAL_CYAN | PLACED);
        self.hoard(0, 0, -6);
        self.strew(8, 3., 11., &[prop::BONEPILE, DEADBUSH, prop::VASES]);
        let skin = [ICE, CRYSTAL_CYAN, ICE];
        self.curve(1.9, 1.7, &skin, &[[10., -2., 10.], [13., 3., 1.], [8., 9., -8.], [-4., 11., -9.], [-11., 8., -1.], [-9.5, 9., 7.], [-3., 14., 9.], [0., 14.6, 10.]]);
        self.curve(0.4, 1.7, &skin, &[[4., -1., 13.5], [8., 0., 13.], [10., -1., 10.]]);
        self.ball(0., 14.6, 12., 2.8, 2.0, 3.6, &skin);
        for s in (-1..=1).step_by(2) {
            self.p.b.set(s * 2, 15, 14, CRYSTAL_PINK | PLACED);
            self.curve(0.5, 0.3, &BONE, &[[s as f64, 13., 15.], [s as f64, 11., 15.4]]);
        }
        self.home(3, 3., 10., 0., 0., -2.);
    }
    /// Warm water, slow bubbles, and one very large opinion in the middle.
    fn mire(&mut self) {
        self.ground(13., &[MOSS, GRASS, CLAY, MOSS]);
        self.pool(0., 0., 10., 9.5, 2, CLAY);
        self.heap(0., 0., 4.2, 1.0, &[MOSS, GRASS]);
        for z in -4..=4_i32 {
            for x in -4..=4_i32 {
                if len(x as f64, z as f64) < 4.2 {
                    self.p.b.set(x, -1, z, cube(MOSS));
                    self.p.b.set(x, -2, z, cube(CLAY));
                    self.p.b.set(x, -3, z, cube(CLAY));
                    self.p.b.set(x, 0, z, AIR);
                }
            }
        }
        for z in 4..=11 {
            for x in -1..=1_i32 {
                let v1 = if self.h(x, z, 803) < 0.16 { WATER } else { P_OAK };
                self.p.b.set(x, -1, z, v1);
                self.p.b.set(x, -2, z, cube(CLAY));
            }
        }
        for q in [[-3., -3., 7., 3.6], [-9., -8., 6., 3.4], [10., -6., 8., 4.0], [9., 8., 4., 2.6]] {
            let xx = q[0] as i32;
            let zz = q[1] as i32;
            let t = q[2] as i32;
            for y in -1..t {
                self.p.b.set(xx, y, zz, cube(STEMFLESH));
            }
            for y in 0..3 {
                for z in -5..=5_i32 {
                    for x in -5..=5_i32 {
                        let d = ((x * x + z * z) as f64 + (y * y) as f64 * 3.2).sqrt();
                        if d < q[3] && (y == 0 || d > q[3] - 1.5) {
                            let v2 = cube(if self.h(xx + x, zz + z + y, 804) < 0.13 { STEMFLESH } else { CAPFLESH });
                            self.p.b.set(xx + x, t + y, zz + z, v2);
                        }
                    }
                }
            }
            self.p.b.set(xx + 1, t - 1, zz, BIGGLOW);
        }
        for _i in 0..80 {
            let x = self.p.r.n(23) - 11;
            let z = self.p.r.n(23) - 11;
            if self.p.b.get(x, -1, z) & 255 != WATER || x.abs() < 2 && z > 0 {
                continue;
            }
            self.p.b.set(x, 0, z, if self.p.r.next() < 0.6 { LILY } else { REED });
        }
        self.hoard(-1, 0, -2);
        self.lamp(2, 0, -2, GLOWCAP);
        self.strew(22, 10.5, 13., &[REED, REED, GLOWCAP, MUSHROOM, FERN, prop::BONEPILE]);
        {
            let xx: i32 = -10;
            let zz: i32 = -9;
            self.curve(2.0, 1.3, &[STEMFLESH], &[[xx as f64, -1., zz as f64], [(xx + 1) as f64, 7., zz as f64], [xx as f64 + 0.5, 15., (zz + 1) as f64]]);
            for y in 0..5 {
                for z in -9..=9_i32 {
                    for x in -9..=9_i32 {
                        let d = ((x * x + z * z) as f64 + (y * y) as f64 * 3.4).sqrt();
                        if d < 8.4 && (y == 0 && d > 2. || d > 6.6) {
                            let v3 = cube(if self.h(xx + x, zz + z + y, 804) < 0.13 { STEMFLESH } else { CAPFLESH });
                            self.p.b.set(xx + x, 14 + y, zz + z, v3);
                        }
                    }
                }
            }
            for i in 0..7 {
                self.p.b.set(xx + (cos(i as f64) * 5.) as i32, 13, zz + (sin(i as f64) * 5.) as i32, BIGGLOW);
            }
        }
        self.ball(3., 2.6, -12., 5., 4.2, 3.6, &[STONE, MOSS]);
        self.ball(3., 1., -10., 5.6, 2., 3., &[MOSS, STONE]);
        for s in (-1..=1).step_by(2) {
            self.ball((3 + s * 3) as f64, 7., -11., 1.8, 1.7, 1.6, &[STONE, MOSS]);
            self.p.b.set(3 + s * 3, 7, -9, LUMINITE | PLACED);
        }
        for x in 0..=6 {
            self.p.b.set(x, 4 - (if x == 0 || x == 6 { 0 } else { 1 }), -8, AIR);
        }
        self.home(4, 10.5, 12.5, 0., 0., 1.);
    }
    /// A king is buried here, with everything he could not do without. The boar came later and stayed.
    fn mound(&mut self) {
        self.ground(13., &[GRASS, GRASS, DIRT, GRASS]);
        self.cave(9.5, 8., 9.5, 0.34, 3., 6., &[DIRT, DIRT, GRASS, STONE]);
        for z in -11..=11_i32 {
            for x in -11..=11_i32 {
                for y in (0..=9).rev() {
                    let v = self.p.b.get(x, y, z) & 255;
                    if v == 0 || v == AIR {
                        continue;
                    }
                    if self.p.b.get(x, y + 1, z) == 0 {
                        self.p.b.set(x, y, z, cube(GRASS));
                        let q = self.h(x, z, 805);
                        if q < 0.5 {
                            self.p.b.set(x, y + 1, z, if q < 0.36 { TALLGRASS } else if q < 0.43 { HEATHER } else { FL_WHITE });
                        }
                    }
                    break;
                }
            }
        }
        for s in (-1..=1).step_by(2) {
            for z in (5..=9).step_by(2) {
                self.p.b.set(s * 3, -1, z, BR_STONE);
                for y in 0..6 {
                    self.p.b.set(s * 3, y, z, BR_MOSSY);
                }
            }
        }
        for x in -3..=3_i32 {
            for z in 5..=9 {
                self.p.b.set(x, 6, z, if z % 2 == 1 { BR_STONE } else { BR_MOSSY });
            }
        }
        for i in 0..12 {
            let a = i as f64 * 0.5236 + 0.26;
            if cos(a) > 0.9 {
                continue;
            }
            let x = round(sin(a) * 13.);
            let z = round(cos(a) * 13.);
            let t = 3 + self.p.r.n(3);
            self.p.b.set(x, -1, z, cube(STONE));
            for y in 0..t {
                let v1 = if y == 2 && i % 3 == 0 { RUNESTONE } else { cube(if self.h(x, z + y, 806) < 0.4 { MOSS } else { STONE }) };
                self.p.b.set(x, y, z, v1);
            }
        }
        self.p.prop(0, 0, -5, prop::COFFIN, 3);
        self.hoard(2, 0, -5);
        self.p.prop(-2, 0, -5, prop::VASES, 3);
        self.p.prop(-3, 0, -3, prop::CANDLES, 0);
        self.p.prop(3, 0, -3, prop::CANDLES, 0);
        self.strew(8, 2., 6., &[prop::BONEPILE, prop::VASES]);
        self.strew(18, 10., 13., &[HEATHER, TALLGRASS, FL_YELLOW, FERN]);
        for y in 5..24 {
            for x in -1..=1_i32 {
                if y > 6 || x == 0 {
                    self.p.b.set(x, y, -3, if x == 0 { BR_SLATE } else { M_IRON });
                }
            }
        }
        for x in -5..=5_i32 {
            self.p.b.set(x, 24 + (if x.abs() == 5 { 1 } else { 0 }), -3, M_GOLD);
            if x.abs() < 2 {
                self.p.b.set(x, 24, -4, M_GOLD);
                self.p.b.set(x, 24, -2, M_GOLD);
            }
        }
        for y in 25..29 {
            self.p.b.set(0, y, -3, if y % 2 == 0 { LOG_OAK } else { WOOL_RED });
        }
        self.ball(0., 30., -3., 1.3, 1.3, 1.3, &[M_GOLD]);
        self.p.b.set(0, 30, -2, RUBY | PLACED);
        self.p.prop(1, 20, -2, prop::IVY, 3);
        self.p.prop(-1, 15, -2, prop::IVY, 3);
        self.p.prop(0, 11, -2, prop::IVY, 3);
        self.home(3, 10., 12., 0., 0., 0.);
    }
    /// Six roots, older than the wood around them, hold hands. The seventh one walks.
    fn grove(&mut self) {
        self.ground(13.5, &[MOSS, GRASS, MOSS, GRASS]);
        for i in 0..6 {
            let a = i as f64 * 1.0472 + 0.5236;
            let c = a + 2.3;
            let v1 = 10. + self.p.r.next() * 2.;
            self.arch(sin(a) * 12., cos(a) * 12., sin(c) * 11., cos(c) * 11., v1, 1.7, 0.8, &[ANCIENTWOOD, ANCIENTWOOD, MOSS]);
        }
        for _i in 0..90 {
            let a = self.p.r.next() * 6.2832;
            let d = self.p.r.next() * 11.;
            let x = round(sin(a) * d);
            let z = round(cos(a) * d);
            for y in (4 + 1..=13).rev() {
                if self.p.b.get(x, y, z) & 255 == ANCIENTWOOD {
                    if self.p.b.get(x, y - 1, z) == 0 {
                        self.p.b.set(x, y - 1, z, if self.p.r.next() < 0.35 { GLOWFRUIT } else { L_ANCIENT });
                    }
                    if self.p.b.get(x, y + 1, z) == 0 {
                        self.p.b.set(x, y + 1, z, L_ANCIENT);
                    }
                    break;
                }
            }
        }
        self.heap(0., -8., 3.2, 2.2, &[MOSS, STONE, LUMINITE]);
        self.hoard(0, 0, -5);
        self.lamp(-3, 0, -5, LUMINITE | PLACED);
        self.lamp(4, 0, -6, LUMINITE | PLACED);
        self.strew(46, 2., 13., &[FERN, FERN, GLOWCAP, FL_BLUE, TALLGRASS, SAPLING, MUSHROOM]);
        let bark = [ANCIENTWOOD, ANCIENTWOOD, MOSS];
        self.curve(3.2, 1.6, &bark, &[[0., 9.5, 0.], [0.6, 14., 0.], [-0.4, 20., 0.5]]);
        for i in 0..5 {
            let a = i as f64 * 1.2566 + 0.4;
            let xx = sin(a) * 7.5;
            let zz = cos(a) * 7.5;
            self.curve(1.2, 0.4, &bark, &[[0., (15 + i % 2 * 2) as f64, 0.], [xx * 0.6, 18., zz * 0.6], [xx, (19 + i % 3) as f64, zz]]);
            self.ball(xx, (20 + i % 3) as f64, zz, 4.4, 2.8, 4.4, &[L_ANCIENT]);
            self.p.b.set(xx as i32, 17, zz as i32, GLOWFRUIT);
        }
        self.ball(0., 23.5, 0., 6., 3.6, 6., &[L_ANCIENT]);
        self.home(4, 5., 11., 0., 0., -1.);
    }
    /// The road is long gone. The toll is not.
    fn toll(&mut self) {
        self.ground(12., &[GRASS, PATH, GRASS]);
        for x in -13..=13_i32 {
            for z in -5..=5_i32 {
                let e = z.abs() as f64 + self.n(x as f64, 0., 3., 0.3) * 1.2;
                if x.abs() > 12 && e > 3. {
                    continue;
                }
                if e < 4.4 && x.abs() < 13 {
                    for y in 1..=2 {
                        self.p.b.set(x, -y, z, WATER);
                    }
                    self.p.b.set(x, -3, z, cube(CLAY));
                } else {
                    self.p.b.set(x, -1, z, cube(COBBLE));
                }
            }
        }
        for z in -9..=9_i32 {
            let up = round((0.0_f64).max(2.4 - pow(z as f64 / 8.0, 2.) * 2.6));
            for x in -3..=3_i32 {
                let rail = x.abs() == 3;
                for y in (if z.abs() > 4 { -1 } else { (-1_i32).max(up - 1) })..up {
                    let v1 = if y == up - 1 { if self.h(x, z, 807) < 0.2 { BR_MOSSY } else { COBBLE } } else { BR_STONE };
                    self.p.b.set(x, y, z, v1);
                }
                if up == 0 {
                    self.p.b.set(x, -1, z, COBBLE);
                }
                if rail {
                    self.p.b.set(x, up, z, BR_STONE);
                }
                if rail && z % 4 == 0 {
                    self.p.b.set(x, up + 1, z, if z % 8 == 0 { LANTERN } else { sh(BR_STONE, S_SLAB) });
                }
            }
        }
        for s in (-1..=1).step_by(2) {
            for z in -1..=1_i32 {
                for y in 0..9 {
                    for k in 4..=5 {
                        self.p.b.set(s * k, if y - 3 < -2 { -2 } else { y }, z, if y == 8 && z == 0 { sh(BR_SLATE, S_SLAB) } else { BR_STONE });
                    }
                }
            }
        }
        for s in (-1..=1).step_by(2) {
            for k in 4..=5 {
                for z in -1..=1_i32 {
                    self.p.b.set(s * k, -1, z, BR_STONE);
                    self.p.b.set(s * k, -2, z, BR_STONE);
                    self.p.b.set(s * k, -3, z, BR_STONE);
                }
            }
        }
        for x in -4..=4_i32 {
            for z in -1..=1_i32 {
                self.p.b.set(x, 8, z, BR_MOSSY);
                self.p.b.set(x, 9, z, sh(BR_SLATE, if z == 0 { S_CUBE } else if z < 0 { S_SLOPE + 2 } else { S_SLOPE + 3 }));
            }
        }
        for x in (-2..=2).step_by(2) {
            self.p.prop(x, 7, 0, prop::CHAIN, 3);
        }
        self.p.prop(0, 6, 0, prop::BELL, 3);
        self.hoard(6, 0, -8);
        self.p.prop(5, 0, -8, prop::MAPTABLE, 3);
        self.p.prop(7, 0, -8, prop::SACKS, 3);
        self.p.dyed(-5, 0, 8, prop::SIGN, 3, 6);
        self.p.prop(5, 0, 9, prop::LAMPPOST, 3);
        self.p.prop(-5, 0, -8, prop::LAMPPOST, 3);
        self.strew(16, 7., 12., &[prop::BONEPILE, TALLGRASS, FL_YELLOW, prop::CRATE, FERN]);
        for s in (-1..=1).step_by(2) {
            let xx = s as f64 * 9.5;
            let st = [BR_STONE, BR_STONE, BR_MOSSY];
            for k in (-1..=1).step_by(2) {
                self.curve(1.3, 1.5, &st, &[[xx + k as f64 * 1.4, -3., 0.], [xx + k as f64 * 1.3, 3., 0.], [xx + k as f64, 8., 0.]]);
            }
            self.ball(xx, 11., 0., 3., 3.6, 2., &st);
            self.ball(xx - (s * 3) as f64, 13.6, 0., 1.7, 1.5, 1.6, &[BR_SLATE]);
            self.ball(xx + (s * 3) as f64, 13.6, 0., 1.7, 1.5, 1.6, &[BR_SLATE]);
            self.ball(xx, 16.8, 0., 1.8, 2.3, 1.8, &[BR_SLATE]);
            self.p.b.set(xx.floor() as i32, 17, 2, LUMINITE | PLACED);
            self.p.b.set(xx.ceil() as i32, 17, 2, LUMINITE | PLACED);
            self.curve(1.0, 0.9, &st, &[[xx - (s * 3) as f64, 13., 0.], [xx - (s * 4) as f64, 10.5, 2.], [xx - s as f64 * 3.4, 12., 4.]]);
            self.curve(1.0, 0.9, &st, &[[xx + (s * 3) as f64, 13., 0.], [xx + (s * 4) as f64, 9., 1.], [xx + s as f64 * 3.6, 6., 2.]]);
            self.curve(0.9, 0.4, &[M_IRON], &[[xx - (s * 2) as f64, 9., 4.], [xx - (s * 7) as f64, 15., 4.], [xx - (s * 13) as f64, 22., 4.]]);
            self.curve(0.6, 0.5, &[M_GOLD], &[[xx - (s * 5) as f64, 10.4, 4.], [xx - s as f64 * 2.6, 13., 4.]]);
        }
        self.home(3, 7., 11., 0., 2.2, -2.);
    }
    /// The lamps are lit every evening. Nobody has seen by whom.
    fn tomb(&mut self) {
        self.ground(13., &[GRASS, PATH, GRASS, MOSS]);
        for z in -11..=6_i32 {
            for x in -8..=8_i32 {
                let e = x.abs().max(if (z as f64 + 2.5).abs() - 0.5 > 8. { 8 } else { 0 });
                self.p.b.set(x, -1, z, BR_SLATE);
                self.p.b.set(x, 0, z, if x + z & 1 == 0 { MARBLE } else { BR_SLATE });
                let wall = x.abs() == 7 && z > -11 && z < 3 || z == -10 && x.abs() < 8 || z == 2 && x.abs() < 8 && x.abs() > 2;
                if wall {
                    for y in 1..8 {
                        self.p.b.set(x, y, z, if y > 2 && y < 6 && (if x.abs() == 7 { z % 4 == 0 } else { x % 4 == 0 && x != 0 }) { sh(GLASS, if x.abs() == 7 { S_PANEL_Z } else { S_PANEL_X }) } else if y == 7 { RUNESTONE } else { BR_SLATE });
                    }
                }
                if e < 8 && x.abs() < 7 && z > -10 && z < 2 {
                    for y in 1..8 {
                        self.p.b.set(x, y, z, AIR);
                    }
                }
            }
        }
        for x in -2..=2_i32 {
            for y in 5..8 {
                self.p.b.set(x, y, 2, if y == 5 && x.abs() < 2 { AIR } else { BR_SLATE });
            }
            self.p.b.set(x, -1, 7, BR_SLATE);
            self.p.b.set(x, 0, 7, sh(MARBLE, S_STAIR + 3));
        }
        for s in (-1..=1).step_by(2) {
            for k in 0..2 {
                let x = s * (4 + k * 3);
                for y in 1..8 {
                    self.p.b.set(x, y, 5, sh(MARBLE, if y == 1 || y == 7 { S_CUBE } else { S_PILLAR }));
                }
            }
        }
        self.p.b.hip(self.p.f, [-8, 8, -11, 6], 8, ROOF_BLUE, false);
        for z in -9..=1_i32 {
            for x in -6..=6_i32 {
                if self.p.b.get(x, 8, z) != 0 && self.p.b.get(x, 8, z) & 255 == AIR && z % 4 == 0 && x == 0 {
                    self.p.prop(x, 8, z, prop::CHAIN, 0);
                }
            }
        }
        self.p.prop(0, 1, -8, home::BONE_ALTAR, 3);
        self.hoard(3, 1, -9);
        for s in (-1..=1).step_by(2) {
            for z in (-8..=-1).step_by(3) {
                if z < -7 && s > 0 {
                    continue;
                }
                self.p.prop(s * 5, 1, z, prop::COFFIN, if s > 0 { 0 } else { 1 });
                self.p.prop(s * 6, 1, z + 1, prop::CANDLES, 0);
            }
        }
        for x in -5..=-3_i32 {
            self.p.b.set(x, 1, -9, SHELF);
            self.p.b.set(x, 2, -9, SHELF);
        }
        self.p.prop(-2, 1, -7, prop::LECTERN, 3);
        self.p.dyed(0, 1, -3, prop::RUG, 3, 5);
        self.p.dyed(0, 1, 0, prop::RUG, 3, 5);
        self.lamp(-6, 1, 1, LAMP);
        self.lamp(6, 1, 1, LAMP);
        for s in (-1..=1).step_by(2) {
            self.p.prop(s * 4, 0, 9, prop::LAMPPOST, 3);
            self.p.prop(s * 3, 0, 11, prop::STATUE, 3);
        }
        self.strew(16, 9.5, 13., &[HEATHER, TALLGRASS, FERN, prop::VASES, MOONBLOOM]);
        let robe = [BR_SLATE, BR_SLATE, RUNESTONE];
        self.curve(4.6, 2.9, &robe, &[[0., -1., -15.], [0., 9., -15.5], [0., 19., -15.]]);
        self.ball(0., 19., -15., 4.2, 2.6, 3., &[BR_SLATE]);
        self.ball(0., 23., -14.5, 2.9, 3.4, 2.9, &[BR_SLATE]);
        self.ball(0., 22.6, -12.4, 1.7, 2.0, 1.5, &[AIR]);
        self.p.b.set(-1, 23, -13, LUMINITE | PLACED);
        self.p.b.set(1, 23, -13, LUMINITE | PLACED);
        for s in (-1..=1).step_by(2) {
            self.curve(1.7, 1.0, &robe, &[[s as f64 * 3.6, 19., -14.5], [(s * 5) as f64, 18.5, -10.], [s as f64 * 1.6, 20.4, -6.5]]);
        }
        self.ball(0., 21.6, -6., 1.7, 1.7, 1.7, &[GLASS]);
        self.p.b.set(0, 22, -6, LAMP);
        self.p.b.set(0, 21, -6, LAMP);
        self.p.b.set(0, 24, -6, M_GOLD);
        self.p.b.set(0, 23, -6, M_GOLD);
        self.home(3, 9., 12., 0., 1., -5.);
    }
    /// They built it around a spring, and then the spring had other plans.
    fn cloister(&mut self) {
        for z in -13..=13_i32 {
            for x in -13..=13_i32 {
                let e = x.abs().max(z.abs());
                if e == 13 && self.h(x, z, 808) < 0.3 {
                    continue;
                }
                let v1 = self.soil(x, z, &[BR_STONE, BR_MOSSY, MOSS, COBBLE]);
                self.p.b.set(x, -1, z, v1);
                if e < 9 {
                    let k = if e < 7 { 3 } else { 1 };
                    let step = z > 6 && x.abs() < 3;
                    for y in 1..=k {
                        self.p.b.set(x, -y, z, if step { BR_MOSSY } else { WATER });
                    }
                    if step {
                        self.p.b.set(x, -1, z, if z == 8 { sh(BR_MOSSY, S_SLAB) } else { WATER });
                    }
                    let v2 = self.of(x, 5, z, &[BR_MOSSY, CLAY, COBBLE]);
                    self.p.b.set(x, -k - 1, z, v2);
                }
            }
        }
        for i in (-10..=9_i32).step_by(4) {
            for s in 0..4 {
                if s == 0 && i.abs() < 3 {
                    continue;
                }
                let x = if s == 0 || s == 1 { i } else if s == 2 { -11 } else { 10 };
                let z = if s == 0 { 10 } else if s == 1 { -11 } else { i };
                let whole = self.h(x, z, 809) < 0.55;
                let v3 = if whole { 7 } else { 2 + (self.h(x, z, 810) * 4.) as i32 };
                self.column(x, z, v3, whole, BR_STONE, BR_MOSSY);
                if whole {
                    self.p.prop(x, 4, z + (if s == 1 { 2 } else { 0 }), prop::IVY, 3);
                    let next = self.h(if s < 2 { x + 4 } else { x }, if s < 2 { z } else { z + 4 }, 809) < 0.55;
                    if next && i < 9 {
                        for k in 2..4 {
                            for q in 0..2 {
                                self.p.b.set(if s < 2 { x + k } else { x + q }, 6, if s < 2 { z + q } else { z + k }, BR_MOSSY);
                            }
                        }
                    }
                }
            }
        }
        for z in -3..=3_i32 {
            for x in -3..=3_i32 {
                let cut = x.abs() + z.abs() > 4;
                if cut {
                    continue;
                }
                for y in -4..0_i32 {
                    self.p.b.set(x, y, z, if y == -1 { BR_MOSSY } else { BR_STONE });
                }
            }
        }
        self.hoard(0, 0, -2);
        self.p.prop(-2, 0, -1, prop::STATUE, 3);
        self.lamp(2, 0, -1, GLOWCAP);
        for _i in 0..40 {
            let x = self.p.r.n(17) - 8;
            let z = self.p.r.n(17) - 8;
            if self.p.b.get(x, -1, z) & 255 == WATER && self.p.b.get(x, 0, z) == 0 {
                self.p.b.set(x, 0, z, LILY);
            }
        }
        self.strew(26, 10., 13., &[FERN, MOSS, GLOWCAP, prop::BONEPILE, TALLGRASS, REED]);
        let scale = [ROOF_TEAL, BR_MOSSY, ROOF_TEAL];
        let neck = [[[0., -3., -7.], [0., 6., -10.], [0., 13., -9.], [0., 15.5, -4.]], [[-6., -3., -5.], [-8., 5., -7.], [-7., 10., -4.], [-4., 10.5, 0.]], [[6., -3., -5.], [8., 6., -6.], [7.5, 11., -3.], [4., 11.5, 1.]]];
        for i in 0..3 {
            let q = neck[i as usize];
            let e = q[3];
            self.curve(2.0, 1.3, &scale, &q);
            self.ball(e[0], e[1], e[2] + 1.4, 2.0, 1.6, 2.8, &scale);
            self.curve(0.8, 0.5, &scale, &[[e[0], e[1] - 1.8, e[2] + 1.], [e[0], e[1] - 2.8, e[2] + 3.6]]);
            for s in (-1..=1).step_by(2) {
                self.p.b.set(round(e[0]) + s * 2, e[1] as i32 + 1, round(e[2]) + 2, LUMINITE | PLACED);
                self.curve(0.5, 0.3, &BONE, &[[e[0] + s as f64, e[1] + 1.4, e[2]], [e[0] + s as f64 * 1.6, e[1] + 3.6, e[2] - 1.6]]);
                self.p.b.set(round(e[0]) + s, e[1] as i32 - 1, round(e[2]) + 4, MARBLE);
            }
        }
        self.home(3, 10., 12.5, 0., 0., 1.);
    }
    /// A seat with a view, for somebody with wings and no manners.
    fn crag(&mut self) {
        let a = if self.p.site.bio == 4 { SAND } else { REDROCK };
        let c = if self.p.site.bio == 5 { STONE } else { REDROCK };
        self.ground(12.5, &[c, DIRT, a, c]);
        self.cave(9., 10., 8., 0.36, 3.6, 6.5, &[c, c, a, SLATE]);
        self.needle(-8., -5., 3.0, 15, 1.5, 2., &[c, c, SLATE]);
        self.needle(7., -7., 3.4, 18, -2., 2.5, &[c, a, c]);
        self.needle(10., 2., 2.0, 9, -1., 0., &[c, a]);
        self.needle(-11., 5., 1.6, 6, 1., 0., &[c, a]);
        self.needle(0., -9., 3.2, 13, 0., 1., &[c, SLATE, c]);
        self.hoard(0, 0, -5);
        self.lamp(3, 0, -4, at(prop::BRAZIER, 0, 0));
        self.strew(18, 2., 12., &[prop::BONEPILE, prop::BONEPILE, DEADBUSH, prop::SACKS]);
        let seg = [[SLATE], [c]];
        let tail = [[0., 8., -11.], [0., 17., -13.], [0., 24., -9.], [0., 26., -2.], [0., 22., 4.]];
        self.curve(2.0, 1.1, &seg[0], &tail);
        for i in 0..9 {
            let mut t = i as f64 / 8.0 * 4.;
            let k = (3_i32).min(t as i32);
            t -= k as f64;
            self.ball(0., tail[k as usize][1] + (tail[(k + 1) as usize][1] - tail[k as usize][1]) * t, tail[k as usize][2] + (tail[(k + 1) as usize][2] - tail[k as usize][2]) * t, 2.7 - i as f64 * 0.12, 1.7, 1.7, &[c]);
        }
        self.ball(0., 20.5, 5., 2.2, 2.4, 2.2, &[c]);
        self.curve(1.1, 0.2, &BONE, &[[0., 18.6, 5.6], [0., 16., 6.4], [0., 13.4, 5.]]);
        self.home(3, 8., 12., 0., 0., -1.);
    }
    /// It rang for weddings. Now it rings when something lands on it.
    fn belfry(&mut self) {
        self.ground(11.5, &[GRASS, COBBLE, GRASS, PATH]);
        let rr: i32 = 5;
        let z0: i32 = -4;
        for y in -1..24_i32 {
            for z in -rr..=rr {
                for x in -rr..=rr {
                    let e = x.abs().max(z.abs());
                    let cor = x.abs() == rr && z.abs() == rr;
                    let top = 23. - (0.0_f64).max(self.n(x as f64, 2., z as f64, 0.22) * 9. + (x - z) as f64 * 0.55);
                    if y as f64 > top {
                        continue;
                    }
                    if y == -1 {
                        self.p.b.set(x, y, z + z0, BR_STONE);
                        continue;
                    }
                    let lvl = y == 7 || y == 14 || y == 20;
                    if e == rr {
                        let gate = z == rr && x.abs() < 3 && y < 5 - x.abs() / 2;
                        let win = y % 7 > 2 && y % 7 < 5 && (x == 0 || z == 0) && y > 6 && y < 14;
                        let open = y > 15 && y < 20 && x.abs() < 4 && z.abs() < 4 || y > 15 && y < 20 && (x.abs() < 3 || z.abs() < 3);
                        if gate || win || open {
                            self.p.b.set(x, y, z + z0, AIR);
                            continue;
                        }
                        let v1 = if cor { BR_SLATE } else if lvl { sh(BR_SLATE, S_CUBE) } else if self.h(x * 7 + y, z * 5 - y, 811) < 0.14 { BR_MOSSY } else { BR_STONE };
                        self.p.b.set(x, y, z + z0, v1);
                    } else {
                        let v2 = if lvl && !(x == -4 && z == -4) && self.h(x + y, z, 812) > 0.10 { P_OAK } else { AIR };
                        self.p.b.set(x, y, z + z0, v2);
                    }
                }
            }
        }
        for y in 0..21 {
            self.p.b.set(-4, y, z0 - 4, LADDER | 1 << 8);
        }
        for x in -4..=4_i32 {
            self.p.b.set(x, 19, z0, LOG_OAK);
        }
        self.p.prop(0, 18, z0, prop::BELL, 3);
        self.p.prop(1, 18, z0, prop::CHAIN, 3);
        for z in 1..=4 {
            for x in 1..=4 {
                if self.h(x, z, 813) < 0.7 {
                    self.p.b.set(x, 15, z0 + z, sh(THATCH, S_SLAB));
                }
            }
        }
        self.hoard(3, 15, z0 - 3);
        self.p.b.set(3, 14, z0 - 3, P_OAK);
        self.p.prop(2, 0, z0 - 3, prop::HAY, 0);
        self.p.prop(-3, 0, z0 + 3, prop::BARREL, 0);
        self.heap(6.5, 4., 2.6, 1.8, &[BR_STONE, COBBLE, BR_MOSSY]);
        self.heap(-7., 2., 2.0, 1.4, &[COBBLE, BR_STONE]);
        self.strew(18, 6., 11., &[prop::BONEPILE, COBBLE, TALLGRASS, FERN, FL_YELLOW]);
        for s in (-1..=1).step_by(2) {
            self.curve(1.1, 0.9, &[BR_STONE, BR_MOSSY], &[[s as f64 * 10.5, -1., -4.], [s as f64 * 9.5, 6., -4.], [(s * 5) as f64, 12., -4.]]);
            self.curve(1.4, 0.5, &[BR_SLATE], &[[(s * 5) as f64, 16., -7.], [(s * 10) as f64, 24., -9.], [(s * 15) as f64, 22., -9.]]);
            for k in 1..4 {
                self.curve(0.6, 0.3, &[BR_SLATE], &[[s as f64 * (6. + k as f64 * 2.2), 18. + k as f64 * 1.6, -8.4], [s as f64 * (6. + k as f64 * 2.6), (14 + k) as f64, -9.], [s as f64 * (5.6 + k as f64 * 2.8), 11. + k as f64 * 1.5, -9.]]);
            }
        }
        for y in 0..5 {
            for z in -4..=4_i32 {
                for x in -4..=4_i32 {
                    let w = 3.7 - y as f64 * 0.35 - (if y == 4 { 0.8 } else { 0. });
                    let d = len(x as f64, z as f64);
                    if d < w && (d > w - 1.2 || y == 4) && !(x < -1 && z > 0 && y < 3) {
                        let v3 = if self.h(x, z + y, 831) < 0.2 { M_COPPER } else { M_GOLD };
                        self.p.b.set(7 + x, y, 5 + z, v3);
                    }
                }
            }
        }
        self.p.b.set(7, 5, 5, M_GOLD);
        self.home(3, 7., 10.5, 0., 0., 5.);
    }
    /// The hut has legs. It has not used them for a while.
    fn briar(&mut self) {
        self.ground(12., &[MOSS, GRASS, DIRT, MOSS]);
        let z0: i32 = -4;
        for s in (-1..=1).step_by(2) {
            for k in (-1..=1).step_by(2) {
                self.arch((s * 6) as f64, (z0 + k * 5) as f64, s as f64 * 1.0, z0 as f64 + k as f64 * 1.0, 5., 1.1, 0.8, &[ANCIENTWOOD, LOG_OAK, MOSS]);
            }
        }
        for z in -4..=4_i32 {
            for x in -4..=4_i32 {
                self.p.b.set(x, 5, z + z0, P_OAK);
                let e = x.abs() == 4 || z.abs() == 4;
                let cor = x.abs() == 4 && z.abs() == 4;
                for y in 6..10 {
                    let v1 = if e { if cor { LOG_OAK } else if z == 4 && x.abs() < 2 && y < 9 { AIR } else if y == 7 && (x == 0 || z == 0) { sh(GLASS, if x.abs() == 4 { S_PANEL_Z } else { S_PANEL_X }) } else if self.h(x + y, z, 814) < 0.4 { P_OAK } else { TIMBER } } else { AIR };
                    self.p.b.set(x, y, z + z0, v1);
                }
            }
        }
        for y in 0..15 {
            let w = if y == 0 { 7.2 } else { 5.6 * pow(1. - y as f64 / 15.0, 0.85) + 0.3 };
            let lean = pow(y as f64 / 15.0, 2.) * 5.;
            for z in -8..=8_i32 {
                for x in -8..=12_i32 {
                    let d = len(x as f64 - lean, z as f64);
                    if d < w && (d > w - 1.6 || y == 0 && d > 3.) {
                        let v2 = if y == 2 { WOOL_GOLD } else if self.h(x + y, z, 832) < 0.22 { THATCH } else { ROOF_BLUE };
                        self.p.b.set(x, 10 + y, z + z0, v2);
                    } else if d < w {
                        self.p.b.set(x, 10 + y, z + z0, AIR);
                    }
                }
            }
        }
        self.p.prop(5, 23, z0, prop::CHAIN, 3);
        self.p.b.set(5, 22, z0, LANTERN);
        for x in -2..=2_i32 {
            for z in 1..=2 {
                self.p.b.set(x, 5, z, P_OAK);
            }
        }
        for y in 0..6 {
            self.p.b.set(2, y, 3, LADDER | 3 << 8);
        }
        self.hoard(3, 6, z0 - 3);
        self.p.prop(-3, 6, z0 - 3, prop::BOTTLES, 1);
        self.p.prop(-3, 6, z0, prop::CAULDRON, 1);
        self.p.b.set(3, 6, z0 + 1, BED);
        self.p.b.set(-3, 6, z0 + 3, SHELF);
        self.p.dyed(0, 6, z0, prop::RUG, 3, 5);
        self.p.b.set(3, 6, z0 + 3, LANTERN);
        self.p.prop(-2, 4, z0 + 5, prop::CHAIN, 3);
        self.p.prop(0, 0, 5, prop::CAULDRON, 3);
        for s in (-1..=1).step_by(2) {
            self.p.prop(s, 0, 5, prop::LOGPILE, 0);
        }
        for i in 0..30 {
            let a = i as f64 * 0.2094;
            let x = round(sin(a) * 11.5);
            let z = round(cos(a) * 11.5);
            if cos(a) > 0.93 {
                continue;
            }
            self.p.b.set(x, -1, z, cube(DIRT));
            {
                let mut y: i32 = 0;
                while (y as f64) < 1. + self.h(x, z, 815) * 3. {
                    let v3 = if self.h(x + y, z, 816) < 0.3 { L_WILLOW } else { L_ELDER };
                    self.p.b.set(x, y, z, v3);
                    y += 1;
                }
            }
            if i % 5 == 0 {
                self.p.prop(x, 0, z, prop::SPIKES, 0);
            }
        }
        for s in (-1..=1).step_by(2) {
            self.p.b.set(s * 3, 0, 11, sh(LOG_OAK, S_FENCE));
            self.p.b.set(s * 3, 1, 11, sh(LOG_OAK, S_FENCE));
            self.p.prop(s * 3, 2, 11, prop::PUMPKIN, 3);
        }
        self.strew(26, 4., 10.5, &[MUSHROOM, GLOWCAP, prop::PUMPKIN, FERN, MOONBLOOM, prop::BONEPILE]);
        self.home(3, 6., 10., 0., 0., 7.);
    }
    /// She was a good ship. The captain still counts the cargo.
    fn wreck(&mut self) {
        self.ground(12., &[SAND, SAND, SAND, CLAY]);
        for z in -13..=12_i32 {
            if z > 1 && z < 4 {
                continue;
            }
            let t = (z + 13) as f64 / 26.0;
            let wide = 4.4 * pow(sin((1.0_f64).min(t * 1.08 + 0.14) * PI), 0.55);
            let tilt = if z < 2 { 0.28 } else { -0.34 };
            let lift = if z > 8 { (z - 8) / 2 } else if z < -10 { (-10 - z) / 2 } else { 0 };
            for y in -1..7_i32 {
                for x in -8..=8_i32 {
                    let u = x as f64 - (y - 1) as f64 * tilt;
                    let v = (y - lift) as f64 + x as f64 * tilt * 0.7;
                    let w = wide * (1.0_f64).min((0.0_f64).max((v + 1.6) / 3.4)).sqrt();
                    if v < -1.6 || v > 4.6 || u.abs() > w {
                        continue;
                    }
                    let skin = u.abs() > w - 1.15 || v < -0.6;
                    if skin && self.h(x * 3 + y, z, 817) < (if v > 2.4 { 0.30 } else { 0.10 }) {
                        continue;
                    }
                    self.p.b.set(x, y, z, if skin { if z % 4 == 0 { LOG_PINE } else if v > 3.6 { P_BIRCH } else { P_PINE } } else if (v - 1.2).abs() < 0.5 && z < -5 { P_OAK } else { AIR });
                }
            }
        }
        for y in 0..13 {
            self.p.b.set(round(-y as f64 * 0.30), y, -4, LOG_PINE);
        }
        for x in -4..=5_i32 {
            self.p.b.set(x - 3, 9 + x / 3, -4, sh(LOG_PINE, S_PILLAR));
        }
        for x in -4..=4_i32 {
            for y in 5..9 {
                if self.h(x, y, 818) < 0.62 && self.p.b.get(x - 3, y, -4) == 0 {
                    self.p.b.set(x - 3, y, -4, sh(WOOL, S_PANEL_X));
                }
            }
        }
        for i in 0..8 {
            self.p.b.set(5 + i, i / 4, 6 + i / 3, LOG_PINE);
        }
        let mut hy: i32 = 1;
        while hy < 5 && self.p.b.get(0, hy, -10) != 0 && self.p.b.get(0, hy, -10) & 255 != AIR {
            hy += 1;
        }
        self.hoard(0, hy, -10);
        self.p.b.set(0, hy - 1, -10, P_OAK);
        self.heap(6., -6., 2.2, 1.6, &[HOARD, SAND]);
        self.p.prop(8, 0, 1, prop::WHEEL, 3);
        self.p.prop(-8, 0, -3, prop::BELL, 3);
        self.lamp(4, 0, 3, LANTERN);
        self.strew(26, 4., 11.5, &[prop::CRATE, prop::BARREL, prop::SACKS, prop::BONEPILE, prop::CHAIN, prop::GOODS]);
        let arm = [CAPFLESH, WOOL_RED, WOOL_RED];
        self.curve(2.0, 0.45, &arm, &[[10., -2., -7.], [11., 8., -8.], [5., 13., -7.], [-3., 10., -6.], [-7., 4., -7.], [-5., 1., -9.]]);
        self.curve(1.8, 0.4, &arm, &[[-10., -2., 8.], [-12., 8., 8.], [-6., 13., 8.], [2., 9., 8.], [5., 4., 9.]]);
        self.curve(1.7, 0.35, &arm, &[[11., -2., 9.], [14., 7., 8.], [12., 14., 5.], [8., 17., 4.], [7., 14., 3.]]);
        self.curve(1.4, 0.3, &arm, &[[-11., -2., -4.], [-14., 5., -3.], [-13., 11., -5.], [-10., 13., -6.], [-10., 10.5, -6.]]);
        self.home(3, 6., 11., 0., 0., 3.);
    }
    /// The wind lives in the walls and only comes out to hunt.
    fn rime(&mut self) {
        self.ground(12.5, &[SNOW, SNOW, ICE, SNOW]);
        self.cave(8.5, 8., 8., 0.26, 3.0, 6., &[ICE, ICE, CRYSTAL_CYAN]);
        for i in 0..11 {
            let a = i as f64 * 0.571 + 0.29;
            let d = 9. + self.p.r.next() * 3.;
            if cos(a) > 0.8 {
                continue;
            }
            let v1 = 1.2 + self.p.r.next() * 1.4;
            let v2 = 7 + self.p.r.n(13);
            self.needle(sin(a) * d, cos(a) * d, v1, v2, sin(a) * 4., cos(a) * 4., &[ICE, ICE, CRYSTAL_CYAN]);
        }
        for z in -6..=6_i32 {
            for x in -7..=7_i32 {
                for y in 2..8 {
                    if self.p.b.get(x, y, z) & 255 == AIR && self.p.b.get(x, y + 1, z) & 255 == ICE && self.h(x, z, 819) < 0.3 {
                        self.p.b.set(x, y, z, STALAC);
                    }
                }
            }
        }
        self.hoard(0, 0, -5);
        self.lamp(3, 0, -4, CRYSTAL_CYAN | PLACED);
        self.lamp(-4, 0, -3, CRYSTAL_CYAN | PLACED);
        for z in -4..=-2_i32 {
            for x in -2..=2_i32 {
                self.p.b.set(x, -1, z, WOOL);
            }
        }
        self.strew(12, 3., 12., &[prop::BONEPILE, SNOW, ICE]);
        let ice = [ICE, ICE, CRYSTAL_CYAN];
        for s in (-1..=1).step_by(2) {
            self.curve(2.8, 0.4, &ice, &[[(s * 5) as f64, 6., 1.], [s as f64 * 6.6, 11., 1.4], [(s * 8) as f64, 17., 2.]]);
            self.ball(s as f64 * 3.4, 6.6, 7.4, 1.2, 0.9, 1.4, &[AIR]);
            self.p.b.set(s * 3, 7, 6, LUMINITE | PLACED);
            self.p.b.set(s * 4, 7, 6, LUMINITE | PLACED);
            self.curve(0.8, 0.2, &[ICE], &[[s as f64 * 1.9, 6.4, 7.6], [s as f64 * 1.9, 3.4, 8.2]]);
            for k in -1..=1_i32 {
                self.curve(0.4, 0.25, &[CRYSTAL_CYAN], &[[(s * 5) as f64, 4.6 + k as f64, 7.], [(s * 10) as f64, 5. + k as f64 * 1.8, 8.6]]);
            }
        }
        self.ball(0., 6.4, 8.4, 1.5, 1.0, 1.4, &[CRYSTAL_PINK]);
        self.home(3, 8., 12., 0., 0., -2.);
    }
    /// When the moon stands in the ring, there are two of them. One is being eaten.
    fn moonring(&mut self) {
        self.ground(13., &[GRASS, MOSS, GRASS, GRASS]);
        self.pool(0., 2.5, 5.2, 4.4, 2, MARBLE);
        for i in 0..90 {
            let a = i as f64 * 6.2832 / 90.;
            let rr: f64 = 7.2;
            {
                let mut w: f64 = -0.6;
                while w <= 0.6 {
                    let x = round(sin(a) * (rr + w));
                    let y = round(6.6 + cos(a) * (rr + w));
                    if y >= -1 {
                        for z in -5..=-4_i32 {
                            let v1 = if i % 15 == 0 && w > -0.5 { LUMINITE | PLACED } else if self.h(x, y, 820) < 0.14 { RUNESTONE } else { MARBLE };
                            self.p.b.set(x, y, z, v1);
                        }
                    }
                    w += 0.6;
                }
            }
        }
        for x in -5..=5_i32 {
            for z in -7..=-3_i32 {
                if x.abs() + (z + 5).abs() < 7 {
                    self.p.b.set(x, -1, z, MARBLE);
                    if self.p.b.get(x, 0, z) == 0 {
                        self.p.b.set(x, 0, z, sh(MARBLE, S_SLAB));
                    }
                }
            }
        }
        for i in 0..9 {
            let a = i as f64 * 0.698;
            let x = round(sin(a) * 11.5);
            let z = round(cos(a) * 11.5);
            if cos(a) > 0.9 {
                continue;
            }
            let t = 2 + self.p.r.n(3);
            self.p.b.set(x, -1, z, MARBLE);
            for y in 0..t {
                self.p.b.set(x, y, z, sh(MARBLE, if y == 0 { S_CUBE } else { S_PILLAR }));
            }
            self.p.b.set(x, t, z, if i % 2 == 0 { LANTERN } else { sh(MARBLE, S_SLAB) });
        }
        self.p.tree(-9, -8, LOG_CHERRY, L_CHERRY, 6);
        self.p.tree(9, -8, LOG_CHERRY, L_CHERRY, 7);
        self.hoard(0, 1, -5);
        self.p.b.set(0, 0, -5, MARBLE);
        self.strew(60, 5., 12.5, &[MOONBLOOM, MOONBLOOM, GLOWCAP, FL_WHITE, FL_BLUE, FERN]);
        for i in -30..=30_i32 {
            let q = i as f64 / 30.0 * 1.9;
            let w = 1.7 * (1. - i.abs() as f64 / 31.0);
            {
                let mut u: f64 = 0.;
                while u <= w {
                    let x = round(sin(q) * (5.2 - u));
                    let y = round(19. - cos(q) * (5.2 - u));
                    for z in -5..=-4_i32 {
                        self.p.b.set(x, y, z, if u < 0.6 { LUMINITE | PLACED } else { MARBLE });
                    }
                    u += 0.5;
                }
            }
        }
        self.home(4, 7., 11., 0., 0.6, -3.);
    }
    /// Rows and rows, all neat. There is always one place too many.
    fn acre(&mut self) {
        self.ground(13., &[GRASS, GRASS, DIRT, GRASS]);
        for i in -12..=12_i32 {
            for s in 0..4 {
                let x = if s < 2 { i } else if s == 2 { -12 } else { 12 };
                let z = if s == 0 { -12 } else if s == 1 { 12 } else { i };
                if s == 1 && i.abs() < 3 {
                    continue;
                }
                self.p.b.set(x, -1, z, BR_SLATE);
                let post = i % 4 == 0;
                self.p.b.set(x, 0, z, if post { BR_SLATE } else { sh(BR_SLATE, S_SLAB) });
                if post {
                    self.p.b.set(x, 1, z, BR_SLATE);
                    self.p.b.set(x, 2, z, sh(BR_SLATE, S_SLAB));
                } else {
                    self.p.prop(x, 1, z, prop::BARS, if s < 2 { 3 } else { 1 });
                }
            }
        }
        for s in (-1..=1).step_by(2) {
            for y in 0..5 {
                self.p.b.set(s * 3, y, 12, BR_SLATE);
            }
            self.p.b.set(s * 3, 5, 12, LANTERN);
        }
        for z in 0..4 {
            for x in 0..6 {
                let xx: i32 = x * 4 - 10;
                let zz = z * 5 - 7;
                if xx.abs() < 3 || z == 0 && xx.abs() < 7 || self.h(xx, zz, 821) < 0.08 {
                    continue;
                }
                let id = if self.h(xx, zz, 822) < 0.4 { MARBLE } else if self.h(xx, zz, 823) < 0.5 { BR_MOSSY } else { BR_STONE };
                self.p.b.set(xx, 0, zz, id);
                let v1 = sh(id, if self.h(xx, zz, 824) < 0.5 { S_SLAB } else { S_PANEL_X });
                self.p.b.set(xx, 1, zz, v1);
                let open = self.h(xx, zz, 825) < 0.22;
                for k in 1..=2 {
                    if open {
                        self.p.b.set(xx, -1, zz + k, AIR);
                        self.p.b.set(xx, -2, zz + k, cube(DIRT));
                        self.p.b.set(xx + 1, 0, zz + k, sh(DIRT, S_SLAB));
                    } else {
                        self.p.b.set(xx, 0, zz + k, sh(DIRT, S_SLAB));
                    }
                }
                if !open {
                    let v2 = if self.h(xx, zz, 826) < 0.5 { FL_WHITE } else { MOONBLOOM };
                    self.p.b.set(xx + 1, 0, zz, v2);
                }
                if open {
                    self.p.b.set(xx, -1, zz + 1, AIR);
                }
            }
        }
        for z in -11..=-6_i32 {
            for x in -4..=4_i32 {
                let e = x.abs() == 4 || z == -11 || z == -6;
                self.p.b.set(x, -1, z, BR_SLATE);
                for y in 0..5 {
                    self.p.b.set(x, y, z, if !e || z == -6 && x.abs() < 2 && y < 4 { AIR } else { BR_SLATE });
                }
            }
        }
        self.p.b.gable(self.p.f, [-4, 4, -11, -7], 5, ROOF_BLUE, BR_SLATE);
        self.hoard(2, 0, -10);
        self.p.prop(-2, 0, -10, prop::COFFIN, 3);
        self.p.prop(0, 0, -10, prop::CANDLES, 3);
        self.p.prop(-3, 0, -8, prop::BELL, 3);
        for y in 0..6 {
            self.p.b.set(9, y, 9, LOG_OAK);
        }
        self.p.b.set(8, 4, 9, LOG_OAK);
        self.p.b.set(7, 5, 9, LOG_OAK);
        self.p.b.set(10, 5, 9, LOG_OAK);
        self.p.b.set(9, 5, 8, LOG_OAK);
        self.p.b.set(9, 6, 7, LOG_OAK);
        self.p.dyed(-3, 0, 10, prop::SIGN, 3, 6);
        self.strew(26, 3., 11.5, &[TALLGRASS, TALLGRASS, HEATHER, FERN, MOONBLOOM]);
        self.curve(0.75, 0.6, &[LOG_OAK], &[[10., -1., -8.], [8., 11., -9.], [5., 24., -10.]]);
        for i in 0..=40 {
            let t = i as f64 / 40.0;
            let xx = 5. - t * 15.;
            let yy = 24. + sin(t * 2.4) * 2.6 - t * t * 8.;
            let w = 2.6 * (1. - t) + 0.4;
            {
                let mut u: f64 = 0.;
                while u < w {
                    self.p.b.set(round(xx), round(yy - u), -10, if u + 0.6 > w { MARBLE } else { M_IRON });
                    u += 0.5;
                }
            }
        }
        self.curve(1.3, 0.5, &[LOG_OAK], &[[-9., -1., 8.], [-8.4, 6., 8.], [-9.4, 11., 7.5]]);
        for i in 0..6 {
            let q = i as f64 * 1.05;
            self.curve(0.6, 0.25, &[LOG_OAK], &[[-8.8, 7. + i as f64 * 0.7, 8.], [-8.8 + sin(q) * 3., 10. + i as f64 * 0.6, 8. + cos(q) * 3.], [-8.8 + sin(q + 0.5) * 5., (11 + i % 3) as f64, 8. + cos(q + 0.5) * 4.]]);
        }
        self.home(3, 4., 10., 0., 0., -3.);
    }
    /// Everything in here belonged to somebody else, and most of it still does.
    fn rags(&mut self) {
        self.ground(11.5, &[DIRT, PATH, DIRT, COBBLE]);
        let dye = [WOOL_RED, WOOL_BLUE, WOOL_GOLD, WOOL];
        self.heap(-7., -5., 4.2, 4., &[P_OAK, COBBLE, TIMBER, DIRT]);
        self.heap(7., -6., 4.6, 5., &[COBBLE, DIRT, P_PINE, BR_CLAY]);
        self.heap(0., -10., 4.0, 5., &[DIRT, TIMBER, COBBLE]);
        self.heap(-9., 4., 2.6, 2.6, &[DIRT, P_OAK]);
        self.heap(9., 4., 2.4, 2.2, &[DIRT, COBBLE]);
        let hide = [P_PINE, LOG_PINE, P_PINE];
        self.ball(0., 1.4, -8., 4.2, 3.4, 6.4, &hide);
        self.curve(4.0, 4.3, &hide, &[[0., 1., -12.], [0., 8., -12.4], [0., 14., -12.]]);
        self.ball(0., 9., -12., 2.8, 8., 2.8, &[AIR]);
        for i in 0..40 {
            let q = i as f64 * 0.157;
            {
                let mut w: f64 = 4.;
                while w < 5.4 {
                    self.p.b.set(round(sin(q) * w), 15, round(-12. + cos(q) * w), WOOL_GOLD);
                    w += 0.6;
                }
            }
        }
        for y in 0..8 {
            let w = 5. - y as f64 * 0.62;
            for z in -6..=6_i32 {
                for x in -6..=6_i32 {
                    let d = len(x as f64 + y as f64 * 0.25, z as f64);
                    if d < w && d > w - 1.5 {
                        self.p.b.set(x, 16 + y, -12 + z, THATCH);
                    }
                }
            }
        }
        for y in (5..14).step_by(2) {
            self.p.b.set(-1, y, -8, WOOL);
            self.p.b.set(1, y, -8, WOOL);
            self.p.b.set(0, y + 1, -8, WOOL);
        }
        self.p.b.set(-3, 11, -9, LANTERN);
        self.p.b.set(3, 11, -9, LANTERN);
        for x in -1..=1_i32 {
            for y in 0..3 {
                for z in -8..=-2_i32 {
                    self.p.b.set(x, y, z, AIR);
                }
            }
        }
        for x in -4..=4_i32 {
            for z in -13..=-2_i32 {
                if self.p.b.get(x, 0, z) & 255 == P_PINE || self.p.b.get(x, 0, z) & 255 == LOG_PINE {
                    self.p.b.set(x, -1, z, cube(DIRT));
                }
            }
        }
        for s in (-1..=1).step_by(2) {
            for z in (-6..=2).step_by(4) {
                for y in 0..6 {
                    self.p.b.set(s * 4, y, z, LOG_OAK);
                }
            }
        }
        for z in -7..=3_i32 {
            for x in -5..=5_i32 {
                let sag = 6.2 - cos(x as f64 * 0.55) * 0.9 + (if z % 4 == 2 || z % 4 == -2 { 0. } else { -0.3 });
                if self.h(x, z, 827) > 0.07 {
                    self.p.b.set(x, sag as i32, z, if sag % 1. < 0.5 { sh(dye[(x / 2 + z / 3).rem_euclid(4) as usize], S_SLAB) } else { dye[(x / 2 + z / 3).rem_euclid(4) as usize] });
                }
            }
        }
        self.hoard(0, 0, -5);
        self.p.prop(1, 0, -5, prop::GOODS, 3);
        self.p.prop(-1, 0, -5, prop::THRONE, 3);
        self.p.dyed(-2, 0, -2, prop::RUG, 3, 1);
        self.p.dyed(2, 0, -2, prop::RUG, 3, 9);
        self.lamp(3, 0, -6, LANTERN);
        self.lamp(-3, 0, 2, LANTERN);
        self.p.prop(0, 0, 6, prop::SPIKES, 3);
        self.strew(34, 3., 11., &[prop::CRATE, prop::BARREL, prop::SACKS, prop::GOODS, prop::VASES, prop::CHAIR, prop::BONEPILE, prop::BOTTLES, prop::WHEEL]);
        self.home(6, 3., 9., 0., 0., -2.);
    }
    /// One candle for every prayer. Somebody answered all of them at once.
    fn chapel(&mut self) {
        self.ground(12., &[GRASS, PATH, GRASS, MOSS]);
        for z in -11..=5_i32 {
            for x in -6..=6_i32 {
                let e = x.abs() == 6 || z == -11 || z == 5;
                self.p.b.set(x, -1, z, if x.abs() < 2 { COMB } else { BR_CLAY });
                let rib = x.abs() == 6 && z % 4 == 0 || (z == -11 || z == 5) && x.abs() % 4 == 2;
                let t = (9. - (0.0_f64).max(self.n(x as f64, 1., z as f64, 0.2) * 7. + z as f64 * 0.25)) as i32;
                for y in 0..9 {
                    if !e {
                        self.p.b.set(x, y, z, AIR);
                        continue;
                    }
                    let gate = z == 5 && x.abs() < 3 && y < 6;
                    let win = !rib && y > 2 && y < 7;
                    if gate {
                        self.p.b.set(x, y, z, AIR);
                        continue;
                    }
                    if y > t {
                        continue;
                    }
                    let v1 = if rib { MARBLE } else if win { sh(GLASS, if x.abs() == 6 { S_PANEL_Z } else { S_PANEL_X }) } else if self.h(x + y, z, 828) < 0.25 { COMB | PLACED } else { PLASTER };
                    self.p.b.set(x, y, z, v1);
                }
            }
        }
        for z in -12..=-2_i32 {
            for x in -7..=7_i32 {
                let y = 9 + (7 - x.abs()) / 2;
                self.p.b.set(x, y, z, if x == 0 { sh(ROOF_RED, S_CUBE) } else if x.abs() % 2 == 1 { sh(ROOF_RED, S_SLAB) } else { ROOF_RED });
                if z == -11 {
                    for k in 9..y {
                        self.p.b.set(x, k, z, PLASTER);
                    }
                }
            }
        }
        for x in -5..=5_i32 {
            if x.abs() > 1 {
                for z in (-6..=2).step_by(2) {
                    if self.h(x, z, 829) < 0.8 {
                        self.p.b.set(x, 0, z, sh(P_OAK, S_STAIR + 3));
                    }
                }
            }
        }
        self.p.prop(0, 0, -9, home::SAINT_RELIQUARY, 3);
        self.hoard(2, 0, -10);
        for _i in 0..46 {
            let x = self.p.r.n(11) - 5;
            let z = self.p.r.n(15) - 10;
            if self.p.b.get(x, 0, z) & 255 != AIR || x.abs() < 2 && z > -8 {
                continue;
            }
            let q4 = self.p.r.n(4);
            self.p.prop(x, 0, z, prop::CANDLES, q4);
        }
        for s in (-1..=1).step_by(2) {
            self.heap((s * 5) as f64, -9.5, 1.8, 2.4, &[COMB]);
            self.p.prop(s * 4, 0, 8, prop::LAMPPOST, 3);
            self.p.prop(s * 3, 0, 7, prop::CANDLES, 3);
        }
        self.p.dyed(0, 0, -3, prop::RUG, 3, 1);
        self.strew(16, 7.5, 12., &[prop::CANDLES, TALLGRASS, FL_WHITE, FERN]);
        let wax = [[-10., -8., 15.], [10., -9., 19.], [0., -14.5, 24.], [-9.5, -2., 9.], [9.5, 0., 7.]];
        for q in &wax {
            let w = if q[2] > 12. { 2.3 } else { 1.6 };
            self.curve(w, w * 0.92, &[COMB, PLASTER, COMB], &[[q[0], -1., q[1]], [q[0], q[2] * 0.5, q[1]], [q[0], q[2], q[1]]]);
            for i in 0..7 {
                let a = i as f64 * 0.9;
                let v2 = [q[0] + sin(a) * (w + 0.5), q[2] * (0.55 + 0.3 * self.p.r.next()), q[1] + cos(a) * (w + 0.5)];
                self.curve(0.7, 0.35, &[PLASTER], &[[q[0] + sin(a) * w, q[2], q[1] + cos(a) * w], v2]);
            }
            let xx = round(q[0]);
            let yy = q[2] as i32 + 2;
            let zz = round(q[1]);
            self.p.b.set(xx, yy, zz, LOG_OAK);
            self.ball(xx as f64, (yy + 2) as f64, zz as f64, 1.2, 1.7, 1.2, &[LAMP]);
            self.p.b.set(xx, yy + 4, zz, LAMP);
        }
        self.home(3, 7.5, 11., 0., 0., -6.);
    }
}
