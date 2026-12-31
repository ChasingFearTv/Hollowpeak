#[allow(unused_imports)]
use crate::prelude::*;

/// A village nobody lives in any more. It is planned like a living one, houses of the region around a well, each on its own ground with a way
/// to its door. Only then the years go over it: storms open the roofs, walls come down from the top, and what has lost its hold falls.
pub struct Forsaken;
#[allow(dead_code)]
impl Forsaken {
    pub fn draw(p: &Ref<Place>, f: &Ref<gen_::Feature>) {
        let g: Ref<Gen> = p.g.clone();
        let s: Ref<place::Site> = p.site.clone();
        let r: Ref<noise::Rng> = p.r.clone();
        let dice: Random = Random::new(s.seed.get() as i64 * 55 + 9);
        let houses: Ref<Houses> = Houses::new(&Houses::style(s.bio.get(), false), &dice, s.state.peek().a.get(), s.state.peek().b.get());
        let c: Ref<gen_::Col> = gen_::Col::new();
        let reach: i32 = s.type_.get().reach.get();
        let want: i32 = 6 + r.set_next(4);
        let years: i32 = 1 + r.set_next(4);
        let yards: List<Ref<Yard>> = List::new();
        let jobs: Arr<Job> = arr![Job::SMITH, Job::INNKEEPER, Job::BAKER, Job::CARPENTER, Job::VILLAGER, Job::VILLAGER, Job::VILLAGER, Job::HUNTER,
            Job::VILLAGER, Job::POTTER];
        let hoard: i32 = r.set_next(want);
        let mut built: i32 = 0;
        let held: bool = r.next() < 0.55;
        for n in 0_i32..want {
            let plan: Ref<houses::Plan> = houses.build(jobs[n]);
            let turned: Arr<Ref<houses::Plan>> = Arr::<Ref<houses::Plan>>::new(4);
            for i in 0_i32..160 {
                let a: f64 = r.next() * 6.2832;
                let d: f64 = 9. + r.next() * (reach - 13) as f64 * (0.55 + i as f64 / 350.);
                let x: i32 = round(hpcore::exact::cos(a) * d) as i32;
                let z: i32 = round(hpcore::exact::sin(a) * d) as i32;
                let t: i32 = if x.abs() > z.abs() { if x > 0 { 1 } else { 3 } } else if z > 0 { 2 } else { 0 };
                if turned[t].is_null() { turned.set(t, plan.turned(t)); }
                let q: Ref<houses::Plan> = turned[t].clone();
                let y: Ref<Yard> = Yard::new(x + q.x0.get(), z + q.z0.get(), x + q.x1.get(), z + q.z1.get());
                if max(max(-y.x0, y.x1), max(-y.z0, y.z1)) > reach || y.x0 < 6 && y.x1 > -6 && y.z0 < 6 && y.z1 > -6 { continue; }
                let mut hit: bool = false;
                for o in yards.look() { hit |= y.x0 < o.x1 + 3 && y.x1 > o.x0 - 3 && y.z0 < o.z1 + 3 && y.z1 > o.z0 - 3; }
                if hit { continue; }
                let mut lo: f64 = 1e9;
                let mut hi: f64 = -1e9;
                let mut wet: bool = false;
                for e in 0..=2 {
                    for k in 0..=2 {
                        g.column((s.x.get() + y.x0) as f64 + ((y.x1 - y.x0) * e) as f64 / 2. + 0.5, (s.z.get() + y.z0) as f64 + ((y.z1 - y.z0) * k) as f64 / 2.
                            + 0.5, &c);
                        lo = min(lo, c.h.get());
                        hi = max(hi, c.h.get());
                        wet |= c.h.get() < Blocks::SEA as f64 + 1.4 || c.edge.get() < 3.;
                    }
                }
                if wet || hi - lo > 4.2 { continue; }
                g.column((s.x.get() + x) as f64 + 0.5, (s.z.get() + z) as f64 + 0.5, &c);
                let Y: i32 = (max(lo, min(hi, (lo + hi) * 0.3 + c.h.get() * 0.4)) - 0.5).floor() as i32 + 1;
                yards.add(y.clone());
                let mut level: i32 = max(1, min(5, years + r.set_next(3) - 1));
                let best: bool = n == hoard;
                if best { level = min(level, 2); }
                let chest: Arr<i32> = Forsaken::age(p, plan.b.peek(), level, s.seed.get() + n * 977, best);
                let b: Ref<Blueprint> = plan.b.peek().rotated(t);
                g.stamp(f, &b, s.x.get() + x, Y, s.z.get() + z, 0);
                if !chest.is_null() {
                    let mut X: i32 = chest[0];
                    let mut Z: i32 = chest[2];
                    for k in 0..t {
                        let w: i32 = -Z;
                        Z = X;
                        X = w;
                    }
                    p.chest.set(arr![s.x.get() + x + X, Y + chest[1], s.z.get() + z + Z]);
                }
                Forsaken::way(&g, f, &s, x, z, &yards);
                if held && built % 2 == 0 {
                    p.foes.add(arr![(s.x.get() + x) as f64 + 0.5 - (x.signum() * 2) as f64, (g.ground_y((s.x.get() + x - x.signum() * 2) as f64 + 0.5,
                        (s.z.get() + z - z.signum() * 2) as f64 + 0.5) + 1) as f64, (s.z.get() + z) as f64 + 0.5 - (z.signum() * 2) as f64, r.next() * 6.28]);
                }
                built += 1;
                break;
            }
        }
        p.houses.set(built);
        Forsaken::square(p, &r);
        if p.chest.peek().is_null() {
            p.b.set(4, 0, 1, Blocks::CHEST);
            p.b.set(4, -1, 1, Blocks::COBBLE);
            p.chest0.set(arr![4, 0, 1]);
        }
        if held && !p.foes.is_empty() { p.foe(3., 0., 3., 0.); }
        p.words(&arr![r.set_next(Mob::st().NAMES.len()), r.set_next(Mob::st().NAMES.len()), r.set_next(4)]);
    }
    /// Overgrown square with the old well, a bench and a stand with what the last one wrote.
    pub fn square(p: &Ref<Place>, r: &Ref<noise::Rng>) {
        for c in Blueprint::well().cells.iter() { p.b.set(c[0], c[1], c[2], c[3]); }
        p.prop_6(4, 0, -1, Props::LECTERN, 1, 6);
        p.book0.set(arr![4, 0, -1]);
        for q in arr![arr![4, -1, -1], arr![-4, -1, 1]].iter() { p.b.set(q[0], q[1], q[2], Blocks::COBBLE); }
        p.prop(-4, 0, 1, if r.next() < 0.5 { Props::CRATE } else { Props::BARREL }, r.set_next(4));
    }
    /// The way from a door to the well. Grass has taken parts of it.
    pub fn way(g: &Ref<Gen>, f: &Ref<gen_::Feature>, s: &Ref<place::Site>, x: i32, z: i32, yards: &List<Ref<Yard>>) {
        let d: f64 = hypot(x as f64, z as f64);
        {
            let mut t: f64 = 0.;
            while t < d - 3. {
                for dx in -1..=1 {
                    for dz in -1..=1 {
                        let X: i32 = (x as f64 * (1. - t / d)).floor() as i32 + dx;
                        let Z: i32 = (z as f64 * (1. - t / d)).floor() as i32 + dz;
                        if g.N.n2((s.x.get() + X) as f64 * 0.19, (s.z.get() + Z) as f64 * 0.19) > 0.22 { continue; }
                        let mut in_: bool = false;
                        for y in yards.look() { in_ |= X > y.x0 && X < y.x1 && Z > y.z0 && Z < y.z1; }
                        if !in_ {
                            f.paint(s.x.get() + X, g.ground_y((s.x.get() + X) as f64 + 0.5, (s.z.get() + Z) as f64 + 0.5) + 1, s.z.get() + Z, Blocks::PATH, 0,
                                0);
                        }
                    }
                }
                t += 0.7;
            }
        }
    }
    /// Takes a finished house down as far as its years ask: 1 has holes in the roof, 5 is little more than its foundations. The way in stays open. Returns
    /// where the chest stands.
    pub fn age(p: &Ref<Place>, b: &Ref<Blueprint>, level: i32, seed: i32, hoard: bool) -> Arr<i32> {
        let N: Ref<Noise> = p.g.N.clone();
        let mut top: i32 = 0;
        for c in b.cells.look() {
            if c[3] != Blocks::AIR { top = max(top, c[1]); }
        }
        let keep: f64 = (match level { 1 => { 1.02 } 2 => { 0.82 } 3 => { 0.58 } 4 => { 0.36 } _ => { 0.20 } }) * top as f64;
        let ox: f64 = (seed % 997) as f64;
        let oz: f64 = (seed % 881) as f64;
        let mut chest: Arr<i32> = Arr::NULL;
        for c in b.cells.look() {
            let x: i32 = c[0];
            let y: i32 = c[1];
            let z: i32 = c[2];
            let id: i32 = c[3] & 255;
            if y < 0 || id == Blocks::AIR { continue; }
            let lane: bool = x.abs() < 2 && y < 3 && z > -5;
            let cut: f64 = keep + (N.n2(x as f64 * 0.13 + ox, z as f64 * 0.13 + oz) * 0.8 + N.n2(x as f64 * 0.45 + oz, z as f64 * 0.45
                + ox) * 0.25) * top as f64 * 0.42;
            if y as f64 > max(0.4, cut) {
                c.set(3, Blocks::AIR);
                continue;
            }
            if y > 2 && N.n3(x as f64 * 0.33 + ox, y as f64 * 0.33, z as f64 * 0.33 + oz) > 0.52 - level as f64 * 0.05 {
                c.set(3, Blocks::AIR);
                continue;
            }
            // a branch came through here
            if id == Blocks::DOOR || lane && Blocks::st().KIND[id] as i32 != Blocks::K_CUBE as i32 {
                c.set(3, Blocks::AIR);
                continue;
            }
            if id == Blocks::GLASS && N.hash(x + seed, z + y * 7, 791) < 0.55 + level as f64 * 0.1 || id == Blocks::LANTERN || id == Props::WALL_LAMP
                || id == Props::CANDLES || id == Props::LAMPPOST || id == Props::BRAZIER || id == Blocks::TORCH {
                c.set(3, Blocks::AIR);
                continue;
            }
            if id == Blocks::CHEST { c.set(3, Blocks::AIR); } else if id == Blocks::BED { c.set(3, Props::at(Props::WEB, 1)); } else if y >= 0
                && Blocks::st().KIND[id] as i32 != Blocks::K_CUBE as i32 && N.hash(x * 3 + seed, z * 5 + y, 792) < 0.18 * level as f64 { c.set(3,
                Blocks::AIR); } else if (id == Blocks::BR_STONE || id == Blocks::COBBLE) && N.hash(x + y * 13, z + y * 7 + seed, 793) < 0.4 { c.set(3,
                c[3] & !255 | Blocks::BR_MOSSY); }
        }
        Forsaken::fall(b);
        // inside: what came down, and what grew since
        let floor: List<Arr<i32>> = List::new();
        for c in b.cells.iter() {
            if c[1] == -1 && c[2] < -1 && Blocks::st().KIND[c[3] & 255] as i32 == Blocks::K_CUBE as i32 {
                let v: i32 = b.get(c[0], 0, c[2]);
                if v == Blocks::AIR && !(c[0].abs() < 2 && c[2] > -5) { floor.add(arr![c[0], c[2]]); }
            }
        }
        for q in floor.iter() {
            let mut open: bool = true;
            {
                let mut y: i32 = 1;
                while y <= top && open {
                    let v: i32 = b.get(q[0], y, q[1]);
                    open = v == 0 || v == Blocks::AIR;
                    y += 1;
                }
            }
            let h: f64 = N.hash(q[0] + seed, q[1], 794);
            if hoard && chest.is_null() && !open {
                b.set(q[0], 0, q[1], Blocks::CHEST);
                chest = arr![q[0], 0, q[1]];
                continue;
            }
            if open && h < 0.30 {
                b.set(q[0], 0, q[1], if p.site.bio.get() == 4 { Blocks::DEADBUSH } else if h < 0.2 { Blocks::FERN } else { Blocks::TALLGRASS });
            } else if h > 0.93 { b.set(q[0], 0, q[1], Blueprint::sh(Blocks::COBBLE, Blocks::S_SLAB)); }
        }
        if hoard && chest.is_null() && !floor.is_empty() {
            let q: Arr<i32> = floor.get(floor.size() / 2);
            b.set(q[0], 0, q[1], Blocks::CHEST);
            chest = arr![q[0], 0, q[1]];
        }
        chest
    }
    /// Whatever no longer holds on to the ground by a chain of blocks is gone.
    pub fn fall(b: &Ref<Blueprint>) {
        let all: Map<i64, Arr<i32>> = Map::new();
        let next: Deque<Arr<i32>> = Deque::new();
        for c in b.cells.iter() {
            if c[3] != Blocks::AIR && c[3] != 0 {
                all.put_quiet(Forsaken::at(c[0], c[1], c[2]), c.clone());
                if c[1] <= 0 && Blocks::st().KIND[c[3] & 255] as i32 == Blocks::K_CUBE as i32 { next.add(c.clone()); }
            }
        }
        for c in next.iter() { all.remove(&Forsaken::at(c[0], c[1], c[2])); }
        while !next.is_empty() {
            let c: Arr<i32> = next.poll();
            for dy in -1_i32..=1 {
                for dz in -1_i32..=1 {
                    for dx in -1_i32..=1 {
                        if dx.abs() + dy.abs() + dz.abs() < 3 {
                            let o: Arr<i32> = all.remove(&Forsaken::at(c[0] + dx, c[1] + dy, c[2] + dz));
                            if !o.is_null() { next.add(o.clone()); }
                        }
                    }
                }
            }
        }
        for c in all.values().iter() {
            if c[1] >= 0 { c.set(3, Blocks::AIR); }
        }
    }
    pub fn at(x: i32, y: i32, z: i32) -> i64 { ((x + 512) as i64) << 40 | ((y + 512) as i64) << 20 | (z + 512) as i64 }
}

#[derive(Default)]
#[repr(C)]
pub struct Yard {
    pub x0: i32,
    pub z0: i32,
    pub x1: i32,
    pub z1: i32,
}
impl rt::Obj for Yard {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 225, name: "hp.Forsaken$Yard", above: &[] };
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.x0, &o.x0) && rt::Key::same(&self.z0, &o.z0) && rt::Key::same(&self.x1, &o.x1) && rt::Key::same(&self.z1, &o.z1))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.x0)), rt::Key::hash(&self.z0)), rt::Key::hash(&self.x1)),
            rt::Key::hash(&self.z1)))
    }
}
#[allow(dead_code)]
impl Yard {
    pub fn new(x0: i32, z0: i32, x1: i32, z1: i32) -> Ref<Yard> { Ref::new(Yard { x0, z0, x1, z1 }) }
}

