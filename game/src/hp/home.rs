#[allow(unused_imports)]
use crate::prelude::*;

/// What makes a house a home: cupboards, stoves, easy chairs, beds and garden things from Hearthvale, and the dark furniture of the old
/// places. All of it is blocks with a model of their own and all of it does something: it holds things, cooks, brews, seats somebody,
/// gives something once a day or makes one thing into another. The more different pieces stand around a bed, the longer a night's rest lasts.
#[derive(Default)]
#[repr(C)]
pub struct Home {
    // ------------------------------------------------------------ using them
    pub g: Fin<Ref<Game>>,
    /// The day somebody last used what gives something once a day.
    pub used: Fin<Map<i64, i32>>,
    pub beat: Var<f64>,
}
impl rt::Obj for Home {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 260, name: "hp.Home", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.g, to);
        rt::cycles::see(&self.used, to);
    }
}
/// What all of `Home` share.
#[derive(Default)]
pub struct HomeStatics {
    pub OF: Fin<Arr<Ref<Piece>>>,
    pub ALL: Fin<List<Ref<Piece>>>,
    pub IDS: Fin<Arr<i32>>,
    pub C: Fin<Rarity>,
    pub U: Fin<Rarity>,
    pub R: Fin<Rarity>,
    pub V: Fin<Rarity>,
    pub vale: Var<bool>,
}
static HOME_STATICS: rt::shared::Statics<HomeStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Home {
    #[inline]
    pub fn st() -> &'static HomeStatics { HOME_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static HomeStatics) {
        Fin::init(&st.OF, Arr::<Ref<Piece>>::new(256));
        Fin::init(&st.ALL, List::new());
        Fin::init(&st.IDS, Arr::<i32>::new(60));
        {
            for i in 0..58 { Home::st().IDS.set(i, 198 + i); }
            Home::st().IDS.set(58, 174);
            Home::st().IDS.set(59, 175);
        }
        Fin::init(&st.C, Rarity::COMMON);
        Fin::init(&st.U, Rarity::UNCOMMON);
        Fin::init(&st.R, Rarity::RARE);
        Fin::init(&st.V, Rarity::VERY_RARE);
        st.vale.set(true);
        {
            // ---- Hearthvale: the order is part of every saved world, new pieces go to the end
            Home::hold(&s!("Honeycomb Hutch"), 1.75, 0.75, 0.45, Home::st().U.get(), &s!("Holds as much as a chest, and the good plates."),
                &arr![Items::ANYPLANK, 8, Items::HONEY, 1, Blocks::CLAY, 2]);
            Home::a(&s!("Rosehip Range"), How::COOK, 1.50, 0.76, 0.66, true, 9, Home::st().U.get(), 0.,
                &s!("Cooks and smelts like a furnace, and the kettle is always on."), &s!("smelt and cook"), &Arr::NULL, &arr![Items::IRON_BAR, 4,
                Items::ANYSTONE, 4, Blocks::FL_RED, 2]);
            Home::hold(&s!("Pantry Cupboard"), 1.70, 0.76, 0.48, Home::st().C.get(),
                &s!("Holds as much as a chest. Hearts in the doors keep the jam from getting lonely."), &arr![Items::ANYPLANK, 8, Items::BERRIES, 1]);
            Home::a(&s!("Butter Churn"), How::TURN, 1.05, 0.51, 0.61, false, 0, Home::st().C.get(), 0.,
                &s!("Turns wheat and an egg into butter. Butter heals, and big animals love it."), &s!("churn"), &Home::g(&arr![Items::BUTTER, 2, Props::WHEAT,
                2, Items::EGG, 1]), &arr![Items::ANYPLANK, 4, Items::STICK, 1]);
            Home::a(&s!("Bakers Island"), How::TURN, 0.98, 1.08, 0.75, false, 0, Home::st().C.get(), 0.,
                &s!("Two sheaves of wheat become a loaf of bread, no oven needed."), &s!("knead"), &Home::g(&arr![Items::BREAD, 1, Props::WHEAT, 2]),
                &arr![Items::ANYPLANK, 6, Blocks::CLAY, 2]);
            Home::a(&s!("Inglenook Hearth"), How::COOK, 1.75, 0.94, 0.66, true, 14, Home::st().R.get(), 0.,
                &s!("An open fire to cook on. Whoever stays near it heals twice as fast."), &s!("smelt and cook"), &Arr::NULL, &arr![Items::ANYSTONE, 12,
                Items::ANYLOG, 2, Items::COALS, 4]);
            Home::sit(&s!("Quilted Rocker"), 1.20, 0.74, 1.01, 0.50, Home::st().U.get(), &s!("Rocks a little when you sit down."), &arr![Items::ANYPLANK, 4,
                Blocks::WOOL_RED, 2, Blocks::WOOL, 1]);
            Home::a(&s!("Round Tea Table"), How::GIVE, 1.00, 1.02, 0.99, false, 0, Home::st().C.get(), 0.,
                &s!("There is always tea in the pot. Heals and refreshes. Once a day."), &s!("drink tea"), &Home::g(&arr![Items::TONIC, 0]),
                &arr![Items::ANYPLANK, 3, Blocks::CLAY, 3]);
            Home::a(&s!("Book Nook"), How::SIT, 1.90, 0.96, 0.33, true, 0, Home::st().R.get(), 0.52,
                &s!("A seat between books. Resting here brings your magic back quickly."), &s!("sit down with a book"), &Arr::NULL, &arr![Items::ANYPLANK, 8,
                Blocks::SHELF, 1, Blocks::WOOL, 2]);
            Home::sit(&s!("Willow Loveseat"), 0.98, 1.42, 1.05, 0.46, Home::st().U.get(), &s!("Room for two, or for one and a cat."), &arr![Items::STICK, 12,
                Blocks::WOOL, 3, Blocks::FL_YELLOW, 2]);
            Home::sit(&s!("Braided Footstool"), 0.50, 1.25, 1.24, 0.44, Home::st().C.get(), &s!("For tired feet, or for somebody small."), &arr![Items::FIBER,
                6, Blocks::WOOL, 1]);
            Home::a(&s!("Meadow Bed"), How::SLEEP, 1.25, 1.26, 1.75, false, 0, Home::st().U.get(), 0.,
                &s!("Sleep through the night and wake up here, well rested."), &s!("sleep"), &Arr::NULL, &arr![Items::ANYPLANK, 5, Blocks::WOOL, 4,
                Blocks::FL_WHITE, 3]);
            Home::a(&s!("Pine Cradle"), How::SHOW, 0.90, 0.77, 1.43, false, 0, Home::st().C.get(), 0.,
                &s!("Every family has one. It creaks the same song in every house."), &Str::NULL, &Arr::NULL, &arr![Blocks::P_PINE, 4, Blocks::WOOL, 1]);
            Home::a(&s!("Rosewood Vanity"), How::LOOKS, 1.50, 0.63, 0.56, true, 0, Home::st().U.get(), 0.,
                &s!("A mirror, a brush and all the time in the world: change your hair, your face and everything else."), &s!("change your looks"), &Arr::NULL,
                &arr![Blocks::P_CHERRY, 5, Blocks::GLASS, 1, Blocks::FL_RED, 1]);
            Home::hold(&s!("Lavender Press"), 1.75, 0.63, 0.68, Home::st().U.get(),
                &s!("Holds as much as a chest. Linen, wool and a bunch of lavender against the moths."), &arr![Items::ANYPLANK, 8, Blocks::FL_BLUE, 2]);
            Home::a(&s!("Cottage Clock"), How::CLOCK, 1.95, 0.41, 0.23, true, 0, Home::st().U.get(), 0., &s!("Tells the time and how long it is until dark."),
                &s!("see what time it is"), &Arr::NULL, &arr![Items::ANYPLANK, 4, Items::COPPER_BAR, 2, Blocks::GLASS, 1]);
            Home::sit(&s!("Slipper Bench"), 0.72, 1.28, 0.86, 0.46, Home::st().C.get(), &s!("Muddy boots stay here."), &arr![Items::ANYPLANK, 4, Blocks::WOOL,
                1]);
            Home::a(&s!("Clover Desk"), How::NOTES, 1.30, 0.91, 0.59, true, 0, Home::st().C.get(), 0.,
                &s!("Your notes, quests, books and recipes, all in one drawer."), &s!("read your notes"), &Arr::NULL, &arr![Items::ANYPLANK, 5, Items::FEATHER,
                1]);
            Home::a(&s!("Spindle Wheel"), How::TURN, 1.20, 0.93, 0.48, false, 0, Home::st().C.get(), 0., &s!("Spins four plant fibres into wool."),
                &s!("spin"), &Home::g(&arr![Blocks::WOOL, 1, Items::FIBER, 4]), &arr![Items::ANYPLANK, 4, Items::STICK, 2]);
            Home::a(&s!("Herbalists Table"), How::BREW, 1.45, 0.88, 0.55, false, 0, Home::st().U.get(), 0., &s!("Brews potions like a cauldron, only tidier."),
                &s!("brew potions"), &Arr::NULL, &arr![Items::ANYPLANK, 5, Blocks::CLAY, 2, Blocks::FERN, 2]);
            Home::daily(&s!("Apple Arbor"), 2.10, 0.98, 0.38, Home::st().U.get(), &s!("Apples grow over the bench under it."), &s!("pick apples"),
                &Home::g(&arr![Items::APPLE, 3]), &arr![Items::ANYPLANK, 4, Blocks::SAPLING, 2]);
            Home::a(&s!("Wishing Well"), How::WISH, 1.95, 0.63, 0.81, false, 0, Home::st().R.get(), 0.,
                &s!("Throw in a pesoGem and make a wish. Some come true."), &s!("make a wish (1 pesoGem)"), &Arr::NULL, &arr![Items::ANYSTONE, 10,
                Items::ANYPLANK, 4]);
            Home::sit(&s!("Garden Swing"), 1.95, 1.05, 0.61, 0.56, Home::st().U.get(), &s!("Hung under roses. It squeaks when the wind is in the east."),
                &arr![Items::ANYPLANK, 6, Items::FIBER, 6, Blocks::FL_RED, 2]);
            Home::daily(&s!("Bee Bath"), 0.95, 0.89, 0.90, Home::st().U.get(), &s!("Bees come to drink and leave honey as thanks."), &s!("take the honey"),
                &Home::g(&arr![Items::HONEY, 1]), &arr![Items::ANYSTONE, 4, Blocks::FL_YELLOW, 2]);
            Home::daily(&s!("Berry Barrow"), 0.95, 1.47, 0.78, Home::st().C.get(), &s!("A wheelbarrow full of soil and berry bushes."), &s!("pick berries"),
                &Home::g(&arr![Items::BERRIES, 4]), &arr![Items::ANYPLANK, 4, Items::BERRIES, 4]);
            Home::a(&s!("Moonflower Lantern"), How::SHOW, 1.05, 0.74, 0.47, false, 14, Home::st().U.get(), 0.,
                &s!("A flower that never closes. Monsters do not like its light."), &Str::NULL, &Arr::NULL, &arr![Blocks::MOONBLOOM, 1, Items::IRON_BAR, 1,
                Items::STICK, 2]);
            Home::daily(&s!("Pigeon Loft"), 2.10, 0.46, 0.42, Home::st().U.get(), &s!("Pigeons bring news, and lose feathers over it."),
                &s!("gather feathers"), &Home::g(&arr![Items::FEATHER, 3]), &arr![Items::ANYPLANK, 7, Props::WHEAT, 2]);
            Home::a(&s!("Cat Hearth Basket"), How::SHOW, 0.62, 1.64, 1.64, false, 0, Home::st().C.get(), 0., &s!("Pets who sleep near it heal quickly."),
                &Str::NULL, &Arr::NULL, &arr![Items::FIBER, 6, Blocks::WOOL_RED, 1]);
            Home::daily(&s!("Duck House"), 1.15, 0.87, 1.34, Home::st().C.get(), &s!("Somebody lays eggs in there."), &s!("collect eggs"),
                &Home::g(&arr![Items::EGG, 2]), &arr![Items::ANYPLANK, 6, Props::WHEAT, 1]);
            Home::hold(&s!("Mouse Pantry"), 1.25, 1.08, 1.14, Home::st().C.get(), &s!("Holds as much as a chest. Everything is labelled, very small."),
                &arr![Items::ANYPLANK, 6, Props::WHEAT, 1]);
            Home::daily(&s!("Shepherds Rest"), 1.45, 1.08, 0.82, Home::st().U.get(), &s!("Hang up the crook. There is always some wool left on the fence."),
                &s!("gather wool"), &Home::g(&arr![Blocks::WOOL, 2]), &arr![Items::ANYPLANK, 6, Blocks::WOOL, 2]);
            Home::daily(&s!("Otter Dock"), 1.15, 1.02, 1.12, Home::st().U.get(), &s!("If otters like you, they share."), &s!("see what they left"),
                &Home::g(&arr![Items::FISH, 2]), &arr![Items::ANYPLANK, 5, Blocks::REED, 3]);
            Home::sit(&s!("Pumpkin Chair"), 1.15, 0.98, 0.94, 0.46, Home::st().U.get(), &s!("Grown, not built."), &arr![Props::PUMPKIN, 2, Blocks::WOOL, 1]);
            Home::a(&s!("Mossy Washstand"), How::BATHE, 1.40, 0.75, 0.53, true, 0, Home::st().C.get(), 0.,
                &s!("Cold water and a clean towel. Puts out fire and washes off frost and poison."), &s!("wash"), &Arr::NULL, &arr![Blocks::MOSS, 2,
                Items::ANYPLANK, 3, Blocks::CLAY, 1]);
            Home::hold(&s!("Orchard Sideboard"), 1.20, 0.94, 0.56, Home::st().C.get(), &s!("Holds as much as a chest. It smells of apples."),
                &arr![Items::ANYPLANK, 7, Items::APPLE, 1]);
            Home::a(&s!("Copper Soaking Tub"), How::BATHE, 0.95, 1.63, 1.18, false, 0, Home::st().R.get(), 0.,
                &s!("A hot bath: heals you completely and gives all stamina and magic back."), &s!("take a bath"), &Arr::NULL, &arr![Items::COPPER_BAR, 6,
                Items::COALS, 2]);
            Home::a(&s!("Sunbeam Screen"), How::SHOW, 1.60, 0.94, 0.23, false, 0, Home::st().U.get(), 0.,
                &s!("Three sunflowers on linen. Behind it, anybody has a room of their own."), &Str::NULL, &Arr::NULL, &arr![Items::ANYPLANK, 4, Blocks::WOOL,
                2, Blocks::FL_YELLOW, 2]);
            Home::sit(&s!("Porridge Bench"), 1.00, 1.45, 0.58, 0.46, Home::st().C.get(), &s!("Three bowls. One of them is just right."), &arr![Items::ANYPLANK,
                5, Blocks::CLAY, 1]);
            // ---- the old places
            Home::st().vale.set(false);
            Home::hold(&s!("Apothecary Drawers"), 1.75, 0.79, 0.42, Home::st().U.get(), &s!("Holds as much as a chest, in forty drawers without labels."),
                &arr![Items::ANYPLANK, 8, Items::SHROOM, 2]);
            Home::a(&s!("Raven Bureau"), How::NOTES, 1.45, 0.88, 0.69, true, 0, Home::st().U.get(), 0.,
                &s!("Your notes, quests, books and recipes. The raven reads along."), &s!("read your notes"), &Arr::NULL, &arr![Items::ANYPLANK, 6,
                Items::FEATHER, 3]);
            Home::hold(&s!("Vesper Wardrobe"), 1.90, 0.72, 0.43, Home::st().R.get(), &s!("Holds as much as a chest. Do not count the coats at night."),
                &arr![Items::ANYPLANK, 9, Blocks::WOOL, 3]);
            Home::sit(&s!("Mourning Settee"), 1.10, 1.13, 0.72, 0.50, Home::st().R.get(), &s!("Velvet the colour of old wine."), &arr![Items::ANYPLANK, 5,
                Blocks::WOOL_RED, 3, Items::IRON_BAR, 1]);
            Home::a(&s!("Pilgrim Cot"), How::SLEEP, 0.82, 1.18, 2.56, false, 0, Home::st().C.get(), 0.,
                &s!("Hard and narrow, but it folds up and it is a bed: sleep through the night and wake up here."), &s!("sleep"), &Arr::NULL,
                &arr![Items::STICK, 6, Items::HIDE, 1, Blocks::WOOL, 2]);
            Home::a(&s!("Vigil Kneeler"), How::PRAY, 1.05, 0.82, 1.04, false, 0, Home::st().U.get(), 0.,
                &s!("Kneel, and your magic power is whole again. Once a day."), &s!("kneel"), &Arr::NULL, &arr![Items::ANYPLANK, 4, Blocks::WOOL_RED, 1]);
            Home::a(&s!("Stillroom Bench"), How::BREW, 1.60, 0.88, 0.40, true, 3, Home::st().U.get(), 0., &s!("Brews potions like a cauldron."),
                &s!("brew potions"), &Arr::NULL, &arr![Items::ANYPLANK, 5, Blocks::GLASS, 3, Items::COPPER_BAR, 1]);
            Home::a(&s!("Iron Cookstove"), How::COOK, 1.55, 0.79, 0.51, true, 9, Home::st().U.get(), 0., &s!("Cooks and smelts like a furnace."),
                &s!("smelt and cook"), &Arr::NULL, &arr![Items::IRON_BAR, 7]);
            Home::hold(&s!("Tithe Coffer"), 0.72, 1.44, 1.58, Home::st().R.get(),
                &s!("Holds as much as a chest. Everybody gave a tenth, nobody saw where it went."), &arr![Items::IRON_BAR, 4, Items::ANYPLANK, 6,
                Items::GOLD_BAR, 1]);
            Home::a(&s!("Bone Altar"), How::RUNE, 1.00, 1.87, 1.11, false, 0, Home::st().V.get(), 0.,
                &s!("Enchants weapons, tools and armor like an Enchanter."), &s!("enchant weapons, tools and armor"), &Arr::NULL, &arr![Items::BONES, 12,
                Blocks::MARBLE, 4, Blocks::WOOL_RED, 2]);
            Home::a(&s!("Saint Reliquary"), How::BLESS, 1.50, 0.54, 0.53, false, 6, Home::st().V.get(), 0.,
                &s!("The hand of somebody who never closed a door. Luck for seven minutes. Once a day."), &s!("ask for a blessing"), &Arr::NULL,
                &arr![Items::GOLD_BAR, 4, Blocks::GLASS, 2, Items::BONES, 1]);
            Home::a(&s!("Ossuary Urn"), How::STORE, 1.05, 0.86, 0.65, false, 0, Home::st().U.get(), 0., &s!("Holds as much as a chest. Ask before you look."),
                &s!("look inside"), &Arr::NULL, &arr![Blocks::CLAY, 6, Items::BONES, 2]);
            Home::a(&s!("Crypt Mirror"), How::LOOKS, 1.85, 0.60, 0.58, false, 0, Home::st().R.get(), 0.,
                &s!("It shows you as you could be: change your looks."), &s!("change your looks"), &Arr::NULL, &arr![Blocks::GLASS, 3, Items::IRON_BAR, 3,
                Items::BONES, 2]);
            Home::a(&s!("Fletchers Rack"), How::TURN, 1.35, 0.92, 0.55, true, 0, Home::st().C.get(), 0.,
                &s!("Two sticks, a feather and a coal make twelve shots."), &s!("make shots"), &Home::g(&arr![Items::SHOT, 12, Items::STICK, 2, Items::FEATHER,
                1, Items::COALS, 1]), &arr![Items::ANYPLANK, 5, Items::FEATHER, 2]);
            Home::a(&s!("Tanners Frame"), How::TURN, 1.50, 0.95, 0.51, false, 0, Home::st().C.get(), 0.,
                &s!("Three wool and a bone, stretched and rubbed, become a hide."), &s!("tan"), &Home::g(&arr![Items::HIDE, 1, Blocks::WOOL, 3, Items::BONES,
                1]), &arr![Items::ANYLOG, 2, Items::FIBER, 4]);
            Home::a(&s!("Tavern Tap"), How::GIVE, 1.10, 0.68, 0.83, false, 0, Home::st().U.get(), 0.,
                &s!("A mug of the dark one: heals, and you see things a little warmer. Once a day."), &s!("draw a mug"), &Home::g(&arr![Items::TONIC, 0]),
                &arr![Items::ANYPLANK, 5, Items::IRON_BAR, 2, Props::WHEAT, 3]);
        }
    }
    pub fn new(g: &Ref<Game>) -> Ref<Home> {
        let it = Ref::<Home>::alloc(); it.construct(g); it
    }
    pub fn construct(&self, g: &Ref<Game>) {
        Fin::init(&self.used, Map::new());
        Fin::init(&self.g, g.clone());
    }
    pub fn a(n: &Str, how: How, h: f64, w: f64, d: f64, back: bool, light: i32, step: Rarity, seat: f64, about: &Str, deed: &Str, give: &Arr<i32>,
        in_: &Arr<i32>) {
        let id: i32 = Home::st().IDS[Home::st().ALL.size()];
        let p: Ref<Piece> = Piece::new(id, n, how, h, w, d, back, light, step, seat, about, deed, give, in_, Home::st().vale.get());
        Home::st().OF.set(id, p.clone());
        Home::st().ALL.add(p.clone());
    }
    pub fn hold(n: &Str, h: f64, w: f64, d: f64, s: Rarity, about: &Str, in_: &Arr<i32>) {
        Home::a(n, How::STORE, h, w, d, true, 0, s, 0., about, &s!("look inside"), &Arr::NULL, in_);
    }
    pub fn sit(n: &Str, h: f64, w: f64, d: f64, seat: f64, s: Rarity, about: &Str, in_: &Arr<i32>) {
        Home::a(n, How::SIT, h, w, d, false, 0, s, seat, about, &s!("sit down"), &Arr::NULL, in_);
    }
    pub fn daily(n: &Str, h: f64, w: f64, d: f64, s: Rarity, about: &Str, deed: &Str, give: &Arr<i32>, in_: &Arr<i32>) {
        Home::a(n, How::GIVE, h, w, d, false, 0, s, 0., &cat!(about, " Once a day."), deed, give, in_);
    }
    pub fn g(v: &Arr<i32>) -> Arr<i32> { v.clone() }
    /// An item of the world that is a piece of furniture from here.
    pub fn is(id: i32) -> bool { id > 0 && id < 256 && !Home::st().OF[id].is_null() }
    pub fn id(name: &Str) -> i32 {
        for p in Home::st().ALL.look() {
            if p.name.equals(name) { return p.id; }
        }
        Ex::text(ExKind::IllegalArgument, name).throw();
    }
    pub fn seat(id: i32) -> f64 { if Home::is(id) { Home::st().OF[id].seat } else { 0. } }
    /// The plain block it works like: a hutch is a chest, a range is a furnace.
    pub fn as_(id: i32) -> i32 {
        if !Home::is(id) { id } else {
            match Home::st().OF[id].how {
                How::STORE => { Blocks::CHEST }
                How::COOK => { Blocks::FURNACE }
                How::BREW => { Props::CAULDRON }
                How::RUNE => { Props::ALTAR }
                How::SIT => { Props::CHAIR }
                How::SLEEP => { Blocks::BED }
                _ => { id }
            }
        }
    }
    /// The parts for Props: a block of the right size, which the model takes the place of.
    pub fn box_(p: &Ref<Piece>) -> Arr<f64> {
        let w: f64 = p.h * p.w;
        let d: f64 = p.h * p.d;
        let z: f64 = if p.how == How::SLEEP { 0.02 } else if p.back { 0.02 } else { 0.5 - d / 2. };
        arr![0.5 - w / 2., 0., z, 0.5 + w / 2., p.h, z + d]
    }
    pub fn solid(p: &Ref<Piece>) -> Arr<f64> {
        let b: Arr<f64> = Home::box_(p);
        let q: f64 = if p.how == How::SLEEP { 0.55 } else if p.how == How::SIT { max(0.3, p.seat - 0.02) } else { p.h };
        let x0: f64 = max(0., b[0] + 0.04);
        let x1: f64 = min(1., b[3] - 0.04);
        let z0: f64 = max(0., b[2] + 0.04);
        let z1: f64 = min(1., b[5] - 0.04);
        if p.how == How::SIT && p.h > 0.8 { arr![x0, 0., z0, x1, q, z1, x0, q, z0, x1, p.h, min(z0 + 0.16, z1)] } else { arr![x0, 0., z0, x1, q, z1] }
    }
    pub fn word(id: i32) -> Str { if Home::is(id) { Home::st().OF[id].deed.clone() } else { Str::NULL } }
    pub fn first(&self, x: i32, y: i32, z: i32) -> bool { self.used.get_or_default(&Game::key(x, y, z), -1) != self.g.day.get() }
    /// Is there something to take today?
    pub fn ready(&self, x: i32, y: i32, z: i32) -> bool { self.first(x, y, z) }
    pub fn use_(&self, id: i32, x: i32, y: i32, z: i32) -> bool {
        if !Home::is(id) { return false; }
        let p: Ref<Piece> = Home::st().OF[id].clone();
        let q: Ref<Player> = self.g.player.get();
        let a: Ref<Actor> = q.a.clone();
        let X: f64 = x as f64 + 0.5;
        let Y: f64 = y as f64 + 0.8;
        let Z: f64 = z as f64 + 0.5;
        let once: bool = p.how == How::GIVE || p.how == How::BLESS || p.how == How::PRAY || p.how == How::WISH;
        if once && !self.first(x, y, z) {
            self.g.toast(&(if p.how == How::WISH { s!("One wish a day, says the well") } else if p.how == How::GIVE { s!("Nothing left today. Come back tomorrow") } else { s!("You have been here today. Come back tomorrow") }));
            return true;
        }
        match p.how {
            How::GIVE => {
                self.mark(x, y, z);
                if p.give[1] == 0 {
                    a.set_hp(min(a.max(), a.hp() + 8.));
                    a.f.peek().stamina.set(a.f.peek().max_stamina.get());
                    self.g.sound.at(&s!("drink"), X, Y, Z, 0.7, 1.);
                    self.g.toast(&(if p.vale { s!("Warm and sweet. You feel better") } else { s!("Dark and strong. You feel better") }));
                } else {
                    self.give(p.give[0], p.give[1], X, Y, Z);
                    self.g.sound.at(&s!("pickup"), X, Y, Z, 0.7, 1.);
                }
            }
            How::TURN => {
                let n: i32 = p.give.len() / 2;
                for i in 1..n {
                    if !self.g.creative.get() && q.bag.count(p.give[i * 2]) < p.give[i * 2 + 1] {
                        self.g.toast(&cat!("You need ", Home::needs(&p)));
                        return true;
                    }
                }
                if !self.g.creative.get() {
                    for i in 1..n { q.bag.take(p.give[i * 2], p.give[i * 2 + 1]); }
                }
                self.give(p.give[0], p.give[1], X, Y, Z);
                self.g.sound.at(&s!("step_wood"), X, Y, Z, 0.8, 0.8 + self.g.rnd.next_double() * 0.3);
                self.g.fx.burst(Fx::PUFF, 5, X, Y + 0.2, Z, 0.3, 0.5, 0.12, 0.5, 0x70e8dcc0, 0., 0.);
            }
            How::NOTES => { self.g.menu.journal.show(2); }
            How::LOOKS => { self.g.menu.maker.change(); }
            How::CLOCK => {
                let h: f64 = self.g.time.get() * 24.;
                let dark: f64 = (0.78 - self.g.time.get() + 1.) % 1. * 20.;
                let m: i32 = (h * 60.) as i32 % 60;
                let night: bool = self.g.time.get() > 0.78 || self.g.time.get() < 0.22;
                self.g.toast(&say!(&s!("%d:%02d on day %d. %s"), h as i32, m, self.g.day.get(), if night { s!("It is night") } else {
                    cat!("Dark in about ", max(1, round(dark)), if round(dark) <= 1 { s!(" minute") } else { s!(" minutes") })
                }));
                self.g.sound.at(&s!("bell"), X, Y, Z, 0.25, 1.5);
            }
            How::BATHE => {
                a.set_burning(a.set_frozen(a.set_poison(0.)));
                let tub: bool = p.step == Rarity::RARE;
                if tub {
                    a.set_hp(a.max());
                    q.mana.set(q.max_mana());
                }
                a.f.peek().stamina.set(a.f.peek().max_stamina.get());
                self.g.sound.at(&s!("splash"), X, Y, Z, 0.6, 1.2);
                self.g.fx.burst(Fx::PUFF, if tub { 14 } else { 6 }, X, Y + 0.2, Z, 0.4, 0.9, 0.16, 0.9, 0x60ffffff, 0., 0.);
                self.g.toast(&(if tub { s!("You feel like new") } else { s!("Fresh and clean") }));
            }
            How::PRAY => {
                self.mark(x, y, z);
                q.mana.set(q.max_mana());
                self.shine(X, Y, Z, 0xffc0a0ff_u32 as i32);
                self.g.toast(&s!("Your magic power is whole again"));
            }
            How::BLESS => {
                self.mark(x, y, z);
                q.lore.drink(Brew::FOX);
                self.shine(X, Y + 0.4, Z, 0xffffe0a0_u32 as i32);
                self.g.toast(&s!("Luck is with you for a while"));
            }
            How::WISH => {
                if !self.g.creative.get() && !q.bag.take(Items::PESO, 1) {
                    self.g.toast(&s!("The well wants a pesoGem"));
                    return true;
                }
                self.mark(x, y, z);
                self.g.sound.at(&s!("splash"), X, Y, Z, 0.5, 1.5);
                self.shine(X, Y + 0.3, Z, 0xffa0e8ff_u32 as i32);
                let k: i32 = self.g.rnd.next_int_below(6);
                match k {
                    0 => {
                        q.lore.drink(Brew::FOX);
                        self.g.toast(&s!("The water smiles: luck is with you"));
                    }
                    1 => {
                        self.give(Items::PESO, 5 + self.g.rnd.next_int_below(20), X, Y + 0.4, Z);
                        self.g.toast(&s!("It gives back more than you threw"));
                    }
                    2 => {
                        a.set_hp(a.max());
                        q.mana.set(q.max_mana());
                        self.g.toast(&s!("You feel whole again"));
                    }
                    3 => {
                        self.give(arr![Items::RUBY_GEM, Items::SAPPHIRE_GEM, Items::AMBER_GEM, Items::LUMINITE_GEM][self.g.rnd.next_int_below(4)], 1, X, Y
                            + 0.4, Z);
                        self.g.toast(&s!("Something glitters on the rim"));
                    }
                    _ => { self.g.toast(&s!("A splash, and rings on the water. Maybe tomorrow")); }
                }
            }
            _ => { return false; }
        }
        true
    }
    pub fn mark(&self, x: i32, y: i32, z: i32) { self.used.put_quiet(Game::key(x, y, z), self.g.day.get()); }
    pub fn shine(&self, x: f64, y: f64, z: f64, c: i32) {
        self.g.fx.burst(Fx::SPARK, 24, x, y, z, 0.4, 1.4, 0.05, 1.1, c, 5., -0.2);
        self.g.sound.at(&s!("bell"), x, y, z, 0.4, 1.3);
    }
    pub fn give(&self, id: i32, n: i32, x: f64, y: f64, z: f64) {
        let s: Ref<items::Stack> = items::Stack::new_2(id, n);
        let left: i32 = self.g.player.peek().bag.add(&s);
        if left > 0 {
            s.n.set(left);
            let a: Ref<Actor> = self.g.player.peek().a.clone();
            self.g.drop_(&s, (x + a.m.x()) / 2., y + 0.3, (z + a.m.z()) / 2., 0., 2., 0.);
        }
        self.g.hud.toast(&cat!("+", n, " ", Items::st().DEF[id].clone().name));
    }
    pub fn needs(p: &Ref<Piece>) -> Str {
        let b: Text = Text::new();
        {
            let mut i: i32 = 1;
            while i < p.give.len() / 2 {
                b.append(&(if i == 1 { s!("") } else { s!(" and ") })).append(&p.give[i * 2 + 1]).append(&(' ' as u16)).append(&Items::want(p.give[i * 2]));
                i += 1;
            }
        }
        b.to_str()
    }
    /// How many different pieces of furniture stand near: 1 for a bare room, up to 2 for a real home.
    pub fn cosy(&self, x: i32, y: i32, z: i32) -> f64 {
        let s: Set<i32> = Set::sorted();
        for X in x - 7..=x + 7 {
            for Z in z - 7..=z + 7 {
                for Y in y - 2..=y + 4 {
                    let id: i32 = self.g.world.peek().get(X, Y, Z) & 255;
                    if Home::is(id) || Props::is(id) && !Props::crop(id) { s.add(id); }
                }
            }
        }
        1. + min(10, s.size()) as f64 / 10.
    }
    pub fn near(&self, names: &Arr<Str>) -> i32 {
        let a: Ref<Actor> = self.g.player.peek().a.clone();
        let x: i32 = a.m.x().floor() as i32;
        let y: i32 = (a.m.y() + 0.1).floor() as i32;
        let z: i32 = a.m.z().floor() as i32;
        for X in x - 4..=x + 4 {
            for Z in z - 4..=z + 4 {
                for Y in y - 1..=y + 1 {
                    let id: i32 = self.g.world.peek().get(X, Y, Z) & 255;
                    if Home::is(id) {
                        for n in names.slice() {
                            if Home::st().OF[id].name.equals(n) { return id; }
                        }
                    }
                }
            }
        }
        0
    }
    /// Twice a second: hearths warm, books inspire, baskets mend pets.
    pub fn update(&self, dt: f64) {
        if self.beat.put(self.beat.get() - dt) > 0. { return; }
        self.beat.set(0.5);
        let q: Ref<Player> = self.g.player.get();
        let a: Ref<Actor> = q.a.clone();
        if a.dead() { return; }
        if a.hp() < a.max() && a.hurt_by() > 4. && self.near(&arr![s!("Inglenook Hearth")]) != 0 { a.set_hp(min(a.max(), a.hp() + 0.25)); }
        if a.sitting() && Home::is(self.g.world.peek().get(a.seat.peek()[5] as i32, a.seat.peek()[6] as i32, a.seat.peek()[7] as i32) & 255)
            && Home::st().OF[self.g.world.peek().get(a.seat.peek()[5] as i32, a.seat.peek()[6] as i32,
            a.seat.peek()[7] as i32) & 255].clone().name.equals(&s!("Book Nook")) { q.mana.set(min(q.max_mana(), q.mana.get() + 2.)); }
        if self.near(&arr![s!("Cat Hearth Basket")]) != 0 {
            for m in self.g.mobs.look() {
                if Tame::own(m.up_to::<Actor>()) && !m.dead() && m.hp() < m.max() && m.dist(&a) < 9. { m.set_hp(min(m.max(), m.hp() + 0.5)); }
            }
        }
    }
    // ------------------------------------------------------------ saving
    pub fn clear(&self) { self.used.clear(); }
    pub fn save(&self, dir: &Path) {
        let t: Path = dir.resolve(&s!("home.tmp"));
        {
            let end = attempt(|| -> Flow<()> {
                let o: Output = Output::create(&t);
                let end = attempt(|| -> Flow<()> {
                    o.write_int(0x48504831);
                    let mut n: i32 = 0;
                    for d in self.used.values().iter() {
                        if d == self.g.day.get() { n += 1; }
                    }
                    o.write_int(n);
                    for e in self.used.entries().iter() {
                        if e.get_value() == self.g.day.get() {
                            o.write_long(e.get_key());
                            o.write_int(e.get_value());
                        }
                    }
                    #[allow(unreachable_code)] Flow::On
                });
                o.close();
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                #[allow(unreachable_code)] Flow::On
            });
            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
        }
        Files::replace(&t, &dir.resolve(&s!("home.dat")));
    }
    pub fn load(&self, dir: &Path) {
        self.used.clear();
        let f: Path = dir.resolve(&s!("home.dat"));
        if !Files::is_regular_file(&f) { return; }
        {
            let end = attempt(|| -> Flow<()> {
                let i: Input = Input::open(&f);
                let end = attempt(|| -> Flow<()> {
                    if i.read_int() != 0x48504831 { Ex::text(ExKind::Io, &s!("not a list of household things")).throw(); }
                    for n in (1..=i.read_int()).rev() { self.used.put_quiet(i.read_long(), i.read_int()); }
                    #[allow(unreachable_code)] Flow::On
                });
                i.close();
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => { Log::error(&s!("could not read what was used at home"), &e); }
                Err(e) => e.throw(),
            }
        }
    }
}

