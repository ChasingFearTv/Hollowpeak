#[allow(unused_imports)]
use crate::prelude::*;

/// The hero's cards on the screen: the places on the character page, the ones put aside, and trading them with villagers.
#[derive(Default)]
#[repr(C)]
pub struct Deck {
    pub m: Fin<Ref<Menu>>,
    pub aside: Var<bool>,
    pub mine: Var<Perk>,
    pub theirs: Var<Perk>,
    pub with: Var<Ref<Mob>>,
    pub scroll: Var<f32>,
}
impl rt::Obj for Deck {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 180, name: "hp.Deck", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.m, to);
        rt::cycles::see(&self.mine, to);
        rt::cycles::see(&self.theirs, to);
        rt::cycles::see(&self.with, to);
    }
}
#[allow(dead_code)]
impl Deck {
    pub fn new(m: &Ref<Menu>) -> Ref<Deck> {
        let it = Ref::<Deck>::alloc(); it.construct(m); it
    }
    pub fn construct(&self, m: &Ref<Menu>) { Fin::init(&self.m, m.clone()); }
    pub fn u(&self) -> Ref<Ui> { self.m.ui() }
    pub fn g(&self) -> Ref<Game> { self.m.game() }
    pub fn k(&self) -> Ref<Perks> { self.g().player.peek().perks.clone() }
    /// The places for cards: how many can be used depends on the level.
    pub fn sheet(&self, x: f32, y: f32, w: f32, h: f32) {
        let u: Ref<Ui> = self.u();
        let k: Ref<Perks> = self.k();
        let free: i32 = k.places();
        let cols: i32 = 5;
        let rows: i32 = Perk::SLOTS / cols;
        let gap: f32 = 8.;
        let S: f32 = (w - gap * (cols - 1) as f32) / cols as f32;
        let T: f32 = (h - 84. - gap * (rows - 1) as f32) / rows as f32;
        let mut over: Perk = Perk::NULL;
        let t: Arr<Str> = arr![cat!("Carried  ", k.slots.size(), " / ", free), cat!("Put aside  ", k.box_.size())];
        for i in 0..2 {
            let q: f32 = x + (i * 222) as f32;
            let on: bool = self.aside.get() == (i == 1);
            let o: bool = self.m.over(q, y - 4., 212., 40.);
            u.panel(q, y - 4., 212., 40., 12., if on { 0xf0305058_u32 as i32 } else if o { 0xe02c3a42_u32 as i32 } else { 0xb0182026_u32 as i32 },
                if on { Hud::TEAL } else { 0x50d9b468 }, if on { 2.2 } else { 1.2 });
            u.text(&t[i].clone(), q + 106., y + 23., 19., if on { Hud::CREAM } else { Hud::DIM }, 0.5, 0);
            if self.m.pressed(&(if i == 0 { s!("Carried") } else { s!("Put aside") }), q, y - 4., 212., 40.) { self.aside.set(i == 1); }
        }
        let l: List<Perk> = List::copy_all(&(if self.aside.get() { k.box_.clone() } else { k.slots.clone() }));
        for i in 0..Perk::SLOTS {
            let px: f32 = x + (i % cols) as f32 * (S + gap);
            let py: f32 = y + 48. + (i / cols) as f32 * (T + gap);
            let c: Perk = if i < l.size() { l.get(i) } else { Perk::NULL };
            if c.is_null() {
                let shut: bool = !self.aside.get() && i >= free;
                u.panel(px, py, S, T, 14., if shut { 0x40080b0d } else { 0x60101619 }, if shut { 0x18d9b468 } else { 0x30d9b468 }, 1.2);
                if shut && i % 5 == 2 {
                    u.text(&cat!("Level ", Perks::opens(i)), px + S / 2., py + T / 2. + 6., 16., 0x90d9b468_u32 as i32, 0.5, 0);
                }
                continue;
            }
            let o: bool = self.m.over(px, py, S, T);
            let used: bool = c == k.art.get() || c == k.guardian.get();
            let pick: bool = c.way.get() == perk::Way::ART || c.way.get() == perk::Way::SPIRIT;
            self.tile(c, k.all(c), px, py, S, T, o, used && !self.aside.get());
            if o { over = c; }
            if self.aside.get() {
                if self.m.pressed(&cat!("Card ", c.title), px, py, S, T) {
                    if k.raise(c) { self.g().sound.ui(&s!("cloth"), 0.5, 1.2); } else {
                        self.g().sound.ui(&s!("nope"), 0.5, 1.);
                        self.g().toast(&cat!("All ", free, " places are taken. Put another card aside first"));
                    }
                }
            } else if pick && self.m.pressed(&cat!("Card ", c.title), px, py, S, T) {
                if c.way.get() == perk::Way::ART { k.art.set(c); } else { k.pick(c); }
                self.g().sound.ui(&s!("cloth"), 0.4, 1.3);
            } else if self.m.second(&cat!("Card ", c.title), px, py, S, T) {
                if self.g().fighting() {
                    self.g().sound.ui(&s!("nope"), 0.5, 1.);
                    self.g().toast(&s!("Not in the middle of a fight"));
                } else {
                    k.lay(c);
                    self.g().sound.ui(&s!("cloth"), 0.5, 0.9);
                }
            }
        }
        if !over.is_null() {
            let c: i32 = k.all(over);
            self.m.tell(&over.title, &cat!(Deck::about(over, c), if over.most.get() > 1 { cat!("  You have ", c, " of ", over.most.get(),
                ".") } else { s!("") }, if self.aside.get() { s!("  Rests until you click it.") } else {
                cat!(if over == k.art.get() { s!("  Ready on [ability].") } else if over == k.guardian.get() { s!("  Stands by you.") } else if over.way.get() == perk::Way::ART { s!("  Click to put it on [ability].") } else if over.way.get() == perk::Way::SPIRIT { s!("  Click to call this one.") } else { s!("") }, "  Right-click puts it aside.")
            }), over.rarity.get());
        }
        if self.g().creative.get() {
            if self.m.button(&s!("All cards"), x, y + h - 30., w, 35., true) { self.m.journal(5); }
            return;
        }
        u.text(&(if self.aside.get() { s!("These cards do nothing until you carry them again.") } else { s!("Copies share a place. More places open at levels 15, 25, 35 and 50.") }), x, y + h - 2., 15., Hud::DIM, 0., 0);
    }
    pub fn about(c: Perk, copies: i32) -> Str {
        let s: Str = c.raises(copies);
        cat!(c.way.get().title, ". ", c.says(copies), if s.is_empty() || c.way.get() == perk::Way::SKILL { s!("") } else { cat!(". ", s) }, ".")
    }
    pub fn tile(&self, c: Perk, n: i32, x: f32, y: f32, S: f32, T: f32, over: bool, used: bool) {
        let u: Ref<Ui> = self.u();
        let two: bool = u.width(&c.title, 13., 0) > S - 15. && c.title.contains(&s!(" "));
        let footer: f32 = if two { min(41., T * 0.41) } else { min(33., T * 0.30) };
        self.g().hud.paintings.face(&u, &self.k(), c, x, y, S, T, T - footer, false, n > 0, over, used);
        if two {
            let mut split: i32 = c.title.last_index_of_from(' ' as u16 as i32, c.title.len() / 2 + 2);
            if split < 0 { split = c.title.index_of(' ' as u16 as i32); }
            let color: i32 = if n > 0 || over { Hud::CREAM } else { 0xffb4b9bc_u32 as i32 };
            CardArt::heading(&u, &c.title.substring_to(0, split), x + S / 2., y + T - footer * 0.5 - 2., S - 13., 14., color, 0);
            CardArt::heading(&u, &c.title.substring(split + 1), x + S / 2., y + T - footer * 0.5 + 12., S - 13., 14., color, 0);
        } else {
            CardArt::heading(&u, &c.title, x + S / 2., y + T - footer * 0.5 + 5., S - 15., min(17., footer * 0.59), if n > 0
                || over { Hud::CREAM } else { 0xffb4b9bc_u32 as i32 }, 0);
        }
        if n > 1 {
            u.panel(x + S - 37., y + 7., 30., 22., 5., 0xf0091018_u32 as i32, CardArt::foil(c), 1.4);
            u.text(&cat!("x", n), x + S - 22., y + 23., 15., Hud::CREAM, 0.5, 0);
        }
        if used {
            u.panel(x + 7., y + 7., 23., 22., 5., 0xff0c3537_u32 as i32, Hud::TEAL, 1.5);
            u.rect(x + 14., y + 13.5, 9., 9., 4.5, Hud::TEAL);
        }
    }
    // ------------------------------------------------------------ trading
    /// pesoGems the hero pays for a card.
    pub fn asks(&self, o: &Ref<Mob>, c: Perk) -> i32 { max(1, round(Shop::worth(c) * 1.3 * self.g().player.peek().haggle(o)) as i32) }
    /// pesoGems a villager gives for one: more when the card is about their own trade.
    pub fn gives(&self, o: &Ref<Mob>, c: Perk) -> i32 {
        max(1, round(Shop::worth(c) * (if o.shop().likes(c) { 0.70 } else { 0.50 }) / self.g().player.peek().haggle(o).sqrt()) as i32)
    }
    /// What changes hands besides the cards: above 0 the hero pays, below 0 the villager does, as far as the purse goes.
    pub fn balance(&self, o: &Ref<Mob>, get: Perk, give: Perk) -> i32 {
        let v: i32 = (if get.is_null() { 0 } else { self.asks(o, get) }) - (if give.is_null() { 0 } else { self.gives(o, give) });
        if v < 0 { -min(-v, o.shop().purse.get()) } else { v }
    }
    /// Why a deal cannot be made, or null.
    pub fn no(&self, o: &Ref<Mob>, get: Perk, give: Perk) -> Str {
        if get.is_null() && give.is_null() { return s!("Choose a card of theirs, one of yours, or both"); }
        if get == give { return s!("That would be the same card"); }
        if !get.is_null() && self.k().all(get) >= get.most.get() { return cat!("You have every copy of ", get.title, " that counts"); }
        if self.g().fighting() { return s!("Not in the middle of a fight"); }
        let v: i32 = self.balance(o, get, give);
        if v > 0 && !self.g().creative.get() && self.g().player.peek().bag.count(Items::PESO) < v { cat!("You need ", v, " pesoGems") } else if get.is_null()
            && o.shop().purse.get() == 0 { s!("They have nothing left to pay with") } else { Str::NULL }
    }
    /// One card for another, or for pesoGems.
    pub fn deal(&self, o: &Ref<Mob>, get: Perk, give: Perk) -> bool {
        if !self.no(o, get, give).is_null() { return false; }
        let s: Ref<Shop> = o.shop();
        let b: Ref<Bag> = self.g().player.peek().bag.clone();
        let v: i32 = self.balance(o, get, give);
        if v > 0 {
            if !self.g().creative.get() { b.take(Items::PESO, v); }
            s.purse.add(v);
        } else if v < 0 {
            s.purse.add(v);
            let q: Ref<items::Stack> = items::Stack::new_2(Items::PESO, -v);
            q.n.set(b.add(&q));
            if q.n.get() > 0 {
                self.g().drop_(&q, self.g().player.peek().a.m.x(), self.g().player.peek().a.m.y() + 1., self.g().player.peek().a.m.z(), 0., 2., 0.);
            }
        }
        if !give.is_null() {
            self.k().lose(give);
            s.deck.add(give);
        }
        if !get.is_null() {
            s.deck.remove(&get);
            let room: bool = self.k().has(get) || self.k().slots.size() < self.k().places();
            self.k().give(get);
            self.g().toast(&cat!(get.title, if room { s!(" is yours") } else { s!(" is put aside until you have a free place") }));
        }
        self.m.dealt(o, &s, true, !get.is_null() && get.rarity.get().ordinal() > 3);
        true
    }
    pub fn trade(&self, o: &Ref<Mob>, x: f32, y: f32, w: f32, h: f32) {
        if *o != self.with.get() {
            self.with.set(o.clone());
            self.mine.set(self.theirs.put(Perk::NULL));
            self.scroll.set(0.);
        }
        let u: Ref<Ui> = self.u();
        let s: Ref<Shop> = o.shop();
        let k: Ref<Perks> = self.k();
        let gap: f32 = 8.;
        let half: f32 = (w - 26.) / 2.;
        let bar: f32 = 92.;
        let gh: f32 = h - bar - 34.;
        let mut over: Perk = Perk::NULL;
        let mut his: bool = false;
        u.text(&s!("Their cards"), x, y + 14., 19., Hud::GOLD, 0., 0);
        u.text(&s!("Your cards"), x + half + 26., y + 14., 19., Hud::GOLD, 0., 0);
        if s.deck.is_empty() { u.text(&s!("No cards left. New ones come with new goods."), x, y + 60., 16., Hud::DIM, 0., 0); }
        let c1: i32 = 4;
        let S: f32 = (half - gap * (c1 - 1) as f32) / c1 as f32;
        let T: f32 = S * 1.10;
        let mut i: i32 = 0;
        for c in List::copy_all(&s.deck).iter() {
            let px: f32 = x + (i % c1) as f32 * (S + gap);
            let py: f32 = y + 28. + (i / c1) as f32 * (T + gap);
            if py + T > y + 28. + gh { break; }
            let v: bool = self.m.over(px, py, S, T);
            self.tile(c, 1, px, py, S, T, v, self.theirs.get() == c);
            if v {
                over = c;
                his = true;
            }
            if self.m.pressed(&cat!("Their card ", i), px, py, S, T) { self.theirs.set(if self.theirs.get() == c { Perk::NULL } else { c }); }
            i += 1;
        }
        let own: List<Perk> = List::copy_all(&k.box_);
        for c in k.slots.iter() { own.add(c); }
        if !self.mine.get().is_null() && k.all(self.mine.get()) == 0 { self.mine.set(Perk::NULL); }
        if !self.theirs.get().is_null() && !s.deck.contains(&self.theirs.get()) { self.theirs.set(Perk::NULL); }
        let bx: f32 = x + half + 26.;
        let tall: f32 = ((own.size() + c1 - 1) / c1) as f32 * (T + gap);
        let top: f32 = y + 28.;
        if self.m.over(bx, top, half, gh) { self.scroll.set(self.scroll.get() - self.g().win.wheel.get() as f32 * 80.); }
        self.scroll.set(max(0., min(max(0., tall - gh), self.scroll.get())));
        if own.is_empty() { u.text(&s!("You hold no cards yet. Every level brings one."), bx, y + 60., 16., Hud::DIM, 0., 0); }
        u.clip(bx - 4., top - 4., half + 8., gh + 8.);
        i = 0;
        for c in own.iter() {
            let px: f32 = bx + (i % c1) as f32 * (S + gap);
            let py: f32 = top + (i / c1) as f32 * (T + gap) - self.scroll.get();
            let in_: bool = self.m.over(bx, top, half, gh);
            let v: bool = in_ && self.m.over(px, py, S, T);
            self.tile(c, k.all(c), px, py, S, T, v, self.mine.get() == c);
            if v {
                over = c;
                his = false;
            }
            self.m.spot(&cat!("My card ", i), px + S / 2., py + T / 2.);
            if v && self.m.pressed(&cat!("My card ", i), px, py, S, T) { self.mine.set(if self.mine.get() == c { Perk::NULL } else { c }); }
            i += 1;
        }
        u.no_clip();
        if tall > gh {
            u.rect(bx + half + 2., top + self.scroll.get() / tall * gh, 4., gh * gh / tall, 2., 0x80d9b468_u32 as i32);
        }
        let by: f32 = y + h - bar;
        u.panel(x, by, w, bar, 14., 0xc0121a1f_u32 as i32, 0x70d9b468, 1.3);
        let no: Str = self.no(o, self.theirs.get(), self.mine.get());
        let v: i32 = if self.theirs.get().is_null() && self.mine.get().is_null() { 0 } else { self.balance(o, self.theirs.get(), self.mine.get()) };
        let what: Str = if self.theirs.get().is_null() && self.mine.get().is_null() { s!("Nothing chosen yet") } else if self.theirs.get().is_null() { cat!("You sell ", self.mine.get().title) } else if self.mine.get().is_null() { cat!("You buy ", self.theirs.get().title) } else { cat!(self.mine.get().title, "  for  ", self.theirs.get().title) };
        u.text(&what, x + 20., by + 36., min(22., 22. * (w - 250.) / u.width(&what, 22., 0)), Hud::CREAM, 0., 0);
        let all: bool = v < 0 && -v == s.purse.get();
        u.text(&(if !no.is_null() { no.clone() } else if v == 0 { s!("An even trade") } else if v > 0 { cat!("You pay ", v,
            " pesoGems") } else { cat!("You get ", -v, " pesoGems", if all { s!(", all they have") } else { s!("") }) }), x + 20., by + 68., 17.,
            if !no.is_null() { Hud::DIM } else if v > 0 { Hud::GOLD } else { 0xffa8e8c0_u32 as i32 }, 0., 0);
        if self.m.button(&(if !self.theirs.get().is_null() && !self.mine.get().is_null() { s!("Swap") } else if !self.mine.get().is_null() { s!("Sell card") } else { s!("Buy card") }), x + w - 200., by + 20., 180., 52., no.is_null()) {
            if self.deal(o, self.theirs.get(), self.mine.get()) { self.theirs.set(Perk::NULL); }
            if !self.mine.get().is_null() && k.all(self.mine.get()) == 0 { self.mine.set(Perk::NULL); }
        }
        if !over.is_null() {
            let c: i32 = k.all(over);
            self.m.tell(&over.title, &cat!(Deck::about(over, min(over.most.get(), if his { c + 1 } else { 1 })),
                if his { if c > 0 { cat!("  With this one you have ", c + 1, ".") } else { s!("") } } else if c > 1 { cat!("  You have ", c,
                " and give one.") } else { s!("") }, "  ", if his { cat!("Costs ", self.asks(o, over)) } else { cat!("Brings ", self.gives(o, over)) },
                " pesoGems."), over.rarity.get());
        }
    }
}

