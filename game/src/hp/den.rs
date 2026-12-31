#[allow(unused_imports)]
use crate::prelude::*;

/// Furniture, flags, carpets and pictures of the lizard folk. They have more things than there are block numbers left, so sixteen of them share
/// one number and the bits that hold a dye in other furniture say which one it is. All of them are models in their true size; as
/// long as one has no model yet, instead says what stands there.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Den(pub i16);
#[derive(Default)]
pub struct DenData {
    pub name: Fin<Str>,
    /// Width, depth and height in metres; 0 for what the model says.
    pub w: Fin<f64>,
    pub d: Fin<f64>,
    pub h: Fin<f64>,
    /// 1 at the wall, 2 flat on the floor, 3 from the ceiling.
    pub how: Fin<i32>,
    pub instead: Fin<i32>,
    pub look: Var<Ref<gear::Look>>,
}
rt::kinds!(Den, DenData, DenStatics, "hp.Den", ["CHAIR", "BENCH", "BED", "CHEST", "PARTITION", "BLOCK", "FOUNTAIN", "SEAT", "LOOM", "CHIMES", "VENT",
    "RESERVOIR", "PANTRY", "BEADS", "STALL", "POOL", "TABLE", "KILN", "SCONCE", "LAMP", "BEACON", "BASIN", "NURSERY", "ARCH", "QUARRY_FLAG", "NURSERY_FLAG",
    "SPRING_FLAG", "KILN_FLAG", "COUNCIL_FLAG", "COMMONS_FLAG", "QUARRY_RUG", "NURSERY_RUG", "SPRING_RUG", "KILN_RUG", "COUNCIL_RUG", "COMMONS_RUG",
    "QUARRY_PIC", "NURSERY_PIC", "SPRING_PIC", "KILN_PIC", "COUNCIL_PIC", "COMMONS_PIC"]);