/// What [use] does.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct How(pub i16);
#[derive(Default)]
pub struct HowData {}
rt::kinds!(How, HowData, HowStatics, "hp.Home.How", ["STORE", "COOK", "BREW", "RUNE", "CRAFT", "SIT", "SLEEP", "READ", "NOTES", "LOOKS", "CLOCK", "GIVE",
    "TURN", "BATHE", "BLESS", "WISH", "PRAY", "SHOW"]);
/// What all of `How` share.
#[derive(Default)]
pub struct HowStatics { pub all: rt::shared::Kinds<How, HowData>, }
static HOW_STATICS: rt::shared::Statics<HowStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl How {
    pub const STORE: How = How(0);
    pub const COOK: How = How(1);
    pub const BREW: How = How(2);
    pub const RUNE: How = How(3);
    pub const CRAFT: How = How(4);
    pub const SIT: How = How(5);
    pub const SLEEP: How = How(6);
    pub const READ: How = How(7);
    pub const NOTES: How = How(8);
    pub const LOOKS: How = How(9);
    pub const CLOCK: How = How(10);
    pub const GIVE: How = How(11);
    pub const TURN: How = How(12);
    pub const BATHE: How = How(13);
    pub const BLESS: How = How(14);
    pub const WISH: How = How(15);
    pub const PRAY: How = How(16);
    pub const SHOW: How = How(17);
    #[inline]
    pub fn st() -> &'static HowStatics { HOW_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static HowStatics) { st.all.make(18, How); }
    pub fn construct(self) {}
}

