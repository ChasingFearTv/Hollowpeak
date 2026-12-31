#[allow(unused_imports)]
use crate::prelude::*;

/// Spells in flight and at work. Anyone may cast them: the player, sorcerers in dungeons, enchanted weapons.
#[derive(Default)]
#[repr(C)]
pub struct Magic {
    pub g: Fin<Ref<Game>>,
    pub flying: Fin<List<Ref<Fly>>>,
    pub stars: Fin<List<Ref<Star>>>,
    pub arcs: Fin<List<Arr<Any>>>,
    /// Time left of the light, the healing, the stone skin and the stillness.
    pub wisp: Var<f64>,
    pub mend: Var<f64>,
    pub skin: Var<f64>,
    pub still: Var<f64>,
    pub mend_rate: Var<f64>,
    pub wx: Var<f64>,
    pub wy: Var<f64>,
    pub wz: Var<f64>,
    pub flashes: Fin<List<Arr<f64>>>,
    /// Lightning is redrawn every frame so that it flickers.
    pub flakes: Fin<List<Arr<f64>>>,
}
impl rt::Obj for Magic {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 295, name: "hp.Magic", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.flying, to);
        rt::cycles::see(&self.stars, to);
        rt::cycles::see(&self.arcs, to);
        rt::cycles::see(&self.flashes, to);
        rt::cycles::see(&self.flakes, to);
    }
}
#[allow(dead_code)]
impl Magic {
    pub fn new(g: &Ref<Game>) -> Ref<Magic> {
        let it = Ref::<Magic>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        Fin::init(&self.flying, List::new());
        Fin::init(&self.stars, List::new());
        Fin::init(&self.arcs, List::new());
        Fin::init(&self.flashes, List::new());
        Fin::init(&self.flakes, List::new());
        Fin::init(&self.g, g.clone());
    }
    pub fn clear(&self) {
        self.flakes.clear();
        self.flying.clear();
        self.stars.clear();
        self.arcs.clear();
        self.wisp.set(self.mend.put(self.skin.put(self.still.put(0.))));
    }
    /// Casts a spell from the caster's hand towards a point. power 1 is a plain cast.
    pub fn cast(&self, s: Spell, by: &Ref<Actor>, at: &Arr<f64>, power: f64) -> bool {
        let h: Arr<f64> = by.hand(1, by.model.peek().scale.get() * by.scale());
        let mut ox: f64 = h[0];
        let mut oy: f64 = h[1] + 0.1;
        let mut oz: f64 = h[2];
        if self.g.world.peek().solid_at(ox, oy, oz) {
            ox = by.m.x();
            oy = by.m.y() + by.m.h() * 0.8;
            oz = by.m.z();
        }
        let mut dx: f64 = at[0] - ox;
        let mut dy: f64 = at[1] - oy;
        let mut dz: f64 = at[2] - oz;
        let l: f64 = max(0.01, (dx * dx + dy * dy + dz * dz).sqrt());
        dx /= l;
        dy /= l;
        dz /= l;
        let c: i32 = 0xff000000_u32 as i32 | s.color.get();
        match s {
            Spell::ICE_LANCE => {
                self.shoot(s, by, ox, oy, oz, dx * 32., dy * 32., dz * 32., 2., 1.35 * power, 0.19);
                self.sound(&s!("spell_frost"), ox, oy, oz, 0.8, 1.25);
            }
            Spell::PURIFY => {
                by.set_poison(by.set_bleeding(by.set_burning(by.set_webbed(0.))));
                self.ring(by, c, 2.);
                self.sound(&s!("spell_soft"), ox, oy, oz, 0.9, 1.3);
            }
            Spell::TEMPEST => {
                for o in self.all().iter() {
                    if !o.dead() && self.g.hostile(by, &o) && by.dist(&o) < 8. {
                        self.bolt(o.m.x(), o.m.y() + 7., o.m.z(), o.m.x(), o.m.y() + 0.5, o.m.z(), c);
                        self.shock(&o);
                        self.harm(by, &o, 9. * power, 0., 0., 0., 0., 0, false);
                    }
                }
                self.sound(&s!("spell_thunder"), ox, oy, oz, 0.8, 0.95);
            }
            Spell::BOLT => {
                self.shoot(s, by, ox, oy, oz, dx * 36., dy * 36., dz * 36., 1.6, power, 0.16).aim.set(self.target(by, ox, oy, oz, dx, dy, dz, 34.));
                self.sound(&s!("spell_bolt"), ox, oy, oz, 0.7, 1.);
            }
            Spell::FIREBALL => {
                self.shoot(s, by, ox, oy, oz, dx * 24., dy * 24. + 0.8, dz * 24., 3., power, 0.34);
                self.sound(&s!("spell_fire"), ox, oy, oz, 0.8, 1.);
            }
            Spell::WISP => {
                self.wisp.set(120.);
                self.wx.set(ox);
                self.wy.set(oy);
                self.wz.set(oz);
                self.sound(&s!("spell_soft"), ox, oy, oz, 0.7, 1.2);
            }
            Spell::MEND => {
                self.mend.set(4.);
                self.mend_rate.set(2. * power);
                self.ring(by, c, 1.6);
                self.sound(&s!("spell_soft"), ox, oy, oz, 0.8, 1.);
            }
            Spell::STONESKIN => {
                self.skin.set(14. * (0.8 + 0.2 * power));
                self.g.fx.burst(Fx::CHUNK, 22, by.m.x(), by.m.y() + 1., by.m.z(), 0.5, 1.6, 0.07, 0.8, c, 0., 4.);
                self.ring(by, c, 1.3);
                self.sound(&s!("spell_earth"), ox, oy, oz, 0.9, 1.);
            }
            Spell::FROSTRING => {
                self.snow(by.m.x(), by.m.y(), by.m.z(), 6., 36);
                for i in 0..46 {
                    let a: f64 = i as f64 * 0.1366;
                    let r: f64 = 1. + self.g.rnd.next_double() * 5.;
                    self.g.fx.add(Fx::STAR, by.m.x() + a.sin() * r, by.m.y() + 0.2 + self.g.rnd.next_double(), by.m.z() + a.cos() * r, a.sin() * 3., 1.5,
                        a.cos() * 3., 0.16, 0.9, c, 5., 1., 2.);
                }
                self.around(by, by.m.x(), by.m.y() + 0.8, by.m.z(), 6.2, 6. * power, 5., s);
                self.sound(&s!("spell_frost"), ox, oy, oz, 0.9, 1.);
            }
            Spell::GALE => {
                by.m.set_vy(19.);
                by.m.set_ground(false);
                self.ring(by, c, 4.);
                self.g.fx.burst(Fx::PUFF, 18, by.m.x(), by.m.y() + 0.2, by.m.z(), 0.8, 4., 0.5, 0.7, 0x90e8fff4_u32 as i32, 0., -1.);
                self.around(by, by.m.x(), by.m.y() + 0.6, by.m.z(), 5., 2. * power, 11., s);
                self.sound(&s!("spell_wind"), ox, oy, oz, 1., 1.);
            }
            Spell::CHAIN => {
                let t: Ref<Actor> = self.target(by, ox, oy, oz, dx, dy, dz, 26.);
                if t.is_null() {
                    self.bolt(ox, oy, oz, ox + dx * 14., oy + dy * 14., oz + dz * 14., c);
                    self.sound(&s!("spell_thunder"), ox, oy, oz, 0.6, 1.3);
                    return true;
                }
                self.chain(by, &t, &arr![ox, oy, oz], 5, 11. * power, &Set::new());
            }
            Spell::BLINK => {
                let mut best: f64 = 0.;
                {
                    let mut q: f64 = 1.;
                    while q <= 15. {
                        let x: f64 = by.m.x() + dx * q;
                        let y: f64 = by.m.y() + dy * q;
                        let z: f64 = by.m.z() + dz * q;
                        if y < 2. || !self.g.world.peek().ready(x, z) { break; }
                        if by.m.free_3(x, y, z) { best = q; } else if by.m.free_3(x, y + 1.05, z) { best = q; } else if q > best + 1.5 { break; }
                        q += 0.5;
                    }
                }
                if best < 1.5 { return false; }
                self.g.fx.burst(Fx::STAR, 26, by.m.x(), by.m.y() + 1., by.m.z(), 0.5, 2., 0.2, 0.6, c, 5., 0.);
                let mut y: f64 = by.m.y() + dy * best;
                if !by.m.free_3(by.m.x() + dx * best, y, by.m.z() + dz * best) { y += 1.05; }
                by.m.set_x(by.m.x() + dx * best);
                by.m.set_y(y);
                by.m.set_z(by.m.z() + dz * best);
                by.m.set_vy(0.);
                by.m.set_fell(0.);
                self.g.fx.burst(Fx::STAR, 26, by.m.x(), by.m.y() + 1., by.m.z(), 0.5, 2., 0.2, 0.6, c, 5., 0.);
                self.sound(&s!("spell_blink"), by.m.x(), by.m.y(), by.m.z(), 0.9, 1.);
            }
            Spell::STARFALL => {
                let t: Arr<f64> = self.ground(at, ox, oy, oz, dx, dy, dz);
                for i in 0..9 {
                    let q: Ref<Star> = Star::new();
                    let a: f64 = self.g.rnd.next_double() * 6.283;
                    let r: f64 = if i == 0 { 0. } else { 1.5 + self.g.rnd.next_double() * 5.5 };
                    q.x.set(t[0] + a.sin() * r);
                    q.z.set(t[2] + a.cos() * r);
                    let f: f64 = self.g.world.peek().floor(q.x.get(), t[1] + 6., q.z.get());
                    q.y.set(if f < 0. { t[1] } else { f });
                    q.wait.set(0.7 + i as f64 * 0.24);
                    q.power.set(power);
                    q.by.set(by.clone());
                    self.stars.add(q.clone());
                }
                self.sound(&s!("spell_soft"), ox, oy, oz, 1., 0.6);
            }
            Spell::STILLNESS => {
                self.still.set(6.);
                self.ring(by, c, 14.);
                self.sound(&s!("slowtime"), ox, oy, oz, 1., 0.8);
            }
            _ => {}
        }
        true
    }
    /// A blade of wind thrown by a heavy blow.
    pub fn wind(&self, by: &Ref<Actor>, damage: f64) {
        let a: f64 = by.yaw();
        let f: Ref<Fly> = self.shoot(Spell::GALE, by, by.m.x() + a.sin() * 0.8, by.m.y() + by.m.h() * 0.6, by.m.z() + a.cos() * 0.8, a.sin() * 21., 0.,
            a.cos() * 21., 0.75, damage, 0.6);
        f.wind.set(true);
        self.sound(&s!("bigswing"), f.x.get(), f.y.get(), f.z.get(), 0.7, 1.4);
    }
    pub fn shoot(&self, s: Spell, by: &Ref<Actor>, x: f64, y: f64, z: f64, vx: f64, vy: f64, vz: f64, life: f64, power: f64, size: f64) -> Ref<Fly> {
        let f: Ref<Fly> = Fly::new();
        f.s.set(s);
        f.by.set(by.clone());
        f.x.set(x);
        f.y.set(y);
        f.z.set(z);
        f.vx.set(vx);
        f.vy.set(vy);
        f.vz.set(vz);
        f.life.set(life);
        f.power.set(power);
        f.size.set(size);
        self.flying.add(f.clone());
        f
    }
    pub fn sound(&self, n: &Str, x: f64, y: f64, z: f64, v: f64, p: f64) { self.g.sound.at(n, x, y, z, v, p * (0.95 + self.g.rnd.next_double() * 0.1)); }
    pub fn ring(&self, by: &Ref<Actor>, c: i32, r: f64) {
        self.g.fx.floor(&s!("Magic Circle"), by.m.x(), by.m.y() + 0.06, by.m.z(), r * 0.7, by.yaw(), 0.9, c, 3.);
        self.g.fx.add(Fx::RING, by.m.x(), by.m.y() + 0.12, by.m.z(), 0., 0., 0., r * 0.8, 0.55, c, 3., 0., 0.);
        self.g.fx.add(Fx::RING, by.m.x(), by.m.y() + 0.2, by.m.z(), 0., 0.4, 0., r * 0.55, 0.75, c, 3., 0., 0.);
    }
    pub fn ground(&self, at: &Arr<f64>, ox: f64, oy: f64, oz: f64, dx: f64, dy: f64, dz: f64) -> Arr<f64> {
        let l: f64 = min(34., (Actor::sq(at[0] - ox) + Actor::sq(at[1] - oy) + Actor::sq(at[2] - oz)).sqrt());
        let x: f64 = ox + dx * l;
        let y: f64 = oy + dy * l;
        let z: f64 = oz + dz * l;
        let f: f64 = self.g.world.peek().floor(x, y + 0.5, z);
        arr![x, if f < 0. { y } else { f }, z]
    }
    /// The enemy closest to a line of sight.
    pub fn target(&self, by: &Ref<Actor>, x: f64, y: f64, z: f64, dx: f64, dy: f64, dz: f64, far: f64) -> Ref<Actor> {
        let mut best: Ref<Actor> = Ref::NULL;
        let mut b: f64 = 0.16;
        for o in self.all().iter() {
            if o.dead() || !self.g.hostile(by, &o) { continue; }
            let ex: f64 = o.m.x() - x;
            let ey: f64 = o.m.y() + o.m.h() * 0.55 - y;
            let ez: f64 = o.m.z() - z;
            let d: f64 = (ex * ex + ey * ey + ez * ez).sqrt();
            if d > far { continue; }
            let off: f64 = 1. - (ex * dx + ey * dy + ez * dz) / d;
            let s: f64 = off * (0.6 + d / far);
            if s < b && self.g.space.peek().ray(x, y, z, ex / d, ey / d, ez / d, d - o.m.w(), false).is_null() {
                b = s;
                best = o.clone();
            }
        }
        best
    }
    pub fn all(&self) -> List<Ref<Actor>> {
        let l: List<Ref<Actor>> = List::copy_all(self.g.mobs.up_to::<Actor>());
        l.add(self.g.player.peek().a.clone());
        l
    }
    pub fn harm(&self, by: &Ref<Actor>, o: &Ref<Actor>, damage: f64, dx: f64, dz: f64, push: f64, lift: f64, gem: i32, heavy: bool) {
        let b: Ref<actor::Blow> = actor::Blow::new();
        b.by.set(by.clone());
        b.damage.set(damage);
        b.dx.set(dx);
        b.dz.set(dz);
        b.dy.set(0.2);
        b.push.set(push);
        b.lift.set(lift);
        b.gem.set(gem);
        b.heavy.set(heavy);
        b.magic.set(true);
        b.sever.set(if heavy { 0.8 } else { 0.2 });
        o.take(&b);
        if *by == self.g.player.peek().a {
            self.g.hud.target.set(o.clone());
            self.g.hud.target_t.set(5.);
            self.g.hud.hit(false);
        }
    }
    /// Hurts every enemy around a point.
    pub fn around(&self, by: &Ref<Actor>, x: f64, y: f64, z: f64, r: f64, damage: f64, push: f64, s: Spell) {
        for o in self.all().iter() {
            if o.dead() || !self.g.hostile(by, &o) { continue; }
            let dx: f64 = o.m.x() - x;
            let dy: f64 = o.m.y() + o.m.h() * 0.5 - y;
            let dz: f64 = o.m.z() - z;
            let d: f64 = (dx * dx + dy * dy + dz * dz).sqrt() - o.m.w();
            if d > r { continue; }
            let k: f64 = 1. - 0.6 * max(0., d) / r;
            let h: f64 = hypot(dx, dz) + 1e-6;
            self.harm(by, &o, damage * k, dx / h, dz / h, push * k, push * 0.35 * k, if s == Spell::FIREBALL || s == Spell::STARFALL { 2 } else { 0 },
                s == Spell::STARFALL || s == Spell::FIREBALL);
            if s == Spell::FROSTRING {
                o.set_frozen(max(o.frozen(), 6.));
                o.set_stun(max(o.stun(), 1.6));
            }
        }
    }
    /// Lightning that leaps on to more enemies.
    pub fn chain(&self, by: &Ref<Actor>, first: &Ref<Actor>, from: &Arr<f64>, jumps: i32, damage: f64, hit: &Set<Ref<Actor>>) {
        let mut t: Ref<Actor> = first.clone();
        let mut p: Arr<f64> = from.clone();
        {
            let mut i: i32 = 0;
            while i < jumps && !t.is_null() {
                hit.add(t.clone());
                let q: Arr<f64> = arr![t.m.x(), t.m.y() + t.m.h() * 0.55, t.m.z()];
                self.g.fx.between(&s!("Lightning"), &p, &q, 0.28, 0.22, 0xffd8c8ff_u32 as i32, 7.);
                self.bolt(p[0], p[1], p[2], q[0], q[1], q[2], 0xffb8a0ff_u32 as i32);
                let h: f64 = hypot(q[0] - p[0], q[2] - p[2]) + 1e-6;
                self.harm(by, &t, damage * (0.82_f64).powf(i as f64), (q[0] - p[0]) / h, (q[2] - p[2]) / h, 1.5, 0.5, 0, false);
                self.shock(&t);
                self.g.fx.burst(Fx::SPARK, 10, q[0], q[1], q[2], 0.2, 4., 0.05, 0.3, 0xffd8c8ff_u32 as i32, 6., 2.);
                p = q.clone();
                let mut n: Ref<Actor> = Ref::NULL;
                let mut b: f64 = 8.;
                for o in self.all().iter() {
                    if !o.dead() && !hit.contains(&o) && self.g.hostile(by, &o) {
                        let d: f64 = o.dist(&t);
                        if d < b {
                            b = d;
                            n = o.clone();
                        }
                    }
                }
                t = n.clone();
                i += 1;
            }
        }
        self.sound(&s!("spell_thunder"), from[0], from[1], from[2], 0.9, 1.);
    }
    /// Lightning out of the sky.
    pub fn strike(&self, x: f64, y: f64, z: f64) {
        self.bolt(x + self.g.rnd.next_gaussian() * 2., y + 16., z + self.g.rnd.next_gaussian() * 2., x, y, z, 0xffb8a0ff_u32 as i32);
        self.flashes.add(arr![x, y + 0.6, z, 0.25]);
    }
    pub fn bolt(&self, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64, col: i32) {
        self.arcs.add(arr![Any::of(arr![x0, y0, z0, x1, y1, z1]), Any::of(col), Any::of(0.22), Any::of(self.g.rnd.next_int_below(999))]);
    }
    pub fn update(&self, dt: f64) {
        let p: Ref<Actor> = self.g.player.peek().a.clone();
        if self.mend.get() > 0. {
            self.mend.sub(dt);
            p.set_hp(min(p.max(), p.hp() + self.mend_rate.get() * dt));
            if self.g.rnd.next_double() < dt * 26. {
                self.g.fx.add(self.g.fx.or(&s!("Heal"), Fx::STAR), p.m.x() + self.g.rnd.next_gaussian() * 0.35, p.m.y() + self.g.rnd.next_double() * 1.4,
                    p.m.z() + self.g.rnd.next_gaussian() * 0.35, 0., 1.2, 0., 0.12, 0.8, 0xff8af89a_u32 as i32, 4., -0.5, 1.);
            }
        }
        if self.skin.get() > 0. {
            self.skin.sub(dt);
            if self.g.rnd.next_double() < dt * 5. {
                self.g.fx.add(Fx::CHUNK, p.m.x() + self.g.rnd.next_gaussian() * 0.35, p.m.y() + 1.2, p.m.z() + self.g.rnd.next_gaussian() * 0.35, 0., 0.3, 0.,
                    0.05, 0.6, 0xffc8b89a_u32 as i32, 0., 5., 0.5);
            }
        }
        if self.still.get() > 0. { self.still.sub(dt); }
        if self.wisp.get() > 0. {
            self.wisp.sub(dt);
            let t: f64 = self.g.clock.get() * 1.4;
            let tx: f64 = p.m.x() + t.sin() * 0.5 - p.yaw().sin() * 0.4 + p.yaw().cos() * 0.6;
            let ty: f64 = p.m.y() + 2.05 + (t * 1.7).sin() * 0.12;
            let tz: f64 = p.m.z() + t.cos() * 0.5 - p.yaw().cos() * 0.4 - p.yaw().sin() * 0.6;
            let k: f64 = 1. - (-dt * 4.).exp();
            self.wx.add((tx - self.wx.get()) * k);
            self.wy.add((ty - self.wy.get()) * k);
            self.wz.add((tz - self.wz.get()) * k);
            self.g.fx.add(Fx::STAR, self.wx.get(), self.wy.get(), self.wz.get(), 0., 0., 0., 0.34, 0.06, 0xffffe8a0_u32 as i32, 7., 0., 0.);
            if self.g.rnd.next_double() < dt * 14. {
                self.g.fx.add(Fx::STAR, self.wx.get(), self.wy.get(), self.wz.get(), self.g.rnd.next_gaussian() * 0.2, -0.2, self.g.rnd.next_gaussian() * 0.2,
                    0.08, 0.8, 0xffffe08a_u32 as i32, 4., 0.3, 1.);
            }
            self.g.light(self.wx.get(), self.wy.get(), self.wz.get(), 3.4, 2.5, 1.2, 17.);
        }
        for i in (0..=self.flying.size() - 1).rev() {
            let f: Ref<Fly> = self.flying.get(i);
            f.life.sub(dt);
            if f.life.get() <= 0. {
                if f.s.get() == Spell::FIREBALL { self.burst(&f); }
                self.flying.remove_at(i);
                continue;
            }
            if !f.aim.peek().is_null() && !f.aim.peek().dead() {
                let sp: f64 = (f.vx.get() * f.vx.get() + f.vy.get() * f.vy.get() + f.vz.get() * f.vz.get()).sqrt();
                let ex: f64 = f.aim.peek().m.x() - f.x.get();
                let ey: f64 = f.aim.peek().m.y() + f.aim.peek().m.h() * 0.55 - f.y.get();
                let ez: f64 = f.aim.peek().m.z() - f.z.get();
                let l: f64 = (ex * ex + ey * ey + ez * ez).sqrt() + 1e-6;
                let k: f64 = min(1., dt * 6.);
                f.vx.add((ex / l * sp - f.vx.get()) * k);
                f.vy.add((ey / l * sp - f.vy.get()) * k);
                f.vz.add((ez / l * sp - f.vz.get()) * k);
            }
            if f.s.get() == Spell::FIREBALL { f.vy.sub(4. * dt); }
            self.step(&f, dt, i);
        }
        for i in (0..=self.stars.size() - 1).rev() {
            let s: Ref<Star> = self.stars.get(i);
            s.wait.sub(dt);
            let h: f64 = max(0., s.wait.get()) * 60.;
            if s.wait.get() < 0.7 {
                let x: f64 = s.x.get() + h * 0.35;
                let y: f64 = s.y.get() + h;
                let z: f64 = s.z.get() + h * 0.2;
                self.g.fx.add(Fx::STAR, x, y, z, 0., 0., 0., 1.5, 0.10, 0xffffe0a0_u32 as i32, 8., 0., 0.);
                for k in 0..3 {
                    self.g.fx.add(Fx::SPARK, x + self.g.rnd.next_gaussian() * 0.3, y + self.g.rnd.next_double() * 2., z + self.g.rnd.next_gaussian() * 0.3, 0.,
                        2., 0., 0.3, 0.5, 0xffff9a40_u32 as i32, 5., 0., 1.);
                }
                self.g.light(x, y + 0.5, z, 4., 2.4, 0.9, 18.);
            }
            if s.wait.get() <= 0. {
                self.stars.remove_at(i);
                self.g.fx.burst(Fx::SPARK, 40, s.x.get(), s.y.get() + 0.4, s.z.get(), 0.4, 8., 0.12, 0.7, 0xffffb050_u32 as i32, 6., 9.);
                self.g.fx.burst(Fx::PUFF, 12, s.x.get(), s.y.get() + 0.4, s.z.get(), 0.8, 3., 0.9, 1., 0xa0604838_u32 as i32, 0., -0.6);
                self.g.fx.add(Fx::RING, s.x.get(), s.y.get() + 0.15, s.z.get(), 0., 0., 0., 3., 0.5, 0xffffc060_u32 as i32, 4., 0., 0.);
                self.around(&s.by.get(), s.x.get(), s.y.get() + 0.5, s.z.get(), 3.4, 15. * s.power.get(), 7., Spell::STARFALL);
                self.sound(&s!("spell_boom"), s.x.get(), s.y.get(), s.z.get(), 1., 1.);
                self.g.shake(0.35 * max(0., 1. - hypot(s.x.get() - p.m.x(), s.z.get() - p.m.z()) / 40.));
            }
        }
    }
    pub fn step(&self, f: &Ref<Fly>, dt: f64, i: i32) {
        let nx: f64 = f.x.get() + f.vx.get() * dt;
        let ny: f64 = f.y.get() + f.vy.get() * dt;
        let nz: f64 = f.z.get() + f.vz.get() * dt;
        let len: f64 = (f.vx.get() * f.vx.get() + f.vy.get() * f.vy.get() + f.vz.get() * f.vz.get()).sqrt() * dt;
        let r: Ref<space::Ray> = self.g.space.peek().ray(f.x.get(), f.y.get(), f.z.get(), f.vx.get() * dt / len, f.vy.get() * dt / len, f.vz.get() * dt / len,
            len, false);
        let mut who: Ref<Actor> = Ref::NULL;
        for o in self.all().iter() {
            if o == f.by.get() || o.dead() || f.cut.contains(&o) || !self.g.hostile(f.by.peek(), &o) { continue; }
            let ey: f64 = max(o.m.y(), min(o.m.y() + o.m.h(), ny));
            let d: f64 = (Actor::sq(o.m.x() - nx) + Actor::sq(ey - ny) + Actor::sq(o.m.z() - nz)).sqrt();
            if d < o.m.w() + f.size.get() + 0.12 {
                if !o.f.peek().is_null() && o.f.peek().safe.get() > 0. {
                    self.g.dodged(&o, f.by.peek());
                    continue;
                }
                who = o.clone();
                break;
            }
        }
        if f.wind.get() && !who.is_null() {
            f.cut.add(who.clone());
            let h: f64 = hypot(f.vx.get(), f.vz.get()) + 1e-6;
            self.harm(&f.by.get(), &who, f.power.get(), f.vx.get() / h, f.vz.get() / h, 5., 2., 0, true);
            self.sound(&s!("slice"), who.m.x(), who.m.y() + 1., who.m.z(), 0.7, 1.4);
            who = Ref::NULL;
        }
        // the wind cuts through everyone in its way
        if !who.is_null() || !r.is_null() {
            if !who.is_null() {
                f.x.set(nx);
                f.y.set(ny);
                f.z.set(nz);
            } else {
                f.x.set(r.px.get());
                f.y.set(r.py.get());
                f.z.set(r.pz.get());
            }
            if f.s.get() == Spell::FIREBALL { self.burst(f); } else {
                if f.s.get() == Spell::ICE_LANCE {
                    self.snow(f.x.get(), f.y.get(), f.z.get(), 0.8, 9);
                    if !who.is_null() { who.set_frozen(max(who.frozen(), 3.)); }
                }
                if f.s.get() == Spell::BOLT && !who.is_null() { self.shock(&who); }
                if !who.is_null() {
                    let h: f64 = hypot(f.vx.get(), f.vz.get()) + 1e-6;
                    self.harm(&f.by.get(), &who, if f.wind.get() { f.power.get() } else { 6. * f.power.get() }, f.vx.get() / h, f.vz.get() / h,
                        if f.wind.get() { 5. } else { 1.6 }, if f.wind.get() { 2. } else { 0.4 }, 0, f.wind.get());
                }
                self.g.fx.burst(Fx::STAR, 12, f.x.get(), f.y.get(), f.z.get(), 0.1, 3., 0.14, 0.35, 0xff000000_u32 as i32 | f.s.get().color.get(), 6., 0.);
                self.sound(&s!("hit"), f.x.get(), f.y.get(), f.z.get(), 0.7, 1.5);
            }
            self.flying.remove_at(i);
            return;
        }
        f.x.set(nx);
        f.y.set(ny);
        f.z.set(nz);
        let c: i32 = 0xff000000_u32 as i32 | f.s.get().color.get();
        if f.wind.get() {
            let a: f64 = f.vx.get().atan2(f.vz.get());
            let k: f64 = f.life.get() / 0.75;
            let rt: Arr<f64> = arr![a.cos(), 0., -a.sin()];
            for q in -5..=5 {
                let u: f64 = q as f64 / 5.;
                self.g.fx.add(Fx::STAR, f.x.get() + rt[0] * u * 1.1 - f.vx.get() * 0.012 * u * u * 3., f.y.get() + u * u * 0.10, f.z.get()
                    + rt[2] * u * 1.1 - f.vz.get() * 0.012 * u * u * 3., 0., 0., 0., 0.26 * (1.1 - u * u * 0.7), 0.12 * k + 0.04, c, 3., 0., 0.);
            }
            return;
        }
        if f.s.get() == Spell::FIREBALL {
            self.g.fx.add(self.g.fx.or(&s!("Fire"), Fx::SPARK), f.x.get(), f.y.get(), f.z.get(), 0., 0.8, 0., 0.68, 0.28, 0xffff8d38_u32 as i32, 6., -0.9, 1.);
        } else if f.s.get() == Spell::ICE_LANCE {
            if self.g.rnd.next_double() < dt * 24. { self.snow(f.x.get(), f.y.get(), f.z.get(), 0.1, 1); }
        } else {
            self.g.fx.add(Fx::STAR, f.x.get(), f.y.get(), f.z.get(), 0., 0., 0., f.size.get() * 3.2, 0.07, c, 8., 0., 0.);
            {
                let mut q: i32 = 0;
                while q < (if f.s.get() == Spell::FIREBALL { 3 } else { 1 }) {
                    self.g.fx.add(if f.s.get() == Spell::FIREBALL { Fx::SPARK } else { self.g.fx.or(&s!("Magic Glow"), Fx::STAR) }, f.x.get()
                        + self.g.rnd.next_gaussian() * f.size.get() * 0.4, f.y.get() + self.g.rnd.next_gaussian() * f.size.get() * 0.4, f.z.get()
                        + self.g.rnd.next_gaussian() * f.size.get() * 0.4, f.vx.get() * 0.06, f.vy.get() * 0.06 + 0.4, f.vz.get() * 0.06, f.size.get() * 0.7,
                        0.4, if f.s.get() == Spell::FIREBALL { 0xffff9040_u32 as i32 } else { c }, 5., -0.8, 1.5);
                    q += 1;
                }
            }
        }
        self.g.light(f.x.get(), f.y.get(), f.z.get(), (f.s.get().color.get() >> 16 & 255) as f64 / 75., (f.s.get().color.get() >> 8 & 255) as f64 / 75.,
            (f.s.get().color.get() & 255) as f64 / 75., (if f.s.get() == Spell::FIREBALL { 15 } else { 9 }) as f64);
    }
    pub fn burst(&self, f: &Ref<Fly>) {
        self.g.fx.burst(self.g.fx.or(&s!("Fire"), Fx::SPARK), 28, f.x.get(), f.y.get() + 0.4, f.z.get(), 0.75, 3., 0.65, 0.75, 0xffff7733_u32 as i32, 5., -1.);
        self.g.fx.burst(Fx::SPARK, 46, f.x.get(), f.y.get() + 0.1, f.z.get(), 0.3, 7., 0.15, 0.7, 0xffff8a38_u32 as i32, 6., 6.);
        self.g.fx.burst(Fx::PUFF, 14, f.x.get(), f.y.get() + 0.2, f.z.get(), 0.6, 2.6, 0.8, 0.9, 0x90503828_u32 as i32, 0., -0.8);
        self.g.fx.add(Fx::STAR, f.x.get(), f.y.get() + 0.2, f.z.get(), 0., 0., 0., 4.4, 0.16, 0xffffb060_u32 as i32, 8., 0., 0.);
        self.around(&f.by.get(), f.x.get(), f.y.get(), f.z.get(), 3.6, 13. * f.power.get(), 7., Spell::FIREBALL);
        self.sound(&s!("spell_boom"), f.x.get(), f.y.get(), f.z.get(), 0.8, 1.25);
        self.g.shake(0.22 * max(0., 1. - f.by.peek().dist(&self.g.player.peek().a) / 40.));
        self.flashes.add(arr![f.x.get(), f.y.get() + 0.3, f.z.get(), 0.25]);
    }
    pub fn snow(&self, x: f64, y: f64, z: f64, radius: f64, count: i32) {
        {
            let mut i: i32 = 0;
            while i < count && self.flakes.size() < 120 {
                let a: f64 = self.g.rnd.next_double() * 6.28;
                let d: f64 = radius * self.g.rnd.next_double().sqrt();
                let px: f64 = x + a.cos() * d;
                let pz: f64 = z + a.sin() * d;
                self.flakes.add(arr![px, y + 0.3 + self.g.rnd.next_double() * 1.3, pz, 0.85, a]);
                self.g.fx.add(Fx::PUFF, px, y + 0.15, pz, 0., 0.45, 0., 0.56, 1., 0x86ceefff_u32 as i32, 0.65, 0., 1.);
                i += 1;
            }
        }
    }
    pub fn shock(&self, o: &Ref<Actor>) {
        o.set_stun(max(o.stun(), 0.65));
        for n in 0..4 {
            self.g.later(0.09 * n as f64, &{
                let o = o.clone();
                let this = me(self);
                fun!(move || {
                    if o.dead() { return; }
                    let x: f64 = o.m.x();
                    let y: f64 = o.m.y();
                    let z: f64 = o.m.z();
                    let w: f64 = o.m.w();
                    this.bolt(x - w, y + 0.2, z, x + w, y + o.m.h(), z, 0xff75baff_u32 as i32);
                    this.bolt(x, y + o.m.h() * 0.8, z - w, x, y + 0.25, z + w, 0xffc4aaff_u32 as i32);
                })
            });
        }
    }
    pub fn draw(&self, dt: f64) {
        for i in (0..=self.flakes.size() - 1).rev() {
            let f: Arr<f64> = self.flakes.get(i);
            if f.put(3, f[3] - dt) <= 0. {
                self.flakes.remove_at(i);
                continue;
            }
            let y: f64 = f[1] + f[3] * 0.7;
            let r: f64 = min(0.12, f[3] * 0.5);
            for j in 0..6 {
                let a: f64 = f[4] + j as f64 * PI / 3. + f[3];
                let v: f64 = r * a.cos();
                self.g.beam(f[0], y, f[2], f[0] + v * self.g.cam.yaw.get().cos(), y + r * a.sin(), f[2] + v * self.g.cam.yaw.get().sin(), 0.014,
                    0xffddfaff_u32 as i32, 2.);
            }
        }
        for i in (0..=self.flashes.size() - 1).rev() {
            let q: Arr<f64> = self.flashes.get(i);
            q.sub(3, dt);
            if q[3] <= 0. {
                self.flashes.remove_at(i);
                continue;
            }
            let k: f64 = q[3] / 0.25;
            self.g.light(q[0], q[1], q[2], 5. * k, 2.6 * k, 0.9 * k, 20.);
        }
        for i in (0..=self.arcs.size() - 1).rev() {
            let o: Arr<Any> = self.arcs.get(i);
            let t: f64 = o[2].clone().take::<f64>() - dt;
            o.set(2, Any::of(t));
            if t <= 0. {
                self.arcs.remove_at(i);
                continue;
            }
            let a: Arr<f64> = o[0].clone().take::<Arr<f64>>();
            let r: Random = Random::new((o[3].clone().take::<i32>() + (t * 30.) as i32) as i64);
            let mut px: f64 = a[0];
            let mut py: f64 = a[1];
            let mut pz: f64 = a[2];
            let l: f64 = (Actor::sq(a[3] - a[0]) + Actor::sq(a[4] - a[1]) + Actor::sq(a[5] - a[2])).sqrt();
            let n: i32 = max(3, (l * 1.6) as i32);
            for k in 1..=n {
                let q: f64 = k as f64 / n as f64;
                let j: f64 = if k == n { 0. } else { 0.22 };
                let x: f64 = a[0] + (a[3] - a[0]) * q + r.next_gaussian() * j;
                let y: f64 = a[1] + (a[4] - a[1]) * q + r.next_gaussian() * j;
                let z: f64 = a[2] + (a[5] - a[2]) * q + r.next_gaussian() * j;
                self.g.beam(px, py, pz, x, y, z, 0.07, o[1].clone().take::<i32>(), 7.);
                self.g.beam(px, py, pz, x, y, z, 0.025, 0xffffffff_u32 as i32, 8.);
                px = x;
                py = y;
                pz = z;
            }
            self.g.light(a[3], a[4], a[5], 2.4, 2., 4., 12.);
        }
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Fly {
    pub s: Var<Spell>,
    pub by: Var<Ref<Actor>>,
    pub x: Var<f64>,
    pub y: Var<f64>,
    pub z: Var<f64>,
    pub vx: Var<f64>,
    pub vy: Var<f64>,
    pub vz: Var<f64>,
    pub life: Var<f64>,
    pub power: Var<f64>,
    pub size: Var<f64>,
    pub aim: Var<Ref<Actor>>,
    pub wind: Var<bool>,
    pub cut: Fin<Set<Ref<Actor>>>,
}
impl rt::Obj for Fly {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 296, name: "hp.Magic$Fly", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.s, to);
        rt::cycles::see(&self.by, to);
        rt::cycles::see(&self.aim, to);
        rt::cycles::see(&self.cut, to);
    }
}
#[allow(dead_code)]
impl Fly {
    pub fn new() -> Ref<Fly> {
        let it = Ref::<Fly>::alloc(); it.construct(); it
    }
    pub fn construct(&self) { Fin::init(&self.cut, Set::new()); }
}

#[derive(Default)]
#[repr(C)]
pub struct Star {
    pub x: Var<f64>,
    pub y: Var<f64>,
    pub z: Var<f64>,
    pub wait: Var<f64>,
    pub power: Var<f64>,
    pub by: Var<Ref<Actor>>,
}
impl rt::Obj for Star {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 297, name: "hp.Magic$Star", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.by, to); }
}
#[allow(dead_code)]
impl Star {
    pub fn new() -> Ref<Star> {
        let it = Ref::<Star>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}

