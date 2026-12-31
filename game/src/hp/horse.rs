#[allow(unused_imports)]
use crate::prelude::*;

/// A horse's build and colouring belong to the individual, even after a companion returns.
#[derive(Default)]
#[repr(C)]
pub struct Horse {
    pub speed: Var<f64>,
    pub jump: Var<f64>,
    pub adult_scale: Var<f64>,
    pub childhood: Var<f64>,
    pub rest: Var<f64>,
    pub busy: Var<bool>,
}
impl rt::Obj for Horse {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 263, name: "hp.Horse", above: &[] };
}
#[allow(dead_code)]
impl Horse {
    pub const DAY: f64 = 1200.;
    pub const REST: f64 = 300.;
    // Keep the original companion records readable by older builds.
    pub const MAGIC: i32 = 0x48525331;
    pub fn new(m: &Ref<Mob>) -> Ref<Horse> {
        let it = Ref::<Horse>::alloc(); it.construct(m); it
    }
    pub fn construct(&self, m: &Ref<Mob>) {
        self.adult_scale.set(m.scale());
        self.roll(&m.rnd);
    }
    pub fn roll(&self, r: &Random) {
        self.speed.set(9.4 + 5. * r.next_double().powf(2.));
        self.jump.set(7.3 + 4.3 * r.next_double());
    }
    pub fn young(&self) -> bool { self.childhood.get() > 0. }
    pub fn ready(&self, m: &Ref<Mob>) -> bool {
        !self.busy.get() && !self.young() && self.rest.get() <= 0. && !m.tame.peek().is_null() && !m.dead() && m.m.ground() && !m.m.water() && !m.m.lava()
            && m.stun() <= 0. && m.slumber() <= 0.
    }
    pub fn resize(&self, m: &Ref<Mob>, scale: f64) {
        m.set_scale(scale);
        m.m.set_w(m.kind.get().w.get() * scale);
        m.m.set_h(m.kind.get().h.get() * scale);
    }
    pub fn tick(&self, m: &Ref<Mob>, dt: f64) {
        self.rest.set(max(0., self.rest.get() - dt));
        if !self.young() || m.dead() { return; }
        if self.childhood.get() > dt {
            self.childhood.sub(dt);
            return;
        }
        // Wait for space if the foal was left in a low stall.
        let small: f64 = m.scale();
        self.resize(m, self.adult_scale.get());
        if !m.m.ground() || !m.m.free_3(m.x(), m.y() + 0.02, m.z()) {
            self.resize(m, small);
            return;
        }
        self.childhood.set(0.);
        m.g.toast(&cat!(m.name.get(), " is grown and ready to ride"));
        Tame::hearts(m);
    }
    pub fn foal(a: &Ref<Mob>, b: &Ref<Mob>) -> Ref<Mob> {
        let m: Ref<Mob> = Mob::new(&a.g, actor::Kind::HORSE, a.x(), a.y(), a.z());
        let h: Ref<Horse> = m.horse.get();
        h.adult_scale.set((a.scale() + b.scale()) * 0.5);
        h.resize(&m, 0.39 * min(a.scale(), b.scale()));
        h.childhood.set(Horse::DAY);
        m.tint_a.set(if m.rnd.next_boolean() { a.tint_a.get() } else { b.tint_a.get() });
        m.tint_b.set(if m.rnd.next_boolean() { a.tint_b.get() } else { b.tint_b.get() });
        h.speed.set(clamp((a.horse.peek().speed.get() + b.horse.peek().speed.get()) * 0.5 + m.rnd.next_gaussian() * 0.65, 9.4, 14.4));
        h.jump.set(clamp((a.horse.peek().jump.get() + b.horse.peek().jump.get()) * 0.5 + m.rnd.next_gaussian() * 0.55, 7.3, 11.6));
        m
    }
    pub fn begin_rest(a: &Ref<Mob>, b: &Ref<Mob>) { a.horse.peek().rest.set(b.horse.peek().rest.put(Horse::REST)); }
    pub fn save(pets: &List<Ref<Mob>>, out: &Output) {
        out.write_int(Horse::MAGIC);
        for m in pets.iter() {
            if !m.horse.peek().is_null() {
                let h: Ref<Horse> = m.horse.get();
                out.write_double(h.speed.get());
                out.write_double(h.jump.get());
                out.write_double(h.adult_scale.get());
                out.write_double(h.childhood.get());
                out.write_double(h.rest.get());
            }
        }
    }
    pub fn load(pets: &List<Ref<Mob>>, in_: &Input) {
        let legacy: bool = in_.available() == 0;
        if !legacy && in_.read_int() != Horse::MAGIC { Ex::text(ExKind::Io, &s!("Unknown horse data")).throw(); }
        for m in pets.iter() {
            if !m.horse.peek().is_null() {
                let h: Ref<Horse> = m.horse.get();
                if legacy {
                    h.roll(&Random::new(rt::hash_all!(m.name.get(), m.tint_a.get(), m.tint_b.get(), m.scale()) as i64));
                    h.adult_scale.set(m.scale());
                } else {
                    h.speed.set(in_.read_double());
                    h.jump.set(in_.read_double());
                    h.adult_scale.set(in_.read_double());
                    h.childhood.set(in_.read_double());
                    h.rest.set(in_.read_double());
                }
                h.resize(&m, m.scale());
            }
        }
    }
}

