#[allow(unused_imports)]
use crate::prelude::*;

#[derive(Default)]
#[repr(C)]
pub struct UpdateCheck {}
impl rt::Obj for UpdateCheck {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 447, name: "hp.UpdateCheck", above: &[] };
}
#[allow(dead_code)]
impl UpdateCheck {
    pub fn new() -> Ref<UpdateCheck> {
        let it = Ref::<UpdateCheck>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
    pub fn styles() -> bool {
        let seen: Set<Str> = Set::new();
        for type_ in items::Type::values().iter() {
            let w: Ref<Weapon> = items::Tool::new(type_, 3, 0, 0).weapon.clone();
            let style: Ref<Style> = w.style();
            if !seen.add(style.name.clone()) || style.heavy.peek().len() == 0 || style.light.peek().len() == 0 { return false; }
            for attacks in List::of([style.light.get(), style.heavy.get()]).iter() {
                for a in attacks.slice() {
                    if a.from.get() >= a.clip.length.get() { return false; }
                }
            }
        }
        let rnd: Random = Random::new(15);
        let mut n: i32 = 0;
        for i in 0..200000 {
            if Rarity::roll(&rnd, 0.) == Rarity::LEGENDARY { n += 1; }
        }
        println!("{}", &cat!("Legendary drops per 200000 base rolls ", n));
        n > 50 && n < 155
    }
    pub fn identity() -> bool {
        let p: Ref<Person> = Person::new();
        if !p.copy().identity.peek().is_empty() { return false; }
        p.pronouns.set(s!("they/them"));
        p.identity.set(s!("Queer"));
        let q: Ref<Person> = p.copy();
        q.pronouns.peek().equals(&p.pronouns.get()) && q.identity.peek().equals(&p.identity.get()) && q.skin.get() == p.skin.get()
    }
    pub fn floors() -> bool {
        {
            let end = attempt(|| -> Flow<bool> {
                let mut count: i32 = 0;
                let mut worst: f64 = 0.;
                let mut bed: f64 = 1.;
                for key in Models::st().FLOOR.iter() {
                    let raw = Models::st().ALL.get(&key);
                    if raw.is_null() { continue; }
                    let v: Arr<f32> = raw.v.get();
                    let mut x: f64 = 1e5;
                    let mut z: f64 = x;
                    let mut X: f64 = -x;
                    let mut Z: f64 = -x;
                    for i in (0..v.len()).step_by(8) {
                        x = min(x, v[i] as f64);
                        X = max(X, v[i] as f64);
                        z = min(z, v[i + 2] as f64);
                        Z = max(Z, v[i + 2] as f64);
                    }
                    let low: Arr<f64> = arr![1e5, 1e5, 1e5, 1e5];
                    for i in (0..v.len()).step_by(8) {
                        let j: i32 = (if ((2. * v[i]) as f64) < x + X { 0 } else { 1 }) + (if ((2. * v[i + 2]) as f64) < z + Z { 0 } else { 2 });
                        low.set(j, min(low[j], v[i + 1] as f64));
                    }
                    low.sort();
                    let gap: f64 = (low[3] - low[0]) / max(X - x, Z - z);
                    if key.to_str().equals_ignore_case(&s!("bed")) { bed = gap; }
                    if gap > 0.015 { println!("{}", &cat!("Base ", key, " ", gap)); }
                    worst = max(worst, gap);
                    count += 1;
                }
                println!("{}", &cat!("Measured ", count, " floor models, greatest base gap ", worst, ", bed ", bed));
                return Flow::Return(count > 10 && bed < 0.003);
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => unreachable!(),
                Ok(Flow::Return(v)) => { return v; }
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Exception) => { Ex::caused(ExKind::Runtime, &e).throw(); }
                Err(e) => e.throw(),
            }
        }
    }
    pub fn wheel(g: &Ref<Game>) -> bool { g.player.peek().radial.open() }
    pub fn equip(g: &Ref<Game>) {
        let p: Ref<Perks> = g.player.peek().perks.clone();
        p.slots.add(Perk::STAG);
        p.slots.add(Perk::VEILED);
        p.pick(Perk::STAG);
    }
    pub fn spirit(g: &Ref<Game>) -> bool { g.player.peek().perks.guardian.get() == Perk::VEILED }
    pub fn storage(g: &Ref<Game>, x: i32, y: i32, z: i32) -> bool {
        for id in arr![Props::CRATE, Props::BARREL, Props::GOODS, Props::COFFIN, Props::SACKS, Blocks::CHEST].iter() {
            if !Openings::storage(id) { return false; }
        }
        g.world.get().set(x, y, z, Props::BARREL | Blocks::PLACED, 0);
        let bag: Ref<Bag> = g.chest(x, y, z);
        for s in bag.s.slice() {
            if !s.is_null() { return false; }
        }
        bag.s.set(0, items::Stack::new_2(Items::APPLE, 2));
        g.chest(x, y, z).s[0].n.get() == 2
    }
    pub fn window(g: &Ref<Game>, x: i32, y: i32, z: i32) -> bool {
        let r: Ref<space::Ray> = space::Ray::new();
        r.x.set(x);
        r.y.set(y);
        r.z.set(z);
        r.v.set(Blocks::GLASS | Blocks::PLACED);
        g.world.get().set(x, y, z, r.v.get(), 0);
        Openings::window_2(g, &r);
        r.v.set(g.world.peek().get(x, y, z));
        if r.v.get() >> 8 & 127 < 124 || !Openings::window(r.v.get()) { return false; }
        Openings::window_2(g, &r);
        g.world.peek().get(x, y, z) == Blocks::GLASS | Blocks::PLACED
    }
    pub fn sleep(g: &Ref<Game>, x: i32, y: i32, z: i32) -> bool {
        g.time.set(0.02);
        g.world.get().set(x, y, z, Blocks::BED, 0);
        g.world.get().set(x + 3, y, z, Blocks::DOOR | 1024, 0);
        let m: Ref<Mob> = Folk::appear(g, &arr![x, y, z, 0, -1, 0, 3, Job::VILLAGER.ordinal(), 125], 0, &Ref::NULL, &Ref::NULL, 2345);
        if m.is_null() { return false; }
        g.mobs.add(m.clone());
        m.life.get().step(0.02);
        m.animate(0.02);
        m.life.peek().reclining() && g.world.peek().get(x + 3, y, z) & 1024 == 0
    }
    pub fn barrel(g: &Ref<Game>, x: i32, y: i32, z: i32) { g.menu.chest(x, y, z); }
    pub fn lid(g: &Ref<Game>, x: i32, y: i32, z: i32) -> f64 { g.openings.value(g, x, y, z, false) }
    pub fn bumps(g: &Ref<Game>) -> bool {
        let a: Ref<Actor> = g.player.peek().a.clone();
        let m: Ref<Mob> = Mob::of(g, actor::Kind::HORSE, a.x(), a.y(), a.z());
        g.mobs.add(m.clone());
        Separation::resolve(g);
        let changed: bool = m.dist(&a) > 0.05;
        m.set_target(&a);
        m.provoked(&a);
        g.mobs.remove(&m);
        changed && m.target().is_null()
    }
    pub fn king(g: &Ref<Game>, x: i32, y: i32, z: i32) -> bool {
        let s: Ref<place::Site> = place::Site::new();
        s.x.set(x);
        s.y.set(y - 1);
        s.z.set(z);
        s.seed.set(32);
        s.key.set(987654);
        s.state.set(g.world.peek().gen_().S.planet.state(x as f64, z as f64, &Arr::NULL));
        s.type_.set(place::Type::MOUND);
        s.name.set(s!("Barrow of King Bell"));
        let p: Ref<Place> = Place::new(&g.world.peek().gen_(), &s, &gen_::Feature::new());
        g.peaceful.set(false);
        g.places.held_2(&p, true);
        let n: i32 = g.mobs.size();
        g.mobs.remove_if(|m: &Ref<Mob>| m.place.get() == p && m.lord());
        if g.mobs.size() != n - 1 || n < 2 { return false; }
        g.places.held_2(&p, true);
        g.places.held_2(&p, true);
        g.mobs.size() == n && (g.mobs.clone().filter(|m: &Ref<Mob>| m.lord() && m.kind.get() == actor::Kind::WRAITH
            && m.name.peek().equals(&s!("King Bell"))).size() as i64) == 1
    }
}

