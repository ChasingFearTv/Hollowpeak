#[allow(unused_imports)]
use crate::prelude::*;

/// Breaking and placing single blocks, felling trees, flowing water and growing saplings.
#[derive(Default)]
#[repr(C)]
pub struct Harvest {
    pub g: Fin<Ref<Game>>,
    pub flow: Fin<Deque<Arr<i32>>>,
    pub flow_t: Var<f64>,
    /// Planted saplings: x, y, z, seconds left.
    pub saplings: Fin<List<Arr<f64>>>,
    pub twice: Var<bool>,
}
impl rt::Obj for Harvest {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 257, name: "hp.Harvest", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.flow, to);
        rt::cycles::see(&self.saplings, to);
    }
}
/// What all of `Harvest` share.
#[derive(Default)]
pub struct HarvestStatics {
    pub SIDE: Fin<Arr<Arr<i32>>>,
    pub FULLB: Fin<Arr<Arr<f32>>>,
}
static HARVEST_STATICS: rt::shared::Statics<HarvestStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Harvest {
    #[inline]
    pub fn st() -> &'static HarvestStatics { HARVEST_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static HarvestStatics) {
        Fin::init(&st.SIDE, arr![arr![1, 0], arr![-1, 0], arr![0, 1], arr![0, -1]]);
        Fin::init(&st.FULLB, arr![arr![0., 0., 0., 1., 1., 1.]]);
    }
    pub fn new(g: &Ref<Game>) -> Ref<Harvest> {
        let it = Ref::<Harvest>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        Fin::init(&self.flow, Deque::new());
        Fin::init(&self.saplings, List::new());
        Fin::init(&self.g, g.clone());
    }
    pub fn color(id: i32) -> i32 {
        let m: Arr<i32> = Blocks::st().MAT[id].clone();
        if m.is_null() {
            match id {
                Blocks::FL_RED => { 0xffe04a3a_u32 as i32 }
                Blocks::FL_YELLOW => { 0xfff0c040_u32 as i32 }
                Blocks::FL_BLUE => { 0xff5a8ae0_u32 as i32 }
                Blocks::GLOWCAP | Blocks::BIGGLOW => { 0xff60e8d8_u32 as i32 }
                Blocks::TORCH | Blocks::LANTERN => { 0xffffb050_u32 as i32 }
                Blocks::DOOR | Blocks::LADDER => { 0xffa87840_u32 as i32 }
                _ => { 0xff6aa040_u32 as i32 }
            }
        } else { 0xff000000_u32 as i32 | m[0] << 16 | m[1] << 8 | m[2] }
    }
    /// How a block sounds when it goes, and when it is put down.
    pub fn gone(id: i32) -> Str {
        let k: i32 = Blocks::st().KIND[id] as i32;
        let t: i32 = Items::tool_for(id);
        if k == Blocks::K_PLANT as i32 || k == Blocks::K_LEAF as i32 { s!("dig_leaf") } else if id == Blocks::GLASS || id >= Blocks::LIB0
            && Library::kind(id) as i32 == 'G' as u16 as i32 { s!("break_glass") } else if t == 2 { s!("break_wood") } else if t == 3 { s!("dig_soil") } else { s!("break") }
    }
    pub fn laid(id: i32) -> Str {
        let k: i32 = Blocks::st().KIND[id] as i32;
        let t: i32 = Items::tool_for(id);
        if k == Blocks::K_PLANT as i32 || k == Blocks::K_LEAF as i32 { s!("dig_leaf") } else if t == 2 { s!("place_wood") } else if t == 3 { s!("dig_soil") } else { s!("place") }
    }
    /// What it sounds like to walk on something.
    pub fn step_sound(id: i32, wet: bool) -> Str {
        if wet { return s!("step_water"); }
        let k: i32 = Blocks::st().KIND[id] as i32;
        if k == Blocks::K_LEAF as i32 || k == Blocks::K_PLANT as i32 { return s!("step_leaves"); }
        if id >= Blocks::LIB0 {
            match rt::text::ch(Library::kind(id)) {
                'G' | 'I' | 'X' => { return s!("step_ice"); }
                'M' => { return s!("step_metal"); }
                'T' => { return s!("step_grass"); }
                _ => {}
            }
        }
        match id {
            Blocks::GRASS | Blocks::MOSS | Blocks::THATCH | Props::HAY => { s!("step_grass") }
            Blocks::DIRT | Blocks::TILTH => { s!("step_dirt") }
            Blocks::PATH => { s!("step_gravel") }
            Blocks::CLAY | Blocks::CAPFLESH | Blocks::STEMFLESH | Blocks::COMB => { s!("step_mud") }
            Blocks::SAND => { s!("step_sand") }
            Blocks::SNOW => { s!("step_snow") }
            Blocks::ICE | Blocks::GLASS => { s!("step_ice") }
            Blocks::WOOL | Blocks::WOOL_RED | Blocks::WOOL_BLUE | Blocks::WOOL_GOLD | Blocks::BED | Props::RUG => { s!("step_cloth") }
            Blocks::M_IRON | Blocks::M_GOLD | Blocks::M_COPPER | Blocks::M_DIAMOND | Blocks::HOARD => { s!("step_metal") }
            Blocks::AIR => { s!("step_grass") }
            _ if waterbeds::is(id) => { Harvest::step_sound(waterbeds::family(id), wet) }
            _ => {
                if Items::tool_for(id) == 2 { s!("step_wood") } else if Items::tool_for(id) == 3 { s!("step_dirt") } else { s!("step_stone") }
            }
        }
    }
    /// Something hits a block: a pick rings on rock, a fist only thuds, and ore answers with a clear note.
    pub fn strike(&self, id: i32, t: &Ref<items::Tool>, x: f64, y: f64, z: f64) {
        let need: i32 = Items::tool_for(id);
        let mut p: f64 = 0.93 + self.g.rnd.next_double() * 0.14;
        let bare: bool = t.is_null();
        let pick: bool = !bare && (t.type_.get() == items::Type::PICK || t.type_.get() == items::Type::HAMMER);
        if bare && need == 1 {
            self.g.sound.at(&s!("fist_stone"), x, y, z, 0.75, p);
            return;
        }
        if bare && need == 2 {
            self.g.sound.at(&s!("fist_wood"), x, y, z, 0.8, p);
            return;
        }
        let s: Str = Harvest::dig_sound(id);
        let hard: f64 = Items::hardness(id);
        if need == 1 {
            p *= max(0.86, 1.06 - hard * 0.035) * (if !bare && t.type_.get() == items::Type::HAMMER { 0.8 } else { 1. });
        }
        self.g.sound.at(&s, x, y, z, if need == 1 && !pick { 0.5 } else { 0.85 }, p);
        if need != 1 { return; }
        if self.g.rnd.next_int_below(3) > 0 { self.g.sound.at(&s!("chips"), x, y, z, 0.30, 0.9 + self.g.rnd.next_double() * 0.3); }
        if id >= Blocks::COAL && id <= Blocks::AMBER && id != Blocks::COAL || id >= Blocks::NIGHTGLASS
            && id <= Blocks::PESO_DEEP { self.g.sound.at(&s!("clink"), x, y, z, 0.16, 1.25 + self.g.rnd.next_double() * 0.2); }
        if self.g.world.peek().light(x, y + 0.5, z)[0] < 0.25 { self.g.sound.at(&s!("mine_echo"), x, y, z, 0.28, p); }
    }
    pub fn dig_sound(id: i32) -> Str {
        let t: i32 = Items::tool_for(id);
        let k: i32 = Blocks::st().KIND[id] as i32;
        if k == Blocks::K_PLANT as i32 || k == Blocks::K_LEAF as i32 { s!("dig_leaf") } else if t == 3 { s!("dig_soil") } else if t == 2 { s!("dig_wood") } else if t == 0 { s!("place") } else if Harvest::metal(id) { s!("dig_metal") } else { s!("dig_stone") }
    }
    /// Blocks that ring.
    pub fn metal(id: i32) -> bool {
        let n: Str = if Items::st().DEF[id].is_null() { s!("") } else { Items::st().DEF[id].name.to_lower_case() };
        n.contains(&s!("anvil")) || n.contains(&s!("iron")) || n.contains(&s!("copper")) || n.contains(&s!("gold")) || n.contains(&s!("lantern"))
    }
    pub fn chips(&self, x: i32, y: i32, z: i32, id: i32, n: i32) {
        let c: i32 = Harvest::color(id);
        for i in 0..n {
            let px: f64 = x as f64 + self.g.rnd.next_double();
            let py: f64 = y as f64 + self.g.rnd.next_double();
            let pz: f64 = z as f64 + self.g.rnd.next_double();
            let leaf: bool = Blocks::st().KIND[id] as i32 == Blocks::K_LEAF as i32 || Blocks::st().KIND[id] as i32 == Blocks::K_PLANT as i32;
            self.g.fx.add(if leaf { Fx::LEAF } else { Fx::CHUNK }, px, py, pz, (px - x as f64 - 0.5) * 3., 1. + self.g.rnd.next_double() * 2.,
                (pz - z as f64 - 0.5) * 3., if leaf { 0.12 } else { 0.06 + self.g.rnd.next_double() * 0.07 }, 0.6 + self.g.rnd.next_double() * 0.6,
                self.shade(c), 0., (if leaf { 3 } else { 12 }) as f64, if leaf { 2. } else { 0.5 });
        }
        if Blocks::st().KIND[id] as i32 != Blocks::K_PLANT as i32 {
            self.g.fx.burst(Fx::PUFF, 4, x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5, 0.3, 0.8, 0.5, 0.5, c & 0xffffff | 0x60000000, 0., 0.);
        }
    }
    pub fn shade(&self, c: i32) -> i32 {
        let k: f64 = 0.8 + self.g.rnd.next_double() * 0.35;
        0xff000000_u32 as i32 | (min(255., (c >> 16 & 255) as f64 * k) as i32) << 16 | (min(255., (c >> 8 & 255) as f64 * k) as i32) << 8 | min(255.,
            (c & 255) as f64 * k) as i32
    }
    /// Breaks a voxel the way a tool would. items is false when the tool is too weak to get anything out of it.
    pub fn break_at(&self, x: i32, y: i32, z: i32, t: &Ref<items::Tool>, items: bool) {
        if self.g.world.peek().id(x, y, z) == Blocks::CHEST && Fiend::trap(&self.g, x, y, z) { return; }
        if self.g.delve.fast(x, y, z) { return; }
        let w: Ref<World> = self.g.world.get();
        let v: i32 = w.get(x, y, z);
        let id: i32 = Blocks::what(v);
        if id == Blocks::AIR || id == Blocks::WATER || id == Blocks::LAVA || id == Blocks::BEDROCK { return; }
        let luck: i32 = if !t.is_null() && t.gem.get() == 5 { 1 } else { 0 };
        self.twice.set(!t.is_null() && Growth::ore(id) > 0. && v & Blocks::PLACED == 0
            && self.g.rnd.next_double() < Charm::PROSPECT.part(t.charm(Charm::PROSPECT)));
        let smelt: bool = !t.is_null() && t.gem.get() == 2;
        w.begin();
        if Blocks::st().KIND[id] as i32 == Blocks::K_TRUNK as i32 && id != Blocks::CACTUS && v & Blocks::PLACED == 0 { self.fell(x, y, z, luck); } else {
            if Openings::storage(v) { self.g.spill(x, y, z); }
            self.remove(x, y, z, v);
            if items { self.give(v, x, y, z, luck, smelt); }
            if id == Blocks::DOOR {
                let o: i32 = if v >> 8 & 8 != 0 { -1 } else { 1 };
                if w.id(x, y + o, z) == Blocks::DOOR { self.remove(x, y + o, z, 0); }
            }
            if Home::as_(id) == Blocks::FURNACE { self.g.spill_furnace(x, y, z); }
            if id == Blocks::CACTUS && w.id(x, y + 1, z) == Blocks::CACTUS { self.break_at(x, y + 1, z, t, items); }
        }
        self.above(x, y, z);
        w.end();
        self.g.sound.at(&Harvest::gone(id), x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5, 0.8, 0.9 + self.g.rnd.next_double() * 0.2);
        self.chips(x, y, z, id, if Blocks::st().KIND[id] as i32 == Blocks::K_PLANT as i32 { 5 } else { 16 });
    }
    pub fn above(&self, x: i32, y: i32, z: i32) {
        let u: i32 = self.g.world.peek().get(x, y + 1, z);
        let id: i32 = u & 255;
        let k: i32 = Blocks::st().KIND[id] as i32;
        // a water plant goes with the bed it stands on
        if id == Blocks::WATER && u >> 8 & 127 != 0 { self.g.world.get().set(x, y + 1, z, Blocks::WATER, 0); }
        if k == Blocks::K_PLANT as i32 && id != Blocks::STALAC && id != Blocks::GLOWFRUIT && id != Blocks::PALMTOP || id == Blocks::TORCH
            || id == Blocks::LANTERN || Props::is(id) && !Props::hangs(id) {
            self.remove(x, y + 1, z, u);
            self.give(u, x, y + 1, z, 0, false);
            self.above(x, y + 1, z);
        }
    }
    pub fn give(&self, v: i32, x: i32, y: i32, z: i32, luck: i32, smelt: bool) {
        if self.g.creative.get() { return; }
        let cards: Ref<Perks> = self.g.player.peek().perks.clone();
        if cards.lucky_stone(v) {
            self.g.drop_(&items::Stack::new_2(Items::PESO, 1 + self.g.rnd.next_int_below(2)), x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5, 0., 2.6, 0.);
        }
        for d in Items::drops(v, &self.g.rnd, luck).iter() {
            if d[1] > 0 {
                let mut id: i32 = d[0];
                {
                    let was = d[1]; d.set(1, was + cards.more(v, id) * max(1, if v & 255 == Blocks::PESO_ORE
                        || v & 255 == Blocks::PESO_DEEP { d[1] } else { 1 }));
                };
                if smelt && Items::smelt(id) != 0 && id != Blocks::SAND && id != Blocks::CLAY && id != Blocks::COBBLE { id = Items::smelt(id); }
                self.g.drop_(&items::Stack::new_2(id, if self.twice.get() { d[1] * 2 } else { d[1] }), x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5,
                    self.g.rnd.next_gaussian() * 0.8, 2.2, self.g.rnd.next_gaussian() * 0.8);
            }
        }
    }
    /// Clears a voxel and lets neighbouring water run in.
    pub fn remove(&self, x: i32, y: i32, z: i32, v: i32) {
        self.g.world.get().set(x, y, z, Blocks::AIR, if Blocks::smooth(v) { -128 } else { 0 });
        self.wake(x, y, z);
    }
    pub fn wake(&self, x: i32, y: i32, z: i32) {
        let w: Ref<World> = self.g.world.get();
        if w.id(x, y + 1, z) == Blocks::WATER {
            self.flow.add(arr![x, y, z, 0]);
            return;
        }
        for d in Harvest::st().SIDE.slice() {
            if w.id(x + d[0], y, z + d[1]) == Blocks::WATER {
                self.flow.add(arr![x, y, z, 1]);
                return;
            }
        }
    }
    pub fn fell(&self, x: i32, y: i32, z: i32, luck: i32) {
        let w: Ref<World> = self.g.world.get();
        let id: i32 = w.id(x, y, z);
        let seen: Set<i64> = Set::new();
        let q: Deque<Arr<i32>> = Deque::new();
        let trunk: List<Arr<i32>> = List::new();
        q.add(arr![x, y, z]);
        seen.add(Game::key(x, y, z));
        while !q.is_empty() && trunk.size() < 700 {
            let c: Arr<i32> = q.poll();
            trunk.add(c.clone());
            for a in -1..=1 {
                for b in -1..=1 {
                    for d in -1..=1 {
                        let X: i32 = c[0] + a;
                        let Y: i32 = c[1] + b;
                        let Z: i32 = c[2] + d;
                        if Y < y || hypot((X - x) as f64, (Z - z) as f64) > 9. { continue; }
                        let v: i32 = w.get(X, Y, Z);
                        if v & 255 == id && v & Blocks::PLACED == 0 && seen.add(Game::key(X, Y, Z)) { q.add(arr![X, Y, Z]); }
                    }
                }
            }
        }
        let l: Deque<Arr<i32>> = Deque::new();
        for c in trunk.iter() { l.add(arr![c[0], c[1], c[2], 0]); }
        let leaves: List<Arr<i32>> = List::new();
        while !l.is_empty() && leaves.size() < 5000 {
            let c: Arr<i32> = l.poll();
            if c[3] >= 6 { continue; }
            for k in 0..6 {
                let X: i32 = c[0] + (if k == 0 { 1 } else if k == 1 { -1 } else { 0 });
                let Y: i32 = c[1] + (if k == 2 { 1 } else if k == 3 { -1 } else { 0 });
                let Z: i32 = c[2] + (if k == 4 { 1 } else if k == 5 { -1 } else { 0 });
                let i: i32 = w.id(X, Y, Z);
                if Blocks::st().KIND[i] as i32 != Blocks::K_LEAF as i32 && i != Blocks::GLOWFRUIT && i != Blocks::PALMTOP || !seen.add(Game::key(X, Y,
                    Z)) { continue; }
                leaves.add(arr![X, Y, Z, i]);
                l.add(arr![X, Y, Z, c[3] + 1]);
            }
        }
        for c in trunk.iter() {
            w.set(c[0], c[1], c[2], Blocks::AIR, 0);
            if self.g.rnd.next_int_below(3) == 0 { self.chips(c[0], c[1], c[2], id, 3); }
        }
        let a: f64 = self.g.player.peek().a.yaw();
        let dx: f64 = a.sin();
        let dz: f64 = a.cos();
        for c in leaves.iter() {
            w.set(c[0], c[1], c[2], Blocks::AIR, 0);
            if self.g.rnd.next_int_below(1 + leaves.size() / 260) == 0 {
                let h: f64 = (c[1] - y) as f64 * 0.28;
                let col: i32 = self.shade(if Blocks::st().KIND[c[3]] as i32 == Blocks::K_LEAF as i32 { Harvest::color(c[3]) } else { 0xff6aa040_u32 as i32 });
                for k in 0..2 {
                    self.g.fx.add(Fx::LEAF, c[0] as f64 + self.g.rnd.next_double(), c[1] as f64 + self.g.rnd.next_double(), c[2] as f64
                        + self.g.rnd.next_double(), dx * h + self.g.rnd.next_gaussian(), -0.4 + self.g.rnd.next_gaussian() * 0.6, dz * h
                        + self.g.rnd.next_gaussian(), 0.2, 1.8 + self.g.rnd.next_double() * 1.6, col, 0., 2.4, 0.8);
                }
            }
            if c[3] == Blocks::GLOWFRUIT {
                self.g.drop_(&items::Stack::new_2(Blocks::GLOWFRUIT, 1), c[0] as f64 + 0.5, c[1] as f64 + 0.5, c[2] as f64 + 0.5, 0., 0., 0.);
            }
        }
        if !self.g.creative.get() {
            let item: i32 = Items::drops(id, &self.g.rnd, 0)[0][0];
            let mut logs: i32 = trunk.size() + (if luck > 0 { trunk.size() / 3 } else { 0 });
            {
                let mut i: i32 = 0;
                while logs > 0 {
                    let n: i32 = min(logs, 4);
                    logs -= n;
                    let c: Arr<i32> = trunk.get(min(trunk.size() - 1, i * 4));
                    self.g.drop_(&items::Stack::new_2(item, n), c[0] as f64 + 0.5, c[1] as f64 + 0.5, c[2] as f64 + 0.5, dx * (1. + i as f64 * 0.6)
                        + self.g.rnd.next_gaussian() * 0.4, 1., dz * (1. + i as f64 * 0.6) + self.g.rnd.next_gaussian() * 0.4);
                    i += 1;
                }
            }
            if !leaves.is_empty() {
                let fruit: i32 = leaves.at(0)[3];
                if fruit == Blocks::L_OAK || fruit == Blocks::L_CHERRY {
                    self.g.drop_(&items::Stack::new_2(Items::APPLE, 1 + self.g.rnd.next_int_below(3)), x as f64 + 0.5, (y + 2) as f64, z as f64 + 0.5,
                        self.g.rnd.next_gaussian(), 3., self.g.rnd.next_gaussian());
                }
                self.g.drop_(&items::Stack::new_2(Blocks::SAPLING, 1 + self.g.rnd.next_int_below(2)), x as f64 + 0.5, (y + 1) as f64, z as f64 + 0.5,
                    self.g.rnd.next_gaussian(), 3., self.g.rnd.next_gaussian());
                self.g.drop_(&items::Stack::new_2(Items::STICK, 1 + self.g.rnd.next_int_below(4)), x as f64 + 0.5, y as f64 + 1.5, z as f64 + 0.5,
                    self.g.rnd.next_gaussian(), 3., self.g.rnd.next_gaussian());
            }
        }
        if trunk.size() > 2 {
            for m in self.g.mobs.look() {
                let mut old: Ref<Fiend> = Default::default();
                if m.bind_to(&mut old) && hypot(m.m.x() - x as f64, m.m.z() - z as f64) < 30. { old.felled(); }
            }
            self.g.sound.at(&s!("tree"), x as f64, (y + 2) as f64, z as f64, 1., 0.9 + self.g.rnd.next_double() * 0.2);
            self.g.later(0.7, &{
                let this = me(self);
                fun!(move || {
                    this.g.sound.at(&s!("fall"), x as f64 + dx * 3., y as f64, z as f64 + dz * 3., 1., 0.9 + this.g.rnd.next_double() * 0.2);
                })
            });
            self.g.goal(&s!("tree"));
            self.g.player.peek().growth.gain(Growth::TREE);
        }
    }
    /// The collision panel changes sides immediately, before the visual swing finishes.
    pub fn door(&self, x: i32, y: i32, z: i32) -> bool {
        let w: Ref<World> = self.g.world.get();
        let v: i32 = w.get(x, y, z);
        if v & 255 != Blocks::DOOR { return false; }
        let other_y: i32 = y + (if v & 2048 == 0 { 1 } else { -1 });
        let other: i32 = w.get(x, other_y, z);
        let paired: bool = other & 255 == Blocks::DOOR && (v ^ other) & 2048 != 0;
        let bottom: i32 = if paired { min(y, other_y) } else { y };
        let next: i32 = v ^ 1024;
        if !self.clear_panel(x, bottom, z, if paired { 2 } else { 1 }, &Blocks::boxes(next)[0].clone()) { return false; }
        let opening: bool = next & 1024 != 0;
        self.g.openings.change(&self.g, x, bottom, z, opening);
        w.begin();
        w.set(x, y, z, next, 0);
        if paired { w.set(x, other_y, z, other ^ 1024, 0); }
        w.end();
        self.g.sound.at(&(if opening { s!("door_open") } else { s!("door") }), x as f64 + 0.5, y as f64, z as f64 + 0.5, 0.8, 0.96
            + self.g.rnd.next_double() * 0.08);
        true
    }
    // Slide along the old panel, just far enough to clear the nearest face of the
    // new one. Never lift the actor into the lintel or push a crowd through a wall.
    pub fn clear_panel(&self, x: i32, y: i32, z: i32, height: i32, box_: &Arr<f32>) -> bool {
        let x0: f64 = (x as f32 + box_[0]) as f64;
        let x1: f64 = (x as f32 + box_[3]) as f64;
        let z0: f64 = (z as f32 + box_[2]) as f64;
        let z1: f64 = (z as f32 + box_[5]) as f64;
        let mut occupant: Ref<Actor> = Ref::NULL;
        {
            let mut i: i32 = -1;
            while i < self.g.mobs.size() {
                'c1: {
                    let a: Ref<Actor> = if i < 0 { self.g.player.peek().a.clone() } else { self.g.mobs.get(i).up_to::<Actor>().clone() };
                    let m: Ref<Mover> = a.m.clone();
                    if a.dead() || m.y() + m.h() <= y as f64 || m.y() >= (y + height) as f64 || m.x() + m.w() <= x0 || m.x() - m.w() >= x1 || m.z()
                        + m.w() <= z0 || m.z() - m.w() >= z1 { break 'c1; }
                    let mut mob: Ref<Mob> = Default::default();
                    if !occupant.is_null() || a.sitting() || a.bind_to(&mut mob) && mob.slumber() > 0. { return false; }
                    occupant = a.clone();
                }
                i += 1;
            }
        }
        if occupant.is_null() { return true; }
        let m: Ref<Mover> = occupant.m.clone();
        let mut px: f64 = m.x();
        let mut pz: f64 = m.z();
        let gap: f64 = m.w() + 0.001;
        if x1 - x0 < z1 - z0 { px = if px < (x0 + x1) * 0.5 { x0 - gap } else { x1 + gap }; } else { pz = if pz < (z0 + z1) * 0.5 { z0 - gap } else { z1
            + gap }; }
        if !m.free_3(px, m.y(), pz) { return false; }
        {
            let mut i: i32 = -1;
            while i < self.g.mobs.size() {
                'c2: {
                    let a: Ref<Actor> = if i < 0 { self.g.player.peek().a.clone() } else { self.g.mobs.get(i).up_to::<Actor>().clone() };
                    if a == occupant || a.dead() || a.y() + a.m.h() <= m.y() || a.y() >= m.y() + m.h() { break 'c2; }
                    if hypot(px - a.x(), pz - a.z()) < m.w() + a.m.w() { return false; }
                }
                i += 1;
            }
        }
        m.set_x(px);
        m.set_z(pz);
        true
    }
    /// Places one voxel; the ground right below is levelled so nothing floats or sinks in. Returns false when the spot is taken.
    pub fn place(&self, x: i32, y: i32, z: i32, v: i32, check: bool) -> bool {
        let w: Ref<World> = self.g.world.get();
        let old: i32 = w.get(x, y, z);
        let k: i32 = Blocks::st().KIND[old & 255] as i32;
        if y < 1 || y >= Blocks::H - 1 || !(k == Blocks::K_AIR as i32 || k == Blocks::K_FLUID as i32 || k == Blocks::K_PLANT as i32
            || k == Blocks::K_LEAF as i32) || check && self.blocked(x, y, z, v) { return false; }
        let id: i32 = Blocks::what(v);
        let mut below: i32 = w.get(x, y - 1, z);
        w.begin();
        if Blocks::st().KIND[id] as i32 == Blocks::K_SMOOTH as i32 && v & Blocks::PLACED == 0 { w.set(x, y, z, v, 70); } else {
            if Blocks::st().KIND[id] as i32 == Blocks::K_CUBE as i32 || Blocks::st().KIND[id] as i32 == Blocks::K_SMOOTH as i32 { self.settle(x, y, z); }
            below = w.get(x, y - 1, z);
            if Blocks::smooth(below) { w.set(x, y - 1, z, below, 60); }
            w.set(x, y, z, v, if Blocks::smooth(below) { -60 } else { 0 });
        }
        w.end();
        if id == Blocks::SAPLING {
            self.saplings.add(arr![x as f64, y as f64, z as f64, (150 + self.g.rnd.next_int_below(120)) as f64]);
        }
        true
    }
    /// Closes the gap under a single block on uneven ground: soil comes up to meet it.
    pub fn settle(&self, x: i32, y: i32, z: i32) {
        if Blocks::st().CUBIC.get() { return; }
        let w: Ref<World> = self.g.world.get();
        let under: i32 = w.get(x, y - 1, z);
        let h: f64 = Settle::surface(&Fun::of(std::sync::Arc::new(w.clone())), x, y, z);
        if !Blocks::smooth(under) && !(h > y as f64 - 1.25) { return; }
        let foot: Set<i64> = Set::of([Settle::key(x, z)]);
        let l: List<Arr<i32>> = List::new();
        if !Blocks::smooth(under) { Settle::column(&Fun::of(std::sync::Arc::new(w.clone())), x, z, y, y as f64 + Settle::LAP, &l); }
        for e in Settle::heights(&Fun::of(std::sync::Arc::new(w.clone())), &foot, y, settle::Reach::BLOCK).entries().iter() {
            Settle::column(&Fun::of(std::sync::Arc::new(w.clone())), (e.get_key() >> 32) as i32, (e.get_key() as i32), y, e.get_value(), &l);
        }
        for c in l.iter() { w.set(c[0], c[1], c[2], c[3], c[4]); }
    }
    pub fn blocked(&self, x: i32, y: i32, z: i32, v: i32) -> bool {
        for b in (if Blocks::smooth(v) { Harvest::st().FULLB.clone() } else { Blocks::boxes(v) }).iter() {
            let x0: f64 = (x as f32 + b[0]) as f64;
            let y0: f64 = (y as f32 + b[1]) as f64;
            let z0: f64 = (z as f32 + b[2]) as f64;
            let x1: f64 = (x as f32 + b[3]) as f64;
            let y1: f64 = (y as f32 + b[4]) as f64;
            let z1: f64 = (z as f32 + b[5]) as f64;
            {
                let mut i: i32 = -1;
                while i < self.g.mobs.size() {
                    'c3: {
                        let a: Ref<Actor> = if i < 0 { self.g.player.peek().a.clone() } else { self.g.mobs.get(i).up_to::<Actor>().clone() };
                        if a.dead() { break 'c3; }
                        if a.m.x() + a.m.w() > x0 && a.m.x() - a.m.w() < x1 && a.m.y() + a.m.h() > y0 + 0.02 && a.m.y() < y1 - 0.05 && a.m.z() + a.m.w() > z0
                            && a.m.z() - a.m.w() < z1 { return true; }
                    }
                    i += 1;
                }
            }
        }
        false
    }
    pub fn update(&self, dt: f64) {
        self.flow_t.add(dt);
        if self.flow_t.get() > 0.16 && !self.flow.is_empty() {
            self.flow_t.set(0.);
            let w: Ref<World> = self.g.world.get();
            w.begin();
            let n: i32 = self.flow.size();
            {
                let mut i: i32 = 0;
                while i < n && i < 160 {
                    'c4: {
                        let c: Arr<i32> = self.flow.poll();
                        let o: i32 = w.id(c[0], c[1], c[2]);
                        if o != Blocks::AIR && Blocks::st().KIND[o] as i32 != Blocks::K_PLANT as i32 { break 'c4; }
                        w.set(c[0], c[1], c[2], Blocks::WATER, 0);
                        let b: i32 = w.id(c[0], c[1] - 1, c[2]);
                        if b == Blocks::AIR || Blocks::st().KIND[b] as i32 == Blocks::K_PLANT as i32 { self.flow.add(arr![c[0], c[1] - 1, c[2],
                            0]); } else if c[3] < 6 && b != Blocks::WATER {
                            for d in Harvest::st().SIDE.slice() {
                                let s: i32 = w.id(c[0] + d[0], c[1], c[2] + d[1]);
                                if s == Blocks::AIR || Blocks::st().KIND[s] as i32 == Blocks::K_PLANT as i32 { self.flow.add(arr![c[0] + d[0], c[1], c[2]
                                    + d[1], c[3] + 1]); }
                            }
                        }
                    }
                    i += 1;
                }
            }
            w.end();
        }
        for i in (0..=self.saplings.size() - 1).rev() {
            let s: Arr<f64> = self.saplings.get(i);
            if !self.g.world.peek().ready(s[0], s[2]) { continue; }
            s.sub(3, dt);
            let x: i32 = s[0] as i32;
            let y: i32 = s[1] as i32;
            let z: i32 = s[2] as i32;
            if self.g.world.peek().id(x, y, z) != Blocks::SAPLING {
                self.saplings.remove_at(i);
                continue;
            }
            if s[3] > 0. { continue; }
            self.saplings.remove_at(i);
            self.grow(x, y, z);
        }
    }
    pub fn grow(&self, x: i32, y: i32, z: i32) {
        let t: Ref<gen_::Tree> = gen_::Tree::new();
        t.x.set(x);
        t.y.set(y - 1);
        t.z.set(z);
        t.seed.set(self.g.rnd.next_int_below(1000000));
        let b: i32 = max(0, self.g.world.peek().biome(x as f64, z as f64));
        t.t.set(match b {
            1 => { s!("birch") }
            2 => { s!("autumn") }
            3 => { s!("cherry") }
            7 | 8 | 9 => { s!("pine") }
            _ => { if self.g.rnd.next_int_below(3) == 0 { s!("birch") } else { s!("oak") } }
        });
        let w: Ref<World> = self.g.world.get();
        w.begin();
        w.set(x, y, z, Blocks::AIR, 0);
        Gen::grow_tree(&t, &{
            let w = w.clone();
            fun!(move |a: i32, c: i32, d: i32, v: i32| {
                let k: i32 = Blocks::st().KIND[w.id(a, c, d)] as i32;
                if k == Blocks::K_AIR as i32 || k == Blocks::K_PLANT as i32 || k == Blocks::K_LEAF as i32
                    && Blocks::st().KIND[v & 255] as i32 == Blocks::K_TRUNK as i32 { w.set(a, c, d, v, 0); }
            })
        });
        w.end();
        self.g.fx.burst(Fx::LEAF, 40, x as f64 + 0.5, (y + 3) as f64, z as f64 + 0.5, 1.5, 2., 0.2, 1.6, 0xff6ab040_u32 as i32, 0., 2.);
        self.g.sound.at(&s!("dig_leaf"), x as f64, (y + 2) as f64, z as f64, 1., 0.7);
    }
}

