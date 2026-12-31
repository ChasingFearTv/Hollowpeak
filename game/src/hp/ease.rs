#[allow(unused_imports)]
use crate::prelude::*;

/// Small kindnesses: the hand is filled again from the bag, the right tool is picked by itself, chests nearby lend what they hold and take back
/// what belongs in them, running goes on by itself, and the screen grows quiet when nothing happens.
#[derive(Default)]
#[repr(C)]
pub struct Ease {
    pub g: Fin<Ref<Game>>,
    // ------------------------------------------------------------ hands
    pub slot: Var<i32>,
    pub lent: Var<i32>,
    pub chosen: Var<i32>,
    pub was: Var<Ref<items::Stack>>,
    pub idle: Var<f64>,
    /// Running on by itself.
    pub on: Var<bool>,
    // ------------------------------------------------------------ quiet
    pub calm: Var<f64>,
    pub slot_seen: Var<i32>,
    pub hp_seen: Var<f32>,
    /// How clearly hearts and bars are shown, 0 to 1.
    pub shown: Var<f32>,
}
impl rt::Obj for Ease {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 207, name: "hp.Ease", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.was, to);
    }
}
#[allow(dead_code)]
impl Ease {
    pub const REACH: f64 = 10.;
    pub fn new(g: &Ref<Game>) -> Ref<Ease> {
        let it = Ref::<Ease>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        self.slot.set(-1);
        self.lent.set(-1);
        self.chosen.set(-1);
        self.slot_seen.set(-1);
        self.shown.set(1.);
        Fin::init(&self.g, g.clone());
    }
    // ------------------------------------------------------------ chests nearby
    /// The hero's own chests within reach: placed by hand, or already looked into.
    pub fn chests(&self) -> List<Ref<Bag>> {
        let l: List<Ref<Bag>> = List::new();
        let m: Ref<Mover> = self.g.player.peek().a.m.clone();
        for e in self.g.chests.entries().iter() {
            let p: Arr<i32> = self.at(e.get_key());
            if (p[0] as f64 + 0.5 - m.x()).abs() > Ease::REACH || (p[2] as f64 + 0.5 - m.z()).abs() > Ease::REACH
                || (p[1] as f64 - m.y()).abs() > 5. { continue; }
            let v: i32 = self.g.world.peek().get(p[0], p[1], p[2]);
            if v & 255 == Blocks::CHEST && v & Blocks::PLACED != 0 { l.add(e.get_value()); }
        }
        l
    }
    /// The place behind a key of Game.key.
    pub fn at(&self, k: i64) -> Arr<i32> { Game::at(k) }
    /// Puts everything from the bag (not the bar) into the chests that already hold the same. Returns how many things went.
    pub fn stow(from: &Ref<Bag>, to: &List<Ref<Bag>>) -> i32 {
        let mut n: i32 = 0;
        {
            let mut i: i32 = 9;
            while i < from.s.len() {
                'c1: {
                    let q: Ref<items::Stack> = from.s[i].clone();
                    if q.is_null() || !q.tool.peek().is_null() || !q.wear.peek().is_null() { break 'c1; }
                    for b in to.look() {
                        if q.n.get() <= 0 { break; }
                        let mut has: bool = false;
                        for o in b.s.slice() { has |= !o.is_null() && o.same(&q); }
                        if !has { continue; }
                        let left: i32 = b.add(&q);
                        n += q.n.get() - left;
                        q.n.set(left);
                    }
                    if q.n.get() <= 0 { from.s.set(i, Ref::NULL); }
                }
                i += 1;
            }
        }
        if n > 0 { from.changes.add(1); }
        n
    }
    /// Everything from one into the other, as far as it fits.
    pub fn all(from: &Ref<Bag>, to: &Ref<Bag>) -> i32 {
        let mut n: i32 = 0;
        {
            let mut i: i32 = 0;
            while i < from.s.len() {
                'c2: {
                    let q: Ref<items::Stack> = from.s[i].clone();
                    if q.is_null() { break 'c2; }
                    let left: i32 = to.add(&q);
                    n += q.n.get() - left;
                    q.n.set(left);
                    if left <= 0 { from.s.set(i, Ref::NULL); }
                }
                i += 1;
            }
        }
        from.changes.add(1);
        n
    }
    /// Every moment of play: fills an emptied hand, and puts a borrowed tool back.
    pub fn update(&self, dt: f64, active: bool) {
        let p: Ref<Player> = self.g.player.get();
        let mut h: Ref<items::Stack> = p.held();
        let dropped: bool = active && Key::DROP.hit(&self.g.win);
        if self.g.opt.refill.get() && active && !dropped && h.is_null() && !self.was.peek().is_null() && self.slot.get() == p.slot.get() {
            for i in 9..36 {
                let q: Ref<items::Stack> = p.bag.s[i].clone();
                if q.is_null() || !(if !self.was.peek().tool.peek().is_null() { !q.tool.peek().is_null()
                    && q.tool.peek().type_.get() == self.was.peek().tool.peek().type_.get() } else { q.same(self.was.peek()) }) { continue; }
                p.bag.s.set(p.slot.get(), q.clone());
                p.bag.s.set(i, Ref::NULL);
                p.bag.changes.add(1);
                h = q.clone();
                self.g.sound.ui(&s!("pickup"), 0.25, 1.3);
                break;
            }
        }
        self.was.set(if h.is_null() { Ref::NULL } else if !h.tool.peek().is_null() || !h.wear.peek().is_null() { h.clone() } else { h.copy(max(1,
            h.n.get())) });
        self.slot.set(p.slot.get());
        if self.lent.get() >= 0 {
            if p.slot.get() != self.chosen.get() { self.lent.set(-1); } else if Key::ATTACK.held(&self.g.win) { self.idle.set(0.); } else if self.idle.put(self.idle.get() + dt) > 0.9 {
                p.slot.set(self.lent.get());
                self.lent.set(-1);
                self.slot.set(-1);
            }
        }
    }
    /// The best tool on the bar for a block, if it is clearly better than the one in the hand.
    pub fn tool(&self, id: i32) {
        let p: Ref<Player> = self.g.player.get();
        if !self.g.opt.right_tool.get() || self.g.creative.get() || self.g.decor.on.get() { return; }
        let mut best: f64 = Player::time(&p.tool(), id) * 0.72;
        let mut at: i32 = -1;
        for i in 0..9 {
            let q: Ref<items::Stack> = p.bag.s[i].clone();
            if q.is_null() || q.tool.peek().is_null() || !q.tool.peek().type_.get().digs() { continue; }
            let mut t: f64 = Player::time(q.tool.peek(), id);
            if !Player::yields(q.tool.peek(), id) { t *= 4.; }
            if t < best {
                best = t;
                at = i;
            }
        }
        if at < 0 || at == p.slot.get() { return; }
        if self.lent.get() < 0 { self.lent.set(p.slot.get()); }
        p.slot.set(self.chosen.put(at));
        self.slot.set(-1);
        self.idle.set(0.);
    }
    /// Is it walking by itself now?
    pub fn onward(&self, active: bool) -> bool {
        let w: Ref<Window> = self.g.win.clone();
        if active && Key::ONWARD.hit(&w) {
            self.on.set(!self.on.get());
            self.g.toast(&(if self.on.get() { s!("Walking on by itself") } else { s!("Stopped") }));
        }
        if self.on.get() && (self.g.player.peek().a.dead() || Key::BACK.held(&w) || Key::FORWARD.hit(&w)
            || !self.g.player.peek().a.seat.peek().is_null()) { self.on.set(false); }
        self.on.get() && active
    }
    pub fn quiet(&self, dt: f64) {
        let p: Ref<Player> = self.g.player.get();
        let f: Ref<Fighter> = p.a.f.get();
        let busy: bool = !self.g.opt.quiet.get() || self.g.creative.get() || self.g.fighting() || p.a.hp() < p.a.max() - 0.5
            || f.stamina.get() < f.max_stamina.get() - 1. || p.mana.get() < p.max_mana() - 1. || p.slot.get() != self.slot_seen.get()
            || !p.lock.peek().is_null() || self.g.build.on.get() || self.g.menu.is_open() || p.breath.get() < 19.5 || !p.tool().is_null()
                && !p.tool().weapon.gun.peek().is_null();
        self.slot_seen.set(p.slot.get());
        self.calm.set(if busy { 0. } else { self.calm.get() + dt });
        let want: f32 = (if self.calm.get() > 5. { 0 } else { 1 }) as f32;
        self.shown.add((want - self.shown.get()) * min(1., dt * (if want > self.shown.get() { 10. } else { 2.2 })) as f32);
        if ((want - self.shown.get()).abs() as f64) < 0.01 { self.shown.set(want); }
    }
}

