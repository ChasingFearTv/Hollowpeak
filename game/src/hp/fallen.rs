#[allow(unused_imports)]
use crate::prelude::*;

/// What can be taken off somebody who has fallen: the weapon in the hand, every piece of armor and the clothes of people. It is the very thing
/// they fought with, as worn as the fight left it, and it is gone from the body as soon as it is taken. Everybody keeps their underwear.
#[derive(Default)]
#[repr(C)]
pub struct Fallen {
    pub m: Fin<Ref<Menu>>,
    pub body: Var<Ref<Mob>>,
    pub scroll: Var<f32>,
}
impl rt::Obj for Fallen {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 213, name: "hp.Fallen", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.m, to);
        rt::cycles::see(&self.body, to);
    }
}
#[allow(dead_code)]
impl Fallen {
    /// How long a body with something on it lies there, how long after the last piece is gone, and how many may lie around.
    pub const REST: f64 = 180.;
    pub const AFTER: f64 = 12.;
    pub const MOST: i32 = 14;
    pub fn new(m: &Ref<Menu>) -> Ref<Fallen> {
        let it = Ref::<Fallen>::alloc(); it.construct(m); it
    }
    pub fn construct(&self, m: &Ref<Menu>) { Fin::init(&self.m, m.clone()); }
    /// Can this one be searched at all? Children, spirits, helpers and beasts have nothing to take.
    pub fn may(a: &Ref<Actor>) -> bool {
        let mut q: Ref<Mob> = Default::default();
        let mut y: Ref<Fiend> = Default::default();
        a.bind_to(&mut q) && !Tame::own(a) && !a.f.peek().is_null() && a.ghost.get() <= 0. && (a.person.peek().is_null() || !a.person.peek().child.get())
            && !(a.bind_to(&mut y) && y.young.get())
    }
    /// Everything that is still on a body, the weapon first, then from head to foot.
    pub fn pieces(a: &Ref<Actor>) -> List<Ref<Piece>> {
        let l: List<Ref<Piece>> = List::new();
        if !Fallen::may(a) { return l; }
        if !a.tool.peek().is_null() {
            l.add(Piece::new(&s!("In the hand"), &items::Stack::new(a.tool.peek()), &{
                let a = a.clone();
                fun!(move || { a.hold(&Ref::NULL); })
            }));
        }
        for s in wear::Slot::values().iter() {
            let i: i32 = s.ordinal();
            if !a.worn[i].is_null() {
                l.add(Piece::new(&s.label, &items::Stack::new_1(&a.worn[i]), &{
                    let a = a.clone();
                    fun!(move || { a.worn.set(i, Ref::NULL); })
                }));
            }
        }
        if a.kind.get() == actor::Kind::FOLK && a.cut.get() == 0 && a.wear.peek().len() > 0 {
            l.add(Piece::new(&s!("Simple hat"), &Fallen::plain(a, wear::Slot::HEAD, if a.tint_a.get() & 1 == 0 { 1 } else { 0 }, a.tint_b.get()), &{
                let a = a.clone();
                fun!(move || { a.wear.set(Arr::<Str>::new(0)); })
            }));
        }
        if a.kind.get() == actor::Kind::FOLK && a.cut.get() > 0 {
            let warm: bool = a.tint_a.get() & 1 == 0;
            // wool or linen
            if a.wear.peek().len() > 0 {
                l.add(Piece::new(&s!("Simple hat"), &Fallen::plain(a, wear::Slot::HEAD, if warm { 1 } else { 0 }, a.tint_b.get()), &{
                    let a = a.clone();
                    fun!(move || { a.wear.set(Arr::<Str>::new(0)); })
                }));
            }
            if a.bared.get() & Figure::TOP == 0 {
                l.add(Piece::new(&s!("Own clothes"), &Fallen::plain(a, wear::Slot::CHEST, if warm { 1 } else { 0 }, a.tint_a.get()), &{
                    let a = a.clone();
                    fun!(move || { a.bared.or(Figure::TOP); })
                }));
            }
            if a.bared.get() & Figure::TROUSERS == 0 {
                l.add(Piece::new(&s!("Own clothes"), &Fallen::plain(a, wear::Slot::LEGS, if warm { 1 } else { 0 }, a.tint_b.get()), &{
                    let a = a.clone();
                    fun!(move || { a.bared.or(Figure::TROUSERS); })
                }));
            }
            if a.bared.get() & Figure::BOOTS == 0 {
                l.add(Piece::new(&s!("Own shoes"), &Fallen::plain(a, wear::Slot::FEET, 2, -1), &{
                    let a = a.clone();
                    fun!(move || { a.bared.or(Figure::BOOTS); })
                }));
            }
        }
        l
    }
    pub fn plain(a: &Ref<Actor>, s: wear::Slot, made: i32, dye: i32) -> Ref<items::Stack> {
        let w: Ref<Wear> = Wear::new(s, made, Rarity::COMMON, wear::Boon::NONE);
        w.dye.set(dye);
        w.used.set((w.uses() as f64 * (0.25 + 0.05 * ((a.tint_a.get() >> 3 ^ s.ordinal() * 5) & 7) as f64)) as i32);
        items::Stack::new_1(&w)
    }
    /// The best rarity on a body, or -1 when nothing is left.
    pub fn best(a: &Ref<Actor>) -> i32 {
        let mut b: i32 = -1;
        if !a.tool.peek().is_null() { b = a.tool.peek().rarity.get().ordinal(); }
        for w in a.worn.slice() {
            if !w.is_null() { b = max(b, w.rarity.get().ordinal()); }
        }
        if b < 0 && !Fallen::pieces(a).is_empty() { b = 0; }
        b
    }
    /// The fight has left its marks on everything. Called once when somebody falls.
    pub fn fell(a: &Ref<Actor>) {
        if !Fallen::may(a) {
            a.hold2(&Ref::NULL);
            a.worn.fill(Ref::NULL);
            return;
        }
        if !a.tool.peek().is_null() {
            let t: Ref<items::Tool> = a.tool.peek().copy();
            t.used.set((t.uses() as f64 * (0.30 + a.rnd.next_double() * 0.40)) as i32);
            a.hold2(&t);
        }
        {
            let mut i: i32 = 0;
            while i < a.worn.len() {
                if !a.worn[i].is_null() {
                    let c: Ref<Wear> = a.worn[i].copy();
                    c.used.set(max(c.used.get(), (c.uses() as f64 * (0.30 + a.rnd.next_double() * 0.40)) as i32));
                    a.worn.set(i, c.clone());
                }
                i += 1;
            }
        }
        if Fallen::best(a) >= 0 { a.set_rest(Fallen::REST); }
    }
    /// Old bodies make room for new ones, and those that are searched to the last button do not stay long.
    pub fn tidy(g: &Ref<Game>) {
        let mut n: i32 = 0;
        let mut old: Ref<Mob> = Ref::NULL;
        for q in g.mobs.look() {
            if q.dead() && q.rest() > 9. && q.die_age() < q.rest() {
                n += 1;
                if (old.is_null() || q.die_age() > old.die_age()) && !(g.menu.screen.get() == Menu::LOOT && *q == g.menu.fallen.body.get()) { old = q.clone(); }
            }
        }
        if n > Fallen::MOST && !old.is_null() { old.set_rest(old.die_age()); }
    }
    /// Takes one piece. False when the bag has no room.
    pub fn take(&self, p: &Ref<Piece>) -> bool {
        let g: Ref<Game> = self.m.game();
        let me: Ref<Player> = g.player.get();
        let s: Ref<items::Stack> = p.stack.clone();
        let own: bool = p.where_.starts_with(&s!("Own")) || p.where_.equals(&s!("Simple hat"));
        let c: Ref<items::Stack> = if !s.tool.peek().is_null() { items::Stack::new(s.tool.peek()) } else { items::Stack::new_1(s.wear.peek()) };
        if me.bag.add(&c) > 0 {
            g.toast(&s!("Your bag is full"));
            g.sound.ui(&s!("nope"), 0.5, 1.);
            return false;
        }
        (p.off)();
        let at: Arr<f64> = if self.body.peek().limps.is_empty() { self.body.peek().mid() } else { self.body.peek().limps.at(0).r.peek().centre() };
        g.sound.ui(&(if !s.tool.peek().is_null() { s!("clang") } else if s.wear.peek().line() == wear::Line::PLATE { s!("clink") } else { s!("cloth") }),
            if !s.tool.peek().is_null() { 0.28 } else { 0.6 }, if !s.tool.peek().is_null() { 1.5 } else { 0.95 + g.rnd.next_double() * 0.15 });
        g.fx.burst(Fx::PUFF, 6, at[0], at[1] + 0.2, at[2], 0.3, 0.8, 0.10, 0.7, 0x60c8b898, 1., 0.);
        if Rarity::of_stack(&s).ordinal() > 1 { g.sound.ui(&s!("glitter"), 0.5, 1.1); }
        g.goal(&s!("loot"));
        // the dead of a town have friends
        if self.body.peek().civil() && self.body.peek().road.peek().is_null() && !self.body.peek().robbed.get() {
            self.body.peek().robbed.set(true);
            let mut saw: Ref<Mob> = Ref::NULL;
            for o in g.mobs.look() {
                if *o != self.body.get() && !o.dead() && o.civil() && o.road.peek().is_null() && o.dist(self.body.peek().up_to::<Actor>()) < 18.
                    && o.sees(&me.a, 18.) { saw = o.clone(); }
            }
            if !saw.is_null() && !saw.town().is_null() {
                g.renown_2(&saw.town().site, -2);
                saw.set_trust(saw.trust() - 2.);
                saw.cry(&s!("gasp"), 1.);
                saw.act(Gesture::GASP);
                g.toast(&cat!(saw.name.get(), " saw you rob the dead. People will talk about it"));
            }
        }
        if Fallen::best(self.body.peek().up_to::<Actor>()) < 0 { self.body.peek().set_rest(self.body.peek().die_age() + Fallen::AFTER); }
        true
    }
    pub fn take_all(&self) {
        let mut n: i32 = 0;
        for p in Fallen::pieces(self.body.peek().up_to::<Actor>()).iter() {
            if !self.take(&p) { break; }
            n += 1;
        }
        if n > 0 && Fallen::pieces(self.body.peek().up_to::<Actor>()).is_empty() { self.m.close(); }
    }
    pub fn open(&self, b: &Ref<Mob>) {
        self.body.set(b.clone());
        self.scroll.set(0.);
        if b.kind.get() == actor::Kind::FOLK && b.cut.get() > 0 && !b.person.peek().is_null() {
            b.g.cast.bare(b.cut.get(), &b.person.get());
            b.g.cast.under(b.cut.get(), &b.person.get());
        }
        self.m.open(Menu::LOOT, false);
    }
    /// The list stands beside the body, so one can see it get lighter.
    pub fn draw(&self, W: f32, H: f32) {
        let g: Ref<Game> = self.m.game();
        let u: Ref<Ui> = self.m.ui();
        if self.body.peek().is_null() || !self.body.peek().dead() || self.body.peek().die_age() > self.body.peek().rest()
            || !g.mobs.contains(&self.body.get()) {
            self.m.close();
            return;
        }
        let l: List<Ref<Piece>> = Fallen::pieces(self.body.peek().up_to::<Actor>());
        let row: f32 = 74.;
        let w: f32 = 560.;
        let h: f32 = min(H - 60., 178. + max(1, l.size()) as f32 * row);
        let x: f32 = W - w - max(30., W * 0.06);
        let y: f32 = H / 2. - h / 2.;
        let n: Str = Fallen::title(self.body.peek());
        self.m.frame(x, y, w, h, &n);
        if l.is_empty() { u.text(&s!("There is nothing left to take."), x + w / 2., y + 134., 20., Hud::DIM, 0.5, 0); }
        let top: f32 = y + 88.;
        let space: f32 = h - 178.;
        if l.size() as f32 * row > space && self.m.over(x, top, w, space) { self.scroll.sub(g.win.wheel.get() as f32 * 60.); }
        self.scroll.set(max(0., min(self.scroll.get(), l.size() as f32 * row - space)));
        let mut i: i32 = 0;
        let mut take: Ref<Piece> = Ref::NULL;
        for p in l.iter() {
            let cy: f32 = top + rt::num::inc(&mut i) as f32 * row - self.scroll.get();
            if cy < top - 4. || cy + row > top + space + 6. { continue; }
            let s: Ref<items::Stack> = p.stack.clone();
            let q: Rarity = Rarity::of_stack(&s);
            let o: bool = self.m.over(x + 26., cy, w - 52., row - 8.);
            u.panel(x + 26., cy, w - 52., row - 8., 12., if o { 0xf0243c42_u32 as i32 } else { 0xc0161e24_u32 as i32 },
                if o { Hud::TEAL } else if q == Rarity::COMMON { 0x50d9b468 } else { q.argb() & 0xa0ffffff_u32 as i32 }, if o { 2.4 } else { 1.3 });
            g.hud.slot(x + 32., cy + 5., 56., &s, false);
            let name: Str = s.name();
            let size: f32 = min(21., (21 * 300) as f32 / max(1., u.width(&name, 21., 0)));
            u.text(&name, x + 104., cy + 29., size, if q == Rarity::COMMON { Hud::CREAM } else { q.argb() }, 0., 0);
            u.text(&cat!(p.where_, "  ·  ", if q == Rarity::COMMON { s!("") } else { cat!(q.label, "  ·  ") }, Fallen::left(&s)), x + 104., cy + 52., 15.,
                Hud::DIM, 0., 0);
            let v: Arr<Str> = Fallen::verdict(&g, &s);
            if !v.is_null() {
                u.text(&v[0].clone(), x + w - 42., cy + 29., 18., if v[1].equals(&s!("+")) { Hud::TEAL } else if v[1].equals(&s!("-")) { 0xffd88a78_u32 as i32 } else { Hud::DIM }, 1., 0);
                u.text(&v[2].clone(), x + w - 42., cy + 52., 14., Hud::DIM, 1., 0);
            }
            if o { self.m.tell(&name, &Menu::about(&s), q); }
            if self.m.pressed(&cat!("Take ", name), x + 26., cy, w - 52., row - 8.) { take = p.clone(); }
        }
        if !take.is_null() { self.take(&take); }
        if self.m.button(&s!("Leave"), x + 26., y + h - 74., 150., 50., true) {
            self.m.close();
            return;
        }
        if self.m.button(&s!("Take everything"), x + w - 246., y + h - 74., 220., 50., !l.is_empty()) || !l.is_empty()
            && g.win.pressed(keyc::GLFW_KEY_ENTER) { self.take_all(); }
    }
    pub fn title(b: &Ref<Mob>) -> Str {
        if !b.name.peek().is_null() && !b.name.peek().is_empty() { b.name.get() } else { cat!("Fallen ", Facts::pretty(b.kind.get()).to_lower_case()) }
    }
    pub fn left(s: &Ref<items::Stack>) -> Str {
        let a: i32 = if !s.tool.peek().is_null() { s.tool.peek().uses() - s.tool.peek().used.get() } else { s.wear.peek().uses() - s.wear.peek().used.get() };
        let b: i32 = if !s.tool.peek().is_null() { s.tool.peek().uses() } else { s.wear.peek().uses() };
        cat!(round_f(100. * a as f32 / max(1, b) as f32), "% left")
    }
    /// Is it better than what the hero uses now?
    pub fn verdict(g: &Ref<Game>, s: &Ref<items::Stack>) -> Arr<Str> {
        if !s.wear.peek().is_null() {
            let now: Ref<Wear> = g.player.peek().a.worn[s.wear.peek().slot.get().ordinal()].clone();
            let d: f64 = (s.wear.peek().armor() - (if now.is_null() { 0. } else { now.armor() })) * 100.;
            return arr![say!(&s!("%s%.0f%%"), if d >= 0.5 { Any::of(s!("+")) } else { Any::of(if d <= -0.5 { s!("−") } else { s!("±") }) }, d.abs()),
                if d >= 0.5 { s!("+") } else if d <= -0.5 { s!("-") } else { s!("=") }, s!("armor")];
        }
        let now: Ref<items::Tool> = g.player.peek().tool();
        let d: f64 = s.tool.peek().weapon.damage.get() - (if now.is_null() || now.type_.get().gun() != s.tool.peek().type_.get().gun() { 3. } else { now.weapon.damage.get() });
        arr![say!(&s!("%s%.1f"), if d >= 0.05 { Any::of(s!("+")) } else { Any::of(if d <= -0.05 { s!("−") } else { s!("±") }) }, d.abs()),
            if d >= 0.05 { s!("+") } else if d <= -0.05 { s!("-") } else { s!("=") }, s!("damage")]
    }
}

/// One thing on a body: where it sits, for the list, and what happens to the body when it goes.
#[derive(Default)]
#[repr(C)]
pub struct Piece {
    pub where_: Str,
    pub stack: Ref<items::Stack>,
    pub off: Fun<dyn Fn()>,
}
impl rt::Obj for Piece {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 214, name: "hp.Fallen$Piece", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.stack, to); }
}
#[allow(dead_code)]
impl Piece {
    pub fn new(where_: &Str, stack: &Ref<items::Stack>, off: &Fun<dyn Fn()>) -> Ref<Piece> { Ref::new(Piece { where_: where_.clone(), stack: stack.clone(),
        off: off.clone() }) }
}