/// What all of `Den` share.
#[derive(Default)]
pub struct DenStatics {
    pub ID: Fin<Arr<i32>>,
    pub FROM: Fin<Arr<i32>>,
    pub SOLID: Fin<Arr<Arr<Arr<f32>>>>,
    pub all: rt::shared::Kinds<Den, DenData>,
}
static DEN_STATICS: rt::shared::Statics<DenStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Den {
    // plain things
    pub const CHAIR: Den = Den(0);
    pub const BENCH: Den = Den(1);
    pub const BED: Den = Den(2);
    pub const CHEST: Den = Den(3);
    pub const PARTITION: Den = Den(4);
    pub const BLOCK: Den = Den(5);
    pub const FOUNTAIN: Den = Den(6);
    pub const SEAT: Den = Den(7);
    pub const LOOM: Den = Den(8);
    pub const CHIMES: Den = Den(9);
    pub const VENT: Den = Den(10);
    pub const RESERVOIR: Den = Den(11);
    pub const PANTRY: Den = Den(12);
    pub const BEADS: Den = Den(13);
    pub const STALL: Den = Den(14);
    pub const POOL: Den = Den(15);
    // things that shine
    pub const TABLE: Den = Den(16);
    pub const KILN: Den = Den(17);
    pub const SCONCE: Den = Den(18);
    pub const LAMP: Den = Den(19);
    pub const BEACON: Den = Den(20);
    pub const BASIN: Den = Den(21);
    pub const NURSERY: Den = Den(22);
    pub const ARCH: Den = Den(23);
    // woven and painted; 1 hangs on the wall behind it, 2 lies on the floor
    pub const QUARRY_FLAG: Den = Den(24);
    pub const NURSERY_FLAG: Den = Den(25);
    pub const SPRING_FLAG: Den = Den(26);
    pub const KILN_FLAG: Den = Den(27);
    pub const COUNCIL_FLAG: Den = Den(28);
    pub const COMMONS_FLAG: Den = Den(29);
    pub const QUARRY_RUG: Den = Den(30);
    pub const NURSERY_RUG: Den = Den(31);
    pub const SPRING_RUG: Den = Den(32);
    pub const KILN_RUG: Den = Den(33);
    pub const COUNCIL_RUG: Den = Den(34);
    pub const COMMONS_RUG: Den = Den(35);
    pub const QUARRY_PIC: Den = Den(36);
    pub const NURSERY_PIC: Den = Den(37);
    pub const SPRING_PIC: Den = Den(38);
    pub const KILN_PIC: Den = Den(39);
    pub const COUNCIL_PIC: Den = Den(40);
    pub const COMMONS_PIC: Den = Den(41);
    /// Plain, shining, woven, and what is left of the woven.
    pub const PLAIN: i32 = 254;
    pub const BRIGHT: i32 = 255;
    pub const CLOTH: i32 = 174;
    pub const MORE: i32 = 175;
    #[inline]
    pub fn st() -> &'static DenStatics { DEN_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static DenStatics) {
        st.all.make(42, Den);
        Den::CHAIR.construct(&s!("Splitback Chair"), 0.95, 1.00, 1.36, 0, Props::CHAIR);
        Den::BENCH.construct(&s!("Longtail Bench"), 2.20, 0.74, 0.60, 0, Props::CHAIR);
        Den::BED.construct(&s!("Warmstone Bed"), 1.70, 2.72, 0.75, 0, 0);
        Den::CHEST.construct(&s!("Bead Chest"), 1.20, 0.66, 0.88, 0, Props::CRATE);
        Den::PARTITION.construct(&s!("Reed Partition"), 1.95, 0.38, 2.05, 0, Props::REEDWALL);
        Den::BLOCK.construct(&s!("Masons Block"), 1.50, 0.92, 1.08, 0, Props::ANVIL);
        Den::FOUNTAIN.construct(&s!("Cistern Fountain"), 1.50, 1.24, 1.92, 0, 0);
        Den::SEAT.construct(&s!("Echo Seat"), 1.26, 1.05, 1.85, 0, Props::THRONE);
        Den::LOOM.construct(&s!("Mineral Loom"), 1.78, 0.86, 1.85, 0, Props::LOOM);
        Den::CHIMES.construct(&s!("Cave Chimes"), 0.68, 0.40, 1.08, 3, 0);
        Den::VENT.construct(&s!("Vent Crown"), 1.15, 1.15, 1.20, 0, 0);
        Den::RESERVOIR.construct(&s!("Spring Reservoir"), 2.40, 2.40, 1.10, 0, 0);
        Den::PANTRY.construct(&s!("Clay Pantry"), 1.54, 0.70, 1.96, 0, Props::VASES);
        Den::BEADS.construct(&s!("Bead Exchange"), 1.68, 0.80, 1.28, 0, Props::CRATE);
        Den::STALL.construct(&s!("Mushroom Stall"), 2.30, 1.30, 2.28, 0, Props::BARREL);
        Den::POOL.construct(&s!("Resting Pool"), 2.10, 2.50, 0.78, 0, 0);
        Den::TABLE.construct(&s!("Hearth Table"), 1.65, 1.65, 0.80, 0, Props::TABLE);
        Den::KILN.construct(&s!("Potters Kiln"), 1.45, 1.48, 2.08, 0, 0);
        Den::SCONCE.construct(&s!("Glowcap Sconce"), 0.46, 0.52, 0.76, 1, 0);
        Den::LAMP.construct(&s!("Caged Ember Lamp"), 0.52, 0.52, 0.86, 3, 0);
        Den::BEACON.construct(&s!("Well Beacon"), 0.72, 0.72, 1.42, 0, 0);
        Den::BASIN.construct(&s!("Heat Basin"), 1.10, 1.10, 0.72, 0, Props::BRAZIER);
        Den::NURSERY.construct(&s!("Glowcap Nursery"), 1.60, 0.86, 1.88, 0, Props::FLOWERBOX);
        Den::ARCH.construct(&s!("Memory Arch"), 2.85, 0.95, 3.30, 0, 0);
        Den::QUARRY_FLAG.construct(&s!("Deepwell Quarry Banner"), 1.76, 0.24, 2.31, 1, Props::BANNER);
        Den::NURSERY_FLAG.construct(&s!("Deepwell Nursery Banner"), 1.76, 0.24, 2.31, 1, Props::BANNER);
        Den::SPRING_FLAG.construct(&s!("Deepwell Spring Banner"), 1.76, 0.24, 2.31, 1, Props::BANNER);
        Den::KILN_FLAG.construct(&s!("Deepwell Kiln Banner"), 1.76, 0.24, 2.31, 1, Props::BANNER);
        Den::COUNCIL_FLAG.construct(&s!("Deepwell Council Banner"), 1.76, 0.24, 2.31, 1, Props::BANNER);
        Den::COMMONS_FLAG.construct(&s!("Deepwell Commons Banner"), 1.76, 0.24, 2.31, 1, Props::BANNER);
        Den::QUARRY_RUG.construct(&s!("Deepwell Quarry Carpet"), 0., 0., 0.025, 2, Props::RUG);
        Den::NURSERY_RUG.construct(&s!("Deepwell Nursery Carpet"), 0., 0., 0.025, 2, Props::RUG);
        Den::SPRING_RUG.construct(&s!("Deepwell Spring Carpet"), 0., 0., 0.025, 2, Props::RUG);
        Den::KILN_RUG.construct(&s!("Deepwell Kiln Carpet"), 0., 0., 0.025, 2, Props::RUG);
        Den::COUNCIL_RUG.construct(&s!("Deepwell Council Carpet"), 0., 0., 0.025, 2, Props::RUG);
        Den::COMMONS_RUG.construct(&s!("Deepwell Commons Carpet"), 0., 0., 0.025, 2, Props::RUG);
        Den::QUARRY_PIC.construct(&s!("Deepwell Quarry Painting"), 1.94, 0.20, 1.37, 1, 0);
        Den::NURSERY_PIC.construct(&s!("Deepwell Nursery Painting"), 1.94, 0.20, 1.37, 1, 0);
        Den::SPRING_PIC.construct(&s!("Deepwell Spring Painting"), 1.94, 0.20, 1.37, 1, 0);
        Den::KILN_PIC.construct(&s!("Deepwell Kiln Painting"), 1.94, 0.20, 1.37, 1, 0);
        Den::COUNCIL_PIC.construct(&s!("Deepwell Council Painting"), 1.94, 0.20, 1.37, 1, 0);
        Den::COMMONS_PIC.construct(&s!("Deepwell Commons Painting"), 1.94, 0.20, 1.37, 1, 0);
        Fin::init(&st.ID, arr![Den::PLAIN, Den::BRIGHT, Den::CLOTH, Den::MORE]);
        Fin::init(&st.FROM, arr![0, 16, 24, 40]);
        Fin::init(&st.SOLID, Arr::<Arr<Arr<f32>>>::new(256));
    }
    pub fn construct(self, n: &Str, w: f64, d: f64, h: f64, how: i32, instead: i32) {
        Fin::init(&self.name, n.clone());
        Fin::init(&self.w, w);
        Fin::init(&self.d, d);
        Fin::init(&self.h, h);
        Fin::init(&self.how, how);
        Fin::init(&self.instead, instead);
    }
    pub fn is(id: i32) -> bool { id == Den::PLAIN || id == Den::BRIGHT || id == Den::CLOTH || id == Den::MORE }
    pub fn page(self) -> i32 {
        let o: i32 = self.ordinal();
        if o < 16 { 0 } else if o < 24 { 1 } else if o < 40 { 2 } else { 3 }
    }
    /// The block of this piece, looking to a side (0 -x, 1 +x, 2 -z, 3 +z).
    pub fn voxel(self, side: i32) -> i32 {
        let q: i32 = self.page();
        Props::at_3(Den::st().ID[q], side, self.ordinal() - Den::st().FROM[q])
    }
    /// What a block of these numbers is.
    pub fn of(v: i32) -> Den {
        let id: i32 = v & 255;
        let k: i32 = v >> 10 & 15;
        let o: i32 = (if id == Den::PLAIN { 0 } else if id == Den::BRIGHT { 16 } else if id == Den::CLOTH { 24 } else { 40 }) + k;
        let l: Arr<Den> = Den::values();
        l[min(o, l.len() - 1)]
    }
    /// It has its model.
    pub fn ready(self) -> bool { !self.look.peek().is_null() }
    pub fn look(v: i32) -> Ref<gear::Look> { Den::of(v).look.get() }
    pub fn prepare(g: &Ref<Gear>) {
        for q in Den::values().iter() {
            q.look.set(Ref::NULL);
            let l: Ref<gear::Look> = g.den(q);
            if !l.is_null() && !l.far.peek().is_null() { q.look.set(l.clone()); }
        }
        if Den::count() > 0 {
            for id in Den::st().ID.iter() {
                Furniture::st().OWN.set(id, true);
                Blocks::open(id);
            }
        }
    }
    pub fn count() -> i32 {
        let mut n: i32 = 0;
        for q in Den::values().iter() {
            if q.ready() { n += 1; }
        }
        n
    }
    /// Where one bumps into it, turned to its side; only as far as its own block and a little beyond.
    pub fn boxes(v: i32) -> Arr<Arr<f32>> {
        let q: Den = Den::of(v);
        let side: i32 = v >> 8 & 3;
        let k: i32 = q.ordinal() << 2 | side;
        let b: Arr<Arr<f32>> = Den::st().SOLID[k].clone();
        if !b.is_null() { return b; }
        if q.how.get() > 0 { return Den::st().SOLID.put(k, Arr::<Arr<f32>>::new(0)); }
        let W: f64 = min(q.w.get(), 2.9) / 2. - 0.04;
        let D: f64 = min(q.d.get(), 2.9) / 2. - 0.04;
        let H: f64 = if q == Den::CHAIR { 0.5 } else if q == Den::STALL { 1. } else { min(q.h.get(), 2.) };
        let turn: bool = side < 2;
        let X: f64 = if turn { D } else { W };
        let Z: f64 = if turn { W } else { D };
        Den::st().SOLID.put(k, if q == Den::ARCH { Arr::<Arr<f32>>::new(0) } else { arr![arr![(0.5 - X) as f32, 0., (0.5 - Z) as f32, (0.5 + X) as f32,
            H as f32, (0.5 + Z) as f32]] })
    }
}

