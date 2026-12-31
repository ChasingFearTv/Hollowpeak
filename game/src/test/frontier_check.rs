#[allow(unused_imports)]
use crate::prelude::*;

#[derive(Default)]
#[repr(C)]
pub struct FrontierCheck {}
impl rt::Obj for FrontierCheck {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 443, name: "hp.FrontierCheck", above: &[] };
}
#[allow(dead_code)]
impl FrontierCheck {
    pub fn new() -> Ref<FrontierCheck> {
        let it = Ref::<FrontierCheck>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
    pub fn night(g: &Ref<Game>) -> bool {
        let value: f32 = g.sky.day.get();
        {
            let end = attempt(|| -> Flow<bool> {
                g.sky.day.set(1.);
                if g.can_rise(actor::Kind::BONELING) || !g.can_rise(actor::Kind::GRUK) { return Flow::Return(false); }
                g.sky.day.set(0.);
                return Flow::Return(g.can_rise(actor::Kind::BONELING));
                #[allow(unreachable_code)] Flow::On
            });
            g.sky.day.set(value);
            match end {
                Ok(Flow::On) => unreachable!(),
                Ok(Flow::Return(v)) => { return v; }
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) => e.throw(),
            }
        }
    }
    pub fn start_slam(p: &Ref<Player>) {
        p.morph.end();
        p.morph.start();
        while p.morph.body.peek().kind.get() != actor::Kind::GOLEM { p.morph.change(1); }
        p.morph.attack(true, false);
        p.morph.change(1);
    }
    pub fn incoming(g: &Ref<Game>, m: &Ref<Mob>) -> bool {
        let a: Ref<Actor> = g.player.peek().a.clone();
        let was: f64 = a.hp();
        let poison: f64 = a.poison();
        m.m.set_y(a.m.y());
        for i in 0..3 {
            if i == 0 { m.set_vis(0.); }
            if i == 1 {
                m.set_vis(1.);
                m.set_emerging(0.6);
            }
            if i == 2 {
                m.set_emerging(0.);
                g.mobs.remove(m);
            }
            for k in 0..3 {
                let b: Ref<actor::Blow> = actor::Blow::new();
                b.by.set(m.up_to::<Actor>().clone());
                b.magic.set(k == 1);
                b.bullet.set(k == 2);
                b.damage.set(4.);
                a.take(&b);
                a.venom(m.up_to::<Actor>(), 6.);
                if a.hp() != was || a.poison() != poison || g.hostile(m.up_to::<Actor>(), &a) { return false; }
            }
        }
        g.mobs.add(m.clone());
        m.can_attack_hero()
    }
    pub fn run_power(p: &Ref<Player>) -> Str {
        let form: Ref<Morph> = p.morph.clone();
        form.end();
        form.start();
        let name: Str = cat!(form.body.peek().kind.get(), " ", form.power_name());
        form.attack(true, false);
        name
    }
    pub fn panels(g: &Ref<Game>, x: i32, y: i32, z: i32) -> bool {
        for i in 0..128 { Hud::shape_label(Blocks::GLASS | i << 8); }
        for shape in arr![Blocks::S_PANEL_Z, Blocks::S_PANEL_X].iter() {
            let r: Ref<space::Ray> = space::Ray::new();
            r.x.set(x);
            r.y.set(y);
            r.z.set(z);
            r.v.set(Blocks::GLASS | shape << 8);
            g.world.get().set(x, y, z, r.v.get(), 0);
            if !Openings::window(r.v.get()) { return false; }
            Openings::window_2(g, &r);
            r.v.set(g.world.peek().get(x, y, z));
            if r.v.get() >> 8 & 127 < 122 || !Openings::window(r.v.get()) { return false; }
            Openings::window_2(g, &r);
            if g.world.peek().get(x, y, z) != Blocks::GLASS | shape << 8 { return false; }
        }
        true
    }
    pub fn objects(g: &Ref<Game>) -> bool {
        let mut count: i32 = 0;
        let meshes: Set<i32> = Set::new();
        for i in 256..Items::COUNT {
            if i == Items::WEAR || i == Items::TOOL || Items::st().DEF[i].is_null() { continue; }
            let look: Ref<gear::Look> = g.gear.of(&items::Stack::new_2(i, 1));
            if look.is_null() || look.mesh.peek().is_null() || look.size.get() <= 0. || !look.size.get().is_finite() { Ex::text(ExKind::Error,
                &cat!(cat!("Item ", i))).throw(); }
            if !meshes.add(look.mesh.peek().v.get().hash_code()) { Ex::text(ExKind::Error, &cat!(cat!("Duplicate item mesh ", i))).throw(); }
            count += 1;
        }
        println!("{}", &cat!("3D inventory models checked ", count));
        count > 100
    }
    pub fn surfaced(m: &Ref<Mob>) -> bool { m.emerging() == 0. }
    pub fn undead(m: &Ref<Mob>) {
        m.risen();
        m.set_emerging(1.);
    }
    pub fn expanded_catalog(g: &Ref<Game>, frame: &Fun<dyn Fn()>) -> bool {
        let mut blocks: i32 = 0;
        for id in 1..256 {
            if Items::placeable(id) {
                let l: Ref<gear::Look> = g.gear.of(&items::Stack::new_2(id, 1));
                if l.is_null() || l.mesh.peek().is_null() || !(l.size.get() > 0.) { Ex::text(ExKind::Error, &cat!(cat!("Block ", id))).throw(); }
                blocks += 1;
            }
        }
        for type_ in items::Type::values().iter() {
            let l: Ref<gear::Look> = g.gear.of(&items::Stack::new(&items::Tool::new(type_, 2, 0, 0)));
            if l.is_null() || l.mesh.peek().is_null() || !(l.size.get() > 0.) { Ex::text(ExKind::Error, &cat!(type_)).throw(); }
        }
        for slot in wear::Slot::values().iter() {
            let item: Ref<items::Stack> = items::Stack::new_1(&Wear::new(slot, 1, Rarity::COMMON, wear::Boon::NONE));
            let mut l: Ref<gear::Look> = g.gear.of(&item);
            {
                let mut i: i32 = 0;
                while l.is_null() && i < 120 {
                    (frame)();
                    l = g.gear.of(&item);
                    i += 1;
                }
            }
            if l.is_null() || l.mesh.peek().is_null() || !(l.size.get() > 0.) { Ex::text(ExKind::Error, &cat!(slot)).throw(); }
        }
        println!("{}", &cat!("Blocks ", blocks, ", tool families ", items::Type::values().len(), ", equipment slots ", wear::Slot::values().len()));
        true
    }
    pub fn wallet() -> bool {
        {
            let end = attempt(|| -> Flow<bool> {
                let mut old: Ref<Bag> = Bag::new(36);
                old.add(&items::Stack::new_2(Items::PESO, 243));
                for i in 0..2 {
                    let b: Output = Output::bytes();
                    old.write(&b.clone());
                    let fresh: Ref<Bag> = Bag::new_2(36, true);
                    fresh.read_into(&Input::of_arr(&b.to_byte_array()));
                    if !fresh.s[0].is_null() || fresh.count(Items::PESO) != 243 { return Flow::Return(false); }
                    old = fresh.clone();
                }
                return Flow::Return(old.take(Items::PESO, 240) && !old.take(Items::PESO, 4) && old.count(Items::PESO) == 3);
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => unreachable!(),
                Ok(Flow::Return(v)) => { return v; }
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => { Ex::caused(ExKind::Runtime, &e).throw(); }
                Err(e) => e.throw(),
            }
        }
    }
    pub fn health(p: &Ref<Player>) -> bool {
        p.limits();
        let max: f64 = p.a.max();
        p.grown.add(0, 1);
        p.limits();
        let ok: bool = max == 20. && p.a.max() == 21.;
        p.grown.sub(0, 1);
        p.limits();
        ok
    }
    pub fn main(args: &Arr<Str>) {
        let g: Ref<Gen> = Gen::new(&gen_::Shared::new(54321));
        let old: Ref<Gen> = Gen::new(&gen_::Shared::new_3(54321, Lands::WILD, gen_::Generation::CLASSIC));
        let n: Arr<i32> = Arr::<i32>::new(31);
        let mut towns: i32 = 0;
        let mut was: i32 = 0;
        let c: Ref<gen_::Col> = gen_::Col::new();
        for i in -100..100 {
            for j in -100..100 {
                g.land((i * 77) as f64, (j * 77) as f64, &c);
                if c.h.get() > (Blocks::SEA + 1) as f64 && c.mm.get() < 0.38 { n.add(c.bio.get(), 1); }
            }
        }
        println!("{}", &cat!(&n));
        for i in 20..31 {
            if n[i] == 0 { Ex::text(ExKind::Error, &cat!(i)).throw(); }
        }
        for i in -5..5 {
            for j in -5..5 {
                if !g.site(i, j).is_null() { towns += 1; }
                if !old.site(i, j).is_null() { was += 1; }
            }
        }
        println!("{}", &cat!("Town sites per 100 grid cells (new/old) ", towns, "/", was));
        if towns as f64 * 2.49 <= was as f64 { Ex::new(ExKind::Error).throw(); }
        let mut seen: i32 = 0;
        for biome in 20..31 {
            let mut found: bool = false;
            {
                let mut i: i32 = 0;
                while i < (if biome == 24 { 400 } else { 8 }) && !found {
                    // crystal ribs only stand at the rims of pools
                    let ck: Ref<Chunk> = Chunk::new(i, biome);
                    ck.bio.fill(biome as i8);
                    let cols: Arr<Ref<gen_::Col>> = Arr::<Ref<gen_::Col>>::new((Blocks::CS + 2) * (Blocks::CS + 2));
                    c.h.set((Blocks::SEA + 8) as f64);
                    c.edge.set(20.);
                    c.mm.set(0.);
                    c.bio.set(biome);
                    cols.fill(c.clone());
                    for k in 0..Blocks::CS * Blocks::CS { ck.T.get().set(Blocks::H * k + Blocks::SEA + 8, Blocks::GRASS as i16); }
                    Frontier::dress(&g, &ck, ck.cx.get() * Blocks::CS, ck.cz.get() * Blocks::CS, &cols);
                    for k in 0..Blocks::CS * Blocks::CS {
                        if ck.T.get()[Blocks::H * k + Blocks::SEA + 8] as i32 == Blocks::PATH { seen += 1; }
                        if ck.T.get()[Blocks::H * k + Blocks::SEA + 9] as i32 != Blocks::AIR { found = true; }
                    }
                    i += 1;
                }
            }
            if !found { Ex::text(ExKind::Error, &cat!(cat!("missing landmark ", biome))).throw(); }
        }
        println!("{}", &cat!("11 landmark variants generated. Trail cells ", seen));
        if seen == 0 { Ex::text(ExKind::Error, &cat!(s!("No paths"))).throw(); }
    }
}

