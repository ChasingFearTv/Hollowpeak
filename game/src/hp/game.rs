#[allow(unused_imports)]
use crate::prelude::*;

/// The running game: one world with its player, creatures, dropped items and shots, plus day and night, goals and saving.
#[derive(Default)]
#[repr(C)]
pub struct Game {
    pub air: Fin<Ref<crate::hp::air::Air>>,
    pub win: Fin<Ref<Window>>,
    pub R: Fin<Ref<Renderer>>,
    pub jobs: Fin<Ref<Jobs>>,
    pub cast: Fin<Ref<Cast>>,
    pub gear: Fin<Ref<Gear>>,
    pub sound: Fin<Ref<Audio>>,
    pub fx: Fin<Ref<Fx>>,
    pub cam: Fin<Ref<Camera>>,
    pub sky: Fin<Ref<Sky>>,
    pub opt: Fin<Ref<Options>>,
    pub home: Fin<Path>,
    pub world: Var<Ref<World>>,
    pub space: Var<Ref<Space>>,
    pub player: Var<Ref<Player>>,
    pub openings: Fin<Ref<Openings>>,
    pub mobs: Fin<List<Ref<Mob>>>,
    /// Lets Rust think for them.
    pub minds: Fin<Ref<Minds>>,
    pub harvest: Fin<Ref<Harvest>>,
    pub build: Fin<Ref<Build>>,
    pub decor: Fin<Ref<Decor>>,
    /// Furniture that does something.
    pub rooms: Fin<Ref<Home>>,
    pub menu: Fin<Ref<Menu>>,
    pub hud: Fin<Ref<Hud>>,
    pub rnd: Fin<Random>,
    pub state: Var<i32>,
    pub day: Var<i32>,
    pub hints: Var<i32>,
    pub seed: Var<i32>,
    pub creative: Var<bool>,
    pub peaceful: Var<bool>,
    pub fly: Var<bool>,
    pub jumped: Var<bool>,
    pub time: Var<f64>,
    pub clock: Var<f64>,
    pub play_time: Var<f64>,
    pub talking: Var<Ref<Mob>>,
    pub name: Var<Str>,
    pub load_share: Var<f64>,
    /// Contents of chests and furnaces by position.
    pub chests: Fin<Map<i64, Ref<Bag>>>,
    pub furnaces: Fin<Map<i64, Ref<Furnace>>>,
    pub done: Fin<Set<Str>>,
    pub visited: Fin<Set<i32>>,
    pub lost_folk: Fin<Map<i64, i32>>,
    /// What is left in the shops visited: see Shop.state.
    pub shops: Fin<Map<i64, Arr<i32>>>,
    /// Ways being searched for, some cells each frame.
    pub routes: Fin<Deque<Ref<Route>>>,
    pub kills: Fin<Arr<i32>>,
    pub slow_f: Var<f64>,
    pub slow_t: Var<f64>,
    pub spawn_t: Var<f64>,
    pub flash: Var<f64>,
    pub fade_t: Var<f64>,
    pub save_t: Var<f64>,
    pub echo: Var<f64>,
    pub cave_now: Var<f64>,
    /// Until the next rings of those who wade.
    pub wake: Var<f64>,
    /// Seconds the fight around the hero still counts.
    pub battle: Var<f64>,
    pub at_fade: Var<Fun<dyn Fn()>>,
    pub fade: Var<f32>,
    pub flash_at: Fin<Arr<f64>>,
    pub first: Var<bool>,
    pub drops: Fin<List<Ref<Drop>>>,
    pub shots: Fin<List<Ref<Shot>>>,
    pub numbers: Fin<List<Arr<f64>>>,
    /// Small kindnesses, see Ease.
    pub ease: Fin<Ref<Ease>>,
    pub temporary_settings: Var<bool>,
    /// The kind of world this is.
    pub lands: Var<Lands>,
    pub boats: Fin<List<Ref<Boat>>>,
    /// Explored squares of the map.
    pub known: Fin<Set<i64>>,
    pub atlas: Var<Ref<Atlas>>,
    /// Goal set on the map, or null.
    pub mark: Var<Arr<f64>>,
    pub here: Var<Ref<planet::State>>,
    pub region: Var<Str>,
    /// How many places for worn things the save being read knows: shields came later.
    pub worn_places: Var<i32>,
    /// Whether it says how many kinds of creatures it counts: older ones stop at the dragon.
    pub counted: Var<bool>,
    // ------------------------------------------------------------ one frame
    /// For tests: the world goes on but nothing is drawn.
    pub blind: Var<bool>,
    pub no_hud: Var<bool>,
    /// Length of this frame in the world, 0 while it stands still.
    pub frame: Var<f64>,
    /// Dungeons: who is left, what stands open, what was read.
    pub delve: Fin<Ref<Delve>>,
    /// What the hero promised to people.
    pub quests: Fin<Ref<Quests>>,
    /// The long story.
    pub leaves: Fin<Ref<Leaves>>,
    /// Gates, alarm and raids of the town around the hero.
    pub watch: Fin<Ref<Watch>>,
    /// What each town thinks of the hero, see Settle.key.
    pub renown: Fin<Map<i64, i32>>,
    /// Spells in flight and at work.
    pub magic: Fin<Ref<Magic>>,
    pub fluids: Fin<Ref<FluidEffects>>,
    pub todo: Fin<List<Arr<Any>>>,
    pub wind_at: Var<f64>,
    pub last_space: Var<f64>,
    pub finder: Fin<Ref<Finder>>,
    // ------------------------------------------------------------ sky, light and sound of the place
    pub weather: Var<Ref<Weather>>,
    pub weather_of: Var<Ref<World>>,
    pub tunes: Fin<Ref<Tunes>>,
    pub voices: Fin<Ref<Voices>>,
    pub gossip: Fin<Ref<Gossip>>,
    /// Work done elsewhere hands its results over here, and they are picked up between frames.
    pub later: Fin<Deque<Fun<dyn Fn()>>>,
    // ------------------------------------------------------------ items on the ground
    /// The map of the caves.
    pub caverns: Fin<Ref<Caverns>>,
    /// Marks on the map, tombstones, and travelling to them.
    pub marks: Fin<Ref<Marks>>,
    /// Brings the animals along when the hero has jumped somewhere.
    pub pets: Fin<Ref<tame::All>>,
    /// Songs of the villages.
    pub choir: Fin<Ref<Choir>>,
    /// Travellers and thieves.
    pub road: Fin<Ref<Road>>,
    /// Castles, towers, inns and other buildings that stand alone.
    pub places: Fin<Ref<Places>>,
    /// What happens on the highest summits.
    pub heights: Fin<Ref<Heights>>,
    pub advised: Fin<Set<materials::Body>>,
    pub climate: Fin<Ref<gen_::Col>>,
    pub climate_x: Var<f64>,
    pub climate_z: Var<f64>,
    /// Time runs faster while the hero rests on a chair (0 to 1).
    pub hurry: Var<f64>,
    /// Seconds left in which nothing can hurt the hero after waking up.
    pub shelter: Var<f64>,
    pub last_biome: Var<i32>,
    pub biome_t: Var<f64>,
    pub edge: Fin<Arr<f64>>,
    pub state_t: Var<f64>,
    pub entering: Var<Ref<planet::State>>,
    // ------------------------------------------------------------ who lives where
    /// The village the hero is in, or null.
    pub town: Var<Ref<Town>>,
    /// Ways are searched beside the game, a few at a time; without pictures everything runs in step.
    pub ways: Fin<Arr<Ref<Route>>>,
    pub quiet_spawn: Var<f64>,
    pub home0: Fin<Arr<f64>>,
}
impl rt::Obj for Game {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 228, name: "hp.Game", above: &[] };
    const WALL: u8 = 2;
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.air, to);
        rt::cycles::see(&self.win, to);
        rt::cycles::see(&self.R, to);
        rt::cycles::see(&self.jobs, to);
        rt::cycles::see(&self.cast, to);
        rt::cycles::see(&self.gear, to);
        rt::cycles::see(&self.sound, to);
        rt::cycles::see(&self.fx, to);
        rt::cycles::see(&self.cam, to);
        rt::cycles::see(&self.sky, to);
        rt::cycles::see(&self.opt, to);
        rt::cycles::see(&self.home, to);
        rt::cycles::see(&self.world, to);
        rt::cycles::see(&self.space, to);
        rt::cycles::see(&self.player, to);
        rt::cycles::see(&self.openings, to);
        rt::cycles::see(&self.mobs, to);
        rt::cycles::see(&self.minds, to);
        rt::cycles::see(&self.harvest, to);
        rt::cycles::see(&self.build, to);
        rt::cycles::see(&self.decor, to);
        rt::cycles::see(&self.rooms, to);
        rt::cycles::see(&self.menu, to);
        rt::cycles::see(&self.hud, to);
        rt::cycles::see(&self.rnd, to);
        rt::cycles::see(&self.talking, to);
        rt::cycles::see(&self.chests, to);
        rt::cycles::see(&self.furnaces, to);
        rt::cycles::see(&self.done, to);
        rt::cycles::see(&self.visited, to);
        rt::cycles::see(&self.lost_folk, to);
        rt::cycles::see(&self.shops, to);
        rt::cycles::see(&self.routes, to);
        rt::cycles::see(&self.kills, to);
        rt::cycles::see(&self.flash_at, to);
        rt::cycles::see(&self.drops, to);
        rt::cycles::see(&self.shots, to);
        rt::cycles::see(&self.numbers, to);
        rt::cycles::see(&self.ease, to);
        rt::cycles::see(&self.lands, to);
        rt::cycles::see(&self.boats, to);
        rt::cycles::see(&self.known, to);
        rt::cycles::see(&self.atlas, to);
        rt::cycles::see(&self.mark, to);
        rt::cycles::see(&self.here, to);
        rt::cycles::see(&self.delve, to);
        rt::cycles::see(&self.quests, to);
        rt::cycles::see(&self.leaves, to);
        rt::cycles::see(&self.watch, to);
        rt::cycles::see(&self.renown, to);
        rt::cycles::see(&self.magic, to);
        rt::cycles::see(&self.fluids, to);
        rt::cycles::see(&self.todo, to);
        rt::cycles::see(&self.finder, to);
        rt::cycles::see(&self.weather, to);
        rt::cycles::see(&self.weather_of, to);
        rt::cycles::see(&self.tunes, to);
        rt::cycles::see(&self.voices, to);
        rt::cycles::see(&self.gossip, to);
        rt::cycles::see(&self.later, to);
        rt::cycles::see(&self.caverns, to);
        rt::cycles::see(&self.marks, to);
        rt::cycles::see(&self.pets, to);
        rt::cycles::see(&self.choir, to);
        rt::cycles::see(&self.road, to);
        rt::cycles::see(&self.places, to);
        rt::cycles::see(&self.heights, to);
        rt::cycles::see(&self.advised, to);
        rt::cycles::see(&self.climate, to);
        rt::cycles::see(&self.edge, to);
        rt::cycles::see(&self.entering, to);
        rt::cycles::see(&self.town, to);
        rt::cycles::see(&self.ways, to);
        rt::cycles::see(&self.home0, to);
    }
}
/// What all of `Game` share.
#[derive(Default)]
pub struct GameStatics {
    /// What had been built before there were lairs, and before there were villages of lizard folk.
    pub BEFORE: Fin<Arr<Str>>,
    // ------------------------------------------------------------ goals: a gentle path for new players
    pub GOALS: Fin<Arr<Arr<Str>>>,
    pub SCOUTS: Fin<Pool>,
}
static GAME_STATICS: rt::shared::Statics<GameStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Game {
    pub const TITLE: i32 = 0;
    pub const LOADING: i32 = 1;
    pub const PLAY: i32 = 2;
    /// Stands before the number of the world when an older world holds blocks of the material library, so that versions which do not know them refuse it
    /// instead of misreading it.
    pub const LIBRARY: i32 = 0x48505037;
    /// Worlds with the settlements, ruins and deep places of core/src/realm.
    pub const REALMS: i32 = 0x48505038;
    /// The same with broad regions.
    pub const VAST: i32 = 0x48505039;
    /// The same with beds and plants of its own under water.
    pub const TIDES: i32 = 0x48505041;
    /// At this standing a town's guards attack on sight.
    pub const OUTLAW: i32 = -6;
    #[inline]
    pub fn st() -> &'static GameStatics { GAME_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static GameStatics) {
        Fin::init(&st.BEFORE, arr![s!("before.txt"), s!("before2.txt")]);
        Fin::init(&st.GOALS, arr![arr![s!("tree"), s!("Chop down a tree: hold [attack] on its trunk")], arr![s!("bench"),
            s!("Press [bag] and make planks, then a workbench")], arr![s!("forge"), s!("Place the workbench, [use>] it and forge a tool")], arr![s!("wear"),
            s!("Put on armor or clothes: [extra]-click them in your bag")], arr![s!("stone"), s!("Mine some stone with a pickaxe")], arr![s!("build"),
            s!("Press [build] to open quick building")], arr![s!("house"), s!("Raise a room or a blueprint with two clicks")], arr![s!("shapes"),
            s!("Hold a block and press [shape]: choose its shape")], arr![s!("decor"), s!("Hold something and press [decor]: put it up as decoration")],
            arr![s!("foe"), s!("Defeat an enemy (at night, or in a cave)")], arr![s!("loot"),
            s!("Look at a fallen foe and [use.]: take its weapon, armor or clothes")], arr![s!("ore"), s!("Find copper or iron underground")],
            arr![s!("smelt"), s!("Smelt a bar in a furnace")], arr![s!("village"), s!("Find a village")], arr![s!("talk"), s!("Talk to a villager and trade")],
            arr![s!("quest"), s!("Promise to help somebody: look for a golden mark")], arr![s!("kept"), s!("Keep a promise")], arr![s!("book"),
            s!("Take a book from a shelf in a village")], arr![s!("brew"), s!("Brew a potion in a cauldron")], arr![s!("gun"),
            s!("Forge a pistol or rifle and fire it")], arr![s!("dodge"), s!("Dodge an attack at the last moment ([dodge])")], arr![s!("glide"),
            s!("Make a glider and leap from a peak")], arr![s!("sail"), s!("Build a boat and set sail")], arr![s!("bed"), s!("Build a bed and set your home")],
            arr![s!("diamond"), s!("Find a diamond in the deep")], arr![s!("spell"), s!("Find a spell book and learn a spell")], arr![s!("cast"),
            s!("Cast a spell ([cast])")], arr![s!("enchant"), s!("Make an Enchanter at the workbench and enchant something")], arr![s!("dungeon"),
            s!("Find an old place: ask the people of a town what they fear")], arr![s!("depths"), s!("Explore a cave and look at its map ([map])")],
            arr![s!("mark"), s!("Press [mark] to mark a place on your map")], arr![s!("travel"), s!("Travel to a mark: open the map and choose it")],
            arr![s!("castle"), s!("Find a castle")], arr![s!("road"), s!("Deal with a band of robbers")], arr![s!("view"),
            s!("Look through the telescope of a watchtower or a lighthouse")], arr![s!("summit"),
            s!("Climb one of the highest summits: smoke, sparks or a garden show that somebody is there")], arr![s!("read"),
            s!("Read the old pages in the heart of a dungeon")], arr![s!("keeper"), s!("Defeat the keeper of a dungeon")], arr![s!("peace"),
            s!("End a town's trouble without a fight")], arr![s!("golem"), s!("Bring down a golem")], arr![s!("lair"),
            s!("Find the lair of a great creature and face its master")], arr![s!("trinket"),
            s!("Wear a trinket: great creatures keep them, and so do vaults")], arr![s!("drowse"),
            s!("Bake drowse bread, and send a creature to sleep with it")], arr![s!("tamed"), s!("Feed a sleeper what it loves, and win a friend")],
            arr![s!("pet"), s!("Pat an animal that belongs to you")], arr![s!("fiend"), s!("Defeat an ogre, a troll or another great monster")],
            arr![s!("tribute"), s!("Buy the friendship of a dragon")], arr![s!("dragon"), s!("Defeat a dragon")]]);
        Fin::init(&st.SCOUTS, Pool::new(3));
    }
    pub fn new(w: &Ref<Window>, q: &Ref<Quality>, home: &Path, audio: bool) -> Ref<Game> {
        let it = Ref::<Game>::alloc(); it.construct(w, q, home, audio); it
    }
    pub fn construct(&self, w: &Ref<Window>, q: &Ref<Quality>, home: &Path, audio: bool) { self.construct_5(w, q, home, audio, &fun!(move |n: Option<i32>,
        s: &Str| {})); }
    pub fn new_5(w: &Ref<Window>, q: &Ref<Quality>, home: &Path, audio: bool, progress: &Fun<dyn Fn(Option<i32>, &Str)>) -> Ref<Game> {
        let it = Ref::<Game>::alloc(); it.construct_5(w, q, home, audio, progress); it
    }
    pub fn construct_5(&self, w: &Ref<Window>, q: &Ref<Quality>, home: &Path, audio: bool, progress: &Fun<dyn Fn(Option<i32>, &Str)>) {
        Fin::init(&self.air, crate::hp::air::Air::new(&me(self)));
        Fin::init(&self.opt, Options::new());
        Fin::init(&self.openings, Openings::new());
        Fin::init(&self.mobs, List::new());
        Fin::init(&self.minds, Minds::new(&me(self)));
        Fin::init(&self.decor, Decor::new(&me(self)));
        Fin::init(&self.rooms, Home::new(&me(self)));
        Fin::init(&self.rnd, Random::fresh());
        self.state.set(Game::TITLE);
        self.day.set(1);
        self.hints.set(1);
        self.time.set(0.32);
        self.name.set(s!("World"));
        Fin::init(&self.chests, Map::new());
        Fin::init(&self.furnaces, Map::new());
        Fin::init(&self.done, Set::new());
        Fin::init(&self.visited, Set::new());
        Fin::init(&self.lost_folk, Map::new());
        Fin::init(&self.shops, Map::new());
        Fin::init(&self.routes, Deque::new());
        Fin::init(&self.kills, Arr::<i32>::new(actor::Kind::values().len()));
        self.slow_f.set(1.);
        self.fade_t.set(-1.);
        Fin::init(&self.flash_at, Arr::<f64>::new(3));
        self.first.set(true);
        Fin::init(&self.drops, List::new());
        Fin::init(&self.shots, List::new());
        Fin::init(&self.numbers, List::new());
        Fin::init(&self.ease, Ease::new(&me(self)));
        self.lands.set(Lands::WILD);
        Fin::init(&self.boats, List::new());
        Fin::init(&self.known, Set::new());
        self.region.set(s!(""));
        self.worn_places.set(6);
        self.counted.set(true);
        Fin::init(&self.delve, Delve::new(&me(self)));
        Fin::init(&self.quests, Quests::new(&me(self)));
        Fin::init(&self.leaves, Leaves::new(&me(self)));
        Fin::init(&self.watch, Watch::new(&me(self)));
        Fin::init(&self.renown, Map::new());
        Fin::init(&self.magic, Magic::new(&me(self)));
        Fin::init(&self.fluids, FluidEffects::new());
        Fin::init(&self.todo, List::new());
        self.last_space.set(-9.);
        Fin::init(&self.finder, if Finder::st().ON.get() { Finder::new(&me(self)) } else { Ref::NULL });
        Fin::init(&self.tunes, Tunes::new(&me(self)));
        Fin::init(&self.voices, Voices::new(&me(self)));
        Fin::init(&self.gossip, Gossip::new(&me(self)));
        Fin::init(&self.later, Deque::new());
        Fin::init(&self.marks, Marks::new(&me(self)));
        Fin::init(&self.pets, tame::All::new(&me(self)));
        Fin::init(&self.choir, Choir::new(&me(self)));
        Fin::init(&self.road, Road::new(&me(self)));
        Fin::init(&self.places, Places::new(&me(self)));
        Fin::init(&self.heights, Heights::new(&me(self)));
        Fin::init(&self.advised, Set::sorted());
        Fin::init(&self.climate, gen_::Col::new());
        self.climate_x.set(1e9);
        self.last_biome.set(-1);
        Fin::init(&self.edge, arr![0.]);
        Fin::init(&self.ways, Arr::<Ref<Route>>::new(3));
        Fin::init(&self.home0, arr![0., 0.]);
        (progress)(Some(14), &s!("Preparing the renderer"));
        Fin::init(&self.win, w.clone());
        Fin::init(&self.home, home.clone());
        Store::in_(&Path::of(&rt::text::setting_or(&s!("hp.made"), &home.resolve(&s!("made")).to_str())));
        Fin::init(&self.jobs, Jobs::new());
        Fin::init(&self.R, Renderer::new(q));
        self.R.resize(w.w.get(), w.h.get());
        Fin::init(&self.fx, self.R.fx.clone());
        Fin::init(&self.cam, self.R.cam.clone());
        Fin::init(&self.sky, self.R.sky.clone());
        self.opt.load(&home.resolve(&s!("options.txt")));
        Key::read(self.opt.keys.peek());
        self.R.ui.words.set(fun!(move |a0: &Str| Key::words(a0)));
        (progress)(Some(32), &s!("Starting sound"));
        Fin::init(&self.sound, Audio::new(audio));
        self.sound.music_preferences(&home.resolve(&s!("hidden-tracks.txt")));
        if audio { Sounds::load(&self.jobs, &self.sound); }
        if rt::text::setting(&s!("cubic")).is_null() { Blocks::look(self.opt.blocks.get()); }
        (progress)(Some(40), &s!("Loading terrain and materials"));
        Textures::install(&self.R);
        (progress)(Some(52), &s!("Preparing the interface"));
        Art::gui(&self.R.ui);
        (progress)(Some(60), &s!("Loading models and textures"));
        Gear::prepare(&self.R);
        (progress)(Some(75), &s!("Preparing characters and equipment"));
        Fin::init(&self.cast, Cast::new(&self.jobs));
        (progress)(Some(81), &s!("Furnishing settlements"));
        self.cast.face_rects.copy_to(0, &self.R.face_rects, 0, 64);
        Fin::init(&self.gear, Gear::new(&self.R));
        self.gear.cast.set(self.cast.clone());
        Fin::init(&self.harvest, Harvest::new(&me(self)));
        Fin::init(&self.build, Build::new(&me(self)));
        Fin::init(&self.hud, Hud::new(&me(self)));
        self.atlas.set(Atlas::new());
        self.R.ui.picture2.set(self.atlas.peek().tex.get());
        Fin::init(&self.caverns, Caverns::new(&me(self)));
        self.R.ui.picture3.set(self.caverns.tex.get());
        Fin::init(&self.menu, Menu::new(&me(self)));
        self.sky.sea_level.set(Blocks::SEA as f32 - 0.12);
        self.fx.solid.set({
            let this = me(self);
            fun!(move |x: f64, y: f64, z: f64| !this.world.peek().is_null() && this.world.peek().solid_at(x, y, z))
        });
    }
    /// The place behind such a key.
    pub fn at(k: i64) -> Arr<i32> {
        arr![((k >> 34) as i32) << 6 >> 6, (k & 255) as i32, ((k >> 8 & 0x3ffffff as i64) as i32) << 6 >> 6]
    }
    pub fn key(x: i32, y: i32, z: i32) -> i64 { (x as i64 & 0x3ffffff) << 34 | (z as i64 & 0x3ffffff) << 8 | (y & 255) as i64 }
    // ------------------------------------------------------------ opening, saving and closing worlds
    pub fn saves(&self) -> Path { self.home.resolve(&s!("worlds")) }
    /// Starts a world that exists on disk, or a new one when there is no save under that name.
    pub fn open(&self, name: &Str, seed: i32, creative: bool, title_only: bool) { self.open_5(name, seed, Lands::WILD, creative, title_only); }
    pub fn open_5(&self, name: &Str, seed: i32, lands: Lands, creative: bool, title_only: bool) {
        self.close();
        self.name.set(name.clone());
        self.seed.set(seed);
        self.lands.set(lands);
        self.creative.set(creative);
        let f: Path = self.saves().resolve(name);
        let mut in_: Input = Input::NULL;
        // The generator travels with the seed in the atomically replaced player header.
        // v2-v4 worlds retain their original marker semantics even on subsequent saves.
        let mut generation: gen_::Generation = gen_::Generation::newest();
        if !title_only && !Files::exists(&f.resolve(&s!("player.dat"))) && (Files::exists(&f.resolve(&s!("world.dat")))
            || Files::exists(&f.resolve(&s!("player.tmp"))) || Files::exists(&f.resolve(&s!("frontier.v1")))) {
            Ex::text(ExKind::IllegalState, &s!("Incomplete save. Restore player.dat before opening this world.")).throw();
        }
        {
            let end = attempt(|| -> Flow<()> {
                if !title_only && Files::exists(&f.resolve(&s!("player.dat"))) {
                    in_ = Input::open(&f.resolve(&s!("player.dat"))).unpacked();
                    let mut kind: i32 = in_.read_int();
                    if kind == Game::LIBRARY { kind = in_.read_int(); }
                    self.worn_places.set(if kind == 0x48505032 { 5 } else { 6 });
                    self.counted.set(kind >= 0x48505034);
                    if kind < 0x48505032 || kind > 0x48505036 && kind != Game::REALMS && kind != Game::VAST && kind != Game::TIDES { Ex::text(ExKind::Io,
                        &s!("unknown save format")).throw(); }
                    self.seed.set(in_.read_int());
                    self.lands.set(Lands::of(in_.read_int()));
                    self.creative.set(in_.read_boolean());
                    if kind < 0x48505035 {
                        generation = if Files::exists(&f.resolve(&s!("frontier.v1"))) { gen_::Generation::FRONTIER } else { gen_::Generation::CLASSIC };
                    } else if kind == 0x48505035 { generation = gen_::Generation::ECOLOGY; } else {
                        generation = if kind == Game::TIDES { gen_::Generation::TIDES } else if kind == Game::VAST { gen_::Generation::VAST } else if kind == Game::REALMS { gen_::Generation::REALMS } else { gen_::Generation::WILDS };
                    }
                    if kind >= Game::REALMS && !Core::st().on.get() {
                        Ex::text(ExKind::Io, &s!("this world needs hpcore.dll, which is missing or cannot be used; the world itself is unharmed")).throw();
                    }
                }
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => {
                    if !in_.is_null() {
                        {
                            let end = attempt(|| -> Flow<()> {
                                in_.close();
                                #[allow(unreachable_code)] Flow::On
                            });
                            match end {
                                Ok(Flow::On) => {}
                                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                                Err(close) if close.is(Catch::Io) => { e.add_suppressed(&close); }
                                Err(e) => e.throw(),
                            }
                        }
                    }
                    Ex::both(ExKind::UncheckedIo, &cat!("Could not safely identify the world generator for ", name), &e).throw();
                }
                Err(e) => e.throw(),
            }
        }
        self.world.set(World::new_5(self.seed.get(), self.lands.get(), &self.R, &self.jobs, generation));
        if !in_.is_null() {
            {
                let end = attempt(|| -> Flow<()> {
                    self.before(&f);
                    #[allow(unreachable_code)] Flow::On
                });
                match end {
                    Ok(Flow::On) => {}
                    #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                    Err(e) if e.is(Catch::Only(ExKind::UncheckedIo)) => {
                        {
                            let end = attempt(|| -> Flow<()> {
                                in_.close();
                                #[allow(unreachable_code)] Flow::On
                            });
                            match end {
                                Ok(Flow::On) => {}
                                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                                Err(close) if close.is(Catch::Io) => { e.add_suppressed(&close); }
                                Err(e) => e.throw(),
                            }
                        }
                        self.close();
                        e.clone().throw();
                    }
                    Err(e) => e.throw(),
                }
            }
        }
        self.boats.clear();
        self.known.clear();
        self.mark.set(Arr::NULL);
        self.here.set(Ref::NULL);
        self.region.set(s!(""));
        self.space.set(Space::new(self.world.peek()));
        self.time.set(0.33);
        self.day.set(1);
        let sp: Arr<f64> = self.world.peek().main.find_spawn();
        self.player.set(Player::new(&me(self), sp[0], 200., sp[1]));
        self.fly.set(false);
        self.player.peek().a.m.set_y(max(self.world.peek().main.column(sp[0], sp[1], &gen_::Col::new()).h.get(), Blocks::SEA as f64) + 3.);
        self.player.peek().spawn_y.set(-1.);
        if !in_.is_null() {
            {
                let end = attempt(|| -> Flow<()> {
                    self.set_load(&in_);
                    self.decor.load(&f);
                    self.rooms.load(&f);
                    self.pets.load(&f);
                    #[allow(unreachable_code)] Flow::On
                });
                match end {
                    Ok(Flow::On) => {}
                    #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                    Err(e) if e.is(Catch::Io) => {
                        self.close();
                        Ex::both(ExKind::UncheckedIo, &cat!("Could not safely load ", name), &e).throw();
                    }
                    Err(e) => e.throw(),
                }
            }
        } else if !title_only { self.kit(); }
        self.cam.x.set(self.player.peek().a.m.x());
        self.cam.y.set(self.player.peek().a.m.y() + 2.);
        self.cam.z.set(self.player.peek().a.m.z());
        self.cam.yaw.set(self.player.peek().yaw.get());
        self.state.set(if title_only { Game::TITLE } else { Game::LOADING });
        self.load_share.set(0.);
        self.first.set(in_.is_null());
        self.R.cut();
        self.hud.clear();
    }
    pub fn kit(&self) {
        if self.creative.get() {
            let ids: Arr<i32> = arr![Blocks::P_OAK, Blocks::BR_STONE, Blocks::ROOF_RED, Blocks::PLASTER, Blocks::GLASS, Blocks::LANTERN];
            self.player.peek().bag.add(&items::Stack::new(&items::Tool::new(items::Type::SWORD, 5, 3, 2)));
            self.player.peek().bag.add(&items::Stack::new(&items::Tool::new(items::Type::RIFLE, 5, 3, 1)));
            self.player.peek().bag.add(&items::Stack::new(&items::Tool::new(items::Type::PICK, 5, 3, 1)));
            for i in ids.iter() { self.player.peek().bag.add(&items::Stack::new_2(i, 99)); }
            self.player.peek().bag.add(&items::Stack::new_2(Items::GLIDER, 1));
        } else {
            self.player.peek().bag.add(&items::Stack::new_2(Items::BERRIES, 5));
            self.player.peek().bag.add(&items::Stack::new_2(Blocks::TORCH, 6));
        }
    }
    pub fn close(&self) {
        self.choir.clear();
        self.gossip.clear();
        self.later.clear();
        if !self.world.peek().is_null() {
            let were: List<Ref<Chunk>> = List::copy_all(&self.world.peek().all());
            self.world.get().close();
            self.R.new_scene();
            for c in were.look() {
                self.R.vox.forget(c.cx.get(), c.cz.get());
                self.R.vox.drop_lights(c.cx.get(), c.cz.get());
            }
            self.R.mask.fill(0_i8);
            self.R.mask_dirty.set(true);
        }
        self.world.set(Ref::NULL);
        self.space.set(Ref::NULL);
        self.weather.set(Ref::NULL);
        self.weather_of.set(Ref::NULL);
        self.todo.clear();
        self.openings.clear();
        self.quiet_spawn.set(50.);
        self.mobs.clear();
        self.drops.clear();
        self.shots.clear();
        self.numbers.clear();
        self.chests.clear();
        self.furnaces.clear();
        self.decor.clear();
        self.rooms.clear();
        self.pets.clear();
        self.done.clear();
        self.visited.clear();
        self.lost_folk.clear();
        self.shops.clear();
        self.routes.clear();
        self.ways.fill(Ref::NULL);
        self.voices.clear();
        self.town.set(Ref::NULL);
        self.watch.clear();
        self.delve.clear();
        self.heights.clear();
        self.places.clear();
        self.road.clear();
        self.marks.clear();
        self.caverns.clear();
        self.quests.clear();
        self.leaves.clear();
        self.renown.clear();
        self.harvest.saplings.clear();
        self.build.on.set(false);
        self.talking.set(Ref::NULL);
        self.kills.fill(0);
        self.play_time.set(0.);
        self.slow_t.set(0.);
        self.fade_t.set(-1.);
        self.fade.set(0.);
        self.R.hurt.set(0.);
        self.R.grey.set(0.);
    }
    pub fn save(&self) {
        if self.world.peek().is_null() || self.state.get() != Game::PLAY { return; }
        let f: Path = self.saves().resolve(&self.name.get());
        {
            let end = attempt(|| -> Flow<()> {
                Files::create_directories(&f);
                if self.world.peek().shared.generation.get() == gen_::Generation::FRONTIER { Files::write_string(&f.resolve(&s!("frontier.v1")), &s!("1")); }
                Bag::st().library.set(false);
                self.world.peek().save(&f.resolve(&s!("world.dat")));
                self.decor.save(&f);
                self.rooms.save(&f);
                self.pets.save(&f);
                let t: Path = f.resolve(&s!("player.tmp"));
                {
                    let end = attempt(|| -> Flow<()> {
                        let o: Output = Output::create(&t).packed();
                        let end = attempt(|| -> Flow<()> {
                            self.store(&o);
                            #[allow(unreachable_code)] Flow::On
                        });
                        o.close();
                        match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                        #[allow(unreachable_code)] Flow::On
                    });
                    match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                }
                Files::replace(&t, &f.resolve(&s!("player.dat")));
                for s in Game::st().BEFORE.slice() {
                    if !Files::exists(&f.resolve(s)) { Files::write_lines(&f.resolve(s), &List::new()); }
                }
                Files::write_lines(&f.resolve(&s!("about.txt")), &List::of([cat!("day=", self.day.get()), cat!("mode=",
                    if self.creative.get() { s!("Creative") } else { s!("Survival") }), cat!("minutes=", (self.play_time.get() / 60.) as i32), cat!("seed=",
                    self.seed.get()), cat!("style=", self.lands.get().ordinal())]));
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => {
                    Log::error(&s!("could not save"), &e);
                    self.hud.toast(&cat!("Saving failed: ", e.get_message()));
                }
                Err(e) => e.throw(),
            }
        }
    }
    /// Reads what was built. The first time a world from before there were lairs is opened, notes where, so that none lands on it.
    pub fn before(&self, f: &Path) {
        {
            let end = attempt(|| -> Flow<()> {
                if Files::exists(&f.resolve(&s!("world.dat"))) { self.world.peek().load(&f.resolve(&s!("world.dat"))); }
                let past: List<Set<i64>> = List::new();
                for i in 0..Game::st().BEFORE.len() { past.add(self.built(&f.resolve(&Game::st().BEFORE[i].clone()))); }
                self.world.peek().shared.past(past.at(0), past.at(1));
                #[allow(unreachable_code)] Flow::On
            });
            match end {
                Ok(Flow::On) => {}
                #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                Err(e) if e.is(Catch::Io) => { Ex::both(ExKind::UncheckedIo, &cat!("Could not load terrain for ", self.name.get()), &e).throw(); }
                Err(e) => e.throw(),
            }
        }
    }
    pub fn built(&self, q: &Path) -> Set<i64> {
        let l: Set<i64> = Set::new();
        if Files::exists(q) {
            for s in Files::read_all_lines(q).iter() {
                if !s.is_blank() { l.add(parse_long(&s.trim())); }
            }
            return l;
        }
        l.add_all(&self.world.peek().edited().to_list());
        let t: List<Str> = List::new();
        for k in l.iter() { t.add(cat!(k)); }
        Files::write_lines(q, &t);
        l
    }
    pub fn store(&self, file: &Output) {
        let all: Output = Output::bytes();
        let o: Output = all.clone();
        self.content(&o);
        o.flush();
        if !self.world.peek().shared.wilds.get() && (self.world.peek().library.get() || Bag::st().library.get()) { file.write_int(Game::LIBRARY); }
        all.write_to(file);
    }
    pub fn content(&self, o: &Output) {
        let a: Ref<Actor> = self.player.peek().a.clone();
        o.write_int(if self.world.peek().shared.tides.get() { Game::TIDES } else if self.world.peek().shared.vast.get() { Game::VAST } else if self.world.peek().shared.realms.get() { Game::REALMS } else if self.world.peek().shared.wilds.get() { 0x48505036 } else if self.world.peek().shared.ecology.get() { 0x48505035 } else { 0x48505034 });
        o.write_int(self.seed.get());
        o.write_int(self.lands.get().ordinal());
        o.write_boolean(self.creative.get());
        o.write_double(a.m.x());
        o.write_double(a.m.y());
        o.write_double(a.m.z());
        o.write_double(self.player.peek().yaw.get());
        o.write_double(self.player.peek().pitch.get());
        o.write_double(max(1., a.hp()));
        o.write_double(self.player.peek().spawn_x.get());
        o.write_double(self.player.peek().spawn_y.get());
        o.write_double(self.player.peek().spawn_z.get());
        o.write_int(self.player.peek().slot.get());
        o.write_double(self.time.get());
        o.write_int(self.day.get());
        o.write_double(self.play_time.get());
        self.player.peek().bag.write(o);
        o.write_int(self.chests.size());
        for e in self.chests.entries().iter() {
            o.write_long(e.get_key());
            e.get_value().write(o);
        }
        o.write_int(self.furnaces.size());
        for e in self.furnaces.entries().iter() {
            o.write_long(e.get_key());
            e.get_value().slots.write(o);
            o.write_double(e.get_value().burn.get());
            o.write_double(e.get_value().burn_max.get());
            o.write_double(e.get_value().work.get());
        }
        o.write_int(self.done.size());
        for s in self.done.iter() { o.write_utf(&s); }
        o.write_int(self.visited.size());
        for v in self.visited.iter() { o.write_int(v); }
        o.write_int(self.lost_folk.size());
        for e in self.lost_folk.entries().iter() {
            o.write_long(e.get_key());
            o.write_int(e.get_value());
        }
        o.write_int(self.kills.len());
        for k in self.kills.iter() { o.write_int(k); }
        o.write_int(self.harvest.saplings.size());
        for s in self.harvest.saplings.look() {
            for v in s.iter() { o.write_double(v); }
        }
        o.write_int(self.player.peek().a.f.peek().weapon.peek().style.get());
        o.write_int(self.boats.size());
        for b in self.boats.look() {
            o.write_double(b.x.get());
            o.write_double(b.y.get());
            o.write_double(b.z.get());
            o.write_double(b.yaw.get());
        }
        o.write_int(self.known.size());
        for k in self.known.iter() { o.write_long(k); }
        o.write_boolean(!self.mark.peek().is_null());
        if !self.mark.peek().is_null() {
            o.write_double(self.mark.peek()[0]);
            o.write_double(self.mark.peek()[1]);
        }
        o.write_int(self.shops.size());
        for e in self.shops.entries().iter() {
            o.write_long(e.get_key());
            o.write_int(e.get_value().len());
            for v in e.get_value().iter() { o.write_int(v); }
        }
        o.write_int(self.renown.size());
        for e in self.renown.entries().iter() {
            o.write_long(e.get_key());
            o.write_int(e.get_value());
        }
        self.delve.write(o);
        self.marks.write(o);
        self.caverns.write(o);
        self.quests.write(o);
        self.leaves.write(o);
        self.player.peek().write(o);
        o.write_double(self.player.peek().growth.ep.get());
        self.player.peek().trinkets.write(o);
    }
    pub fn set_load(&self, i: &Input) {
        {
            let end = attempt(|| -> Flow<()> {
                let end = attempt(|| -> Flow<()> {
                    let a: Ref<Actor> = self.player.peek().a.clone();
                    a.m.set_x(i.read_double());
                    a.m.set_y(i.read_double());
                    a.m.set_z(i.read_double());
                    self.player.peek().yaw.set(i.read_double());
                    self.player.peek().pitch.set(i.read_double());
                    a.set_hp(i.read_double());
                    self.player.peek().spawn_x.set(i.read_double());
                    self.player.peek().spawn_y.set(i.read_double());
                    self.player.peek().spawn_z.set(i.read_double());
                    self.player.peek().slot.set(i.read_int());
                    self.time.set(i.read_double());
                    self.day.set(i.read_int());
                    self.play_time.set(i.read_double());
                    self.player.peek().bag.read_into(i);
                    let mut n: i32 = i.read_int();
                    for k in 0..n {
                        let q: i64 = i.read_long();
                        let b: Ref<Bag> = Bag::new(27);
                        b.read_into(i);
                        self.chests.put_quiet(q, b.clone());
                    }
                    n = i.read_int();
                    for k in 0..n {
                        let q: i64 = i.read_long();
                        let f: Ref<Furnace> = Furnace::new();
                        f.slots.read_into(i);
                        f.burn.set(i.read_double());
                        f.burn_max.set(i.read_double());
                        f.work.set(i.read_double());
                        self.furnaces.put_quiet(q, f.clone());
                    }
                    n = i.read_int();
                    for k in 0..n { self.done.add(i.read_utf()); }
                    n = i.read_int();
                    for k in 0..n { self.visited.add(i.read_int()); }
                    n = i.read_int();
                    for k in 0..n {
                        let q: i64 = i.read_long();
                        self.lost_folk.put_quiet(q, i.read_int());
                    }
                    n = if self.counted.get() { i.read_int() } else { actor::Kind::DRAGON.ordinal() + 1 };
                    for k in 0..n {
                        let v: i32 = i.read_int();
                        if k < self.kills.len() { self.kills.set(k, v); }
                    }
                    n = i.read_int();
                    for k in 0..n {
                        self.harvest.saplings.add(arr![i.read_double(), i.read_double(), i.read_double(), i.read_double()]);
                    }
                    i.read_int();
                    n = i.read_int();
                    for k in 0..n {
                        let b: Ref<Boat> = Boat::new(i.read_double(), 0., 0.);
                        b.y.set(i.read_double());
                        b.z.set(i.read_double());
                        b.yaw.set(i.read_double());
                        self.boats.add(b.clone());
                    }
                    n = i.read_int();
                    for k in 0..n { self.known.add(i.read_long()); }
                    if i.read_boolean() { self.mark.set(arr![i.read_double(), i.read_double()]); }
                    n = i.read_int();
                    for k in 0..n {
                        let q: i64 = i.read_long();
                        let v: Arr<i32> = Arr::<i32>::new(i.read_int());
                        for e in 0..v.len() { v.set(e, i.read_int()); }
                        self.shops.put_quiet(q, v.clone());
                    }
                    n = i.read_int();
                    for k in 0..n {
                        let q: i64 = i.read_long();
                        self.renown.put_quiet(q, i.read_int());
                    }
                    self.delve.read(i);
                    self.marks.read(i);
                    self.caverns.read(i);
                    self.quests.read(i);
                    self.leaves.read(i);
                    self.player.peek().read_2(i, self.worn_places.get());
                    {
                        let end = attempt(|| -> Flow<()> {
                            self.player.peek().growth.ep.set(i.read_double());
                            { self.player.peek().trinkets.read(i); }
                            // a world from before there were trinkets
                            #[allow(unreachable_code)] Flow::On
                        });
                        match end {
                            Ok(Flow::On) => {}
                            #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                            Err(e) if e.is(Catch::Only(ExKind::Eof)) => {
                                // a world from before there were Enchantment Points: past lessons count
                                self.player.peek().growth.ep.set((40 * (self.player.peek().growth.level.get() - 1)) as f64);
                            }
                            Err(e) => e.throw(),
                        }
                    }
                    #[allow(unreachable_code)] Flow::On
                });
                i.close();
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                #[allow(unreachable_code)] Flow::On
            });
            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
        }
    }
    /// For pictures: hides the display.
    pub fn hud(&self, on: bool) { self.no_hud.set(!on); }
    pub fn frame(&self, real: f64) {
        if !self.player.peek().is_null() { self.player.peek().bag.deposit(); }
        self.clock.add(real);
        let mut dt: f64 = min(real, 0.05);
        self.frame.set(0.);
        if self.slow_t.get() > 0. {
            self.slow_t.sub(real);
            dt *= self.slow_f.get();
        }
        self.R.resize(self.win.w.get(), self.win.h.get());
        let paused: bool = self.state.get() == Game::PLAY && self.menu.pauses();
        self.peaceful.set(self.creative.get() || self.opt.difficulty.get() == 0);
        if self.menu.settings.catching.get().is_null() && Key::SCREEN.hit(&self.win) {
            self.R.q.fullscreen.set(!self.R.q.fullscreen.get());
            self.win.fullscreen(self.R.q.fullscreen.get());
        }
        if self.menu.settings.catching.get().is_null() && Key::FPS.hit(&self.win) { self.opt.show_fps.set(!self.opt.show_fps.get()); }
        self.menu.input();
        if self.state.get() == Game::TITLE {
            self.time.set(0.30 + 0.06 * (self.clock.get() * 0.02).sin());
            let r: f64 = 42. + 4. * (self.clock.get() * 0.028).sin();
            let a: f64 = self.clock.get() * 0.016;
            let x: f64 = self.player.peek().a.m.x();
            let z: f64 = self.player.peek().a.m.z();
            self.cam.x.set(x + a.sin() * r);
            self.cam.z.set(z - a.cos() * r);
            let y: f64 = if self.world.peek().ready(self.cam.x.get(), self.cam.z.get()) {
                max((Blocks::SEA + 1) as f64, self.world.peek().floor(self.cam.x.get(), (Blocks::H - 6) as f64, self.cam.z.get())) + 17.
            } else { self.player.peek().a.m.y() + 19. };
            self.cam.y.add((y - self.cam.y.get()) * min(1., dt * 0.8));
            self.cam.yaw.set(a + PI + 0.55);
            self.cam.pitch.set(-0.19 + 0.032 * (self.clock.get() * 0.049).sin());
            self.cam.fov.set((60. * 0.017453292519943295));
            self.cam.roll.set(0.);
        } else if self.state.get() == Game::LOADING { self.load(); } else if !paused { self.simulate(dt, !self.menu.is_open() && self.fade_t.get() < 0.
            && !self.marks.away()); }
        self.world.get().update(self.cam.x.get(), self.cam.z.get(), (if self.state.get() == Game::PLAY { 12_i32 << 20 } else { 64_i32 << 20 }) as i64);
        self.air(if paused { 0. } else { dt });
        if self.fade_t.get() >= 0. {
            self.fade_t.add(real);
            self.fade.set((if self.fade_t.get() < 0.7 { self.fade_t.get() / 0.7 } else { max(0., 1. - (self.fade_t.get() - 1.) / 0.8) }) as f32);
            if self.fade_t.get() > 0.8 && !self.at_fade.peek().is_null() {
                (self.at_fade.peek())();
                self.at_fade.set(Default::default());
            }
            if self.fade_t.get() > 1.8 {
                self.fade_t.set(-1.);
                self.fade.set(0.);
            }
        }
        if self.blind.get() { return; }
        self.gear.ready((if self.menu.is_open() { 9 } else { 2 }) as f64);
        self.menu.portrait(real);
        self.fx.wind_x.set(self.sky.wind_dir.get().cos() * self.sky.wind.get() as f64 * 1.25);
        self.fx.wind_z.set(self.sky.wind_dir.get().sin() * self.sky.wind.get() as f64 * 1.25);
        self.fx.begin(&self.cam, if paused { 0. } else { dt });
        if self.state.get() == Game::PLAY { self.scene(dt); }
        self.R.fade.set(if self.fade.get() > 0. { self.fade.get() } else { -self.marks.veil() });
        self.R.ui.begin(self.win.w.get(), self.win.h.get(), max(0.5, self.win.h.get() as f32 / 1080. * self.opt.ui_scale.get()));
        if !self.no_hud.get() { self.hud.draw(real); }
        self.menu.draw(real);
        if !self.world.peek().is_null() { labpbr::Labs::tick(&self.R, self.world.peek(), self.cam.x.get(), self.cam.y.get(), self.cam.z.get()); }
        self.soak(if paused { 0. } else { dt });
        if !paused { self.wakes(dt); }
        self.R.frame(real);
        self.sound.master.set(self.opt.master.get());
        self.sound.effects.set(self.opt.effects.get());
        self.sound.music.set(self.opt.music.get());
        self.sound.listener(self.cam.x.get(), self.cam.y.get(), self.cam.z.get(), self.cam.yaw.get(), self.echo.get());
        self.sound.update(real);
    }
    pub fn load(&self) {
        let r: i32 = 4;
        let mut n: i32 = 0;
        let mut ok: i32 = 0;
        let cx: i32 = self.player.peek().a.m.x().floor() as i32 >> 5;
        let cz: i32 = self.player.peek().a.m.z().floor() as i32 >> 5;
        for z in -r..=r {
            for x in -r..=r {
                if x * x + z * z <= r * r + 1 {
                    n += 1;
                    let c: Ref<Chunk> = self.world.peek().chunk(cx + x, cz + z);
                    if !c.is_null() && c.obj.get() >= 0 { ok += 1; }
                }
            }
        }
        self.load_share.set(ok as f64 / n as f64);
        self.cam.x.set(self.player.peek().a.m.x());
        self.cam.z.set(self.player.peek().a.m.z());
        if ok < n { return; }
        if self.player.peek().spawn_y.get() < 0. {
            let y: f64 = self.world.peek().floor(self.player.peek().a.m.x(), (Blocks::H - 6) as f64, self.player.peek().a.m.z());
            self.player.peek().a.m.set_y(max(y, Blocks::SEA as f64 + 0.8) + 0.05);
            self.player.peek().spawn_x.set(self.player.peek().a.m.x());
            self.player.peek().spawn_y.set(self.player.peek().a.m.y());
            self.player.peek().spawn_z.set(self.player.peek().a.m.z());
        }
        self.state.set(Game::PLAY);
        self.cast.bodies();
        self.menu.close();
        self.win.capture(true);
        self.R.cut();
        self.save_t.set(0.);
        self.fade_t.set(1.);
        if self.first.get() {
            self.hud.banner(&s!("Hollowpeak"), &(if self.creative.get() { s!("Build whatever you like") } else { s!("The mountains are waiting") }));
        }
        for i in 0..40 { self.spawn(); }
    }
    pub fn simulate(&self, dt: f64, active: bool) {
        self.frame.set(dt);
        self.play_time.add(dt);
        self.time.add(dt / 1200. * (1. + 45. * self.hurry.get() * self.hurry.get()));
        self.hurry.set(max(0., self.hurry.get() - dt * 0.5));
        if self.time.get() >= 1. {
            self.time.sub(1.);
            self.day.add(1);
            // old grudges fade
            self.renown.replace_all(|&k: &i64, &v: &i32| {
                let k = Some(k);
                let v = Some(v);
                if v.unwrap_or_else(|| rt::shared::null()) < 0 { v.unwrap_or_else(|| rt::shared::null()) + 1 } else { v.unwrap_or_else(|| rt::shared::null()) }
            });
        }
        self.save_t.add(dt);
        if self.save_t.get() > 120. {
            self.save_t.set(0.);
            self.save();
        }
        if active { self.keys(); }
        self.player.get().update(dt, active);
        for b in self.boats.look() {
            if *b != self.player.peek().boat.get() && (b.x.get() - self.player.peek().a.m.x()).abs()
                + (b.z.get() - self.player.peek().a.m.z()).abs() < 160. { b.update(&me(self), dt, 0., 0., false, false); }
        }
        if self.player.peek().a.dead() && self.player.peek().a.die_age() > 2.2 && self.fade_t.get() < 0. && !self.menu.is_open() { self.menu.open(Menu::DEAD,
            false); }
        self.build.control(dt, active && !self.player.peek().a.dead());
        for i in (0..=self.todo.size() - 1).rev() {
            let o: Arr<Any> = self.todo.get(i);
            let t: f64 = o[0].clone().take::<f64>() - dt;
            o.set(0, Any::of(t));
            if t <= 0. {
                self.todo.remove_at(i);
                (o[1].clone().take::<Fun<dyn Fn()>>())();
            }
        }
        self.magic.update(dt);
        self.fluids.update(&me(self), dt);
        let theirs: f64 = if self.magic.still.get() > 0. { dt * 0.06 } else { dt };
        let targets: List<Ref<Actor>> = List::new();
        targets.add(self.player.peek().a.clone());
        for m in self.mobs.look() {
            if m.civil() || Tame::own(m.up_to::<Actor>()) { targets.add(m.up_to::<Actor>().clone()); }
        }
        let mut foes: i32 = 0;
        for i in (0..=self.mobs.size() - 1).rev() {
            let m: Ref<Mob> = self.mobs.get(i);
            let d: f64 = hypot(m.m.x() - self.player.peek().a.m.x(), m.m.z() - self.player.peek().a.m.z());
            if m.left() || d > (if m.kind.get() == actor::Kind::FOLK { 170 } else if !m.march.peek().is_null() { 210 } else if m.foe() { 95 } else { 130 }) as f64 || m.dead() && m.die_age() > m.rest() + 2. || !m.dead() && self.peaceful.get() && m.foe() {
                self.mobs.remove_at(i);
                continue;
            }
            if !self.world.peek().ready(m.m.x(), m.m.z()) { continue; }
            let own: f64 = if Tame::own(m.up_to::<Actor>()) { dt } else { theirs };
            if m.emerging() > 0. {
                m.set_emerging(max(0., m.emerging() - own * 0.75));
                if self.rnd.next_double() < own * 20. {
                    self.fx.burst(Fx::CHUNK, 3, m.m.x(), m.m.y() + 0.1, m.m.z(), 0.36, 1.5, 0.06, 0.5, 0xff825639_u32 as i32, 0., 7.);
                }
                m.animate(own);
                continue;
            }
            m.update(own);
            m.animate(own);
            if (m.civil() || Tame::own(m.up_to::<Actor>())) && !m.target().is_null() { m.strikes(&List::of([m.target()])); }
            if m.foe() {
                m.strikes(&targets);
                let mut o: Ref<Mob> = Default::default();
                if m.target().bind_to(&mut o) && o.foe() { m.strikes(List::of([o.clone()]).up_to::<Actor>()); }
                if m.target() == self.player.peek().a && d < 24. && !m.dead() { foes += 1; }
            }
        }
        Separation::resolve(&me(self));
        self.pets.update(dt);
        self.choir.update(dt);
        Fallen::tidy(&me(self));
        self.decor.update();
        self.rooms.update(dt);
        self.battle.set(if foes > 0 { 3. } else { self.battle.get() - dt });
        self.harvest.update(dt);
        self.watch.update(dt);
        self.delve.update(dt);
        self.heights.update(dt);
        self.places.update(dt);
        self.road.update(dt);
        self.marks.update(dt);
        self.quiet_spawn.set(max(0., self.quiet_spawn.get() - dt));
        self.shelter.set(max(0., self.shelter.get() - dt));
        self.caverns.update(dt);
        self.voices.update(dt, self.cave_now.get());
        self.world.peek().main.isles.gusts(&me(self), dt);
        self.player.peek().growth.update(dt);
        self.player.peek().perks.update(dt);
        self.player.peek().lore.update(dt);
        self.search();
        self.items(dt);
        self.fly(dt, theirs);
        if self.creative.get() { self.player.peek().replenish(); }
        for f in self.furnaces.values().iter() { self.smelt(&f, dt); }
        self.spawn_t.sub(dt);
        if self.spawn_t.get() < 0. {
            self.spawn_t.set(0.4);
            self.spawn();
            self.folk();
            self.discover();
            Fiend::breathe(&me(self));
        }
        for i in (0..=self.numbers.size() - 1).rev() {
            let q: Arr<f64> = self.numbers.get(i);
            q.add(4, dt);
            q.add(1, dt * (1.1 - q[4]));
            if q[4] > 0.9 { self.numbers.remove_at(i); }
        }
        self.R.hurt.set(max(self.player.peek().a.hurt() * 0.8, if self.player.peek().a.dead() { 0.7 } else if self.player.peek().a.hp() < 5. { 0.22
            + 0.08 * (self.clock.get() * 5.).sin() } else { 0. }) as f32);
        self.R.grey.set(self.R.grey.get() + ((if self.player.peek().a.dead() { 0.8 } else if self.slow_t.get() > 0. { 0.35 } else { 0. }) - self.R.grey.get()) * min(1., dt * 6.) as f32);
        if !self.talking.peek().is_null() && (self.talking.peek().dead() || self.talking.peek().dist(&self.player.peek().a) > 6.) {
            self.talking.set(Ref::NULL);
            if self.menu.screen.get() == Menu::TRADE { self.menu.close(); }
        }
    }
    pub fn renown(&self, s: &Ref<town::Site>) -> i32 { self.renown.get_or_default(&Settle::key(s.x.get(), s.z.get()), 0) }
    pub fn renown_2(&self, s: &Ref<town::Site>, add: i32) {
        self.renown.merge(Settle::key(s.x.get(), s.z.get()), add, |&a: &i32, &b: &i32| {
            let a = Some(a);
            let b = Some(b);
            max(-15, min(30, a.unwrap_or_else(|| rt::shared::null()) + b.unwrap_or_else(|| rt::shared::null())))
        });
    }
    /// Runs something a moment later, in game time.
    pub fn later(&self, t: f64, r: &Fun<dyn Fn()>) { self.todo.add(arr![Any::of(t), Any::of(r.clone())]); }
    /// Adds a moving light for this frame at a world position.
    pub fn light(&self, x: f64, y: f64, z: f64, r: f64, g: f64, b: f64, reach: f64) {
        self.R.glow(x - self.cam.x.get(), y - self.cam.y.get(), z - self.cam.z.get(), r, g, b, reach);
    }
    /// Somebody is after the hero.
    pub fn fighting(&self) -> bool { self.battle.get() > 0. }
    /// How lucky the player is in finding good things.
    pub fn luck(&self) -> f64 { self.player.peek().luck() }
    pub fn keys(&self) {
        if !self.finder.is_null() {
            self.finder.keys();
            self.finder.step();
        }
        if self.player.peek().riding.mounted() { return; }
        if Key::BUILD.hit(&self.win) { self.build.toggle(); }
        if self.creative.get() && Key::JUMP.hit(&self.win) {
            if self.clock.get() - self.last_space.get() < 0.28 {
                self.fly.set(!self.fly.get());
                self.hud.toast(&(if self.fly.get() { s!("Flying") } else { s!("Walking") }));
                self.player.peek().a.m.set_vy(0.);
            }
            self.last_space.set(self.clock.get());
        }
    }
    /// Those of a town who were struck down today and lie at the healer's until morning, as in Chunk.npcs.
    pub fn missing(&self, t: &Ref<Town>) -> List<Arr<i32>> {
        let l: List<Arr<i32>> = List::new();
        if !self.lost_folk.is_empty() {
            for n in t.folk().iter() {
                let d: Option<i32> = self.lost_folk.get(&Game::key(n[0], n[1], n[2]));
                if !d.is_none() && self.day.get() <= d.unwrap_or_else(|| rt::shared::null())
                    && d.unwrap_or_else(|| rt::shared::null()) < i32::MAX { l.add(n.clone()); }
            }
        }
        l
    }
    pub fn air(&self, dt: f64) {
        self.sky.set(self.time.get());
        let l: Arr<f64> = if self.state.get() == Game::PLAY || self.state.get() == Game::TITLE { self.world.peek().light(self.cam.x.get(), self.cam.y.get(),
            self.cam.z.get()) } else { arr![1., 0., 0.] };
        let cave: f64 = if self.state.get() == Game::TITLE { 0. } else { 1. - min(1., l[0] * 1.5) };
        self.cave_now.add((cave - self.cave_now.get()) * min(1., dt * 2.2));
        self.sky.cave.set(self.cave_now.get() as f32);
        self.echo.set(self.cave_now.get() * 0.8);
        if self.weather_of.get() != self.world.get() {
            self.weather_of.set(self.world.get());
            self.weather.set(Weather::new(self.world.peek(), &self.R));
        }
        self.weather.peek().update(self.day.get() as f64 + self.time.get(), dt);
        let under: bool = self.state.get() != Game::LOADING && self.space.peek().medium(self.cam.x.get(), self.cam.y.get(), self.cam.z.get()) == 1;
        self.sky.underwater.set(under);
        let lake: f32 = self.world.peek().level(self.cam.x.get().floor() as i32, self.cam.z.get().floor() as i32);
        self.sky.sea_level.set(if under && lake > 0. { lake } else { Blocks::SEA as f32 - 0.12 });
        self.sky.wind.set((1. + 0.35 * (self.clock.get() * 0.07).sin()) as f32);
        if dt > 0. { self.R.sky.clock.add(0.); }
        let a: Ref<Actor> = self.player.peek().a.clone();
        self.R.player.set(0, (a.m.x() - self.cam.x.get()) as f32);
        self.R.player.set(1, (a.m.y() - self.cam.y.get()) as f32);
        self.R.player.set(2, (a.m.z() - self.cam.z.get()) as f32);
        let h: Arr<f32> = self.R.held.clone();
        h.set(3, 0.);
        let s: Ref<items::Stack> = self.player.peek().held();
        self.flash.sub(dt);
        if self.state.get() == Game::PLAY && self.flash.get() > 0. {
            h.set(0, 3.4);
            h.set(1, 2.3);
            h.set(2, 1.1);
            h.set(3, 13.);
            self.R.held_pos.set(0, (self.flash_at[0] - self.cam.x.get()) as f32);
            self.R.held_pos.set(1, (self.flash_at[1] - self.cam.y.get()) as f32);
            self.R.held_pos.set(2, (self.flash_at[2] - self.cam.z.get()) as f32);
        } else if self.state.get() == Game::PLAY && !s.is_null() && (!s.tool.peek().is_null() && s.tool.peek().gem.get() == 4 || Blocks::block(s.id.get())
            && max(Blocks::st().EMW[s.id.get()] as i32, Blocks::st().EMC[s.id.get()] as i32) > 7) {
            let cool: bool = !s.tool.peek().is_null() || Blocks::st().EMC[s.id.get()] as i32 > Blocks::st().EMW[s.id.get()] as i32;
            h.set(0, if cool { 1.2 } else { 3.6 });
            h.set(1, if cool { 2.9 } else { 2.1 });
            h.set(2, if cool { 2.8 } else { 0.95 });
            h.set(3, 16.);
            let p: Arr<f64> = a.hand(0, 1.);
            self.R.held_pos.set(0, (p[0] - self.cam.x.get()) as f32);
            self.R.held_pos.set(1, (p[1] + 0.3 - self.cam.y.get()) as f32);
            self.R.held_pos.set(2, (p[2] - self.cam.z.get()) as f32);
        }
        self.R.select.set(3, -1.);
        if self.state.get() == Game::PLAY && !self.player.peek().look.peek().is_null() && !self.build.on.get() && !self.menu.is_open()
            && !self.player.peek().a.dead() && self.player.peek().look.peek().t.get() < 40. && self.show_select() {
            self.R.select.set(0, (self.player.peek().look.peek().x.get() as f64 + 0.5 - self.cam.x.get()) as f32);
            self.R.select.set(1, (self.player.peek().look.peek().y.get() as f64 + 0.5 - self.cam.y.get()) as f32);
            self.R.select.set(2, (self.player.peek().look.peek().z.get() as f64 + 0.5 - self.cam.z.get()) as f32);
            self.R.select.set(3, self.player.peek().progress.get() as f32);
        }
        if self.state.get() == Game::PLAY { self.air.update(dt, self.cave_now.get()); }
        self.tunes.update(dt, self.cave_now.get(), under, self.weather.peek().murmur.get(), self.weather.peek().roar.get());
    }
    pub fn show_select(&self) -> bool {
        let s: Ref<items::Stack> = self.player.peek().held();
        s.is_null() || s.tool.peek().is_null() || s.tool.peek().type_.get().digs()
    }
    // ------------------------------------------------------------ drawing
    pub fn scene(&self, dt: f64) {
        self.world.peek().main.isles.streaks(&me(self));
        if !self.player.peek().hidden() { self.player.get().draw(); }
        for m in self.mobs.iter() { m.draw(false); }
        self.treads();
        self.marks.draw();
        self.glider();
        for b in self.boats.iter() {
            let bx: f64 = b.x.get() - self.cam.x.get();
            let by: f64 = b.y.get() - self.cam.y.get();
            let bz: f64 = b.z.get() - self.cam.z.get();
            if bx * bx + bz * bz > (220 * 220) as f64 { continue; }
            let q: Arr<f64> = Q::mul(&Q::axis(0., 1., 0., b.yaw.get()), &Q::euler(b.pitch(), 0., b.lean.get()));
            self.gear.hold(&self.gear.item(Items::BOAT), bx, by, bz, &q, 1., 0.);
            if b.sail.get() > 0.08 && !self.gear.item(Items::BOAT).own.get() { self.gear.hold(&self.gear.item(Items::SAIL), bx, by, bz, &q, 1., 0.); }
        }
        for d in self.drops.iter() {
            let x: f64 = d.x() - self.cam.x.get();
            let y: f64 = d.y() - self.cam.y.get();
            let z: f64 = d.z() - self.cam.z.get();
            if x * x + y * y + z * z > (60 * 60) as f64 { continue; }
            let bob: f64 = d.lift() * (0.22 + 0.055 * (self.clock.get() * 1.9 + d.spin()).sin());
            let shine: f32 = (0.10 + 0.04 * (self.clock.get() * 2.2 + d.spin()).sin()) as f32;
            let l: Ref<gear::Look> = self.gear.of(&d.s.get());
            let sz: f64 = if !d.s.peek().tool.peek().is_null() { 0.75 } else if Blocks::block(d.s.peek().id.get()) { 0.34 } else { 0.36 };
            let q: Arr<f64> = Q::euler(if !d.s.peek().tool.peek().is_null() { -0.5 } else { 0. }, self.clock.get() * 0.75 + d.spin(), 0.);
            self.gear.draw_9(&l, x, y + 0.16 + bob, z, &q, sz, 0., -1., shine);
            if d.s.peek().n.get() > 1 { self.gear.draw_9(&l, x + 0.09, y + 0.24 + bob, z + 0.06, &q, sz * 0.92, 0., -1., shine); }
            let rq: i32 = Rarity::of_stack(d.s.peek()).ordinal();
            if rq == 0 {
                self.fx.flash(d.x(), d.y() + 0.18 + bob, d.z(), (if Blocks::block(d.s.peek().id.get()) { 0.60 } else { 0.40 }) + 0.04 * (self.clock.get() * 2.6
                    + d.spin()).sin(), 0x26fff0cc, 1.1);
            }
            if rq > 0 {
                let pu: f64 = 0.85 + 0.15 * (self.clock.get() * 2.6 + d.spin()).sin();
                self.fx.flash(d.x(), d.y() + 0.16 + bob, d.z(), (0.34 + rq as f64 * 0.13) * pu, 24 + rq * 22 << 24 | Rarity::at(rq).color.get(), 1.2
                    + rq as f64 * 0.8);
            }
            if d.rest() && self.fx.has(&s!("Loot Glow")) && self.rnd.next_double() < dt * 2.5 {
                self.fx.floor(&s!("Loot Glow"), d.x(), d.y() - 0.12, d.z(), 0.38 + rq as f64 * 0.06, self.rnd.next_double() * 6., 0.9,
                    0x70000000 | Rarity::at(rq).color.get() & 0xffffff, 1.5);
            }
            if rq > 1 && d.rest() && self.fx.has(&s!("Loot Beam")) && self.rnd.next_double() < dt * 2.5 {
                self.fx.between(&s!("Loot Beam"), &arr![d.x(), d.y() - 0.1, d.z()], &arr![d.x(), d.y() + 1.4 + rq as f64 * 0.5, d.z()], 0.28, 0.9,
                    0x80000000_u32 as i32 | Rarity::at(rq).color.get() & 0xffffff, 2.);
            }
            if rq > 1 && d.rest() {
                let c: i32 = Rarity::at(rq).color.get();
                let hi: f64 = 0.9 + rq as f64 * 0.7;
                let pu: f64 = 0.8 + 0.2 * (self.clock.get() * 3. + d.spin()).sin();
                for k in 0..4 {
                    self.beam(d.x(), d.y() + hi * k as f64 / 4., d.z(), d.x(), d.y() + hi * (k + 1) as f64 / 4., d.z(), 0.05 + rq as f64 * 0.012,
                        ((110. * pu * (1. - k as f64 / 4.)) as i32) << 24 | c, (2 + rq) as f64);
                }
                if self.rnd.next_double() < dt * (3 + rq * 3) as f64 {
                    self.fx.add(self.fx.or(&s!("Gem Glint"), Fx::STAR), d.x() + self.rnd.next_gaussian() * 0.2, d.y() + 0.1, d.z()
                        + self.rnd.next_gaussian() * 0.2, 0., 0.7 + self.rnd.next_double(), 0., 0.09, 1., 0xff000000_u32 as i32 | c, 5., 0., 0.5);
                }
                if rq > 2 {
                    self.light(d.x(), d.y() + 0.5, d.z(), (c >> 16 & 255) as f64 / 160., (c >> 8 & 255) as f64 / 160., (c & 255) as f64 / 160., 5.);
                }
            }
        }
        for s in self.shots.iter() {
            if s.tip.get() != 0 {
                let dir: Arr<f64> = Q::mul(&Q::axis(0., 1., 0., s.vx.get().atan2(s.vz.get())), &Q::axis(1., 0., 0., -s.vy.get().atan2(hypot(s.vx.get(),
                    s.vz.get()))));
                self.gear.draw(&self.gear.item(s.tip.get()), s.x.get() - self.cam.x.get(), s.y.get() - self.cam.y.get(), s.z.get() - self.cam.z.get(), &dir,
                    0.85, 0., -1.);
            } else if s.web.get() {
                self.gear.draw(&self.gear.item(Items::SILK), s.x.get() - self.cam.x.get(), s.y.get() - self.cam.y.get(), s.z.get() - self.cam.z.get(),
                    &Q::euler(self.clock.get() * 5., self.clock.get() * 7., 0.), 0.34, 0., -1.);
                self.beam(s.x.get() - s.vx.get() * 0.05, s.y.get() - s.vy.get() * 0.05, s.z.get() - s.vz.get() * 0.05, s.x.get(), s.y.get(), s.z.get(), 0.03,
                    0xc0f4f4ff_u32 as i32, 2.);
            } else if s.rock.get() {
                self.gear.draw(&self.gear.item(Blocks::COBBLE), s.x.get() - self.cam.x.get(), s.y.get() - self.cam.y.get(), s.z.get() - self.cam.z.get(),
                    &Q::euler(self.clock.get() * 9., self.clock.get() * 7., 0.), 0.26, 0., -1.);
            } else {
                let l: f64 = (s.vx.get() * s.vx.get() + s.vy.get() * s.vy.get() + s.vz.get() * s.vz.get()).sqrt();
                let k: f64 = min(2.6, l * 0.022) / l;
                self.beam(s.x.get() - s.vx.get() * k, s.y.get() - s.vy.get() * k, s.z.get() - s.vz.get() * k, s.x.get(), s.y.get(), s.z.get(), 0.022,
                    if s.gem.get() == 2 { 0xd0ff8a40_u32 as i32 } else if s.gem.get() == 3 { 0xd080c8ff_u32 as i32 } else { 0xd0ffe6a0_u32 as i32 }, 5.);
            }
        }
        if !self.player.peek().morph.active() && !self.player.peek().held().is_null() && self.player.peek().held().tool.peek().is_null()
            && !self.build.on.get() && !self.player.peek().a.dead() && !self.player.peek().hidden() && !self.player.peek().inside()
            && !self.player.peek().climbing.get() && !self.player.peek().gliding.get() {
            let h: Ref<items::Stack> = self.player.peek().held();
            let p: Arr<f64> = self.player.peek().a.hand(0, 1.);
            let q: Arr<f64> = self.player.peek().a.pose.peek().held(0);
            // the new body holds no more than its hand can carry, and it turns there a little, see Hands.idle
            let new: bool = Avatar::on(&self.player.peek().a);
            let block: bool = Blocks::block(h.id.get());
            let size: f64 = if block { 0.24 } else { 0.26 } * (if !new { 1. } else if block && !Hands::solid(h.id.get()) { 0.60 } else { 0.46 });
            let (spin, high): (f64, f64) = if new { Hands::idle(self.clock.get(), block && Hands::solid(h.id.get())) } else { (0., 0.) };
            let o: Arr<f64> = Q::rot(&q, 0., if new { size * 0.5 - 0.10 + high } else { 0.02 }, 0.13);
            if h.id.get() == Items::BOW {
                Bow::held(&me(self), &self.player.get(), p[0] - self.cam.x.get(), p[1] - self.cam.y.get(), p[2] - self.cam.z.get(), &Q::mul(&Q::axis(0., 1.,
                    0., PI - self.player.peek().yaw.get()), &Q::axis(1., 0., 0., -self.player.peek().pitch.get())), 1., 0., 0.);
            } else {
                self.gear.draw(&self.gear.of(&h), p[0] + o[0] - self.cam.x.get(), p[1] + o[1] - self.cam.y.get(), p[2] + o[2] - self.cam.z.get(),
                    &(if new { Q::mul(&q, &Q::axis(0., 1., 0., spin)) } else { q.clone() }), size, 0., -1.);
            }
        }
        if !self.player.peek().lock.peek().is_null() {
            let o: Ref<Actor> = self.player.peek().lock.get();
            let r: f64 = o.m.w() + 0.25;
            self.fx.add(Fx::RING, o.m.x(), o.m.y() + 0.08, o.m.z(), 0., 0., 0., r * 0.8, 0.09,
                0x90000000_u32 as i32 | self.player.peek().lock_tint() & 0xffffff, 2., 0., 0.);
        }
        self.build.draw();
        if !self.menu.is_open() { self.player.peek().ghost(); }
        self.decor.draw(self.clock.get());
        Furniture::draw(&me(self));
        self.magic.draw(dt);
        self.player.peek().sparkle(dt);
        self.player.peek().perks.draw();
    }
    pub fn glider(&self) {
        if !self.player.peek().gliding.get() { return; }
        let a: Ref<Actor> = self.player.peek().a.clone();
        let l: Arr<f64> = a.hand(1, 1.);
        let r: Arr<f64> = a.hand(0, 1.);
        let q: Arr<f64> = Q::mul(&Q::axis(0., 1., 0., a.yaw()), &Q::euler(-0.10, 0., -a.f.peek().travel.turn.get() * 0.3));
        self.gear.hold(&self.gear.item(Items::GLIDER), (l[0] + r[0]) / 2. - self.cam.x.get(), (l[1] + r[1]) / 2. - self.cam.y.get(), (l[2]
            + r[2]) / 2. - self.cam.z.get(), &q, 1.15, 0.);
    }
    pub fn beam(&self, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64, mut w: f64, col: i32, glow: f64) {
        let dx: f64 = x1 - x0;
        let dy: f64 = y1 - y0;
        let dz: f64 = z1 - z0;
        let cx: f64 = x0 - self.cam.x.get();
        let cy: f64 = y0 - self.cam.y.get();
        let cz: f64 = z0 - self.cam.z.get();
        let mut sx: f64 = dy * cz - dz * cy;
        let mut sy: f64 = dz * cx - dx * cz;
        let mut sz: f64 = dx * cy - dy * cx;
        let l: f64 = (sx * sx + sy * sy + sz * sz).sqrt() + 1e-9;
        w /= l;
        sx *= w;
        sy *= w;
        sz *= w;
        self.fx.quad(&arr![x0 - sx * 0.3, y0 - sy * 0.3, z0 - sz * 0.3], &arr![x0 + sx * 0.3, y0 + sy * 0.3, z0 + sz * 0.3], &arr![x1 + sx, y1 + sy, z1 + sz],
            &arr![x1 - sx, y1 - sy, z1 - sz], col, Fx::GHOST, glow);
    }
    pub fn pets(&self, a: &Ref<Actor>) {
        for m in self.mobs.look() {
            if Tame::own(m.up_to::<Actor>()) && (m.tame.peek().is_null() || !m.tame.peek().stay.get()) {
                m.m.set_x(a.m.x() + 1.2);
                m.m.set_y(a.m.y());
                m.m.set_z(a.m.z() + 0.8);
                m.set_target(&Ref::NULL);
            }
        }
    }
    /// Lets a thing hover here for this moment, only to be looked at.
    pub fn show(&self, s: &Ref<items::Stack>, x: f64, y: f64, z: f64) {
        for d in self.drops.look() {
            if d.show() && d.s.get() == *s {
                d.set_age(0.);
                d.set_y(y);
                return;
            }
        }
        let d: Ref<Drop> = self.drop_(s, x, y, z, 0., 0., 0.);
        d.set_show(true);
    }
    pub fn drop_(&self, s: &Ref<items::Stack>, x: f64, y: f64, z: f64, vx: f64, vy: f64, vz: f64) -> Ref<Drop> {
        let d: Ref<Drop> = Drop::new();
        d.s.set(s.clone());
        d.set_x(x);
        d.set_y(y);
        d.set_z(z);
        d.set_vx(vx);
        d.set_vy(vy);
        d.set_vz(vz);
        d.set_spin(self.rnd.next_double() * 6.);
        self.drops.add(d.clone());
        d
    }
    /// Drops an amount of money as gems whose colours show their worth.
    pub fn pay(&self, n: i32, x: f64, y: f64, z: f64) {
        for v in Peso::split(n).iter() {
            self.drop_(&items::Stack::new_2(Items::PESO, v), x, y, z, self.rnd.next_gaussian() * 1.5, 3.4 + self.rnd.next_double() * 1.6,
                self.rnd.next_gaussian() * 1.5);
        }
    }
    /// The hero takes what fits. True when some of it is left.
    pub fn got(&self, d: &Ref<Drop>) -> bool {
        let was: i32 = d.s.peek().n.get();
        let left: i32 = self.player.peek().bag.add(d.s.peek());
        if left < was {
            let g: Ref<items::Stack> = d.s.peek().copy(was - left);
            g.tool.set(d.s.peek().tool.get());
            self.hud.got(&g);
            self.found(Rarity::of_stack(&g));
            self.sound.ui(&(if d.s.peek().id.get() == Items::PESO { s!("coin") } else { s!("pickup") }), 0.35, 0.95 + self.rnd.next_double() * 0.3);
            self.picked(d.s.peek().id.get());
        }
        if left <= 0 { return false; }
        d.s.peek().n.set(left);
        true
    }
    pub fn burnt(&self, d: &Ref<Drop>) {
        self.fx.burst(Fx::SPARK, 8, d.x(), d.y(), d.z(), 0.1, 2., 0.1, 0.5, 0xffff9040_u32 as i32, 3., 3.);
    }
    pub fn items(&self, dt: f64) {
        let reach: f64 = 3.6 + self.player.peek().perks.of(perk::Bonus::REACH) + Charm::MAGNET.step.get() * self.player.peek().charm(Charm::MAGNET) as f64;
        if self.minds.items(dt, reach) { return; }
        // items.rs does the same: change both
        let a: Ref<Actor> = self.player.peek().a.clone();
        for i in (0..=self.drops.size() - 1).rev() {
            let d: Ref<Drop> = self.drops.get(i);
            d.set_age(d.age() + dt);
            if d.show() {
                if d.age() > 0.3 { self.drops.remove_at(i); }
                continue;
            }
            if d.age() > 420. {
                self.drops.remove_at(i);
                continue;
            }
            if !self.world.peek().ready(d.x(), d.z()) { continue; }
            let dx: f64 = a.m.x() - d.x();
            let dy: f64 = a.m.y() + 0.8 - d.y();
            let dz: f64 = a.m.z() - d.z();
            let r: f64 = (dx * dx + dy * dy + dz * dz).sqrt();
            let pull: bool = !a.dead() && d.age() > 0.45 && r < reach && self.player.peek().bag.room(d.s.peek());
            if pull {
                let k: f64 = 11. / max(r, 0.3);
                d.set_vx(d.vx() + (dx * k - d.vx()) * min(1., dt * 12.));
                d.set_vy(d.vy() + (dy * k - d.vy()) * min(1., dt * 12.));
                d.set_vz(d.vz() + (dz * k - d.vz()) * min(1., dt * 12.));
                d.set_rest(false);
                if r < 0.55 && !self.got(&d) {
                    self.drops.remove_at(i);
                    continue;
                }
            } else {
                d.set_vy(d.vy() - 18. * dt);
                let m: i32 = self.space.peek().medium(d.x(), d.y() + 0.1, d.z());
                if m == 1 {
                    if d.vy() < -2.5 { self.ring(d.x(), d.y(), d.z(), 0.5); }
                    d.set_vy(d.vy() + 26. * dt);
                    d.set_vy(d.vy() * 0.92);
                    d.set_vx(d.vx() * 0.97);
                    d.set_vz(d.vz() * 0.97);
                } else if m == 2 {
                    self.burnt(&d);
                    self.drops.remove_at(i);
                    continue;
                }
            }
            let mut nx: f64 = d.x() + d.vx() * dt;
            let mut ny: f64 = d.y() + d.vy() * dt;
            let mut nz: f64 = d.z() + d.vz() * dt;
            if !pull {
                if self.world.peek().solid_at(nx, d.y() + 0.12, d.z()) {
                    d.set_vx(d.vx() * -0.3);
                    nx = d.x();
                }
                if self.world.peek().solid_at(d.x(), d.y() + 0.12, nz) {
                    d.set_vz(d.vz() * -0.3);
                    nz = d.z();
                }
                if self.world.peek().solid_at(nx, ny, nz) {
                    if self.world.peek().solid_at(nx, d.y() + 0.02, nz) { ny = d.y() + dt * 2.; } else { ny = d.y(); }
                    d.set_vy(if d.vy() < -3. { -d.vy() * 0.3 } else { 0. });
                    let f: f64 = hpcore::exact::exp(-dt * 9.);
                    d.set_vx(d.vx() * f);
                    d.set_vz(d.vz() * f);
                    d.set_rest(true);
                } else { d.set_rest(false); }
            }
            d.set_lift(d.lift() + ((if d.rest() && !pull { 1 } else { 0 }) as f64 - d.lift()) * min(1., dt * 3.2));
            d.set_x(nx);
            d.set_y(ny);
            d.set_z(nz);
            if d.y() < -10. { self.drops.remove_at(i); }
        }
        {
            let mut i: i32 = 0;
            while i < self.drops.size() {
                'c1: {
                    let d: Ref<Drop> = self.drops.get(i);
                    if d.show() || !d.rest() || !d.s.peek().tool.peek().is_null() || d.s.peek().id.get() == Items::PESO { break 'c1; }
                    for j in (i + 1..=self.drops.size() - 1).rev() {
                        let e: Ref<Drop> = self.drops.get(j);
                        if e.rest() && e.s.peek().same(d.s.peek()) && d.s.peek().n.get() + e.s.peek().n.get() <= d.s.peek().max() && (d.x() - e.x()).abs()
                            + (d.y() - e.y()).abs() + (d.z() - e.z()).abs() < 1.2 {
                            d.s.peek().n.add(e.s.peek().n.get());
                            d.set_age(min(d.age(), e.age()));
                            self.drops.remove_at(j);
                        }
                    }
                }
                i += 1;
            }
        }
    }
    /// The hero is delighted about precious finds.
    pub fn found(&self, q: Rarity) {
        let a: Ref<Actor> = self.player.peek().a.clone();
        if q.ordinal() >= 2 { self.voices.remark(&s!("loot")); }
        if q.ordinal() < 2 || self.battle.get() > 0. { return; }
        if q.ordinal() == 2 { a.feel(face::Feel::GLAD, 2.); } else {
            a.act(if q == Rarity::LEGENDARY { Gesture::CHEER } else { Gesture::ADMIRE });
            a.feel(face::Feel::JOY, 2.6);
        }
    }
    pub fn picked(&self, id: i32) {
        if id == Items::DIAMOND_GEM { self.goal(&s!("diamond")); }
        if id == Items::PESO { self.goal(&s!("coin")); }
    }
    /// What is in a chest; one of the world that nobody opened yet is filled now.
    pub fn chest(&self, x: i32, y: i32, z: i32) -> Ref<Bag> {
        self.chests.compute_if_absent(Game::key(x, y, z), |&k: &i64| {
            let k = Some(k);
            let b: Ref<Bag> = Bag::new(27);
            let v: i32 = self.world.peek().get(x, y, z);
            if v & Blocks::PLACED == 0 {
                if v & 255 == Blocks::CHEST { Loot::chest(&me(self), &b, x, y, z); } else if Openings::storage(v) {
                    let r: Random = Random::new(self.seed.get() as i64 * 31 + k.unwrap_or_else(|| rt::shared::null()));
                    let loot: Arr<i32> = match v & 255 {
                        Props::BARREL | Props::SACKS => { arr![Items::APPLE, Props::WHEAT, Props::CARROT, Items::BERRIES, Props::CABBAGE] }
                        Props::COFFIN => { arr![Items::BONES, Items::PESO, Items::COALS] }
                        _ => { arr![Items::BREAD, Items::PESO, Items::COALS, Items::STICK, Items::FEATHER, Items::APPLE] }
                    };
                    {
                        let mut j: i32 = 0;
                        let n: i32 = r.next_int_below(4);
                        while j < n {
                            b.add(&items::Stack::new_2(loot[r.next_int_below(loot.len())], 1 + r.next_int_below(3)));
                            j += 1;
                        }
                    }
                }
            }
            return b.clone();
        })
    }
    pub fn spill(&self, x: i32, y: i32, z: i32) {
        let b: Ref<Bag> = self.chest(x, y, z);
        self.chests.remove(&Game::key(x, y, z));
        if !b.is_null() {
            for s in b.s.slice() {
                if !s.is_null() {
                    self.drop_(s, x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5, self.rnd.next_gaussian(), 3., self.rnd.next_gaussian());
                }
            }
        }
    }
    pub fn spill_furnace(&self, x: i32, y: i32, z: i32) {
        let f: Ref<Furnace> = self.furnaces.remove(&Game::key(x, y, z));
        if !f.is_null() {
            for s in f.slots.s.slice() {
                if !s.is_null() {
                    self.drop_(s, x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5, self.rnd.next_gaussian(), 3., self.rnd.next_gaussian());
                }
            }
        }
    }
    pub fn smelt(&self, f: &Ref<Furnace>, dt: f64) {
        let in_: Ref<items::Stack> = f.slots.s[0].clone();
        let fu: Ref<items::Stack> = f.slots.s[1].clone();
        let out: Ref<items::Stack> = f.slots.s[2].clone();
        let to: i32 = if in_.is_null() || !in_.tool.peek().is_null() { 0 } else { Items::smelt(in_.id.get()) };
        let can: bool = to != 0 && (out.is_null() || out.id.get() == to && out.n.get() < out.max());
        if f.burn.get() > 0. { f.burn.set(max(0., f.burn.get() - dt)); }
        if can && f.burn.get() <= 0. && !fu.is_null() && Items::fuel(fu.id.get()) > 0 {
            f.burn.set(f.burn_max.put((Items::fuel(fu.id.get()) * 4) as f64));
            if fu.n.dec() - 1 <= 0 { f.slots.s.set(1, Ref::NULL); }
            f.slots.changes.add(1);
        }
        if can && f.burn.get() > 0. {
            f.work.add(dt / 3.4);
            if f.work.get() >= 1. {
                f.work.set(0.);
                let made: i32 = if self.rnd.next_double() < self.player.peek().perks.of(perk::Bonus::OVEN) { 2 } else { 1 };
                if out.is_null() { f.slots.s.set(2, items::Stack::new_2(to, made)); } else { out.n.set(min(out.max(), out.n.get() + made)); }
                if in_.n.dec() - 1 <= 0 { f.slots.s.set(0, Ref::NULL); }
                f.slots.changes.add(1);
                if to >= Items::COPPER_BAR && to <= Items::GOLD_BAR { self.goal(&s!("smelt")); }
            }
        } else { f.work.set(max(0., f.work.get() - dt)); }
    }
    // ------------------------------------------------------------ shots
    pub fn shoot(&self, by: &Ref<Actor>, t: &Ref<items::Tool>, gun: &Ref<Gun>, at: &Arr<f64>, aim: bool, moving: f64) {
        let m: Arr<f64> = by.muzzle.clone();
        let mut ox: f64 = m[0];
        let mut oy: f64 = m[1];
        let mut oz: f64 = m[2];
        if self.world.peek().solid_at(ox, oy, oz) {
            ox = by.m.x();
            oy = by.m.y() + 1.4;
            oz = by.m.z();
        }
        let mut dx: f64 = at[0] - ox;
        let mut dy: f64 = at[1] - oy;
        let mut dz: f64 = at[2] - oz;
        let mut l: f64 = (dx * dx + dy * dy + dz * dz).sqrt();
        if l < 1.2 {
            dx = self.cam.fx();
            dy = self.cam.fy();
            dz = self.cam.fz();
            l = 1.;
        }
        dx /= l;
        dy /= l;
        dz /= l;
        let mine: bool = *by == self.player.peek().a;
        let cone: f64 = gun.cone(aim, if mine && self.player.peek().perks.has(Perk::SLINGER) { 0. } else { moving });
        let pellets: i32 = gun.pellets.get() + (if mine && t.type_.get() == items::Type::SCATTER { 2 * self.player.peek().perks.n(Perk::BUCKSHOT) } else { 0 });
        for i in 0..pellets {
            let s: Ref<Shot> = Shot::new();
            let c: f64 = cone * self.rnd.next_double().sqrt();
            let q: f64 = self.rnd.next_double() * 6.283;
            let mut ux: f64 = -dz;
            let mut uz: f64 = dx;
            let ul: f64 = hypot(ux, uz) + 1e-9;
            ux /= ul;
            uz /= ul;
            let wx: f64 = dy * uz;
            let wy: f64 = dz * ux - dx * uz;
            let wz: f64 = -dy * ux;
            let a: f64 = q.cos() * c;
            let b: f64 = q.sin() * c;
            s.by.set(by.clone());
            s.x.set(ox);
            s.y.set(oy);
            s.z.set(oz);
            s.vx.set((dx + ux * a + wx * b) * gun.speed.get());
            s.vy.set((dy + wy * b) * gun.speed.get());
            s.vz.set((dz + uz * a + wz * b) * gun.speed.get());
            s.dmg.set(t.weapon.damage.get() * (if *by == self.player.peek().a { Skill::shot(&self.player.peek().stats) } else { 1. }));
            s.gem.set(t.gem.get());
            s.tool.set(t.clone());
            s.life.set(gun.range.get() / gun.speed.get());
            s.heavy.set(t.type_.get() == items::Type::SCATTER);
            self.shots.add(s.clone());
        }
        self.fx.add(Fx::STAR, ox + dx * 0.1, oy + dy * 0.1, oz + dz * 0.1, by.m.vx(), by.m.vy(), by.m.vz(), 0.42, 0.07, 0xffffe8a0_u32 as i32, 6., 0., 0.);
        self.fx.burst(Fx::PUFF, 3, ox + dx * 0.2, oy + dy * 0.2, oz + dz * 0.2, 0.05, 0.7, 0.16, 0.5, 0x80d8d4cc_u32 as i32, 0., -0.4);
        self.fx.burst(Fx::SPARK, 5, ox, oy, oz, 0.02, 4., 0.035, 0.16, 0xffffc060_u32 as i32, 5., 0.);
        self.flash.set(0.06);
        self.flash_at.set(0, ox);
        self.flash_at.set(1, oy);
        self.flash_at.set(2, oz);
        self.sound.at(&(if t.type_.get() == items::Type::PISTOL { s!("shot_pistol") } else if t.type_.get() == items::Type::SCATTER { s!("shot_scatter") } else { s!("shot_rifle") }), ox, oy, oz, 1., 0.96 + self.rnd.next_double() * 0.08);
        for o in self.mobs.look() {
            if !o.dead() && o.dist(by) < 30. && (o.kind.get() == actor::Kind::DEER || o.kind.get() == actor::Kind::SHEEP
                || o.kind.get() == actor::Kind::HEN) { o.provoked(by); }
        }
    }
    pub fn arrow(&self, a: &Ref<Actor>, at: &Arr<f64>, tip: i32, power: f64) {
        let x: f64 = a.m.x();
        let y: f64 = a.m.y() + a.m.h() * 0.78;
        let z: f64 = a.m.z();
        let dx: f64 = at[0] - x;
        let dy: f64 = at[1] - y;
        let dz: f64 = at[2] - z;
        let speed: f64 = 18. + power * 40.;
        let t: f64 = max(0.01, (dx * dx + dy * dy + dz * dz).sqrt() / speed);
        self.rock(a, x, y, z, dx / t, dy / t + min(0.55, t) * 4.9, dz / t);
        let s: Ref<Shot> = self.shots.get(self.shots.size() - 1);
        s.rock.set(false);
        s.tip.set(tip);
        s.dmg.set((3. + power * 12.) * Skill::shot(&self.player.peek().stats) * (1. + 0.18 * self.player.peek().perks.n(Perk::FLETCHER) as f64));
        self.sound.at(&s!("slice"), x, y, z, 0.75, 1.5);
    }
    pub fn rock(&self, by: &Ref<Actor>, x: f64, y: f64, z: f64, vx: f64, vy: f64, vz: f64) {
        let s: Ref<Shot> = Shot::new();
        s.by.set(by.clone());
        s.x.set(x);
        s.y.set(y);
        s.z.set(z);
        s.vx.set(vx);
        s.vy.set(vy);
        s.vz.set(vz);
        s.grav.set(9.8);
        s.life.set(4.);
        s.dmg.set(2.5 * self.foe_damage());
        s.rock.set(true);
        self.shots.add(s.clone());
    }
    /// Silk thrown by a spider: it sticks to whoever it hits.
    pub fn web(&self, by: &Ref<Actor>, x: f64, y: f64, z: f64, vx: f64, vy: f64, vz: f64) { self.web_8(by, x, y, z, vx, vy, vz, false); }
    pub fn web_8(&self, by: &Ref<Actor>, x: f64, y: f64, z: f64, vx: f64, vy: f64, vz: f64, barbed: bool) {
        self.rock(by, x, y, z, vx, vy, vz);
        let s: Ref<Shot> = self.shots.get_last();
        s.web.set(true);
        s.barbed.set(barbed);
        s.dmg.set((if barbed { 9 } else { 1 }) as f64);
    }
    pub fn fly(&self, mine: f64, theirs: f64) {
        for i in (0..=self.shots.size() - 1).rev() {
            let s: Ref<Shot> = self.shots.get(i);
            if s.by.peek().is_a::<Mob>() && !s.by.peek().can_attack_hero() {
                self.shots.remove_at(i);
                continue;
            }
            let dt: f64 = if s.by.get() == self.player.peek().a { mine } else { theirs };
            let t: f64 = min(dt, s.life.get());
            s.life.sub(dt);
            s.vy.sub(s.grav.get() * dt);
            let p: Arr<f64> = arr![s.x.get(), s.y.get(), s.z.get()];
            let q: Arr<f64> = arr![s.x.get() + s.vx.get() * t, s.y.get() + s.vy.get() * t, s.z.get() + s.vz.get() * t];
            let sp: f64 = (s.vx.get() * s.vx.get() + s.vy.get() * s.vy.get() + s.vz.get() * s.vz.get()).sqrt();
            let len: f64 = sp * t;
            let ux: f64 = s.vx.get() / sp;
            let uy: f64 = s.vy.get() / sp;
            let uz: f64 = s.vz.get() / sp;
            if len < 1e-6 || s.life.get() <= 0. {
                if s.life.get() <= 0. { self.shots.remove_at(i); }
                continue;
            }
            if !s.rock.get() && self.fx.has(&s!("Arrow Trail")) {
                self.fx.streak(&s!("Arrow Trail"), s.x.get(), s.y.get(), s.z.get(), ux, uy, uz, 1.1, 0.07, 0.10, 0x90f0f4ff_u32 as i32, 0.8);
            }
            let r: Ref<space::Ray> = self.space.peek().ray(p[0], p[1], p[2], ux, uy, uz, len, false);
            let mut best: f64 = if r.is_null() { 1. } else { r.t.get() / len };
            let mut who: Ref<Actor> = Ref::NULL;
            let mut hit: Ref<hits::Hit> = Ref::NULL;
            {
                let mut k: i32 = -1;
                while k < self.mobs.size() {
                    'c2: {
                        let o: Ref<Actor> = if k < 0 { self.player.peek().a.clone() } else { self.mobs.get(k).up_to::<Actor>().clone() };
                        if o == s.by.get() || o.dead() || !self.hostile(s.by.peek(), &o) { break 'c2; }
                        let cx: f64 = o.m.x() - p[0];
                        let cy: f64 = o.m.y() + o.m.h() / 2. - p[1];
                        let cz: f64 = o.m.z() - p[2];
                        let along: f64 = max(0., min(len, cx * ux + cy * uy + cz * uz));
                        let ex: f64 = cx - ux * along;
                        let ey: f64 = cy - uy * along;
                        let ez: f64 = cz - uz * along;
                        let rr: f64 = o.m.h() + 1.;
                        if ex * ex + ey * ey + ez * ez > rr * rr { break 'c2; }
                        let h: Ref<hits::Hit> = Hits::test(o.pose.peek(), o.model.peek().scale.get() * o.scale(), o.mask(), &p, &q,
                            if s.rock.get() { 0.14 } else { 0.035 });
                        if !h.is_null() && h.t.get() < best {
                            best = h.t.get();
                            hit = h.clone();
                            who = o.clone();
                        }
                    }
                    k += 1;
                }
            }
            if !who.is_null() {
                if !who.f.peek().is_null() && who.f.peek().safe.get() > 0. { self.dodged(&who, s.by.peek()); } else {
                    let b: Ref<actor::Blow> = actor::Blow::new();
                    b.by.set(s.by.get());
                    b.at.set(hit.clone());
                    b.damage.set(s.dmg.get());
                    let hl: f64 = hypot(ux, uz) + 1e-6;
                    b.dx.set(ux / hl);
                    b.dz.set(uz / hl);
                    b.dy.set(0.2);
                    b.push.set(if s.heavy.get() { 1.6 } else if s.rock.get() { 2.5 } else { 1.1 });
                    b.sever.set(if s.heavy.get() { 1.1 } else { 0.55 });
                    b.gem.set(s.gem.get());
                    b.tool.set(s.tool.get());
                    b.bullet.set(true);
                    b.heavy.set(false);
                    who.take(&b);
                    if s.tip.get() == Items::FIRE_ARROW { who.set_burning(max(who.burning(), 3.)); }
                    if s.tip.get() == Items::ICE_ARROW { who.set_frozen(max(who.frozen(), 2.)); }
                    if s.tip.get() == Items::VENOM_ARROW && who.kind.get() != actor::Kind::GOLEM
                        && who.kind.get() != actor::Kind::BONELING { who.venom(s.by.peek(), 5.); }
                    if s.web.get() {
                        if s.barbed.get() { who.set_bleeding(4.); }
                        who.set_webbed(4.);
                        self.fx.burst(Fx::STAR, 14, who.m.x(), who.m.y() + who.m.h() * 0.5, who.m.z(), 0.4, 1., 0.12, 0.8, 0xffe8ecff_u32 as i32, 1., 0.);
                        if who == self.player.peek().a && self.done.add(s!("web")) { self.toast(&s!("You are caught in a web. Dodge with [dodge] to tear it")); }
                    }
                    if s.by.get() == self.player.peek().a {
                        self.struck(&who, &b);
                        self.hud.hit(b.at.peek().part.get() == 1);
                    }
                    self.sound.at(&s!("hit"), hit.x.get(), hit.y.get(), hit.z.get(), 0.8, 1.25);
                }
                self.shots.remove_at(i);
                continue;
            }
            if !r.is_null() {
                let id: i32 = Blocks::what(r.v.get());
                self.fx.burst(Fx::CHUNK, if s.rock.get() { 9 } else { 5 }, r.px.get(), r.py.get(), r.pz.get(), 0.04, 2.6, 0.05, 0.5, Harvest::color(id), 0.,
                    11.);
                self.fx.burst(Fx::PUFF, 2, r.px.get(), r.py.get(), r.pz.get(), 0.03, 0.5, 0.22, 0.45, Harvest::color(id) & 0xffffff | 0x80000000_u32 as i32,
                    0., 0.);
                if !s.rock.get() && Items::tool_for(id) == 1 {
                    self.fx.burst(Fx::SPARK, 3, r.px.get(), r.py.get(), r.pz.get(), 0.02, 3., 0.03, 0.2, 0xffffe0a0_u32 as i32, 4., 6.);
                }
                if id == Blocks::GLASS { self.harvest.break_at(r.x.get(), r.y.get(), r.z.get(), &Ref::NULL, false); }
                self.sound.at(&(if Items::tool_for(id) == 1 { s!("ricochet") } else { Harvest::dig_sound(id) }), r.px.get(), r.py.get(), r.pz.get(), 0.5, 0.9
                    + self.rnd.next_double() * 0.4);
                self.shots.remove_at(i);
                continue;
            }
            if self.space.peek().medium(q[0], q[1], q[2]) == 1 {
                self.fx.burst(Fx::SPARK, 8, q[0], q[1] + 0.3, q[2], 0.05, 2.5, 0.08, 0.4, 0xffcfeef8_u32 as i32, 0.7, 9.);
                self.ring(q[0], q[1], q[2], 0.8);
                self.shots.remove_at(i);
                continue;
            }
            s.x.set(q[0]);
            s.y.set(q[1]);
            s.z.set(q[2]);
        }
    }
    // ------------------------------------------------------------ what fighters ask the game
    /// The nearest lair of a great creature: x, z, or null.
    pub fn lair_near(&self, x: f64, z: f64) -> Arr<f64> { self.places.nearest(x, z) }
    pub fn hostile(&self, a: &Ref<Actor>, b: &Ref<Actor>) -> bool {
        if *a == *b || *b == self.player.peek().a && a.is_a::<Mob>() && !a.can_attack_hero() { return false; }
        if *a == self.player.peek().a {
            let mut m: Ref<Mob> = Default::default();
            return b.bind_to(&mut m) && !m.life.peek().is_null() && !m.life.peek().place.is_null() || !b.civil() && !Tame::own(b);
        }
        // the lizard folk defend themselves
        if Tame::own(a) {
            let mut m: Ref<Mob> = Default::default();
            return b.bind_to(&mut m) && m.fair() && !b.civil();
        }
        if a.foe() {
            let mut m: Ref<Mob> = Default::default();
            let mut o: Ref<Mob> = Default::default();
            return *b == self.player.peek().a && !self.creative.get() && !self.player.peek().trinkets.king(a) || b.civil() || Tame::own(b) || a.bind_to(&mut m)
                && b.bind_to(&mut o) && (m.rivals(&o) || m.target().same_as(&o) || o.target().same_as(&m));
        }
        let mut m: Ref<Mob> = Default::default();
        let mut o: Ref<Mob> = Default::default();
        b.foe() || a.bind_to(&mut m) && m.target() == *b && !(b.bind_to(&mut o) && o.civil() && m.civil())
    }
    pub fn foe_damage(&self) -> f64 { arr![0., 0.52, 0.94, 1.35][self.opt.difficulty.get()] }
    pub fn dist(&self, o: &Ref<Actor>) -> f64 { o.dist(&self.player.peek().a) }
    pub fn shake(&self, v: f64) { self.player.peek().shake(v); }
    pub fn slow(&self, f: f64, t: f64) {
        self.slow_f.set(f);
        self.slow_t.set(t);
    }
    /// Once per kind of body: why the blows barely hurt.
    pub fn advise(&self, b: materials::Body) {
        if self.advised.add(b) { self.toast(&Materials::advice(b)); }
    }
    /// Climate at a place: -1 frozen, 0 mild, 1 desert.
    pub fn warmth(&self, x: f64, z: f64) -> f64 {
        if (x - self.climate_x.get()).abs() + (z - self.climate_z.get()).abs() > 12. {
            self.climate_x.set(x);
            self.climate_z.set(z);
            self.world.peek().main.land(x, z, &self.climate);
        }
        self.climate.T.get()
    }
    /// Night, or deep enough that no daylight comes in.
    pub fn dark_at(&self, a: &Ref<Actor>) -> bool {
        (self.sky.day.get() as f64) < 0.3 || self.world.peek().light(a.m.x(), a.m.y() + 1., a.m.z())[0] < 0.25
    }
    /// Everybody's feet and every body on the ground press the grass aside.
    pub fn treads(&self) {
        self.R.untread();
        for m in self.mobs.look() {
            if !m.dead() {
                if m.m.ground() {
                    self.R.tread(m.m.x() - self.cam.x.get(), m.m.y() - self.cam.y.get(), m.m.z() - self.cam.z.get(), 0.35 + m.m.w() * 1.3, false);
                }
            } else {
                for l in m.limps.look() {
                    let c: Arr<f64> = l.r.peek().centre();
                    let r: f64 = 0.30 + m.m.w() * 0.75;
                    if *l != m.limps.get(0) {
                        self.R.tread(c[0] - self.cam.x.get(), c[1] - self.cam.y.get() - 0.1, c[2] - self.cam.z.get(), 0.34, true);
                        continue;
                    }
                    self.R.tread(c[0] - self.cam.x.get(), c[1] - self.cam.y.get() - 0.1, c[2] - self.cam.z.get(), r, true);
                    let n: i32 = m.model.peek().rig.peek().size();
                    let h: i32 = m.model.peek().rig.peek().find(&s!("head"));
                    let f: i32 = m.model.peek().rig.peek().find(&s!("footL"));
                    if h >= 0 {
                        let p: Arr<f64> = l.p.peek().wp[h].clone();
                        self.R.tread(p[0] - self.cam.x.get(), p[1] - self.cam.y.get() - 0.1, p[2] - self.cam.z.get(), r * 0.9, true);
                    }
                    if f >= 0 {
                        let p: Arr<f64> = l.p.peek().wp[f].clone();
                        self.R.tread(p[0] - self.cam.x.get(), p[1] - self.cam.y.get() - 0.1, p[2] - self.cam.z.get(), r * 0.9, true);
                    }
                }
            }
        }
    }
    /// kind: 0 plain, 1 head hit, 2 the weapon suits the target, 3 it does not.
    pub fn number(&self, x: f64, y: f64, z: f64, v: f64, kind: i32) {
        self.numbers.add(arr![x + self.rnd.next_gaussian() * 0.15, y, z + self.rnd.next_gaussian() * 0.15, v, 0., kind as f64]);
    }
    pub fn struck(&self, o: &Ref<Actor>, b: &Ref<actor::Blow>) {
        if b.heavy.get() && !b.bullet.get() && !b.tool.peek().is_null() && b.tool.peek().has(Power::WIND) && self.clock.get() - self.wind_at.get() > 0.4 {
            self.wind_at.set(self.clock.get());
            self.magic.wind(&self.player.peek().a, b.damage.get() * 0.7);
        }
        self.hud.target.set(o.clone());
        self.hud.target_t.set(5.);
        self.player.peek().combat.set(5.);
        if b.heavy.get() { self.shake(0.22); } else { self.shake(0.08); }
        let t: Ref<items::Tool> = b.tool.get();
        if !t.is_null() && !b.bullet.get() {
            self.player.peek().wear(&t, Materials::wear(&t, Materials::body(o.kind.get()), false, b.heavy.get(), self.player.peek().a.m.wet() > 0.3));
        }
    }
    pub fn dodged(&self, o: &Ref<Actor>, by: &Ref<Actor>) {
        if *o == self.player.peek().a && self.slow_t.get() <= 0. {
            self.slow(0.28, 0.9);
            self.sound.ui(&s!("slowtime"), 0.7, 1.);
            self.hud.word(&s!("Perfect dodge"));
            self.player.peek().a.feel(face::Feel::SMIRK, 1.6);
            self.player.peek().a.f.peek().stamina.set(min(self.player.peek().a.f.peek().max_stamina.get(), self.player.peek().a.f.peek().stamina.get() + 25.));
            let mut m: Ref<Mob> = Default::default();
            if by.bind_to(&mut m) { m.stagger(0.7); }
            self.goal(&s!("dodge"));
            self.player.peek().perks.dodged();
        }
    }
    pub fn noticed(&self, m: &Ref<Mob>) {
        self.sound.at(&m.voice(false), m.m.x(), m.m.y() + 1., m.m.z(), 0.9, 1.15);
        if m.dist(&self.player.peek().a) < 40. { self.hud.alert(m); }
    }
    pub fn killed(&self, a: &Ref<Actor>, by: &Ref<Actor>) {
        let mut by = by.clone();
        if Tame::own(&by) { by = self.player.peek().a.clone(); }
        let mut w: Ref<Mob> = Default::default();
        if by.bind_to(&mut w) && w.kind.get().hunter() { w.eat(); }
        let mut q: Ref<Mob> = Default::default();
        if a.bind_to(&mut q) && !q.place.peek().is_null() { self.places.fallen(&q); }
        let mut m: Ref<Mob> = Default::default();
        if by == self.player.peek().a && a.bind_to(&mut m) { self.player.peek().perks.killed(&m); }
        let mut m: Ref<Mob> = Default::default();
        if a.bind_to(&mut m) && !m.den.peek().is_null() { self.delve.fallen(&m, &by); }
        let mut q: Ref<Mob> = Default::default();
        if a.bind_to(&mut q) && !q.road.peek().is_null() { self.road.fallen(&q, &by); }
        let mut m: Ref<Mob> = Default::default();
        if a.kind.get() == actor::Kind::FOLK && a.bind_to(&mut m) && m.road.peek().is_null() && m.tame.peek().is_null() {
            self.lost_folk.put_quiet(m.npc_key(), self.day.get());
            if by == self.player.peek().a && !m.town().is_null() { self.renown_2(&m.town().site, -5); }
        }
        if by == self.player.peek().a {
            let mut m: Ref<Mob> = Default::default();
            if a.bind_to(&mut m) { self.quests.killed(&m); }
            self.kills.add(a.kind.get().ordinal(), 1);
            let mut m: Ref<Mob> = Default::default();
            if a.bind_to(&mut m) { self.player.peek().growth.gain(Growth::foe(&m)); }
            if a.foe() { self.goal(&s!("foe")); }
            if a.kind.get() == actor::Kind::GOLEM || a.might() >= 1.5 { self.player.peek().a.act(Gesture::CHEER); } else if a.foe()
                && self.battle.get() < 3.1 { self.player.peek().a.feel(face::Feel::PROUD, 1.4); }
            if a.kind.get() == actor::Kind::GOLEM {
                self.goal(&s!("golem"));
                self.shake(0.8);
            }
            if Fiend::is(a.kind.get()) && a.kind.get() != actor::Kind::SKITTER { self.goal(&s!("fiend")); }
            if a.kind.get() == actor::Kind::DRAGON { self.goal(&s!("dragon")); }
        }
        if self.player.peek().lock.get() == *a { self.player.peek().lock.set(Ref::NULL); }
    }
    pub fn dug(&self, id: i32, ok: bool, natural: bool) {
        if ok && natural {
            self.player.peek().growth.gain(Growth::ore(id));
            self.player.peek().growth.deed(if Blocks::st().KIND[id] as i32 == Blocks::K_PLANT as i32
                || Blocks::st().KIND[id] as i32 == Blocks::K_LEAF as i32 { 0.1 } else { 0.4 });
        }
        if ok && (id == Blocks::STONE || id == Blocks::SLATE) { self.goal(&s!("stone")); }
        if ok && (id == Blocks::COPPER || id == Blocks::IRON) { self.goal(&s!("ore")); }
        if id == Blocks::DIAMOND && ok { self.goal(&s!("diamond")); }
    }
    pub fn talk(&self, m: &Ref<Mob>) {
        if Court::talk(&me(self), m) || self.heights.talk(m) || self.places.talk(m) || self.road.talk(m) { return; }
        self.trade(m);
    }
    pub fn trade(&self, m: &Ref<Mob>) {
        self.talking.set(m.clone());
        self.menu.greet(m);
        m.act(if m.trust() < 0. { Gesture::FUME } else if m.rnd.next_boolean() { Gesture::GREET } else { Gesture::TALK });
        let after: f64 = if self.player.peek().a.person.peek().voice_set.get() > 0 { self.voices.remark(&s!("hello")) } else { 0. };
        self.voices.answer(m, after);
        self.player.peek().a.feel(face::Feel::GLAD, 2.5);
        self.menu.open(Menu::TRADE, false);
        self.goal(&s!("talk"));
    }
    /// Turns the land into blocks or into smooth ground, as chosen in the options.
    pub fn look(&self) {
        if !self.world.peek().is_null() {
            self.world.peek().look(self.opt.blocks.get());
            self.R.new_scene();
            self.world.peek().remesh_all();
            self.lifted(&self.player.peek().a.m);
            for m in self.mobs.look() { self.lifted(&m.m); }
        } else { Blocks::look(self.opt.blocks.get()); }
    }
    /// Blocks may reach a little higher than the smooth ground did.
    pub fn lifted(&self, m: &Ref<Mover>) {
        let f: f64 = self.world.peek().floor(m.x(), m.y() + 1.2, m.z());
        // On a slope the new block beside the player can intersect one foot.
        // Make room on the original tile before the movement solver lifts the player.
        if Blocks::st().CUBIC.get() && m.ground() && m.w() < 0.49 && (f - m.y()).abs() < 1.05 && !m.free_3(m.x(), f + 0.005, m.z()) {
            let bx: f64 = m.x().floor();
            let bz: f64 = m.z().floor();
            let x: f64 = clamp(m.x(), bx + m.w() + 0.005, bx + 1. - m.w() - 0.005);
            let z: f64 = clamp(m.z(), bz + m.w() + 0.005, bz + 1. - m.w() - 0.005);
            if m.free_3(x, f + 0.005, z) {
                m.set_x(x);
                m.set_z(z);
                m.set_y(f + 0.005);
                return;
            }
        }
        if f > m.y() && f < m.y() + 1.2 { m.set_y(f); }
    }
    pub fn toast(&self, s: &Str) { self.hud.toast(s); }
    pub fn style(&self, s: &Ref<Style>) { self.hud.style(s); }
    pub fn sleep(&self, x: i32, y: i32, z: i32) {
        self.player.peek().spawn_x.set(x as f64 + 0.5);
        self.player.peek().spawn_y.set(y as f64 + 0.7);
        self.player.peek().spawn_z.set(z as f64 + 0.5);
        self.goal(&s!("bed"));
        if self.time.get() > 0.23 && self.time.get() < 0.72 {
            self.toast(&s!("You will wake up here. Sleep when it is dark, and you wake up well rested"));
            return;
        }
        for m in self.mobs.look() {
            if !m.dead() && m.foe() && m.dist(&self.player.peek().a) < 12. {
                self.toast(&s!("Not while enemies are near"));
                return;
            }
        }
        self.fade_t.set(0.);
        self.at_fade.set({
            let this = me(self);
            fun!(move || {
                if this.time.get() > 0.5 { this.day.add(1); }
                this.time.set(0.262);
                this.player.peek().a.set_hp(this.player.peek().a.max());
                this.player.peek().lore.rest();
                let cosy: f64 = this.rooms.cosy(x, y, z);
                this.player.peek().lore.rested.mul(cosy);
                this.sound.ui(&s!("wake"), 0.7, 1.);
                this.hud.banner(&cat!("Day ", this.day.get()), &cat!("Well rested for ", round(30. * cosy), " minutes",
                    if cosy > 1.55 { s!(": a real home") } else { s!("") }));
                this.save();
            })
        });
    }
    pub fn respawn(&self) {
        self.menu.close();
        self.fade_t.set(0.6);
        self.at_fade.set({
            let this = me(self);
            fun!(move || {
                let a: Ref<Actor> = this.player.peek().a.clone();
                a.revive(this.player.peek().spawn_x.get(), this.player.peek().spawn_y.get() + 0.1, this.player.peek().spawn_z.get());
                this.marks.woke();
                this.player.peek().perks.clear();
                this.shelter.set(9.);
                this.quiet_spawn.set(35.);
                this.mobs.remove_if(|m: &Ref<Mob>| m.foe() && !m.kind.get().large() && m.road.peek().is_null() && hypot(m.m.x() - a.m.x(),
                    m.m.z() - a.m.z()) < 30.);
                for m in this.mobs.look() { m.set_target(&Ref::NULL); }
                this.cam.x.set(a.m.x());
                this.cam.z.set(a.m.z());
                this.pets(&a);
                if !this.marks.graves.is_empty() { this.toast(&s!("Your things wait at your tombstone. It is marked on the map")); }
                this.R.cut();
            })
        });
    }
    pub fn goal(&self, id: &Str) {
        if self.state.get() != Game::PLAY || !self.done.add(id.clone()) { return; }
        let a: Ref<Achievement> = Achievement::for_key(id);
        if !a.is_null() {
            let pays: bool = !self.creative.get() && !self.player.peek().growth.done();
            self.player.peek().growth.milestone(a.xp as f64);
            self.hud.earned(&a, pays);
            return;
        }
        for goal in Game::st().GOALS.slice() {
            if goal[0].equals(id) {
                self.player.peek().growth.gain(Growth::GOAL);
                self.hud.goal(&goal[1]);
                self.sound.ui(&s!("goal"), 0.4, 1.);
            }
        }
    }
    pub fn next_goal(&self) -> Str {
        for g in Game::st().GOALS.slice() {
            if !self.done.contains(&g[0].clone()) { return g[1].clone(); }
        }
        Str::NULL
    }
    /// Which state and continent the player is in, and which part of the map is known now.
    pub fn where_am_i(&self) {
        let x: f64 = self.player.peek().a.m.x();
        let z: f64 = self.player.peek().a.m.z();
        let r: i32 = 3;
        for i in -r..=r {
            for j in -r..=r {
                if i * i + j * j <= r * r + 1 { self.known.add(Atlas::cell(x + (i * Atlas::KNOWN) as f64, z + (j * Atlas::KNOWN) as f64)); }
            }
        }
        self.world.peek().main.land(x, z, &self.climate);
        self.climate_x.set(x);
        self.climate_z.set(z);
        let dry: bool = self.climate.land.get() > 0.3;
        self.region.set(self.world.peek().shared.planet.region(x, z, (if dry { 1 } else { -1 }) as f64));
        let s: Ref<planet::State> = if dry { self.world.peek().shared.planet.state(x, z, &self.edge) } else { Ref::NULL };
        if s != self.entering.get() {
            self.entering.set(s.clone());
            self.state_t.set(0.);
        } else { self.state_t.add(0.4); }
        if !s.is_null() && s != self.here.get() && self.state_t.get() > 1.1 && self.edge[0] > 6. {
            self.here.set(s.clone());
            self.hud.banner(&s.full(), self.region.peek());
        } else if s.is_null() && self.state_t.get() > 6. && !self.here.peek().is_null() {
            self.here.set(Ref::NULL);
            self.hud.banner(self.region.peek(), &s!("Open sea"));
        }
    }
    pub fn discover(&self) {
        self.where_am_i();
        let mut b: i32 = self.world.peek().biome(self.player.peek().a.m.x(), self.player.peek().a.m.z());
        let l: Arr<f64> = self.world.peek().light(self.player.peek().a.m.x(), self.player.peek().a.m.y() + 1., self.player.peek().a.m.z());
        if l[0] < 0.15 && self.player.peek().a.m.y() < 55. { b = 11; }
        if b == self.last_biome.get() { self.biome_t.add(0.4); } else {
            self.last_biome.set(b);
            self.biome_t.set(0.);
        }
        if b >= 0 && self.biome_t.get() > 1.6 && self.visited.add(b) {
            self.hud.banner(&Gen::st().BIOMES[b], &s!("Discovered"));
            self.player.peek().growth.find(Growth::LAND);
            self.sound.ui(&s!("goal"), 0.3, 0.8);
        }
    }
    pub fn search(&self) {
        if self.blind.get() {
            {
                let mut n: i32 = 0;
                while n < 6 && !self.routes.is_empty() {
                    self.routes.poll().run();
                    n += 1;
                }
            }
            return;
        }
        for i in 0..self.ways.len() {
            if (self.ways[i].is_null() || self.ways[i].done.get()) && !self.routes.is_empty() {
                self.ways.set(i, self.routes.poll());
                if !self.ways[i].done.get() {
                    Game::st().SCOUTS.execute(&{
                        let it = self.ways[i].clone(); fun!(move || it.run())
                    });
                }
            }
        }
    }
    pub fn folk(&self) {
        {
            let mut q: Fun<dyn Fn()> = Default::default();
            while !({ q = self.later.poll(); q.clone() }).is_null() { (q)(); }
        }
        let pc: i32 = self.player.peek().a.m.x().floor() as i32 >> 5;
        let qc: i32 = self.player.peek().a.m.z().floor() as i32 >> 5;
        for dz in -4..=4 {
            for dx in -4..=4 {
                let c: Ref<Chunk> = self.world.peek().chunk(pc + dx, qc + dz);
                if c.is_null() || c.state.get() != Chunk::READY || c.npcs.peek().len() == 0 { continue; }
                let mut t: Ref<Town> = Ref::NULL;
                {
                    let mut i: i32 = 0;
                    while i < c.npcs.peek().len() {
                        'c3: {
                            let k: i64 = Game::key(c.npcs.peek()[i], c.npcs.peek()[i + 1], c.npcs.peek()[i + 2]);
                            let lost: Option<i32> = self.lost_folk.get(&k);
                            if !lost.is_none() {
                                if self.day.get() <= lost.unwrap_or_else(|| rt::shared::null()) { break 'c3; }
                                self.lost_folk.remove(&k);
                            }
                            for m in self.mobs.look() {
                                if m.npc_key() == k { break 'c3; }
                            }
                            let x: f64 = c.npcs.peek()[i] as f64 + 0.5;
                            let z: f64 = c.npcs.peek()[i + 2] as f64 + 0.5;
                            if !self.world.peek().ready(x, z) { break 'c3; }
                            if t.is_null() { t = self.world.peek().gen_().town_at(x, z, 40.); }
                            let deep: Ref<Place> = if t.is_null() { self.world.peek().gen_().well_at(x, c.npcs.peek()[i + 1] as f64, z) } else { Ref::NULL };
                            // nobody lives their day down there while no one is near
                            if !deep.is_null() && hypot(self.player.peek().a.m.x() - x, self.player.peek().a.m.z() - z) > 78. { break 'c3; }
                            let m: Ref<Mob> = Folk::appear(&me(self), c.npcs.peek(), i, &t, &deep, k);
                            if !m.is_null() { self.mobs.add(m.clone()); }
                        }
                        i += Chunk::FOLK;
                    }
                }
            }
        }
        let t: Ref<Town> = self.world.peek().gen_().town_at(self.player.peek().a.m.x(), self.player.peek().a.m.z(), 0.);
        if t != self.town.get() {
            self.town.set(t.clone());
            if !t.is_null() {
                if self.done.add(cat!("town ", Settle::key(t.site.x.get(), t.site.z.get()))) { self.player.peek().growth.find(Growth::TOWN); }
                self.goal(&s!("village"));
                self.hud.banner(t.site.name.peek(), &(if self.renown(&t.site) <= Game::OUTLAW { s!("You are not welcome here") } else { t.site.about() }));
            }
        }
    }
    pub fn can_rise(&self, k: actor::Kind) -> bool { k != actor::Kind::BONELING || (self.sky.day.get() as f64) < 0.3 }
    pub fn night_watch(&self, site: i64, distance: f64) {
        if distance < 25. && self.done.add(cat!("nightWatch", site)) { self.toast(&s!("These dead rise after dark. Return at night to face them.")); }
    }
    pub fn spawn(&self) {
        let mut herd: i32 = 0;
        let mut foes: i32 = 0;
        for m in self.mobs.look() {
            if !m.dead() && !Tame::own(m.up_to::<Actor>()) {
                if m.foe() { foes += 1; } else if m.kind.get() != actor::Kind::FOLK { herd += 1; }
            }
        }
        let mut a: f64 = self.rnd.next_double() * 6.283;
        let mut r: f64 = 26. + self.rnd.next_double() * 44.;
        let mut x: f64 = self.player.peek().a.m.x() + a.sin() * r;
        let mut z: f64 = self.player.peek().a.m.z() + a.cos() * r;
        if !self.world.peek().ready(x, z) || !self.world.peek().ready(x + 4., z + 4.) || !self.world.peek().ready(x - 4., z - 4.) { return; }
        let mut top: f64 = self.world.peek().floor(x, (Blocks::H - 6) as f64, z);
        let night: bool = (self.sky.day.get() as f64) < 0.3 && self.state.get() == Game::PLAY;
        let bio: i32 = self.world.peek().biome(x, z);
        let soil: bool = top > Blocks::SEA as f64 + 0.5 && self.world.peek().id(x.floor() as i32, (top - 0.3).floor() as i32,
            z.floor() as i32) <= Blocks::REDROCK;
        let farm: bool = !self.world.peek().main.town_at(x, z, 34.).is_null();
        if herd < 14 && !night && self.rnd.next_int_below(3) > 0 {
            if soil && self.rnd.next_int_below(if farm { 4 } else { 7 }) == 0 && self.few(true) < 3 {
                let o: Ref<kin::One> = Kin::of(&Wilds::companion(bio, farm, self.shore(x, top, z), &self.rnd));
                if !o.is_null() && o.here() {
                    self.family(o.of, &o, if o.name.equals(&s!("Pond Duck")) || o.name.equals(&s!("Woolly Lamb")) { 2
                        + self.rnd.next_int_below(2) } else { 1 }, x, top, z);
                }
            } else if soil {
                let k: actor::Kind = Wilds::grazer(bio, farm, &self.rnd);
                self.group(k, Wilds::herd(k, &self.rnd), x, top, z);
            }
            return;
        }
        if self.quiet_spawn.get() > 0. || self.peaceful.get() || foes >= 1 + self.opt.difficulty.get() * 2 || r < 36.
            || self.rnd.next_int_below(4) != 0 { return; }
        if soil && !farm && !self.peaceful.get() && r > 40. && self.prowling() < max(1, self.opt.difficulty.get() - 1)
            && self.rnd.next_int_below(if night { 5 } else { 7 }) == 0 && !self.safe(x, z) {
            let k: actor::Kind = Wilds::hunter(bio, &self.rnd);
            {
                let mut i: i32 = 0;
                while k == actor::Kind::GATOR && i < 30 && !self.shore(x, top, z) {
                    // alligators look for a place at the water
                    a = self.rnd.next_double() * 6.283;
                    r = 40. + self.rnd.next_double() * 32.;
                    x = self.player.peek().a.m.x() + a.sin() * r;
                    z = self.player.peek().a.m.z() + a.cos() * r;
                    top = if self.world.peek().ready(x, z) { self.world.peek().floor(x, (Blocks::H - 6) as f64, z) } else { 0. };
                    if !Wilds::swamp(self.world.peek().biome(x, z)) || top < Blocks::SEA as f64 { top = 0.; }
                    i += 1;
                }
            }
            if !k.is_null() && (k != actor::Kind::GATOR || top > 0. && self.shore(x, top, z)) {
                self.group(k, Wilds::herd(k, &self.rnd), x, top, z);
                return;
            }
        }
        if self.peaceful.get() || foes >= 6 + self.opt.difficulty.get() * 3 { return; }
        let y: f64 = self.player.peek().a.m.y() - 14. + self.rnd.next_double() * 26.;
        let f: f64 = self.world.peek().floor(x, min(y, top - 6.), z);
        if f > 3. && f < top - 6. && !self.delve.holds(x, f + 0.5, z) {
            let l: Arr<f64> = self.world.peek().light(x, f + 0.6, z);
            if l[0] < 0.2 && l[1] < 0.3 && l[2] < 0.45 && self.player.peek().a.m.y() < top + 30. && !self.world.peek().solid_at(x, f + 1.6, z)
                && self.space.peek().medium(x, f + 0.3, z) == 0 {
                let q: i32 = self.rnd.next_int_below(100);
                if self.few(false) < 6 && self.rnd.next_int_below(4) == 0 && !self.family(Wilds::small_below(&self.rnd), &Ref::NULL, 1
                    + self.rnd.next_int_below(3), x, f, z).is_null() { return; }
                let big: actor::Kind = if self.seasoned(x, z) && self.rnd.next_int_below(5) == 0 { Wilds::lurker(f, &self.rnd) } else { actor::Kind::NULL };
                let k: actor::Kind = if !big.is_null() { big } else if f < 34. && q < 8 { actor::Kind::GOLEM } else if night
                    && q < 45 { actor::Kind::BONELING } else if q < 75 { actor::Kind::GLOB } else { actor::Kind::GRUK };
                if k == actor::Kind::GOLEM || !big.is_null() {
                    if self.world.peek().solid_at(x, f + 2.8, z) { return; }
                    for m in self.mobs.look() {
                        if m.kind.get() == k { return; }
                    }
                }
                self.group(k, if k == actor::Kind::GRUK { 2 } else { Wilds::pack(k, &self.rnd) }, x, f, z);
                return;
            }
        }
        if top <= Blocks::SEA as f64 + 0.3 || self.safe(x, z) || self.world.peek().light(x, top + 0.6, z)[1] > 0.3 { return; }
        if self.seasoned(x, z) && r > 38. && self.rnd.next_int_below(if night { 7 } else { 34 }) == 0 {
            let k: actor::Kind = Wilds::fiend(bio, night, &self.rnd);
            if !k.is_null() {
                for m in self.mobs.look() {
                    if m.kind.get() == k && !m.dead() { return; }
                }
                if !self.group(k, Wilds::pack(k, &self.rnd), x, top, z).is_null() && self.few(false) < 6 { self.family(k, &Ref::NULL, 1
                    + self.rnd.next_int_below(3), x + 2., top, z + 2.); }
                return;
            }
        }
        if self.few(false) < 6 && self.rnd.next_int_below(if night { 5 } else { 12 }) == 0 && !self.family(Wilds::small(bio, night, self.shore(x, top, z),
            &self.rnd), &Ref::NULL, 1 + self.rnd.next_int_below(3), x, top, z).is_null() { return; }
        let camp: bool = !night && self.rnd.next_int_below(26) == 0 && r > 45.;
        if !night && !camp { return; }
        if night && self.rnd.next_int_below(3) > 0 { return; }
        let q: i32 = self.rnd.next_int_below(100);
        let k: actor::Kind = if camp { actor::Kind::GRUK } else if q < 40 { actor::Kind::BONELING } else if q < 68 { actor::Kind::GLOB } else { actor::Kind::GRUK };
        self.group(k, if camp { 2 } else { 1 }, x, top, z);
    }
    /// Villages keep their lamps lit, so monsters stay out.
    pub fn safe(&self, x: f64, z: f64) -> bool {
        for m in self.mobs.look() {
            if m.kind.get() == actor::Kind::FOLK && hypot(m.m.x() - x, m.m.z() - z) < 34. { return true; }
        }
        hypot(self.player.peek().spawn_x.get() - x, self.player.peek().spawn_z.get() - z) < 16. || !self.world.peek().main.town_at(x, z, 16.).is_null()
    }
    /// For tests: lets animals and monsters appear many times over.
    pub fn populate(&self, tries: i32) {
        for i in 0..tries { self.spawn(); }
    }
    /// The great monsters keep away from the place where a journey begins.
    pub fn seasoned(&self, x: f64, z: f64) -> bool {
        self.player.peek().growth.level.get() >= 4 || hypot(x - self.home0[0], z - self.home0[1]) > 420.
    }
    /// Predators around the hero.
    pub fn prowling(&self) -> i32 {
        let mut n: i32 = 0;
        for m in self.mobs.look() {
            if !m.dead() && m.kind.get().hunter() && !Tame::own(m.up_to::<Actor>()) && m.den.peek().is_null() { n += 1; }
        }
        n
    }
    /// Is there water within a few steps?
    pub fn shore(&self, x: f64, y: f64, z: f64) -> bool {
        for i in 0..16 {
            let a: f64 = i as f64 * 0.3927;
            let r: f64 = (if i % 2 == 0 { 3 } else { 7 }) as f64;
            for k in -3..=0 {
                if self.world.peek().id((x + a.sin() * r).floor() as i32, y.floor() as i32 + k, (z
                    + a.cos() * r).floor() as i32) == Blocks::WATER { return true; }
            }
        }
        false
    }
    /// Smaller relatives of the great monsters, or wild companions, around the hero.
    pub fn few(&self, pals: bool) -> i32 {
        let mut n: i32 = 0;
        for m in self.mobs.look() {
            if !m.kin.peek().is_null() && !m.dead() && m.tame.peek().is_null() && m.den.peek().is_null() && m.kin.peek().pal() == pals { n += 1; }
        }
        n
    }
    /// Smaller relatives of a great monster: o, or some that have a body. Null when nobody came.
    pub fn family(&self, k: actor::Kind, o: &Ref<kin::One>, n: i32, x: f64, y: f64, z: f64) -> Ref<Mob> {
        let mut last: Ref<Mob> = Ref::NULL;
        for i in 0_i32..n {
            let q: Ref<kin::One> = if !o.is_null() { o.clone() } else { Kin::pick(k, &self.rnd) };
            if q.is_null() { return last; }
            let a: f64 = i as f64 * 2.4 + self.rnd.next_double();
            let px: f64 = x + a.sin() * i as f64 * 1.2;
            let pz: f64 = z + a.cos() * i as f64 * 1.2;
            if !self.world.peek().ready(px, pz) { continue; }
            let f: f64 = self.world.peek().floor(px, y + 3., pz);
            if f < 0. || (f - y).abs() > 4. { continue; }
            let m: Ref<Mob> = Mob::of(&me(self), k, px, f + 0.05, pz).kin(&q);
            if !m.m.free_3(px, f + 0.3, pz) { continue; }
            self.mobs.add(m.clone());
            last = m.clone();
        }
        last
    }
    pub fn group(&self, k: actor::Kind, n: i32, x: f64, y: f64, z: f64) -> Ref<Mob> {
        if !self.can_rise(k) { return Ref::NULL; }
        let mut m: Ref<Mob> = Ref::NULL;
        for i in 0_i32..n {
            let px: f64 = x + self.rnd.next_gaussian() * i as f64;
            let pz: f64 = z + self.rnd.next_gaussian() * i as f64;
            if !self.world.peek().ready(px, pz) { continue; }
            let f: f64 = self.world.peek().floor(px, y + 3., pz);
            if f < 0. || (f - y).abs() > 4. { continue; }
            m = Mob::of(&me(self), k, px, f + 0.05, pz);
            if !m.m.free_3(px, f + 0.3, pz) { continue; }
            if k == actor::Kind::BONELING {
                m.set_emerging(1.);
                if self.rnd.next_int_below(3) == 0 { m.risen(); }
            }
            self.mobs.add(m.clone());
        }
        m
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Furnace {
    pub slots: Fin<Ref<Bag>>,
    pub burn: Var<f64>,
    pub burn_max: Var<f64>,
    pub work: Var<f64>,
}
impl rt::Obj for Furnace {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 229, name: "hp.Game$Furnace", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.slots, to); }
}
#[allow(dead_code)]
impl Furnace {
    pub fn new() -> Ref<Furnace> {
        let it = Ref::<Furnace>::alloc(); it.construct(); it
    }
    pub fn construct(&self) { Fin::init(&self.slots, Bag::new(3)); }
}

/// Something that lies on the ground. Its numbers lie in a record, which Rust reads and writes as well, see items.rs.
#[derive(Default)]
#[repr(C)]
pub struct Drop {
    pub s: Var<Ref<items::Stack>>,
    pub body: Fin<Ref<crate::engine::phys::body::Body>>,
    pub rec: Fin<i64>,
}
impl rt::Obj for Drop {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 230, name: "hp.Game$Drop", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.s, to);
        rt::cycles::see(&self.body, to);
    }
}
#[allow(dead_code)]
impl Drop {
    pub fn new() -> Ref<Drop> {
        let it = Ref::<Drop>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {
        Fin::init(&self.body, crate::engine::phys::body::Body::new_1(&crate::engine::phys::body::Body::st().things.get()));
        Fin::init(&self.rec, self.body.at.get());
    }
    pub fn x(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 0) }
    pub fn set_x(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 0, v) }
    pub fn y(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 1) }
    pub fn set_y(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 1, v) }
    pub fn z(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 2) }
    pub fn set_z(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 2, v) }
    pub fn vx(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 3) }
    pub fn set_vx(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 3, v) }
    pub fn vy(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 4) }
    pub fn set_vy(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 4, v) }
    pub fn vz(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 5) }
    pub fn set_vz(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 5, v) }
    pub fn age(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 6) }
    pub fn set_age(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 6, v) }
    pub fn spin(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 7) }
    pub fn set_spin(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 7, v) }
    pub fn rest(&self) -> bool { crate::engine::phys::body::Body::is(self.rec.get(), 9) }
    pub fn set_rest(&self, v: bool) -> bool { crate::engine::phys::body::Body::is_3(self.rec.get(), 9, v) }
    /// Only to be looked at.
    pub fn show(&self) -> bool { crate::engine::phys::body::Body::is(self.rec.get(), 10) }
    pub fn set_show(&self, v: bool) -> bool { crate::engine::phys::body::Body::is_3(self.rec.get(), 10, v) }
    /// 0 lying, 1 hovering above the ground.
    pub fn lift(&self) -> f64 { crate::engine::phys::body::Body::number(self.rec.get(), 8) }
    pub fn set_lift(&self, v: f64) -> f64 { crate::engine::phys::body::Body::number_3(self.rec.get(), 8, v) }
}