/// give: item, amount and, for things that turn one into another, what they want and how many. seat: how high one sits. back: stands at the wall. deed: what
/// the prompt says.
#[derive(Default)]
#[repr(C)]
pub struct Piece {
    pub id: i32,
    pub name: Str,
    pub how: How,
    pub h: f64,
    pub w: f64,
    pub d: f64,
    pub back: bool,
    pub light: i32,
    pub step: Rarity,
    pub seat: f64,
    pub about: Str,
    pub deed: Str,
    pub give: Arr<i32>,
    pub in_: Arr<i32>,
    pub vale: bool,
}
impl rt::Obj for Piece {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 262, name: "hp.Home$Piece", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.how, to);
        rt::cycles::see(&self.step, to);
        rt::cycles::see(&self.give, to);
        rt::cycles::see(&self.in_, to);
    }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.id, &o.id) && rt::Key::same(&self.name, &o.name) && rt::Key::same(&self.how, &o.how) && rt::Key::same(&self.h, &o.h)
            && rt::Key::same(&self.w, &o.w) && rt::Key::same(&self.d, &o.d) && rt::Key::same(&self.back, &o.back) && rt::Key::same(&self.light, &o.light)
            && rt::Key::same(&self.step, &o.step) && rt::Key::same(&self.seat, &o.seat) && rt::Key::same(&self.about, &o.about) && rt::Key::same(&self.deed,
            &o.deed) && rt::Key::same(&self.give, &o.give) && rt::Key::same(&self.in_, &o.in_) && rt::Key::same(&self.vale, &o.vale))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.id)), rt::Key::hash(&self.name)), rt::Key::hash(&self.how)), rt::Key::hash(&self.h)), rt::Key::hash(&self.w)), rt::Key::hash(&self.d)), rt::Key::hash(&self.back)), rt::Key::hash(&self.light)), rt::Key::hash(&self.step)), rt::Key::hash(&self.seat)), rt::Key::hash(&self.about)), rt::Key::hash(&self.deed)), rt::Key::hash(&self.give)), rt::Key::hash(&self.in_)), rt::Key::hash(&self.vale)))
    }
}
#[allow(dead_code)]
impl Piece {
    pub fn new(id: i32, name: &Str, how: How, h: f64, w: f64, d: f64, back: bool, light: i32, step: Rarity, seat: f64, about: &Str, deed: &Str,
        give: &Arr<i32>, in_: &Arr<i32>, vale: bool) -> Ref<Piece> {
        Ref::new(Piece {
            id, name: name.clone(), how, h, w, d, back, light, step, seat, about: about.clone(), deed: deed.clone(), give: give.clone(), in_: in_.clone(), vale
        })
    }
}

