#[allow(unused_imports)]
use crate::prelude::*;

/// The book of how everything works: first steps, every material and recipe, the forge, creatures, fighting, building, towns, lands, the hero and the keys.
#[derive(Default)]
#[repr(C)]
pub struct Guide {
    pub m: Fin<Ref<Menu>>,
    pub chapter: Var<i32>,
    pub thing: Var<i32>,
    pub group: Var<i32>,
    pub by: Var<i32>,
    pub scroll: Var<f32>,
    pub reach: Var<f32>,
    pub find: Var<Str>,
    pub find2: Var<Str>,
}
impl rt::Obj for Guide {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 253, name: "hp.Guide", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.m, to); }
}
/// What all of `Guide` share.
#[derive(Default)]
pub struct GuideStatics {
    pub CHAPTERS: Fin<Arr<Str>>,
    pub BY: Fin<Arr<Str>>,
    pub rows: Var<List<Ref<Row>>>,
    // ------------------------------------------------------------ lands
    pub LAND: Fin<Arr<Arr<Str>>>,
    // ------------------------------------------------------------ pages of text
    /// Pages made of short cards: heading, text, and the thing shown beside it.
    pub TEXT: Fin<Arr<Arr<Arr<Any>>>>,
}
static GUIDE_STATICS: rt::shared::Statics<GuideStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Guide {
    pub const STEPS: i32 = 0;
    pub const THINGS: i32 = 1;
    pub const RECIPES: i32 = 2;
    pub const FORGE: i32 = 3;
    pub const BEASTS: i32 = 4;
    pub const FIGHT: i32 = 5;
    pub const BUILD: i32 = 6;
    pub const TOWNS: i32 = 7;
    pub const LANDS: i32 = 8;
    pub const HERO: i32 = 9;
    pub const KEYS: i32 = 10;
    pub const ROADS: i32 = 11;
    // ------------------------------------------------------------ materials
    pub const COLS: i32 = 9;
    pub const CELL: f32 = 70.;
    #[inline]
    pub fn st() -> &'static GuideStatics { GUIDE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static GuideStatics) {
        Fin::init(&st.CHAPTERS, arr![s!("First steps"), s!("Materials"), s!("Recipes"), s!("The forge"), s!("Creatures"), s!("Fighting"), s!("Building"),
            s!("Towns and trade"), s!("The lands"), s!("Your hero"), s!("Controls"), s!("Roads and maps")]);
        Fin::init(&st.BY, arr![s!("All"), s!("By hand"), s!("Workbench"), s!("Furnace"), s!("Potions")]);
        Fin::init(&st.LAND, arr![arr![s!("0"), s!("Soft hills full of flowers, sheep and villages. The safest place to begin, and the best soil.")],
            arr![s!("1"), s!("Birches and oaks stand close. Mushrooms grow in the shade, deer sleep here, and crypts hide under the roots.")], arr![s!("2"),
            s!("It is always autumn. Wood is plentiful, and boars dig for acorns.")], arr![s!("3"),
            s!("Pink cherry woods beside quiet water. Cherry planks are the prettiest there are.")], arr![s!("4"),
            s!("Dunes, red towers and sunken temples. Froststeel grows soft here, emberite feels at home.")], arr![s!("5"),
            s!("Golden grass to the horizon and lonely flat trees. Good riding wind for a glider.")], arr![s!("6"),
            s!("Giant leaves, warm rain, moss on every stone. Glowfruit hangs in the dark.")], arr![s!("7"),
            s!("Snow all year. Wolves hunt the deer, and ice vaults lie under the lakes. Wear wool.")], arr![s!("8"),
            s!("Dark pines on steep ground. Watchtowers of an older kingdom still stand here.")], arr![s!("9"),
            s!("The roof of the world. Froststeel grows in the cold rock, and starmetal near the very top.")], arr![s!("10"),
            s!("Palms, white sand and shells. Build a boat and see what lies behind the horizon: the sea leads to other continents.")], arr![s!("14"),
            s!("Willows with their feet in black water. Reeds, lilies, clay, and globs in the mist.")], arr![s!("15"),
            s!("Purple heather under a wide sky. Stone circles nobody remembers building.")], arr![s!("16"),
            s!("Trees as big as castles. Their wood is alive: heartwood mends itself.")], arr![s!("17"),
            s!("Rock painted in stripes by rivers long gone. Emberite glows in the cliffs.")], arr![s!("18"),
            s!("Mushrooms taller than houses light the night. Moonsilver sleeps beneath them.")], arr![s!("19"),
            s!("Fields of sunblooms that turn toward the light, and farms between them.")], arr![s!("13"),
            s!("Isles that float because of the skystone inside. Climb a hanging root, or glide from a peak. Skysilver grows only here.")], arr![s!("11"),
            s!("Under everything lie the great caves. Below them lava, nightglass and golems. Bring torches, and a way back.")]]);
        Fin::init(&st.TEXT, Arr::<Arr<Arr<Any>>>::new(Guide::st().CHAPTERS.len()));
        {
            Guide::st().TEXT.set(Guide::FIGHT, arr![arr![Any::of(s!("Blows that flow")),
                Any::of(s!("[Attack.] again and again: every style has its own chain, and the last blow is the strongest. Hold the button, or press [heavy], for a heavy attack that breaks a guard. [Lock] locks on to a foe, friend, pet or animal; flick the mouse for the next one.")), Any::of(Items::FANG)], arr![Any::of(s!("Guard and dodge")), Any::of(s!("Hold [use] to guard. Raise it just before a blow lands and the attacker stumbles. [Dodge] dodges: for a moment nothing can touch you.")), Any::of(Blocks::M_IRON)], arr![Any::of(s!("Stamina")), Any::of(s!("Sprinting, dodging, guarding, climbing and heavy blows use it. The green bar above your things shows what is left, the blue one your mana. When the green one is empty you are out of breath for a while, so stop a little earlier.")), Any::of(Items::TONIC)], arr![Any::of(s!("Ways of fighting")), Any::of(s!("F changes the style: a sword can be fought as a Wayfarer or a Duelist, bare hands as a Brawler or a Crane. Two daggers, great weapons, spears and guns each have styles of their own.")), Any::of(Items::BONES)], arr![Any::of(s!("What cuts what")), Any::of(s!("Blades cut jelly and flesh. Hammers and maces crush bone and stone. Points and bullets go through armor but slip between ribs. You are told when your weapon is a poor match.")), Any::of(Items::COPPER_BAR)], arr![Any::of(s!("Limbs")), Any::of(s!("A strong blade can take off an arm or a leg. A foe without its sword arm cannot strike with it, and one on the ground crawls.")), Any::of(Items::BONES)], arr![Any::of(s!("What the fallen carried")), Any::of(s!("Look at a fallen enemy and [use.]: weapons, armor and clothes can be taken straight off the body, and it lies there in underclothes. Take them before the body fades. Robbing the dead in front of people costs you their trust.")), Any::of(Items::HIDE)], arr![Any::of(s!("Long weapons and shields")), Any::of(s!("A halberd keeps enemies away and sweeps wide. A flail swings around a guard. A shield in the other hand stops arrows, too, when you hold [use].")), Any::of(Items::IRON_BAR)], arr![Any::of(s!("Guns")), Any::of(s!("Forge a pistol, rifle or scattergun at a workbench and carry shot or shells. Hold [use] to aim, [Reload] reloads, [Bash] strikes with the stock. Better metal means more rounds and faster fire.")), Any::of(Items::SHOT)], arr![Any::of(s!("Magic")), Any::of(s!("Read a spell book to learn a spell; read it again to make it stronger. G casts, T changes the spell. Magic comes back by itself, faster with a clear mind.")), Any::of(Items::BOOK0)], arr![Any::of(s!("Fire and frost")), Any::of(s!("Fire keeps burning for a while, frost slows to a crawl. Emberite goes cold in water and snow, froststeel softens in hot lands.")), Any::of(Items::RUBY_GEM)], arr![Any::of(s!("Falling back")), Any::of(s!("Foes lose sight of you behind walls and in the dark. Crouching halves how far they notice you. When you fall, a tombstone keeps your bag until you come back.")), Any::of(Items::GLIDER)]]);
            Guide::st().TEXT.set(Guide::BUILD, arr![arr![Any::of(s!("Block by block")),
                Any::of(s!("Take a block in hand and [use.]. Blocks from your bag are always crisp and straight, even soil and stone. [Pick] takes the kind of block you look at.")), Any::of(Blocks::P_OAK)], arr![Any::of(s!("Quick building")), Any::of(s!("[Build] opens the building bar: walls, floors, roofs, stairs, rooms and whole houses. Click once for the first corner and again for the second.")), Any::of(Blocks::BENCH)], arr![Any::of(s!("Flush with the land")), Any::of(s!("Rooms and houses settle into the ground by themselves. Foundations reach down on slopes and the soil is smoothed up to the walls, so nothing floats.")), Any::of(Blocks::COBBLE)], arr![Any::of(s!("Undo")), Any::of(s!("[Undo] takes back the last thing you built, and you get every block back.")), Any::of(Blocks::GLASS)], arr![Any::of(s!("Shapes")), Any::of(s!("Hold a block and press [shape]: every material comes in 28 shapes, from slabs, stairs and slopes to arches, round pillars, window frames and domes. Many go exactly where you click: a side, a corner, the upper half.")), Any::of(Blocks::MARBLE)], arr![Any::of(s!("Arches and towers")), Any::of(s!("Two arches facing each other span an opening. Round pillars and poles lie down when you put them on a wall. Diagonal walls and roof corners make towers, a point or a dome finishes them.")), Any::of(Blocks::BR_STONE)], arr![Any::of(s!("Anything can decorate")), Any::of(s!("Press [decor] with any item in hand to put it down as decoration, on floors, walls, ceilings and tables. [Wheel] turns it, [extra] and [wheel] change its size, [Shape] stands it up or lays it flat, [Lineup] lines it up.")), Any::of(Items::RELIC)], arr![Any::of(s!("Taking it back")), Any::of(s!("[Use>] a decoration to have it back in your bag. If what it stands on is taken away, it falls down as an item. Lanterns and torches give light at any size.")), Any::of(Blocks::LANTERN)], arr![Any::of(s!("Roofs and corners")), Any::of(s!("Roof tiles become slopes by themselves. Corners and valleys join up when roofs meet.")), Any::of(Blocks::ROOF_RED)], arr![Any::of(s!("Making it a home")), Any::of(s!("A bed lets you sleep through the night and wake up here. Every night in a bed leaves you well rested for 30 minutes: stronger, faster, and healing by yourself. Chests hold what you cannot carry. Monsters do not appear where lamps or torches light the ground.")), Any::of(Blocks::BED)], arr![Any::of(s!("A home that lives")), Any::of(s!("Carpenters sell furniture from Hearthvale, and a workbench makes it: hutches and cupboards hold as much as a chest, ranges and hearths cook, a churn, a baker's island and a spindle wheel make one thing into another. Everything does something when you [use] it.")), Any::of(Home::id(&s!("Honeycomb Hutch")))], arr![Any::of(s!("Once a day")), Any::of(s!("An apple arbor, a berry barrow, a bee bath, a duck house, a pigeon loft, an otter dock and a tea table give you something every day. A wishing well takes a pesoGem and sometimes answers.")), Any::of(Home::id(&s!("Apple Arbor")))], arr![Any::of(s!("Well rested, longer")), Any::of(s!("The more different pieces of furniture stand near your bed, the longer a night's rest helps: 30 minutes in a bare room, an hour in a real home.")), Any::of(Home::id(&s!("Meadow Bed")))], arr![Any::of(s!("Out of old places")), Any::of(s!("Crypts, towers and forts have furniture of their own: an urn or a tithe coffer still holds what somebody left, a bone altar enchants, a reliquary blesses. Break a piece and take it home.")), Any::of(Home::id(&s!("Saint Reliquary")))], arr![Any::of(s!("Chests that help")), Any::of(s!("At a workbench you can use everything that lies in your own chests within ten steps. Stow in chests puts away whatever they already hold, and never touches the bar at the bottom.")), Any::of(Blocks::CHEST)], arr![Any::of(s!("Busy hands")), Any::of(s!("When the last block in your hand is placed, the next stack comes out of the bag. Digging takes the right tool from the bar and gives you back what you held. [Onward] keeps you walking. All of this can be switched off under Options, Game.")), Any::of(Blocks::P_OAK)], arr![Any::of(s!("Workshops")), Any::of(s!("A workbench opens more recipes and the forge. A furnace smelts ore and cooks. A cauldron brews potions. An Enchanter, made at the workbench, enchants weapons, tools and armor.")), Any::of(Blocks::FURNACE)], arr![Any::of(s!("Details")), Any::of(s!("Tables, rugs, banners, flower boxes, shutters, beams, hanging signs: look under Furniture in the materials, or click through a villager's house for ideas.")), Any::of(Props::LAMPPOST)]]);
            Guide::st().TEXT.set(Guide::TOWNS, arr![arr![Any::of(s!("Everybody is somebody")),
                Any::of(s!("Villagers have a name, an age and a job. They get up, work, eat, chat and go home at night, and they remember what you did for them.")), Any::of(Items::BREAD)], arr![Any::of(s!("The lizard folk")), Any::of(s!("Seven feet tall, beaded all over and fond of company. Their villages lie deep under gentle land: look for a stone arch with five coloured stones and take the stairs. Masons, light growers, well keepers, potters and an elder live there and trade like anybody else. Raise a hand against one and all of them will rise: they fight with weapons as you do, sweep whoever comes close off their feet with the tail, and their bite is poisonous. Leave, and they calm down.")), Any::of(Blocks::GLOWCAP)], arr![Any::of(s!("Buying and selling")), Any::of(s!("[Use>] somebody to talk. The job decides what is bought and sold: smiths take metal, tailors wool, herbalists flowers. Stock changes from day to day, and now and then a merchant has something extremely rare.")), Any::of(Items::PESO)], arr![Any::of(s!("pesoGems")), Any::of(s!("Mine them, find them in chests, or win them. Their colour tells their worth: white 1, green 5, blue 20, purple 100, golden 500.")), Any::of(Items::PESO)], arr![Any::of(s!("Promises")), Any::of(s!("A golden mark means somebody needs help. Promise it with a click, keep it, and you get more than money: people teach recipes and enchantments to those they trust.")), Any::of(Items::RELIC)], arr![Any::of(s!("Walls and guards")), Any::of(s!("Towns have fences or walls, gates that close at night, and guards who fight whatever threatens the people. Knock at a closed gate.")), Any::of(Blocks::LANTERN)], arr![Any::of(s!("Raids")), Any::of(s!("Monsters come for a town some nights. The bell rings and everyone runs for the main hall. Stand with the guards and the whole town will know your name.")), Any::of(Blocks::TORCH)], arr![Any::of(s!("A bad name")), Any::of(s!("Hurt people and the whole town remembers. Nobody asks you for help any more, the guards keep the gate closed, and in the end they draw their weapons. Kept promises and won raids mend it.")), Any::of(Items::IRON_BAR)], arr![Any::of(s!("The main hall")), Any::of(s!("Every town has one, with an elder, guards and a scribe who sells books. Ask around: people tell of old places near by, and then you find them on your map.")), Any::of(Blocks::SHELF)]]);
            Guide::st().TEXT.set(Guide::ROADS, arr![arr![Any::of(s!("The map")), Any::of(s!("Press [map]. Click sets a goal, right click marks a place, the wheel zooms. Land you have not seen is pale. Everything people tell you about shows up here.")), Any::of(Props::MAPTABLE)], arr![Any::of(s!("The map of the caves")), Any::of(s!("It draws itself while you walk below the ground: blue is water, orange is lava, green is daylight. Caves lie above each other, so look higher or lower.")), Any::of(Blocks::TORCH)], arr![Any::of(s!("Your own marks")), Any::of(s!("Press [mark] to mark the spot you stand on. On the map you can give a mark a name and a colour, make it your goal, or take it away.")), Any::of(Items::RELIC)], arr![Any::of(s!("Travelling")), Any::of(s!("Choose a mark, your home, a tombstone or any place you have been to, and travel there in a cloud of glitter. Not while somebody is after you.")), Any::of(Items::PESO)], arr![Any::of(s!("If you fall")), Any::of(s!("A tombstone stands where you fell and keeps everything that was in your bag. What you wear stays on. Go back, touch the stone, and all of it is yours again.")), Any::of(Props::STATUE)], arr![Any::of(s!("Travellers")), Any::of(s!("People walk from town to town. Peddlers trade, and all of them have seen things: ask for news, and a castle or an old shrine appears on your map. Now and then one needs help.")), Any::of(Items::BREAD)], arr![Any::of(s!("Quick fingers")), Any::of(s!("Some travellers care more for your bag than for the road. They only come close while you look away. If one takes something, hit them once and they let go of it.")), Any::of(Items::PESO)], arr![Any::of(s!("Robbers")), Any::of(s!("They step into your way and ask. Pay, fight, or look them in the eye: strength, charisma, experience and a fine blade make them think twice. If they win, they keep the best thing you had, and wait near your tombstone.")), Any::of(Items::IRON_BAR)], arr![Any::of(s!("Castles and towers")), Any::of(s!("Living castles have a lord with a wish, and a bed for friends. Fallen ones are held by those who never went home; beat their captain and the castle is yours. Watchtowers and lighthouses have a telescope that opens the map.")), Any::of(Blocks::BR_STONE)], arr![Any::of(s!("The highest peaks")), Any::of(s!("On the very highest summits there is always something: a dragon on its hoard, a forge for fallen stars, or somebody wise who likes the quiet.")), Any::of(Items::RAW_STAR)], arr![Any::of(s!("Hives")), Any::of(s!("Deep below some caves the walls turn to wax. Skitters and their queen live there. They want nothing but to be left alone, or honey, and they guard royal jelly.")), Any::of(Items::ROYALJELLY)], arr![Any::of(s!("Dungeons in the deep")), Any::of(s!("Follow a cave far enough and you may find a door that nobody has opened for a very long time. Listen: they are not silent.")), Any::of(Blocks::LANTERN)]]);
            Guide::st().TEXT.set(Guide::HERO, arr![arr![Any::of(s!("Five skills")),
                Any::of(s!("Strength, dexterity, constitution, intelligence and charisma. There are no classes: one hero can learn everything. Hold the mouse over a skill on the character page (E, then 1) to see what each point does.")), Any::of(Items::IRON_BAR)], arr![Any::of(s!("Levels")), Any::of(s!("Everything you do for the first time, every fight and every promise teaches you. A new level gives half a heart, 10 stamina or 10 magic and one of three cards. Every level takes longer than the last; 50 is the highest.")), Any::of(Items::STAR_BAR)], arr![Any::of(s!("Cards")), Any::of(s!("You carry 10 different cards at first, 15 from level 15, 20 from 25, 25 from 35 and 30 at 50. Copies share a place. Some raise your skills, some bring an animal, an ability on [ability] or a guardian spirit. Right-click puts one aside.")), Any::of(Items::LUMINITE_GEM)], arr![Any::of(s!("Trading cards")), Any::of(s!("Villagers with a shop have cards too, mostly about their own trade; peddlers have the most. Open Cards when you talk to them: buy one, sell one, or swap yours for theirs.")), Any::of(Items::PESO)], arr![Any::of(s!("Guardian spirits")), Any::of(s!("A spirit stands behind you and fights in its own way. H changes which one is with you. They came from somebody, and the notes in your journal tell from whom.")), Any::of(Items::CORE)], arr![Any::of(s!("Armor and clothes")), Any::of(s!("Put them on in the bag. Each material keeps out something else: emberite stops fire, froststeel stops cold, leather is light, starmetal stops nearly everything but is heavy.")), Any::of(Items::HIDE)], arr![Any::of(s!("The upgrade tree")), Any::of(s!("At a workbench or an anvil, open Upgrades. Weapons, tools and armor grow from step to step, and each step asks for its own materials. Fire, ice and shadow stand at the very end: they need hearts, which only the strongest creatures and places give.")), Any::of(Items::EMBER_BAR)], arr![Any::of(s!("Seeing yourself")), Any::of(s!("[Camera] changes the camera: far away, close, and through your own eyes. [Zoom] with [wheel], or [closer] and [away], moves it freely.")), Any::of(Items::GLIDER)], arr![Any::of(s!("Rarity")), Any::of(s!("Common, uncommon, rare, very rare, legendary. Things glow in the colour of their rarity, in your bag and on the ground. Rare ones carry a power, legendary ones two and a name.")), Any::of(Items::DIAMOND_GEM)], arr![Any::of(s!("Potions")), Any::of(s!("Put ingredients in a cauldron. Books, notes and people teach recipes, but you may also just try. A drink you know shows its recipe in the journal.")), Any::of(Blocks::GLOWCAP)], arr![Any::of(s!("Enchantments")), Any::of(s!("Everything you do earns Enchantment Points, the violet number at the right end of your belt. Make an Enchanter at the workbench and spend them: twenty enchantments, up to five levels each, on anything you hold or wear. Powers of rare things that you have learned can be bound there too.")), Any::of(Items::AMBER_GEM)], arr![Any::of(s!("Climbing and gliding")), Any::of(s!("Hold forward against a wall to climb while stamina lasts. With a glider in your bag, press [jump] in the air.")), Any::of(Items::GLIDER)], arr![Any::of(s!("Water")), Any::of(s!("You can swim and dive until your breath runs out. A boat carries you across the sea; [Sprint] sets its sail.")), Any::of(Items::BOAT)]]);
        }
    }
    pub fn new(m: &Ref<Menu>) -> Ref<Guide> {
        let it = Ref::<Guide>::alloc(); it.construct(m); it
    }
    pub fn construct(&self, m: &Ref<Menu>) {
        self.thing.set(Items::STICK);
        self.find.set(s!(""));
        self.find2.set(s!(""));
        Fin::init(&self.m, m.clone());
    }
    pub fn u(&self) -> Ref<Ui> { self.m.ui() }
    pub fn g(&self) -> Ref<Game> { self.m.game() }
    /// Opens the page about a voxel, or the last page when it is 0.
    pub fn at(&self, v: i32) {
        if v == 0 { return; }
        let id: i32 = Blocks::what(v);
        self.chapter.set(Guide::THINGS);
        self.group.set(0);
        self.find.set(s!(""));
        self.scroll.set(0.);
        let got: Arr<i32> = Facts::given(v);
        if Facts::group(id) > 0 && !Items::st().DEF[id].is_null() { self.thing.set(id); } else if got.len() > 0 { self.thing.set(got[0]); } else { return; }
        let mut k: i32 = 0;
        for i in Facts::all().iter() {
            if i == self.thing.get() { break; }
            k += 1;
        }
        self.scroll.set(rt::names::max(0., (k / Guide::COLS) as f32 * Guide::CELL - 240.));
    }
    pub fn at_1(&self, k: actor::Kind) {
        self.chapter.set(Guide::BEASTS);
        self.scroll.set(0.);
        let mut i: i32 = 0;
        for b in Guide::beasts().iter() {
            if b == k { self.scroll.set(rt::names::max(0, i / 2 * 284 - 60) as f32); }
            i += 1;
        }
    }
    pub fn show(&self, c: i32) {
        if self.chapter.get() != c { self.scroll.set(0.); }
        self.chapter.set(c);
        self.m.unfocus();
    }
    /// Draws the open page; true when the reader closes the book.
    pub fn draw(&self, W: f32, H: f32) -> bool {
        let u: Ref<Ui> = self.u();
        let w: f32 = min(1500., W - 40.);
        let h: f32 = 900.;
        let x: f32 = W / 2. - w / 2.;
        let y: f32 = H / 2. - h / 2.;
        self.m.frame(x, y, w, h, &Str::NULL);
        let lw: f32 = 230.;
        let mut q: f32 = y + 78.;
        u.label(&s!("Guide"), x + 36., y + 56., 34., Hud::CREAM, 0., 1);
        for i in 0..Guide::st().CHAPTERS.len() {
            let on: bool = i == self.chapter.get();
            let o: bool = self.m.over(x + 28., q, lw, 46.);
            u.panel(x + 28., q, lw, 46., 11., if on { 0xf0305058_u32 as i32 } else if o { 0xe02c3a42_u32 as i32 } else { 0x80121a20_u32 as i32 },
                if on { Hud::TEAL } else { 0x40d9b468 }, (if on { 2 } else { 1 }) as f32);
            u.text(&Guide::st().CHAPTERS[i].clone(), x + 46., q + 30., 19., if on { Hud::TEAL } else { Hud::CREAM }, 0., 0);
            if self.m.pressed(&cat!("Guide: ", Guide::st().CHAPTERS[i].clone()), x + 28., q, lw, 46.) { self.show(i); }
            q += 54.;
        }
        let done: bool = self.m.button(&s!("Close"), x + 28., y + h - 76., lw, 46., true);
        let cx: f32 = x + lw + 64.;
        let cy: f32 = y + 34.;
        let cw: f32 = w - lw - 100.;
        let ch: f32 = h - 68.;
        self.scroll.set(rt::names::max(0., min(rt::names::max(0., self.reach.get()), self.scroll.get() - self.g().win.wheel.get() as f32 * 70.)));
        self.reach.set(0.);
        match self.chapter.get() {
            Guide::STEPS => { self.steps(cx, cy, cw, ch); }
            Guide::THINGS => { self.things(cx, cy, cw, ch); }
            Guide::RECIPES => { self.recipes(cx, cy, cw, ch); }
            Guide::FORGE => { self.forge(cx, cy, cw, ch); }
            Guide::BEASTS => { self.creatures(cx, cy, cw, ch); }
            Guide::LANDS => { self.lands(cx, cy, cw, ch); }
            Guide::KEYS => { self.keys(cx, cy, cw, ch); }
            _ => { self.cards(&Guide::st().TEXT[self.chapter.get()].clone(), cx, cy, cw, ch); }
        }
        done
    }
    // ------------------------------------------------------------ pieces
    pub fn bar(&self, x: f32, y: f32, h: f32) {
        if self.reach.get() <= 1. { return; }
        let k: f32 = h / (h + self.reach.get());
        let t: f32 = self.scroll.get() / self.reach.get();
        self.u().rect(x, y, 6., h, 3., 0x60202c34);
        self.u().rect(x, y + (h - h * k) * t, 6., h * k, 3., 0xb0d9b468_u32 as i32);
    }
    pub fn icon(&self, id: i32, n: i32, x: f32, y: f32, s: f32, on: bool) {
        let u: Ref<Ui> = self.u();
        let o: bool = self.m.over(x, y, s, s);
        u.panel(x, y, s, s, 9., if on { 0xf0305058_u32 as i32 } else if o { 0xe02c3a42_u32 as i32 } else { 0xc0121a20_u32 as i32 },
            if on { Hud::TEAL } else if o { Hud::CREAM } else { 0x50d9b468 }, if on { 2.2 } else { 1.2 });
        u.icon(self.g().gear.icon_1(id), x + 4., y + 4., s - 8., 0xffffffff_u32 as i32);
        if n > 1 { u.label(&cat!(n), x + s - 5., y + s - 6., s * 0.30, Hud::CREAM, 1., 0); }
    }
    /// Small round buttons in a row; returns the chosen one.
    pub fn chips(&self, o: &Arr<Str>, mut sel: i32, x: f32, mut y: f32, max: f32) -> i32 {
        let u: Ref<Ui> = self.u();
        let mut q: f32 = x;
        for i in 0..o.len() {
            let w: f32 = u.width(&o[i].clone(), 16., 0) + 24.;
            if q + w > x + max {
                q = x;
                y += 36.;
            }
            let on: bool = i == sel;
            let v: bool = self.m.over(q, y, w, 30.);
            u.panel(q, y, w, 30., 15., if on { 0xf0305058_u32 as i32 } else if v { 0xe02c3a42_u32 as i32 } else { 0x90121a20_u32 as i32 },
                if on { Hud::TEAL } else { 0x50d9b468 }, if on { 1.8 } else { 1. });
            u.text(&o[i].clone(), q + w / 2., y + 21., 16., if on { Hud::TEAL } else { Hud::CREAM }, 0.5, 0);
            if self.m.pressed(&cat!("Show ", o[i].clone()), q, y, w, 30.) {
                sel = i;
                self.scroll.set(0.);
            }
            q += w + 7.;
        }
        sel
    }
    pub fn owned(&self, id: i32) -> i32 {
        let g: Ref<Game> = self.g();
        if g.player.peek().is_null() || g.state.get() != Game::PLAY { return 0; }
        let mut n: i32 = 0;
        for s in g.player.peek().bag.s.slice() {
            if !s.is_null() && s.tool.peek().is_null() && s.wear.peek().is_null() && Items::fits(id, s.id.get()) { n += s.n.get(); }
        }
        n
    }
    pub fn has(text: &Str, part: &Str) -> bool { part.is_blank() || text.to_lower_case().contains(&part.trim().to_lower_case()) }
    /// Goes to the page of a thing when it is clicked, and shows its name.
    pub fn link(&self, id: i32, x: f32, y: f32, s: f32) {
        if self.m.over(x, y, s, s) { self.m.tell(&Items::st().DEF[id].name, &s!("Click to read about it"), Rarity::NULL); }
        if self.m.pressed(&cat!("Thing ", Items::st().DEF[id].clone().name), x, y, s, s) {
            self.thing.set(id);
            self.chapter.set(Guide::THINGS);
            self.group.set(0);
            self.find.set(s!(""));
            let mut k: i32 = 0;
            for i in Facts::all().iter() {
                if i == id { break; }
                k += 1;
            }
            self.scroll.set(rt::names::max(0., (k / Guide::COLS) as f32 * Guide::CELL - 240.));
        }
    }
    // ------------------------------------------------------------ first steps
    pub fn steps(&self, x: f32, y: f32, w: f32, h: f32) {
        let u: Ref<Ui> = self.u();
        let g: Ref<Game> = self.g();
        let play: bool = g.state.get() == Game::PLAY;
        u.label(&s!("First steps"), x, y + 24., 30., Hud::CREAM, 0., 1);
        let mut n: i32 = 0;
        for s in Game::st().GOALS.slice() {
            if g.done.contains(&s[0].clone()) { n += 1; }
        }
        u.text(&(if play { cat!(n, " of ", Game::st().GOALS.len(), " done. Every first time teaches your hero something.") } else { s!("What to try first, in any order you like.") }), x, y + 54., 17., Hud::DIM, 0., 0);
        let cw: f32 = (w - 30.) / 2.;
        let top: f32 = y + 76.;
        let hh: f32 = h - 84.;
        let rows: i32 = (Game::st().GOALS.len() + 1) / 2;
        self.reach.set(rt::names::max(0., (rows * 60) as f32 - hh));
        u.clip(x - 4., top, w + 8., hh);
        for i in 0..Game::st().GOALS.len() {
            let a: f32 = x + (i / rows) as f32 * (cw + 20.);
            let b: f32 = top + (i % rows * 60) as f32 - self.scroll.get();
            if b < top - 60. || b > top + hh { continue; }
            let ok: bool = g.done.contains(&Game::st().GOALS[i][0].clone());
            u.panel(a, b, cw, 52., 11., 0xa0101619_u32 as i32, if ok { 0x9067e8d8_u32 as i32 } else { 0x40d9b468 }, 1.2);
            u.ring(a + 27., b + 26., 11., if ok { 11. } else { 2.5 }, 1., if ok { Hud::TEAL } else { 0x90d9b468_u32 as i32 }, 0);
            if ok { u.text(&s!("✓"), a + 27., b + 33., 18., 0xff10181c_u32 as i32, 0.5, 0); }
            u.wrap(&Game::st().GOALS[i][1].clone(), a + 52., b + (if u.width(&Game::st().GOALS[i][1].clone(), 17., 0) > cw - 66. { 22 } else { 32 }) as f32,
                cw - 66., 17., if ok { Hud::DIM } else { Hud::CREAM }, 0);
        }
        u.no_clip();
        self.bar(x + w - 2., top, hh);
    }
    pub fn things(&self, x: f32, y: f32, w: f32, h: f32) {
        let u: Ref<Ui> = self.u();
        let dw: f32 = 420.;
        let gw: f32 = w - dw - 34.;
        self.find.set(self.m.edit(&s!("Search"), &self.find.get(), 40, x, y + 26., 260., 24));
        self.group.set(self.chips(&Facts::st().GROUPS, self.group.get(), x + 276., y + 22., gw - 276.));
        let top: f32 = y + 98.;
        let hh: f32 = h - 104.;
        let cell: f32 = min(Guide::CELL, gw / Guide::COLS as f32);
        let l: List<i32> = List::new();
        for i in Facts::all().iter() {
            if (self.group.get() == 0 || Facts::group(i) == self.group.get()) && Guide::has(&Items::st().DEF[i].name, self.find.peek()) { l.add(i); }
        }
        self.reach.set(rt::names::max(0., ((l.size() + Guide::COLS - 1) / Guide::COLS) as f32 * Guide::CELL - hh + 8.));
        if self.scroll.get() > self.reach.get() { self.scroll.set(self.reach.get()); }
        u.clip(x - 2., top, gw + 8., hh);
        {
            let mut i: i32 = 0;
            while i < l.size() {
                'c1: {
                    let a: f32 = x + (i % Guide::COLS) as f32 * cell;
                    let b: f32 = top + (i / Guide::COLS) as f32 * Guide::CELL - self.scroll.get();
                    if b < top - Guide::CELL || b > top + hh { break 'c1; }
                    let id: i32 = l.get(i);
                    self.icon(id, 1, a, b, cell - 8., id == self.thing.get());
                    if b > top - 20. && self.m.over(a, b, cell - 8., cell - 8.) {
                        self.m.tell(&Items::st().DEF[id].name, &Facts::st().GROUPS[Facts::group(id)].clone(), Rarity::NULL);
                    }
                    if b > top - 20. && b < top + hh - 30. && self.m.pressed(&cat!("Thing ", Items::st().DEF[id].clone().name), a, b, cell - 8.,
                        cell - 8.) { self.thing.set(id); }
                }
                i += 1;
            }
        }
        u.no_clip();
        if l.is_empty() { u.text(&s!("Nothing has that name."), x + 8., top + 34., 19., Hud::DIM, 0., 0); }
        self.bar(x + gw + 6., top, hh);
        self.about(self.thing.get(), x + gw + 34., y, dw, h);
    }
    pub fn block(id: i32) -> i32 {
        match id {
            Items::COALS => { Blocks::COAL }
            Items::RAW_COPPER => { Blocks::COPPER }
            Items::RAW_IRON => { Blocks::IRON }
            Items::RAW_GOLD => { Blocks::GOLD }
            Items::RUBY_GEM => { Blocks::RUBY }
            Items::SAPPHIRE_GEM => { Blocks::SAPPHIRE }
            Items::DIAMOND_GEM => { Blocks::DIAMOND }
            Items::LUMINITE_GEM => { Blocks::LUMINITE }
            Items::AMBER_GEM => { Blocks::AMBER }
            Items::NIGHTSHARD => { Blocks::NIGHTGLASS }
            Items::RAW_EMBER => { Blocks::EMBERITE }
            Items::RAW_FROST => { Blocks::FROSTSTEEL }
            Items::RAW_MOON => { Blocks::MOONSILVER }
            Items::RAW_SKY => { Blocks::SKYSILVER }
            Items::RAW_STAR => { Blocks::STARMETAL }
            Items::PESO => { Blocks::PESO_ORE }
            Items::FIBER => { Blocks::TALLGRASS }
            Items::SHROOM => { Blocks::MUSHROOM }
            Items::BERRIES => { Blocks::BERRY }
            _ => { if Blocks::block(id) { id } else { 0 } }
        }
    }
    pub fn about(&self, id: i32, x: f32, y: f32, w: f32, h: f32) {
        let u: Ref<Ui> = self.u();
        let d: Ref<items::Def> = Items::st().DEF[id].clone();
        u.panel(x, y, w, h, 16., 0xa0101619_u32 as i32, 0x70d9b468, 1.4);
        u.panel(x + 18., y + 18., 84., 84., 14., 0xe0121a20_u32 as i32, 0x90d9b468_u32 as i32, 1.4);
        u.icon(self.g().gear.icon_1(id), x + 24., y + 24., 72., 0xffffffff_u32 as i32);
        u.label(&d.name, x + 118., y + 52., (if u.width(&d.name, 26., 1) > w - 134. { 20 } else { 26 }) as f32, Hud::CREAM, 0., 1);
        let have: i32 = self.owned(id);
        u.text(&cat!(Facts::st().GROUPS[rt::names::max(0, Facts::group(id))].clone(), if have > 0 { cat!("   you have ", have) } else { s!("") }), x + 118., y
            + 80., 16., Hud::GOLD, 0., 0);
        let mut q: f32 = y + 136.;
        let a: f32 = x + 20.;
        let tw: f32 = w - 40.;
        if !d.about.is_empty() { q = u.wrap(&d.about, a, q, tw, 17., Hud::CREAM, 0) + 8.; }
        let f: Arr<f32> = Items::st().FOOD[id].clone();
        if !f.is_null() { q = self.line(&s!("Eaten"), &say!(&s!("%.0f health, %.0f stamina"), f[0] * 2., f[1]), a, q, tw); }
        let s: Str = Facts::where_(id);
        if !s.is_null() { q = self.line(&s!("Found"), &s, a, q, tw); }
        let b: i32 = Guide::block(id);
        if b > 0 { q = self.line(&s!("Tool"), &Facts::tool(b), a, q, tw); }
        let melt: i32 = Items::smelt(id);
        let fuel: i32 = Items::fuel(id);
        if fuel > 0 {
            q = self.line(&s!("Burns"), &cat!("Smelts ", fuel, if fuel == 1 { s!(" thing") } else { s!(" things") }, " in a furnace"), a, q, tw);
        }
        for e in Materials::st().HEADS.iter() {
            if e.item == id {
                q = self.line(&s!("Heads"), &cat!(e.name, ": ", Facts::low(&e.good), ". ", e.bad), a, q, tw);
                break;
            }
        }
        for e in Materials::st().HANDLES.iter() {
            if e.item == id {
                q = self.line(&s!("Handles"), &cat!(e.good, ". ", e.bad), a, q, tw);
                break;
            }
        }
        for e in Materials::st().GUARDS.iter() {
            if e.item == id {
                q = self.line(&s!("Armor"), &cat!(e.name, ": ", Facts::low(&e.good), ". ", e.bad), a, q, tw);
                break;
            }
        }
        for e in Items::st().GEMS.iter() {
            if e.item == id && id != 0 {
                q = self.line(&s!("As a gem"), &Facts::cap(&e.about), a, q, tw);
                break;
            }
        }
        let uses: List<i32> = List::new();
        let made: List<Ref<items::Recipe>> = List::new();
        for r in Items::st().RECIPES.iter() {
            if r.out == id { made.add(r.clone()); }
            for i in r.in_.slice() {
                if Items::fits(i[0], id) && !uses.contains(&r.out) { uses.add(r.out); }
            }
        }
        if melt > 0 { uses.insert(0, melt); }
        let mut from: i32 = 0;
        for e in Items::st().SMELT.slice() {
            if e[1] == id { from = e[0]; }
        }
        q += 6.;
        let end: f32 = y + h - 20.;
        if !made.is_empty() || from > 0 {
            u.text(&s!("Made from"), a, q, 17., Hud::GOLD, 0., 1);
            q += 12.;
            for r in made.iter() {
                if q > end - 60. { break; }
                let mut c: f32 = a;
                for i in r.in_.iter() {
                    self.icon(Items::show(i[0]), i[1], c, q, 48., false);
                    self.link(Items::show(i[0]), c, q, 48.);
                    c += 54.;
                }
                u.text(&cat!(if r.n > 1 { cat!("makes ", r.n, ", ") } else { s!("") }, if r.bench { s!("at a workbench") } else { s!("by hand") }), c + 8., q
                    + 30., 16., Hud::DIM, 0., 0);
                q += 56.;
            }
            if from > 0 && q < end - 60. {
                self.icon(from, 1, a, q, 48., false);
                self.link(from, a, q, 48.);
                u.text(&s!("in a furnace"), a + 62., q + 30., 16., Hud::DIM, 0., 0);
                q += 56.;
            }
            q += 14.;
        }
        if !uses.is_empty() && q < end - 60. {
            u.text(&s!("Used for"), a, q, 17., Hud::GOLD, 0., 1);
            q += 12.;
            let per: i32 = (tw / 54.) as i32;
            let mut i: i32 = 0;
            for o in uses.iter() {
                let cy: f32 = q + (i / per * 54) as f32;
                if cy > end - 48. { break; }
                self.icon(o, 1, a + (i % per * 54) as f32, cy, 48., false);
                self.link(o, a + (i % per * 54) as f32, cy, 48.);
                i += 1;
            }
        }
    }
    pub fn line(&self, k: &Str, v: &Str, x: f32, y: f32, w: f32) -> f32 {
        self.u().text(k, x, y, 16., Hud::GOLD, 0., 0);
        self.u().wrap(v, x + 82., y, w - 82., 16., Hud::CREAM, 0) + 5.
    }
    pub fn rows() -> List<Ref<Row>> {
        if !Guide::st().rows.peek().is_null() { return Guide::st().rows.get(); }
        Guide::st().rows.set(List::new());
        for r in Items::st().RECIPES.look() { Guide::st().rows.peek().add(Row::new(r.out, r.n, &r.in_, if r.bench { 2 } else { 1 })); }
        for s in Items::st().SMELT.slice() { Guide::st().rows.peek().add(Row::new(s[1], 1, &arr![arr![s[0], 1]], 3)); }
        Guide::st().rows.peek().add(Row::new(Items::COALS, 1, &arr![arr![Items::ANYLOG, 1]], 3));
        for b in Brew::st().ALL.iter() { Guide::st().rows.peek().add(Row::new(b.item(), Brew::BOTTLES, &b.in_, 4)); }
        Guide::st().rows.get()
    }
    pub fn recipes(&self, x: f32, y: f32, w: f32, h: f32) {
        let u: Ref<Ui> = self.u();
        let g: Ref<Game> = self.g();
        self.find2.set(self.m.edit(&s!("Search for a thing or an ingredient"), &self.find2.get(), 41, x, y + 26., 340., 24));
        self.by.set(self.chips(&Guide::st().BY, self.by.get(), x + 360., y + 34., w - 360.));
        let top: f32 = y + 92.;
        let hh: f32 = h - 98.;
        let cw: f32 = (w - 34.) / 2.;
        let l: List<Ref<Row>> = List::new();
        for r in Guide::rows().iter() {
            if self.by.get() > 0 && r.by != self.by.get() { continue; }
            let mut ok: bool = Guide::has(&Items::st().DEF[r.out].name, self.find2.peek());
            if !ok {
                for i in r.in_.slice() { ok |= Guide::has(&Items::want(i[0]), self.find2.peek()) && self.known(&r); }
            }
            if ok { l.add(r.clone()); }
        }
        self.reach.set(rt::names::max(0., ((l.size() + 1) / 2 * 80) as f32 - hh));
        if self.scroll.get() > self.reach.get() { self.scroll.set(self.reach.get()); }
        u.clip(x - 2., top, w + 6., hh);
        {
            let mut k: i32 = 0;
            while k < l.size() {
                'c2: {
                    let r: Ref<Row> = l.get(k);
                    let a: f32 = x + (k % 2) as f32 * (cw + 20.);
                    let b: f32 = top + (k / 2 * 80) as f32 - self.scroll.get();
                    if b < top - 80. || b > top + hh { break 'c2; }
                    let know: bool = self.known(&r);
                    let mut can: bool = know && g.state.get() == Game::PLAY;
                    if can {
                        for i in r.in_.slice() { can &= self.owned(i[0]) >= i[1]; }
                    }
                    let in_: bool = b > top - 20. && b < top + hh - 40.;
                    u.panel(a, b, cw, 72., 12., 0xa0101619_u32 as i32, if can { 0xa067e8d8_u32 as i32 } else { 0x40d9b468 }, if can { 1.8 } else { 1.2 });
                    self.icon(r.out, r.n, a + 9., b + 9., 54., false);
                    if in_ && Facts::group(r.out) > 0 { self.link(r.out, a + 9., b + 9., 54.); }
                    let name: Str = Items::st().DEF[r.out].clone().name.clone();
                    u.text(&name, a + 74., b + 30., 19., Hud::CREAM, 0., 0);
                    u.text(&(if r.by == 4 { s!("Cauldron") } else if r.by == 3 { s!("Furnace, with coal or wood") } else if r.by == 2 { s!("Workbench") } else { s!("By hand") }), a + 74., b + 53., 15., Hud::DIM, 0., 0);
                    let mut c: f32 = a + cw - 12. - (r.in_.len() * 56) as f32;
                    if !know {
                        u.text(&s!("Not learned yet. Look for books and teachers"), a + cw - 14., b + 42., 15., Hud::DIM, 1., 0);
                        break 'c2;
                    }
                    for i in r.in_.iter() {
                        let s: i32 = Items::show(i[0]);
                        self.icon(s, i[1], c, b + 11., 50., false);
                        if g.state.get() == Game::PLAY && self.owned(i[0]) >= i[1] { u.rect(c + 5., b + 57., 40., 3., 1.5, Hud::TEAL); }
                        if in_ {
                            self.link(s, c, b + 11., 50.);
                            if i[0] < 0 && self.m.over(c, b + 11., 50., 50.) { self.m.tell(&Items::want(i[0]), &s!("Every kind will do"), Rarity::NULL); }
                        }
                        c += 56.;
                    }
                }
                k += 1;
            }
        }
        u.no_clip();
        if l.is_empty() { u.text(&s!("No recipe with that name."), x + 8., top + 34., 19., Hud::DIM, 0., 0); }
        self.bar(x + w - 6., top, hh);
    }
    pub fn known(&self, r: &Ref<Row>) -> bool {
        if r.by != 4 { return true; }
        let g: Ref<Game> = self.g();
        g.state.get() == Game::PLAY && g.player.peek().lore.knows(Brew::of(r.out))
    }
    // ------------------------------------------------------------ the forge
    pub fn forge(&self, x: f32, y: f32, w: f32, h: f32) {
        let u: Ref<Ui> = self.u();
        self.reach.set(0.);
        u.label(&s!("The forge"), x, y + 24., 30., Hud::CREAM, 0., 1);
        let mut q: f32 = u.wrap(&s!("At a workbench, any tool or weapon is put together from three parts: a head that decides damage, speed and what it can mine, a handle, and a gem if you like. Pick what fits the fight: every material is good at something and bad at something else."), x, y + 54., w, 17., Hud::DIM, 0) + 14.;
        let top: f32 = q;
        let hh: f32 = y + h - top;
        let cols: Arr<Str> = arr![s!("Head"), s!("Mines"), s!("Damage"), s!("Digs"), s!("Lasts"), s!("Good"), s!("Bad")];
        let cx: Arr<f32> = arr![0., 150., 262., 338., 398., 462., 462. + (w - 462.) / 2.];
        let need: f32 = (40 + Materials::st().HEADS.len() * 40 + 60 + (Materials::st().HANDLES.len() + 1) / 2 * 46 + 60 + 3 * 46) as f32;
        self.reach.set(rt::names::max(0., need - hh));
        if self.scroll.get() > self.reach.get() { self.scroll.set(self.reach.get()); }
        u.clip(x - 2., top - 4., w + 6., hh + 4.);
        q -= self.scroll.get();
        for i in 0..cols.len() { u.text(&cols[i].clone(), x + cx[i], q + 16., 16., Hud::GOLD, 0., 0); }
        q += 28.;
        let mines: Arr<Str> = arr![s!(""), s!("soft rock"), s!("copper, iron"), s!("gold, gems"), s!("diamond, rare"), s!("everything"), s!("everything")];
        for e in Materials::st().HEADS.iter() {
            u.panel(x - 2., q, w - 10., 36., 9., 0x90101619_u32 as i32, 0x30d9b468, 1.);
            u.icon(self.g().gear.icon_1(e.item), x + 4., q + 4., 28., 0xffffffff_u32 as i32);
            u.text(&e.name, x + 40., q + 24., 17., 0xff000000_u32 as i32 | e.color, 0., 0);
            u.text(&mines[min(6, e.tier)].clone(), x + cx[1], q + 24., 15., Hud::CREAM, 0., 0);
            u.text(&say!(&s!("%.1f"), e.damage), x + cx[2], q + 24., 16., Hud::CREAM, 0., 0);
            u.text(&say!(&s!("%.0f"), e.speed), x + cx[3], q + 24., 16., Hud::CREAM, 0., 0);
            u.text(&cat!(e.uses), x + cx[4], q + 24., 16., Hud::CREAM, 0., 0);
            self.fit(&e.good, x + cx[5], q + 24., (w - 470.) / 2. - 12., 0xffbfe8a8_u32 as i32);
            self.fit(&e.bad, x + cx[6], q + 24., (w - 470.) / 2. - 12., 0xffe8b0a0_u32 as i32);
            q += 40.;
        }
        q += 30.;
        u.text(&s!("Handles"), x, q, 20., Hud::GOLD, 0., 1);
        q += 12.;
        let cw: f32 = (w - 24.) / 2.;
        for i in 0..Materials::st().HANDLES.len() {
            let e: Ref<materials::Handle> = Materials::st().HANDLES[i].clone();
            let a: f32 = x + (i % 2) as f32 * (cw + 14.);
            let b: f32 = q + (i / 2 * 46) as f32;
            u.panel(a, b, cw, 40., 9., 0x90101619_u32 as i32, 0x30d9b468, 1.);
            u.icon(self.g().gear.icon_1(e.item), a + 5., b + 5., 30., 0xffffffff_u32 as i32);
            u.text(&e.name, a + 44., b + 26., 17., Hud::CREAM, 0., 0);
            self.fit(&cat!(e.good, ". ", e.bad), a + 190., b + 26., cw - 200., Hud::DIM);
        }
        q += ((Materials::st().HANDLES.len() + 1) / 2 * 46 + 30) as f32;
        u.text(&s!("Gems"), x, q, 20., Hud::GOLD, 0., 1);
        q += 12.;
        for i in 1..Items::st().GEMS.len() {
            let e: Ref<items::Gem> = Items::st().GEMS[i].clone();
            let a: f32 = x + ((i - 1) % 2) as f32 * (cw + 14.);
            let b: f32 = q + ((i - 1) / 2 * 46) as f32;
            u.panel(a, b, cw, 40., 9., 0x90101619_u32 as i32, 0x30d9b468, 1.);
            u.icon(self.g().gear.icon_1(e.item), a + 5., b + 5., 30., 0xffffffff_u32 as i32);
            u.text(&e.name, a + 44., b + 26., 17., 0xff000000_u32 as i32 | e.color, 0., 0);
            self.fit(&Facts::cap(&e.about), a + 190., b + 26., cw - 200., Hud::DIM);
        }
        u.no_clip();
        self.bar(x + w - 4., top, hh);
    }
    pub fn fit(&self, s: &Str, x: f32, y: f32, w: f32, col: i32) {
        let mut z: f32 = 15.;
        while z > 11. && self.u().width(s, z, 0) > w { z -= 0.5; }
        self.u().text(s, x, y, z, col, 0., 0);
    }
    // ------------------------------------------------------------ creatures
    pub fn beasts() -> List<actor::Kind> {
        List::of([actor::Kind::GLOB, actor::Kind::GRUK, actor::Kind::BONELING, actor::Kind::GOLEM, actor::Kind::OGRE, actor::Kind::TROLL, actor::Kind::BULL,
            actor::Kind::WRAITH, actor::Kind::WEAVER, actor::Kind::SKITTER, actor::Kind::QUEEN, actor::Kind::MIMIC, actor::Kind::GARGOYLE, actor::Kind::HOUND,
            actor::Kind::LYNX, actor::Kind::BARROW, actor::Kind::COLOSSUS, actor::Kind::TOLLKEEPER, actor::Kind::LICH, actor::Kind::HAG, actor::Kind::SEXTON,
            actor::Kind::GUTTER, actor::Kind::WAX, actor::Kind::WIDOW, actor::Kind::SALT, actor::Kind::TOAD, actor::Kind::BASILISK, actor::Kind::DRAKE,
            actor::Kind::MANTICORE, actor::Kind::HYDRA, actor::Kind::MOON, actor::Kind::DRAGON, actor::Kind::PAL, actor::Kind::WOLF, actor::Kind::BEAR,
            actor::Kind::CAT, actor::Kind::GATOR, actor::Kind::SHEEP, actor::Kind::COW, actor::Kind::PIG, actor::Kind::HEN, actor::Kind::RABBIT,
            actor::Kind::DEER, actor::Kind::BOAR, actor::Kind::HORSE, actor::Kind::DONKEY, actor::Kind::CAMEL, actor::Kind::FOLK])
    }
    pub fn creatures(&self, x: f32, y: f32, w: f32, h: f32) {
        let u: Ref<Ui> = self.u();
        let g: Ref<Game> = self.g();
        let cw: f32 = (w - 28.) / 2.;
        let ch: f32 = 272.;
        let mut i: i32 = 0;
        let l: List<actor::Kind> = Guide::beasts();
        self.reach.set(rt::names::max(0., ((l.size() + 1) / 2) as f32 * (ch + 12.) - h));
        if self.scroll.get() > self.reach.get() { self.scroll.set(self.reach.get()); }
        u.clip(x - 2., y, w + 6., h);
        for k in l.iter() {
            let a: f32 = x + (i % 2) as f32 * (cw + 14.);
            let b: f32 = y + (i / 2) as f32 * (ch + 12.) - self.scroll.get();
            i += 1;
            if b < y - ch || b > y + h { continue; }
            let t: Arr<Str> = Facts::beast(k);
            t.set(2, cat!(t[2].clone(), if Facts::swims(k) { s!(" It can swim.") } else { s!(" It cannot swim: deep water keeps it away, and drowns it.") }));
            u.panel(a, b, cw, ch, 14., 0xa0101619_u32 as i32, if k.foe() { 0x80f08070_u32 as i32 } else { 0x60a8d890 }, 1.4);
            u.label(&t[0].clone(), a + 18., b + 36., 25., Hud::CREAM, 0., 1);
            let met: i32 = if g.state.get() == Game::PLAY { g.kills[k.ordinal()] } else { 0 };
            u.text(&cat!(if k.foe() { s!("Dangerous") } else if k == actor::Kind::FOLK { s!("Friendly") } else if k.proud() { s!("Fights back") } else { s!("Peaceful") }, "   ", k.hp.get() as i32, " health", if met > 0 { cat!("   ", met, " beaten") } else { s!("") }), a + cw - 16., b + 33., 15., Hud::DIM, 1., 0);
            let mut q: f32 = u.wrap(&t[1].clone(), a + 18., b + 64., cw - 36., 16., Hud::CREAM, 0) + 4.;
            q = u.wrap(&t[2].clone(), a + 18., q, cw - 36., 16., 0xffbfe8a8_u32 as i32, 0) + 4.;
            let tame: Str = Tame::guide(k);
            if !tame.is_null() { u.wrap(&tame, a + 18., q, cw - 36., 16., 0xffffb8d0_u32 as i32, 0); }
            if k.drops.len() > 0 {
                let mut c: f32 = a + 18.;
                {
                    let mut d: i32 = 0;
                    while d + 3 < k.drops.len() {
                        self.icon(k.drops[d], 1, c, b + ch - 58., 46., false);
                        self.link(k.drops[d], c, b + ch - 58., 46.);
                        u.text(&cat!(if k.drops[d + 1] == k.drops[d + 2] { cat!("", k.drops[d + 1]) } else { cat!(k.drops[d + 1], " to ", k.drops[d + 2]) },
                            if k.drops[d + 3] < 100 { cat!(", ", k.drops[d + 3], " %") } else { s!("") }), c + 52., b + ch - 30., 14., Hud::DIM, 0., 0);
                        c += 136.;
                        d += 4;
                    }
                }
            }
        }
        u.no_clip();
        self.bar(x + w - 4., y, h);
    }
    pub fn lands(&self, x: f32, y: f32, w: f32, h: f32) {
        let u: Ref<Ui> = self.u();
        let g: Ref<Game> = self.g();
        let play: bool = g.state.get() == Game::PLAY;
        let cw: f32 = (w - 28.) / 2.;
        let ch: f32 = 118.;
        let n: i32 = Guide::st().LAND.len() + 1;
        self.reach.set(rt::names::max(0., ((n + 1) / 2) as f32 * (ch + 10.) - h));
        if self.scroll.get() > self.reach.get() { self.scroll.set(self.reach.get()); }
        u.clip(x - 2., y, w + 6., h);
        for i in 0..n {
            let a: f32 = x + (i % 2) as f32 * (cw + 14.);
            let b: f32 = y + (i / 2) as f32 * (ch + 10.) - self.scroll.get();
            if b < y - ch || b > y + h { continue; }
            if i == 0 {
                u.panel(a, b, cw, ch, 14., 0x90203038_u32 as i32, 0x9067e8d8_u32 as i32, 1.4);
                u.label(&s!("A whole planet"), a + 18., b + 34., 22., Hud::TEAL, 0., 1);
                u.wrap(&s!("The world never ends: continents, seas, countries, and always another valley. Old places are marked on the map ([map]) when you hear of them. Every one has a story, and most can be ended without a fight."), a + 18., b + 60., cw - 36., 15., Hud::CREAM, 0);
                continue;
            }
            let id: i32 = parse_int(&Guide::st().LAND[i - 1][0].clone());
            let seen: bool = !play || g.visited.contains(&id);
            u.panel(a, b, cw, ch, 14., if seen { 0xa0101619_u32 as i32 } else { 0x70101619 }, if seen { 0x60d9b468 } else { 0x30d9b468 }, 1.2);
            u.label(&Gen::st().BIOMES[id].clone(), a + 18., b + 34., 22., if seen { Hud::CREAM } else { Hud::DIM }, 0., 1);
            if play {
                u.text(&(if seen { s!("Seen") } else { s!("Not seen yet") }), a + cw - 16., b + 32., 15., if seen { Hud::TEAL } else { Hud::DIM }, 1., 0);
            }
            u.wrap(&Guide::st().LAND[i - 1][1].clone(), a + 18., b + 62., cw - 36., 16., if seen { Hud::CREAM } else { Hud::DIM }, 0);
        }
        u.no_clip();
        self.bar(x + w - 4., y, h);
    }
    pub fn cards(&self, t: &Arr<Arr<Any>>, x: f32, y: f32, w: f32, h: f32) {
        let u: Ref<Ui> = self.u();
        let cw: f32 = (w - 28.) / 2.;
        let ch: f32 = 152.;
        self.reach.set(rt::names::max(0., ((t.len() + 1) / 2) as f32 * (ch + 12.) - h));
        if self.scroll.get() > self.reach.get() { self.scroll.set(self.reach.get()); }
        u.clip(x - 2., y, w + 6., h);
        for i in 0..t.len() {
            let a: f32 = x + (i % 2) as f32 * (cw + 14.);
            let b: f32 = y + (i / 2) as f32 * (ch + 12.) - self.scroll.get();
            if b < y - ch || b > y + h { continue; }
            u.panel(a, b, cw, ch, 14., 0xa0101619_u32 as i32, 0x50d9b468, 1.2);
            u.panel(a + 14., b + 14., 58., 58., 12., 0xe0121a20_u32 as i32, 0x70d9b468, 1.2);
            u.icon(self.g().gear.icon_1(t[i][2].clone().take::<i32>()), a + 18., b + 18., 50., 0xffffffff_u32 as i32);
            u.label(&t[i][0].clone().take::<Str>(), a + 86., b + 36., 22., Hud::CREAM, 0., 1);
            u.wrap(&t[i][1].clone().take::<Str>(), a + 86., b + 62., cw - 104., 16., Hud::CREAM, 0);
        }
        u.no_clip();
        self.bar(x + w - 4., y, h);
    }
    pub fn keys(&self, x: f32, y: f32, w: f32, h: f32) {
        self.reach.set(0.);
        self.u().label(&s!("Controls"), x, y + 24., 30., Hud::CREAM, 0., 1);
        self.u().text(&s!("Change them in Options, Controls."), x + 170., y + 24., 17., Hud::DIM, 0., 0);
        self.m.settings.keys(x, y + 50., w, h - 60., false);
    }
}

// ------------------------------------------------------------ recipes
#[derive(Default)]
#[repr(C)]
pub struct Row {
    pub out: i32,
    pub n: i32,
    pub in_: Arr<Arr<i32>>,
    pub by: i32,
}
impl rt::Obj for Row {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 254, name: "hp.Guide$Row", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.in_, to); }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.out, &o.out) && rt::Key::same(&self.n, &o.n) && rt::Key::same(&self.in_, &o.in_) && rt::Key::same(&self.by, &o.by))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.out)), rt::Key::hash(&self.n)), rt::Key::hash(&self.in_)),
            rt::Key::hash(&self.by)))
    }
}
#[allow(dead_code)]
impl Row {
    pub fn new(out: i32, n: i32, in_: &Arr<Arr<i32>>, by: i32) -> Ref<Row> { Ref::new(Row { out, n, in_: in_.clone(), by }) }
}

