#[allow(unused_imports)]
use crate::prelude::*;

/// What is known about every block, plant and creature: its name, the tool it needs, what it gives and where it is found. Used by the label under the sky and
/// by the guide.
pub struct Facts;
/// What all of `Facts` share.
#[derive(Default)]
pub struct FactsStatics {
    /// How things are sorted in the guide.
    pub GROUPS: Fin<Arr<Str>>,
    pub NAMES: Fin<Map<i32, Str>>,
    // ------------------------------------------------------------ tools
    pub TOOL: Fin<Arr<Str>>,
    pub LEAST: Fin<Arr<Str>>,
    // ------------------------------------------------------------ what it gives
    pub GIVES: Fin<Map<i32, Str>>,
    pub GIVEN: Fin<Map<i32, Arr<i32>>>,
    pub all: Var<Arr<i32>>,
}
static FACTS_STATICS: rt::shared::Statics<FactsStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Facts {
    #[inline]
    pub fn st() -> &'static FactsStatics { FACTS_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static FactsStatics) {
        Fin::init(&st.GROUPS, arr![s!("All"), s!("Land"), s!("Ores"), s!("Metals and gems"), s!("Plants"), s!("From creatures"), s!("Food"), s!("Building"),
            s!("Furniture"), s!("Other")]);
        Fin::init(&st.NAMES, Map::new());
        {
            let n: Arr<Any> = arr![Any::of(Blocks::GRASS), Any::of(s!("Turf")), Any::of(Blocks::PATH), Any::of(s!("Trodden Path")), Any::of(Blocks::TILTH),
                Any::of(s!("Ploughed Field")), Any::of(Blocks::BEDROCK), Any::of(s!("World Root")), Any::of(Blocks::COAL), Any::of(s!("Coal Ore")),
                Any::of(Blocks::COPPER), Any::of(s!("Copper Ore")), Any::of(Blocks::IRON), Any::of(s!("Iron Ore")), Any::of(Blocks::GOLD),
                Any::of(s!("Gold Ore")), Any::of(Blocks::RUBY), Any::of(s!("Ruby Ore")), Any::of(Blocks::SAPPHIRE), Any::of(s!("Sapphire Ore")),
                Any::of(Blocks::DIAMOND), Any::of(s!("Diamond Ore")), Any::of(Blocks::LUMINITE), Any::of(s!("Luminite Ore")), Any::of(Blocks::AMBER),
                Any::of(s!("Amber Ore")), Any::of(Blocks::NIGHTGLASS), Any::of(s!("Nightglass")), Any::of(Blocks::EMBERITE), Any::of(s!("Emberite Ore")),
                Any::of(Blocks::FROSTSTEEL), Any::of(s!("Froststeel Ore")), Any::of(Blocks::MOONSILVER), Any::of(s!("Moonsilver Ore")),
                Any::of(Blocks::SKYSILVER), Any::of(s!("Skysilver Ore")), Any::of(Blocks::STARMETAL), Any::of(s!("Starmetal Ore")), Any::of(Blocks::PESO_ORE),
                Any::of(s!("pesoGem Ore")), Any::of(Blocks::PESO_DEEP), Any::of(s!("Deep pesoGem Ore")), Any::of(Blocks::WATER), Any::of(s!("Water")),
                Any::of(Blocks::LAVA), Any::of(s!("Lava")), Any::of(Blocks::T_OAK), Any::of(s!("Oak Tree")), Any::of(Blocks::T_BIRCH),
                Any::of(s!("Birch Tree")), Any::of(Blocks::T_PINE), Any::of(s!("Pine Tree")), Any::of(Blocks::T_PALM), Any::of(s!("Palm Tree")),
                Any::of(Blocks::T_CHERRY), Any::of(s!("Cherry Tree")), Any::of(Blocks::T_JUNGLE), Any::of(s!("Jungle Tree")), Any::of(Blocks::L_OAK),
                Any::of(s!("Oak Leaves")), Any::of(Blocks::L_BIRCH), Any::of(s!("Birch Leaves")), Any::of(Blocks::L_PINE), Any::of(s!("Pine Needles")),
                Any::of(Blocks::L_AUTUMN), Any::of(s!("Amber Leaves")), Any::of(Blocks::L_CHERRY), Any::of(s!("Cherry Blossom")), Any::of(Blocks::L_JUNGLE),
                Any::of(s!("Jungle Leaves")), Any::of(Blocks::L_ACACIA), Any::of(s!("Steppe Leaves")), Any::of(Blocks::L_ANCIENT),
                Any::of(s!("Ancient Leaves")), Any::of(Blocks::L_WILLOW), Any::of(s!("Willow Leaves")), Any::of(Blocks::L_ELDER), Any::of(s!("Elder Leaves")),
                Any::of(Blocks::TALLGRASS), Any::of(s!("Tall Grass")), Any::of(Blocks::MUSHROOM), Any::of(s!("Mushroom")), Any::of(Blocks::BERRY),
                Any::of(s!("Berry Bush")), Any::of(Blocks::DEADBUSH), Any::of(s!("Dry Bush")), Any::of(Blocks::PALMTOP), Any::of(s!("Palm Crown")),
                Any::of(Blocks::STALAG), Any::of(s!("Dripstone")), Any::of(Blocks::STALAC), Any::of(s!("Dripstone")), Any::of(Blocks::BIGGLOW),
                Any::of(s!("Giant Glowcap"))];
            for i in (0..n.len()).step_by(2) { Facts::st().NAMES.put_quiet(n[i].clone().take::<i32>(), n[i + 1].clone().take::<Str>()); }
        }
        Fin::init(&st.TOOL, arr![s!("Bare hands"), s!("Pickaxe"), s!("Axe"), s!("Shovel")]);
        Fin::init(&st.LEAST, arr![s!(""), s!(""), s!("stone"), s!("copper"), s!("iron"), s!("diamond")]);
        Fin::init(&st.GIVES, Map::new());
        Fin::init(&st.GIVEN, Map::new());
    }
    /// Name of a voxel in the world, never null.
    pub fn name(v: i32) -> Str {
        if Den::is(v & 255) { return Den::of(v).name.clone(); }
        let id: i32 = Blocks::what(v);
        let s: Str = Facts::st().NAMES.get(&id);
        if !s.is_null() { return s; }
        if !Items::st().DEF[id].is_null() { Items::st().DEF[id].clone().name.clone() } else { s!("Something odd") }
    }
    pub fn plant(id: i32) -> bool {
        let k: i32 = Blocks::st().KIND[id] as i32;
        k == Blocks::K_PLANT as i32 || k == Blocks::K_LEAF as i32
    }
    /// The tool in words, such as "Pickaxe, iron or better".
    pub fn tool(id: i32) -> Str {
        if id == Blocks::BEDROCK { return s!("Nothing breaks it"); }
        let t: i32 = Items::tool_for(id);
        let least: i32 = Items::tier(id);
        if t == 0 || Facts::plant(id) { return s!("Bare hands"); }
        if least >= 2 {
            return cat!(Facts::st().TOOL[t].clone(), ", ", Facts::st().LEAST[min(5, least)].clone(), " or better");
        }
        if t == 1 { s!("Any pickaxe") } else { cat!(Facts::st().TOOL[t].clone(), ", or bare hands with patience") }
    }
    /// Short form for the label: what to take in hand.
    pub fn brief(id: i32) -> Str {
        if id == Blocks::BEDROCK { return s!("unbreakable"); }
        let t: i32 = Items::tool_for(id);
        let least: i32 = Items::tier(id);
        if t == 0 || Facts::plant(id) { s!("by hand") } else if least >= 2 { cat!(Facts::cap(&Facts::st().LEAST[min(5, least)]), " ",
            Facts::low(&Facts::st().TOOL[t])) } else { Facts::st().TOOL[t].clone() }
    }
    /// Whether what is in hand gets the drop: 2 right tool, 1 works but slowly, 0 gives nothing.
    pub fn suits(id: i32, t: &Ref<items::Tool>) -> i32 {
        if id == Blocks::BEDROCK { return 0; }
        let want: i32 = Items::tool_for(id);
        let least: i32 = Items::tier(id);
        if want == 0 || Facts::plant(id) { return 2; }
        let right: bool = !t.is_null() && (if want == 1 { t.type_.get() == items::Type::PICK
            || t.type_.get() == items::Type::HAMMER } else if want == 2 { t.type_.get() == items::Type::AXE
            || t.type_.get() == items::Type::GREATAXE } else { t.type_.get() == items::Type::SHOVEL });
        if least > 0 && (!right || t.tier() < least) { return 0; }
        if right { 2 } else { 1 }
    }
    /// Everything that can fall out of a voxel.
    pub fn given(v: i32) -> Arr<i32> {
        Facts::st().GIVEN.compute_if_absent(if Blocks::lib(v) { Blocks::what(v) } else { v & 0x80ff }, |&k: &i32| {
            let k = Some(k);
            let r: Random = Random::new(5);
            let s: Set<i32> = Set::sorted();
            for i in 0..60 {
                let d: Arr<Arr<i32>> = Items::drops(v, &r, 0);
                if !d.is_null() {
                    for q in d.slice() {
                        if q[1] > 0 && q[0] > 0 { s.add(q[0]); }
                    }
                }
            }
            return s.to_list().map(|&i: &i32| {
                let i = Some(i);
                i.unwrap_or_else(|| rt::shared::null())
            }).to_arr();
        })
    }
    pub fn gives(v: i32) -> Str {
        Facts::st().GIVES.compute_if_absent(if Blocks::lib(v) { Blocks::what(v) } else { v & 0x80ff }, |&k: &i32| {
            let k = Some(k);
            let b: Text = Text::new();
            for i in Facts::given(v).iter() {
                if Items::st().DEF[i].is_null() { continue; }
                if b.len() > 0 { b.append(&s!(", ")); }
                b.append(&Items::st().DEF[i].clone().name);
            }
            return b.to_str();
        })
    }
    // ------------------------------------------------------------ where it is found
    /// Where a thing comes from, or null when it is made.
    pub fn where_(id: i32) -> Str {
        if !Trinket::of(id).is_null() { return cat!("Kept by ", Trinket::of(id).where_, ". Vaults and peddlers have one now and then"); }
        let mut s: Str = match id {
            _ if waterbeds::found(id).is_some() => { s!(waterbeds::found(id).unwrap()) }
            Blocks::DIRT | Blocks::GRASS => { s!("Everywhere under meadows and woods") }
            Blocks::STONE | Blocks::COBBLE => { s!("Rock anywhere. Broken stone becomes cobble; smelt cobble to get smooth stone back") }
            Blocks::SAND => { s!("Beaches, deserts, river banks") }
            Blocks::SNOW => { s!("Frostfell, Pinewatch and high peaks") }
            Blocks::REDROCK => { s!("Sunscar Desert and the Painted Badlands") }
            Blocks::CLAY => { s!("Beds of lakes and rivers, marshes") }
            Blocks::SLATE => { s!("Dark rock deep underground") }
            Blocks::OBSIDIAN => { s!("Deep down, where water runs into lava") }
            Blocks::MOSS => { s!("Wet rock in woods, jungle and old places") }
            Blocks::ICE => { s!("Frozen lakes and ice caves") }
            Blocks::SKYSTONE => { s!("Floating isles") }
            Blocks::COMB => { s!("Walls of hives, in deep caves and dry lands") }
            Blocks::HOARD => { s!("Under dragons, on the highest peaks") }
            Blocks::ANCIENTWOOD => { s!("The giant ancient trees, and roots under floating isles") }
            Blocks::CAPFLESH | Blocks::STEMFLESH => { s!("Giant mushrooms of the Shimmercap Glade") }
            Blocks::CRYSTAL_CYAN | Blocks::CRYSTAL_PINK => { s!("Crystal caves and lonely spires in the open land") }
            Blocks::CACTUS => { s!("Sunscar Desert") }
            Blocks::HEATHER => { s!("Heatherfell Moor") }
            Blocks::REED => { s!("Shallow water") }
            Blocks::LILY => { s!("Still water in the Mirefen Marsh") }
            Props::WHEAT | Props::PUMPKIN | Props::CABBAGE | Props::CARROT | Props::GRAPES | Blocks::TILTH | Blocks::PATH => { s!("Fields, gardens and roads of villages. Farmers sell what they grow") }
            Blocks::MOONBLOOM => { s!("Opens at night in the Elderwood and the Glade") }
            Blocks::GLOWFRUIT | Blocks::GLOWCAP => { s!("Caves and dark woods, where water sleeps") }
            Blocks::FERN => { s!("Jungle and deep woods") }
            Blocks::FL_RED | Blocks::FL_YELLOW | Blocks::FL_BLUE | Blocks::FL_WHITE => { s!("Meadows and flower fields") }
            Blocks::SAPLING => { s!("Falls from leaves. Plant it and wait") }
            Blocks::LOG_OAK | Blocks::LOG_BIRCH | Blocks::LOG_PINE | Blocks::LOG_PALM | Blocks::LOG_CHERRY => { s!("Fell the tree: chop its trunk") }
            Items::COALS => { s!("Black ore in hills and caves, or burn logs in a furnace") }
            Items::RAW_COPPER => { s!("Orange ore in hills and upper caves") }
            Items::RAW_IRON => { s!("Pale brown ore at any depth") }
            Items::RAW_GOLD => { s!("Yellow ore, deeper than the sea floor") }
            Items::RUBY_GEM | Items::SAPPHIRE_GEM => { s!("Deep rock, near lava") }
            Items::DIAMOND_GEM => { s!("The deepest rock, and golems") }
            Items::LUMINITE_GEM => { s!("Glowing veins in caverns, and golems") }
            Items::AMBER_GEM => { s!("Upper rock and hills") }
            Items::RAW_EMBER => { s!("Painted Badlands, deserts, beside lava") }
            Items::RAW_FROST => { s!("High in cold mountains") }
            Items::RAW_MOON => { s!("Under the Shimmercap Glade and in glowing caverns") }
            Items::RAW_SKY => { s!("Floating isles") }
            Items::RAW_STAR => { s!("Near the very top of the highest peaks") }
            Items::NIGHTSHARD => { s!("Black-violet glass beside lava, deep down") }
            Items::PESO => { s!("Green ore in hills, purple ore in the deep, purses of monsters and people, chests") }
            Items::BONES => { s!("Bonelings, who walk at night and in crypts") }
            Items::HIDE => { s!("Deer, boars, cows, horses, wolves, bears and big cats") }
            Items::FEATHER | Items::EGG => { s!("Hens") }
            Items::MEAT => { s!("Gruks carry some around") }
            Items::JELLY => { s!("Globs") }
            Items::FANG => { s!("Wolves, bears, big cats, alligators and boars") }
            Items::ANTLER => { s!("Deer") }
            Items::CORE => { s!("Golems") }
            Blocks::WOOL => { s!("Sheep and camels") }
            Items::BERRIES => { s!("Berry bushes") }
            Items::SHROOM => { s!("Mushrooms in shade, and Gruks") }
            Items::FIBER => { s!("Tall grass and cobwebs") }
            Items::ROYALJELLY => { s!("Queens of hives, deep under hills and mountains") }
            Items::DRAGONHEART => { s!("Dragons, on the highest peaks") }
            Items::MINOHORN => { s!("Minotaurs, in deep caves and in the dry lands") }
            Items::HONEY => { s!("Beehives and farmers") }
            Items::APPLE => { s!("Falls from the leaves of oaks and cherry trees") }
            Items::BUTTER => { s!("Churned from wheat on a farm. Farmers and innkeepers sell it") }
            Items::FISH => { s!("Bought from fishers") }
            Items::RELIC => { s!("The heart of an old place. It belongs to somebody") }
            _ => { Str::NULL }
        };
        if s.is_null() && Props::is(id) {
            s = match id {
                Props::WEB | Props::BONEPILE | Props::SPIKES | Props::COFFIN => { s!("Crypts, mines and other old places") }
                Props::STATUE | Props::BELL | Props::THRONE => { s!("Stands in a town's square or main hall and belongs to everybody there") }
                _ => {
                    if Facts::made(id) { Str::NULL } else { s!("Made by people who learned the craft. Ask in the workshops of a town") }
                }
            };
        }
        if s.is_null() && !Meat::of(id).is_null() { s = if Meat::set_raw(id) { Meat::of(id).from.clone() } else { Str::NULL }; }
        if s.is_null() {
            let m: Ref<materials::Source> = Materials::source(id);
            if !m.is_null() { s = m.where_.clone(); }
        }
        s
    }
    pub fn made(id: i32) -> bool {
        for r in Items::st().RECIPES.look() {
            if r.out == id { return true; }
        }
        false
    }
    // ------------------------------------------------------------ the list for the guide
    /// Everything that can be carried, by group; tools, garments, spell books and potions have pages of their own.
    pub fn group(id: i32) -> i32 {
        if id >= Items::BREW0 && id < Meat::MEAT0 || id == Items::TOOL || id == Items::WEAR || id == Items::RELIC { return -1; }
        if !Items::st().FOOD[id].is_null() { return 6; }
        match id {
            Items::RAW_COPPER | Items::RAW_IRON | Items::RAW_GOLD | Items::RAW_EMBER | Items::RAW_FROST | Items::RAW_MOON | Items::RAW_SKY | Items::RAW_STAR | Items::COALS => { 2 }
            Items::COPPER_BAR | Items::IRON_BAR | Items::GOLD_BAR | Items::EMBER_BAR | Items::FROST_BAR | Items::MOON_BAR | Items::SKY_BAR | Items::STAR_BAR | Items::NIGHTSHARD | Items::RUBY_GEM | Items::SAPPHIRE_GEM | Items::DIAMOND_GEM | Items::LUMINITE_GEM | Items::AMBER_GEM | Items::PESO => { 3 }
            Items::BONES | Items::HIDE | Items::FEATHER | Items::JELLY | Items::FANG | Items::ANTLER | Items::CORE | Blocks::WOOL | Items::OGREBONE | Items::SINEW | Items::MIMICWOOD | Items::SILK | Items::VENOMFANG | Items::CHITIN | Items::WRAITHCLOTH | Items::DRAGONSCALE | Items::DRAGONTOOTH | Items::DRAGONHEART | Items::MINOHORN | Items::LIVINGSTONE | Items::SHADEHEART | Items::WINTERHEART | Items::CINDERHEART => { 5 }
            Blocks::GRASS | Blocks::DIRT | Blocks::STONE | Blocks::SAND | Blocks::SNOW | Blocks::REDROCK | Blocks::CLAY | Blocks::SLATE | Blocks::MOSS | Blocks::ICE | Blocks::SKYSTONE | Blocks::CRYSTAL_CYAN | Blocks::CRYSTAL_PINK => { 1 }
            _ if waterbeds::is(id) => { 1 }
            Blocks::ANCIENTWOOD | Blocks::CAPFLESH | Blocks::STEMFLESH | Blocks::CACTUS | Blocks::LOG_OAK | Blocks::LOG_BIRCH | Blocks::LOG_PINE | Blocks::LOG_PALM | Blocks::LOG_CHERRY | Items::FIBER => { 4 }
            Blocks::BENCH | Blocks::FURNACE | Blocks::CHEST | Blocks::BED | Blocks::SHELF | Blocks::DOOR | Blocks::LADDER | Blocks::TORCH | Blocks::LANTERN | Blocks::LAMP => { 8 }
            _ => {
                if Blocks::block(id) {
                    if Blocks::st().KIND[id] as i32 == Blocks::K_PLANT as i32 { 4 } else if Props::is(id) { 8 } else { 7 }
                } else if !Spell::of(id).is_null() { -1 } else { 9 }
            }
        }
    }
    pub fn all() -> Arr<i32> {
        if Facts::st().all.peek().is_null() {
            let l: List<i32> = List::new();
            for g in 1..Facts::st().GROUPS.len() {
                for i in 1..Items::COUNT {
                    if !Items::st().DEF[i].is_null() && !Items::st().DEF[i].name.is_empty() && Facts::group(i) == g { l.add(i); }
                }
            }
            Facts::st().all.set(l.clone().map(|&i: &i32| {
                let i = Some(i);
                i.unwrap_or_else(|| rt::shared::null())
            }).to_arr());
        }
        Facts::st().all.get()
    }
    // ------------------------------------------------------------ creatures
    pub fn swims(k: actor::Kind) -> bool { Swim::swims(k) }
    /// For the guide: how it lives, and what works against it.
    pub fn beast(k: actor::Kind) -> Arr<Str> {
        match k {
            actor::Kind::SHEEP => {
                arr![s!("Sheep"), s!("Grazes in flocks. When one takes fright, the whole flock runs with it. Wolves live on them."),
                    s!("Take some and leave some: where the sheep are gone, wolves look for other food.")]
            }
            actor::Kind::BOAR => {
                arr![s!("Boar"), s!("Roots about in woods. Minds its own business until somebody hits it, then it charges."),
                    s!("Step aside with [dodge] and strike its flank.")]
            }
            actor::Kind::DEER => {
                arr![s!("Deer"), s!("Shy and very fast. It hears running feet from fourteen metres, walking feet from eight."),
                    s!("Crouch with [crouch] to get close, or use a rifle.")]
            }
            actor::Kind::HEN => {
                arr![s!("Hen"), s!("Pecks around farms and meadows and runs from every wolf."), s!("Gives feathers, and sometimes an egg.")]
            }
            actor::Kind::WOLF => {
                arr![s!("Wolf"), s!("Hunts deer, sheep, rabbits and hens in woods and cold lands, and goes for you only when hungry. If one attacks, the others join in."), s!("Drop raw meat: a fed wolf leaves you alone for minutes. In a fight, keep your back to a wall.")]
            }
            actor::Kind::COW => {
                arr![s!("Cow"), s!("Grazes in meadows and around villages, slowly and all day long. Runs from everything that growls."),
                    s!("Beef heals more than most meat. A furnace turns it into steak.")]
            }
            actor::Kind::PIG => {
                arr![s!("Pig"), s!("Roots in the ground around farms, woods and marshes, and now and then digs up a mushroom."),
                    s!("Stay near a pig for a while and pick up what it finds.")]
            }
            actor::Kind::RABBIT => {
                arr![s!("Rabbit"), s!("Small, quick, and never runs straight. White in the snow, brown everywhere else. Everybody hunts it."),
                    s!("Crouch with [crouch] to get close, or use a rifle.")]
            }
            actor::Kind::DONKEY => {
                arr![s!("Donkey"), s!("Stubborn and brave. It does not run from wolves, it kicks them, and the flock around it is safer for that."),
                    s!("Leave it alone. Its hooves hurt you as much as a wolf.")]
            }
            actor::Kind::HORSE => {
                arr![s!("Horse"), s!("Lives in herds on the steppe and in the fields. The whole herd bolts when somebody comes running."),
                    s!("Walk up and [Use] to ride. Match three balance cues to tame it. Feed fruit or vegetables to heal. [Lock] then [Use] near a second tame adult to breed. Foals grow up after a day of play.")]
            }
            actor::Kind::CAMEL => {
                arr![s!("Camel"), s!("Crosses deserts that nobody else likes. Calm, until somebody hits it. It does not forget."),
                    s!("Its hair makes wool as good as a sheep's.")]
            }
            actor::Kind::GATOR => {
                arr![s!("Alligator"), s!("Lies still at the water in marshes and jungles and waits until something comes close. Bites hard, but does not go far from the bank."), s!("Look before you walk along the water. Step away and it gives up. A fed one stays where it is.")]
            }
            actor::Kind::BEAR => {
                arr![s!("Bear"), s!("Lives alone in deep woods and mountains. It does not hunt you: it warns you first, standing up and roaring. Whoever stays has been told."), s!("Walk away when it stands up. Or drop meat, fish or honey, and it forgets about you.")]
            }
            actor::Kind::CAT => {
                arr![s!("Sabercat"), s!("Follows quietly, low in the grass, and leaps when you look the other way. Comes in the colour of its land: tawny, white or black."), s!("Look at it: it stops when it is seen. Badly hurt, it gives up and runs.")]
            }
            actor::Kind::GLOB => {
                arr![s!("Glob"), s!("A hungry jelly that moves by leaps. Swallows heavy blows, but not blades."),
                    s!("Cut it. Copper sparks stun it, froststeel stops it.")]
            }
            actor::Kind::GRUK => {
                arr![s!("Gruk"), s!("Small, green and greedy. They camp out in the open by day, raid villages by night, and some throw stones from afar."),
                    s!("Take the stone throwers first. The rest run when their raid fails.")]
            }
            actor::Kind::BONELING => {
                arr![s!("Boneling"), s!("The dead of old wars, still at their posts. They wake at night and in crypts, and lift their blade when they see your blow coming."), s!("Crush them: points slip between the ribs. Gold and moonsilver scatter them. Some would rather be laid to rest than beaten.")]
            }
            actor::Kind::GOLEM => {
                arr![s!("Golem"), s!("Built to guard places whose builders are long gone. Slow, patient, enormous."),
                    s!("Hammer, mace or pickaxe. Dodge the slow swing with [dodge], then strike.")]
            }
            actor::Kind::OGRE => {
                arr![s!("Ogre"), s!("As tall as a door frame and always hungry. It sleeps by day in woods, on moors and in the hills, and walks at night with a club made of somebody it knew."), s!("Two pieces of meat, and it has nothing against you for minutes. Asleep it can be passed on tiptoe. Its blow is slow: dodge, then strike.")]
            }
            actor::Kind::TROLL => {
                arr![s!("Troll"), s!("Lives in cold lands and caves. Its wounds close while you watch, and sunlight turns it to stone until dusk."),
                    s!("Fire stops the mending. Lead it into the morning sun, and a pickaxe breaks what a sword could not.")]
            }
            actor::Kind::BULL => {
                arr![s!("Minotaur"), s!("Walks in circles because its people were built for mazes. Lowers its head, scrapes the ground, and runs in a straight line."), s!("Stand in front of a wall and step aside: it stuns itself. The horn it leaves makes smaller foes run.")]
            }
            actor::Kind::MIMIC => {
                arr![s!("Mimic"), s!("Looks like a chest in a deep place and waits, for years if it must. It eats pesoGems, and people who love them."),
                    s!("A real chest does not breathe. Axes are good against it, and what it swallowed is yours.")]
            }
            actor::Kind::WEAVER => {
                arr![s!("Weaver"), s!("A spider as big as a pony. Throws silk from afar and bites whoever sticks in it. The bite is poisonous."),
                    s!("A dodge with [dodge] tears the web. It fears fire. Its silk makes light clothes and gliders.")]
            }
            actor::Kind::SKITTER => {
                arr![s!("Skitter"), s!("Works for its hive and never for itself. Alone it is nothing; it is never alone."),
                    s!("Hit one, and every other one nearby knows. Fight them in a narrow tunnel.")]
            }
            actor::Kind::QUEEN => {
                arr![s!("Hive Queen"), s!("Lies in the deepest chamber of a hive and has not seen the sky since her youth. Calls new workers out of their eggs when she is in danger."), s!("Go for her, not for the workers. Fire helps. Royal jelly heals everything.")]
            }
            actor::Kind::WRAITH => {
                arr![s!("Wraith"), s!("Somebody who was forgotten. Walks at night on moors, in marshes and old woods, and drinks magic from whoever comes near."), s!("Plain steel passes through. Use magic, a gem, gold or moonsilver, and stand by a light: it fades in the sun.")]
            }
            actor::Kind::GARGOYLE => {
                arr![s!("Gargoyle"), s!("Sits on castles and old towers as a statue all day long. At night it remembers what it was put there for."),
                    s!("By day a hammer may settle the matter early. By night watch the sky: it drops on you and climbs again.")]
            }
            actor::Kind::HOUND => {
                arr![s!("Crypt Hound"), s!("Buried with its master, collar and all, and still on guard. Runs in twos and threes over moors at night, and in crypts."), s!("Drop a bone in front of it: it remembers. A mace does the rest.")]
            }
            actor::Kind::LYNX => {
                arr![s!("Rime Lynx"), s!("Hunts alone in the snow lands, with ice in its mane. Creeps closer while you look the other way, and its bite freezes."), s!("Look at it, and keep fire at hand. Frost does nothing to it.")]
            }
            actor::Kind::BARROW => {
                arr![s!("Barrow Boar"), s!("Slept on a burial mound for so long that the mound came along. It carries the stones, and what was laid under them. Rests by day on the moors."), s!("It charges in a straight line: step aside in front of a wall. Crouch past it while it sleeps.")]
            }
            actor::Kind::COLOSSUS => {
                arr![s!("Root Colossus"), s!("The oldest thing in the old woods. It sleeps standing among the trees and harms nobody, until one of them falls near it."), s!("Fell no tree around it, or bring an axe and fire. When it lifts both arms, get away from the ground around it.")]
            }
            actor::Kind::TOLLKEEPER => {
                arr![s!("Tollkeeper"), s!("Kept the bell at a bridge that is gone. Walks the roads at night, asks everybody for the toll, and rings for the dead when nobody pays."), s!("Ten pesoGems on the ground, and it lets you pass.")]
            }
            actor::Kind::LICH => {
                arr![s!("Vesper Lich"), s!("Read one page further than anybody should. Holds the deepest rooms of crypts and towers, throws spells from afar and calls the dead to stand between you."), s!("Get close, bring light, and do not count on magic.")]
            }
            actor::Kind::WIDOW => {
                arr![s!("Iron Widow"), s!("Clockwork that a locksmith built to guard a vault, long before anybody remembers which one. It still spins, only its thread is wire now."), s!("Blades slide off. Use a hammer, or lay down an iron bar: it stops to mend itself with it and forgets you.")]
            }
            actor::Kind::SALT => {
                arr![s!("Saltbound"), s!("A sailor who went down with the ship and came back up the beach. The anchor is still tied to the wrist, and it throws it."), s!("Stay out of its line when it swings the chain. It mends in water, so fight it on dry sand. A warm stew reminds it who it was.")]
            }
            actor::Kind::TOAD => {
                arr![s!("Mire Toad"), s!("Older than the marsh, and big enough to carry a garden on its back. Swallows whatever its tongue brings home."),
                    s!("Hop aside when it opens its mouth. It loves beetles: a piece of chitin keeps it busy.")]
            }
            actor::Kind::BASILISK => {
                arr![s!("Glass Basilisk"), s!("Grew among crystals until it was one. Whoever holds its gaze slowly turns as stiff as the statues around its den."), s!("Look away, or raise a shield: it cannot bear its own reflection. Hammers and maces crack it.")]
            }
            actor::Kind::DRAKE => {
                arr![s!("Belfry Drake"), s!("A small cousin of the dragons that nests in towers and old steeples. It rings the bells by accident, and is ashamed of it."), s!("Shoot it while it hangs in the air. Frost makes it land. It does not mind fire at all.")]
            }
            actor::Kind::MANTICORE => {
                arr![s!("Cave Manticore"), s!("The face of a lion, the wings of a bat, and at the other end something nobody should have to look at twice."),
                    s!("Its tail strikes over its head, so stay at its side. The poison is worse than the claws.")]
            }
            actor::Kind::HYDRA => {
                arr![s!("Catacomb Hydra"), s!("Three heads that do not agree about anything except you. Cut one off and it grows back, a little angrier."),
                    s!("Fire closes the wound: set it alight and what is lost stays lost.")]
            }
            actor::Kind::MOON => {
                arr![s!("Moon Eater"), s!("A moth that drinks moonlight, and sleeps through the day with its wings spread. The dust from them makes people drowsy."), s!("Get out of the dust cloud. It burns easily, and by day it hardly wakes.")]
            }
            actor::Kind::PAL => {
                arr![s!("Companions"), s!("Kettle sprites, loaf cats, brook otters and a dozen more. They live around villages, gardens and quiet water, and bring small gifts to whoever they like."), s!("They hurt nobody. Something from a kitchen is all it takes.")]
            }
            actor::Kind::HAG => {
                arr![s!("Briar Hag"), s!("Lives in old woods and marshes, wears what falls from the trees, and knows what every mushroom is good for. Roots do what she says, and her nails are poisonous."), s!("Three mushrooms on the ground buy a potion. Otherwise fire, and never stand still when the ground stirs.")]
            }
            actor::Kind::SEXTON => {
                arr![s!("Pale Sexton"), s!("Dug graves until one was left over. Keeps digging on moors at night, and holds the door to the deepest room of every crypt. Each blow it lands mends it."), s!("Do not let it hit you. Crush it, and step off the ground that moves.")]
            }
            actor::Kind::GUTTER => {
                arr![s!("Gutterkin"), s!("Rat folk from mines and cellars. They do not want to hurt anybody, they want pesoGems: one hit, a hand in your pocket, and gone."), s!("Catch the one who runs and everything comes back. A piece of bread makes friends.")]
            }
            actor::Kind::WAX => {
                arr![s!("Wax Pilgrim"), s!("Walks through caves and sunken temples with its own light, on the way to somewhere it has forgotten. Harms nobody who does not harm it."), s!("Let it walk ahead: it lights the way. In a fight it burns what it touches, and fire melts it.")]
            }
            actor::Kind::DRAGON => {
                arr![s!("Dragon"), s!("Sleeps on its hoard on the highest peaks. Every land has its own: fire in the hot, frost in the cold, storm and poison in between."), s!("Walk softly, or crouch, and it sleeps on. Lay five hundred pesoGems before it, and it leaves you in peace. In a fight run sideways from its breath and strike when it lands.")]
            }
            _ => {
                arr![s!("People"), s!("Everybody in a village has a name, an age and a job, and remembers what you did."), s!("Hurt one, and the guards come.")]
            }
        }
    }
    /// One line about an animal, for the sign that names what is in sight.
    pub fn mood(m: &Ref<Mob>, crouch: bool) -> Str {
        if !m.kin.peek().is_null() && m.target().is_null() { return m.kin.get().about.clone(); }
        if m.fed() > 0. { return s!("Has eaten. Leaves you alone"); }
        match m.kind.get() {
            actor::Kind::PAL => { if m.kin.peek().is_null() { s!("Peaceful") } else { m.kin.get().about.clone() } }
            actor::Kind::DEER | actor::Kind::RABBIT => { if crouch { s!("Has not noticed you") } else { s!("Shy: crouch to get close") } }
            actor::Kind::BOAR | actor::Kind::DONKEY | actor::Kind::CAMEL => { s!("Leave it alone, or be ready") }
            actor::Kind::HORSE => { s!("Walk up and [Use] to ride. Balance through three bucks.") }
            _ => { s!("Peaceful") }
        }
    }
    pub fn pretty(k: actor::Kind) -> Str { Facts::beast(k)[0].clone() }
    pub fn cap(s: &Str) -> Str { if s.is_empty() { s.clone() } else { cat!(upper(s.char_at(0)), s.substring(1)) } }
    pub fn low(s: &Str) -> Str { if s.is_empty() { s.clone() } else { cat!(lower(s.char_at(0)), s.substring(1)) } }
}

