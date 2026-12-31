#[allow(unused_imports)]
use crate::prelude::*;

/// Package-private game state checked by the scripted riding scene.
pub struct HorseCheck;
#[allow(dead_code)]
impl HorseCheck {
    pub fn mounted(p: &Ref<Player>) -> bool { p.riding.mounted() }
    pub fn speed(m: &Ref<Mob>) -> f64 { m.horse.peek().speed.get() }
    pub fn sleep(g: &Ref<Game>, m: &Ref<Mob>) { Tame::dose(g, m); }
    pub fn legacy(g: &Ref<Game>) -> bool {
        // Reproduce the original format in the test directory without the horse extension.
        let dir: Path = crate::hand::own_folder(&Path::of(&s!("test-home")), &s!("legacy-"));
        g.pets.save(&dir);
        {
            let file = dir.resolve(&s!("pets.dat"));
            let all = Files::read_all_bytes(&file);
            Files::write(&file, &Arr::from_vec(all.slice()[..(all.len() - 4 - 40 * g.pets.list.size()) as usize].to_vec()));
        }
        let pets: Ref<tame::All> = tame::All::new(g);
        pets.load(&dir);
        let old: Ref<Mob> = pets.list.get(0);
        let speed: f64 = old.horse.peek().speed.get();
        pets.load(&dir);
        pets.list.size() == 2 && old.name.peek().equals(&g.pets.list.at(0).name.get()) && old.tint_a.get() == g.pets.list.at(0).tint_a.get()
            && speed == pets.list.at(0).horse.peek().speed.get() && speed >= 9.4 && !old.horse.peek().young()
    }
    pub fn inherited(a: &Ref<Mob>, b: &Ref<Mob>, f: &Ref<Mob>) -> bool {
        f.scale() <= 0.4 * min(a.scale(), b.scale()) && f.m.h() == f.scale() * f.kind.get().h.get() && (f.tint_a.get() == a.tint_a.get()
            || f.tint_a.get() == b.tint_a.get()) && (f.tint_b.get() == a.tint_b.get() || f.tint_b.get() == b.tint_b.get()) && f.horse.peek().speed.get() >= 9.4
            && f.horse.peek().speed.get() <= 14.4 && f.horse.peek().jump.get() >= 7.3 && f.horse.peek().jump.get() <= 11.6
    }
    pub fn resting(a: &Ref<Mob>, b: &Ref<Mob>, child: &Ref<Mob>) -> bool {
        a.horse.peek().rest.get() > 0. && b.horse.peek().rest.get() > 0. && child.horse.peek().young() && !child.horse.peek().ready(child)
    }
    pub fn traits(g: &Ref<Game>) -> Str {
        let s: Text = Text::new();
        for m in g.pets.list.look() {
            s.append(&cat!(m.name.get(), "/", m.scale(), "/", m.horse.peek().speed.get(), "/", m.horse.peek().jump.get(), "/", m.tint_a.get(), "/",
                m.tint_b.get(), "/", m.horse.peek().young(), "/", m.horse.peek().rest.get() > 0.));
        }
        s.to_str()
    }
    pub fn grow(g: &Ref<Game>) -> bool {
        let child: Ref<Mob> = g.pets.list.get(2);
        for m in g.pets.list.look() { m.horse.peek().tick(m, 1201.); }
        child.scale() == child.horse.peek().adult_scale.get() && !child.horse.peek().young() && g.pets.list.at(0).horse.peek().rest.get() == 0.
    }
}

