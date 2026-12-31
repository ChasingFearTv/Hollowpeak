#[allow(unused_imports)]
use crate::prelude::*;

/// A ready-made building. Used by villages in the world generator and by the player's quick-build menu.
#[derive(Default)]
#[repr(C)]
pub struct Blueprint {
    pub name: Fin<Str>,
    pub cells: Fin<List<Arr<i32>>>,
    // x, y, z, voxel (AIR = clear)
    /// Where each cell is in the list: a plain table that is only filled when somebody asks.
    pub ks: Var<Arr<i32>>,
    pub vs: Var<Arr<i32>>,
    pub mapped: Var<i32>,
}
impl rt::Obj for Blueprint {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 144, name: "hp.Blueprint", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.cells, to);
        rt::cycles::see(&self.ks, to);
        rt::cycles::see(&self.vs, to);
    }
}
/// What all of `Blueprint` share.
#[derive(Default)]
pub struct BlueprintStatics {
    pub RD: Fin<Arr<i32>>,
    pub RS_: Fin<Arr<i32>>,
    pub ALL: Fin<Arr<Ref<Blueprint>>>,
}
static BLUEPRINT_STATICS: rt::shared::Statics<BlueprintStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Blueprint {
    #[inline]
    pub fn st() -> &'static BlueprintStatics { BLUEPRINT_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static BlueprintStatics) {
        Fin::init(&st.RD, arr![2, 3, 1, 0]);
        Fin::init(&st.RS_, arr![2, 3, 1, 0]);
        Fin::init(&st.ALL, arr![Blueprint::cottage(Blocks::ROOF_RED, Blocks::LOG_OAK, Blocks::PLASTER), Blueprint::manor(), Blueprint::tower(),
            Blueprint::bridge(), Blueprint::gazebo(), Blueprint::well()]);
    }
    pub fn new(n: &Str) -> Ref<Blueprint> {
        let it = Ref::<Blueprint>::alloc(); it.construct(n); it
    }
    pub fn construct(&self, n: &Str) {
        Fin::init(&self.cells, List::new());
        self.ks.set(Arr::<i32>::new(0));
        Fin::init(&self.name, n.clone());
    }
    pub fn find(&self, k: i32) -> i32 {
        while self.mapped.get() < self.cells.size() {
            if self.mapped.get() * 2 >= self.ks.peek().len() {
                let ok: Arr<i32> = self.ks.get();
                let ov: Arr<i32> = self.vs.get();
                self.ks.set(Arr::<i32>::new(max(256, ok.len() * 2)));
                self.vs.set(Arr::<i32>::new(self.ks.peek().len()));
                for i in 0..ok.len() {
                    if ok[i] != 0 {
                        let h: i32 = self.slot(ok[i]);
                        self.ks.peek().set(h, ok[i]);
                        self.vs.peek().set(h, ov[i]);
                    }
                }
            }
            let c: Arr<i32> = self.cells.get(self.mapped.get());
            let q: i32 = Blueprint::key(c[0], c[1], c[2]) + 1;
            let h: i32 = self.slot(q);
            self.ks.peek().set(h, q);
            self.vs.get().set(h, self.mapped.inc());
        }
        if self.ks.peek().len() == 0 { return -1; }
        let h: i32 = self.slot(k + 1);
        if self.ks.peek()[h] == 0 { -1 } else { self.vs.peek()[h] }
    }
    pub fn slot(&self, q: i32) -> i32 {
        let m: i32 = self.ks.peek().len() - 1;
        let mut h: i32 = q * 0x9e3779b9_u32 as i32;
        h = (h ^ (h as u32 >> 15) as i32) & m;
        while self.ks.peek()[h] != 0 && self.ks.peek()[h] != q { h = h + 1 & m; }
        h
    }
    pub fn key(x: i32, y: i32, z: i32) -> i32 { x + 128 | y + 128 << 8 | z + 128 << 16 }
    pub fn set(&self, x: i32, y: i32, z: i32, v: i32) -> Ref<Blueprint> {
        let i: i32 = self.find(Blueprint::key(x, y, z));
        if i >= 0 { self.cells.at(i).set(3, v); } else { self.cells.add(arr![x, y, z, v]); }
        me(self)
    }
    pub fn has(&self, x: i32, y: i32, z: i32) -> bool { self.find(Blueprint::key(x, y, z)) >= 0 }
    pub fn get(&self, x: i32, y: i32, z: i32) -> i32 {
        let i: i32 = self.find(Blueprint::key(x, y, z));
        if i < 0 { 0 } else { self.cells.at(i)[3] }
    }
    pub fn fill(&self, x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32, v: i32) -> Ref<Blueprint> {
        for y in y0..=y1 {
            for z in z0..=z1 {
                for x in x0..=x1 { self.set(x, y, z, v); }
            }
        }
        me(self)
    }
    pub fn sh(id: i32, shape: i32) -> i32 {
        if id >= Blocks::LIB0 && id < Blocks::IDS { Blocks::form(id, shape) } else if Blocks::lib(id) { Blocks::form(Blocks::what(id),
            shape) } else { id | shape << 8 | (if id < 30 { Blocks::PLACED } else { 0 }) }
    }
    /// Rotates a voxel's facing by quarter turns; matches the (x, z) -> (-z, x) turn used for positions.
    pub fn rot_v(v: i32, turns: i32) -> i32 {
        if Blocks::lib(v) {
            let mut s: i32 = Blocks::shape(v);
            if s < Blocks::S_STAIR { return v; }
            if s == Blocks::S_PANEL_X || s == Blocks::S_PANEL_Z {
                return Blocks::form(Blocks::what(v), if turns & 1 == 0 { s } else if s == Blocks::S_PANEL_X { Blocks::S_PANEL_Z } else { Blocks::S_PANEL_X });
            }
            for t in 0..turns & 3 { s = Blocks::S_STAIR + Blueprint::st().RD[s - Blocks::S_STAIR]; }
            return Blocks::form(Blocks::what(v), s);
        }
        let id: i32 = v & 255;
        let mut s: i32 = v >> 8 & 127;
        let hi: i32 = v & Blocks::PLACED;
        for t in 0..turns & 3 {
            if id == Blocks::DOOR || id == Blocks::LADDER || Props::is(id) { s = s & !3 | Blueprint::st().RS_[s & 3]; } else if s >= Blocks::S_CORNER
                && s < Blocks::S_COUNT {
                s = if s < Blocks::S_VALLEY { Blocks::S_CORNER + (s - Blocks::S_CORNER + 1 & 3) } else { Blocks::S_VALLEY + (s - Blocks::S_VALLEY + 1 & 3) };
            } else if s >= Blocks::S_STAIR && s < Blocks::S_STAIR + 4 { s = Blocks::S_STAIR
                + Blueprint::st().RD[s - Blocks::S_STAIR]; } else if s >= Blocks::S_SLOPE && s < Blocks::S_SLOPE + 4 { s = Blocks::S_SLOPE
                + Blueprint::st().RD[s - Blocks::S_SLOPE]; } else if s >= Blocks::S_STAIR_TOP && s < Blocks::S_STAIR_TOP + 4 { s = Blocks::S_STAIR_TOP
                + Blueprint::st().RD[s - Blocks::S_STAIR_TOP]; } else if s == Blocks::S_PANEL_X { s = Blocks::S_PANEL_Z; } else if s == Blocks::S_PANEL_Z { s = Blocks::S_PANEL_X; } else { s = Shapes::turned(s); }
        }
        id | s << 8 | hi
    }
    pub fn rotated(&self, turns: i32) -> Ref<Blueprint> {
        let b: Ref<Blueprint> = Blueprint::new(&self.name);
        for c in self.cells.iter() {
            let mut x: i32 = c[0];
            let mut z: i32 = c[2];
            for t in 0..turns & 3 {
                let n: i32 = -z;
                z = x;
                x = n;
            }
            b.cells.add(arr![x, c[1], z, Blueprint::rot_v(c[3], turns)]);
        }
        b
    }
    // ---- designs. The origin is the ground cell in front of the door; buildings extend towards -z.
    /// A roof that rises from all four sides. swept lets the corners of the eaves turn up, as in the east.
    pub fn hip(b: &Ref<Blueprint>, x0: i32, x1: i32, z0: i32, z1: i32, y: i32, roof: i32, swept: bool) {
        let mut a0: i32 = x0 - 1;
        let mut a1: i32 = x1 + 1;
        let mut c0: i32 = z0 - 1;
        let mut c1: i32 = z1 + 1;
        {
            let mut k: i32 = 0;
            loop {
                let yy: i32 = y + k;
                if a0 > a1 || c0 > c1 { break; }
                if a0 == a1 || c0 == c1 {
                    for z in c0..=c1 {
                        for x in a0..=a1 { b.set(x, yy, z, Blueprint::sh(roof, Blocks::S_SLAB)); }
                    }
                    break;
                }
                for x in a0 + 1..a1 {
                    b.set(x, yy, c0, Blueprint::sh(roof, Blocks::S_SLOPE + 2));
                    b.set(x, yy, c1, Blueprint::sh(roof, Blocks::S_SLOPE + 3));
                }
                for z in c0 + 1..c1 {
                    b.set(a0, yy, z, Blueprint::sh(roof, Blocks::S_SLOPE));
                    b.set(a1, yy, z, Blueprint::sh(roof, Blocks::S_SLOPE + 1));
                }
                b.set(a0, yy, c0, Blueprint::sh(roof, Blocks::S_CORNER));
                b.set(a1, yy, c0, Blueprint::sh(roof, Blocks::S_CORNER + 1));
                b.set(a1, yy, c1, Blueprint::sh(roof, Blocks::S_CORNER + 2));
                b.set(a0, yy, c1, Blueprint::sh(roof, Blocks::S_CORNER + 3));
                if swept && k == 0 {
                    b.set(a0 - 1, yy, c0 - 1, Blueprint::sh(roof, Blocks::S_SLAB));
                    b.set(a1 + 1, yy, c0 - 1, Blueprint::sh(roof, Blocks::S_SLAB));
                    b.set(a1 + 1, yy, c1 + 1, Blueprint::sh(roof, Blocks::S_SLAB));
                    b.set(a0 - 1, yy, c1 + 1, Blueprint::sh(roof, Blocks::S_SLAB));
                }
                for z in c0 + 1..c1 {
                    for x in a0 + 1..a1 {
                        if k > 0 && b.get(x, yy, z) == 0 { b.set(x, yy, z, Blocks::AIR); }
                    }
                }
                k += 1;
                a0 += 1;
                a1 -= 1;
                c0 += 1;
                c1 -= 1;
            }
        }
    }
    pub fn gable(b: &Ref<Blueprint>, x0: i32, x1: i32, z0: i32, z1: i32, y: i32, roof: i32, wall: i32) {
        // ridge runs along x; z span must be odd
        let half: i32 = (z1 - z0) / 2;
        for k in -1..=half {
            let yy: i32 = y + k;
            for x in x0 - 1..=x1 + 1 {
                if k == half {
                    b.set(x, yy, z0 + half, Blueprint::sh(roof, Blocks::S_SLAB));
                    if yy > y {
                        b.set(x, yy - 1, z0 + half, if k > 0 && (x < x0 || x > x1) { Blocks::AIR } else { b.get(x, yy - 1, z0 + half) });
                    }
                } else {
                    b.set(x, yy, z0 + k, Blueprint::sh(roof, Blocks::S_SLOPE + 2));
                    b.set(x, yy, z1 - k, Blueprint::sh(roof, Blocks::S_SLOPE + 3));
                }
            }
            if k >= 0 {
                for z in z0 + k + 1..=z1 - k - 1 {
                    b.set(x0, yy, z, wall);
                    b.set(x1, yy, z, wall);
                    for x in x0 + 1..x1 { b.set(x, yy, z, Blocks::AIR); }
                }
            }
        }
    }
    pub fn walls(b: &Ref<Blueprint>, x0: i32, x1: i32, z0: i32, z1: i32, y0: i32, y1: i32, post: i32, base: i32, wall: i32) {
        for y in y0..=y1 {
            for z in z0..=z1 {
                for x in x0..=x1 {
                    let ex: bool = x == x0 || x == x1;
                    let ez: bool = z == z0 || z == z1;
                    if ex && ez { b.set(x, y, z, post); } else if ex || ez { b.set(x, y, z, if y == y0 && base != 0 { base } else { wall }); } else { b.set(x,
                        y, z, Blocks::AIR); }
                }
            }
        }
    }
    pub fn door(b: &Ref<Blueprint>, x: i32, y: i32, z: i32, side: i32) {
        b.set(x, y, z, Blocks::DOOR | side << 8);
        b.set(x, y + 1, z, Blocks::DOOR | (side | 8) << 8);
    }
    pub fn cottage(roof: i32, post: i32, wall: i32) -> Ref<Blueprint> {
        let b: Ref<Blueprint> = Blueprint::new(&s!("Cottage"));
        let x0: i32 = -3;
        let x1: i32 = 3;
        let z0: i32 = -7;
        let z1: i32 = -1;
        b.fill(x0, -1, z0, x1, -1, z1, Blocks::COBBLE);
        b.fill(x0 + 1, -1, z0 + 1, x1 - 1, -1, z1 - 1, Blocks::P_OAK);
        Blueprint::walls(&b, x0, x1, z0, z1, 0, 2, post, Blocks::COBBLE, wall);
        b.fill(-1, 0, 0, 1, 3, 1, Blocks::AIR);
        Blueprint::gable(&b, x0, x1, z0, z1, 3, roof, wall);
        Blueprint::door(&b, 0, 0, z1, 3);
        b.set(0, -1, 0, Blocks::COBBLE);
        for x in arr![-2, 2].iter() { b.set(x, 1, z1, Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_X)); }
        b.set(0, 1, z0, Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_X));
        b.set(x0, 1, -4, Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_Z));
        b.set(x1, 1, -4, Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_Z));
        b.set(x0, 4, -4, Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_Z));
        b.set(x1, 4, -4, Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_Z));
        b.set(-2, 0, -6, Blocks::BED).set(-1, 0, -6, Blocks::CHEST).set(2, 0, -6, Blocks::BENCH).set(2, 0, -5, Blocks::FURNACE).set(1, 0, -6,
            Blocks::SHELF).set(1, 1, -6, Blocks::SHELF).set(2, 1, -6, Blocks::LANTERN).set(-2, 0, -2, Blueprint::sh(Blocks::P_OAK, Blocks::S_FENCE)).set(-2, 1,
            -2, Blocks::LANTERN);
        for y in 0..=7 { b.set(4, y, -5, Blocks::BR_STONE); }
        b.set(4, 8, -5, Blueprint::sh(Blocks::BR_STONE, Blocks::S_SLAB));
        b.set(-1, 0, 1, Blueprint::sh(Blocks::P_OAK, Blocks::S_FENCE)).set(-1, 1, 1, Blocks::LANTERN);
        b
    }
    pub fn manor() -> Ref<Blueprint> {
        let b: Ref<Blueprint> = Blueprint::new(&s!("Manor"));
        let x0: i32 = -5;
        let x1: i32 = 5;
        let z0: i32 = -9;
        let z1: i32 = -1;
        b.fill(x0, -1, z0, x1, -1, z1, Blocks::BR_STONE);
        b.fill(x0 + 1, -1, z0 + 1, x1 - 1, -1, z1 - 1, Blocks::P_BIRCH);
        Blueprint::walls(&b, x0, x1, z0, z1, 0, 3, Blocks::BR_STONE, Blocks::BR_STONE, Blocks::BR_STONE);
        b.fill(x0, 4, z0, x1, 4, z1, Blocks::P_OAK);
        Blueprint::walls(&b, x0, x1, z0, z1, 5, 7, Blocks::LOG_OAK, 0, Blocks::TIMBER);
        b.fill(-2, 0, 0, 2, 4, 2, Blocks::AIR);
        Blueprint::gable(&b, x0, x1, z0, z1, 8, Blocks::ROOF_BLUE, Blocks::TIMBER);
        Blueprint::door(&b, 0, 0, z1, 3);
        b.fill(-1, -1, 0, 1, -1, 1, Blocks::BR_STONE);
        for x in arr![-3, 3].iter() {
            for y in arr![1, 2, 6].iter() {
                b.set(x, y, z1, Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_X));
                b.set(x, y, z0, Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_X));
            }
        }
        for z in arr![-3, -7].iter() {
            for y in arr![1, 2, 6].iter() {
                b.set(x0, y, z, Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_Z));
                b.set(x1, y, z, Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_Z));
            }
        }
        for k in 0..5 {
            b.set(-4 + k, k, z0 + 1, Blueprint::sh(Blocks::P_OAK, Blocks::S_STAIR));
            for y in 0..k { b.set(-4 + k, y, z0 + 1, Blocks::P_OAK); }
            if k > 0 {
                b.set(-4 + k, 4, z0 + 1, if k == 4 { Blueprint::sh(Blocks::P_OAK, Blocks::S_STAIR) } else { Blocks::AIR });
            }
        }
        b.set(4, 5, -8, Blocks::BED).set(3, 5, -8, Blocks::CHEST).set(-4, 5, -3, Blocks::SHELF).set(-4, 6, -3, Blocks::SHELF).set(-4, 5, -2,
            Blocks::LANTERN).set(4, 0, -4, Blocks::BENCH).set(4, 0, -5, Blocks::FURNACE).set(4, 1, -4, Blocks::LANTERN).set(-4, 0, -2, Blocks::SHELF).set(-4,
            1, -2, Blocks::LANTERN);
        for y in 0..=13 { b.set(6, y, -5, Blocks::BR_STONE); }
        b.set(-2, 0, 0, Blueprint::sh(Blocks::MARBLE, Blocks::S_PILLAR)).set(-2, 1, 0, Blueprint::sh(Blocks::MARBLE, Blocks::S_PILLAR)).set(-2, 2, 0,
            Blocks::LANTERN).set(2, 0, 0, Blueprint::sh(Blocks::MARBLE, Blocks::S_PILLAR)).set(2, 1, 0, Blueprint::sh(Blocks::MARBLE, Blocks::S_PILLAR)).set(2,
            2, 0, Blocks::LANTERN);
        b
    }
    pub fn tower() -> Ref<Blueprint> {
        let b: Ref<Blueprint> = Blueprint::new(&s!("Watchtower"));
        let R: i32 = 3;
        let cz: i32 = -4;
        for y in -1_i32..=13 {
            for z in -R..=R {
                for x in -R..=R {
                    let d: i32 = x * x + z * z;
                    let in_: bool = d < 12;
                    let wall: bool = in_ && (x.abs() == R || z.abs() == R || d >= 8);
                    if !in_ { continue; }
                    let v: i32 = if y == -1 || y == 6 || y == 11 { if wall { Blocks::BR_STONE } else { Blocks::P_OAK } } else if y > 11 {
                        if wall && y == 12 { if x + z & 1 == 0 { Blocks::BR_STONE } else { Blueprint::sh(Blocks::BR_STONE,
                            Blocks::S_SLAB) } } else { Blocks::AIR }
                    } else if wall { Blocks::BR_STONE } else { Blocks::AIR };
                    b.set(x, y, cz + z, v);
                }
            }
        }
        for y in 0..=11 { b.set(0, y, cz - 2, Blocks::LADDER | 2_i32 << 8); }
        Blueprint::door(&b, 0, 0, cz + R, 3);
        b.fill(-1, 0, 0, 1, 2, 1, Blocks::AIR);
        for y in arr![3, 8].iter() {
            b.set(R, y, cz, Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_Z));
            b.set(-R, y, cz, Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_Z));
            b.set(0, y, cz + R, Blueprint::sh(Blocks::GLASS, Blocks::S_PANEL_X));
        }
        b.set(2, 0, cz, Blocks::LANTERN).set(2, 7, cz, Blocks::LANTERN);
        for x in arr![-2, 2].iter() {
            for z in arr![-2, 2].iter() {
                b.set(x, 12, cz + z, Blueprint::sh(Blocks::LOG_OAK, Blocks::S_PILLAR));
                b.set(x, 13, cz + z, Blueprint::sh(Blocks::LOG_OAK, Blocks::S_PILLAR));
                b.set(x, 14, cz + z, Blocks::LANTERN);
            }
        }
        b
    }
    pub fn bridge() -> Ref<Blueprint> {
        let b: Ref<Blueprint> = Blueprint::new(&s!("Bridge"));
        let n: i32 = 14;
        for k in 0..n {
            let f: f64 = k as f64 / (n as f64 - 1.);
            let a: f64 = (f * PI).sin() * 2.6;
            let y: i32 = a.floor() as i32;
            let half: bool = (a - y as f64) < 0.5;
            for x in -1..=1 {
                b.set(x, y, -k, Blueprint::sh(if x == 0 { Blocks::P_BIRCH } else { Blocks::P_OAK }, if half { Blocks::S_SLAB } else { Blocks::S_CUBE }));
            }
            for x in arr![-2, 2].iter() {
                b.set(x, y, -k, Blocks::LOG_OAK);
                b.set(x, y + 1, -k, Blueprint::sh(Blocks::P_OAK, Blocks::S_FENCE));
                if k % 6 == 1 { b.set(x, y + 2, -k, Blocks::LANTERN); }
            }
        }
        b
    }
    pub fn gazebo() -> Ref<Blueprint> {
        let b: Ref<Blueprint> = Blueprint::new(&s!("Gazebo"));
        b.fill(-3, -1, -6, 3, -1, 0, Blocks::MARBLE);
        b.fill(-3, 0, -6, 3, 2, 0, Blocks::AIR);
        for x in arr![-3, 3].iter() {
            for z in arr![-6, 0].iter() {
                for y in 0..3 { b.set(x, y, z, Blueprint::sh(Blocks::MARBLE, Blocks::S_PILLAR)); }
            }
        }
        Blueprint::gable(&b, -3, 3, -6, 0, 3, Blocks::ROOF_TEAL, Blocks::AIR);
        b.set(0, 2, -3, Blocks::AIR);
        b.set(0, 0, -3, Blocks::LAMP);
        b
    }
    pub fn well() -> Ref<Blueprint> {
        let b: Ref<Blueprint> = Blueprint::new(&s!("Well"));
        b.fill(-1, -2, -2, 1, 0, 0, Blocks::BR_STONE);
        b.set(0, 0, -1, Blocks::AIR).set(0, -1, -1, Blocks::WATER).set(0, -2, -1, Blocks::WATER);
        for x in arr![-1, 1].iter() {
            b.set(x, 1, -1, Blueprint::sh(Blocks::LOG_OAK, Blocks::S_FENCE));
            b.set(x, 2, -1, Blueprint::sh(Blocks::LOG_OAK, Blocks::S_FENCE));
        }
        for x in -2..=2 {
            b.set(x, 3, -2, Blueprint::sh(Blocks::ROOF_RED, Blocks::S_SLOPE + 2));
            b.set(x, 3, 0, Blueprint::sh(Blocks::ROOF_RED, Blocks::S_SLOPE + 3));
            b.set(x, 3, -1, Blocks::ROOF_RED);
        }
        b
    }
}