#[derive(Default)]
#[repr(C)]
pub struct Shot {
    pub barbed: Var<bool>,
    pub tip: Var<i32>,
    pub by: Var<Ref<Actor>>,
    pub x: Var<f64>,
    pub y: Var<f64>,
    pub z: Var<f64>,
    pub vx: Var<f64>,
    pub vy: Var<f64>,
    pub vz: Var<f64>,
    pub dmg: Var<f64>,
    pub life: Var<f64>,
    pub grav: Var<f64>,
    pub gem: Var<i32>,
    pub tool: Var<Ref<items::Tool>>,
    pub rock: Var<bool>,
    pub heavy: Var<bool>,
    pub web: Var<bool>,
}
impl rt::Obj for Shot {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 231, name: "hp.Game$Shot", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.by, to);
        rt::cycles::see(&self.tool, to);
    }
}
#[allow(dead_code)]
impl Shot {
    pub fn new() -> Ref<Shot> {
        let it = Ref::<Shot>::alloc(); it.construct(); it
    }
    pub fn construct(&self) {}
}


impl Game {
    /// A ring spreads where the water around this place has its surface.
    pub fn ring(&self, x: f64, y: f64, z: f64, size: f64) {
        let (i, j) = (x.floor() as i32, z.floor() as i32);
        let mut level = self.world.peek().level(i, j) as f64;
        if level <= 0. {
            // water that somebody poured has no level of its own
            let wet = |k: i32| self.world.peek().id(i, k, j) == Blocks::WATER;
            let y = y.floor() as i32;
            level = (y - 2..y + 3).rev().find(|&k| wet(k) && !wet(k + 1)).map_or(0., |k| k as f64 + 0.88);
        }
        if level > 0. && (y - level).abs() < 2.5 {
            self.R.ripple(x, level, z, size);
        }
    }
    /// Whoever wades or swims close by leaves rings behind: the faster and the bigger, the stronger.
    pub fn wakes(&self, dt: f64) {
        let t = self.wake.get() - dt;
        self.wake.set(if t > 0. { t } else { 0.26 });
        if t > 0. || self.state.get() != Game::PLAY {
            return;
        }
        let c = [self.cam.x.get(), self.cam.z.get()];
        let one = |a: &Ref<Actor>| {
            let m = &a.m;
            let v = hypot(m.vx(), m.vz());
            if m.wet() > 0.03 && m.wet() < 0.98 && v > 0.35 && hypot(m.x() - c[0], m.z() - c[1]) < 32. {
                self.ring(m.x() + m.vx() / v * m.w() * 0.6, m.y() + m.h() * m.wet(), m.z() + m.vz() / v * m.w() * 0.6, ((0.14 + v * 0.07) * (0.6 + m.w())).min(0.8));
            }
        };
        one(&self.player.peek().a);
        for a in self.mobs.iter() {
            one(&a.up_to::<Actor>());
        }
    }
    /// Rain wets the land within a minute and fills hollows more slowly; afterwards it dries, the hollows last.
    pub fn soak(&self, dt: f64) {
        let rain = if self.state.get() == Game::PLAY { self.air.rain.get() } else { 0. };
        let step = |v: f32, to: f64, up: f64, down: f64| {
            let d = to - v as f64;
            (v as f64 + d.clamp(-dt / down, dt / up)).clamp(0., 1.) as f32
        };
        self.R.wet.set(step(self.R.wet.get(), (rain * 1.6).min(1.), 25., 150.));
        self.R.rain.set(rain as f32);
        self.R.puddles.set(step(self.R.puddles.get(), if rain > 0.15 { rain.min(1.) } else { 0. }, 90., 300.));
    }
}
