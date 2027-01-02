#[allow(unused_imports)]
use crate::prelude::*;
use crate::engine::audio::output;

/// All screens with a mouse pointer: title, worlds, options, bag and crafting, forge, chests, furnaces, trading and the map.
#[derive(Default)]
#[repr(C)]
pub struct Menu {
    pub chooser: Fin<Ref<Chooser>>,
    pub g: Fin<Ref<Game>>,
    pub u: Fin<Ref<Ui>>,
    pub screen: Var<i32>,
    pub back: Var<i32>,
    pub tab: Var<i32>,
    pub bench: Var<bool>,
    pub bought: Var<bool>,
    pub mx: Var<f32>,
    pub my: Var<f32>,
    pub click: Var<bool>,
    pub right: Var<bool>,
    pub shift: Var<bool>,
    pub hand: Var<Ref<items::Stack>>,
    pub other: Var<Ref<Bag>>,
    pub furnace: Var<Ref<game::Furnace>>,
    pub scroll: Var<f32>,
    pub tip: Var<Str>,
    pub tip2: Var<Str>,
    pub anim: Var<f64>,
    pub field: Var<Str>,
    pub seed_field: Var<Str>,
    pub focus: Var<i32>,
    pub creative_new: Var<bool>,
    pub armed: Var<Str>,
    pub f_type: Var<i32>,
    pub f_head: Var<i32>,
    pub f_handle: Var<i32>,
    pub f_gem: Var<i32>,
    pub worlds: Fin<List<Arr<Str>>>,
    /// Questions with a few answers.
    pub choice: Fin<Ref<Choice>>,
    /// Character, journal, cauldron and altar.
    pub journal: Fin<Ref<Journal>>,
    /// The things on a fallen body.
    pub fallen: Fin<Ref<Fallen>>,
    /// The block that was opened.
    pub at: Var<i32>,
    // ------------------------------------------------------------ building blocks
    /// The creator for new heroes and the choices of a level-up.
    pub maker: Fin<Ref<Maker>>,
    /// The cards of the hero and trading them.
    pub deck: Fin<Ref<Deck>>,
    /// The creative item list is showing the perk cards.
    pub cards: Var<bool>,
    /// For tests: where every button was last drawn, by its text.
    pub spots: Fin<Map<Str, Arr<f32>>>,
    pub shrunk: Var<f32>,
    pub from0: Var<f32>,
    pub to0: Var<f32>,
    pub unrolled: Var<Str>,
    pub picked: Var<Str>,
    pub rolled: Var<Arr<Str>>,
    pub rolled_x: Var<f32>,
    pub rolled_y: Var<f32>,
    pub rolled_w: Var<f32>,
    pub rolled_at: Var<i32>,
    pub picked_at: Var<i32>,
    pub dragging: Var<Str>,
    pub load_error: Var<Str>,
    pub lands_new: Var<i32>,
    pub page_tall: Var<f32>,
    pub page_title: Var<Str>,
    pub page_text: Var<Str>,
    /// What is said about the last death, see Epitaph.
    pub epitaph: Var<Ref<epitaph::Page>>,
    pub cause: Var<Str>,
    /// The map page.
    pub chart: Var<Ref<Chart>>,
    /// The options, and the guide to everything.
    pub settings: Fin<Ref<Settings>>,
    pub guide: Fin<Ref<Guide>>,
    pub from: Var<i32>,
    pub pending_ui: Var<f32>,
    pub tip_q: Var<Rarity>,
    pub find: Var<Str>,
    pub ready: Var<bool>,
    pub f_slot: Var<i32>,
    pub f_made: Var<i32>,
    pub f_dye: Var<i32>,
    pub doll_yaw: Var<f32>,
    pub doll_x: Var<f32>,
    pub doll_w: Var<i32>,
    pub doll_h: Var<i32>,
    pub doll_on: Var<i32>,
    pub sitter: Var<Ref<Actor>>,
    pub close: Var<bool>,
    pub doll_lx: Var<f32>,
    pub doll_ly: Var<f32>,
    pub zoom: Var<f32>,
    /// Where the hero stands, for tests.
    pub doll_at: Fin<Arr<f32>>,
    // Paints the portrait on screen, the hero in the bag or whoever is spoken to; call each frame before the interface is drawn.
    /// What the picture of the hero shows: how many metres of them, around which height (both for a hero of common size), and how far the wheel brought it
    /// closer.
    pub view_tall: Var<f32>,
    pub view_mid: Var<f32>,
    pub want_tall: Var<f32>,
    pub want_mid: Var<f32>,
    pub wheel: Var<f32>,
    pub better: Var<Any>,
    pub into: Var<i32>,
    pub trade_tab: Var<i32>,
    /// Talking with a villager: who they are, what they say, and their shop with a buying and a selling side.
    pub greeting: Var<Str>,
}
impl rt::Obj for Menu {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 316, name: "hp.Menu", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.chooser, to);
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.u, to);
        rt::cycles::see(&self.hand, to);
        rt::cycles::see(&self.other, to);
        rt::cycles::see(&self.furnace, to);
        rt::cycles::see(&self.worlds, to);
        rt::cycles::see(&self.choice, to);
        rt::cycles::see(&self.journal, to);
        rt::cycles::see(&self.fallen, to);
        rt::cycles::see(&self.maker, to);
        rt::cycles::see(&self.deck, to);
        rt::cycles::see(&self.spots, to);
        rt::cycles::see(&self.rolled, to);
        rt::cycles::see(&self.epitaph, to);
        rt::cycles::see(&self.chart, to);
        rt::cycles::see(&self.settings, to);
        rt::cycles::see(&self.guide, to);
        rt::cycles::see(&self.tip_q, to);
        rt::cycles::see(&self.sitter, to);
        rt::cycles::see(&self.doll_at, to);
        rt::cycles::see(&self.better, to);
    }
}
/// What all of `Menu` share.
#[derive(Default)]
pub struct MenuStatics {
    pub TABS: Fin<Arr<Str>>,
    pub DYES: Fin<Arr<i32>>,
}
static MENU_STATICS: rt::shared::Statics<MenuStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Menu {
    pub const NONE: i32 = 0;
    pub const MAIN: i32 = 1;
    pub const WORLDS: i32 = 2;
    pub const NEW: i32 = 3;
    pub const PAUSE: i32 = 4;
    pub const OPTIONS: i32 = 5;
    pub const CRAFT: i32 = 6;
    pub const FURNACE: i32 = 7;
    pub const CHEST: i32 = 8;
    pub const TRADE: i32 = 9;
    pub const DEAD: i32 = 10;
    pub const MAP: i32 = 11;
    pub const KEYS: i32 = 12;
    pub const READ: i32 = 13;
    pub const HERO: i32 = 14;
    pub const LEVEL: i32 = 15;
    pub const SHEET: i32 = 16;
    pub const JOURNAL: i32 = 17;
    pub const BREW: i32 = 18;
    pub const RUNE: i32 = 19;
    pub const GUIDE: i32 = 20;
    pub const CHOICE: i32 = 21;
    pub const LOOT: i32 = 22;
    pub const FORMS: i32 = 23;
    /// Things out of reach for now: greyer, but still easy to recognise.
    pub const DULL: i32 = 0xd8848e98_u32 as i32;
    #[inline]
    pub fn st() -> &'static MenuStatics { MENU_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static MenuStatics) {
        Fin::init(&st.TABS, arr![s!("Craft"), s!("Weapons"), s!("All items"), s!("Armor"), s!("Upgrades")]);
        Fin::init(&st.DYES, arr![-1, 0x2f8a94, 0x2f5fa8, 0x3a3f6c, 0x6a3f98, 0xa0407a, 0xa83232, 0xc8782c, 0xd8b048, 0x2f7d4f, 0x5e4c3e, 0x33363e, 0xe8e4da]);
    }
    pub fn new(g: &Ref<Game>) -> Ref<Menu> {
        let it = Ref::<Menu>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        self.screen.set(Menu::MAIN);
        self.back.set(Menu::MAIN);
        self.field.set(s!(""));
        self.seed_field.set(s!(""));
        self.armed.set(s!(""));
        self.f_type.set(4);
        Fin::init(&self.worlds, List::new());
        Fin::init(&self.choice, Choice::new(&me(self)));
        Fin::init(&self.journal, Journal::new(&me(self)));
        Fin::init(&self.fallen, Fallen::new(&me(self)));
        Fin::init(&self.maker, Maker::new(&me(self)));
        Fin::init(&self.deck, Deck::new(&me(self)));
        Fin::init(&self.spots, if rt::text::setting_is(&s!("hp.script")) { Map::new() } else { Map::NULL });
        self.shrunk.set(1.);
        self.from0.set(-1e9);
        self.to0.set(1e9);
        self.unrolled.set(s!(""));
        self.picked.set(s!(""));
        self.dragging.set(s!(""));
        self.load_error.set(s!(""));
        self.page_title.set(s!(""));
        self.page_text.set(s!(""));
        Fin::init(&self.settings, Settings::new(&me(self)));
        Fin::init(&self.guide, Guide::new(&me(self)));
        self.from.set(Menu::NONE);
        self.find.set(s!(""));
        self.f_slot.set(1);
        self.f_made.set(2);
        self.f_dye.set(-1);
        self.doll_yaw.set(0.35);
        Fin::init(&self.doll_at, Arr::<f32>::new(4));
        self.view_tall.set(2.22);
        self.view_mid.set(0.98);
        self.want_tall.set(2.22);
        self.want_mid.set(0.98);
        self.wheel.set(1.);
        self.into.set(-1);
        Fin::init(&self.g, g.clone());
        Fin::init(&self.u, g.R.ui.clone());
        Fin::init(&self.chooser, Chooser::new(&me(self), g));
        self.list();
    }
    pub fn game(&self) -> Ref<Game> { self.g.clone() }
    pub fn ui(&self) -> Ref<Ui> { self.u.clone() }
    /// Seconds since this screen opened.
    pub fn age(&self) -> f64 { self.anim.get() }
    /// A key or click was used up: nothing else on this frame may react to it.
    pub fn typed(&self) { self.click.set(false); }
    pub fn is_open(&self) -> bool { self.screen.get() != Menu::NONE }
    /// Screens that stop time.
    pub fn pauses(&self) -> bool {
        self.screen.get() == Menu::PAUSE || self.screen.get() == Menu::OPTIONS || self.screen.get() == Menu::MAP || self.screen.get() == Menu::READ
            || self.screen.get() == Menu::LEVEL || self.screen.get() == Menu::SHEET || self.screen.get() == Menu::JOURNAL || self.screen.get() == Menu::HERO
            || self.screen.get() == Menu::GUIDE || self.screen.get() == Menu::CHOICE
    }
    /// For tests.
    pub fn pick(&self, i: i32) { self.choice.pick(i); }
    pub fn answers(&self) -> i32 { if self.screen.get() == Menu::CHOICE { self.choice.size() } else { 0 } }
    /// What lies in the Enchanter, for tests.
    pub fn lies(&self) -> Ref<items::Stack> { self.journal.lies() }
    /// Gives back whatever a page still holds.
    pub fn drop_(&self) {
        self.empty();
        self.journal.back();
    }
    pub fn empty(&self) {
        if !self.hand.peek().is_null() {
            self.hand.peek().n.set(self.g.player.peek().bag.add(self.hand.peek()));
            if self.hand.peek().n.get() > 0 {
                self.g.drop_(self.hand.peek(), self.g.player.peek().a.m.x(), self.g.player.peek().a.m.y() + 1., self.g.player.peek().a.m.z(), 0., 2., 0.);
            }
            self.hand.set(Ref::NULL);
        }
    }
    /// For tests and pictures.
    pub fn journal(&self, part: i32) { self.journal.show(part); }
    pub fn cards(&self, all: bool, scroll: f32) {
        self.journal.show_all.set(all);
        self.journal.to(scroll);
    }
    /// From one page of the hero's menu to another; a workbench stays in reach.
    pub fn turn(&self, s: i32) {
        self.empty();
        self.screen.set(s);
        self.scroll.set(0.);
        self.g.sound.ui(&s!("click"), 0.4, 1.1);
    }
    /// A place with slots of its own, such as a cauldron.
    pub fn station(&self, s: i32, b: &Ref<Bag>) {
        self.open(s, false);
        self.other.set(b.clone());
    }
    /// Opens the list of what can be taken from somebody who has fallen.
    pub fn search(&self, b: &Ref<Mob>) { self.fallen.open(b); }
    /// Shows an info box this frame.
    pub fn tell(&self, title: &Str, text: &Str, q: Rarity) {
        self.tip.set(title.clone());
        self.tip2.set(text.clone());
        self.tip_q.set(q);
    }
    /// A conversation begins: first the shop, or what was promised.
    pub fn greet(&self, m: &Ref<Mob>) {
        self.journal.hello(m);
        let q: Ref<quests::Quest> = self.g.quests.at(m);
        self.trade_tab.set(if !m.job().trades() || !q.is_null() && self.g.quests.here(m, &q) { 2 } else { 0 });
    }
    pub fn open(&self, s: i32, bench: bool) {
        self.unroll();
        if s == Menu::TRADE { self.greeting.set(Str::NULL); }
        if s == Menu::MAP { self.chart().opened(); }
        if self.screen.get() == Menu::NONE { self.g.sound.ui(&s!("open"), 0.5, 1.); }
        self.screen.set(s);
        self.bench.set(bench);
        self.scroll.set(0.);
        self.anim.set(0.);
        if s == Menu::CRAFT {
            self.tab.set(if bench { self.tab.get() } else if self.tab.get() == 1 { 0 } else { self.tab.get() });
        }
        self.g.win.capture(false);
    }
    pub fn close(&self) {
        self.g.openings.close(&self.g);
        self.empty();
        self.journal.back();
        self.maker.keep(false);
        if !self.g.talking.peek().is_null() {
            if self.g.talking.peek().trust() >= 0. && !self.g.talking.peek().dead() { self.g.talking.peek().cry(&(if self.bought.get() { s!("thanks") } else { s!("bye") }), 0.7); }
            self.bought.set(false);
            self.g.talking.set(Ref::NULL);
        }
        if self.screen.get() != Menu::NONE && self.g.state.get() == Game::PLAY { self.g.sound.ui(&s!("close"), 0.6, 1.); }
        self.screen.set(Menu::NONE);
        self.other.set(Ref::NULL);
        self.furnace.set(Ref::NULL);
        if self.g.state.get() == Game::PLAY { self.g.win.capture(true); }
    }
    pub fn furnace(&self, x: i32, y: i32, z: i32) {
        self.furnace.set(self.g.furnaces.compute_if_absent(Game::key(x, y, z), |&k: &i64| {
            let k = Some(k);
            game::Furnace::new()
        }));
        self.other.set(self.furnace.peek().slots.clone());
        self.at.set(self.g.world.peek().get(x, y, z) & 255);
        self.open(Menu::FURNACE, false);
    }
    pub fn named(&self, n: &Str) -> Str {
        if self.at.get() > 0 && self.at.get() < 256 && !Items::st().DEF[self.at.get()].is_null() { Items::st().DEF[self.at.get()].clone().name.clone() } else { n.clone() }
    }
    pub fn chest(&self, x: i32, y: i32, z: i32) {
        self.g.openings.container(&self.g, x, y, z);
        self.other.set(self.g.chest(x, y, z));
        self.at.set(self.g.world.peek().get(x, y, z) & 255);
        self.g.sound.at(&s!("chest"), x as f64, y as f64, z as f64, 0.7, 1.);
        self.open(Menu::CHEST, false);
    }
    pub fn input(&self) {
        let w: Ref<Window> = self.g.win.clone();
        if self.g.state.get() == Game::LOADING { return; }
        if self.settings.take(&w) { return; }
        let esc: bool = w.pressed(keyc::GLFW_KEY_ESCAPE);
        if self.g.state.get() == Game::TITLE {
            if self.screen.get() == Menu::NONE { self.screen.set(Menu::MAIN); }
            if esc && self.screen.get() != Menu::MAIN {
                if self.screen.get() == Menu::GUIDE {
                    self.leave_guide();
                    return;
                }
                if self.screen.get() == Menu::OPTIONS { self.save_options(); }
                self.screen.set(if self.screen.get() == Menu::HERO { Menu::NEW } else { Menu::MAIN });
            }
            return;
        }
        if self.screen.get() == Menu::NONE {
            if !w.focused.get() && !w.captured.get() { return; }
            if !w.focused.get() && !rt::text::setting_is(&s!("hp.script")) {
                self.open(Menu::PAUSE, false);
                return;
            }
            if self.g.player.peek().a.dead() { return; }
            if esc {
                if self.g.build.on.get() {
                    self.g.build.toggle();
                    return;
                }
                self.open(Menu::PAUSE, false);
            } else if Key::GUIDE.hit(&w) { self.guide(&self.g.player.peek().seen()); } else if Key::BAG.hit(&w) { self.open(Menu::CRAFT,
                false); } else if Key::LAST.hit(&w) { self.open(self.journal.last.get(), false); } else if Key::JOURNAL.hit(&w) { self.open(Menu::JOURNAL,
                false); } else if Key::MAP.hit(&w) { self.open(Menu::MAP, false); } else if Key::MARK.hit(&w) { self.g.marks.here(); } else if Key::LEVEL.hit(&w) && (self.g.creative.get() || self.g.player.peek().growth.open.get() > 0) { self.open(Menu::LEVEL, false); }
            return;
        }
        if self.screen.get() == Menu::DEAD { return; }
        if self.screen.get() == Menu::CRAFT && self.focus.get() == 43 && !w.typed.is_empty() && !esc { return; }
        if self.screen.get() == Menu::CRAFT && self.focus.get() == 43 && esc {
            self.focus.set(-1);
            return;
        }
        if self.screen.get() == Menu::GUIDE {
            if esc || Key::GUIDE.page(&w) { self.leave_guide(); }
            return;
        }
        if Key::GUIDE.page(&w) && self.screen.get() != Menu::HERO && self.screen.get() != Menu::READ {
            self.guide(&Any::NULL);
            return;
        }
        if self.screen.get() == Menu::HERO {
            if esc { self.maker.keep(false); }
            return;
        }
        if Journal::page(self.screen.get()) {
            for i in 0..3 {
                if w.pressed(keyc::GLFW_KEY_1 + i) {
                    self.journal.turn(i);
                    return;
                }
            }
        }
        if esc || Key::JOURNAL.page(&w) && self.screen.get() == Menu::JOURNAL || (Key::BAG.page(&w) || Key::LAST.page(&w)) && (self.screen.get() >= Menu::SHEET
            && self.screen.get() <= Menu::RUNE || self.screen.get() == Menu::READ || self.screen.get() == Menu::LOOT || self.screen.get() == Menu::FORMS)
            || self.screen.get() == Menu::FORMS && Key::SHAPE.page(&w) || (Key::BAG.page(&w) || Key::LAST.page(&w)) && self.screen.get() >= Menu::CRAFT
            && self.screen.get() <= Menu::TRADE || Key::MAP.page(&w) && self.screen.get() == Menu::MAP {
            if self.screen.get() == Menu::OPTIONS {
                self.save_options();
                self.screen.set(Menu::PAUSE);
            } else { self.close(); }
        }
    }
    pub fn save_options(&self) {
        if self.g.temporary_settings.get() { return; }
        self.g.opt.keys.set(Key::write());
        self.g.opt.save(&self.g.home.resolve(&s!("options.txt")));
        self.g.R.q.save(&self.g.home.resolve(&s!("graphics.txt")));
    }
    pub fn spot(&self, s: &Str, x: f32, y: f32) {
        if !self.spots.is_null() && y >= self.from0.get() && y < self.to0.get() { self.spots.put_quiet(s.clone(), arr![x * self.shrunk.get(),
            y * self.shrunk.get()]); }
    }
    pub fn over(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        self.mx.get() >= x && self.mx.get() < x + w && self.my.get() >= y && self.my.get() < y + h && self.my.get() >= self.from0.get()
            && self.my.get() < self.to0.get()
    }
    /// A page that is longer than its window: what lies above and below cannot be reached.
    pub fn within(&self, a: f32, b: f32) {
        self.from0.set(a);
        self.to0.set(b);
    }
    pub fn button(&self, s: &Str, x: f32, y: f32, w: f32, h: f32, on: bool) -> bool {
        self.spot(s, x + w / 2., y + h / 2.);
        let o: bool = on && self.over(x, y, w, h);
        let primary: bool = on && (self.screen.get() == Menu::PAUSE && s.equals(&s!("Resume")) || self.screen.get() == Menu::OPTIONS && s.equals(&s!("Done")));
        if !(primary && self.u.part(&s!("button on"), x, y, w, h, if o { -1 } else { 0xffeeeeee_u32 as i32 })) && !(o && self.u.part(&s!("button hover"), x, y,
            w, h, -1)) && !(!on && self.u.part(&s!("button off"), x, y, w, h, -1)) && !self.u.part(&s!("button"), x, y, w, h,
            if o { -1 } else if on { 0xffe4e4e4_u32 as i32 } else { 0x90909090_u32 as i32 }) {
            self.u.trim(x, y, w, h, if primary { if o { 0xffffe3a0_u32 as i32 } else { 0xffe4b96c_u32 as i32 } } else if o { 0xff254852_u32 as i32 } else if on { 0xf01b2b34_u32 as i32 } else { 0xb00f181f_u32 as i32 }, if o { 0xfff6dfa2_u32 as i32 } else if on { 0xcedeb877_u32 as i32 } else { 0x586e8385 }, min(9., h * 0.16));
        }
        let size: f32 = min(22., min(h * 0.51, 22. * (w - 14.) / rt::names::max(1., self.u.width(s, 22., 0))));
        self.u.text(s, x + w / 2., y + h / 2. + size * 0.34, size, if primary { if self.u.has(&s!("button on")) { Hud::CREAM } else { 0xff1c2025_u32 as i32 } } else if on { if o { 0xfffbe4b3_u32 as i32 } else { Hud::CREAM } } else { 0x9bc0b89d_u32 as i32 }, 0.5, 0);
        if o && self.click.get() {
            self.g.sound.ui(&s!("click"), 0.5, 1.);
            self.click.set(false);
            return true;
        }
        false
    }
    pub fn action(&self, label: &Str, x: f32, y: f32, w: f32, h: f32, lead: bool) -> bool {
        let hot: bool = self.over(x, y, w, h);
        let ink: i32 = if lead { 0xff211e1b_u32 as i32 } else if hot { 0xffffe1a3_u32 as i32 } else { 0xfffff1d2_u32 as i32 };
        self.u.shadow(x, y + 4., w, h, 6., 15., 0x82000000_u32 as i32);
        self.u.trim(x, y, w, h, if lead { if hot { 0xffffda8b_u32 as i32 } else { 0xffe5b96c_u32 as i32 } } else if hot { 0xf3264751_u32 as i32 } else { 0xec101d27_u32 as i32 }, if lead || hot { 0xffffe3a2_u32 as i32 } else { 0xccdeb675_u32 as i32 }, 12.);
        let size: f32 = min(29., 29. * (w - 72.) / rt::names::max(1., self.u.width(label, 29., 1)));
        self.u.text(label, x + w / 2., y + h / 2. + size * 0.34, size, ink, 0.5, 1);
        self.pressed(label, x, y, w, h)
    }
    pub fn choice(&self, label: &Str, o: &Arr<Str>, mut sel: i32, x: f32, y: f32, w: f32) -> i32 {
        self.u.text(label, x, y + 24., 19., Hud::CREAM, 0., 0);
        let bx: f32 = x + w * 0.36;
        let bw: f32 = (w * 0.64 - ((o.len() - 1) * 5) as f32) / o.len() as f32;
        for i in 0..o.len() {
            let q: f32 = bx + i as f32 * (bw + 5.);
            let h: bool = self.over(q, y, bw, 34.);
            self.spot(&cat!(label, ": ", o[i].clone()), q + bw / 2., y + 17.);
            self.u.trim(q, y, bw, 34., if i == sel { 0xff224948_u32 as i32 } else if h { 0xff263942_u32 as i32 } else { 0xff101e27_u32 as i32 },
                if i == sel { Hud::TEAL } else if h { Hud::GOLD } else { 0x485a8088 }, 4.);
            self.u.text(&o[i].clone(), q + bw / 2., y + 23., min(16., 16. * (bw - 7.) / rt::names::max(1., self.u.width(&o[i].clone(), 16., 0))),
                if i == sel { Hud::TEAL } else { Hud::CREAM }, 0.5, 0);
            if h && self.click.get() {
                sel = i;
                self.g.sound.ui(&s!("click"), 0.4, 1.);
                self.click.set(false);
            }
        }
        sel
    }
    /// A list that opens below its field, for more choices than there is room for. Whoever draws a page with one calls lists(true) before everything and
    /// lists(false) at the end.
    pub fn list_7(&self, label: &Str, o: &Arr<Str>, sel: i32, other: &Str, x: f32, y: f32, w: f32) -> i32 {
        self.u.text(label, x, y + 24., 19., Hud::CREAM, 0., 0);
        let bx: f32 = x + w * 0.36;
        let bw: f32 = w * 0.64;
        let on: bool = label.equals(&self.unrolled.get());
        let h: bool = self.over(bx, y, bw, 34.);
        self.spot(label, bx + bw / 2., y + 17.);
        self.u.trim(bx, y, bw, 34., if h || on { 0xff263942_u32 as i32 } else { 0xff101e27_u32 as i32 },
            if on { Hud::TEAL } else if h { Hud::GOLD } else { 0x485a8088 }, 4.);
        self.u.text(&(if sel < 0 { other.clone() } else { o[sel].clone() }), bx + 14., y + 23., 16., Hud::TEAL, 0., 0);
        for i in 0..5 {
            self.u.rect(bx + bw - 24. + i as f32, y + 14. + i as f32, (10 - 2 * i) as f32, 1.4, 0., if h || on { Hud::GOLD } else { Hud::DIM });
        }
        if h && self.click.get() {
            self.unrolled.set(if on { s!("") } else { label.clone() });
            self.g.sound.ui(&s!("click"), 0.4, 1.);
            self.click.set(false);
        }
        if label.equals(&self.unrolled.get()) {
            self.rolled.set(o.clone());
            self.rolled_x.set(bx);
            self.rolled_y.set(y + 36.);
            self.rolled_w.set(bw);
            self.rolled_at.set(sel);
        }
        if !label.equals(&self.picked.get()) { return sel; }
        self.picked.set(s!(""));
        self.picked_at.get()
    }
    /// The open list lies over the page: it takes the click before the page can, and is drawn after it.
    pub fn lists(&self, before: bool) {
        if self.unrolled.peek().is_empty() || self.rolled.peek().is_null() { return; }
        let row: f32 = 30.;
        if before {
            if !self.click.get() { return; }
            self.click.set(false);
            let mut in_: bool = false;
            {
                let mut i: i32 = 0;
                while i < self.rolled.peek().len() {
                    if self.over(self.rolled_x.get(), self.rolled_y.get() + 4. + i as f32 * row, self.rolled_w.get(), row) {
                        in_ = true;
                        self.picked.set(self.unrolled.get());
                        self.picked_at.set(i);
                        self.g.sound.ui(&s!("click"), 0.4, 1.);
                    }
                    i += 1;
                }
            }
            self.unrolled.set(s!(""));
            self.rolled.set(Arr::NULL);
            return;
        }
        self.u.trim(self.rolled_x.get(), self.rolled_y.get(), self.rolled_w.get(), self.rolled.peek().len() as f32 * row + 8., 0xff0c171e_u32 as i32,
            Hud::TEAL, 4.);
        {
            let mut i: i32 = 0;
            while i < self.rolled.peek().len() {
                let q: f32 = self.rolled_y.get() + 4. + i as f32 * row;
                let h: bool = self.over(self.rolled_x.get(), q, self.rolled_w.get(), row);
                if h || i == self.rolled_at.get() {
                    self.u.rect(self.rolled_x.get() + 4., q, self.rolled_w.get() - 8., row, 3., if h { 0xff263942_u32 as i32 } else { 0xff224948_u32 as i32 });
                }
                self.u.text(&self.rolled.peek()[i].clone(), self.rolled_x.get() + 14., q + 21., 16.,
                    if i == self.rolled_at.get() { Hud::TEAL } else { Hud::CREAM }, 0., 0);
                self.spot(&cat!(self.unrolled.get(), ": ", self.rolled.peek()[i].clone()), self.rolled_x.get() + self.rolled_w.get() / 2., q + row / 2.);
                i += 1;
            }
        }
    }
    pub fn unroll(&self) {
        self.unrolled.set(self.picked.put(s!("")));
        self.rolled.set(Arr::NULL);
    }
    pub fn toggle(&self, label: &Str, mut v: bool, x: f32, y: f32, w: f32) -> bool {
        let hover: bool = self.over(x, y, w, 34.);
        let bx: f32 = x + w - 72.;
        if self.pressed(label, x, y, w, 34.) { v = !v; }
        self.spot(&cat!(label, ": Off"), bx + 17., y + 17.);
        self.spot(&cat!(label, ": On"), bx + 55., y + 17.);
        self.u.text(label, x, y + 24., 19., if hover { Hud::GOLD } else { Hud::CREAM }, 0., 0);
        self.u.text(&(if v { s!("On") } else { s!("Off") }), bx - 16., y + 23., 17., if v { Hud::TEAL } else { Hud::DIM }, 1., 0);
        self.u.panel(bx, y + 4., 72., 27., 14., if v { 0xff185656_u32 as i32 } else { 0xff0b141d_u32 as i32 },
            if hover { Hud::GOLD } else if v { Hud::TEAL } else { 0x99637a84_u32 as i32 }, 1.3);
        self.u.rect(bx + (if v { 48 } else { 5 }) as f32, y + 8., 19., 19., 10., if v { 0xffa1f3db_u32 as i32 } else { 0xff91a6ae_u32 as i32 });
        v
    }
    pub fn slider(&self, label: &Str, mut v: f32, lo: f32, hi: f32, fmt: &Str, x: f32, y: f32, w: f32) -> f32 {
        self.u.text(label, x, y + 24., 19., Hud::CREAM, 0., 0);
        let bx: f32 = x + w * 0.36;
        let bw: f32 = w * 0.50;
        if self.click.get() && self.over(bx - 8., y, bw + 16., 34.) { self.dragging.set(label.clone()); }
        if !self.g.win.mouse(0) { self.dragging.set(s!("")); }
        if self.dragging.peek().equals(label) { v = lo + rt::names::max(0., min(1., (self.mx.get() - bx) / bw)) * (hi - lo); }
        let k: f32 = (v - lo) / (hi - lo);
        self.u.rect(bx, y + 15., bw, 5., 2., 0xff374851_u32 as i32);
        self.u.rect(bx, y + 15., bw * k, 5., 2., Hud::TEAL);
        self.u.trim(bx + bw * k - 8., y + 9., 16., 16., Hud::CREAM, Hud::GOLD, 7.);
        self.u.text(&say!(fmt, v), x + w, y + 24., 17., Hud::GOLD, 1., 0);
        v
    }
    /// The same for the right button.
    pub fn second(&self, name: &Str, x: f32, y: f32, w: f32, h: f32) -> bool {
        self.spot(&cat!("Right ", name), x + w / 2., y + h / 2.);
        if !self.right.get() || !self.over(x, y, w, h) { return false; }
        self.right.set(false);
        true
    }
    /// Takes this frame's click if it is inside a box.
    pub fn pressed(&self, name: &Str, x: f32, y: f32, w: f32, h: f32) -> bool {
        self.spot(name, x + w / 2., y + h / 2.);
        if !self.click.get() || !self.over(x, y, w, h) { return false; }
        self.click.set(false);
        self.g.sound.ui(&s!("click"), 0.4, 1.);
        true
    }
    /// Colours to choose from.
    pub fn swatches(&self, label: &Str, c: &Arr<i32>, mut sel: i32, x: f32, y: f32, w: f32) -> i32 {
        self.u.text(label, x, y + 24., 19., Hud::CREAM, 0., 0);
        let bx: f32 = x + w * 0.36;
        let d: f32 = min(42., w * 0.64 / c.len() as f32);
        for i in 0..c.len() {
            let q: f32 = bx + i as f32 * d;
            let r: f32 = d - 8.;
            let on: bool = c[i] == sel;
            let h: bool = self.over(q, y, d, 36.);
            if c[i] == 0 {
                self.u.panel(q, y + 17. - r / 2., r, r, r / 2., 0xff182026_u32 as i32,
                    if on { Hud::TEAL } else if h { Hud::CREAM } else { 0x80d9b468_u32 as i32 }, if on { 3. } else { 1.5 });
                self.u.rect(q + 7., y + 15.5, r - 14., 3., 1.5, Hud::DIM);
            } else {
                self.u.panel(q, y + 17. - r / 2., r, r, r / 2., 0xff000000_u32 as i32 | c[i], if on { Hud::TEAL } else if h { Hud::CREAM } else { 0x60f4ead2 },
                    if on { 3. } else { 1.5 });
            }
            if self.pressed(&cat!(label, ": ", i), q, y, d - 2., 36.) { sel = c[i]; }
        }
        sel
    }
    /// Many words to choose one from (or several, when bits is set).
    pub fn grid(&self, label: &Str, o: &Arr<Str>, mut sel: i32, bits: bool, cols: i32, x: f32, y: f32, w: f32) -> i32 {
        self.u.text(label, x, y + 24., 19., Hud::CREAM, 0., 0);
        let bx: f32 = x + w * 0.36;
        let bw: f32 = (w * 0.64 - ((cols - 1) * 6) as f32) / cols as f32;
        for i in 0..o.len() {
            let q: f32 = bx + (i % cols) as f32 * (bw + 6.);
            let p: f32 = y + (i / cols * 40) as f32;
            let on: bool = if bits { sel >> i & 1 != 0 } else { sel == i };
            let h: bool = self.over(q, p, bw, 34.);
            self.u.panel(q, p, bw, 34., 9., if on { 0xf0305058_u32 as i32 } else if h { 0xd0263238_u32 as i32 } else { 0xc0182026_u32 as i32 },
                if on { Hud::TEAL } else { 0x50d9b468 }, (if on { 2 } else { 1 }) as f32);
            self.u.text(&o[i].clone(), q + bw / 2., p + 23., 16., if on { Hud::TEAL } else { Hud::CREAM }, 0.5, 0);
            if self.pressed(&cat!(label, ": ", o[i].clone()), q, p, bw, 34.) { sel = if bits { sel ^ 1_i32 << i } else { i }; }
        }
        sel
    }
    pub fn frame(&self, x: f32, y: f32, w: f32, h: f32, title: &Str) {
        self.u.shadow(x, y + 8., w, h, 24., 34., 0xa0000000_u32 as i32);
        if !self.u.part(&s!("window"), x, y, w, h, -1) { self.u.trim(x, y, w, h, 0xfa101c25_u32 as i32, 0xffe3bb76_u32 as i32, 18.); }
        if !title.is_null() {
            self.u.label(title, x + w / 2., y + 54., 36., Hud::CREAM, 0.5, 1);
            let t: f32 = self.u.width(title, 36., 1);
            self.u.rect(x + w / 2. - t / 2. - 80., y + 41., 60., 2., 1., Hud::GOLD);
            self.u.rect(x + w / 2. + t / 2. + 20., y + 41., 60., 2., 1., Hud::GOLD);
        }
    }
    /// Pages always fit the window: with a large interface size or a narrow window they are drawn a little smaller.
    pub fn draw(&self, dt: f64) {
        self.lend();
        if self.screen.get() != Menu::CRAFT && self.focus.get() == 43 { self.focus.set(-1); }
        let s: f32 = self.u.scale();
        let fit: f32 = min(self.u.h.get() / 1060., self.u.w.get() / 1460.);
        self.shrunk.set(min(1., fit));
        if fit >= 1. || self.screen.get() == Menu::NONE {
            self.page(dt);
            return;
        }
        self.u.begin(round_f(self.u.w.get() * s), round_f(self.u.h.get() * s), s * fit);
        self.page(dt);
        self.u.begin(round_f(self.u.w.get() * s * fit), round_f(self.u.h.get() * s * fit), s);
    }
    pub fn page(&self, dt: f64) {
        let w: Ref<Window> = self.g.win.clone();
        let s: f32 = self.u.scale();
        self.mx.set(w.mx.get() as f32 / s);
        self.my.set(w.my.get() as f32 / s);
        self.click.set(w.clicked(0) && !self.settings.ate.get());
        self.right.set(w.clicked(1) && !self.settings.ate.get());
        self.settings.ate.set(false);
        self.shift.set(Key::EXTRA.held(&w));
        self.tip.set(self.tip2.put(Str::NULL));
        self.tip_q.set(Rarity::NULL);
        self.anim.add(dt);
        if self.g.state.get() == Game::LOADING {
            self.loading();
            return;
        }
        if self.screen.get() == Menu::NONE { return; }
        let W: f32 = self.u.w.get();
        let H: f32 = self.u.h.get();
        if self.g.state.get() == Game::TITLE && self.screen.get() != Menu::HERO && !(self.screen.get() == Menu::OPTIONS && self.settings.aside()) {
            if self.screen.get() == Menu::MAIN { self.u.gradient(0., 0., W, H, 0., 0x2608101a, 0x5707101b); }
            if self.screen.get() != Menu::MAIN { self.u.rect(0., 0., W, H, 0., 0x7d06101b); }
        }
        if self.g.state.get() == Game::PLAY && self.screen.get() != Menu::TRADE && self.screen.get() != Menu::LOOT && !(self.screen.get() == Menu::OPTIONS
            && self.settings.aside()) {
            self.u.rect(0., 0., W, H, 0., if self.screen.get() == Menu::DEAD { 0x50200808 } else { 0x700a1014 });
        }
        self.u.alpha.set(min(1., self.anim.get() * 7.) as f32);
        match self.screen.get() {
            Menu::MAIN => { self.main(W, H); }
            Menu::WORLDS => { self.worlds(W, H); }
            Menu::NEW => { self.fresh(W, H); }
            Menu::PAUSE => { self.pause(W, H); }
            Menu::OPTIONS => { self.options_2(W, H); }
            Menu::GUIDE => {
                if self.guide.draw(W, H) { self.leave_guide(); }
            }
            Menu::CRAFT => { self.craft(W, H); }
            Menu::FURNACE | Menu::CHEST => { self.box_(W, H); }
            Menu::TRADE => { self.trade(W, H); }
            Menu::DEAD => { self.dead(W, H); }
            Menu::MAP => { self.map(W, H); }
            Menu::READ => { self.page_2(W, H); }
            Menu::HERO => { self.maker.hero(W, H); }
            Menu::LEVEL => { self.maker.level(W, H); }
            Menu::SHEET => { self.journal.sheet(W, H); }
            Menu::JOURNAL => { self.journal.journal(W, H); }
            Menu::BREW => { self.journal.brewing(W, H); }
            Menu::RUNE => { self.journal.binding(W, H); }
            Menu::CHOICE => { self.choice.draw(W, H); }
            Menu::LOOT => { self.fallen.draw(W, H); }
            Menu::FORMS => { self.chooser.draw(W, H); }
            _ => {}
        }
        self.u.alpha.set(1.);
        if !self.hand.peek().is_null() { self.g.hud.stack(self.mx.get() - 31., self.my.get() - 31., 62.,
            &self.hand.get()); } else if !self.tip.peek().is_null() {
            let tw: f32 = rt::names::max(self.u.width(&self.tip.get(), 20., 0), if self.tip2.peek().is_null() { 0. } else { min(360.,
                self.u.width(&self.tip2.get(), 16., 0)) }) + 30.;
            let mut th: f32 = (40 + (if !self.tip_q.get().is_null() { 20 } else { 0 })) as f32;
            let tx: f32 = min(self.mx.get() + 20., W - tw - 10.);
            let mut ty: f32 = self.my.get() + 18.;
            if !self.tip2.peek().is_null() { th += ((self.u.width(&self.tip2.get(), 16., 0) / 345.) as f64).ceil() as f32 * 22.; }
            if ty + th > H - 8. { ty = self.my.get() - th - 8.; }
            let tc: i32 = if self.tip_q.get().is_null() || self.tip_q.get() == Rarity::COMMON { Hud::CREAM } else { self.tip_q.get().argb() };
            if !self.u.part(&s!("tooltip"), tx, ty, tw, th, -1) {
                self.u.panel(tx, ty, tw, th, 11., 0xf810161a_u32 as i32, if self.tip_q.get().is_null()
                    || self.tip_q.get() == Rarity::COMMON { Hud::GOLD } else { tc }, if !self.tip_q.get().is_null()
                    && self.tip_q.get().ordinal() > 2 { 2.5 } else { 1.5 });
            }
            self.u.text(&self.tip.get(), tx + 15., ty + 27., 20., tc, 0., 0);
            if !self.tip_q.get().is_null() {
                self.u.text(&self.tip_q.get().label, tx + 15., ty + 47., 15., self.tip_q.get().argb(), 0., 0);
                ty += 20.;
            }
            if !self.tip2.peek().is_null() { self.u.wrap(&self.tip2.get(), tx + 15., ty + 50., 350., 16., Hud::DIM, 0); }
        }
        if self.click.get() && !self.hand.peek().is_null() && self.screen.get() >= Menu::CRAFT && self.screen.get() <= Menu::CHEST {
            let d: Ref<items::Stack> = self.hand.get();
            self.hand.set(Ref::NULL);
            let yw: f64 = self.g.player.peek().yaw.get();
            let o: Ref<game::Drop> = self.g.drop_(&d, self.g.player.peek().a.m.x(), self.g.player.peek().a.m.y() + 1.2, self.g.player.peek().a.m.z(),
                yw.sin() * 4., 2., -yw.cos() * 4.);
            o.set_age(-1.2);
        }
    }
    pub fn landscape(&self, w: f32, h: f32) {
        let aspect: f32 = self.u.shape(&s!("title background"));
        let width: f32 = rt::names::max(w, h * aspect);
        let height: f32 = width / aspect;
        self.u.image(&s!("title background"), (w - width) * 0.68, (h - height) * 0.36, width, height, 1., -1);
    }
    pub fn loading(&self) {
        let W: f32 = self.u.w.get();
        let H: f32 = self.u.h.get();
        self.u.rect(0., 0., W, H, 0., 0xff10181e_u32 as i32);
        self.landscape(W, H);
        self.u.gradient(0., 0., W, H, 0., 0x40040c16, 0xf505101d_u32 as i32);
        if !self.u.image(&s!("logo"), W / 2. - 302., H * 0.36, 604., 604. / self.u.shape(&s!("logo")), 1., -1) { self.u.label(&s!("Hollowpeak"), W / 2.,
            H * 0.46, 84., Hud::CREAM, 0.5, 1); }
        self.u.trim(W / 2. - 248., H * 0.76, 496., 14., 0xff142531_u32 as i32, Hud::GOLD, 5.);
        self.u.rect(W / 2. - 244., H * 0.76 + 4., 488. * self.g.load_share.get() as f32, 6., 2., Hud::TEAL);
        self.u.text(&s!("Raising mountains"), W / 2., H * 0.76 + 48., 21., Hud::CREAM, 0.5, 0);
    }
    // ------------------------------------------------------------ title, worlds, pause
    pub fn list(&self) {
        self.worlds.clear();
        {
            let end = attempt(|| -> Flow<()> {
                if Files::is_directory(&self.g.saves()) {
                    {
                        let end = attempt(|| -> Flow<()> {
                            let s: List<Path> = Files::list(&self.g.saves());
                            let end = attempt(|| -> Flow<()> {
                                s.filter(|p: &Path| Files::exists(&p.resolve(&s!("player.dat")))).sorted_by(|a: &Path, b: &Path| {
                                    {
                                        let end = attempt(|| -> Flow<i32> {
                                            return Flow::Return(compare_l(Files::modified(&b.resolve(&s!("player.dat"))),
                                                Files::modified(&a.resolve(&s!("player.dat")))));
                                            #[allow(unreachable_code)] Flow::On
                                        });
                                        match end {
                                            Ok(Flow::On) => unreachable!(),
                                            Ok(Flow::Return(v)) => { return v; }
                                            #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                                            Err(e) if e.is(Catch::Io) => { return 0; }
                                            Err(e) => e.throw(),
                                        }
                                    }
                                }).for_each(|p: &Path| {
                                    let mut day: Str = s!("");
                                    let mut mode: Str = s!("");
                                    {
                                        for l in Files::read_all_lines(&p.resolve(&s!("about.txt"))).iter() {
                                            if l.starts_with(&s!("day=")) { day = cat!("Day ", l.substring(4)); }
                                            if l.starts_with(&s!("mode=")) { mode = l.substring(5); }
                                        }
                                    }
                                    self.worlds.add(arr![p.get_file_name().to_str(), cat!(day, "   ", mode)]);
                                });
                                #[allow(unreachable_code)] Flow::On
                            });
                            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                            #[allow(unreachable_code)] Flow::On
                        });
                        match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                    }
                }
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => { Log::error(&s!("could not list worlds"), &e); }
                Err(e) => e.throw(),
            }
        }
    }
    pub fn load_world(&self, name: &Str) {
        self.load_error.set(s!(""));
        {
            let end = attempt(|| -> Flow<()> {
                self.g.open(name, 0, false, false);
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(failure) if failure.is(Catch::Only(ExKind::UncheckedIo)) => {
                    Log::error(&s!("World left untouched"), &failure);
                    self.to_title();
                    self.load_error.set(cat!("Could not read ", Menu::cut(name, 22), ". Check the save and game version."));
                }
                Err(e) => e.throw(),
            }
        }
    }
    pub fn main(&self, W: f32, H: f32) {
        if !self.load_error.peek().is_empty() { self.u.label(&self.load_error.get(), W / 2., H - 36., 21., Hud::RED, 0.5, 0); }
        let any: bool = !self.worlds.is_empty();
        let cx: f32 = rt::names::max(355., min(W * 0.245, 560.));
        let w: f32 = 436.;
        let x: f32 = cx - w / 2.;
        let mut y: f32 = H * 0.49 - (if any { 72 } else { 15 }) as f32;
        let h: f32 = 64.;
        let mut lw: f32 = min(cx * 1.72, 710.);
        let lh: f32 = min(238., lw / self.u.shape(&s!("logo")));
        lw = min(lw, lh * self.u.shape(&s!("logo")));
        if !self.u.image(&s!("logo"), cx - lw / 2., y - 68. - lh, lw, lh, 1., -1) { self.u.label(&s!("Hollowpeak"), cx, y - 120., 99., Hud::CREAM, 0.5, 1); }
        if any {
            if self.action(&cat!("Continue: ", Menu::cut(&self.worlds.at(0)[0], 20)), x, y, w, h, true) {
                self.load_world(&self.worlds.at(0)[0].clone());
                return;
            }
            y += 79.;
        }
        if self.action(&s!("New world"), x, y, w, h, !any) {
            self.screen.set(Menu::NEW);
            self.maker.who.set(Ref::NULL);
            self.field.set(self.unused());
            self.seed_field.set(s!(""));
            self.focus.set(0);
            self.lands_new.set(0);
        }
        y += 79.;
        if any {
            if self.action(&s!("Worlds"), x, y, w, h, false) {
                self.screen.set(Menu::WORLDS);
                self.armed.set(s!(""));
            }
            y += 79.;
        }
        if self.action(&s!("Options"), x, y, w, h, false) {
            self.screen.set(Menu::OPTIONS);
            self.back.set(Menu::MAIN);
        }
        y += 79.;
        if self.action(&s!("Guide"), x, y, w, h, false) { self.guide(&Any::NULL); }
        y += 79.;
        if self.action(&s!("Quit"), x, y, w, h, false) { self.g.win.close(); }
    }
    pub fn cut(s: &Str, n: i32) -> Str { if s.len() > n { cat!(s.substring_to(0, n - 1), "…") } else { s.clone() } }
    pub fn unused(&self) -> Str {
        {
            let mut i: i32 = 1;
            loop {
                let n: Str = if i == 1 { s!("My World") } else { cat!("My World ", i) };
                if !Files::exists(&self.g.saves().resolve(&n)) { return n; }
                i += 1;
            }
        }
    }
    pub fn worlds(&self, W: f32, H: f32) {
        let w: f32 = 760.;
        let h: f32 = 700.;
        let x: f32 = W / 2. - w / 2.;
        let y: f32 = H / 2. - h / 2.;
        self.frame(x, y, w, h, &s!("Worlds"));
        self.scroll.set(rt::names::max(0., min(rt::names::max(0, self.worlds.size() * 78 - 480) as f32,
            self.scroll.get() - self.g.win.wheel.get() as f32 * 60.)));
        let mut q: f32 = y + 90. - self.scroll.get();
        self.u.clip(x, y + 84., w, 500.);
        for o in List::copy_all(&self.worlds).iter() {
            if q > y + 20. && q < y + 590. {
                self.u.panel(x + 30., q, w - 60., 68., 12., 0xc01a252c_u32 as i32, 0x50d9b468, 1.2);
                self.u.text(&Menu::cut(&o[0], 32), x + 52., q + 31., 23., Hud::CREAM, 0., 0);
                self.u.text(&o[1].clone(), x + 52., q + 55., 16., Hud::DIM, 0., 0);
                let in_: bool = self.my.get() > y + 84. && self.my.get() < y + 584.;
                if !in_ { self.click.set(false); }
                if self.button(&s!("Play"), x + w - 320., q + 12., 120., 44., true) {
                    self.load_world(&o[0].clone());
                    self.u.no_clip();
                    return;
                }
                if self.button(&(if self.armed.peek().equals(&o[0].clone()) { s!("Really?") } else { s!("Delete") }), x + w - 185., q + 12., 135., 44., true) {
                    if self.armed.peek().equals(&o[0].clone()) {
                        self.delete(&o[0]);
                        self.armed.set(s!(""));
                    } else { self.armed.set(o[0].clone()); }
                }
            }
            q += 78.;
        }
        self.u.no_clip();
        if self.worlds.is_empty() { self.u.text(&s!("No worlds yet"), x + w / 2., y + 200., 22., Hud::DIM, 0.5, 0); }
        if self.button(&s!("Back"), x + w / 2. - 110., y + h - 84., 220., 52., true) { self.screen.set(Menu::MAIN); }
    }
    pub fn delete(&self, n: &Str) {
        let p: Path = self.g.saves().resolve(n);
        {
            let end = attempt(|| -> Flow<()> {
                for f in arr![s!("player.dat"), s!("world.dat"), s!("about.txt"), s!("player.tmp"), s!("world.dat.tmp"), s!("decor.dat"),
                    s!("decor.tmp")].iter() { Files::delete_if_exists(&p.resolve(&f)); }
                Files::delete_if_exists(&p);
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => { Log::error(&cat!("could not delete ", n), &e); }
                Err(e) => e.throw(),
            }
        }
        self.list();
    }
    pub fn edit(&self, label: &Str, v: &Str, id: i32, x: f32, y: f32, w: f32, max: i32) -> Str {
        let mut v = v.clone();
        self.spot(label, x + w / 2., y + 24.);
        self.u.text(label, x, y - 10., 18., Hud::DIM, 0., 0);
        let f: bool = self.focus.get() == id;
        self.u.panel(x, y, w, 48., 10., 0xff10171c_u32 as i32, if f { Hud::TEAL } else { 0x60d9b468 }, if f { 2.2 } else { 1.2 });
        if self.click.get() && self.over(x, y, w, 48.) { self.focus.set(id); }
        if f {
            for c in self.g.win.typed.to_str().to_char_array().iter() {
                if v.len() < max && (is_letter_or_digit(c) || c as i32 == ' ' as u16 as i32 || c as i32 == '-' as u16 as i32 || c as i32 == '_' as u16 as i32
                    || (id == 901 || id == 902) && s!("/,+.'").index_of(c as i32) >= 0) { v = cat!(v, c); }
            }
            if self.g.win.pressed(keyc::GLFW_KEY_BACKSPACE) && !v.is_empty() { v = v.substring_to(0, v.len() - 1); }
        }
        self.u.text(&cat!(v, if f && self.g.clock.get() % 1. < 0.5 { s!("|") } else { s!("") }), x + 16., y + 32., 22., Hud::CREAM, 0., 0);
        v.clone()
    }
    pub fn fresh(&self, W: f32, H: f32) {
        let w: f32 = 1180.;
        let h: f32 = 800.;
        let x: f32 = W / 2. - w / 2.;
        let y: f32 = H / 2. - h / 2.;
        self.frame(x, y, w, h, &s!("New world"));
        self.field.set(self.edit(&s!("Name"), &self.field.get(), 0, x + 50., y + 118., 520., 28));
        self.seed_field.set(self.edit(&s!("Seed (leave empty for a surprise)"), &self.seed_field.get(), 1, x + 610., y + 118., 520., 24));
        self.u.text(&s!("What kind of world?"), x + 50., y + 210., 20., Hud::GOLD, 0., 0);
        let L: Arr<Lands> = Lands::values();
        let gap: f32 = 12.;
        let cw: f32 = (w - 100. - gap * (L.len() - 1) as f32) / L.len() as f32;
        let cy: f32 = y + 226.;
        let ch: f32 = 312.;
        for i in 0..L.len() {
            let l: Lands = L[i];
            let cx: f32 = x + 50. + i as f32 * (cw + gap);
            let o: bool = self.over(cx, cy, cw, ch);
            let on: bool = i == self.lands_new.get();
            self.u.panel(cx, cy, cw, ch, 14., if on { 0xf0243c42_u32 as i32 } else if o { 0xd0222e35_u32 as i32 } else { 0xb0161e24_u32 as i32 },
                if on { Hud::TEAL } else if o { Hud::GOLD } else { 0x50d9b468 }, if on { 2.6 } else { 1.3 });
            self.scenery(l, cx + 8., cy + 8., cw - 16., 116.);
            self.u.text(&l.title, cx + 14., cy + 154., 23., if on { Hud::TEAL } else { Hud::CREAM }, 0., 1);
            let ty: f32 = cy + 178.;
            if !l.like.is_empty() { self.u.text(&l.like, cx + 14., ty, 15., Hud::GOLD, 0., 0); } else { self.u.text(&s!("Default"), cx + 14., ty, 15.,
                Hud::GOLD, 0., 0); }
            self.u.wrap(&l.about, cx + 14., ty + 26., cw - 26., 16., Hud::DIM, 0);
            if o && self.click.get() {
                self.lands_new.set(i);
                self.click.set(false);
                self.g.sound.ui(&s!("click"), 0.4, 1.);
            }
        }
        self.creative_new.set(self.choice(&s!("Mode"), &arr![s!("Survival"), s!("Creative")], if self.creative_new.get() { 1 } else { 0 }, x + 50., y + 560.,
            520.) == 1);
        self.settings.look(&self.g, x + 610., y + 560., 520.);
        self.u.text(&(if self.creative_new.get() { s!("Every block for free, flying, no enemies.") } else { s!("Gather, craft, fight. Falling asleep moves your home.") }), x + 50., y + 624., 18., Hud::DIM, 0., 0);
        self.u.text(&s!("The planet never ends. The same seed and kind always give the same world."), x + 50., y + 650., 18., Hud::DIM, 0., 0);
        let n: Str = self.field.peek().trim();
        let ok: bool = !n.is_empty() && !Files::exists(&self.g.saves().resolve(&n));
        if !ok && !n.is_empty() {
            self.u.text(&s!("There is already a world with this name."), x + 50., y + 680., 18., Hud::RED, 0., 0);
        }
        if self.button(&s!("Next: your hero"), x + 50., y + h - 90., 260., 56., ok) {
            self.maker.begin();
            self.screen.set(Menu::HERO);
            self.focus.set(-1);
            return;
        }
        if self.button(&s!("Back"), x + w - 310., y + h - 90., 260., 56., true) { self.screen.set(Menu::MAIN); }
    }
    /// Opens the world that was described on the last page.
    pub fn create(&self) {
        let seed: i32 = if self.seed_field.peek().is_blank() { Random::fresh().next_int() } else { Menu::parse(&self.seed_field.peek().trim()) };
        self.g.open_5(&self.field.peek().trim(), seed, Lands::values()[self.lands_new.get()], self.creative_new.get(), false);
    }
    /// A little painted view for each kind of world.
    pub fn scenery(&self, l: Lands, x: f32, y: f32, w: f32, h: f32) {
        let c: Arr<i32> = match l {
            Lands::WILD => {
                arr![0xff4a90c8_u32 as i32, 0xffbfe0e8_u32 as i32, 0xff7a8ea6_u32 as i32, 0xff5f9a58_u32 as i32, 0xff3f7a44_u32 as i32]
            }
            Lands::GREEN => {
                arr![0xff4f9ede_u32 as i32, 0xffd4ecf4_u32 as i32, 0xff8fb0c0_u32 as i32, 0xff8cc25a_u32 as i32, 0xff5fa040_u32 as i32]
            }
            Lands::NORTH => {
                arr![0xff7288a4_u32 as i32, 0xffcfdbe6_u32 as i32, 0xffe8f0f8_u32 as i32, 0xff5a7a6e_u32 as i32, 0xff2f5048_u32 as i32]
            }
            Lands::CRYSTAL => {
                arr![0xff4a3c96_u32 as i32, 0xfff0a8c8_u32 as i32, 0xff8a78d0_u32 as i32, 0xff3f9a94_u32 as i32, 0xff2c6a78_u32 as i32]
            }
            Lands::RIVERS => {
                arr![0xffc09a5a_u32 as i32, 0xfff4e2b0_u32 as i32, 0xff8a9a7a_u32 as i32, 0xff5c7a3c_u32 as i32, 0xff3c5a30_u32 as i32]
            }
            _ => unreachable!(),
        };
        self.u.gradient(x, y, w, h, 10., c[0], c[1]);
        self.u.clip(x, y, w, h);
        let n: i32 = 64;
        for layer in 0_i32..3 {
            for i in 0_i32..n {
                let t: f64 = i as f64 / n as f64;
                let a: f64 = l.ordinal() as f64 * 7.3 + layer as f64 * 3.1;
                let ridge: f64 = (t * (if l == Lands::NORTH || l == Lands::CRYSTAL { 9 } else { 5 }) as f64 + a).sin().abs() * 0.6 + (t * 21.
                    + a * 2.).sin().abs() * 0.22;
                let soft: f64 = (t * 4.2 + a).sin() * 0.5 + 0.5;
                let v: f64 = if layer == 0 {
                    if l == Lands::GREEN { 0.30 + 0.22 * ridge } else if l == Lands::RIVERS { 0.34 + 0.10 * soft } else { 0.34 + 0.44 * ridge }
                } else if layer == 1 {
                    0.26 + 0.14 * soft + (if l == Lands::NORTH || l == Lands::RIVERS { 0.05 * (t * 90.).sin().abs() } else { 0. })
                } else { 0.10 + 0.13 * ((t * 3.1 + a).sin() * 0.5 + 0.5) };
                let hh: f32 = (h as f64 * v) as f32;
                self.u.rect(x + w * i as f32 / n as f32, y + h - hh, w / n as f32 + 1., hh + 4., 0., c[2 + layer]);
            }
        }
        if l == Lands::CRYSTAL || l == Lands::WILD {
            for i in 0..3 {
                let ix: f32 = x + w * (0.22 + i as f32 * 0.27);
                let iy: f32 = y + h * (0.26 + (i & 1) as f32 * 0.12);
                let r: f32 = (15 - i * 2) as f32;
                for k in 0..7 {
                    let q: f32 = r * (1. - k as f32 / 7.);
                    self.u.rect(ix - q, iy + (k * 3) as f32, q * 2., 3.4, 1., 0xff6a5c72_u32 as i32);
                }
                self.u.rect(ix - r, iy - 3., r * 2., 5., 2.5, 0xff7ac070_u32 as i32);
            }
        }
        if l == Lands::RIVERS {
            for i in 0..26 {
                let t: f32 = i as f32 / 26.;
                self.u.rect(x + w * (0.42 + 0.16 * ((t * 5.) as f64).sin() as f32) - 3. - t * 9., y + h * (0.70 + 0.30 * t), 7. + t * 18., h * 0.02 + 1.6, 1.,
                    0xff9cd0dc_u32 as i32);
            }
        }
        self.u.no_clip();
    }
    pub fn parse(s: &Str) -> i32 {
        {
            let end = attempt(|| -> Flow<i32> {
                return Flow::Return(parse_int(s));
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => unreachable!(),
                Ok(Flow::Return(v)) => { return v; }
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Only(ExKind::NumberFormat)) => { return s.hash_code(); }
                Err(e) => e.throw(),
            }
        }
    }
    pub fn pause(&self, W: f32, H: f32) {
        let w: f32 = 460.;
        let h: f32 = 520.;
        let x: f32 = W / 2. - w / 2.;
        let y: f32 = H / 2. - h / 2.;
        self.frame(x, y, w, h, &s!("Paused"));
        let bx: f32 = x + 60.;
        let bw: f32 = w - 120.;
        let mut q: f32 = y + 100.;
        if self.button(&s!("Resume"), bx, q, bw, 56., true) {
            self.close();
            return;
        }
        q += 70.;
        if self.button(&s!("Options"), bx, q, bw, 56., true) {
            self.screen.set(Menu::OPTIONS);
            self.back.set(Menu::PAUSE);
        }
        q += 70.;
        if self.button(&s!("Guide"), bx, q, bw, 56., true) {
            self.guide(&Any::NULL);
            return;
        }
        q += 70.;
        if self.button(&s!("Save and leave"), bx, q, bw, 56., true) {
            self.g.save();
            self.to_title();
            return;
        }
        q += 70.;
        if self.button(&s!("Save and quit"), bx, q, bw, 56., true) {
            self.g.save();
            self.g.win.close();
        }
    }
    pub fn to_title(&self) {
        let s: i32 = if self.g.seed.get() == 0 { 1337 } else { self.g.seed.get() };
        self.g.open(&s!("title"), s, false, true);
        self.list();
        self.screen.set(Menu::MAIN);
        self.g.win.capture(false);
    }
    /// Shows a page the hero found.
    pub fn read(&self, title: &Str, text: &Str) {
        self.page_title.set(title.clone());
        self.page_text.set(text.clone());
        self.g.sound.ui(&s!("click"), 0.5, 0.7);
        self.open(Menu::READ, false);
    }
    pub fn page_2(&self, W: f32, H: f32) {
        let w: f32 = 760.;
        let h: f32 = rt::names::max(420., self.page_tall.get());
        let x: f32 = W / 2. - w / 2.;
        let y: f32 = H / 2. - h / 2.;
        self.u.shadow(x, y + 8., w, h, 18., 34., 0xb0000000_u32 as i32);
        self.u.panel(x, y, w, h, 12., 0xfff0e2bc_u32 as i32, 0xff8a6a3a_u32 as i32, 3.);
        self.u.panel(x + 14., y + 14., w - 28., h - 28., 6., 0, 0x608a6a3a, 1.4);
        self.u.text(&self.page_title.get(), W / 2., y + 74., 38., 0xff4a3418_u32 as i32, 0.5, 1);
        self.u.rect(W / 2. - 90., y + 92., 180., 2., 1., 0x808a6a3a_u32 as i32);
        let mut ty: f32 = y + 142.;
        for s in self.page_text.peek().split(&s!("\n")).iter() { ty = self.u.wrap(&s, x + 62., ty, w - 124., 23., 0xff4a3a24_u32 as i32, 0) + 20.; }
        self.page_tall.set(ty - y + 74.);
        if self.button(&s!("Close"), W / 2. - 100., y + h - 72., 200., 46., true) { self.close(); }
    }
    pub fn dead(&self, W: f32, H: f32) {
        if self.epitaph.peek().is_null() { self.epitaph.set(Epitaph::about(&Ref::NULL, &self.g.rnd)); }
        let t: Str = self.epitaph.get().title.clone();
        let s: Str = self.epitaph.get().line.clone();
        let y: f32 = H * 0.40;
        let big: f32 = min(92., 92. * (W - 160.) / rt::names::max(1., self.u.width(&t, 92., 1)));
        // dark in the middle and gone at the sides, so the words can be read on snow and on sand
        for i in 0..5 {
            self.u.panel(W * (0.10 + i as f32 * 0.035), y - 118. + (i * 5) as f32, W * (0.80 - i as f32 * 0.07), (236 - i * 10) as f32, 60., 0x2c0a0608, 0, 0.);
        }
        self.u.label(&t, W / 2., y, big, Hud::CREAM, 0.5, 1);
        self.u.label(&s, W / 2., y + 46., 27., Hud::GOLD, 0.5, 0);
        if !self.cause.peek().is_null() { self.u.label(&self.cause.get(), W / 2., y + 78., 18., Hud::CREAM, 0.5, 0); }
        if !self.g.creative.get() {
            self.u.label(&(if self.g.marks.graves.is_empty() { s!("You had nothing to lose, which is a kind of luck") } else { s!("Your things wait under a tombstone, marked on your map") }), W / 2., y + 104., 18., Hud::CREAM, 0.5, 0);
        }
        if self.button(&s!("Wake up at home"), W / 2. - 170., H * 0.56, 340., 60., true) {
            self.epitaph.set(Ref::NULL);
            self.g.respawn();
        }
    }
    pub fn chart(&self) -> Ref<Chart> {
        if self.chart.peek().is_null() { self.chart.set(Chart::new(&me(self))); }
        self.chart.get()
    }
    pub fn map(&self, W: f32, H: f32) { self.chart().draw(W, H); }
    /// Shows the map around a place at a given half width.
    pub fn look(&self, x: f64, z: f64, span: f64) { self.chart().look(x, z, span); }
    // ------------------------------------------------------------ options
    pub fn options_2(&self, W: f32, H: f32) {
        if self.settings.draw(W, H) {
            self.save_options();
            self.screen.set(if self.back.get() == Menu::PAUSE || self.g.state.get() == Game::PLAY { Menu::PAUSE } else { Menu::MAIN });
        }
    }
    /// Which speaker or headset the sound goes to, with the one it really goes to written below. Returns where the next row begins.
    pub fn sound_output(&self, x: f32, y: f32, w: f32) -> f32 {
        let label: Str = s!("Output device");
        if !self.g.sound.on.get() {
            self.u.text(&label, x, y + 24., 19., Hud::CREAM, 0., 0);
            self.u.text(&s!("No sound device was found at start"), x + w * 0.36, y + 24., 16., Hud::RED, 0., 0);
            return y + 69.;
        }
        let device: i64 = self.g.sound.device.get();
        let all = output::menu_devices(label.equals(&self.unrolled.get()));
        let wanted: String = output::wanted();
        let mut names: Vec<Str> = vec![s!("System Default")];
        for n in &all { names.push(self.fit(output::label(n), w * 0.64 - 46.)); }
        // -1 while the chosen one is missing, so that every line of the list, that one too, can be picked
        let sel: i32 = if output::fallen_back() { -1 } else if wanted.is_empty() { 0 } else { all.iter().position(|n| *n == wanted).map_or(-1, |i| i as i32 + 1) };
        let missing: Str = self.fit(&format!("{} (unavailable)", output::label(&wanted)), w * 0.64 - 46.);
        let n: i32 = self.list_7(&label, &Arr::from_vec(names), sel, &missing, x, y, w);
        if n != sel && n >= 0 && n as usize <= all.len() {
            let name: &str = if n == 0 { "" } else { &all[n as usize - 1] };
            if output::choose(device, name) { self.g.opt.audio_device.set(Str::from(name.to_string())); }
        }
        let playing: String = output::current(device);
        let (note, ink) = if output::failed() {
            ("That one cannot be opened. Playing on: ", Hud::RED)
        } else if output::fallen_back() {
            ("Not connected. Playing on: ", Hud::GOLD)
        } else if !output::can_switch() && !wanted.is_empty() && wanted != playing {
            ("Starts with the next launch. Playing on: ", Hud::GOLD)
        } else {
            ("Playing on: ", Hud::DIM)
        };
        self.u.text(&self.fit(&format!("{note}{}", output::label(&playing)), w), x, y + 54., 16., ink, 0., 0);
        y + 69.
    }
    /// A text cut short, with dots, to a width at the size of a list.
    fn fit(&self, s: &str, w: f32) -> Str {
        let mut t: Str = Str::from(s.to_string());
        let mut n: usize = s.chars().count();
        while n > 1 && self.u.width(&t, 16., 0) > w {
            n -= 1;
            t = Str::from(format!("{}...", s.chars().take(n).collect::<String>().trim_end()));
        }
        t
    }
    /// Changes the size of everything on screen, but only when the slider is let go, so it does not run away from the pointer.
    pub fn interface_size(&self, label: &Str, x: f32, y: f32, w: f32) {
        let o: Ref<Options> = self.g.opt.clone();
        let ui: f32 = self.slider(label, o.ui_scale.get(), 0.7, 1.3, &s!("%.2f"), x, y, w);
        if !self.g.win.mouse(0) || ((ui - o.ui_scale.get()).abs() as f64) < 0.001 {
            o.ui_scale.set(if self.pending_ui.get() > 0. { self.pending_ui.get() } else { o.ui_scale.get() });
            self.pending_ui.set(0.);
        } else { self.pending_ui.set(ui); }
    }
    /// Opens the guide: at a voxel (Integer), at a kind of creature, or where it was left (null).
    pub fn guide(&self, about: &Any) {
        let mut v: i32 = Default::default();
        if about.bind_to(&mut v) { self.guide.at(v); } else {
            let mut k: actor::Kind = Default::default();
            if about.bind_to(&mut k) { self.guide.at_1(k); }
        }
        self.from.set(self.screen.get());
        if self.screen.get() == Menu::NONE { self.open(Menu::GUIDE, false); } else {
            self.empty();
            self.screen.set(Menu::GUIDE);
        }
        self.scroll.set(0.);
    }
    /// For tests and pictures.
    pub fn chapter(&self, c: i32) { self.guide.show(c); }
    /// The page of graphics stands at the side.
    pub fn beside(&self) -> bool { self.settings.aside() }
    pub fn options(&self, tab: i32) {
        self.settings.tab.set(tab);
        self.open(Menu::OPTIONS, false);
        self.back.set(Menu::PAUSE);
    }
    pub fn leave_guide(&self) {
        self.focus.set(-1);
        self.screen.set(if self.from.get() == Menu::GUIDE { Menu::NONE } else { self.from.get() });
        if self.screen.get() == Menu::NONE {
            self.screen.set(Menu::PAUSE);
            self.close();
        } else if self.screen.get() == Menu::OPTIONS { self.save_options(); }
    }
    pub fn unfocus(&self) { self.focus.set(-1); }
    // ------------------------------------------------------------ bag, crafting and forge
    pub fn bag(&self, x: f32, y: f32, S: f32, gap: f32) {
        let b: Ref<Bag> = self.g.player.peek().bag.clone();
        for i in 0..36 {
            let r: i32 = if i < 9 { 3 } else { i / 9 - 1 };
            let c: i32 = i % 9;
            let px: f32 = x + c as f32 * (S + gap);
            let py: f32 = y + r as f32 * (S + gap) + (if r == 3 { 12 } else { 0 }) as f32;
            self.cell(&b, i, px, py, S, i < 9 && i == self.g.player.peek().slot.get());
        }
    }
    /// One slot that can be clicked: left takes or puts a stack, right splits, shift moves it across.
    pub fn cell(&self, b: &Ref<Bag>, i: i32, x: f32, y: f32, S: f32, mark: bool) {
        if *b == self.g.player.peek().bag { self.spot(&cat!("Slot ", i), x + S / 2., y + S / 2.); }
        let o: bool = self.over(x, y, S, S);
        self.g.hud.slot(x, y, S, &b.s[i].clone(), o || mark);
        let mut q: Ref<items::Stack> = b.s[i].clone();
        if !o { return; }
        if !q.is_null() {
            self.tip.set(q.name());
            self.tip2.set(Menu::about(&q));
            self.tip_q.set(Rarity::of_stack(&q));
        }
        let out: bool = !self.furnace.peek().is_null() && *b == self.other.get() && i == 2;
        if self.click.get() {
            self.click.set(false);
            b.changes.add(1);
            self.g.sound.ui(&s!("click"), 0.3, 1.1);
            if self.shift.get() && !q.is_null() {
                let to: Ref<Bag> = if self.other.peek().is_null() { Ref::NULL } else if *b == self.other.get() { self.g.player.peek().bag.clone() } else { self.other.get() };
                if to.is_null() && !q.wear.peek().is_null() && self.screen.get() == Menu::CRAFT { self.g.player.peek().put_on(i); } else if to.is_null()
                    && !Trinket::of(q.id.get()).is_null() && self.screen.get() == Menu::CRAFT { self.g.player.peek().trinkets.wear(b,
                    i); } else if to.is_null() {
                    b.s.set(i, Ref::NULL);
                    {
                        let mut k: i32 = if i < 9 { 9 } else { 0 };
                        while k < (if i < 9 { 36 } else { 9 }) {
                            if b.s[k].is_null() {
                                b.s.set(k, q.clone());
                                q = Ref::NULL;
                                break;
                            }
                            k += 1;
                        }
                    }
                    if !q.is_null() { b.s.set(i, q.clone()); }
                } else if !self.furnace.peek().is_null() && *b != self.other.get() {
                    let k: i32 = if Items::fuel(q.id.get()) > 0 && Items::smelt(q.id.get()) == 0 || !self.other.peek().s[0].is_null()
                        && !self.other.peek().s[0].same(&q) && Items::fuel(q.id.get()) > 0 { 1 } else if Items::smelt(q.id.get()) != 0
                        && q.tool.peek().is_null() && q.wear.peek().is_null() { 0 } else { -1 };
                    if k >= 0 {
                        if self.other.peek().s[k].is_null() {
                            self.other.peek().s.set(k, q.clone());
                            b.s.set(i, Ref::NULL);
                        } else if self.other.peek().s[k].same(&q) {
                            let n: i32 = min(q.n.get(), q.max() - self.other.peek().s[k].n.get());
                            self.other.peek().s[k].n.add(n);
                            q.n.sub(n);
                            if q.n.get() == 0 { b.s.set(i, Ref::NULL); }
                        }
                    }
                } else {
                    q.n.set(to.add(&q));
                    if q.n.get() <= 0 { b.s.set(i, Ref::NULL); }
                }
                return;
            }
            if out && !self.hand.peek().is_null() {
                if !q.is_null() && self.hand.peek().same(&q) && self.hand.peek().n.get() + q.n.get() <= q.max() {
                    self.hand.peek().n.add(q.n.get());
                    b.s.set(i, Ref::NULL);
                }
                return;
            }
            if !self.hand.peek().is_null() && !q.is_null() && self.hand.peek().same(&q) {
                let n: i32 = min(self.hand.peek().n.get(), q.max() - q.n.get());
                q.n.add(n);
                self.hand.peek().n.sub(n);
                if self.hand.peek().n.get() == 0 { self.hand.set(Ref::NULL); }
            } else {
                b.s.set(i, self.hand.get());
                self.hand.set(q.clone());
            }
        }
        if self.right.get() {
            self.right.set(false);
            b.changes.add(1);
            if self.hand.peek().is_null() && !q.is_null() {
                let n: i32 = (q.n.get() + 1) / 2;
                if !q.tool.peek().is_null() || !q.wear.peek().is_null() {
                    self.hand.set(q.clone());
                    b.s.set(i, Ref::NULL);
                } else {
                    self.hand.set(q.copy(n));
                    q.n.sub(n);
                    if q.n.get() == 0 { b.s.set(i, Ref::NULL); }
                }
            } else if !self.hand.peek().is_null() && !out && self.hand.peek().tool.peek().is_null() && self.hand.peek().wear.peek().is_null() && (q.is_null()
                || q.same(self.hand.peek()) && q.n.get() < q.max()) {
                if q.is_null() { b.s.set(i, self.hand.peek().copy(1)); } else { q.n.add(1); }
                if self.hand.peek().n.dec() - 1 == 0 { self.hand.set(Ref::NULL); }
            }
        }
    }
    /// Is the info box showing this item? For the tests.
    pub fn tip_for(&self, q: &Ref<items::Stack>) -> bool { !self.tip.peek().is_null() && self.tip.peek().equals(&q.name()) }
    /// What the info box says about an item.
    pub fn about(q: &Ref<items::Stack>) -> Str {
        let mut on: Str = Charm::list(&Charm::of(q));
        if !on.is_empty() { on = cat!("Enchanted: ", on, ". "); }
        if !q.wear.peek().is_null() { return cat!(on, Menu::about_1(q.wear.peek())); }
        if q.tool.peek().is_null() {
            let s: Str = Items::st().DEF[q.id.get()].clone().about.clone();
            return if s.is_empty() { Str::NULL } else { s.clone() };
        }
        let t: Ref<items::Tool> = q.tool.get();
        let mut s: Str = on.clone();
        if t.power.get() != Power::NONE { s = cat!(s, cat!(t.power.get().title, ": ", t.power.get().about, ". ")); }
        if t.power2.get() != Power::NONE { s = cat!(s, cat!(t.power2.get().title, ": ", t.power2.get().about, ". ")); }
        cat!(s, Menu::about_tool(&t), ". ", if t.has(Power::LASTING) { s!("Never breaks") } else { cat!("Uses left: ", t.uses() - t.used.get()) })
    }
    pub fn about_1(w: &Ref<Wear>) -> Str {
        let k: Ref<materials::Guard> = w.guard();
        cat!(if w.boon.get() == wear::Boon::NONE { s!("") } else { cat!(w.boon.get().title, ": ", w.boon.get().about, ". ") },
            say!(&s!("Worn on: %s. Keeps out %.0f%% of blows. "), w.slot.get().label.to_lower_case(), w.armor() * 100.), "Good: ", k.good, ". Bad: ", k.bad,
            ". Uses left: ", w.uses() - w.used.get())
    }
    pub fn about_tool(t: &Ref<items::Tool>) -> Str {
        let w: Ref<Weapon> = t.weapon.clone();
        let mut s: Str = if t.type_.get().gun() {
            say!(&s!("%.0f damage%s, %d rounds"), w.damage.get(), if w.gun.peek().pellets.get() > 1 { cat!(" x ",
                w.gun.peek().pellets.get()) } else { s!("") }, w.gun.peek().magazine.get())
        } else {
            say!(&s!("%.0f damage, %s"), w.damage.get(), if w.speed.get() > 1.12 { Any::of(s!("very quick")) } else if w.speed.get() > 1. { Any::of(s!("quick")) } else { Any::of(if w.speed.get() > 0.93 { s!("steady") } else { s!("slow") }) })
        };
        if t.type_.get().digs() { s = cat!(s, say!(&s!(", digs %.1f x"), t.dig_speed())); }
        if t.gem.get() > 0 {
            s = cat!(s, cat!(". ", Items::st().GEMS[t.gem.get()].clone().title, ": ", Items::st().GEMS[t.gem.get()].clone().about));
        }
        if !t.type_.get().gun() || t.head.get() > 0 {
            s = cat!(s, cat!(". Good: ", Items::st().HEADS[t.head.get()].clone().good, ". Bad: ", Items::st().HEADS[t.head.get()].clone().bad));
        }
        s
    }
    /// Before crafting: which chests lend something.
    pub fn lend(&self) {
        let b: Ref<Bag> = self.g.player.peek().bag.clone();
        b.near.set(if self.g.opt.nearby.get() && !self.g.creative.get() && self.screen.get() == Menu::CRAFT { self.g.ease.chests() } else { List::new() });
    }
    pub fn craft(&self, W: f32, H: f32) {
        let wide: bool = (self.tab.get() == 1 || self.tab.get() == 3 || self.tab.get() == 4) && (self.bench.get() || self.g.creative.get());
        let w: f32 = min((if wide { 1760 } else { 1420 }) as f32, W - 40.);
        let h: f32 = 880.;
        let x: f32 = W / 2. - w / 2.;
        let y: f32 = H / 2. - h / 2. + 24.;
        self.frame(x, y, w, h, &Str::NULL);
        self.journal.tabs(W, y - 58.);
        let tabs: Arr<i32> = if self.g.creative.get() { arr![0, 1, 3, 4, 2] } else { arr![0, 1, 3, 4] };
        if self.g.creative.get() && self.anim.get() < 0.05 && !self.bench.get() { self.tab.set(2); }
        let S: f32 = 62.;
        let gap: f32 = 7.;
        let bx: f32 = x + 40.;
        let by: f32 = y + h - 4. * (S + gap) - 50.;
        self.u.label(&s!("Bag"), bx, y + 58., 32., Hud::CREAM, 0., 1);
        self.u.panel(bx + 86., y + 30., 214., 40., 10., Hud::INK, 0x90deb46b_u32 as i32, 1.);
        self.u.icon(self.g.gear.icon(&items::Stack::new_2(Items::PESO, rt::names::max(1, self.g.player.peek().bag.purse.get()))), bx + 93., y + 34., 32., -1);
        self.u.text(&Peso::say(self.g.player.peek().bag.purse.get()), bx + 132., y + 56., 17., Hud::GOLD, 0., 0);
        if self.button(&s!("Sort"), bx + 9. * (S + gap) - gap - 110., y + 30., 110., 40., true) {
            self.g.player.peek().bag.sort(9);
            self.g.sound.ui(&s!("cloth"), 0.4, 1.2);
        }
        let close: List<Ref<Bag>> = self.g.ease.chests();
        if !close.is_empty() && self.button(&s!("Stow in chests"), bx + 9. * (S + gap) - gap - 290., y + 30., 170., 40.,
            true) { self.stowed(Ease::stow(&self.g.player.peek().bag, &close)); }
        self.bag(bx, by, S, gap);
        let left: f32 = 9. * (S + gap) + 70.;
        let rx: f32 = x + left;
        let rw: f32 = w - left - 40.;
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        self.u.text(&cat!("Hearts ", (a.hp() / 2.).ceil() as i32, " of ", (a.max() / 2.) as i32, "     Day ", self.g.day.get(), "     Defeated ",
            self.total()), bx, y + 100., 19., Hud::DIM, 0., 0);
        let top: f32 = y + 118.;
        let tall: f32 = by - top - 22.;
        let px: f32 = bx + 326.;
        let pw: f32 = 9. * (S + gap) - gap - 326.;
        self.doll(bx, top, 240., tall);
        self.worn(bx + 252., top, S, (tall - 6. * S) / 5.);
        self.trinkets(bx + 6., top + 40., 54., 8.);
        self.u.panel(px, top, pw, tall, 14., 0xa0101619_u32 as i32, 0x40d9b468, 1.2);
        let held: Ref<items::Stack> = self.g.player.peek().held();
        if !held.is_null() && !held.tool.peek().is_null() {
            let t: Ref<items::Tool> = held.tool.get();
            self.g.hud.item(&held, px + pw / 2. - 52., top + 8., 104., 0xffffffff_u32 as i32);
            let mut yy: f32 = self.u.wrap(&t.name.get(), px + 16., top + 134., pw - 32., 21.,
                if Rarity::of_stack(&held) == Rarity::COMMON { Hud::CREAM } else { Rarity::of_stack(&held).argb() }, 1);
            yy = self.u.wrap(&Menu::about_tool(&t), px + 16., yy + 6., pw - 32., 15., Hud::DIM, 0) + 4.;
            let n: i32 = t.weapon.kind.get().styles.len();
            for i in 0..n {
                let s: Ref<Style> = Style::get(&t.weapon.kind.get().styles[i]);
                let on: bool = i == t.weapon.style.get();
                if self.button2(&s.name, px + 14. + i as f32 * (pw - 28.) / n as f32, top + tall - 88., (pw - 28.) / n as f32 - 6., 32., on) {
                    t.weapon.style.set(i);
                    self.g.style(&s);
                }
                if on { self.u.wrap(&s.about, px + 16., top + tall - 36., pw - 32., 14., Hud::GOLD, 0); }
            }
        } else {
            self.u.wrap(&s!("Hold a weapon to see its fighting styles. [Extra]-click clothes to put them on. Right-click splits a stack."), px + 16., top
                + 34., pw - 32., 17., Hud::DIM, 0);
        }
        for i in 0..tabs.len() {
            if self.button2(&Menu::st().TABS[tabs[i]].clone(), rx + (i * 150) as f32, y + 28., 140., 44., self.tab.get() == tabs[i]) {
                self.tab.set(tabs[i]);
                self.scroll.set(0.);
            }
        }
        if !self.bench.get() && !self.g.creative.get() && self.tab.get() == 0 { self.u.text(&s!("[Use>] a workbench for everything else"), rx, y + h - 22.,
            15., Hud::DIM, 0., 0); }
        if (self.tab.get() == 1 || self.tab.get() == 3 || self.tab.get() == 4) && !self.bench.get() && !self.g.creative.get() {
            self.u.wrap(&(if self.tab.get() == 4 { s!("Upgrading needs an anvil or a workbench. Every smith has an anvil. Make a workbench") } else { s!("Forging needs a workbench. Make one from 4 planks, place it and [use>] it.") }), rx, y + 140., rw, 22., Hud::CREAM, 0);
            return;
        }
        if self.tab.get() == 1 { self.forge(rx, y + 92., rw, h - 130.); } else if self.tab.get() == 3 { self.armory(rx, y + 92., rw,
            h - 130.); } else if self.tab.get() == 4 { self.upgrade(rx, y + 92., rw, h - 130.); } else if self.tab.get() == 2 { self.palette(rx, y + 92., rw,
            h - 130.); } else { self.recipes(rx, y + 92., rw, h - 130.); }
    }
    /// Opens the forge with these parts chosen.
    pub fn show(&self, head: i32, handle: i32, gem: i32) {
        self.tab.set(1);
        self.f_head.set(head);
        self.f_handle.set(handle);
        self.f_gem.set(gem);
    }
    /// Opens the armor bench with these choices.
    pub fn show_3(&self, k: wear::Slot, made: i32, dye: i32) {
        self.tab.set(3);
        self.f_slot.set(k.ordinal());
        self.f_made.set(made);
        self.f_dye.set(dye);
    }
    /// Better materials and a lucky smith make better pieces.
    pub fn forge_luck(&self, item: i32) -> f64 {
        self.g.player.peek().luck() + self.g.player.peek().perks.of(perk::Bonus::FORGE) + Rarity::of_1(item).ordinal() as f64 * 0.3
    }
    pub fn forged(&self, k: &Ref<items::Stack>) {
        let q: Rarity = Rarity::of_stack(k);
        self.g.player.peek().growth.gain(Growth::work(q));
        if q.ordinal() > 1 {
            self.g.hud.banner(&k.name(), &cat!(q.label, " work"));
            self.g.sound.ui(&s!("goal"), 0.5, 1.1);
        } else { self.g.toast(&cat!("Forged ", k.name())); }
    }
    /// How likely each rarity is, with a picture of each when a piece of armor is given.
    pub fn odds(&self, x: f32, mut y: f32, w: f32, luck: f64, like: &Ref<Wear>) {
        self.u.text(&s!("Quality"), x, y + 14., 16., Hud::GOLD, 0., 0);
        y += 24.;
        for q in Rarity::values().iter() {
            self.u.text(&q.label, x, y + 14., 16., q.argb(), 0., 0);
            self.u.text(&say!(&(if q.chance(luck) < 0.1 { s!("%.1f%%") } else { s!("%.0f%%") }), q.chance(luck) * 100.), x + w - 8., y + 14., 16., q.argb(),
                1., 0);
            y += 22.;
        }
    }
    /// Three places for trinkets, beside the hero.
    pub fn trinkets(&self, x: f32, y: f32, S: f32, gap: f32) {
        let t: Ref<trinket::Set> = self.g.player.peek().trinkets.clone();
        for i in 0..Trinket::WORN {
            let py: f32 = y + i as f32 * (S + gap);
            let o: bool = self.over(x, py, S, S);
            let fits: bool = !self.hand.peek().is_null() && !Trinket::of(self.hand.peek().id.get()).is_null()
                && (!t.has(Trinket::of(self.hand.peek().id.get())) || !t.s[i].is_null() && t.s[i].id.get() == self.hand.peek().id.get());
            let q: Ref<items::Stack> = t.s[i].clone();
            self.g.hud.slot(x, py, S, &q, o || fits);
            if q.is_null() { self.u.text(&s!("Trinket"), x + S / 2., py + S / 2. + 5., 13., Hud::DIM, 0.5,
                0); } else if q.id.get() == Trinket::VOW_RING.item.get() && t.vow() > 0. { self.u.label(&cat!(t.vow().ceil() as i32, " s"), x + S / 2., py
                + S - 4., 14., Hud::CREAM, 0.5, 0); }
            if !o { continue; }
            if !q.is_null() {
                self.tip.set(q.name());
                self.tip2.set(cat!(Menu::about(&q), " ", Trinket::of(q.id.get()).tale));
                self.tip_q.set(Rarity::of_stack(&q));
            } else {
                self.tip.set(s!("Trinket"));
                self.tip2.set(s!("Rings, crowns and other old things with a will of their own. Great creatures keep them, and vaults"));
            }
            if self.click.get() {
                self.click.set(false);
                if fits {
                    t.s.set(i, self.hand.get());
                    self.hand.set(q.clone());
                    t.put(Trinket::of(t.s[i].id.get()));
                } else if self.hand.peek().is_null() && !q.is_null() {
                    if !self.shift.get() {
                        self.hand.set(q.clone());
                        t.s.set(i, Ref::NULL);
                    } else if self.g.player.peek().bag.add(&q) == 0 { t.s.set(i, Ref::NULL); }
                    t.changed();
                    self.g.sound.ui(&s!("click"), 0.3, 1.1);
                } else if !self.hand.peek().is_null() { self.g.sound.ui(&s!("nope"), 0.5, 1.); }
            }
        }
    }
    /// What is worn, one slot for each place on the body.
    pub fn worn(&self, x: f32, y: f32, S: f32, gap: f32) {
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        for k in wear::Slot::values().iter() {
            let i: i32 = k.ordinal();
            let py: f32 = y + i as f32 * (S + gap);
            let o: bool = self.over(x, py, S, S);
            let fits: bool = !self.hand.peek().is_null() && !self.hand.peek().wear.peek().is_null() && self.hand.peek().wear.peek().slot.get() == k;
            let q: Ref<items::Stack> = if a.worn[i].is_null() { Ref::NULL } else { items::Stack::new_1(&a.worn[i]) };
            self.g.hud.slot(x, py, S, &q, o || fits);
            if q.is_null() { self.u.text(&k.label, x + S / 2., py + S / 2. + 5., 14., Hud::DIM, 0.5, 0); }
            if !o { continue; }
            if !q.is_null() {
                self.tip.set(q.name());
                self.tip2.set(Menu::about(&q));
                self.tip_q.set(Rarity::of_stack(&q));
            } else {
                self.tip.set(k.label.clone());
                self.tip2.set(s!("Nothing worn here"));
            }
            if self.click.get() {
                self.click.set(false);
                if fits {
                    let put: Ref<items::Stack> = self.hand.get();
                    self.hand.set(q.clone());
                    a.worn.set(i, put.wear.get());
                    self.g.player.peek().dressed();
                } else if self.hand.peek().is_null() && !q.is_null() {
                    if !self.shift.get() {
                        self.hand.set(q.clone());
                        a.worn.set(i, Ref::NULL);
                        self.g.player.peek().dressed();
                    } else if self.g.player.peek().bag.add(&q) == 0 {
                        a.worn.set(i, Ref::NULL);
                        self.g.player.peek().dressed();
                    }
                } else if !self.hand.peek().is_null() { self.g.sound.ui(&s!("nope"), 0.5, 1.); }
            }
        }
    }
    /// Moves the picture towards a part of the body.
    pub fn aim(&self, tall: f64, mid: f64) {
        self.want_tall.set(tall as f32);
        self.want_mid.set(mid as f32);
        self.wheel.set(1.);
    }
    pub fn portrait(&self, dt: f64) {
        if self.doll_on.dec() <= 0 || self.doll_w.get() < 8 || self.sitter.peek().is_null() { return; }
        let a: Ref<Actor> = self.sitter.get();
        if a != self.g.player.peek().a {
            let mut q: Ref<Mob> = Default::default();
            let scaly: bool = a.bind_to(&mut q) && q.lizard() >= 0;
            self.g.R.portrait(self.doll_w.get(), self.doll_h.get(), if scaly { 0.86 } else { 0.60 },
                if scaly { Lizard::TALL * a.scale() - 0.30 } else { a.face_y() }, &{
                let a = a.clone();
                fun!(move || { a.portrait(dt, -0.22, 0., 0.); })
            });
            return;
        }
        let e: f32 = min(1., dt * 5.) as f32;
        let k: f32 = (a.face_y() / 1.583) as f32;
        a.still.set(self.screen.get() == Menu::HERO);
        self.view_tall.add((self.want_tall.get() * self.wheel.get() - self.view_tall.get()) * e);
        self.view_mid.add((0.98 + (self.want_mid.get() - 0.98) * min(1., (2.3 - self.want_tall.get() * self.wheel.get()) / rt::names::max(0.05,
            2.3 - self.want_tall.get())) - self.view_mid.get()) * e);
        self.g.R.portrait(self.doll_w.get(), self.doll_h.get(), (self.view_tall.get() * rt::names::max(1., k)) as f64, (self.view_mid.get() * k) as f64, &{
            let a = a.clone();
            let this = me(self);
            fun!(move || { a.portrait(dt, this.doll_yaw.get() as f64, this.doll_lx.get() as f64, this.doll_ly.get() as f64); })
        });
    }
    pub fn picture(&self, a: &Ref<Actor>, x: f32, y: f32, w: f32, h: f32) {
        self.sitter.set(a.clone());
        self.doll_w.set((w * self.u.scale()) as i32);
        self.doll_h.set((h * self.u.scale()) as i32);
        self.doll_on.set(3);
        if self.u.portrait.get() != 0 { self.u.portrait(x, y, w, h, 0xffffffff_u32 as i32); }
    }
    /// The hero as they look now; drag to turn them, scroll to come closer. They look at the pointer.
    pub fn doll(&self, x: f32, y: f32, w: f32, h: f32) {
        self.figure(x, y, w, h);
        self.u.text(&say!(&s!("Armor %.0f%%"), self.g.player.peek().armor() * 100.), x + 14., y + 24., 16., Hud::CREAM, 0., 0);
    }
    /// Steps closer to the face, or back.
    pub fn near(&self, v: bool) {
        self.close.set(v);
        self.doll_yaw.set(if v { 0. } else { 0.35 });
        if v { self.aim(0.62, 1.57); } else { self.aim(2.22, 0.98); }
    }
    pub fn figure(&self, x: f32, y: f32, w: f32, h: f32) {
        self.u.panel(x, y, w, h, 14., 0xa0101619_u32 as i32, 0x40d9b468, 1.2);
        self.u.gradient(x + 2., y + 2., w - 4., h - 4., 12., 0x402a4a5a, 0x18d9b468);
        self.doll_at.set(0, x);
        self.doll_at.set(1, y);
        self.doll_at.set(2, w);
        self.doll_at.set(3, h);
        let in_: bool = self.over(x, y, w, h);
        if in_ && self.g.win.mouse(0) { self.doll_yaw.add((self.mx.get() - self.doll_x.get()) * 0.012); }
        if in_ && self.g.win.wheel.get() != 0. {
            if self.screen.get() == Menu::HERO {
                self.wheel.set(rt::names::max(0.62, min(2.22 / self.want_tall.get(),
                    self.wheel.get() * (if self.g.win.wheel.get() > 0. { 0.86 } else { 1.16 }))));
            } else {
                let y0: f32 = self.doll_yaw.get();
                self.near(self.g.win.wheel.get() > 0.);
                self.doll_yaw.set(y0);
            }
        }
        self.doll_x.set(self.mx.get());
        // the hero looks at the pointer itself, as if it hung an arm's length in front of them
        self.doll_lx.set(((self.mx.get() - x - w / 2.) as f64).atan2((if self.close.get() { h * 0.62 } else { h * 0.40 }) as f64) as f32);
        self.doll_ly.set(((self.my.get() - y - h * (if self.close.get() { 0.46 } else { 0.13 })) as f64).atan2((if self.close.get() { h * 0.75 } else { h * 0.60 }) as f64) as f32);
        self.picture(&self.g.player.peek().a, x, y, w, h);
        if in_ {
            self.u.text(&(if self.screen.get() == Menu::HERO { s!("Drag: turn    Scroll: closer or further") } else if self.close.get() { s!("Scroll: step back") } else { s!("Drag: turn    Scroll: closer") }), x + w / 2., y + h - 12., 14., Hud::DIM, 0.5, 0);
        }
    }
    /// A close picture of whoever is speaking.
    pub fn bust(&self, m: &Ref<Mob>, x: f32, y: f32, w: f32, h: f32) {
        self.u.panel(x, y, w, h, 18., 0xe0121a1f_u32 as i32, 0xa0d9b468_u32 as i32, 1.6);
        self.u.gradient(x + 3., y + 3., w - 6., h - 6., 15., 0x603a6a78, 0x30d9b468);
        self.picture(m.up_to::<Actor>(), x + 3., y + 3., w - 6., h - 6.);
    }
    pub fn total(&self) -> i32 {
        let mut n: i32 = 0;
        for k in actor::Kind::values().iter() {
            if k.foe() { n += self.g.kills[k.ordinal()]; }
        }
        n
    }
    /// One of the pages of a station.
    pub fn leaf(&self, s: &Str, x: f32, y: f32, w: f32, on: bool) -> bool {
        self.spot(s, x + w / 2., y + 21.);
        self.button2(s, x, y, w, 42., on)
    }
    pub fn button2(&self, s: &Str, x: f32, y: f32, w: f32, h: f32, on: bool) -> bool {
        let o: bool = self.over(x, y, w, h);
        if !(on && self.u.part(&s!("button on"), x, y, w, h, -1)) && !(o && self.u.part(&s!("button hover"), x, y, w, h, -1)) && !self.u.part(&s!("button"), x,
            y, w, h, if on || o { -1 } else { 0xffc8c8c8_u32 as i32 }) {
            self.u.panel(x, y, w, h, 10., if on { 0xf0305058_u32 as i32 } else if o { 0xd0263238_u32 as i32 } else { 0xb0182026_u32 as i32 },
                if on { Hud::TEAL } else { 0x60d9b468 }, if on { 2.2 } else { 1.2 });
        }
        self.u.text(s, x + w / 2., y + h / 2. + 7., 18., if on { Hud::TEAL } else { Hud::CREAM }, 0.5, 0);
        if o && self.click.get() {
            self.click.set(false);
            self.g.sound.ui(&s!("click"), 0.4, 1.);
            return true;
        }
        false
    }
    pub fn stowed(&self, n: i32) {
        self.g.sound.ui(&(if n > 0 { s!("cloth") } else { s!("nope") }), 0.5, 1.);
        self.g.toast(&(if n > 0 { cat!(n, if n == 1 { s!(" thing") } else { s!(" things") },
            " put away") } else { s!("The chests hold nothing of the same kind") }));
    }
    pub fn recipes(&self, x: f32, mut y: f32, w: f32, mut h: f32) {
        let b: Ref<Bag> = self.g.player.peek().bag.clone();
        self.find.set(self.edit(&s!(""), &self.find.get(), 43, x, y, 300., 24));
        if self.find.peek().is_empty() && self.focus.get() != 43 { self.u.text(&s!("Search"), x + 16., y + 31., 18., Hud::DIM, 0., 0); }
        if self.button2(&s!("Can make now"), x + 314., y + 3., 160., 42., self.ready.get()) { self.ready.set(!self.ready.get()); }
        if !b.near.peek().is_empty() {
            self.u.text(&cat!("With ", b.near.peek().size(), if b.near.peek().size() == 1 { s!(" chest") } else { s!(" chests") }, " nearby"), x + 492., y
                + 31., 17., Hud::GOLD, 0., 0);
        }
        y += 60.;
        h -= 60.;
        let like: Str = self.find.peek().trim().to_lower_case();
        let l: List<Ref<items::Recipe>> = List::new();
        let no: List<Ref<items::Recipe>> = List::new();
        for r in Items::st().RECIPES.iter() {
            if (!r.bench || self.bench.get() || self.g.creative.get()) && (like.is_empty()
                || Items::st().DEF[r.out].clone().name.to_lower_case().contains(&like)) { (if b.has(&r.in_, 1)
                || self.g.creative.get() { l.clone() } else { no.clone() }).add(r.clone()); }
        }
        let can: i32 = l.size();
        if !self.ready.get() { l.add_all(&no); }
        let S: f32 = 68.;
        let gap: f32 = 8.;
        let per: i32 = ((w + gap) / (S + gap)) as i32;
        let rows: i32 = (l.size() + per - 1) / per;
        let vh: f32 = h - 160.;
        self.scroll.set(rt::names::max(0., min(rt::names::max(0., rows as f32 * (S + gap) - vh), self.scroll.get() - self.g.win.wheel.get() as f32 * 70.)));
        let mut sel: Ref<items::Recipe> = Ref::NULL;
        self.u.clip(x - 4., y - 4., w + 8., vh + 8.);
        let in_: bool = self.over(x, y, w, vh);
        {
            let mut i: i32 = 0;
            while i < l.size() {
                'c1: {
                    let px: f32 = x + (i % per) as f32 * (S + gap);
                    let py: f32 = y + (i / per) as f32 * (S + gap) - self.scroll.get();
                    if py < y - S || py > y + vh { break 'c1; }
                    let r: Ref<items::Recipe> = l.get(i);
                    let o: bool = in_ && self.over(px, py, S, S);
                    let ok: bool = i < can;
                    self.u.panel(px, py, S, S, 11., if o { 0xe02c3a42_u32 as i32 } else if ok { 0xc01c2a30_u32 as i32 } else { 0x80141a1e_u32 as i32 },
                        if o { Hud::GOLD } else if ok { 0x905fdccb_u32 as i32 } else { 0x30d9b468 }, if o { 2.4 } else { 1.3 });
                    self.g.hud.item(&items::Stack::new_2(r.out, 1), px + 6., py + 6., S - 12., if ok { 0xffffffff_u32 as i32 } else { Menu::DULL });
                    if r.n > 1 {
                        self.u.label(&cat!(r.n), px + S - 6., py + S - 7., 18., if ok { Hud::CREAM } else { Hud::DIM }, 1., 0);
                    }
                    if o {
                        sel = r.clone();
                        if self.click.get() {
                            self.click.set(false);
                            self.make(&r, if self.shift.get() { 99 } else { 1 });
                        }
                    }
                }
                i += 1;
            }
        }
        self.u.no_clip();
        let py: f32 = y + vh + 14.;
        self.u.panel(x, py, w, 146., 14., 0xa0101619_u32 as i32, 0x40d9b468, 1.2);
        if sel.is_null() {
            self.u.text(&s!("Point at something to see what it needs. [Extra]-click makes as many as possible."), x + 20., py + 40., 18., Hud::DIM, 0., 0);
            return;
        }
        let d: Ref<items::Def> = Items::st().DEF[sel.out].clone();
        self.g.hud.item(&items::Stack::new_2(sel.out, 1), x + 14., py + 18., 110., 0xffffffff_u32 as i32);
        self.u.text(&cat!(d.name, if sel.n > 1 { cat!("  x", sel.n) } else { s!("") }), x + 140., py + 36., 24., Hud::CREAM, 0., 1);
        self.u.text(&d.about, x + 140., py + 60., 16., Hud::DIM, 0., 0);
        let mut ix: f32 = x + 140.;
        for q in sel.in_.iter() {
            let have: i32 = b.count(q[0]);
            let ok: bool = have >= q[1] || self.g.creative.get();
            self.u.icon(self.g.gear.icon_1(Items::show(q[0])), ix, py + 74., 46., 0xffffffff_u32 as i32);
            self.u.text(&Items::want(q[0]), ix + 52., py + 96., 16., if ok { Hud::CREAM } else { Hud::RED }, 0., 0);
            self.u.text(&cat!(min(have, 999), " / ", q[1]), ix + 52., py + 116., 16., if ok { Hud::GREEN } else { Hud::RED }, 0., 0);
            ix += rt::names::max(130., self.u.width(&Items::want(q[0]), 16., 0) + 80.);
        }
    }
    pub fn make(&self, r: &Ref<items::Recipe>, times: i32) {
        let mut n: i32 = 0;
        let b: Ref<Bag> = self.g.player.peek().bag.clone();
        while n < times && (self.g.creative.get() && n < 1 || b.has(&r.in_, 1)) && b.room(&items::Stack::new_2(r.out, 1)) {
            if !self.g.creative.get() {
                for q in r.in_.slice() { b.take(q[0], q[1]); }
            }
            let s: Ref<items::Stack> = items::Stack::new_2(r.out, r.n);
            s.n.set(b.add(&s));
            if s.n.get() > 0 {
                self.g.drop_(&s, self.g.player.peek().a.m.x(), self.g.player.peek().a.m.y() + 1., self.g.player.peek().a.m.z(), 0., 2., 0.);
            }
            n += 1;
        }
        if n > 0 && self.g.done.add(cat!("made ", r.out)) { self.g.player.peek().growth.gain(Growth::FIRST); }
        if n > 0 {
            self.g.player.peek().growth.deed(min(5, n) as f64);
            self.g.sound.ui(&s!("craft"), 0.5, 0.95 + self.g.rnd.next_double() * 0.1);
            if r.out == Blocks::BENCH { self.g.goal(&s!("bench")); }
        } else { self.g.sound.ui(&s!("nope"), 0.5, 1.); }
    }
    pub fn palette(&self, x: f32, mut y: f32, w: f32, mut h: f32) {
        // two lists: the things, and the perk cards, which are no things and are equipped where they lie
        self.spot(&s!("Items"), x + 60., y + 18.);
        self.spot(&s!("Perk cards"), x + 203., y + 18.);
        if self.button2(&s!("Items"), x, y, 120., 36., !self.cards.get()) && self.cards.get() {
            self.cards.set(false);
            self.scroll.set(0.);
        }
        if self.button2(&s!("Perk cards"), x + 128., y, 150., 36., self.cards.get()) && !self.cards.get() {
            self.cards.set(true);
            self.scroll.set(0.);
        }
        y += 48.;
        h -= 48.;
        if self.cards.get() {
            self.perk_cards(x, y, w, h);
            return;
        }
        let l: List<Ref<items::Stack>> = List::new();
        for i in 1..Items::TOOL {
            if !Items::st().DEF[i].is_null() { l.add(items::Stack::new_2(i, 1)); }
        }
        // the later spell books have item numbers of their own, between the two
        for i in Items::BOOK1..Blocks::LIB0 {
            if !Spell::of(i).is_null() && !Items::st().DEF[i].is_null() { l.add(items::Stack::new_2(i, 1)); }
        }
        for i in Blocks::LIB0..Items::COUNT {
            if !Items::st().DEF[i].is_null() { l.add(items::Stack::new_2(i, 1)); }
        }
        let S: f32 = 62.;
        let gap: f32 = 6.;
        let per: i32 = ((w + gap) / (S + gap)) as i32;
        let rows: i32 = (l.size() + per - 1) / per;
        self.scroll.set(rt::names::max(0., min(rt::names::max(0., rows as f32 * (S + gap) - h), self.scroll.get() - self.g.win.wheel.get() as f32 * 70.)));
        self.u.clip(x - 4., y - 4., w + 8., h + 8.);
        {
            let mut i: i32 = 0;
            while i < l.size() {
                'c2: {
                    let px: f32 = x + (i % per) as f32 * (S + gap);
                    let py: f32 = y + (i / per) as f32 * (S + gap) - self.scroll.get();
                    if py < y - S || py > y + h { break 'c2; }
                    let s: Ref<items::Stack> = l.get(i);
                    let o: bool = self.over(px, py, S, S) && self.over(x, y, w, h);
                    self.g.hud.slot(px, py, S, &s, o);
                    if o {
                        self.tip.set(s.name());
                        if self.click.get() {
                            self.click.set(false);
                            if !self.hand.peek().is_null() { self.hand.set(Ref::NULL); } else if self.shift.get() { self.g.player.peek().bag.add(&items::Stack::new_2(s.id.get(), Items::st().DEF[s.id.get()].max)); } else { self.hand.set(items::Stack::new_2(s.id.get(), Items::st().DEF[s.id.get()].max)); }
                        }
                    }
                }
                i += 1;
            }
        }
        self.u.no_clip();
    }
    /// Every perk card: a click equips it or raises its rank, a right-click takes a rank away.
    pub fn perk_cards(&self, x: f32, mut y: f32, w: f32, mut h: f32) {
        let k: Ref<Perks> = self.g.player.peek().perks.clone();
        self.u.text(&cat!(k.slots.size(), " / ", k.places(), " equipped"), x, y + 14., 17., Hud::GOLD, 0., 0);
        self.u.text(&s!("Click to equip or upgrade     Right-click to remove a rank"), x + w, y + 14., 15., Hud::DIM, 1., 0);
        y += 28.;
        h -= 28.;
        let gap: f32 = 9.;
        let cols: i32 = rt::names::max(1, ((w + gap) / (108. + gap)) as i32);
        let S: f32 = (w - gap * (cols - 1) as f32 - 10.) / cols as f32;
        let T: f32 = S * 1.08;
        let tall: f32 = ((Perk::st().ALL.len() + cols - 1) / cols) as f32 * (T + gap);
        self.scroll.set(rt::names::max(0., min(rt::names::max(0., tall - h), self.scroll.get() - self.g.win.wheel.get() as f32 * 90.)));
        self.u.clip(x - 4., y - 4., w + 8., h + 8.);
        let mut i: i32 = 0;
        let mut over: Perk = Perk::NULL;
        for c in Perk::st().ALL.iter() {
            let px: f32 = x + (i % cols) as f32 * (S + gap);
            let py: f32 = y + (i / cols) as f32 * (T + gap) - self.scroll.get();
            i += 1;
            if py < y - T || py > y + h { continue; }
            let o: bool = self.over(x, y, w, h) && self.over(px, py, S, T);
            self.deck.tile(c, rt::names::max(k.all(c), 1), px, py, S, T, o, k.has(c));
            if o { over = c; }
            // only the part inside the list takes clicks
            let top: f32 = rt::names::max(py, y);
            let height: f32 = min(py + T, y + h) - top;
            if height <= 0. { continue; }
            let get: bool = self.pressed(&cat!("Equip ", c.title), px, top, S, height);
            let remove: bool = self.second(&cat!("Remove ", c.title), px, top, S, height);
            if (get || remove) && k.catalogue(c, remove) { self.g.sound.ui(&s!("cloth"), 0.5, 1.2); }
        }
        self.u.no_clip();
        if tall > h { self.u.rect(x + w - 4., y + self.scroll.get() / tall * h, 4., h * h / tall, 2., 0x80d9b468_u32 as i32); }
        if !over.is_null() {
            self.tell(&over.title, &cat!(Deck::about(over, rt::names::max(k.all(over), 1)), if over.most.get() > 1 { cat!("  Up to ", over.most.get(),
                " copies.") } else { s!("") }), over.rarity.get());
        }
    }
    pub fn want(item: i32) -> i32 {
        if item == Blocks::P_OAK { Items::ANYPLANK } else if item == Blocks::COBBLE { Items::ANYSTONE } else { item }
    }
    pub fn cost(&self) -> Arr<Arr<i32>> {
        let t: items::Type = items::Type::values()[self.f_type.get()];
        let l: List<Arr<i32>> = List::new();
        let hd: Ref<materials::Head> = Items::st().HEADS[self.f_head.get()].clone();
        let hn: Ref<materials::Handle> = Items::st().HANDLES[self.f_handle.get()].clone();
        let nh: i32 = if t.kind.get().two.get() { 2 } else { 1 };
        if hd.item == hn.item { l.add(arr![Menu::want(hd.item), t.heads.get() + nh]); } else {
            l.add(arr![Menu::want(hd.item), t.heads.get()]);
            l.add(arr![Menu::want(hn.item), nh]);
        }
        if self.f_gem.get() > 0 {
            if Items::st().GEMS[self.f_gem.get()].item == hd.item { l.at(0).add(1, 1); } else { l.add(arr![Items::st().GEMS[self.f_gem.get()].item, 1]); }
        }
        if t.gun() {
            if hd.item != Items::IRON_BAR && hn.item != Items::IRON_BAR { l.add(arr![Items::IRON_BAR, 1]); }
            if self.f_head.get() == 5 { l.add(arr![Items::CORE, 1]); }
        }
        l.to_arr()
    }
    pub fn forge(&self, x: f32, y: f32, w: f32, h: f32) {
        let T: Arr<items::Type> = items::Type::values();
        let b: Ref<Bag> = self.g.player.peek().bag.clone();
        let gap: f32 = 6.;
        let S: f32 = min(56., (w + gap) / T.len() as f32 - gap);
        let d: f32 = S + gap;
        let y1: f32 = y + 26.;
        let y2: f32 = y1 + S + 34.;
        let y3: f32 = y2 + S + 34.;
        self.u.text(&s!("Shape"), x, y1 - 10., 18., Hud::GOLD, 0., 0);
        for i in 0..T.len() {
            let px: f32 = x + i as f32 * d;
            let o: bool = self.over(px, y1, S, S);
            let on: bool = i == self.f_type.get();
            self.u.panel(px, y1, S, S, 11., if on { 0xf0305058_u32 as i32 } else if o { 0xe02c3a42_u32 as i32 } else { 0xb0182026_u32 as i32 },
                if on { Hud::TEAL } else { 0x50d9b468 }, if on { 2.4 } else { 1.2 });
            self.u.icon(self.g.gear.icon(&items::Stack::new(&items::Tool::new(T[i], self.f_head.get(), self.f_handle.get(), self.f_gem.get()))), px + 3., y1
                + 3., S - 6., 0xffffffff_u32 as i32);
            if o {
                self.tip.set(T[i].label.clone());
                self.tip2.set(cat!("It ", Materials::hit(T[i]).verb, "."));
                if self.click.get() {
                    self.f_type.set(i);
                    self.click.set(false);
                    self.g.sound.ui(&s!("click"), 0.4, 1.);
                }
            }
        }
        self.u.text(&s!("Head"), x, y2 - 10., 18., Hud::GOLD, 0., 0);
        for i in 0..Items::st().HEADS.len() {
            if !Tree::last(i) {
                let m: Ref<materials::Head> = Items::st().HEADS[i].clone();
                self.f_head.set(self.part(m.item, &m.name, &cat!("Good: ", m.good, ". Bad: ", m.bad, ". ", Menu::found(m.item)), i, self.f_head.get(), x
                    + i as f32 * d, y2, S));
            }
        }
        self.u.text(&s!("Handle"), x, y3 - 10., 18., Hud::GOLD, 0., 0);
        for i in 0..Items::st().HANDLES.len() {
            let m: Ref<materials::Handle> = Items::st().HANDLES[i].clone();
            self.f_handle.set(self.part(m.item, &m.name, &cat!("Good: ", m.good, ". Bad: ", m.bad, ". ", Menu::found(m.item)), i, self.f_handle.get(), x
                + i as f32 * d, y3, S));
        }
        let xg: f32 = x + (Items::st().HANDLES.len() as f32 + 0.5) * d;
        self.u.text(&s!("Gem"), xg, y3 - 10., 18., Hud::GOLD, 0., 0);
        for i in 0..Items::st().GEMS.len() {
            self.f_gem.set(self.part(Items::st().GEMS[i].item, &Items::st().GEMS[i].clone().name, &Items::st().GEMS[i].clone().about, i, self.f_gem.get(), xg
                + i as f32 * d, y3, S));
        }
        let t: Ref<items::Tool> = items::Tool::new(T[self.f_type.get()], self.f_head.get(), self.f_handle.get(), self.f_gem.get());
        let py: f32 = y3 + S + 20.;
        let ph: f32 = y + h - py;
        let ic: f32 = 210.;
        let tx: f32 = x + ic + 24.;
        let half: f32 = (w - ic - 50.) / 2.;
        let x2: f32 = tx + half + 14.;
        self.u.panel(x, py, w, ph, 16., 0xa0101619_u32 as i32, 0x50d9b468, 1.3);
        self.u.icon(self.g.gear.icon(&items::Stack::new(&t)), x + 12., py + 16., ic, 0xffffffff_u32 as i32);
        self.u.text(&t.name.get(), tx, py + 40., 27., Hud::CREAM, 0., 1);
        self.odds(x + 12., py + ic + 26., ic, self.forge_luck(Items::st().HEADS[self.f_head.get()].item), &Ref::NULL);
        let mut yy: f32 = py + 74.;
        yy = self.bar(&s!("Damage"), t.weapon.damage.get() / 26., &say!(&s!("%.1f"), t.weapon.damage.get()), tx, yy, half);
        yy = self.bar(&s!("Speed"), (t.weapon.speed.get() - 0.6) / 0.9, &(if t.weapon.speed.get() > 1.25 { s!("very quick") } else if t.weapon.speed.get() > 1.05 { s!("quick") } else if t.weapon.speed.get() > 0.93 { s!("steady") } else { s!("slow") }), tx, yy, half);
        if t.type_.get().digs() {
            yy = self.bar(&s!("Digging"), t.dig_speed() / 14., &say!(&s!("%.1f"), t.dig_speed()), tx, yy, half);
        }
        yy = self.bar(&s!("Lasts"), (t.uses() as f64 / 5000.).sqrt(), &cat!(t.uses(), " uses"), tx, yy, half);
        yy += 4.;
        for q in materials::Body::values().iter() {
            let v: f64 = Materials::versus(&t, q);
            let col: i32 = if v >= 1.2 { Hud::GREEN } else if v <= 0.8 { Hud::RED } else { Hud::CREAM };
            self.u.text(&q.label, tx, yy + 12., 17., Hud::DIM, 0., 0);
            self.u.text(&say!(&(if v >= 1.2 { s!("strong, x%.1f") } else if v <= 0.8 { s!("weak, x%.1f") } else { s!("x%.1f") }), v), tx + half - 20., yy
                + 12., 17., col, 1., 0);
            yy += 23.;
        }
        let hd: Ref<materials::Head> = Items::st().HEADS[self.f_head.get()].clone();
        let hn: Ref<materials::Handle> = Items::st().HANDLES[self.f_handle.get()].clone();
        let mut q2: f32 = py + 74.;
        q2 = self.line(&cat!("+ ", hd.good), Hud::GREEN, x2, q2, half);
        q2 = self.line(&cat!("- ", hd.bad), Hud::RED, x2, q2, half);
        q2 = self.line(&cat!("+ ", hn.good, " (handle)"), Hud::GREEN, x2, q2, half);
        if !hn.bad.starts_with(&s!("Nothing")) { q2 = self.line(&cat!("- ", hn.bad, " (handle)"), Hud::RED, x2, q2, half); }
        if self.f_gem.get() > 0 {
            q2 = self.line(&cat!("+ ", Items::st().GEMS[self.f_gem.get()].clone().title, ": ", Items::st().GEMS[self.f_gem.get()].clone().about), Hud::GREEN,
                x2, q2, half);
        }
        let st: Text = Text::of(&s!("Fighting styles: "));
        {
            let mut i: i32 = 0;
            while i < t.weapon.kind.get().styles.len() {
                st.append(&(if i > 0 { s!(", ") } else { s!("") })).append(&t.weapon.kind.get().styles[i].clone());
                i += 1;
            }
        }
        self.u.text(&st.to_str(), x2, q2 + 8., 17., Hud::GOLD, 0., 0);
        let c: Arr<Arr<i32>> = self.cost();
        let mut ix: f32 = tx;
        let iy: f32 = y + h - 64.;
        for q in c.iter() {
            let have: i32 = b.count(q[0]);
            let ok: bool = have >= q[1] || self.g.creative.get();
            self.u.icon(self.g.gear.icon_1(Items::show(q[0])), ix, iy, 42., 0xffffffff_u32 as i32);
            self.u.text(&cat!(min(have, 999), "/", q[1]), ix + 45., iy + 28., 17., if ok { Hud::GREEN } else { Hud::RED }, 0., 0);
            ix += 96.;
        }
        let ok: bool = self.g.creative.get() || b.has(&c, 1);
        if self.button(&s!("Forge"), x + w - 160., y + h - 68., 144., 52., ok) {
            if !self.g.creative.get() {
                for q in c.slice() { b.take(q[0], q[1]); }
            }
            let k: Ref<items::Stack> = items::Stack::new(&items::Tool::make(T[self.f_type.get()], self.f_head.get(), self.f_handle.get(), self.f_gem.get(),
                Rarity::roll(&self.g.rnd, self.forge_luck(Items::st().HEADS[self.f_head.get()].item)), &self.g.rnd));
            if b.add(&k) > 0 {
                self.g.drop_(&k, self.g.player.peek().a.m.x(), self.g.player.peek().a.m.y() + 1., self.g.player.peek().a.m.z(), 0., 2., 0.);
            }
            self.g.player.peek().growth.deed(4.);
            self.g.sound.ui(&s!("hammer"), 0.6, 1.);
            self.forged(&k);
            self.g.player.peek().growth.deed(3.);
            self.g.goal(&s!("forge"));
        }
    }
    /// Opens the page for upgrading.
    pub fn anvil(&self) { self.tab.set(4); }
    /// Shows this thing in the upgrade tree; into is the material it shall become, or -1.
    pub fn improve(&self, what: &Any, into: i32) {
        self.tab.set(4);
        self.better.set(what.clone());
        self.into.set(into);
    }
    /// One node's thing: the piece itself made of another material.
    pub fn as_(o: &Any, m: i32) -> Ref<items::Stack> {
        let mut t: Ref<items::Tool> = Default::default();
        if o.bind_to(&mut t) {
            return if m == t.head.get() { items::Stack::new(&t) } else {
                items::Stack::new(&items::Tool::new_7(t.type_.get(), m, t.handle.get(), t.gem.get(), t.rarity.get(), Power::NONE, Power::NONE))
            };
        }
        let w: Ref<Wear> = o.take::<Ref<Wear>>();
        if m == w.made.get() { return items::Stack::new_1(&w); }
        let n: Ref<Wear> = Wear::new(w.slot.get(), m, w.rarity.get(), wear::Boon::NONE);
        n.dye.set(w.dye.get());
        items::Stack::new_1(&n)
    }
    pub fn upgrade(&self, x: f32, y: f32, w: f32, h: f32) {
        let b: Ref<Bag> = self.g.player.peek().bag.clone();
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        let l: List<Any> = List::new();
        for q in b.s.iter() {
            if !q.is_null() && (!q.tool.peek().is_null() || !q.wear.peek().is_null()) { l.add(if !q.tool.peek().is_null() { Any::of(q.tool.get()) } else { Any::of(q.wear.get()) }); }
        }
        for q in a.worn.iter() {
            if !q.is_null() { l.add(Any::of(q.clone())); }
        }
        if l.is_empty() {
            self.u.wrap(&s!("You have nothing that could become better. Forge a weapon or a tool, or sew something to wear."), x, y + 40., w, 20., Hud::CREAM,
                0);
            return;
        }
        if !l.contains(&self.better.get()) {
            self.better.set(if !self.g.player.peek().tool().is_null() { Any::of(self.g.player.peek().tool()) } else { l.get(0) });
            self.into.set(-1);
        }
        let S: f32 = 50.;
        let d: f32 = 56.;
        let per: i32 = ((w + 6.) / d) as i32;
        let rows: i32 = min(2, (l.size() + per - 1) / per);
        self.u.text(&s!("What shall become better?"), x, y + 14., 18., Hud::GOLD, 0., 0);
        {
            let mut i: i32 = 0;
            while i < min(l.size(), per * 2) {
                let o: Any = l.get(i);
                let mut t: Ref<items::Tool> = Default::default();
                let q: Ref<items::Stack> = if o.bind_to(&mut t) { items::Stack::new(&t) } else { items::Stack::new_1(&o.take::<Ref<Wear>>()) };
                let px: f32 = x + (i % per) as f32 * d;
                let py: f32 = y + 24. + (i / per) as f32 * d;
                let ov: bool = self.over(px, py, S, S);
                let on: bool = o == self.better.get();
                self.u.panel(px, py, S, S, 10., if on { 0xf0305058_u32 as i32 } else if ov { 0xe02c3a42_u32 as i32 } else { 0xb0182026_u32 as i32 },
                    if on { Hud::TEAL } else { 0x50d9b468 }, if on { 2.4 } else { 1.2 });
                self.g.hud.item(&q, px + 3., py + 3., S - 6., 0xffffffff_u32 as i32);
                if ov {
                    self.tip.set(q.name());
                    self.tip2.set(Menu::about(&q));
                    self.tip_q.set(Rarity::of_stack(&q));
                    if self.click.get() {
                        self.click.set(false);
                        self.better.set(o.clone());
                        self.into.set(-1);
                        self.g.sound.ui(&s!("click"), 0.4, 1.);
                    }
                }
                i += 1;
            }
        }
        let arms: bool = self.better.peek().holds::<Ref<items::Tool>>();
        let now: i32 = if arms { self.better.get().take::<Ref<items::Tool>>().head.get() } else { self.better.get().take::<Ref<Wear>>().made.get() };
        let next: Arr<i32> = if arms { Tree::next(&self.better.get().take::<Ref<items::Tool>>()) } else { Tree::next_1(&self.better.get().take::<Ref<Wear>>()) };
        let mut ok: bool = false;
        for q in next.iter() { ok |= q == self.into.get(); }
        if !ok { self.into.set(if next.len() == 0 { -1 } else { next[0] }); }
        // the tree
        let top: f32 = y + 24. + rows as f32 * d + 34.;
        let H: f32 = 52.;
        let N: f32 = 46.;
        let cw: f32 = w / 7.;
        let at: Arr<Arr<f64>> = if arms { Tree::st().AT.clone() } else { Tree::at(now) };
        self.u.text(&s!("Upgrade tree"), x, top - 12., 18., Hud::GOLD, 0., 0);
        self.u.panel(x, top - 2., w, H * 6. + 6., 14., 0x90101619_u32 as i32, 0x40d9b468, 1.2);
        let ahead: Set<i32> = Set::new();
        let go: Deque<i32> = Deque::new();
        go.add(now);
        while !go.is_empty() {
            let q: i32 = go.poll().unwrap_or_else(|| rt::shared::null());
            for n in (if arms { Tree::next_head(q) } else { Tree::next_guard(q) }).iter() {
                if ahead.add(n) { go.add(n); }
            }
        }
        for pass in 0_i32..2 {
            for i in 0_i32..at.len() {
                if !at[i].is_null() {
                    let px: f32 = x + (at[i][0] + 0.5) as f32 * cw;
                    let py: f32 = top + 26. + at[i][1] as f32 * H;
                    for n in (if arms { Tree::next_head(i) } else { Tree::next_guard(i) }).iter() {
                        if !at[n].is_null() {
                            let lit: bool = (i == now || ahead.contains(&i)) && ahead.contains(&n);
                            let mine: bool = i == now && n == self.into.get();
                            if lit != (pass == 1) { continue; }
                            let col: i32 = if mine { Hud::GOLD } else if lit { 0xa05fdccb_u32 as i32 } else { 0x30809098 };
                            let qx: f32 = x + (at[n][0] + 0.5) as f32 * cw;
                            let qy: f32 = top + 26. + at[n][1] as f32 * H;
                            let th: f32 = if mine { 3. } else { 1.6 };
                            let m: f32 = qx - N / 2. - 13. - (at[i][1] - at[n][1]) as f32 * 1.5;
                            self.u.rect(px + N / 2., py - th / 2., m - px - N / 2., th, 0., col);
                            self.u.rect(m - th / 2., min(py, qy) - th / 2., th, (qy - py).abs() + th, 0., col);
                            self.u.rect(m, qy - th / 2., qx - N / 2. - m, th, 0., col);
                        }
                    }
                }
            }
        }
        for i in 0..at.len() {
            if !at[i].is_null() {
                let px: f32 = x + (at[i][0] + 0.5) as f32 * cw - N / 2.;
                let py: f32 = top + 26. + at[i][1] as f32 * H - N / 2.;
                let mut may: bool = false;
                for n in next.iter() { may |= n == i; }
                let ov: bool = self.over(px, py, N, N);
                let here: bool = i == now;
                let on: bool = i == self.into.get();
                let q: Ref<items::Stack> = Menu::as_(self.better.peek(), i);
                if if arms { Tree::last(i) } else { Tree::last_guard(i) } {
                    self.u.glow(px - 14., py - 14., N + 28., if arms { Items::st().HEADS[i].color } else { Materials::st().GUARDS[i].color },
                        if ahead.contains(&i) || here { 0.7 } else { 0.25 }, self.g.clock.get());
                }
                self.u.panel(px, py, N, N, 11., if here { 0xf0305058_u32 as i32 } else if on { 0xf04a4028_u32 as i32 } else if ov { 0xf02c3a42_u32 as i32 } else { 0xf0182026_u32 as i32 }, if here { Hud::TEAL } else if on { Hud::GOLD } else if may { 0xc0d9b468_u32 as i32 } else { 0x40d9b468 }, if here || on { 2.6 } else { 1.3 });
                self.u.icon(self.g.gear.icon(&q), px + 3., py + 3., N - 6., if here || ahead.contains(&i) { 0xffffffff_u32 as i32 } else { Menu::DULL });
                if ov {
                    let nm: Str = if arms { Items::st().HEADS[i].clone().name.clone() } else { Materials::st().GUARDS[i].clone().name.clone() };
                    self.tip.set(if here { cat!(q.name(), ", as it is") } else { q.name() });
                    self.tip2.set(cat!(if arms { cat!("Good: ", Items::st().HEADS[i].clone().good, ". Bad: ", Items::st().HEADS[i].clone().bad) } else {
                        cat!("Good: ", Materials::st().GUARDS[i].clone().good, ". Bad: ", Materials::st().GUARDS[i].clone().bad)
                    }, ". ", if here { s!("") } else if may { Menu::found(if arms { Items::st().HEADS[i].item } else { Materials::st().GUARDS[i].item }) } else if ahead.contains(&i) { s!("Further along this branch.") } else { s!("Not on the way of this piece.") }));
                    if self.click.get() && may {
                        self.click.set(false);
                        self.into.set(i);
                        self.g.sound.ui(&s!("click"), 0.4, 1.1);
                    } else if self.click.get() {
                        self.click.set(false);
                        self.g.sound.ui(&s!("nope"), 0.4, 1.);
                    }
                }
            }
        }
        // what changes and what it takes
        let py: f32 = top + H * 6. + 16.;
        let ph: f32 = y + h - py;
        self.u.panel(x, py, w, ph, 16., 0xa0101619_u32 as i32, 0x50d9b468, 1.3);
        let was: Ref<items::Stack> = Menu::as_(self.better.peek(), now);
        if self.into.get() < 0 {
            self.g.hud.item(&was, x + 20., py + 20., 120., 0xffffffff_u32 as i32);
            self.u.text(&was.name(), x + 160., py + 50., 26., if Rarity::of_stack(&was) == Rarity::COMMON { Hud::CREAM } else { Rarity::of_stack(&was).argb() }, 0., 1);
            self.u.wrap(&s!("This is as far as it goes. Nobody has ever made anything better."), x + 160., py + 84., w - 190., 19., Hud::DIM, 0);
            return;
        }
        let made: Any = if arms { Any::of(Tree::up(&self.better.get().take::<Ref<items::Tool>>(),
            self.into.get())) } else { Any::of(Tree::up_2(&self.better.get().take::<Ref<Wear>>(), self.into.get())) };
        let will: Ref<items::Stack> = if arms { items::Stack::new(&made.take::<Ref<items::Tool>>()) } else { items::Stack::new_1(&made.take::<Ref<Wear>>()) };
        let ic: f32 = 96.;
        self.g.hud.item(&was, x + 14., py + 14., ic, 0xffffffff_u32 as i32);
        for i in 0..9 {
            self.u.rect(x + 14. + ic + 13. + i as f32 * 1.6, py + 14. + ic / 2. - 9. + i as f32, 1.8, (18 - 2 * i) as f32, 0., Hud::GOLD);
        }
        self.g.hud.item(&will, x + 14. + ic + 40., py + 14., ic, 0xffffffff_u32 as i32);
        let tx: f32 = x + 14. + ic * 2. + 62.;
        let tw: f32 = w - (tx - x) - 18.;
        self.u.text(&will.name(), tx, py + 34., 24., if Rarity::of_stack(&will) == Rarity::COMMON { Hud::CREAM } else { Rarity::of_stack(&will).argb() }, 0.,
            1);
        let yy: f32 = py + 48.;
        let half: f32 = (tw - 20.) / 2.;
        if arms {
            let p: Ref<items::Tool> = self.better.get().take::<Ref<items::Tool>>();
            let q: Ref<items::Tool> = made.take::<Ref<items::Tool>>();
            self.change(&s!("Damage"), p.weapon.damage.get(), q.weapon.damage.get(), &s!("%.1f"), tx, yy, half);
            self.change(&s!("Speed"), p.weapon.speed.get() * 100., q.weapon.speed.get() * 100., &s!("%.0f%%"), tx + half + 20., yy, half);
            self.change(&s!("Lasts"), p.uses() as f64, q.uses() as f64, &s!("%.0f"), tx, yy + 24., half);
            if p.type_.get().digs() {
                self.change(&s!("Digging"), p.dig_speed(), q.dig_speed(), &s!("%.1f"), tx + half + 20., yy + 24., half);
            } else {
                self.change(&s!("Against golems"), Materials::versus(&p, materials::Body::STONE) * p.weapon.damage.get(), Materials::versus(&q,
                    materials::Body::STONE) * q.weapon.damage.get(), &s!("%.1f"), tx + half + 20., yy + 24., half);
            }
        } else {
            let p: Ref<Wear> = self.better.get().take::<Ref<Wear>>();
            let q: Ref<Wear> = made.take::<Ref<Wear>>();
            self.change(&s!("Protects"), p.armor() * 100., q.armor() * 100., &s!("%.1f%%"), tx, yy, half);
            self.change(&s!("Lasts"), p.uses() as f64, q.uses() as f64, &s!("%.0f"), tx + half + 20., yy, half);
            self.change(&s!("Lets fire in"), p.guard().lets[3] * 100., q.guard().lets[3] * 100., &s!("%.0f%%"), tx, yy + 24., half);
            self.change(&s!("Lets frost in"), p.guard().lets[4] * 100., q.guard().lets[4] * 100., &s!("%.0f%%"), tx + half + 20., yy + 24., half);
        }
        self.line(&cat!("+ ", if arms { Items::st().HEADS[self.into.get()].clone().good.clone() } else { Materials::st().GUARDS[self.into.get()].clone().good.clone() }), Hud::GREEN, tx, yy + 50., tw);
        let c: Arr<Arr<i32>> = if arms { Tree::price(&self.better.get().take::<Ref<items::Tool>>(),
            self.into.get()) } else { Tree::price_2(&self.better.get().take::<Ref<Wear>>(), self.into.get()) };
        let mut ix: f32 = x + 18.;
        let iy: f32 = y + h - 60.;
        let step: f32 = min(132., (w - 210.) / c.len() as f32);
        for q in c.iter() {
            let have: i32 = b.count(q[0]);
            let en: bool = have >= q[1] || self.g.creative.get();
            self.u.icon(self.g.gear.icon_1(Items::show(q[0])), ix, iy, 44., 0xffffffff_u32 as i32);
            self.u.text(&cat!(min(have, 999), "/", q[1]), ix + 47., iy + 28., 17., if en { Hud::GREEN } else { Hud::RED }, 0., 0);
            if self.over(ix, iy, step - 6., 46.) {
                self.tip.set(Items::want(q[0]));
                self.tip2.set(Menu::found(Items::show(q[0])));
            }
            ix += step;
        }
        if self.button(&s!("Upgrade"), x + w - 172., y + h - 64., 156., 50., self.g.creative.get() || b.has(&c, 1)) {
            if !self.g.creative.get() {
                for q in c.slice() { b.take(q[0], q[1]); }
            }
            {
                let mut i: i32 = 0;
                while i < b.s.len() {
                    if !b.s[i].is_null() && (Any::of(b.s[i].tool.get()) == self.better.get() || Any::of(b.s[i].wear.get()) == self.better.get())
                        && !self.better.peek().is_null() {
                        b.s.set(i, will.clone());
                        b.changes.add(1);
                    }
                    i += 1;
                }
            }
            {
                let mut i: i32 = 0;
                while i < a.worn.len() {
                    if Any::of(a.worn[i].clone()) == self.better.get() {
                        a.worn.set(i, made.take::<Ref<Wear>>());
                        self.g.player.peek().dressed();
                    }
                    i += 1;
                }
            }
            let end: bool = if arms { Tree::last(self.into.get()) } else { Tree::last_guard(self.into.get()) };
            let glow: i32 = if arms { Items::st().HEADS[self.into.get()].color } else { Materials::st().GUARDS[self.into.get()].color };
            self.better.set(made.clone());
            self.into.set(-1);
            self.g.sound.ui(&s!("hammer"), 0.7, 1.);
            self.g.sound.ui(&(if end { s!("level") } else { s!("goal") }), if end { 0.7 } else { 0.4 }, if end { 0.9 } else { 1.15 });
            self.g.player.peek().growth.gain(Growth::work(Rarity::at(if end { 4 } else { min(3, 1 + Rarity::of_stack(&will).ordinal()) })));
            self.g.fx.burst(Fx::STAR, if end { 60 } else { 24 }, a.m.x(), a.m.y() + 1.2, a.m.z(), 0.4, if end { 4.5 } else { 2.6 }, 0.16, 1.1,
                0xff000000_u32 as i32 | glow, 6., 0.);
            self.g.goal(&s!("upgrade"));
            if end {
                self.g.hud.banner(&will.name(), &s!("Nothing stronger can be made of it"));
                a.feel(face::Feel::JOY, 3.);
            } else { self.g.toast(&cat!("Upgraded to ", will.name())); }
        }
    }
    /// One value before and after.
    pub fn change(&self, n: &Str, a: f64, b: f64, f: &Str, x: f32, y: f32, w: f32) {
        self.u.text(n, x, y + 14., 16., Hud::DIM, 0., 0);
        let less: bool = n.starts_with(&s!("Lets"));
        let s: Str = cat!(say!(f, a), " → ", say!(f, b));
        self.u.text(&s, x + w - 6., y + 14., 16., if (a - b).abs() < 0.05 { Hud::CREAM } else if (b > a) != less { Hud::GREEN } else { Hud::RED }, 1., 0);
    }
    pub fn armory(&self, x: f32, y: f32, w: f32, h: f32) {
        let M: Arr<Ref<materials::Guard>> = Materials::st().GUARDS.clone();
        let T: Arr<wear::Slot> = wear::Slot::values();
        let b: Ref<Bag> = self.g.player.peek().bag.clone();
        let gap: f32 = 6.;
        let S: f32 = min(56., (w + gap) / M.len() as f32 - gap);
        let d: f32 = S + gap;
        let y1: f32 = y + 26.;
        let y2: f32 = y1 + S + 34.;
        let y3: f32 = y2 + S + 34.;
        let m: Ref<materials::Guard> = M[self.f_made.get()].clone();
        let dyes: bool = Wear::new(T[self.f_slot.get()], self.f_made.get(), Rarity::COMMON, wear::Boon::NONE).line() != wear::Line::PLATE
            || T[self.f_slot.get()] == wear::Slot::CLOAK;
        let dye: i32 = if dyes { self.f_dye.get() } else { -1 };
        self.u.text(&s!("Piece"), x, y1 - 10., 18., Hud::GOLD, 0., 0);
        for i in 0..T.len() {
            let px: f32 = x + i as f32 * d;
            let o: bool = self.over(px, y1, S, S);
            let on: bool = i == self.f_slot.get();
            let q: Ref<Wear> = Wear::new(T[i], self.f_made.get(), Rarity::COMMON, wear::Boon::NONE);
            q.dye.set(dye);
            self.u.panel(px, y1, S, S, 11., if on { 0xf0305058_u32 as i32 } else if o { 0xe02c3a42_u32 as i32 } else { 0xb0182026_u32 as i32 },
                if on { Hud::TEAL } else { 0x50d9b468 }, if on { 2.4 } else { 1.2 });
            self.u.icon(self.g.gear.icon(&items::Stack::new_1(&q)), px + 3., y1 + 3., S - 6., 0xffffffff_u32 as i32);
            if o {
                self.tip.set(q.name.get());
                self.tip2.set(cat!("Worn on: ", T[i].label.to_lower_case()));
                if self.click.get() {
                    self.f_slot.set(i);
                    self.click.set(false);
                    self.g.sound.ui(&s!("click"), 0.4, 1.);
                }
            }
        }
        self.u.text(&s!("Material"), x, y2 - 10., 18., Hud::GOLD, 0., 0);
        for i in 0..M.len() {
            if !Tree::last_guard(i) {
                self.f_made.set(self.part(M[i].item, &M[i].clone().name, &cat!("Good: ", M[i].clone().good, ". Bad: ", M[i].clone().bad, ". ",
                    Menu::found(M[i].item)), i, self.f_made.get(), x + i as f32 * d, y2, S));
            }
        }
        self.u.text(&(if dyes { s!("Colour") } else { s!("Colour: plate keeps the colour of its metal") }), x, y3 - 10., 18., Hud::GOLD, 0., 0);
        if dyes {
            for i in 0..Menu::st().DYES.len() {
                let px: f32 = x + i as f32 * d;
                let o: bool = self.over(px, y3, S, S);
                let on: bool = Menu::st().DYES[i] == self.f_dye.get();
                self.u.panel(px, y3, S, S, 11., 0xff000000_u32 as i32 | (if Menu::st().DYES[i] < 0 { m.color } else { Menu::st().DYES[i] }),
                    if on { Hud::TEAL } else if o { Hud::GOLD } else { 0x50d9b468 }, if on { 3. } else { 1.4 });
                if i == 0 { self.u.label(&s!("Own"), px + S / 2., y3 + S / 2. + 6., 15., Hud::CREAM, 0.5, 0); }
                if o && self.click.get() {
                    self.f_dye.set(Menu::st().DYES[i]);
                    self.click.set(false);
                    self.g.sound.ui(&s!("click"), 0.4, 1.);
                }
            }
        }
        let t: Ref<Wear> = Wear::new(T[self.f_slot.get()], self.f_made.get(), Rarity::COMMON, wear::Boon::NONE);
        t.dye.set(dye);
        let py: f32 = y3 + S + 20.;
        let ph: f32 = y + h - py;
        let ic: f32 = 210.;
        let tx: f32 = x + ic + 24.;
        let half: f32 = (w - ic - 50.) / 2.;
        let x2: f32 = tx + half + 14.;
        let luck: f64 = self.forge_luck(m.item);
        self.u.panel(x, py, w, ph, 16., 0xa0101619_u32 as i32, 0x50d9b468, 1.3);
        self.u.icon(self.g.gear.icon(&items::Stack::new_1(&t)), x + 12., py + 16., ic, 0xffffffff_u32 as i32);
        self.u.text(&t.name.get(), tx, py + 40., 27., Hud::CREAM, 0., 1);
        self.odds(x + 12., py + ic + 26., ic, luck, &t);
        let mut yy: f32 = py + 74.;
        yy = self.bar(&s!("Protects"), t.armor() / 0.18, &say!(&s!("%.1f%%"), t.armor() * 100.), tx, yy, half);
        yy = self.bar(&s!("Weight"), m.weight / 0.24, &(if m.weight < 0.03 { s!("none") } else if m.weight < 0.1 { s!("light") } else if m.weight < 0.17 { s!("fair") } else { s!("heavy") }), tx, yy, half);
        yy = self.bar(&s!("Lasts"), (t.uses() as f64 / 1000.).sqrt(), &cat!(t.uses(), " blows"), tx, yy, half) + 4.;
        let way: Arr<Str> = arr![s!("Against blades"), s!("Against crushing"), s!("Against points"), s!("Against fire"), s!("Against frost")];
        for i in 0..5 {
            let v: f64 = 2. - m.lets[i];
            let col: i32 = if v >= 1.1 { Hud::GREEN } else if v <= 0.9 { Hud::RED } else { Hud::CREAM };
            self.u.text(&way[i].clone(), tx, yy + 12., 17., Hud::DIM, 0., 0);
            self.u.text(&say!(&(if v >= 1.1 { s!("strong, x%.2f") } else if v <= 0.9 { s!("weak, x%.2f") } else { s!("x%.2f") }), v), tx + half - 20., yy
                + 12., 17., col, 1., 0);
            yy += 23.;
        }
        let mut q2: f32 = self.line(&cat!("+ ", m.good), Hud::GREEN, x2, py + 74., half);
        q2 = self.line(&cat!("- ", m.bad), Hud::RED, x2, q2, half) + 8.;
        let is: f32 = min(84., (half - 20.) / 5. - 6.);
        self.u.text(&s!("What luck can make of it"), x2, q2 + 14., 17., Hud::GOLD, 0., 0);
        q2 += 26.;
        for q in Rarity::values().iter() {
            let like: Ref<Wear> = Wear::new(T[self.f_slot.get()], self.f_made.get(), q, wear::Boon::NONE);
            like.dye.set(dye);
            let ix: f32 = x2 + q.ordinal() as f32 * (is + 6.);
            self.u.panel(ix, q2, is, is, 10., 0xb0182026_u32 as i32, q.argb(), 1.6);
            self.g.hud.item(&items::Stack::new_1(&like), ix + 3., q2 + 3., is - 6., 0xffffffff_u32 as i32);
            if self.over(ix, q2, is, is) {
                self.tip.set(q.label.clone());
                self.tip2.set(if q.ordinal() < 2 { Str::NULL } else { s!("Rare and better pieces carry an extra effect.") });
                self.tip_q.set(q);
            }
        }
        let c: Arr<Arr<i32>> = if m.item == Items::FIBER { arr![arr![Items::FIBER,
            T[self.f_slot.get()].parts.get() * 2]] } else { arr![arr![Menu::want(m.item), T[self.f_slot.get()].parts.get()], arr![Items::FIBER, 2]] };
        let mut ix: f32 = tx;
        let iy: f32 = y + h - 64.;
        for q in c.iter() {
            let have: i32 = b.count(q[0]);
            let ok: bool = have >= q[1] || self.g.creative.get();
            self.u.icon(self.g.gear.icon_1(Items::show(q[0])), ix, iy, 42., 0xffffffff_u32 as i32);
            self.u.text(&cat!(min(have, 999), "/", q[1]), ix + 45., iy + 28., 17., if ok { Hud::GREEN } else { Hud::RED }, 0., 0);
            ix += 96.;
        }
        if self.button(&s!("Make"), x + w - 160., y + h - 68., 144., 52., self.g.creative.get() || b.has(&c, 1)) {
            if !self.g.creative.get() {
                for q in c.slice() { b.take(q[0], q[1]); }
            }
            let n: Ref<Wear> = Wear::make(T[self.f_slot.get()], self.f_made.get(), Rarity::roll(&self.g.rnd, luck), &self.g.rnd);
            n.dye.set(dye);
            let k: Ref<items::Stack> = items::Stack::new_1(&n);
            self.forged(&k);
            if b.add(&k) > 0 {
                self.g.drop_(&k, self.g.player.peek().a.m.x(), self.g.player.peek().a.m.y() + 1., self.g.player.peek().a.m.z(), 0., 2., 0.);
            }
            self.g.sound.ui(&(if n.line() == wear::Line::PLATE { s!("hammer") } else { s!("cloth") }), 0.6, 1.);
        }
    }
    pub fn found(item: i32) -> Str {
        let s: Ref<materials::Source> = Materials::source(item);
        if s.is_null() { s!("") } else { cat!("Found: ", s.where_, ". You need: ", s.how, ".") }
    }
    pub fn bar(&self, n: &Str, v: f64, t: &Str, x: f32, y: f32, w: f32) -> f32 {
        self.u.text(n, x, y + 12., 17., Hud::DIM, 0., 0);
        let bx: f32 = x + 84.;
        let bw: f32 = w - 204.;
        self.u.rect(bx, y + 1., bw, 12., 6., 0xff202c34_u32 as i32);
        self.u.rect(bx, y + 1., (bw as f64 * rt::names::max(0.03, min(1., v))) as f32, 12., 6., Hud::TEAL);
        self.u.text(t, x + w - 20., y + 12., 17., Hud::CREAM, 1., 0);
        y + 25.
    }
    pub fn line(&self, s: &Str, col: i32, x: f32, y: f32, w: f32) -> f32 { self.u.wrap(s, x, y + 12., w, 17., col, 0) + 2. }
    pub fn part(&self, item: i32, name: &Str, about: &Str, i: i32, sel: i32, x: f32, y: f32, S: f32) -> i32 {
        let o: bool = self.over(x, y, S, S);
        let on: bool = i == sel;
        let have: i32 = if item == 0 { 1 } else { self.g.player.peek().bag.count(Menu::want(item)) };
        self.u.panel(x, y, S, S, 11., if on { 0xf0305058_u32 as i32 } else if o { 0xe02c3a42_u32 as i32 } else { 0xb0182026_u32 as i32 },
            if on { Hud::TEAL } else { 0x50d9b468 }, if on { 2.4 } else { 1.2 });
        if item != 0 {
            self.u.icon(self.g.gear.icon_1(Items::show(Menu::want(item))), x + 6., y + 6., S - 12., if have > 0
                || self.g.creative.get() { 0xffffffff_u32 as i32 } else { Menu::DULL });
            if !self.g.creative.get() {
                self.u.label(&cat!(min(have, 999)), x + S - 6., y + S - 7., 15., if have > 0 { Hud::CREAM } else { Hud::RED }, 1., 0);
            }
        } else { self.u.text(&s!("None"), x + S / 2., y + S / 2. + 6., 15., Hud::DIM, 0.5, 0); }
        if o {
            self.tip.set(name.clone());
            self.tip2.set(if about.is_empty() { Str::NULL } else { about.clone() });
            if self.click.get() {
                self.click.set(false);
                self.g.sound.ui(&s!("click"), 0.4, 1.);
                return i;
            }
        }
        sel
    }
    // ------------------------------------------------------------ chests, furnaces, trading
    pub fn box_(&self, W: f32, H: f32) {
        if self.other.peek().is_null() {
            self.close();
            return;
        }
        let S: f32 = 64.;
        let gap: f32 = 7.;
        let w: f32 = 9. * (S + gap) + 73.;
        let h: f32 = 700.;
        let x: f32 = W / 2. - w / 2.;
        let y: f32 = H / 2. - h / 2.;
        self.frame(x, y, w, h, &self.named(&(if self.screen.get() == Menu::CHEST { s!("Chest") } else { s!("Furnace") })));
        let bx: f32 = x + 40.;
        self.bag(bx, y + h - 4. * (S + gap) - 48., S, gap);
        if self.screen.get() == Menu::CHEST {
            for i in 0..27 {
                self.cell(&self.other.get(), i, bx + (i % 9) as f32 * (S + gap), y + 96. + (i / 9) as f32 * (S + gap), S, false);
            }
            let by: f32 = y + 316.;
            if self.button(&s!("Take all"), bx, by, 150., 38., true) {
                Ease::all(self.other.peek(), &self.g.player.peek().bag);
                self.g.sound.ui(&s!("cloth"), 0.5, 1.);
            }
            if self.button(&s!("Put the same in"), bx + 162., by, 190., 38., true) { self.stowed(Ease::stow(&self.g.player.peek().bag,
                &List::of([self.other.get()]))); }
            if self.button(&s!("Sort chest"), bx + 364., by, 140., 38., true) {
                self.other.peek().sort(0);
                self.g.sound.ui(&s!("cloth"), 0.4, 1.2);
            }
            if self.button(&s!("Sort bag"), bx + 516., by, 116., 38., true) {
                self.g.player.peek().bag.sort(9);
                self.g.sound.ui(&s!("cloth"), 0.4, 1.2);
            }
            return;
        }
        let cx: f32 = x + w / 2.;
        self.cell(&self.other.get(), 0, cx - 170., y + 110., S, false);
        self.cell(&self.other.get(), 1, cx - 170., y + 230., S, false);
        self.cell(&self.other.get(), 2, cx + 100., y + 168., 74., false);
        let burn: f64 = if self.furnace.peek().burn_max.get() > 0. { self.furnace.peek().burn.get() / self.furnace.peek().burn_max.get() } else { 0. };
        self.u.ring(cx - 138., y + 203., 15., 6., burn as f32, 0xffff9a40_u32 as i32, 0xff2a343a_u32 as i32);
        self.u.panel(cx - 66., y + 196., 130., 18., 9., 0xff202c34_u32 as i32, 0x60d9b468, 1.2);
        self.u.rect(cx - 64., y + 198., (126. * min(1., self.furnace.peek().work.get())) as f32, 14., 7., 0xffffa850_u32 as i32);
        self.u.text(&s!("Ore or food"), cx - 190., y + 148., 17., Hud::DIM, 1., 0);
        self.u.text(&s!("Coal or wood"), cx - 190., y + 268., 17., Hud::DIM, 1., 0);
        self.u.text(&(if self.furnace.peek().burn.get() > 0. { s!("Burning") } else { s!("Cold") }), cx, y + 186., 17.,
            if self.furnace.peek().burn.get() > 0. { 0xffffa850_u32 as i32 } else { Hud::DIM }, 0.5, 0);
    }
    pub fn trade(&self, W: f32, H: f32) {
        let m: Ref<Mob> = self.g.talking.get();
        if m.is_null() {
            self.close();
            return;
        }
        let job: Job = m.job();
        let town: Ref<Town> = m.town();
        let shop: bool = job.trades() && m.trust() >= 0.;
        let w: f32 = (if shop { 900 } else { 820 }) as f32;
        let h: f32 = (if shop { 760 } else { 620 }) as f32;
        let x: f32 = W / 2. - w / 2. + 165.;
        let y: f32 = H / 2. - h / 2.;
        self.frame(x, y, w, h, &m.name.get());
        self.bust(&m, x - 330., y, 310., 380.);
        let ix: f32 = x - 330.;
        let iy: f32 = y + 414.;
        self.u.panel(ix, y + 390., 310., 128., 14., 0xe0121a1f_u32 as i32, 0x70d9b468, 1.2);
        self.u.text(&cat!(job.title, ", ", m.years.get(), " years old"), ix + 18., iy + 6., 20., Hud::CREAM, 0., 0);
        if !town.is_null() {
            self.u.text(&cat!("lives in ", town.site.name.get()), ix + 18., iy + 36., 17., Hud::GOLD, 0., 0);
            self.u.text(&town.site.state.peek().full(), ix + 18., iy + 62., 16., Hud::DIM, 0., 0);
        }
        if shop {
            self.u.text(&cat!("Carries ", Peso::say(m.purse())), ix + 18., iy + 88., 16., 0xffa8e8c0_u32 as i32, 0., 0);
        }
        if self.greeting.peek().is_null() {
            self.greeting.set(cat!("“", if !m.response.peek().is_null() { m.response.get() } else { Dialogue::text(&m, 0, false, -1) }, "”"));
        }
        let font: f32 = min(18., 18. * (w - 84.) / rt::names::max(1., self.u.width(&self.greeting.get(), 18., 0)));
        if font >= 15. { self.u.text(&self.greeting.get(), x + w / 2., y + 92., font, Hud::GOLD, 0.5, 0); } else { self.u.wrap(&self.greeting.get(), x + 36., y
            + 78., w - 72., min(15., font * 1.82), Hud::GOLD, 0); }
        if !shop {
            if m.trust() >= 0. { self.journal.talk(&m, x + 34., y + 126., w - 68., h - 180.); }
            self.u.text(&s!("[Bag]: goodbye"), x + w / 2., y + h - 28., 17., Hud::DIM, 0.5, 0);
            return;
        }
        let s: Ref<Shop> = m.shop();
        let b: Ref<Bag> = self.g.player.peek().bag.clone();
        for j in 0..4 {
            let i: i32 = if j == 2 { 3 } else if j == 3 { 2 } else { j };
            let name: Str = if i == 0 { s!("Buy") } else if i == 1 { s!("Sell") } else if i == 3 { s!("Cards") } else { s!("Talk") };
            let bx: f32 = x + w / 2. - 346. + (j * 176) as f32;
            self.spot(&name, bx + 82., y + 134.);
            let on: bool = self.trade_tab.get() == i;
            let o: bool = self.over(bx, y + 112., 164., 44.);
            self.u.panel(bx, y + 112., 164., 44., 12., if on { 0xf0305058_u32 as i32 } else if o { 0xe02c3a42_u32 as i32 } else { 0xb0182026_u32 as i32 },
                if on { Hud::TEAL } else { 0x50d9b468 }, if on { 2.2 } else { 1.2 });
            self.u.text(&name, bx + 82., y + 141., 21., if on { Hud::CREAM } else { Hud::DIM }, 0.5, 0);
            if i == 2 && self.journal.topic(&m) {
                self.u.panel(bx + 138., y + 127., 13., 13., 6.5, 0xffffc845_u32 as i32, 0xffffffff_u32 as i32, 1.5);
            }
            if o && self.click.get() {
                self.click.set(false);
                self.trade_tab.set(i);
                self.g.sound.ui(&s!("click"), 0.5, 1.);
            }
        }
        if self.trade_tab.get() == 2 { self.journal.talk(&m, x + 34., y + 176., w - 68., h - 250.); } else if self.trade_tab.get() == 3 { self.deck.trade(&m, x
            + 34., y + 172., w - 68., h - 246.); } else if self.trade_tab.get() == 0 {
            let mut i: i32 = 0;
            let cw: f32 = (w - 78.) / 2.;
            let rh: f32 = min(80., (h - 244.) / rt::names::max(1, (s.offers.size() + 1) / 2) as f32);
            for o in s.offers.iter() {
                self.spot(&cat!("Offer ", i), x + 34. + (i % 2) as f32 * (cw + 10.) + cw / 2., y + 172. + rh * 0.45 + (i / 2) as f32 * rh);
                self.offer(&m, &s, &o, x + 34. + (i % 2) as f32 * (cw + 10.), y + 172. + (i / 2) as f32 * rh, cw, rh - 7.);
                i += 1;
            }
        } else {
            let S: f32 = 62.;
            let gap: f32 = 24.;
            self.u.text(&s!("Click to sell one, [extra] and click for as many as they can pay"), x + w / 2., y + 186., 17., Hud::DIM, 0.5, 0);
            for i in 0..36 {
                let r: i32 = if i < 9 { 3 } else { i / 9 - 1 };
                let c: i32 = i % 9;
                let px: f32 = x + (w - 9. * S - 8. * gap) / 2. + c as f32 * (S + gap);
                let py: f32 = y + 206. + r as f32 * (S + 46.);
                self.sell(&m, &s, &b, i, px, py, S);
            }
        }
        self.u.icon(self.g.gear.icon(&items::Stack::new_2(Items::PESO, rt::names::max(1, b.count(Items::PESO)))), x + 32., y + h - 58., 36.,
            0xffffffff_u32 as i32);
        self.u.text(&cat!("You have ", Peso::say(b.count(Items::PESO))), x + 78., y + h - 32., 19., Hud::CREAM, 0., 0);
        self.u.text(&(if self.g.day.get() % 2 == 0 { s!("New goods the day after tomorrow") } else { s!("New goods tomorrow") }), x + w / 2. + 40., y
            + h - 32., 16., Hud::DIM, 0.5, 0);
        self.u.text(&s!("[Bag]: goodbye"), x + w - 36., y + h - 32., 17., Hud::DIM, 1., 0);
    }
    pub fn offer(&self, m: &Ref<Mob>, s: &Ref<Shop>, o: &Ref<shop::Offer>, x: f32, y: f32, w: f32, h: f32) {
        let b: Ref<Bag> = self.g.player.peek().bag.clone();
        let cost: i32 = s.price(o, self.g.player.peek().haggle(m));
        let have: i32 = b.count(Items::PESO);
        let can: bool = o.left.get() > 0 && (have >= cost || self.g.creative.get());
        let hv: bool = self.over(x, y, w, h);
        let q: Rarity = Rarity::of_stack(&o.s);
        self.u.panel(x, y, w, h, 13., if hv && can { 0xf02d444a_u32 as i32 } else { 0xb01a252c_u32 as i32 }, if o.treasure.get() { q.argb() } else if hv
            && can { Hud::TEAL } else { 0x50d9b468 }, if o.treasure.get() || hv && can { 2.4 } else { 1.2 });
        let fade: i32 = if o.left.get() > 0 { 0xffffffff_u32 as i32 } else { Menu::DULL };
        self.g.hud.item(&o.s, x + 9., y + 9., h - 18., fade);
        let n: Str = cat!(if o.s.tool.peek().is_null() && o.s.wear.peek().is_null() && o.s.n.get() > 1 { cat!(o.s.n.get(), "  ") } else { s!("") }, o.s.name());
        let sz: f32 = min(19., 19. * (w - h - 20.) / rt::names::max(1., self.u.width(&n, 19., 0)));
        self.u.text(&n, x + h + 2., y + h * 0.43, sz, if o.left.get() == 0 { Hud::DIM } else if q == Rarity::COMMON { Hud::CREAM } else { q.argb() }, 0., 0);
        let ly: f32 = y + h - 14.;
        self.u.icon(self.g.gear.icon(&items::Stack::new_2(Items::PESO, cost)), x + h - 2., ly - 21., 28., fade);
        self.u.text(&(if o.left.get() == 0 { s!("Sold out") } else { cat!(cost) }), x + h + 30., ly, 20.,
            if o.left.get() == 0 { Hud::DIM } else if can { 0xffa8e8c0_u32 as i32 } else { Hud::RED }, 0., 0);
        if o.treasure.get() { self.u.text(&s!("Rare find!"), x + w - 14., ly, 16., q.argb(), 1.,
            0); } else if o.left.get() > 0 { self.u.text(&cat!(o.left.get(), " left"), x + w - 14., ly, 15., Hud::DIM, 1., 0); }
        if !hv { return; }
        self.tip.set(o.s.name());
        self.tip2.set(Menu::about(&o.s));
        self.tip_q.set(q);
        if !self.click.get() { return; }
        self.click.set(false);
        let mut n0: i32 = 0;
        loop {
            if o.left.get() == 0 || !self.g.creative.get() && !b.take(Items::PESO, cost) { break; }
            let k: Ref<items::Stack> = if o.s.tool.peek().is_null() && o.s.wear.peek().is_null() { o.s.copy(o.s.n.get()) } else if !o.s.tool.peek().is_null() { items::Stack::new(o.s.tool.peek()) } else { items::Stack::new_1(o.s.wear.peek()) };
            k.n.set(b.add(&k));
            if k.n.get() > 0 {
                self.g.drop_(&k, self.g.player.peek().a.m.x(), self.g.player.peek().a.m.y() + 1., self.g.player.peek().a.m.z(), 0., 2., 0.);
            }
            o.left.sub(1);
            s.purse.add(cost);
            n0 += 1;
            if !(self.shift.get() && n0 < 10) { break; }
        }
        self.dealt(m, s, n0 > 0, o.treasure.get());
    }
    pub fn sell(&self, m: &Ref<Mob>, s: &Ref<Shop>, b: &Ref<Bag>, i: i32, x: f32, y: f32, S: f32) {
        self.spot(&cat!("Slot ", i), x + S / 2., y + S / 2.);
        let q: Ref<items::Stack> = b.s[i].clone();
        let each: f64 = if q.is_null() { 0. } else { s.pays(&q, 1. / self.g.player.peek().haggle(m).sqrt()) };
        let o: bool = self.over(x, y, S, S);
        let ok: bool = each > 0.;
        self.g.hud.slot(x, y, S, &q, o && ok);
        if q.is_null() { return; }
        let lot: i32 = if !ok { 1 } else if each >= 1. { 1 } else { (1. / each - 1e-9).ceil() as i32 };
        let pay: i32 = (each * lot as f64 + 1e-6).floor() as i32;
        if !ok { self.u.rect(x + 1., y + 1., S - 2., S - 2., 10., 0xa0121a1f_u32 as i32); } else {
            self.u.text(&(if lot > 1 { cat!(lot, " for ", pay) } else { cat!(pay) }), x + S / 2., y + S + 20., 16., if q.n.get() >= lot
                && s.purse.get() >= pay { 0xffa8e8c0_u32 as i32 } else { Hud::DIM }, 0.5, 0);
        }
        if !o { return; }
        self.tip.set(q.name());
        self.tip2.set(if ok { Menu::about(&q) } else { s!("Not wanted here") });
        self.tip_q.set(Rarity::of_stack(&q));
        if !self.click.get() { return; }
        self.click.set(false);
        let mut n: i32 = 0;
        while ok && b.s[i].clone() == q && q.n.get() >= lot && s.purse.get() >= pay && n < (if self.shift.get() { 999 } else { 1 }) {
            q.n.sub(lot);
            if q.n.get() == 0 { b.s.set(i, Ref::NULL); }
            s.purse.sub(pay);
            b.changes.add(1);
            n += 1;
        }
        if n > 0 {
            let k: Ref<items::Stack> = items::Stack::new_2(Items::PESO, n * pay);
            k.n.set(b.add(&k));
            if k.n.get() > 0 {
                self.g.drop_(&k, self.g.player.peek().a.m.x(), self.g.player.peek().a.m.y() + 1., self.g.player.peek().a.m.z(), 0., 2., 0.);
            }
        }
        self.dealt(m, s, n > 0, false);
    }
    pub fn dealt(&self, m: &Ref<Mob>, s: &Ref<Shop>, ok: bool, treasure: bool) {
        if !ok {
            self.g.sound.ui(&s!("nope"), 0.5, 1.);
            m.act(Gesture::SHRUG);
            return;
        }
        self.g.shops.put_quiet(m.npc_key(), s.state());
        m.set_trust(min(20., m.trust() + 0.5 * Skill::trust(&self.g.player.peek().stats) * (1. + self.g.player.peek().perks.of(perk::Bonus::TRUST))));
        self.g.player.peek().growth.gain(if treasure { 8. } else { 0.5 });
        self.g.sound.ui(&s!("coin"), 0.5, 1.);
        if treasure { self.g.sound.ui(&s!("goal"), 0.5, 1.); }
        self.bought.set(true);
        m.say(0.9);
        m.act(arr![Gesture::NOD, Gesture::GREET, Gesture::CLAP][(self.g.clock.get() * 7.) as i32 % 3]);
        self.g.player.peek().a.feel(if treasure { face::Feel::AWE } else { face::Feel::GLAD }, 1.5);
    }
}

