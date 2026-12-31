#[allow(unused_imports)]
use crate::prelude::*;

/// The three big pages of the hero's menu (character, inventory, journal), and the screens of cauldron, altar and conversation that feed them.
#[derive(Default)]
#[repr(C)]
pub struct Journal {
    pub m: Fin<Ref<Menu>>,
    pub part: Var<i32>,
    pub line: Var<i32>,
    pub scroll: Var<f32>,
    pub reach: Var<f32>,
    /// The page Tab opens.
    pub last: Var<i32>,
    pub tall: Var<f32>,
    pub shown: Var<Any>,
    /// For pictures.
    pub show_all: Var<bool>,
    // ------------------------------------------------------------ cauldron
    pub pot: Fin<Ref<Bag>>,
    pub word: Var<Str>,
    pub word_t: Var<f64>,
    pub at: Var<Arr<i32>>,
    // ------------------------------------------------------------ altar
    pub slab: Fin<Ref<Bag>>,
    pub pick_p: Var<Power>,
    pub pick_b: Var<wear::Boon>,
    pub rare: Var<bool>,
    pub pick: Var<Charm>,
    pub said: Var<Str>,
    pub said_by: Var<Ref<Mob>>,
}
impl rt::Obj for Journal {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 283, name: "hp.Journal", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.m, to);
        rt::cycles::see(&self.shown, to);
        rt::cycles::see(&self.pot, to);
        rt::cycles::see(&self.at, to);
        rt::cycles::see(&self.slab, to);
        rt::cycles::see(&self.pick_p, to);
        rt::cycles::see(&self.pick_b, to);
        rt::cycles::see(&self.pick, to);
        rt::cycles::see(&self.said_by, to);
    }
}
/// What all of `Journal` share.
#[derive(Default)]
pub struct JournalStatics {
    pub PAGES: Fin<Arr<Str>>,
    pub SCREENS: Fin<Arr<i32>>,
    pub PARTS: Fin<Arr<Str>>,
}
static JOURNAL_STATICS: rt::shared::Statics<JournalStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Journal {
    pub const PAPER: i32 = 0xfff0e2bc_u32 as i32;
    pub const INKY: i32 = 0xff4a3a24_u32 as i32;
    pub const INKY2: i32 = 0xff7a6040_u32 as i32;
    pub const RIM: i32 = 0xff8a6a3a_u32 as i32;
    #[inline]
    pub fn st() -> &'static JournalStatics { JOURNAL_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static JournalStatics) {
        Fin::init(&st.PAGES, arr![s!("Character"), s!("Inventory"), s!("Journal")]);
        Fin::init(&st.SCREENS, arr![Menu::SHEET, Menu::CRAFT, Menu::JOURNAL]);
        Fin::init(&st.PARTS, arr![s!("Quests"), s!("Notes"), s!("Books"), s!("Enchantments"), s!("Potions"), s!("Cards"), s!("Achievements")]);
    }
    pub fn new(m: &Ref<Menu>) -> Ref<Journal> {
        let it = Ref::<Journal>::alloc(); it.construct(m); it
    }
    pub fn construct(&self, m: &Ref<Menu>) {
        self.last.set(Menu::CRAFT);
        Fin::init(&self.pot, Bag::new(3));
        self.word.set(s!(""));
        Fin::init(&self.slab, Bag::new(1));
        Fin::init(&self.m, m.clone());
    }
    pub fn g(&self) -> Ref<Game> { self.m.game() }
    pub fn u(&self) -> Ref<Ui> { self.m.ui() }
    pub fn p(&self) -> Ref<Player> { self.m.game().player.get() }
    pub fn page(screen: i32) -> bool { screen == Menu::SHEET || screen == Menu::CRAFT || screen == Menu::JOURNAL }
    /// Turns to one of the three pages, keeping a workbench in reach.
    pub fn turn(&self, i: i32) { self.m.turn(Journal::st().SCREENS[i]); }
    /// Opens the journal at one of its parts.
    pub fn show(&self, part: i32) {
        self.part.set(part);
        self.line.set(0);
        self.scroll.set(0.);
        self.m.open(Menu::JOURNAL, false);
    }
    /// The three big tabs above the frame.
    pub fn tabs(&self, W: f32, y: f32) {
        let u: Ref<Ui> = self.u();
        let w: f32 = 236.;
        let x: f32 = W / 2. - w * 1.5 - 8.;
        self.last.set(self.m.screen.get());
        if self.m.screen.get() == Menu::JOURNAL { self.p().lore.fresh.set(0); }
        for i in 0..3 {
            let q: f32 = x + i as f32 * (w + 8.);
            let on: bool = self.m.screen.get() == Journal::st().SCREENS[i];
            let o: bool = self.m.over(q, y, w, 48.);
            if !(on && u.part(&s!("tab on"), q, y, w, 48., -1)) && !u.part(&s!("tab"), q, y, w, 48., if on || o { -1 } else { 0xffc0c0c0_u32 as i32 }) {
                u.panel(q, y, w, 48., 14., if on { 0xf0305058_u32 as i32 } else if o { 0xe02c3a42_u32 as i32 } else { 0xe0182026_u32 as i32 },
                    if on { Hud::TEAL } else { 0x90d9b468_u32 as i32 }, if on { 2.4 } else { 1.3 });
            }
            u.text(&Journal::st().PAGES[i].clone(), q + w / 2., y + 32., 23., if on { Hud::TEAL } else { Hud::CREAM }, 0.5, 1);
            u.text(&cat!(i + 1), q + 18., y + 30., 15., if on { Hud::TEAL } else { Hud::DIM }, 0.5, 0);
            let news: bool = i == 0 && self.p().growth.open.get() > 0 || i == 2 && self.p().lore.fresh.get() > 0;
            if news { u.panel(q + w - 26., y + 17., 13., 13., 6.5, 0xffffc845_u32 as i32, 0xffffffff_u32 as i32, 1.5); }
            if self.m.pressed(&Journal::st().PAGES[i], q, y, w, 48.) && !on { self.turn(i); }
        }
    }
    // ------------------------------------------------------------ 1: who the hero is
    pub fn sheet(&self, W: f32, H: f32) {
        let u: Ref<Ui> = self.u();
        let p: Ref<Player> = self.p();
        let a: Ref<Actor> = p.a.clone();
        let q: Ref<Growth> = p.growth.clone();
        let w: f32 = min(1420., W - 40.);
        let h: f32 = 880.;
        let x: f32 = W / 2. - w / 2.;
        let y: f32 = H / 2. - h / 2. + 24.;
        self.m.frame(x, y, w, h, &Str::NULL);
        self.tabs(W, y - 58.);
        let lx: f32 = x + 36.;
        let lw: f32 = 340.;
        self.m.figure(lx, y + 34., lw, 560.);
        let mut cy: f32 = y + 634.;
        let identity: Str = Str::join_arr(&s!("  "), &arr![a.person.peek().pronouns.get(), a.person.peek().identity.get()]).trim();
        u.text(&a.person.peek().name.get(), lx, cy, 30., Hud::CREAM, 0., 1);
        if !identity.is_empty() {
            u.text(&identity, lx, cy - 34., min(16., 16. * lw / max(1., u.width(&identity, 16., 0))), Hud::TEAL, 0., 0);
        }
        u.text(&cat!("Level ", q.level.get()), lx + lw, cy, 24., Hud::GOLD, 1., 1);
        cy += 16.;
        u.rect(lx, cy, lw, 9., 4.5, 0xff202c34_u32 as i32);
        u.rect(lx, cy, (lw as f64 * q.share()) as f32, 9., 4.5, Hud::GOLD);
        cy += 30.;
        u.text(&(if self.g().creative.get() { s!("Unlimited XP and EP") } else if q.done() { s!("The highest level") } else { cat!(q.xp.get() as i32, " of ",
            Growth::need(q.level.get()), " experience") }), lx, cy, 16., Hud::DIM, 0., 0);
        u.text(&cat!("Day ", self.g().day.get()), lx + lw, cy, 16., Hud::DIM, 1., 0);
        cy += 22.;
        if self.g().creative.get() || q.open.get() > 0 {
            if self.m.button(&(if self.g().creative.get() || q.open.get() == 1 { s!("Level up") } else { cat!("Level up (", q.open.get(), ")") }), lx, cy, lw,
                50., true) {
                self.m.open(Menu::LEVEL, false);
                return;
            }
        } else {
            u.text(&(if q.done() { s!("Trade cards in towns to change what you can do") } else { s!("Next level: health, stamina or magic, and a card") }), lx,
                cy + 22., 14., Hud::DIM, 0., 0);
        }
        if self.m.button(&s!("Change looks"), lx, y + h - 82., lw, 46., true) {
            self.m.maker.change();
            return;
        }
        // what the hero can do
        let mx: f32 = lx + lw + 40.;
        let mw: f32 = 420.;
        let mut my: f32 = y + 58.;
        let n: Arr<Str> = arr![s!("Health"), s!("Stamina"), s!("Magic")];
        let now: Arr<f64> = arr![a.hp(), a.f.peek().stamina.get(), p.mana.get()];
        let top: Arr<f64> = arr![a.max(), a.f.peek().max_stamina.get(), p.max_mana()];
        let col: Arr<i32> = arr![0xfff4606e_u32 as i32, 0xff8ee04e_u32 as i32, 0xff5aa8ff_u32 as i32];
        for i in 0..3 {
            u.text(&n[i].clone(), mx, my, 19., Hud::CREAM, 0., 0);
            u.rect(mx + 92., my - 13., mw - 200., 14., 7., 0xff202c34_u32 as i32);
            u.rect(mx + 92., my - 13., ((mw - 200.) as f64 * max(0., min(1., now[i] / top[i]))) as f32, 14., 7., col[i]);
            u.text(&cat!(now[i].ceil() as i32, " / ", top[i] as i32), mx + mw, my, 18., col[i], 1., 0);
            my += 31.;
        }
        my += 16.;
        for s in Skill::st().ALL.iter() {
            let v: i32 = p.stats[s.ordinal()];
            let o: bool = self.m.over(mx, my - 4., mw, 72.);
            u.panel(mx, my - 4., mw, 72., 12., if o { 0xe02c3a42_u32 as i32 } else { 0xa0101619_u32 as i32 }, if o { s.color.get() } else { 0x40d9b468 }, 1.3);
            u.panel(mx + 10., my + 6., 52., 52., 26., 0xe0121a20_u32 as i32, s.color.get(), 2.4);
            u.text(&cat!(v), mx + 36., my + 41., 24., s.color.get(), 0.5, 1);
            u.text(&s.title, mx + 78., my + 21., 20., Hud::CREAM, 0., 1);
            let e: Arr<Str> = s.effects(v);
            u.text(&cat!(e[0].clone(), ", ", Journal::low(&e[1])), mx + 78., my + 41., 14., Hud::DIM, 0., 0);
            u.text(&e[2].clone(), mx + 78., my + 58., 14., Hud::DIM, 0., 0);
            if o {
                self.m.tell(&cat!(s.title, " ", v), &cat!(s.about, ". 10 is ordinary. ", p.born[s.ordinal()], " of your own",
                    if p.perks.raised(s.ordinal()) > 0 { cat!(", ", p.perks.raised(s.ordinal()), " from cards.") } else { s!(". Cards can raise it.") }),
                    Rarity::NULL);
            }
            my += 78.;
        }
        my += 24.;
        u.text(&s!("Right now"), mx, my, 20., Hud::GOLD, 0., 1);
        my += 8.;
        let l: List<Arr<Str>> = self.facts();
        let hw: f32 = mw / 2.;
        {
            let mut i: i32 = 0;
            while i < l.size() {
                let fx: f32 = mx + (i % 2) as f32 * hw;
                let fy: f32 = my + 20. + (i / 2 * 24) as f32;
                u.text(&l.at(i)[0].clone(), fx, fy, 16., Hud::DIM, 0., 0);
                u.text(&l.at(i)[1].clone(), fx + hw - 18., fy, 16., Hud::CREAM, 1., 0);
                i += 1;
            }
        }
        my += (20 + (l.size() + 1) / 2 * 24 + 12) as f32;
        self.works(mx, my, mw, y + h - 34.);
        self.m.deck.sheet(mx + mw + 40., y + 34., x + w - 36. - (mx + mw + 40.), h - 68.);
    }
    pub fn low(s: &Str) -> Str { cat!(s.substring_to(0, 1).to_lower_case(), s.substring(1)) }
    pub fn facts(&self) -> List<Arr<Str>> {
        let p: Ref<Player> = self.p();
        let t: Ref<items::Tool> = p.tool();
        let l: List<Arr<Str>> = List::new();
        let mut foes: i32 = 0;
        for k in actor::Kind::values().iter() {
            if k.foe() { foes += self.g().kills[k.ordinal()]; }
        }
        l.add(arr![s!("Armor"), say!(&s!("%.0f %%"), p.armor() * 100.)]);
        l.add(arr![s!("In hand"), if t.is_null() { s!("fists") } else { say!(&s!("%.0f damage"), t.weapon.damage.get()) }]);
        l.add(arr![s!("Rare finds"), if p.luck() > 0.05 { say!(&s!("luck %.1f"), p.luck()) } else { s!("as usual") }]);
        l.add(arr![s!("Money"), cat!(p.bag.count(Items::PESO))]);
        l.add(arr![s!("Foes beaten"), cat!(foes)]);
        l.add(arr![s!("Promises kept"), cat!(self.g().quests.past.size())]);
        l
    }
    /// Potions and enchantments that work right now.
    pub fn works(&self, x: f32, mut y: f32, w: f32, end: f32) {
        let u: Ref<Ui> = self.u();
        let o: Ref<Lore> = self.p().lore.clone();
        let l: List<Arr<Any>> = List::new();
        if o.rested.get() > 0. {
            l.add(arr![Any::of(cat!("Well rested  ", Journal::clock(o.rested.get()), ": ", Lore::RESTED_TEXT)), Any::of(0xffffd880_u32 as i32)]);
        }
        for b in Brew::st().ALL.iter() {
            if o.on(b) {
                l.add(arr![Any::of(cat!(b.title, "  ", Journal::clock(o.left(b)))), Any::of(0xff000000_u32 as i32 | b.color.get())]);
            }
        }
        let t: Ref<items::Tool> = self.p().tool();
        if !t.is_null() {
            for q in arr![t.power.get(), t.power2.get()].iter() {
                if q != Power::NONE { l.add(arr![Any::of(cat!(q.title, ": ", q.about)), Any::of(0xffc8a8ff_u32 as i32)]); }
            }
        }
        for k in self.p().a.worn.slice() {
            if !k.is_null() && k.boon.get() != wear::Boon::NONE {
                l.add(arr![Any::of(cat!(k.boon.get().title, ": ", k.boon.get().about)), Any::of(0xffa8d8ff_u32 as i32)]);
            }
        }
        for q in l.iter() {
            if y + 18. > end { return; }
            u.panel(x, y + 4., 9., 9., 4.5, q[1].clone().take::<i32>(), 0, 0.);
            y = u.wrap(&q[0].clone().take::<Str>(), x + 18., y + 14., w - 20., 15., Hud::CREAM, 0) + 6.;
        }
    }
    pub fn clock(s: f64) -> Str {
        let t: i32 = s.ceil() as i32;
        cat!(t / 60, ":", if t % 60 < 10 { s!("0") } else { s!("") }, t % 60)
    }
    // ------------------------------------------------------------ 3: what the hero knows
    pub fn journal(&self, W: f32, H: f32) {
        let u: Ref<Ui> = self.u();
        let w: f32 = min(1420., W - 40.);
        let h: f32 = 880.;
        let x: f32 = W / 2. - w / 2.;
        let y: f32 = H / 2. - h / 2. + 24.;
        self.m.frame(x, y, w, h, &Str::NULL);
        self.tabs(W, y - 58.);
        let bx: f32 = x + 28.;
        let bw: f32 = 232.;
        let mut by: f32 = y + 40.;
        for i in 0..Journal::st().PARTS.len() {
            let on: bool = i == self.part.get();
            let o: bool = self.m.over(bx, by, bw, 50.);
            u.panel(bx, by, bw, 50., 13., if on { 0xf0305058_u32 as i32 } else if o { 0xe02c3a42_u32 as i32 } else { 0xb0182026_u32 as i32 },
                if on { Hud::TEAL } else { 0x60d9b468 }, if on { 2.2 } else { 1.2 });
            u.text(&Journal::st().PARTS[i].clone(), bx + 20., by + 32., 20., if on { Hud::TEAL } else { Hud::CREAM }, 0., 0);
            u.text(&self.count(i), bx + bw - 14., by + 32., 15., Hud::DIM, 1., 0);
            if self.m.pressed(&cat!("Part ", Journal::st().PARTS[i].clone()), bx, by, bw, 50.) {
                self.part.set(i);
                self.line.set(0);
                self.scroll.set(0.);
            }
            by += 58.;
        }
        let cx: f32 = bx + bw + 20.;
        let cw: f32 = x + w - 30. - cx;
        match self.part.get() {
            0 => { self.quests(cx, y + 40., cw, h - 74.); }
            1 => { self.notes(cx, y + 40., cw, h - 74.); }
            2 => { self.books(cx, y + 40., cw, h - 74.); }
            3 => { self.runes(cx, y + 40., cw, h - 74.); }
            4 => { self.brews(cx, y + 40., cw, h - 74.); }
            6 => { self.achievements(cx, y + 40., cw, h - 74.); }
            _ => { self.all(cx, y + 40., cw, h - 74.); }
        }
    }
    pub fn achievements(&self, x: f32, mut y: f32, w: f32, mut h: f32) {
        let u: Ref<Ui> = self.u();
        let g: Ref<Game> = self.g();
        let n: i32 = Achievement::earned(&g);
        let total: i32 = Achievement::st().ALL.len();
        u.text(&s!("Achievements"), x, y + 28., 31., Hud::GOLD, 0., 1);
        u.text(&cat!(n, " of ", total, " earned"), x + w - 12., y + 26., 19., Hud::TEAL, 1., 0);
        u.rect(x, y + 46., w - 12., 6., 3., 0x802c5360_u32 as i32);
        if n > 0 { u.rect(x, y + 46., (w - 12.) * n as f32 / total as f32, 6., 3., Hud::TEAL); }
        u.text(&(if g.creative.get() { s!("Creative mode tracks achievements without awarding XP.") } else { s!("Earn each reward once in this world. XP shown before bonuses.") }), x, y + 82., 17., Hud::CREAM, 0., 0);
        y += 104.;
        h -= 104.;
        let cols: i32 = if w >= 890. { 2 } else { 1 };
        let gap: f32 = 12.;
        let rh: f32 = 96.;
        let sw: f32 = (w - 14. + gap) / cols as f32 - gap;
        let tall: f32 = ((total + cols - 1) / cols) as f32 * rh;
        if self.m.over(x, y, w, h) { self.scroll.sub(g.win.wheel.get() as f32 * rh); }
        self.scroll.set(clamp_f(self.scroll.get(), 0., max(0., tall - h)));
        u.clip(x, y, w, h);
        for i in 0..total {
            let px: f32 = x + (i % cols) as f32 * (sw + gap);
            let py: f32 = y + (i / cols) as f32 * rh - self.scroll.get();
            if py + rh < y || py >= y + h { continue; }
            let a: Ref<Achievement> = Achievement::st().ALL[i].clone();
            let earned: bool = g.done.contains(&a.key);
            u.panel(px, py, sw, rh - 10., 11., if earned { 0xe0224149_u32 as i32 } else { 0x90101c27_u32 as i32 }, if earned { Hud::TEAL } else { 0x60668289 },
                1.5);
            u.ring(px + 41., py + 43., 28., 2., 1., if earned { Hud::GOLD } else { 0x80658289_u32 as i32 }, Hud::INK);
            u.icon(g.gear.icon_1(a.icon), px + 19., py + 21., 44., if earned { -1 } else { 0xaab6c8cb_u32 as i32 });
            let size: f32 = min(22., 22. * (sw - 193.) / max(1., u.width(&a.title, 22., 1)));
            u.text(&a.title, px + 84., py + 34., size, if earned { Hud::GOLD } else { Hud::CREAM }, 0., 1);
            u.text(&a.task, px + 84., py + 62., 17., if earned { Hud::CREAM } else { Hud::DIM }, 0., 0);
            u.text(&cat!(a.xp, " XP"), px + sw - 15., py + 33., 18., Hud::GOLD, 1., 0);
            u.text(&(if earned { s!("Earned") } else { s!("Locked") }), px + sw - 15., py + 61., 16., if earned { Hud::TEAL } else { Hud::DIM }, 1., 0);
        }
        u.no_clip();
        if tall > h { u.rect(x + w - 5., y + self.scroll.get() * h / tall, 4., h * h / tall, 2., Hud::GOLD); }
    }
    pub fn count(&self, i: i32) -> Str {
        let l: Ref<Lore> = self.p().lore.clone();
        match i {
            0 => { cat!(self.g().quests.open.size() + 1) }
            1 => { cat!(self.noted().size()) }
            2 => { cat!(l.books.size(), " / ", Book::st().ALL.len()) }
            3 => { cat!(l.runes(), " / ", Power::values().len() + wear::Boon::values().len() - 2) }
            4 => { cat!(l.brews(), " / ", Brew::st().ALL.len()) }
            6 => { cat!(Achievement::earned(&self.g()), " / ", Achievement::st().ALL.len()) }
            _ => {
                let mut n: i32 = 0;
                for k in Perk::st().ALL.iter() {
                    if self.p().perks.has(k) { n += 1; }
                }
                cat!(n, " / ", Perk::st().ALL.len())
            }
        }
    }
    /// A list on the left whose chosen line is shown beside it. Returns the chosen row.
    pub fn list(&self, l: &List<Ref<Row>>, x: f32, y: f32, w: f32, h: f32) -> Ref<Row> {
        let u: Ref<Ui> = self.u();
        if l.is_empty() { return Ref::NULL; }
        while self.line.get() < l.size() && l.at(self.line.get()).head { self.line.add(1); }
        if self.line.get() >= l.size() {
            self.line.set(0);
            while self.line.get() < l.size() - 1 && l.at(self.line.get()).head { self.line.add(1); }
        }
        let mut all: f32 = 0.;
        for r in l.look() { all += (if r.head { 44 } else { 64 }) as f32; }
        if self.m.over(x, y, w, h) { self.scroll.set(self.scroll.get() - self.g().win.wheel.get() as f32 * 70.); }
        self.scroll.set(max(0., min(max(0., all - h), self.scroll.get())));
        let mut q: f32 = y - self.scroll.get();
        u.clip(x - 3., y - 3., w + 6., h + 6.);
        {
            let mut i: i32 = 0;
            while i < l.size() {
                let r: Ref<Row> = l.get(i);
                let rh: f32 = (if r.head { 44 } else { 64 }) as f32;
                if q > y - rh && q < y + h {
                    if r.head { u.text(&r.title, x + 2., q + 32., 20., Hud::GOLD, 0., 1); } else {
                        let on: bool = i == self.line.get();
                        let o: bool = self.m.over(x, y, w, h) && self.m.over(x, q, w, 58.);
                        u.panel(x, q, w, 58., 12., if on { 0xf0305058_u32 as i32 } else if o { 0xe02c3a42_u32 as i32 } else { 0xa0101619_u32 as i32 },
                            if on { Hud::TEAL } else { 0x40d9b468 }, if on { 2. } else { 1.2 });
                        u.panel(x + 14., q + 23., 12., 12., 6., r.color, 0, 0.);
                        u.text(&r.title, x + 40., q + 25., min(19., 19. * (w - 54.) / u.width(&r.title, 19., 0)), if on { Hud::TEAL } else { Hud::CREAM }, 0.,
                            0);
                        u.text(&r.sub, x + 40., q + 46., min(15., 15. * (w - 54.) / max(1., u.width(&r.sub, 15., 0))), Hud::DIM, 0., 0);
                        if o && self.m.pressed(&r.title, x, q, w, 58.) { self.line.set(i); }
                    }
                }
                q += rh;
                i += 1;
            }
        }
        u.no_clip();
        if all > h {
            let k: f32 = h * h / all;
            u.rect(x + w + 8., y + (h - k) * self.scroll.get() / (all - h), 4., k, 2., 0x80d9b468_u32 as i32);
        }
        l.get(min(self.line.get(), l.size() - 1))
    }
    /// A sheet of paper with a title and text. Long texts scroll.
    pub fn paper(&self, title: &Str, sub: &Str, text: &Str, x: f32, y: f32, w: f32, h: f32, room: f32) -> f32 {
        let u: Ref<Ui> = self.u();
        u.shadow(x, y + 5., w, h, 14., 20., 0x90000000_u32 as i32);
        u.panel(x, y, w, h, 12., Journal::PAPER, Journal::RIM, 2.6);
        u.panel(x + 11., y + 11., w - 22., h - 22., 6., 0, 0x608a6a3a, 1.3);
        let sz: f32 = min(31., 31. * (w - 80.) / max(1., u.width(title, 31., 1)));
        u.text(title, x + w / 2., y + 60., sz, 0xff4a3418_u32 as i32, 0.5, 1);
        u.text(sub, x + w / 2., y + 86., 17., Journal::INKY2, 0.5, 0);
        u.rect(x + w / 2. - 80., y + 100., 160., 2., 1., 0x808a6a3a_u32 as i32);
        let top: f32 = y + 116.;
        let hh: f32 = h - 134. - room;
        if self.m.over(x, top, w, hh) { self.reach.set(self.reach.get() - self.g().win.wheel.get() as f32 * 60.); }
        self.reach.set(max(0., min(max(0., self.tall.get() - hh), self.reach.get())));
        u.clip(x, top, w, hh);
        let mut ty: f32 = top + 26. - self.reach.get();
        for s in text.split(&s!("\n")).iter() { ty = u.wrap(&s, x + 46., ty, w - 92., 21., Journal::INKY, 0) + 16.; }
        u.no_clip();
        self.tall.set(ty + self.reach.get() - top + 10.);
        ty
    }
    pub fn fresh(&self, o: &Any) {
        if *o != self.shown.get() {
            self.shown.set(o.clone());
            self.reach.set(0.);
            self.tall.set(0.);
        }
    }
    pub fn quests(&self, x: f32, y: f32, w: f32, h: f32) {
        let u: Ref<Ui> = self.u();
        let q: Ref<Quests> = self.g().quests.clone();
        let l: List<Ref<Row>> = List::new();
        let f: Ref<Leaves> = self.g().leaves.clone();
        l.add(Row::new(&s!("The long story"), &s!(""), 0, true, &Any::NULL));
        l.add(Row::new(&s!("The Foreman's Leaves"), &f.task(), 0xffc8a8ff_u32 as i32, false, &Any::of(f.clone())));
        if !q.open.is_empty() { l.add(Row::new(&s!("Promises"), &s!(""), 0, true, &Any::NULL)); }
        for k in q.open.look() {
            l.add(Row::new(&k.ask.get().title, &q.task(k), if q.ready(k) { Hud::GREEN } else if *k == q.tracked.get() { Hud::TEAL } else { Hud::GOLD }, false,
                &Any::of(k.clone())));
        }
        let next: Str = self.g().next_goal();
        if !next.is_null() {
            l.add(Row::new(&s!("First steps"), &s!(""), 0, true, &Any::NULL));
            let mut n: i32 = 0;
            for s in Game::st().GOALS.slice() {
                if !self.g().done.contains(&s[0].clone()) && rt::num::inc(&mut n) < 4 {
                    l.add(Row::new(&s[1], &s!("Teaches you the ways of this world"), Hud::CREAM, false, &Any::of(s.clone())));
                }
            }
        }
        if !q.past.is_empty() { l.add(Row::new(&s!("Promises kept"), &s!(""), 0, true, &Any::NULL)); }
        for i in (0..=q.past.size() - 1).rev() {
            let k: Ref<quests::Past> = q.past.get(i);
            l.add(Row::new(&k.title, &cat!(k.giver, ", ", k.home), 0xff7a8a80_u32 as i32, false, &Any::of(k.clone())));
        }
        let lw: f32 = w * 0.42;
        let r: Ref<Row> = self.list(&l, x, y, lw, h);
        let px: f32 = x + lw + 26.;
        let pw: f32 = w - lw - 26.;
        if r.is_null() { return; }
        self.fresh(&r.of);
        {
            let it = r.of.clone();
            let mut k: Ref<quests::Quest> = Default::default();
            let mut k2: Ref<Leaves> = Default::default();
            let mut k3: Ref<quests::Past> = Default::default();
            let mut s: Arr<Str> = Default::default();
            if it.bind_to(&mut k) {
                let pay: Str = if k.ask.get().job.get() == Job::CHILD { s!("one pesoGem, and it is all they have") } else { Peso::say(k.pay.get()) };
                self.paper(&k.ask.get().title, &cat!(k.giver.get(), " from ", k.home.get(), ", day ", k.day.get()), &cat!(k.text(), "\n", q.task(&k),
                    ".\nThanks: ", pay, if k.ask.get().job.get() == Job::CHILD { s!(".") } else { cat!(", and ",
                    Journal::low(&Journal::gift(k.ask.get().job.get())), ".") }), px, y, pw, h, 76.);
                let way: bool = !q.to(&k).is_null();
                if self.m.button(&(if k == q.tracked.get() { s!("Shown on the display") } else { s!("Follow this") }), px + 34., y + h - 78., 250., 48.,
                    k != q.tracked.get() || way) { q.guide(&k); }
                if self.m.button(&s!("Take it back"), px + pw - 224., y + h - 78., 190., 48., true) { q.drop_(&k); }
            } else if it.bind_to(&mut k2) {
                let s: Text = Text::of(&k2.about());
                if k2.paid.get() { s.append(&s!("\nThe list is done. The hands that built the first wall stand by you now.")); } else if k2.complete() {
                    s.append(&s!("\nMake peace in ")).append(&Leaves::DEBT).append(&s!(" old places: bring each of them what was taken. The old pages there say what it is."));
                } else { s.append(&s!("\nIn every old place whose pages you read, another leaf may be waiting.")); }
                self.paper(&s!("The Foreman's Leaves"), &k2.task(), &s.to_str(), px, y, pw, h, 0.);
            } else if it.bind_to(&mut k3) {
                self.paper(&k3.title, &cat!("Day ", k3.day, ", for ", k3.giver, " in ", k3.home), &cat!("“", k3.thanks, "”"), px, y, pw, h, 0.);
            } else if it.bind_to(&mut s) {
                self.paper(&s!("First steps"), &s!("Ways to live in this world"), &cat!(s[1].clone(), "."), px, y, pw, h, 0.);
            } else {}
        }
    }
    pub fn gift(j: Job) -> Str {
        match j {
            Job::HERBALIST | Job::INNKEEPER | Job::BEEKEEPER => { s!("A recipe") }
            Job::ENCHANTER | Job::STARGAZER => { s!("An enchantment") }
            Job::SMITH | Job::GUARD | Job::ELDER | Job::MINER | Job::MASON | Job::CARPENTER | Job::GUNSMITH => { s!("Something well made") }
            Job::TAILOR | Job::HUNTER => { s!("Something to wear") }
            Job::SCRIBE | Job::BARD => { s!("A book") }
            _ => { s!("A friend in town") }
        }
    }
    pub fn noted(&self) -> List<Ref<Row>> {
        let l: List<Ref<Row>> = List::new();
        for i in (0..=self.g().delve.notes.size() - 1).rev() {
            let n: Ref<delve::Note> = self.g().delve.notes.get(i);
            l.add(Row::new(&n.title, &cat!("Day ", n.day.get()), 0xffb8505a_u32 as i32, false, &Any::of(arr![n.title.clone(), cat!("Written down on day ",
                n.day.get()), n.text.clone()])));
        }
        for s in self.g().leaves.pages().iter() {
            l.add(Row::new(&s[0], &s!("A loose leaf"), 0xffc8a8ff_u32 as i32, false, &Any::of(arr![s[0].clone(), s!("One of the Foreman's leaves"),
                s[1].clone()])));
        }
        for e in Spirit::st().TALES.entries().iter() {
            if self.p().perks.has(e.get_key()) {
                l.add(Row::new(&e.get_key().title, &s!("Who stands by you"), 0xff8cf0e0_u32 as i32, false, &Any::of(arr![e.get_key().title.clone(),
                    s!("What people tell"), e.get_value()])));
            }
        }
        l
    }
    pub fn notes(&self, x: f32, y: f32, w: f32, h: f32) {
        let l: List<Ref<Row>> = self.noted();
        if l.is_empty() {
            self.empty(&s!("Nothing written down yet"), &s!("Old pages, loose leaves and what you learn about places and spirits end up here."), x, y, w);
            return;
        }
        let lw: f32 = w * 0.36;
        let r: Ref<Row> = self.list(&l, x, y, lw, h);
        let s: Arr<Str> = r.of.take::<Arr<Str>>();
        self.fresh(&Any::of(cat!(s[0].clone(), s[2].clone())));
        self.paper(&s[0].clone(), &s[1].clone(), &s[2].clone(), x + lw + 26., y, w - lw - 26., h, 0.);
    }
    pub fn books(&self, x: f32, y: f32, w: f32, h: f32) {
        let k: Ref<Lore> = self.p().lore.clone();
        if k.books.is_empty() {
            self.empty(&s!("You have not read a book yet"), &s!("Shelves stand in villages, with scribes and enchanters, and in some old places. [Use>] one to take out its book."), x, y, w);
            return;
        }
        let l: List<Ref<Row>> = List::new();
        for b in k.books.iter() {
            l.add(Row::new(&b.title, &(if !b.teaches().is_null() { b.teaches() } else { b.author.clone() }),
                if !b.brew.get().is_null() { 0xff000000_u32 as i32 | b.brew.get().color.get() } else if !b.teaches().is_null() { 0xffc8a8ff_u32 as i32 } else { Hud::GOLD }, false, &Any::of(b)));
        }
        let lw: f32 = w * 0.40;
        let r: Ref<Row> = self.list(&l, x, y, lw, h);
        let b: Book = r.of.take::<Book>();
        self.fresh(&Any::of(b));
        self.paper(&b.title, &b.author, &cat!(b.text, if b.teaches().is_null() { s!("") } else { cat!("\n", b.teaches(), ".") }), x + lw + 26., y,
            w - lw - 26., h, 0.);
    }
    pub fn empty(&self, a: &Str, b: &Str, x: f32, y: f32, w: f32) {
        self.u().text(a, x + w / 2., y + 250., 30., Hud::CREAM, 0.5, 1);
        self.u().text(b, x + w / 2., y + 288., 18., Hud::DIM, 0.5, 0);
    }
    pub fn runes(&self, x: f32, y: f32, w: f32, h: f32) {
        let u: Ref<Ui> = self.u();
        let l: Ref<Lore> = self.p().lore.clone();
        let cw: f32 = (w - 20.) / 2.;
        let rh: f32 = 65.;
        u.text(&s!("For weapons and tools"), x, y + 14., 21., Hud::GOLD, 0., 1);
        u.text(&s!("For clothes and armor"), x + cw + 20., y + 14., 21., Hud::GOLD, 0., 1);
        let mut i: i32 = 0;
        for k in Power::values().iter() {
            if k != Power::NONE {
                self.rune(&k.title, &k.about, l.knows_1(k), &Rune::needs(k), x, y + 30. + rt::num::inc(&mut i) as f32 * (rh + 6.), cw, rh);
            }
        }
        i = 0;
        for k in wear::Boon::values().iter() {
            if k != wear::Boon::NONE {
                self.rune(&k.title, &k.about, l.knows_boon(k), &Rune::needs_1(k), x + cw + 20., y + 30. + rt::num::inc(&mut i) as f32 * (rh + 6.), cw, rh);
            }
        }
        u.wrap(&s!("These powers are bound at an Enchanter, beside the twenty enchantments that cost Enchantment Points. Books and enchanters teach new ones, and unravelling a thing that was born with one shows how it was made."), x, y + h - 22., w, 16., Hud::DIM, 0);
    }
    pub fn rune(&self, t: &Str, about: &Str, known: bool, need: &Arr<i32>, x: f32, y: f32, w: f32, h: f32) {
        let u: Ref<Ui> = self.u();
        u.panel(x, y, w, h, 12., if known { 0xd01c2a30_u32 as i32 } else { 0x80101619_u32 as i32 }, if known { 0x90c8a8ff_u32 as i32 } else { 0x30d9b468 },
            1.3);
        if !known {
            u.text(&s!("Not learned yet"), x + 74., y + h / 2. + 6., 18., 0x90a9a492_u32 as i32, 0., 0);
            u.text(&s!("?"), x + 34., y + h / 2. + 11., 32., 0x70a9a492, 0.5, 1);
            return;
        }
        u.icon(self.g().gear.icon_1(need[0]), x + 8., y + 7., h - 14., 0xffffffff_u32 as i32);
        u.label(&cat!(need[1]), x + h - 6., y + h - 9., 16., if self.p().bag.count(need[0]) >= need[1] { Hud::GREEN } else { Hud::RED }, 1., 0);
        u.text(t, x + 74., y + 27., 20., Hud::CREAM, 0., 1);
        u.text(about, x + 74., y + 49., min(16., 16. * (w - 86.) / u.width(about, 16., 0)), Hud::DIM, 0., 0);
        if self.m.over(x, y, w, h) {
            self.m.tell(t, &cat!(about, ". Needs ", need[1], " ", Items::want(need[0]), " and pesoGems."), Rarity::NULL);
        }
    }
    pub fn brews(&self, x: f32, y: f32, w: f32, h: f32) {
        let u: Ref<Ui> = self.u();
        let cw: f32 = (w - 20.) / 2.;
        let rh: f32 = (h - 40.) / 6. - 8.;
        let mut i: i32 = 0;
        for b in Brew::st().ALL.iter() {
            self.brew(b, x + (i % 2) as f32 * (cw + 20.), y + (i / 2) as f32 * (rh + 8.), cw, rh);
            i += 1;
        }
        u.text(&s!("Brewed in a cauldron: herbalists have one, and you can buy your own from them. Try things out, a failed brew costs nothing."), x, y
            + h - 6., 16., Hud::DIM, 0., 0);
    }
    pub fn brew(&self, b: Brew, x: f32, y: f32, w: f32, h: f32) {
        let u: Ref<Ui> = self.u();
        let known: bool = self.p().lore.knows(b);
        u.panel(x, y, w, h, 13., if known { 0xd01c2a30_u32 as i32 } else { 0x80101619_u32 as i32 },
            if known { 0xb0000000_u32 as i32 | b.color.get() } else { 0x30d9b468 }, 1.6);
        let s: f32 = min(76., h - 26.);
        u.icon(self.g().gear.icon_1(b.item()), x + 12., y + 12., s, if known { 0xffffffff_u32 as i32 } else { 0x70606c78 });
        if !known {
            u.text(&s!("An unknown brew"), x + s + 28., y + 32., 20., Hud::DIM, 0., 1);
            u.wrap(&cat!("“", b.hint, "”"), x + s + 28., y + 57., w - s - 44., 17., 0xffc8bfa6_u32 as i32, 0);
            return;
        }
        u.text(&b.title, x + s + 28., y + 32., 22., Hud::CREAM, 0., 1);
        u.text(&b.time(), x + w - 14., y + 31., 15., Hud::GOLD, 1., 0);
        u.wrap(&b.about, x + s + 28., y + 54., w - s - 44., 16., Hud::DIM, 0);
        let mut ix: f32 = x + s + 28.;
        let iy: f32 = y + h - 44.;
        for q in b.in_.iter() {
            let have: i32 = self.p().bag.count(q[0]);
            u.icon(self.g().gear.icon_1(q[0]), ix, iy, 34., 0xffffffff_u32 as i32);
            u.text(&cat!(min(99, have), "/", q[1]), ix + 38., iy + 23., 16., if have >= q[1] { Hud::GREEN } else { Hud::RED }, 0., 0);
            if self.m.over(ix, iy, 80., 36.) { self.m.tell(&Items::st().DEF[q[0]].name, &cat!("Needed: ", q[1]), Rarity::NULL); }
            ix += 104.;
        }
    }
    /// Every card there is; the ones the hero holds are bright.
    pub fn all(&self, x: f32, mut y: f32, w: f32, mut h: f32) {
        let creative: bool = self.g().creative.get();
        if creative {
            self.u().text(&s!("Click to equip or upgrade     Right-click to remove a rank"), x, y + 21., 18., Hud::CREAM, 0., 0);
            self.u().text(&cat!(self.p().perks.slots.size(), " / ", self.p().perks.places(), " equipped"), x + w - 12., y + 21., 17., Hud::GOLD, 1., 0);
            y += 42.;
            h -= 42.;
        }
        let u: Ref<Ui> = self.u();
        let cols: i32 = 8;
        let gap: f32 = 9.;
        let S: f32 = (w - gap * (cols - 1) as f32 - 14.) / cols as f32;
        let T: f32 = S * 1.08;
        let tall: f32 = ((Perk::st().ALL.len() + cols - 1) / cols) as f32 * (T + gap);
        if self.m.over(x, y, w, h) { self.scroll.set(self.scroll.get() - self.g().win.wheel.get() as f32 * 90.); }
        self.scroll.set(max(0., min(max(0., tall - h), self.scroll.get())));
        u.clip(x - 4., y - 4., w + 8., h + 8.);
        let mut i: i32 = 0;
        let mut over: Perk = Perk::NULL;
        for c in Perk::st().ALL.iter() {
            let px: f32 = x + (i % cols) as f32 * (S + gap);
            let py: f32 = y + (i / cols) as f32 * (T + gap) - self.scroll.get();
            i += 1;
            if py < y - T || py > y + h { continue; }
            let o: bool = self.m.over(x, y, w, h) && self.m.over(px, py, S, T);
            self.m.deck.tile(c, max(self.p().perks.all(c), if self.show_all.get() || creative { 1 } else { 0 }), px, py, S, T, o, creative
                && self.p().perks.has(c));
            if o { over = c; }
            if creative {
                let top: f32 = max(py, y);
                let height: f32 = min(py + T, y + h) - top;
                if height <= 0. { continue; }
                let get: bool = self.m.pressed(&cat!("Equip ", c.title), px, top, S, height);
                let remove: bool = self.m.second(&cat!("Remove ", c.title), px, top, S, height);
                if (get || remove) && self.p().perks.catalogue(c, remove) { self.g().sound.ui(&s!("cloth"), 0.5, 1.2); }
            }
        }
        u.no_clip();
        u.rect(x + w - 4., y + self.scroll.get() / tall * h, 4., h * h / tall, 2., 0x80d9b468_u32 as i32);
        if !over.is_null() {
            self.m.tell(&over.title, &cat!(Deck::about(over, max(1, self.p().perks.all(over))), if over.most.get() > 1 { cat!("  Up to ", over.most.get(),
                " copies.") } else { s!("") }), over.rarity.get());
        }
    }
    pub fn to(&self, s: f32) { self.scroll.set(s); }
    /// Puts whatever still lies in pot or altar back into the bag.
    pub fn back(&self) {
        for b in arr![self.pot.clone(), self.slab.clone()].iter() {
            {
                let mut i: i32 = 0;
                while i < b.s.len() {
                    if !b.s[i].is_null() {
                        let s: Ref<items::Stack> = b.s[i].clone();
                        b.s.set(i, Ref::NULL);
                        s.n.set(self.p().bag.add(&s));
                        if s.n.get() > 0 { self.g().drop_(&s, self.p().a.m.x(), self.p().a.m.y() + 1., self.p().a.m.z(), 0., 2., 0.); }
                    }
                    i += 1;
                }
            }
        }
    }
    pub fn cauldron(&self, x: i32, y: i32, z: i32) {
        self.at.set(arr![x, y, z]);
        self.word.set(s!("Put things into the pot and stir, or choose a recipe you know."));
        self.m.station(Menu::BREW, &self.pot);
        self.g().sound.at(&s!("bubble"), x as f64, y as f64, z as f64, 0.7, 1.);
    }
    pub fn altar(&self, x: i32, y: i32, z: i32) {
        self.at.set(arr![x, y, z]);
        self.word.set(s!("Lay a weapon, a tool or something to wear here."));
        self.pick.set(Charm::NULL);
        self.pick_p.set(Power::NULL);
        self.pick_b.set(wear::Boon::NULL);
        self.m.station(Menu::RUNE, &self.slab);
        self.g().sound.at(&s!("bell"), x as f64, y as f64, z as f64, 0.4, 0.8);
    }
    pub fn brewing(&self, W: f32, H: f32) {
        let u: Ref<Ui> = self.u();
        let p: Ref<Player> = self.p();
        let w: f32 = 1360.;
        let h: f32 = 860.;
        let x: f32 = W / 2. - w / 2.;
        let y: f32 = H / 2. - h / 2.;
        self.m.frame(x, y, w, h, &s!("Cauldron"));
        let S: f32 = 62.;
        let gap: f32 = 7.;
        let bx: f32 = x + 40.;
        let by: f32 = y + h - 4. * (S + gap) - 50.;
        let bw: f32 = 9. * (S + gap) - gap;
        self.m.bag(bx, by, S, gap);
        u.text(&s!("[Extra]-click puts a stack into the pot"), bx, y + h - 22., 15., Hud::DIM, 0., 0);
        let cx: f32 = bx + bw / 2.;
        let cy: f32 = y + 268.;
        let mut col: i32 = 0x4a6a78;
        let mut now: Brew = Brew::NULL;
        for b in Brew::st().ALL.iter() {
            if b.fits(&self.pot.s) { now = b; }
        }
        let mut kinds: i32 = 0;
        for s in self.pot.s.slice() {
            if !s.is_null() { kinds += 1; }
        }
        if !now.is_null() && p.lore.knows(now) { col = now.color.get(); } else if kinds > 0 { col = 0x6a7a5a; }
        u.panel(cx - 230., cy - 60., 460., 170., 80., 0xff23262c_u32 as i32, 0xff5a5f68_u32 as i32, 5.);
        u.panel(cx - 246., cy - 82., 492., 60., 30., 0xff2c3038_u32 as i32, 0xff6a707a_u32 as i32, 4.);
        u.panel(cx - 226., cy - 74., 452., 44., 22., 0xff000000_u32 as i32 | col, 0x50ffffff, 1.4);
        for i in 0..9 {
            let t: f64 = (self.g().clock.get() * 0.7 + i as f64 * 0.37) % 1.;
            let r: f32 = (3. + 7. * t) as f32;
            let qx: f32 = cx - 200. + (i * 97 % 400) as f32;
            u.panel(qx - r, cy - 54. - r + (i % 3 * 6) as f32, r * 2., r * 2., r, ((150. * (1. - t)) as i32) << 24 | 0xffffff, 0, 0.);
        }
        for i in 0..3 { self.m.cell(&self.pot, i, cx - 1.5_f32 * 84. - 10. + (i * 94) as f32, cy - 4., 84., false); }
        let can: bool = kinds > 0;
        if self.m.button(&s!("Stir"), cx - 100., cy + 128., 200., 52., can) { self.stir(1); }
        u.text(&self.word.get(), cx, y + 116., min(19., 19. * bw / u.width(&self.word.get(), 19., 0)), Hud::GOLD, 0.5, 0);
        let rx: f32 = bx + bw + 44.;
        let rw: f32 = x + w - 40. - rx;
        let rh: f32 = 58.;
        let mut ry: f32 = y + 84.;
        for b in Brew::st().ALL.iter() {
            let known: bool = p.lore.knows(b);
            let mut all: bool = true;
            for q in b.in_.slice() { all &= p.bag.count(q[0]) + self.in_(q[0]) >= q[1]; }
            let o: bool = self.m.over(rx, ry, rw, rh);
            u.panel(rx, ry, rw, rh, 12., if o && known { 0xe02c3a42_u32 as i32 } else if known { 0xb0182026_u32 as i32 } else { 0x70101619 }, if o
                && known { Hud::TEAL } else if known { 0x90000000_u32 as i32 | b.color.get() } else { 0x30d9b468 }, 1.5);
            u.icon(self.g().gear.icon_1(b.item()), rx + 8., ry + 5., 48., if known { 0xffffffff_u32 as i32 } else { 0x70606c78 });
            if known {
                u.text(&b.title, rx + 68., ry + 25., 19., if all { Hud::CREAM } else { Hud::DIM }, 0., 0);
                let mut ix: f32 = rx + 68.;
                for q in b.in_.iter() {
                    let have: i32 = p.bag.count(q[0]) + self.in_(q[0]);
                    u.icon(self.g().gear.icon_1(q[0]), ix, ry + 31., 23., 0xffffffff_u32 as i32);
                    u.text(&cat!(min(99, have), "/", q[1]), ix + 26., ry + 48., 14., if have >= q[1] { Hud::GREEN } else { Hud::RED }, 0., 0);
                    ix += 72.;
                }
                u.text(&b.time(), rx + rw - 12., ry + 25., 14., Hud::GOLD, 1., 0);
                if o { self.m.tell(&b.title, &b.about, Rarity::of_1(b.item())); }
                if self.m.pressed(&cat!("Brew ", b.title), rx, ry, rw, rh) {
                    if all { self.fill(b); } else { self.say(&cat!("You do not have everything for ", b.title, ".")); }
                }
            } else { u.wrap(&b.hint, rx + 68., ry + 25., rw - 78., 15., 0xffa89f88_u32 as i32, 0); }
            ry += rh + 4.;
        }
    }
    pub fn in_(&self, id: i32) -> i32 {
        let mut n: i32 = 0;
        for s in self.pot.s.slice() {
            if !s.is_null() && Items::fits(id, s.id.get()) { n += s.n.get(); }
        }
        n
    }
    pub fn say(&self, s: &Str) { self.word.set(s.clone()); }
    /// Lays out what a known recipe needs.
    pub fn fill(&self, b: Brew) {
        self.back();
        {
            let mut i: i32 = 0;
            while i < b.in_.len() {
                let mut id: i32 = b.in_[i][0];
                for q in self.p().bag.s.slice() {
                    if !q.is_null() && q.tool.peek().is_null() && Items::fits(b.in_[i][0], q.id.get()) && q.n.get() >= b.in_[i][1] { id = q.id.get(); }
                }
                // the very thing that is taken goes into the pot
                self.p().bag.take(if id == b.in_[i][0] || self.p().bag.count(id) >= b.in_[i][1] { id } else { b.in_[i][0] }, b.in_[i][1]);
                self.pot.s.set(i, items::Stack::new_2(id, b.in_[i][1]));
                i += 1;
            }
        }
        self.say(&cat!("Everything for ", b.title, " is in the pot."));
    }
    pub fn stir(&self, times: i32) {
        let g: Ref<Game> = self.g();
        for b in Brew::st().ALL.iter() {
            if b.fits(&self.pot.s) {
                let fresh: bool = !self.p().lore.knows(b);
                for i in 0..3 {
                    for q in b.in_.slice() {
                        if !self.pot.s[i].is_null() && Items::fits(q[0], self.pot.s[i].id.get()) {
                            if self.pot.s[i].n.put(self.pot.s[i].n.get() - q[1]) <= 0 { self.pot.s.set(i, Ref::NULL); }
                            break;
                        }
                    }
                }
                let s: Ref<items::Stack> = items::Stack::new_2(b.item(), Brew::BOTTLES);
                g.hud.got(&s.copy(s.n.get()));
                s.n.set(self.p().bag.add(&s));
                if s.n.get() > 0 { g.drop_(&s, self.p().a.m.x(), self.p().a.m.y() + 1., self.p().a.m.z(), 0., 2., 0.); }
                if fresh { self.p().lore.learn(b); } else { self.p().growth.gain(4.); }
                self.say(&(if fresh { cat!("You found out how to make ", b.title, "!") } else { cat!("Two bottles of ", b.title, ".") }));
                g.sound.ui(&s!("bubble"), 0.7, 1.2);
                self.glow(b.color.get());
                g.goal(&s!("brew"));
                return;
            }
        }
        for b in Brew::st().ALL.iter() {
            if b.nearly(&self.pot.s) {
                self.say(&s!("It changes colour for a moment. These things belong together, but there is too little of one."));
                g.sound.ui(&s!("bubble"), 0.5, 0.9);
                return;
            }
        }
        let mut half: i32 = 0;
        for b in Brew::st().ALL.iter() {
            let mut k: i32 = 0;
            let mut n: i32 = 0;
            for s in self.pot.s.slice() {
                if !s.is_null() {
                    n += 1;
                    for q in b.in_.slice() {
                        if Items::fits(q[0], s.id.get()) { k += 1; }
                    }
                }
            }
            if k == n && n < b.in_.len() { half += 1; }
        }
        self.say(&(if half > 0 { s!("It smells promising, but something is still missing.") } else { s!("Nothing happens. You fish everything out again.") }));
        g.sound.ui(&s!("splash"), 0.35, 1.2);
    }
    pub fn glow(&self, c: i32) {
        if self.at.peek().is_null() { return; }
        let g: Ref<Game> = self.g();
        for i in 0..30 {
            g.fx.add(Fx::STAR, self.at.peek()[0] as f64 + 0.5 + g.rnd.next_gaussian() * 0.25, self.at.peek()[1] as f64 + 0.9, self.at.peek()[2] as f64 + 0.5
                + g.rnd.next_gaussian() * 0.25, g.rnd.next_gaussian() * 0.4, 1.2 + g.rnd.next_double(), g.rnd.next_gaussian() * 0.4, 0.13, 1.4,
                0xff000000_u32 as i32 | c, 5., -0.2, 0.7);
        }
    }
    pub fn binding(&self, W: f32, H: f32) {
        let u: Ref<Ui> = self.u();
        let p: Ref<Player> = self.p();
        let l: Ref<Lore> = p.lore.clone();
        let w: f32 = 1360.;
        let h: f32 = 860.;
        let x: f32 = W / 2. - w / 2.;
        let y: f32 = H / 2. - h / 2.;
        self.m.frame(x, y, w, h, &Str::NULL);
        let S: f32 = 62.;
        let gap: f32 = 7.;
        let bx: f32 = x + 40.;
        let by: f32 = y + h - 4. * (S + gap) - 50.;
        let bw: f32 = 9. * (S + gap) - gap;
        self.m.bag(bx, by, S, gap);
        u.text(&s!("[Extra]-click lays a thing in the middle"), bx, y + h - 22., 15., Hud::DIM, 0., 0);
        let cx: f32 = bx + bw / 2.;
        let cy: f32 = y + 150.;
        u.text(&s!("Enchanter"), cx, y + 66., 34., Hud::CREAM, 0.5, 1);
        u.glow(cx - 130., cy - 65., 260., 0xc8a8ff, 0.8, self.g().clock.get());
        self.m.cell(&self.slab, 0, cx - 65., cy, 130., false);
        let s: Ref<items::Stack> = self.slab.s[0].clone();
        let t: Ref<items::Tool> = if s.is_null() { Ref::NULL } else { s.tool.get() };
        let k: Ref<Wear> = if s.is_null() { Ref::NULL } else { s.wear.get() };
        if !s.is_null() && t.is_null() && k.is_null() { self.word.set(s!("Only things that are held or worn can carry an enchantment.")); }
        u.text(&self.word.get(), cx, y + 116., min(19., 19. * bw / u.width(&self.word.get(), 19., 0)), Hud::GOLD, 0.5, 0);
        if !s.is_null() && (!t.is_null() || !k.is_null()) {
            u.text(&s.name(), cx, cy + 162., 22., Rarity::of_stack(&s).argb(), 0.5, 1);
            let has: Str = if !t.is_null() {
                cat!(if t.power.get() == Power::NONE { s!("") } else { t.power.get().title.clone() },
                    if t.power2.get() == Power::NONE { s!("") } else { cat!(", ", t.power2.get().title) })
            } else if k.boon.get() == wear::Boon::NONE { s!("") } else { k.boon.get().title.clone() };
            u.text(&(if has.is_empty() { s!("") } else { cat!("Born with: ", has) }), cx, cy + 187., 17., Hud::DIM, 0.5, 0);
            let own: Str = Charm::list(&Charm::of(&s));
            if !self.rare.get() { u.wrap(&(if own.is_empty() { s!("") } else { own.clone() }), bx, cy + 214., bw, 17., Hud::EP, 0); } else {
                let unknown: bool = if !t.is_null() {
                    t.power.get() != Power::NONE && !l.knows_1(t.power.get()) || t.power2.get() != Power::NONE && !l.knows_1(t.power2.get())
                } else { k.boon.get() != wear::Boon::NONE && !l.knows_boon(k.boon.get()) };
                if self.m.button(&s!("Unravel"), cx - 100., cy + 206., 200., 48., unknown) {
                    self.unravel(&s);
                    return;
                }
                u.text(&(if unknown { s!("Destroys it and teaches you how it was made") } else if has.is_empty() { s!("") } else { s!("You already know how this was made") }), cx, cy + 276., 15., Hud::DIM, 0.5, 0);
            }
        }
        let rx: f32 = bx + bw + 44.;
        let rw: f32 = x + w - 40. - rx;
        let mut ry: f32 = y + 90.;
        let rh: f32 = 50.;
        let mut n: i32 = 0;
        let tw: f32 = (rw - 12.) / 2.;
        if self.m.leaf(&s!("Enchantments"), rx, y + 28., tw, !self.rare.get()) { self.rare.set(false); }
        if self.m.leaf(&s!("Learned powers"), rx + tw + 12., y + 28., tw, self.rare.get()) { self.rare.set(true); }
        if !self.rare.get() {
            self.charms(&s, rx, y + 88., rw, y + h);
            return;
        }
        ry += 24.;
        let wear: bool = !k.is_null();
        u.text(&(if wear { s!("For clothes and armor") } else { s!("For weapons and tools") }), rx, ry - 6., 20., Hud::GOLD, 0., 1);
        ry += 8.;
        if !wear {
            for q in Power::values().iter() {
                if q == Power::NONE || !l.knows_1(q) { continue; }
                if self.row(&q.title, &q.about, &Rune::needs(q), &(if t.is_null() { s!("") } else { Rune::no(&t, q) }), self.pick_p.get() == q, rx, ry, rw,
                    rh) { self.pick_p.set(q); }
                ry += rh + 5.;
                n += 1;
            }
        } else {
            for q in wear::Boon::values().iter() {
                if q == wear::Boon::NONE || !l.knows_boon(q) { continue; }
                if self.row(&q.title, &q.about, &Rune::needs_1(q), &Rune::no_2(&k, q), self.pick_b.get() == q, rx, ry, rw, rh) { self.pick_b.set(q); }
                ry += rh + 5.;
                n += 1;
            }
        }
        if n == 0 {
            u.wrap(&s!("You know none of these yet. Books teach them, enchanters do, and so does unravelling a thing that carries one."), rx, ry + 26., rw,
                18., Hud::CREAM, 0);
        }
        let fy: f32 = y + h - 150.;
        u.panel(rx, fy, rw, 116., 14., 0xa0101619_u32 as i32, 0x50d9b468, 1.3);
        let picked: bool = if wear { !self.pick_b.get().is_null() && l.knows_boon(self.pick_b.get()) } else { !self.pick_p.get().is_null()
            && l.knows_1(self.pick_p.get()) && !t.is_null() };
        if !picked {
            u.text(&(if s.is_null() { s!("Nothing lies in the middle") } else { s!("Choose an enchantment") }), rx + 20., fy + 62., 19., Hud::DIM, 0., 0);
            return;
        }
        let need: Arr<i32> = if wear { Rune::needs_1(self.pick_b.get()) } else { Rune::needs(self.pick_p.get()) };
        let cost: i32 = Rune::price(Rarity::of_stack(&s), &p.stats);
        let have: i32 = p.bag.count(need[0]);
        let money: i32 = p.bag.count(Items::PESO);
        let no: Str = if wear { Rune::no_2(&k, self.pick_b.get()) } else { Rune::no(&t, self.pick_p.get()) };
        u.text(&(if wear { self.pick_b.get().title.clone() } else { self.pick_p.get().title.clone() }), rx + 20., fy + 34., 22., Hud::CREAM, 0., 1);
        if !no.is_null() {
            u.text(&no, rx + 20., fy + 72., 18., Hud::RED, 0., 0);
            return;
        }
        u.icon(self.g().gear.icon_1(need[0]), rx + 18., fy + 50., 46., 0xffffffff_u32 as i32);
        u.text(&cat!(min(999, have), "/", need[1]), rx + 70., fy + 80., 18., if have >= need[1] { Hud::GREEN } else { Hud::RED }, 0., 0);
        u.icon(self.g().gear.icon(&items::Stack::new_2(Items::PESO, cost)), rx + 140., fy + 50., 46., 0xffffffff_u32 as i32);
        u.text(&cat!(min(9999, money), "/", cost), rx + 192., fy + 80., 18., if money >= cost { Hud::GREEN } else { Hud::RED }, 0., 0);
        if self.m.button(&s!("Bind"), rx + rw - 170., fy + 34., 150., 52., self.g().creative.get() || have >= need[1] && money >= cost) {
            if !self.g().creative.get() {
                p.bag.take(need[0], need[1]);
                p.bag.take(Items::PESO, cost);
            }
            self.slab.s.set(0, if wear { Rune::enchant_2(&k, self.pick_b.get()) } else { Rune::enchant(&t, self.pick_p.get()) });
            self.say(&cat!("It holds. ", self.slab.s[0].name(), "."));
            self.g().sound.ui(&s!("spell_soft"), 0.8, 1.1);
            self.g().sound.ui(&s!("goal"), 0.4, 0.9);
            self.glow(0xc8a8ff);
            p.growth.gain(20.);
            self.g().goal(&s!("enchant"));
        }
    }
    /// What lies in the Enchanter, for tests.
    pub fn lies(&self) -> Ref<items::Stack> { self.slab.s[0].clone() }
    /// The twenty enchantments: those that suit the thing in the middle can be chosen and raised level by level.
    pub fn charms(&self, s: &Ref<items::Stack>, x: f32, y: f32, w: f32, end: f32) {
        let u: Ref<Ui> = self.u();
        let p: Ref<Player> = self.p();
        let q: Ref<Growth> = p.growth.clone();
        let any: bool = !s.is_null() && (!s.tool.peek().is_null() || !s.wear.peek().is_null());
        let on: Arr<i8> = if any { Charm::of(s) } else { Arr::<i8>::new(Charm::st().LIST.len()) };
        let cw: f32 = (w - 10.) / 2.;
        let rh: f32 = 50.;
        let mut i: i32 = 0;
        if any && !self.pick.get().is_null() && !self.pick.get().fits_stack(s) { self.pick.set(Charm::NULL); }
        for c in Charm::st().LIST.iter() {
            let cx: f32 = x + (i % 2) as f32 * (cw + 10.);
            let cy: f32 = y + (i / 2) as f32 * (rh + 6.);
            i += 1;
            let fit: bool = !any || c.fits_stack(s);
            let o: bool = self.m.over(cx, cy, cw, rh);
            let me: bool = self.pick.get() == c;
            let l: i32 = on[c.ordinal()] as i32;
            u.panel(cx, cy, cw, rh, 11., if me { 0xf0305058_u32 as i32 } else if o { 0xe02c3a42_u32 as i32 } else { 0xb0182026_u32 as i32 },
                if me { Hud::TEAL } else { 0x60c8a8ff }, if me { 2.2 } else { 1.2 });
            self.badge(c, cx + 6., cy + 5., 40., fit);
            u.text(&c.title, cx + 56., cy + 22., 17., if fit { Hud::CREAM } else { Hud::DIM }, 0., 0);
            {
                let mut k: i32 = 0;
                while k < c.top.get() {
                    u.rect(cx + 56. + (k * 20) as f32, cy + 32., 15., 7., 3.5, if k < l { c.color.get() } else { 0xff2c3840_u32 as i32 });
                    k += 1;
                }
            }
            if l > 0 { u.text(&Charm::st().ROMAN[l].clone(), cx + cw - 12., cy + 31., 19., c.color.get(), 1., 1); }
            if o && !fit { self.m.tell(&c.title, &cat!("For: ", c.on.get().label, "."), Rarity::NULL); }
            if self.m.pressed(&cat!("Charm ", c.title), cx, cy, cw, rh) && fit { self.pick.set(c); }
        }
        let fy: f32 = end - 172.;
        u.panel(x, fy, w, 138., 14., 0xa0101619_u32 as i32, 0x50d9b468, 1.3);
        u.text(&cat!("You have ", if self.g().creative.get() { s!("∞") } else { cat!(q.ep.get() as i32) }, " Enchantment Points"), x + 20., fy + 124., 16.,
            Hud::EP, 0., 1);
        if self.pick.get().is_null() {
            u.text(&(if any { s!("Choose an enchantment") } else { s!("Lay something in the middle, then choose") }), x + 20., fy + 44., 19., Hud::DIM, 0., 0);
            return;
        }
        let l: i32 = on[self.pick.get().ordinal()] as i32;
        self.badge(self.pick.get(), x + 16., fy + 14., 62., true);
        u.text(&cat!(self.pick.get().title, if l < self.pick.get().top.get() { cat!(" ", Charm::st().ROMAN[l + 1].clone()) } else { cat!(" ",
            Charm::st().ROMAN[l].clone()) }), x + 94., fy + 34., 22., Hud::CREAM, 0., 1);
        u.text(&self.pick.get().on.get().label, x + w - 18., fy + 32., 15., Hud::DIM, 1., 0);
        u.wrap(&cat!(if l > 0 && l < self.pick.get().top.get() { cat!("Now: ", self.pick.get().text(l), ". Next: ") } else { s!("") },
            self.pick.get().text(min(self.pick.get().top.get(), l + 1))), x + 94., fy + 60., w - 110., 16., 0xffd8d0b8_u32 as i32, 0);
        if !any { return; }
        if l >= self.pick.get().top.get() {
            u.text(&s!("Highest level"), x + w - 20., fy + 118., 18., Hud::GOLD, 1., 0);
            return;
        }
        let cost: i32 = self.pick.get().cost(l + 1, &p.stats);
        let can: bool = self.g().creative.get() || q.ep.get() as i32 >= cost;
        u.text(&cat!(cost, " EP"), x + w - 190., fy + 119., 20., if can { Hud::GREEN } else { Hud::RED }, 1., 1);
        if self.m.button(&s!("Enchant"), x + w - 172., fy + 88., 156., 42., can) && q.pay(cost) {
            Charm::put(s, self.pick.get(), l + 1);
            self.say(&cat!(self.pick.get().title, " ", Charm::st().ROMAN[l + 1].clone(), " holds."));
            self.g().sound.ui(&s!("spell_soft"), 0.8, 1.1);
            self.g().sound.ui(&s!("goal"), 0.4, 0.9);
            self.glow(self.pick.get().color.get());
            self.g().goal(&s!("enchant"));
            p.limits();
        }
    }
    /// The picture of an enchantment from art/enchantments; until there is one, a plain disc with its first letters stands in.
    pub fn badge(&self, c: Charm, x: f32, y: f32, s: f32, on: bool) {
        let u: Ref<Ui> = self.u();
        let i: i32 = self.g().gear.icon_charm(c);
        if i > 0 {
            u.icon(i, x, y, s, if on { 0xffffffff_u32 as i32 } else { Menu::DULL });
            return;
        }
        u.panel(x, y, s, s, s / 2., 0xe0121a20_u32 as i32, if on { c.color.get() } else { 0x60808890 }, 2.);
        if i < 0 {
            u.text(&c.title.substring_to(0, 2), x + s / 2., y + s * 0.66, s * 0.42, if on { c.color.get() } else { 0x80a0a8b0_u32 as i32 }, 0.5, 1);
        }
    }
    pub fn row(&self, t: &Str, about: &Str, need: &Arr<i32>, no: &Str, on: bool, x: f32, y: f32, w: f32, h: f32) -> bool {
        let u: Ref<Ui> = self.u();
        let ok: bool = no.is_null() || no.is_empty();
        let o: bool = self.m.over(x, y, w, h);
        u.panel(x, y, w, h, 11., if on { 0xf0305058_u32 as i32 } else if o { 0xe02c3a42_u32 as i32 } else { 0xb0182026_u32 as i32 },
            if on { Hud::TEAL } else { 0x60c8a8ff }, if on { 2.2 } else { 1.2 });
        u.icon(self.g().gear.icon_1(need[0]), x + 6., y + 5., 40., if ok { 0xffffffff_u32 as i32 } else { Menu::DULL });
        u.text(t, x + 56., y + 22., 18., if ok { Hud::CREAM } else { Hud::DIM }, 0., 0);
        u.text(about, x + 56., y + 41., min(14., 14. * (w - 66.) / u.width(about, 14., 0)), Hud::DIM, 0., 0);
        if o && !ok { self.m.tell(t, &cat!(no, "."), Rarity::NULL); }
        self.m.pressed(&cat!("Rune ", t), x, y, w, h)
    }
    pub fn unravel(&self, s: &Ref<items::Stack>) {
        let l: Ref<Lore> = self.p().lore.clone();
        self.slab.s.set(0, Ref::NULL);
        if !s.tool.peek().is_null() {
            l.learn_1(s.tool.peek().power.get());
            l.learn_1(s.tool.peek().power2.get());
        } else { l.learn_boon(s.wear.peek().boon.get()); }
        self.say(&s!("Thread by thread it comes apart, and you see how it was done."));
        self.glow(0xc8a8ff);
        self.g().sound.ui(&s!("spell_blink"), 0.6, 0.9);
    }
    // ------------------------------------------------------------ what people ask for, and what they teach
    /// The part of a conversation that is not trade.
    pub fn talk(&self, o: &Ref<Mob>, x: f32, y: f32, w: f32, h: f32) {
        let u: Ref<Ui> = self.u();
        let q: Ref<Quests> = self.g().quests.clone();
        let have: Ref<quests::Quest> = q.at(o);
        let offer: Ref<quests::Quest> = if have.is_null() { q.offer(o) } else { Ref::NULL };
        let mut ty: f32 = y;
        if !self.said.peek().is_null() && self.said_by.get() == *o {
            u.panel(x, y, w, 104., 14., 0xc0243c30_u32 as i32, Hud::GREEN, 1.6);
            u.wrap(&cat!("“", self.said.get(), "”"), x + 22., y + 36., w - 44., 19., Hud::CREAM, 0);
            ty += 118.;
        }
        if !have.is_null() {
            let here: bool = q.here(o, &have);
            u.panel(x, ty, w, 176., 14., 0xb01a252c_u32 as i32, if here { Hud::GREEN } else { 0x70d9b468 }, if here { 2.2 } else { 1.3 });
            u.text(&have.ask.get().title, x + 22., ty + 36., 23., Hud::CREAM, 0., 1);
            u.text(&q.task(&have), x + 22., ty + 64., 17., if here { Hud::GREEN } else { Hud::GOLD }, 0., 0);
            if have.ask.get().kind.get() == ask::Kind::BRING {
                for i in 0..1 {
                    u.icon(self.g().gear.icon_1(have.ask.get().what.get()), x + 20., ty + 78., 74., 0xffffffff_u32 as i32);
                    u.text(&cat!(q.have(&have), " of ", have.ask.get().n.get()), x + 104., ty + 124., 20., if here { Hud::GREEN } else { Hud::CREAM }, 0., 0);
                }
            } else {
                u.wrap(&(if here {
                    if have.ask.get().kind.get() == ask::Kind::CARRY { cat!("You have something for them from ", have.giver.get(),
                        ".") } else { s!("It is done. Tell them.") }
                } else { s!("They are counting on you.") }), x + 22., ty + 100., w - 250., 17., Hud::DIM, 0);
            }
            if self.m.button(&(if have.ask.get().kind.get() == ask::Kind::CARRY { s!("Hand it over") } else if have.ask.get().kind.get() == ask::Kind::BRING { s!("Give") } else { s!("Tell them") }), x + w - 210., ty + 106., 188., 50., here) {
                let s: Str = q.finish(o, &have);
                if !s.is_null() {
                    self.said.set(s.clone());
                    self.said_by.set(o.clone());
                }
            }
            ty += 190.;
        } else if !offer.is_null() {
            u.panel(x, ty, w, 236., 14., 0xb01a252c_u32 as i32, Hud::GOLD, 1.8);
            u.text(&offer.ask.get().title, x + 22., ty + 36., 23., Hud::GOLD, 0., 1);
            u.wrap(&cat!("“", offer.text(), "”"), x + 22., ty + 66., w - 44., 18., Hud::CREAM, 0);
            u.icon(self.g().gear.icon(&items::Stack::new_2(Items::PESO, offer.pay.get())), x + 18., ty + 184., 36., 0xffffffff_u32 as i32);
            u.text(&(if offer.ask.get().job.get() == Job::CHILD { s!("1, and it is all they have") } else { cat!(offer.pay.get(), ", and ",
                Journal::low(&Journal::gift(offer.ask.get().job.get()))) }), x + 60., ty + 209., 17., 0xffa8e8c0_u32 as i32, 0., 0);
            if self.m.button(&s!("I will do it"), x + w - 210., ty + 174., 188., 48., true) { q.accept(o, &offer); }
            ty += 250.;
        } else if self.said.peek().is_null() || self.said_by.get() != *o {
            u.text(&(if q.open.size() >= Quests::MOST { s!("You have promised enough for now.") } else { s!("They need nothing today.") }), x + w / 2., ty
                + 40., 18., Hud::DIM, 0.5, 0);
            ty += 66.;
        }
        if !o.tame.peek().is_null() {
            u.text(&(if o.tame.peek().stay.get() { s!("Waits here for you") } else { s!("Travels with you") }), x + 22., ty + 38., 19., Hud::CREAM, 0., 0);
            if self.m.button(&(if o.tame.peek().stay.get() { s!("Come along") } else { s!("Wait here") }), x + w - 410., ty + 10., 188., 46., true) {
                o.tame.peek().stay.set(!o.tame.peek().stay.get());
                o.set_hx(o.m.x());
                o.set_hy(o.m.y());
                o.set_hz(o.m.z());
                if !o.tame.peek().stay.get() { self.g().pets.spare(o); }
                self.m.close();
                return;
            }
            if self.m.button(&s!("Go home"), x + w - 210., ty + 10., 188., 46., true) {
                self.g().pets.home(o);
                self.m.close();
                return;
            }
            ty += 70.;
        } else if Tame::askable(o) {
            let no: Str = Tame::refuse(o);
            u.text(&(if no.is_null() { s!("“An adventure? I thought you would never ask.”") } else { cat!("“", no, "”") }), x + 22., ty + 38., 17.,
                if no.is_null() { Hud::CREAM } else { Hud::DIM }, 0., 0);
            if no.is_null() && self.m.button(&s!("Join me"), x + w - 210., ty + 10., 188., 46., true) {
                self.g().pets.join(o);
                self.m.close();
                return;
            }
            ty += 70.;
        }
        self.lesson(o, x, ty, w);
    }
    pub fn hello(&self, o: &Ref<Mob>) {
        self.said.set(Str::NULL);
        self.said_by.set(o.clone());
    }
    /// Is there something to talk about?
    pub fn topic(&self, o: &Ref<Mob>) -> bool { !self.g().quests.at(o).is_null() || !self.g().quests.offer(o).is_null() }
    /// Herbalists and enchanters teach their friends, for money and one thing at a time.
    pub fn lesson(&self, o: &Ref<Mob>, x: f32, y: f32, w: f32) {
        let u: Ref<Ui> = self.u();
        if o.job() != Job::HERBALIST && o.job() != Job::ENCHANTER { return; }
        let l: Ref<Lore> = self.p().lore.clone();
        let what: Any = l.lesson(o);
        let cost: i32 = round((if o.job() == Job::HERBALIST { 70 } else { 140 }) as f64 * Skill::price(&self.p().stats)) as i32;
        u.panel(x, y, w, 84., 14., 0xb01a252c_u32 as i32, 0x80c8a8ff_u32 as i32, 1.3);
        if o.trust() < 2. {
            u.text(&s!("“I teach people I know. Trade with me, or help me, and ask again.”"), x + 22., y + 49., 17., Hud::DIM, 0., 0);
            return;
        }
        if what.is_null() {
            u.text(&s!("“I have nothing left to teach you.”"), x + 22., y + 49., 17., Hud::DIM, 0., 0);
            return;
        }
        let again: bool = self.g().done.contains(&cat!("lesson ", o.npc_key(), " ", self.g().day.get() / 2));
        let mut b: Brew = Default::default();
        let mut q: Power = Default::default();
        let t: Str = if what.bind_to(&mut b) { cat!("Recipe: ", b.title) } else if what.bind_to(&mut q) { cat!("Enchantment: ",
            q.title) } else { cat!("Enchantment: ", what.take::<wear::Boon>().title) };
        let mut b: Brew = Default::default();
        let mut q: Power = Default::default();
        let a: Str = if what.bind_to(&mut b) { b.about.clone() } else if what.bind_to(&mut q) { q.about.clone() } else { what.take::<wear::Boon>().about.clone() };
        u.text(&t, x + 22., y + 36., 20., Hud::CREAM, 0., 1);
        u.text(&(if again { s!("Let it settle first. Come back in a day or two.") } else { a.clone() }), x + 22., y + 60., min(16.,
            16. * (w - 260.) / u.width(&a, 16., 0)), Hud::DIM, 0., 0);
        if self.m.button(&cat!("Learn, ", cost), x + w - 210., y + 18., 188., 48., !again && (self.g().creative.get()
            || self.p().bag.count(Items::PESO) >= cost)) {
            if !self.g().creative.get() { self.p().bag.take(Items::PESO, cost); }
            self.g().done.add(cat!("lesson ", o.npc_key(), " ", self.g().day.get() / 2));
            let mut b: Brew = Default::default();
            if what.bind_to(&mut b) { l.learn(b); } else {
                let mut q: Power = Default::default();
                if what.bind_to(&mut q) { l.learn_1(q); } else { l.learn_boon(what.take::<wear::Boon>()); }
            }
            o.act(Gesture::EXPLAIN);
            o.say(2.);
            self.g().sound.ui(&s!("coin"), 0.5, 1.);
        }
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Row {
    pub title: Str,
    pub sub: Str,
    pub color: i32,
    pub head: bool,
    pub of: Any,
}
impl rt::Obj for Row {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 284, name: "hp.Journal$Row", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.of, to); }
}
#[allow(dead_code)]
impl Row {
    pub fn new(title: &Str, sub: &Str, color: i32, head: bool, of: &Any) -> Ref<Row> { Ref::new(Row { title: title.clone(), sub: sub.clone(), color, head,
        of: of.clone() }) }
}

