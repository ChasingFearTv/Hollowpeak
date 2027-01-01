#[allow(unused_imports)]
use crate::prelude::*;

/// The cards a hero can pick from at every level. Copies of a card stack in one slot, up to its limit.
/// Numbers in curly brackets count once per copy; bonuses are added up by Perks, everything else a card does is written there too.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Perk(pub i16);
#[derive(Default)]
pub struct PerkData {
    pub title: Fin<Str>,
    pub text: Fin<Str>,
    pub rarity: Fin<Rarity>,
    pub way: Fin<Way>,
    /// How many copies count.
    pub most: Fin<i32>,
    /// The item shown on the card.
    pub icon: Fin<i32>,
    pub bonus: Fin<Bonus>,
    pub each: Fin<f64>,
    /// What one copy adds to each of the five skills.
    pub adds: Fin<Arr<i32>>,
}
rt::kinds!(Perk, PerkData, PerkStatics, "hp.Perk", ["SHARP", "HEAVY_HAND", "IRON_GRIP", "WRISTS", "DEEP_CUTS", "BONEBREAKER", "COUNTER", "KNUCKLES", "FALLING",
    "FIRST_BLOW", "DUELIST", "WHIRLWIND", "CLEAVER", "FROST_EDGE", "EMBER_EDGE", "BLOOD_FEAST", "BERSERKER", "STORM_EDGE", "MERCY", "STEADY", "SAVER",
    "LOADER", "HAWK", "CLOSE", "LONG_SHOT", "BUCKSHOT", "SLINGER", "MARKED", "RICOCHET", "BLAST", "BRIGHT", "WELL", "CLEAR_WATER", "CHANT", "MAGE_SKIN",
    "ECHO", "THIEF", "RUNIC", "BLOOD_MAGIC", "STORM_CALL", "OVERFLOW", "TOUGH", "BIG_HEART", "LONG_BREATH", "EATER", "BOOTS", "WARM", "MENDER", "THORNY",
    "ADRENALINE", "VICTOR", "BULWARK", "SECOND_WIND", "LAST_STAND", "PHOENIX", "FEET", "RUNNER", "GOAT", "DOLPHIN", "SAILOR", "PATHFINDER", "SPRING",
    "WIND_RIDER", "SLIPPERY", "CAT_EYES", "PERFECT", "NOSE", "AIR_STEP", "COMET", "ORE_SENSE", "BACK", "WOODCUTTER", "GARDENER", "MASON", "COOK", "PROSPECTOR",
    "LUCKY_DIG", "DEEP_MINER", "GEM_EYES", "SMITH", "STRONG_ARM", "NIMBLE", "STURDY", "KEEN", "CHARM", "TITAN", "DANCER", "OLD_SOUL", "LEADER", "WAR_MAGE",
    "LEGEND", "TONGUE", "MAGNET", "FRIEND", "STORYTELLER", "LUCKY_STAR", "CUTPURSE", "HUNTER", "COLLECTOR", "SOFT", "AMBUSH", "MOONBORN", "SUNBORN", "VEIL",
    "GLOBLING", "HEN", "MOTH", "WOLF", "TUSKER", "FAWN", "PEBBLE", "WAR_CRY", "SMOKE", "DASH", "SLAM", "SPRINGWELL", "BLADE_STORM", "STAG", "VEILED", "MARROW",
    "ANVIL", "HANDS", "QUIET_HOUR", "FLETCHER", "ANTIDOTE", "MORPH",
    "ASHGLASS", "BELL_RINGER", "UNDERTOW", "WICK_CUTTER", "RED_THREAD",
    "WINTERMINT", "COALHEART", "GALE_HOOK", "PINION", "NAIL_THE_SKY",
    "SIGNAL_FIRE", "DEAD_LETTER", "COLD_IRON", "BREACH", "CROSSWIND",
    "THIRD_EYE", "WITCH_HAZEL", "STORM_VESSEL", "BLOT", "MAGEBREAKER",
    "KINDLING", "PAPER_MOON", "SUN_DIAL", "COLD_SNAP", "SIREN_SONG",
    "BRIAR_DEBT", "LODESTONE", "HOURGLASS", "SAINTS_KNOT", "LION_RAMPANT",
    "SALT_CIRCLE", "CINDER_COAT", "SNOWBLIND", "LAST_LANTERN", "MERCY_BELL",
    "RAINCATCHER", "DRY_THUNDER", "FOG_WALKER", "DUNE_READER", "WHITE_HEARTH",
    "ASH_EATER", "VEIL_DANCER", "BREAKWATER", "PEARL_DIVER", "REEF_RUNNER",
    "WINDLASS", "CLIFF_BLOOM", "VAULTING_FOX", "SAND_SKIPPER", "NIGHT_WATCH",
    "TRAIL_RATIONS", "ORCHARD_PACT", "STONE_SOUP", "HEARTH_SONG", "WELL_FED",
    "QUIET_FORGE", "SHAFT_LIGHT", "GOLD_FEVER", "GRAVE_MOSS", "HUNTMASTER",
    "KINGBREAKER", "SOUL_CAIRN", "NIGHT_TITHE", "WILD_HUNT", "VARG_OF_THE_FJORD",
    "THE_HOLLOW_PRIOR", "QUEEN_OF_THORNS", "THE_SUN_JACKAL", "THE_DROWNED_KING", "THE_RED_ORACLE"]);
/// What all of `Perk` share.
#[derive(Default)]
pub struct PerkStatics {
    pub ALL: Fin<Arr<Perk>>,
    // the thing shown on each card: weapon type, head, gem; piece of clothing, material; or simply an item
    pub THINGS: Fin<Map<Perk, Ref<items::Stack>>>,
    pub all: rt::shared::Kinds<Perk, PerkData>,
}
static PERK_STATICS: rt::shared::Statics<PerkStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Perk {
    // blades and fists
    pub const SHARP: Perk = Perk(0);
    pub const HEAVY_HAND: Perk = Perk(1);
    pub const IRON_GRIP: Perk = Perk(2);
    pub const WRISTS: Perk = Perk(3);
    pub const DEEP_CUTS: Perk = Perk(4);
    pub const BONEBREAKER: Perk = Perk(5);
    pub const COUNTER: Perk = Perk(6);
    pub const KNUCKLES: Perk = Perk(7);
    pub const FALLING: Perk = Perk(8);
    pub const FIRST_BLOW: Perk = Perk(9);
    pub const DUELIST: Perk = Perk(10);
    pub const WHIRLWIND: Perk = Perk(11);
    pub const CLEAVER: Perk = Perk(12);
    pub const FROST_EDGE: Perk = Perk(13);
    pub const EMBER_EDGE: Perk = Perk(14);
    pub const BLOOD_FEAST: Perk = Perk(15);
    pub const BERSERKER: Perk = Perk(16);
    pub const STORM_EDGE: Perk = Perk(17);
    pub const MERCY: Perk = Perk(18);
    // guns
    pub const STEADY: Perk = Perk(19);
    pub const SAVER: Perk = Perk(20);
    pub const LOADER: Perk = Perk(21);
    pub const HAWK: Perk = Perk(22);
    pub const CLOSE: Perk = Perk(23);
    pub const LONG_SHOT: Perk = Perk(24);
    pub const BUCKSHOT: Perk = Perk(25);
    pub const SLINGER: Perk = Perk(26);
    pub const MARKED: Perk = Perk(27);
    pub const RICOCHET: Perk = Perk(28);
    pub const BLAST: Perk = Perk(29);
    // magic
    pub const BRIGHT: Perk = Perk(30);
    pub const WELL: Perk = Perk(31);
    pub const CLEAR_WATER: Perk = Perk(32);
    pub const CHANT: Perk = Perk(33);
    pub const MAGE_SKIN: Perk = Perk(34);
    pub const ECHO: Perk = Perk(35);
    pub const THIEF: Perk = Perk(36);
    pub const RUNIC: Perk = Perk(37);
    pub const BLOOD_MAGIC: Perk = Perk(38);
    pub const STORM_CALL: Perk = Perk(39);
    pub const OVERFLOW: Perk = Perk(40);
    // body
    pub const TOUGH: Perk = Perk(41);
    pub const BIG_HEART: Perk = Perk(42);
    pub const LONG_BREATH: Perk = Perk(43);
    pub const EATER: Perk = Perk(44);
    pub const BOOTS: Perk = Perk(45);
    pub const WARM: Perk = Perk(46);
    pub const MENDER: Perk = Perk(47);
    pub const THORNY: Perk = Perk(48);
    pub const ADRENALINE: Perk = Perk(49);
    pub const VICTOR: Perk = Perk(50);
    pub const BULWARK: Perk = Perk(51);
    pub const SECOND_WIND: Perk = Perk(52);
    pub const LAST_STAND: Perk = Perk(53);
    pub const PHOENIX: Perk = Perk(54);
    // wandering
    pub const FEET: Perk = Perk(55);
    pub const RUNNER: Perk = Perk(56);
    pub const GOAT: Perk = Perk(57);
    pub const DOLPHIN: Perk = Perk(58);
    pub const SAILOR: Perk = Perk(59);
    pub const PATHFINDER: Perk = Perk(60);
    pub const SPRING: Perk = Perk(61);
    pub const WIND_RIDER: Perk = Perk(62);
    pub const SLIPPERY: Perk = Perk(63);
    pub const CAT_EYES: Perk = Perk(64);
    pub const PERFECT: Perk = Perk(65);
    pub const NOSE: Perk = Perk(66);
    pub const AIR_STEP: Perk = Perk(67);
    pub const COMET: Perk = Perk(68);
    pub const ORE_SENSE: Perk = Perk(69);
    // craft and land
    pub const BACK: Perk = Perk(70);
    pub const WOODCUTTER: Perk = Perk(71);
    pub const GARDENER: Perk = Perk(72);
    pub const MASON: Perk = Perk(73);
    pub const COOK: Perk = Perk(74);
    pub const PROSPECTOR: Perk = Perk(75);
    pub const LUCKY_DIG: Perk = Perk(76);
    pub const DEEP_MINER: Perk = Perk(77);
    pub const GEM_EYES: Perk = Perk(78);
    pub const SMITH: Perk = Perk(79);
    // the five skills
    pub const STRONG_ARM: Perk = Perk(80);
    pub const NIMBLE: Perk = Perk(81);
    pub const STURDY: Perk = Perk(82);
    pub const KEEN: Perk = Perk(83);
    pub const CHARM: Perk = Perk(84);
    pub const TITAN: Perk = Perk(85);
    pub const DANCER: Perk = Perk(86);
    pub const OLD_SOUL: Perk = Perk(87);
    pub const LEADER: Perk = Perk(88);
    pub const WAR_MAGE: Perk = Perk(89);
    pub const LEGEND: Perk = Perk(90);
    // people and luck
    pub const TONGUE: Perk = Perk(91);
    pub const MAGNET: Perk = Perk(92);
    pub const FRIEND: Perk = Perk(93);
    pub const STORYTELLER: Perk = Perk(94);
    pub const LUCKY_STAR: Perk = Perk(95);
    pub const CUTPURSE: Perk = Perk(96);
    pub const HUNTER: Perk = Perk(97);
    pub const COLLECTOR: Perk = Perk(98);
    // shadow
    pub const SOFT: Perk = Perk(99);
    pub const AMBUSH: Perk = Perk(100);
    pub const MOONBORN: Perk = Perk(101);
    pub const SUNBORN: Perk = Perk(102);
    pub const VEIL: Perk = Perk(103);
    // companions
    pub const GLOBLING: Perk = Perk(104);
    pub const HEN: Perk = Perk(105);
    pub const MOTH: Perk = Perk(106);
    pub const WOLF: Perk = Perk(107);
    pub const TUSKER: Perk = Perk(108);
    pub const FAWN: Perk = Perk(109);
    pub const PEBBLE: Perk = Perk(110);
    // abilities, used with X
    pub const WAR_CRY: Perk = Perk(111);
    pub const SMOKE: Perk = Perk(112);
    pub const DASH: Perk = Perk(113);
    pub const SLAM: Perk = Perk(114);
    pub const SPRINGWELL: Perk = Perk(115);
    pub const BLADE_STORM: Perk = Perk(116);
    // guardian spirits
    pub const STAG: Perk = Perk(117);
    pub const VEILED: Perk = Perk(118);
    pub const MARROW: Perk = Perk(119);
    pub const ANVIL: Perk = Perk(120);
    pub const HANDS: Perk = Perk(121);
    pub const QUIET_HOUR: Perk = Perk(122);
    pub const FLETCHER: Perk = Perk(123);
    pub const ANTIDOTE: Perk = Perk(124);
    pub const MORPH: Perk = Perk(125);
    pub const ASHGLASS: Perk = Perk(126);
    pub const BELL_RINGER: Perk = Perk(127);
    pub const UNDERTOW: Perk = Perk(128);
    pub const WICK_CUTTER: Perk = Perk(129);
    pub const RED_THREAD: Perk = Perk(130);
    pub const WINTERMINT: Perk = Perk(131);
    pub const COALHEART: Perk = Perk(132);
    pub const GALE_HOOK: Perk = Perk(133);
    pub const PINION: Perk = Perk(134);
    pub const NAIL_THE_SKY: Perk = Perk(135);
    pub const SIGNAL_FIRE: Perk = Perk(136);
    pub const DEAD_LETTER: Perk = Perk(137);
    pub const COLD_IRON: Perk = Perk(138);
    pub const BREACH: Perk = Perk(139);
    pub const CROSSWIND: Perk = Perk(140);
    pub const THIRD_EYE: Perk = Perk(141);
    pub const WITCH_HAZEL: Perk = Perk(142);
    pub const STORM_VESSEL: Perk = Perk(143);
    pub const BLOT: Perk = Perk(144);
    pub const MAGEBREAKER: Perk = Perk(145);
    pub const KINDLING: Perk = Perk(146);
    pub const PAPER_MOON: Perk = Perk(147);
    pub const SUN_DIAL: Perk = Perk(148);
    pub const COLD_SNAP: Perk = Perk(149);
    pub const SIREN_SONG: Perk = Perk(150);
    pub const BRIAR_DEBT: Perk = Perk(151);
    pub const LODESTONE: Perk = Perk(152);
    pub const HOURGLASS: Perk = Perk(153);
    pub const SAINTS_KNOT: Perk = Perk(154);
    pub const LION_RAMPANT: Perk = Perk(155);
    pub const SALT_CIRCLE: Perk = Perk(156);
    pub const CINDER_COAT: Perk = Perk(157);
    pub const SNOWBLIND: Perk = Perk(158);
    pub const LAST_LANTERN: Perk = Perk(159);
    pub const MERCY_BELL: Perk = Perk(160);
    pub const RAINCATCHER: Perk = Perk(161);
    pub const DRY_THUNDER: Perk = Perk(162);
    pub const FOG_WALKER: Perk = Perk(163);
    pub const DUNE_READER: Perk = Perk(164);
    pub const WHITE_HEARTH: Perk = Perk(165);
    pub const ASH_EATER: Perk = Perk(166);
    pub const VEIL_DANCER: Perk = Perk(167);
    pub const BREAKWATER: Perk = Perk(168);
    pub const PEARL_DIVER: Perk = Perk(169);
    pub const REEF_RUNNER: Perk = Perk(170);
    pub const WINDLASS: Perk = Perk(171);
    pub const CLIFF_BLOOM: Perk = Perk(172);
    pub const VAULTING_FOX: Perk = Perk(173);
    pub const SAND_SKIPPER: Perk = Perk(174);
    pub const NIGHT_WATCH: Perk = Perk(175);
    pub const TRAIL_RATIONS: Perk = Perk(176);
    pub const ORCHARD_PACT: Perk = Perk(177);
    pub const STONE_SOUP: Perk = Perk(178);
    pub const HEARTH_SONG: Perk = Perk(179);
    pub const WELL_FED: Perk = Perk(180);
    pub const QUIET_FORGE: Perk = Perk(181);
    pub const SHAFT_LIGHT: Perk = Perk(182);
    pub const GOLD_FEVER: Perk = Perk(183);
    pub const GRAVE_MOSS: Perk = Perk(184);
    pub const HUNTMASTER: Perk = Perk(185);
    pub const KINGBREAKER: Perk = Perk(186);
    pub const SOUL_CAIRN: Perk = Perk(187);
    pub const NIGHT_TITHE: Perk = Perk(188);
    pub const WILD_HUNT: Perk = Perk(189);
    pub const VARG_OF_THE_FJORD: Perk = Perk(190);
    pub const THE_HOLLOW_PRIOR: Perk = Perk(191);
    pub const QUEEN_OF_THORNS: Perk = Perk(192);
    pub const THE_SUN_JACKAL: Perk = Perk(193);
    pub const THE_DROWNED_KING: Perk = Perk(194);
    pub const THE_RED_ORACLE: Perk = Perk(195);
    /// Places for cards at the highest level, see Perks.places.
    pub const SLOTS: i32 = 30;
    #[inline]
    pub fn st() -> &'static PerkStatics { PERK_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static PerkStatics) {
        st.all.make(Perk::NAMES.len() as i32, Perk);
        Perk::SHARP.construct_8(&s!("Sharp Edge"), Rarity::COMMON, Way::BLADES, 5, Items::FANG, &s!("Melee damage +{7} %"), Bonus::MELEE, 0.07);
        Perk::HEAVY_HAND.construct_8(&s!("Heavy Hand"), Rarity::COMMON, Way::BLADES, 5, Items::IRON_BAR, &s!("Heavy attacks hurt {14} % more"), Bonus::HEAVY,
            0.14);
        Perk::IRON_GRIP.construct_8(&s!("Iron Grip"), Rarity::COMMON, Way::BLADES, 4, Items::HIDE, &s!("Tools and weapons last {20} % longer"), Bonus::LASTS,
            0.20);
        Perk::WRISTS.construct_8(&s!("Quick Wrists"), Rarity::UNCOMMON, Way::BLADES, 4, Items::FEATHER, &s!("Attacks are {5} % faster"), Bonus::TEMPO, 0.05);
        Perk::DEEP_CUTS.construct(&s!("Deep Cuts"), Rarity::UNCOMMON, Way::BLADES, 3, Items::RUBY_GEM, &s!("Blades make foes bleed for {2} seconds"));
        Perk::BONEBREAKER.construct(&s!("Bonebreaker"), Rarity::UNCOMMON, Way::BLADES, 3, Items::BONES, &s!("Blunt weapons stun {12} % of those they hit"));
        Perk::COUNTER.construct(&s!("Counterblow"), Rarity::UNCOMMON, Way::BLADES, 3, Items::COPPER_BAR, &s!("After a parry your next blow hurts {60} % more"));
        Perk::KNUCKLES.construct(&s!("Bare Knuckles"), Rarity::UNCOMMON, Way::BLADES, 5, Items::MEAT, &s!("Bare hands hurt {60} % more"));
        Perk::FALLING.construct(&s!("Falling Blade"), Rarity::UNCOMMON, Way::BLADES, 3, Items::FEATHER, &s!("Attacks from the air hurt {30} % more"));
        Perk::FIRST_BLOW.construct(&s!("First Strike"), Rarity::UNCOMMON, Way::BLADES, 3, Items::AMBER_GEM, &s!("Foes who are still unhurt take {25} % more"));
        Perk::DUELIST.construct(&s!("Duelist"), Rarity::RARE, Way::BLADES, 3, Items::GOLD_BAR, &s!("{18} % more damage while only one foe fights you"));
        Perk::WHIRLWIND.construct(&s!("Whirlwind"), Rarity::RARE, Way::BLADES, 3, Items::FROST_BAR,
            &s!("Every seventh blow also hits everyone around you for {60} %"));
        Perk::CLEAVER.construct(&s!("Cleaver"), Rarity::RARE, Way::BLADES, 2, Items::IRON_BAR, &s!("Blows cut limbs {60} % more often"));
        Perk::FROST_EDGE.construct(&s!("Frost Edge"), Rarity::RARE, Way::BLADES, 3, Items::SAPPHIRE_GEM, &s!("{10} % of your blows freeze for two seconds"));
        Perk::EMBER_EDGE.construct(&s!("Ember Edge"), Rarity::RARE, Way::BLADES, 3, Items::RUBY_GEM, &s!("{12} % of your blows set a foe on fire"));
        Perk::BLOOD_FEAST.construct(&s!("Blood Feast"), Rarity::VERY_RARE, Way::BLADES, 3, Items::RUBY_GEM,
            &s!("Melee blows give back {3} % of their damage as health"));
        Perk::BERSERKER.construct(&s!("Berserker"), Rarity::VERY_RARE, Way::BLADES, 3, Items::FANG,
            &s!("Below a third of your health you deal {30} % more damage"));
        Perk::STORM_EDGE.construct(&s!("Storm Edge"), Rarity::VERY_RARE, Way::BLADES, 3, Items::LUMINITE_GEM,
            &s!("{8} % of your blows let lightning jump between three foes"));
        Perk::MERCY.construct(&s!("Mercy Stroke"), Rarity::VERY_RARE, Way::BLADES, 3, Items::DIAMOND_GEM, &s!("Common foes below {8} % health fall at once"));
        Perk::STEADY.construct_8(&s!("Steady Hand"), Rarity::COMMON, Way::GUNS, 5, Items::SHOT, &s!("Gun damage +{7} %"), Bonus::GUN, 0.07);
        Perk::SAVER.construct(&s!("Careful Shot"), Rarity::COMMON, Way::GUNS, 4, Items::SHOT, &s!("{10} % of your shots cost no ammunition"));
        Perk::LOADER.construct_8(&s!("Quick Loader"), Rarity::UNCOMMON, Way::GUNS, 4, Items::SHELLS, &s!("You reload {15} % faster"), Bonus::RELOAD, 0.15);
        Perk::HAWK.construct(&s!("Hawk Eye"), Rarity::UNCOMMON, Way::GUNS, 3, Items::FEATHER, &s!("Hits on the head hurt {25} % more"));
        Perk::CLOSE.construct(&s!("Close Quarters"), Rarity::UNCOMMON, Way::GUNS, 3, Items::SHELLS, &s!("Guns hurt {18} % more within eight metres"));
        Perk::LONG_SHOT.construct(&s!("Long Shot"), Rarity::UNCOMMON, Way::GUNS, 3, Items::AMBER_GEM, &s!("Guns hurt {22} % more beyond 25 metres"));
        Perk::BUCKSHOT.construct(&s!("Buckshot"), Rarity::RARE, Way::GUNS, 3, Items::SHELLS, &s!("Scatterguns fire {2} more pellets"));
        Perk::SLINGER.construct(&s!("Gunslinger"), Rarity::RARE, Way::GUNS, 1, Items::HIDE, &s!("You aim as well running as standing"));
        Perk::MARKED.construct(&s!("Marked"), Rarity::RARE, Way::GUNS, 3, Items::RUBY_GEM,
            &s!("Who you shoot takes {8} % more from everything for six seconds"));
        Perk::RICOCHET.construct(&s!("Ricochet"), Rarity::VERY_RARE, Way::GUNS, 2, Items::GOLD_BAR, &s!("{35} % of your bullets jump on to a second foe"));
        Perk::BLAST.construct(&s!("Powder Keg"), Rarity::LEGENDARY, Way::GUNS, 2, Items::COALS, &s!("Every eighth bullet bursts for {12} damage around it"));
        Perk::BRIGHT.construct_8(&s!("Bright Mind"), Rarity::COMMON, Way::MAGIC, 5, Items::SAPPHIRE_GEM, &s!("Spells are {7} % stronger"), Bonus::SPELL, 0.07);
        Perk::WELL.construct_8(&s!("Deep Well"), Rarity::COMMON, Way::MAGIC, 5, Items::LUMINITE_GEM, &s!("Magic power +{10}"), Bonus::MANA, 10.);
        Perk::CLEAR_WATER.construct_8(&s!("Clear Water"), Rarity::UNCOMMON, Way::MAGIC, 4, Items::SAPPHIRE_GEM, &s!("Magic power returns {12} % faster"),
            Bonus::CLEAR, 0.12);
        Perk::CHANT.construct_8(&s!("Quick Chant"), Rarity::UNCOMMON, Way::MAGIC, 4, Items::FEATHER, &s!("Spells rest {8} % shorter"), Bonus::REST, 0.08);
        Perk::MAGE_SKIN.construct(&s!("Mage Skin"), Rarity::UNCOMMON, Way::MAGIC, 3, Items::HIDE,
            &s!("{10} % of any harm is taken from your magic power instead"));
        Perk::ECHO.construct(&s!("Echo"), Rarity::RARE, Way::MAGIC, 3, Items::AMBER_GEM, &s!("{10} % of your spells are cast a second time for free"));
        Perk::THIEF.construct(&s!("Spell Thief"), Rarity::RARE, Way::MAGIC, 3, Items::JELLY, &s!("Every fallen foe gives {6} magic power"));
        Perk::RUNIC.construct(&s!("Runic Blade"), Rarity::RARE, Way::MAGIC, 3, Items::FROST_BAR, &s!("After a spell your next blow hurts {35} % more"));
        Perk::BLOOD_MAGIC.construct(&s!("Blood Magic"), Rarity::VERY_RARE, Way::MAGIC, 1, Items::RUBY_GEM,
            &s!("When magic power runs out, spells take health instead"));
        Perk::STORM_CALL.construct(&s!("Storm Caller"), Rarity::VERY_RARE, Way::MAGIC, 2, Items::LUMINITE_GEM,
            &s!("Every fifth spell strikes the nearest foe with lightning for {14}"));
        Perk::OVERFLOW.construct(&s!("Overflow"), Rarity::LEGENDARY, Way::MAGIC, 1, Items::DIAMOND_GEM, &s!("With full magic power a spell is 50 % stronger"));
        Perk::TOUGH.construct_8(&s!("Tough Skin"), Rarity::COMMON, Way::BODY, 5, Items::HIDE, &s!("All harm is {4} % smaller"), Bonus::HARM, 0.04);
        Perk::BIG_HEART.construct_8(&s!("Big Heart"), Rarity::COMMON, Way::BODY, 5, Items::RUBY_GEM, &s!("Health +{4}"), Bonus::HEALTH, 4.);
        Perk::LONG_BREATH.construct_8(&s!("Long Breath"), Rarity::COMMON, Way::BODY, 5, Items::FEATHER, &s!("Stamina +{10}"), Bonus::STAMINA, 10.);
        Perk::EATER.construct_8(&s!("Good Eater"), Rarity::COMMON, Way::BODY, 3, Items::ROAST, &s!("Food heals {15} % more"), Bonus::FOODS, 0.15);
        Perk::BOOTS.construct_8(&s!("Thick Boots"), Rarity::COMMON, Way::BODY, 3, Items::HIDE, &s!("Falls hurt {25} % less"), Bonus::FALL, 0.25);
        Perk::WARM.construct(&s!("Warm Blood"), Rarity::COMMON, Way::BODY, 3, Items::COALS, &s!("Fire and frost hurt {20} % less"));
        Perk::MENDER.construct_8(&s!("Mender"), Rarity::UNCOMMON, Way::BODY, 3, Items::BERRIES, &s!("Wounds close {30} % faster"), Bonus::REGEN, 0.30);
        Perk::THORNY.construct(&s!("Thorny"), Rarity::UNCOMMON, Way::BODY, 3, Items::FANG, &s!("Whoever strikes you takes {15} % of it back"));
        Perk::ADRENALINE.construct(&s!("Adrenaline"), Rarity::UNCOMMON, Way::BODY, 3, Items::MEAT, &s!("After a blow you run {12} % faster for four seconds"));
        Perk::VICTOR.construct(&s!("Victor's Breath"), Rarity::UNCOMMON, Way::BODY, 3, Items::BERRIES, &s!("Every fallen foe gives back {1.5} health"));
        Perk::BULWARK.construct(&s!("Bulwark"), Rarity::RARE, Way::BODY, 2, Items::IRON_BAR, &s!("Guarding costs {30} % less stamina"));
        Perk::SECOND_WIND.construct(&s!("Second Wind"), Rarity::RARE, Way::BODY, 1, Items::FEATHER,
            &s!("When you are out of breath, half of it returns at once, every 40 seconds"));
        Perk::LAST_STAND.construct(&s!("Last Stand"), Rarity::VERY_RARE, Way::BODY, 2, Items::GOLD_BAR,
            &s!("Below a third of your health all harm is {22} % smaller"));
        Perk::PHOENIX.construct(&s!("Phoenix"), Rarity::LEGENDARY, Way::BODY, 1, Items::RUBY_GEM, &s!("Once a day you rise from death in a burst of flames"));
        Perk::FEET.construct_8(&s!("Light Feet"), Rarity::COMMON, Way::ROAM, 5, Items::FEATHER, &s!("You walk and run {3} % faster"), Bonus::SPEED, 0.03);
        Perk::RUNNER.construct_8(&s!("Long Runner"), Rarity::COMMON, Way::ROAM, 4, Items::HIDE, &s!("Running costs {20} % less stamina"), Bonus::SPRINT, 0.20);
        Perk::GOAT.construct_8(&s!("Mountain Goat"), Rarity::COMMON, Way::ROAM, 3, Items::BONES, &s!("Climbing costs {20} % less stamina"), Bonus::CLIMB, 0.20);
        Perk::DOLPHIN.construct_8(&s!("Dolphin"), Rarity::COMMON, Way::ROAM, 3, Items::SAPPHIRE_GEM, &s!("You swim {18} % faster and hold your breath longer"),
            Bonus::SWIM, 0.18);
        Perk::SAILOR.construct_8(&s!("Sailor"), Rarity::COMMON, Way::ROAM, 3, Items::BOAT, &s!("Boats go {15} % faster"), Bonus::BOAT_SPEED, 0.15);
        Perk::PATHFINDER.construct_8(&s!("Pathfinder"), Rarity::COMMON, Way::ROAM, 3, Items::AMBER_GEM, &s!("Discoveries give {40} % more experience"),
            Bonus::FINDS, 0.40);
        Perk::SPRING.construct_8(&s!("Spring Heels"), Rarity::UNCOMMON, Way::ROAM, 3, Items::JELLY, &s!("You jump {12} % higher"), Bonus::JUMP, 0.12);
        Perk::WIND_RIDER.construct_8(&s!("Wind Rider"), Rarity::UNCOMMON, Way::ROAM, 3, Items::GLIDER, &s!("Gliding costs {22} % less stamina"), Bonus::GLIDE,
            0.22);
        Perk::SLIPPERY.construct_8(&s!("Slippery"), Rarity::UNCOMMON, Way::ROAM, 3, Items::JELLY, &s!("Dodging costs {15} % less stamina"), Bonus::DODGE, 0.15);
        Perk::CAT_EYES.construct(&s!("Cat Eyes"), Rarity::UNCOMMON, Way::ROAM, 1, Items::AMBER_GEM, &s!("In the dark a faint light surrounds you"));
        Perk::PERFECT.construct(&s!("Perfect Step"), Rarity::RARE, Way::ROAM, 3, Items::FEATHER,
            &s!("After a perfect dodge you deal {40} % more damage for three seconds"));
        Perk::NOSE.construct(&s!("Treasure Nose"), Rarity::RARE, Way::ROAM, 1, Items::GOLD_BAR, &s!("Chests nearby show on the small map"));
        Perk::AIR_STEP.construct(&s!("Air Step"), Rarity::VERY_RARE, Way::ROAM, 1, Items::FEATHER, &s!("You can jump once more in the air"));
        Perk::COMET.construct(&s!("Comet"), Rarity::VERY_RARE, Way::ROAM, 2, Items::RUBY_GEM,
            &s!("Landing from high up strikes everything around you for {10}"));
        Perk::ORE_SENSE.construct(&s!("Ore Sense"), Rarity::VERY_RARE, Way::ROAM, 1, Items::DIAMOND_GEM, &s!("Ores nearby shimmer through the rock"));
        Perk::BACK.construct_8(&s!("Strong Back"), Rarity::COMMON, Way::WORK, 5, Items::RAW_IRON, &s!("You dig {10} % faster"), Bonus::DIG, 0.10);
        Perk::WOODCUTTER.construct_8(&s!("Woodcutter"), Rarity::COMMON, Way::WORK, 3, Items::STICK, &s!("You chop {25} % faster"), Bonus::CHOP, 0.25);
        Perk::GARDENER.construct_8(&s!("Gardener"), Rarity::COMMON, Way::WORK, 3, Items::BERRIES, &s!("{20} % of plants give twice as much"), Bonus::PLANT,
            0.20);
        Perk::MASON.construct_8(&s!("Mason"), Rarity::COMMON, Way::WORK, 3, Items::STICK, &s!("Quick building costs {8} % less"), Bonus::BUILD, 0.08);
        Perk::COOK.construct_8(&s!("Cook"), Rarity::COMMON, Way::WORK, 3, Items::ROAST, &s!("{20} % of what leaves the furnace comes twice"), Bonus::OVEN,
            0.20);
        Perk::PROSPECTOR.construct_8(&s!("Prospector"), Rarity::UNCOMMON, Way::WORK, 4, Items::RAW_GOLD, &s!("{15} % of ores give one more"), Bonus::ORE, 0.15);
        Perk::LUCKY_DIG.construct(&s!("Lucky Dig"), Rarity::UNCOMMON, Way::WORK, 3, Items::PESO, &s!("{1} % of plain stone hides a pesoGem"));
        Perk::DEEP_MINER.construct(&s!("Deep Miner"), Rarity::UNCOMMON, Way::WORK, 3, Items::RAW_COPPER,
            &s!("Below ground you dig {15} % faster and take {4} % less harm"));
        Perk::GEM_EYES.construct(&s!("Gem Eyes"), Rarity::RARE, Way::WORK, 2, Items::PESO, &s!("pesoGem ore gives {60} % more"));
        Perk::SMITH.construct_8(&s!("Master Smith"), Rarity::RARE, Way::WORK, 3, Items::IRON_BAR, &s!("What you forge turns out better"), Bonus::FORGE, 0.5);
        Perk::STRONG_ARM.construct_7(&s!("Strong Arm"), Rarity::COMMON, Way::SKILL, 5, Items::IRON_BAR, &s!("Strength +{1}"), &arr![1, 0, 0, 0, 0]);
        Perk::NIMBLE.construct_7(&s!("Nimble Fingers"), Rarity::COMMON, Way::SKILL, 5, Items::FEATHER, &s!("Dexterity +{1}"), &arr![0, 1, 0, 0, 0]);
        Perk::STURDY.construct_7(&s!("Sturdy Bones"), Rarity::COMMON, Way::SKILL, 5, Items::BONES, &s!("Constitution +{1}"), &arr![0, 0, 1, 0, 0]);
        Perk::KEEN.construct_7(&s!("Keen Mind"), Rarity::COMMON, Way::SKILL, 5, Items::SAPPHIRE_GEM, &s!("Intelligence +{1}"), &arr![0, 0, 0, 1, 0]);
        Perk::CHARM.construct_7(&s!("Warm Smile"), Rarity::COMMON, Way::SKILL, 5, Items::BERRIES, &s!("Charisma +{1}"), &arr![0, 0, 0, 0, 1]);
        Perk::TITAN.construct_7(&s!("Titan's Blood"), Rarity::RARE, Way::SKILL, 3, Items::RUBY_GEM, &s!("Strength +{2}, constitution +{1}"), &arr![2, 0, 1, 0,
            0]);
        Perk::DANCER.construct_7(&s!("Dancer's Grace"), Rarity::RARE, Way::SKILL, 3, Items::FEATHER, &s!("Dexterity +{2}, charisma +{1}"), &arr![0, 2, 0, 0,
            1]);
        Perk::OLD_SOUL.construct_7(&s!("Old Soul"), Rarity::RARE, Way::SKILL, 3, Items::AMBER_GEM, &s!("Intelligence +{2}, constitution +{1}"), &arr![0, 0, 1,
            2, 0]);
        Perk::LEADER.construct_7(&s!("Born Leader"), Rarity::VERY_RARE, Way::SKILL, 2, Items::GOLD_BAR, &s!("Charisma +{3}, strength +{2}"), &arr![2, 0, 0, 0,
            3]);
        Perk::WAR_MAGE.construct_7(&s!("War Mage"), Rarity::VERY_RARE, Way::SKILL, 2, Items::LUMINITE_GEM, &s!("Intelligence +{3}, dexterity +{2}"), &arr![0,
            2, 0, 3, 0]);
        Perk::LEGEND.construct_7(&s!("Stuff of Legend"), Rarity::LEGENDARY, Way::SKILL, 2, Items::DIAMOND_GEM, &s!("All five skills +{2}"), &arr![2, 2, 2, 2,
            2]);
        Perk::TONGUE.construct_8(&s!("Silver Tongue"), Rarity::COMMON, Way::PEOPLE, 4, Items::PESO, &s!("Prices are {3} % better"), Bonus::PRICE, 0.03);
        Perk::MAGNET.construct_8(&s!("Long Fingers"), Rarity::COMMON, Way::PEOPLE, 3, Items::STICK, &s!("You pick things up from {1.5} metres farther"),
            Bonus::REACH, 1.5);
        Perk::FRIEND.construct_8(&s!("Friend of Towns"), Rarity::COMMON, Way::PEOPLE, 3, Items::BERRIES, &s!("People trust you {25} % faster"), Bonus::TRUST,
            0.25);
        Perk::STORYTELLER.construct_8(&s!("Storyteller"), Rarity::COMMON, Way::PEOPLE, 4, Items::AMBER_GEM, &s!("All experience +{5} %"), Bonus::LEARN, 0.05);
        Perk::LUCKY_STAR.construct_8(&s!("Lucky Star"), Rarity::UNCOMMON, Way::PEOPLE, 4, Items::DIAMOND_GEM, &s!("Rare things turn up more often"),
            Bonus::LUCK, 0.25);
        Perk::CUTPURSE.construct_8(&s!("Cutpurse"), Rarity::UNCOMMON, Way::PEOPLE, 4, Items::PESO, &s!("Foes carry {20} % more pesoGems"), Bonus::PURSE, 0.20);
        Perk::HUNTER.construct(&s!("Treasure Hunter"), Rarity::RARE, Way::PEOPLE, 2, Items::GOLD_BAR, &s!("New chests hold {1} more thing"));
        Perk::COLLECTOR.construct(&s!("Collector"), Rarity::VERY_RARE, Way::PEOPLE, 1, Items::LUMINITE_GEM,
            &s!("Every different card you own adds 1 % damage"));
        Perk::SOFT.construct_8(&s!("Soft Steps"), Rarity::COMMON, Way::SHADOW, 4, Items::HIDE, &s!("Foes notice you {10} % later"), Bonus::QUIET, 0.10);
        Perk::AMBUSH.construct(&s!("Ambush"), Rarity::UNCOMMON, Way::SHADOW, 3, Items::FANG, &s!("Foes who have not seen you take {45} % more"));
        Perk::MOONBORN.construct(&s!("Moonborn"), Rarity::RARE, Way::SHADOW, 2, Items::LUMINITE_GEM,
            &s!("At night you deal {12} % more damage and run a little faster"));
        Perk::SUNBORN.construct(&s!("Sunborn"), Rarity::RARE, Way::SHADOW, 2, Items::AMBER_GEM,
            &s!("Under the open sun wounds and magic return {30} % faster"));
        Perk::VEIL.construct(&s!("Shadow Veil"), Rarity::VERY_RARE, Way::SHADOW, 2, Items::BONES,
            &s!("After a kill the others lose sight of you for {2} seconds"));
        Perk::GLOBLING.construct(&s!("Little Glob"), Rarity::COMMON, Way::PET, 2, Items::JELLY, &s!("A small glob follows you and brings what lies around"));
        Perk::HEN.construct(&s!("Lucky Hen"), Rarity::COMMON, Way::PET, 2, Items::EGG, &s!("A hen follows you and scratches up something useful now and then"));
        Perk::MOTH.construct(&s!("Lantern Moth"), Rarity::COMMON, Way::PET, 1, Items::LUMINITE_GEM, &s!("A glowing moth flies along and lights your way"));
        Perk::WOLF.construct(&s!("Young Wolf"), Rarity::UNCOMMON, Way::PET, 3, Items::FANG, &s!("A wolf fights at your side, stronger with every copy"));
        Perk::TUSKER.construct(&s!("Tusker"), Rarity::RARE, Way::PET, 3, Items::MEAT, &s!("A boar charges your foes and knocks them over"));
        Perk::FAWN.construct(&s!("Moon Fawn"), Rarity::RARE, Way::PET, 2, Items::BERRIES,
            &s!("A pale fawn heals {1} health every five seconds while nobody fights"));
        Perk::PEBBLE.construct(&s!("Pebble"), Rarity::LEGENDARY, Way::PET, 2, Items::BONES, &s!("A small golem walks with you and does not like your enemies"));
        Perk::WAR_CRY.construct(&s!("War Cry"), Rarity::UNCOMMON, Way::ART, 3, Items::FANG,
            &s!("[Ability]: foes flinch, and you deal {20} % more damage for eight seconds"));
        Perk::SMOKE.construct(&s!("Smoke"), Rarity::UNCOMMON, Way::ART, 2, Items::COALS, &s!("[Ability]: vanish in smoke, foes lose you for {4} seconds"));
        Perk::DASH.construct(&s!("Shadow Dash"), Rarity::RARE, Way::ART, 3, Items::FEATHER,
            &s!("[Ability]: rush eight metres ahead through every foe for {9} damage"));
        Perk::SLAM.construct(&s!("Earthbreaker"), Rarity::VERY_RARE, Way::ART, 3, Items::IRON_BAR,
            &s!("[Ability]: strike the ground, {14} damage all around, and foes fly"));
        Perk::SPRINGWELL.construct(&s!("Healing Spring"), Rarity::VERY_RARE, Way::ART, 2, Items::SAPPHIRE_GEM,
            &s!("[Ability]: a spring that heals {1} health a second for ten seconds"));
        Perk::BLADE_STORM.construct(&s!("Storm of Blades"), Rarity::LEGENDARY, Way::ART, 2, Items::DIAMOND_GEM,
            &s!("[Ability]: eight ghost blades hunt your foes for {9} damage each"));
        Perk::STAG.construct(&s!("The Ashen Stag"), Rarity::RARE, Way::SPIRIT, 2, Items::BONES,
            &s!("Every six seconds of battle a ghost stag charges through your foes for {8}"));
        Perk::VEILED.construct(&s!("Sister Veil"), Rarity::VERY_RARE, Way::SPIRIT, 2, Items::LUMINITE_GEM,
            &s!("A veiled spirit catches one blow for you every {-3+15} seconds"));
        Perk::MARROW.construct(&s!("Old Marrow"), Rarity::VERY_RARE, Way::SPIRIT, 2, Items::SHOT,
            &s!("A dead marksman over your shoulder shoots whom you fight for {5}"));
        Perk::ANVIL.construct(&s!("Kolvar of the Anvil"), Rarity::LEGENDARY, Way::SPIRIT, 2, Items::IRON_BAR,
            &s!("A giant smith rises behind you and brings his hammer down for {18}"));
        Perk::HANDS.construct(&s!("The Hundred Hands"), Rarity::LEGENDARY, Way::SPIRIT, 2, Items::RUBY_GEM,
            &s!("Every blow you land is followed by a storm of ghost fists, {6} in all"));
        Perk::QUIET_HOUR.construct(&s!("The Quiet Hour"), Rarity::LEGENDARY, Way::SPIRIT, 1, Items::SAPPHIRE_GEM,
            &s!("After a perfect dodge a spirit holds the world still for three seconds"));
        Perk::FLETCHER.construct(&s!("Bowyer"), Rarity::UNCOMMON, Way::ROAM, 3, Items::BOW, &s!("Arrows deal {18} % more damage"));
        Perk::ANTIDOTE.construct(&s!("Thornblood"), Rarity::RARE, Way::BODY, 2, Items::VENOMFANG, &s!("Poison lasts {30} % less time"));
        Perk::MORPH.construct(&s!("Polymorph"), Rarity::LEGENDARY, Way::ART, 1, Items::DRAGONHEART,
            &s!("[Ability] Take a monster form for 24 seconds. Scroll to change. Attack to strike and Use for its power."));
        Perk::ASHGLASS.construct(&s!("Ashglass"), Rarity::RARE, Way::BLADES, 1, Items::DIAMOND_GEM,
            &s!("Heavy blows shatter frost for 40% more damage and thaw the victim."));
        Perk::BELL_RINGER.construct(&s!("Bell Ringer"), Rarity::UNCOMMON, Way::BLADES, 1, Items::DIAMOND_GEM,
            &s!("Every fourth melee hit sends nearby foes reeling for half a second."));
        Perk::UNDERTOW.construct(&s!("Undertow"), Rarity::UNCOMMON, Way::BLADES, 1, Items::DIAMOND_GEM,
            &s!("Heavy hits drag distant foes toward you."));
        Perk::WICK_CUTTER.construct(&s!("Wick Cutter"), Rarity::RARE, Way::BLADES, 1, Items::DIAMOND_GEM,
            &s!("Cut a burning foe to snuff the fire and gain 12 stamina."));
        Perk::RED_THREAD.construct(&s!("Red Thread"), Rarity::UNCOMMON, Way::BLADES, 1, Items::DIAMOND_GEM,
            &s!("Hit a bleeding foe to spread the wound to another within 5 m."));
        Perk::WINTERMINT.construct(&s!("Wintermint"), Rarity::UNCOMMON, Way::BLADES, 1, Items::DIAMOND_GEM,
            &s!("Striking a frozen foe purges your poison. Recharges in 8 s."));
        Perk::COALHEART.construct(&s!("Coalheart"), Rarity::RARE, Way::BLADES, 1, Items::DIAMOND_GEM,
            &s!("Fight while burning to ignite foes with your blade."));
        Perk::GALE_HOOK.construct(&s!("Gale Hook"), Rarity::UNCOMMON, Way::BLADES, 1, Items::DIAMOND_GEM,
            &s!("Land a melee hit midair to leap again. Recharges in 4 s."));
        Perk::PINION.construct(&s!("Pinion"), Rarity::UNCOMMON, Way::GUNS, 1, Items::DIAMOND_GEM,
            &s!("Shots pin airborne foes downward and briefly chill them."));
        Perk::NAIL_THE_SKY.construct(&s!("Nail the Sky"), Rarity::RARE, Way::GUNS, 1, Items::DIAMOND_GEM,
            &s!("Shoot a foe 2 m above you to regain 8 mana."));
        Perk::SIGNAL_FIRE.construct(&s!("Signal Fire"), Rarity::UNCOMMON, Way::GUNS, 1, Items::DIAMOND_GEM,
            &s!("Shots beyond 15 m ignite and mark their target."));
        Perk::DEAD_LETTER.construct(&s!("Dead Letter"), Rarity::UNCOMMON, Way::GUNS, 1, Items::DIAMOND_GEM,
            &s!("Shoot a marked foe to consume the mark for 35% more damage."));
        Perk::COLD_IRON.construct(&s!("Cold Iron"), Rarity::RARE, Way::GUNS, 1, Items::DIAMOND_GEM,
            &s!("Every fifth shot that hits freezes its target for 2 s."));
        Perk::BREACH.construct(&s!("Breach"), Rarity::UNCOMMON, Way::GUNS, 1, Items::DIAMOND_GEM,
            &s!("Shots inside 3 m break a foe's stance. Recharges in 4 s."));
        Perk::CROSSWIND.construct(&s!("Crosswind"), Rarity::UNCOMMON, Way::GUNS, 1, Items::DIAMOND_GEM,
            &s!("Shooting in strong wind restores 6 stamina per hit."));
        Perk::THIRD_EYE.construct(&s!("Third Eye"), Rarity::RARE, Way::MAGIC, 1, Items::DIAMOND_GEM,
            &s!("Every third spell reveals and marks foes within 9 m."));
        Perk::WITCH_HAZEL.construct(&s!("Witch Hazel"), Rarity::UNCOMMON, Way::MAGIC, 1, Items::DIAMOND_GEM,
            &s!("Cast below half health to cleanse bleeding and heal 3 HP. Recharges in 12 s."));
        Perk::STORM_VESSEL.construct(&s!("Storm Vessel"), Rarity::UNCOMMON, Way::MAGIC, 1, Items::DIAMOND_GEM,
            &s!("Cast to turn 10 spare stamina into 5 mana. Keep at least 15 stamina."));
        Perk::BLOT.construct(&s!("Blot"), Rarity::RARE, Way::MAGIC, 1, Items::DIAMOND_GEM,
            &s!("Magic hits on bleeding foes inflict poison."));
        Perk::MAGEBREAKER.construct(&s!("Magebreaker"), Rarity::UNCOMMON, Way::MAGIC, 1, Items::DIAMOND_GEM,
            &s!("Melee hits on marked foes restore 4 mana."));
        Perk::KINDLING.construct(&s!("Kindling"), Rarity::UNCOMMON, Way::MAGIC, 1, Items::DIAMOND_GEM,
            &s!("Spell hits on poisoned foes kindle a 3 s flame."));
        Perk::PAPER_MOON.construct(&s!("Paper Moon"), Rarity::RARE, Way::MAGIC, 1, Items::DIAMOND_GEM,
            &s!("Every fourth night cast hides you for 3 s."));
        Perk::SUN_DIAL.construct(&s!("Sun Dial"), Rarity::UNCOMMON, Way::MAGIC, 1, Items::DIAMOND_GEM,
            &s!("Cast in daylight to shorten your longest spell cooldown by 1 s."));
        Perk::COLD_SNAP.construct(&s!("Cold Snap"), Rarity::UNCOMMON, Way::MAGIC, 1, Items::DIAMOND_GEM,
            &s!("Cast while frozen to shed the ice and freeze nearby foes."));
        Perk::SIREN_SONG.construct(&s!("Siren Song"), Rarity::RARE, Way::MAGIC, 1, Items::DIAMOND_GEM,
            &s!("Casting with less than 10 mana draws nearby foes inward."));
        Perk::BRIAR_DEBT.construct(&s!("Briar Debt"), Rarity::UNCOMMON, Way::BODY, 1, Items::DIAMOND_GEM,
            &s!("A successful parry makes nearby foes bleed."));
        Perk::LODESTONE.construct(&s!("Lodestone"), Rarity::UNCOMMON, Way::BODY, 1, Items::DIAMOND_GEM,
            &s!("Incoming shots charge you with 6 mana."));
        Perk::HOURGLASS.construct(&s!("Hourglass"), Rarity::RARE, Way::BODY, 1, Items::DIAMOND_GEM,
            &s!("Dodge to shave 2 s off your active ability cooldown."));
        Perk::SAINTS_KNOT.construct(&s!("Saints Knot"), Rarity::UNCOMMON, Way::BODY, 1, Items::DIAMOND_GEM,
            &s!("Parrying while bleeding seals the wound and restores 5 HP."));
        Perk::LION_RAMPANT.construct(&s!("Lion Rampant"), Rarity::UNCOMMON, Way::BODY, 1, Items::DIAMOND_GEM,
            &s!("Parry to launch nearby attackers into the air."));
        Perk::SALT_CIRCLE.construct(&s!("Salt Circle"), Rarity::RARE, Way::BODY, 1, Items::DIAMOND_GEM,
            &s!("Magic damage while grounded is reduced by 18%."));
        Perk::CINDER_COAT.construct(&s!("Cinder Coat"), Rarity::UNCOMMON, Way::BODY, 1, Items::DIAMOND_GEM,
            &s!("Taking a hit while on fire burns the attacker and puts you out."));
        Perk::SNOWBLIND.construct(&s!("Snowblind"), Rarity::UNCOMMON, Way::BODY, 1, Items::DIAMOND_GEM,
            &s!("A hit while frozen hides you for 3 s. Recharges in 10 s."));
        Perk::LAST_LANTERN.construct(&s!("Last Lantern"), Rarity::RARE, Way::BODY, 1, Items::DIAMOND_GEM,
            &s!("At critical health underground, glow and recover 2 mana per second."));
        Perk::MERCY_BELL.construct(&s!("Mercy Bell"), Rarity::UNCOMMON, Way::BODY, 1, Items::DIAMOND_GEM,
            &s!("Getting hit below a third of health stuns nearby foes. Recharges in 25 s."));
        Perk::RAINCATCHER.construct(&s!("Raincatcher"), Rarity::UNCOMMON, Way::ROAM, 1, Items::DIAMOND_GEM,
            &s!("Exposed to rain, regain up to 4 mana per second."));
        Perk::DRY_THUNDER.construct(&s!("Dry Thunder"), Rarity::RARE, Way::ROAM, 1, Items::DIAMOND_GEM,
            &s!("Shots in thunderstorms stagger marked foes and spark for 25% extra damage."));
        Perk::FOG_WALKER.construct(&s!("Fog Walker"), Rarity::UNCOMMON, Way::ROAM, 1, Items::DIAMOND_GEM,
            &s!("Dodging in outdoor fog conceals you for 3 s."));
        Perk::DUNE_READER.construct(&s!("Dune Reader"), Rarity::UNCOMMON, Way::ROAM, 1, Items::DIAMOND_GEM,
            &s!("Move 22% faster in blowing dust and reveal nearby enemies."));
        Perk::WHITE_HEARTH.construct(&s!("White Hearth"), Rarity::RARE, Way::ROAM, 1, Items::DIAMOND_GEM,
            &s!("In snowfall, spend 2 mana per second to melt frost and heal 1 HP per second."));
        Perk::ASH_EATER.construct(&s!("Ash Eater"), Rarity::UNCOMMON, Way::ROAM, 1, Items::DIAMOND_GEM,
            &s!("Ashfall turns your burning into 8 HP. Recharges in 10 s."));
        Perk::VEIL_DANCER.construct(&s!("Veil Dancer"), Rarity::UNCOMMON, Way::ROAM, 1, Items::DIAMOND_GEM,
            &s!("In magical weather, dodging resets your longest spell cooldown. Recharges in 12 s."));
        Perk::BREAKWATER.construct(&s!("Breakwater"), Rarity::RARE, Way::ROAM, 1, Items::DIAMOND_GEM,
            &s!("In water, melee hits push foes away and douse them."));
        Perk::PEARL_DIVER.construct(&s!("Pearl Diver"), Rarity::UNCOMMON, Way::ROAM, 1, Items::DIAMOND_GEM,
            &s!("When nearly out of air, spend 10 mana for 7 s of breath."));
        Perk::REEF_RUNNER.construct(&s!("Reef Runner"), Rarity::UNCOMMON, Way::ROAM, 1, Items::DIAMOND_GEM,
            &s!("Swimming with full lungs restores 5 stamina per second."));
        Perk::WINDLASS.construct(&s!("Windlass"), Rarity::RARE, Way::ROAM, 1, Items::DIAMOND_GEM,
            &s!("Climbing at low stamina draws on mana to regain your grip."));
        Perk::CLIFF_BLOOM.construct(&s!("Cliff Bloom"), Rarity::UNCOMMON, Way::ROAM, 1, Items::DIAMOND_GEM,
            &s!("Land a long fall to heal 4 HP and cure poison. Recharges in 15 s."));
        Perk::VAULTING_FOX.construct(&s!("Vaulting Fox"), Rarity::UNCOMMON, Way::ROAM, 1, Items::DIAMOND_GEM,
            &s!("Dodging in midair kicks you forward and up."));
        Perk::SAND_SKIPPER.construct(&s!("Sand Skipper"), Rarity::RARE, Way::ROAM, 1, Items::DIAMOND_GEM,
            &s!("Sprint across sand 20% faster while grounded."));
        Perk::NIGHT_WATCH.construct(&s!("Night Watch"), Rarity::UNCOMMON, Way::ROAM, 1, Items::DIAMOND_GEM,
            &s!("At night, parries reveal foes within 16 m for 8 s."));
        Perk::TRAIL_RATIONS.construct(&s!("Trail Rations"), Rarity::UNCOMMON, Way::WORK, 1, Items::DIAMOND_GEM,
            &s!("Eating bread restores 15 mana and cures bleeding."));
        Perk::ORCHARD_PACT.construct(&s!("Orchard Pact"), Rarity::RARE, Way::WORK, 1, Items::DIAMOND_GEM,
            &s!("Eating an apple cures poison and restores 20 stamina."));
        Perk::STONE_SOUP.construct(&s!("Stone Soup"), Rarity::UNCOMMON, Way::WORK, 1, Items::DIAMOND_GEM,
            &s!("Mine natural stone at low health for a chance to heal 2 HP."));
        Perk::HEARTH_SONG.construct(&s!("Hearth Song"), Rarity::UNCOMMON, Way::WORK, 1, Items::DIAMOND_GEM,
            &s!("Meals extend a good night's rest by 30 s, up to 10 min."));
        Perk::WELL_FED.construct(&s!("Well Fed"), Rarity::RARE, Way::WORK, 1, Items::DIAMOND_GEM,
            &s!("At full health, meals shorten all spell cooldowns by 5 s."));
        Perk::QUIET_FORGE.construct(&s!("Quiet Forge"), Rarity::UNCOMMON, Way::WORK, 1, Items::DIAMOND_GEM,
            &s!("Mining natural ore while hidden extends concealment by 3 s."));
        Perk::SHAFT_LIGHT.construct(&s!("Shaft Light"), Rarity::UNCOMMON, Way::WORK, 1, Items::DIAMOND_GEM,
            &s!("Underground mining lights your path for 6 s."));
        Perk::GOLD_FEVER.construct(&s!("Gold Fever"), Rarity::RARE, Way::WORK, 1, Items::DIAMOND_GEM,
            &s!("Mining natural gold fully restores stamina and gives 12 mana."));
        Perk::GRAVE_MOSS.construct(&s!("Grave Moss"), Rarity::UNCOMMON, Way::WORK, 1, Items::DIAMOND_GEM,
            &s!("Harvest natural moss to remove burning and bleeding."));
        Perk::HUNTMASTER.construct(&s!("Huntmaster"), Rarity::UNCOMMON, Way::SHADOW, 1, Items::DIAMOND_GEM,
            &s!("Defeat a marked foe to mark the next quarry within 15 m."));
        Perk::KINGBREAKER.construct(&s!("Kingbreaker"), Rarity::RARE, Way::SHADOW, 1, Items::DIAMOND_GEM,
            &s!("Heavy attacks against bosses below half health deal 24% extra damage."));
        Perk::SOUL_CAIRN.construct(&s!("Soul Cairn"), Rarity::UNCOMMON, Way::SHADOW, 1, Items::DIAMOND_GEM,
            &s!("Killing a frozen foe chills its neighbors within 5 m."));
        Perk::NIGHT_TITHE.construct(&s!("Night Tithe"), Rarity::UNCOMMON, Way::SHADOW, 1, Items::DIAMOND_GEM,
            &s!("Night kills shave 5 s off your guardian's next action."));
        Perk::WILD_HUNT.construct(&s!("Wild Hunt"), Rarity::RARE, Way::SHADOW, 1, Items::DIAMOND_GEM,
            &s!("While mounted, shots cause bleeding and reveal the prey."));
        Perk::VARG_OF_THE_FJORD.construct(&s!("Varg of the Fjord"), Rarity::LEGENDARY, Way::SPIRIT, 1, Items::DIAMOND_GEM,
            &s!("Frost howl freezes a foe and blasts its neighbors every 7 s."));
        Perk::THE_HOLLOW_PRIOR.construct(&s!("The Hollow Prior"), Rarity::LEGENDARY, Way::SPIRIT, 1, Items::DIAMOND_GEM,
            &s!("Siphons a foe's life to mend wounds and cleanse poison every 8 s."));
        Perk::QUEEN_OF_THORNS.construct(&s!("Queen of Thorns"), Rarity::LEGENDARY, Way::SPIRIT, 1, Items::DIAMOND_GEM,
            &s!("Binds a foe in bleeding, poisonous thorns every 6 s."));
        Perk::THE_SUN_JACKAL.construct(&s!("The Sun Jackal"), Rarity::LEGENDARY, Way::SPIRIT, 1, Items::DIAMOND_GEM,
            &s!("Brands prey with fire and strikes a second foe every 5 s."));
        Perk::THE_DROWNED_KING.construct(&s!("The Drowned King"), Rarity::LEGENDARY, Way::SPIRIT, 1, Items::DIAMOND_GEM,
            &s!("Sweeps enemies toward his victim in a tidal vortex every 7 s."));
        Perk::THE_RED_ORACLE.construct(&s!("The Red Oracle"), Rarity::LEGENDARY, Way::SPIRIT, 1, Items::DIAMOND_GEM,
            &s!("Judges a foe every 6 s. Wounded enemies suffer triple damage."));
        Fin::init(&st.ALL, Perk::values());
        Fin::init(&st.THINGS, Map::sorted());
        {
            Perk::arm(Perk::SHARP, items::Type::SWORD, 3, 0);
            Perk::arm(Perk::HEAVY_HAND, items::Type::GREATAXE, 3, 0);
            Perk::arm(Perk::IRON_GRIP, items::Type::MACE, 3, 0);
            Perk::arm(Perk::WRISTS, items::Type::DAGGERS, 3, 0);
            Perk::arm(Perk::DEEP_CUTS, items::Type::SCYTHE, 6, 2);
            Perk::arm(Perk::BONEBREAKER, items::Type::HAMMER, 1, 0);
            Perk::arm(Perk::COUNTER, items::Type::RAPIER, 2, 0);
            Perk::arm(Perk::FALLING, items::Type::SPEAR, 12, 0);
            Perk::arm(Perk::FIRST_BLOW, items::Type::SPEAR, 3, 1);
            Perk::arm(Perk::DUELIST, items::Type::RAPIER, 4, 0);
            Perk::arm(Perk::WHIRLWIND, items::Type::GREATSWORD, 12, 0);
            Perk::arm(Perk::CLEAVER, items::Type::AXE, 3, 0);
            Perk::arm(Perk::FROST_EDGE, items::Type::SWORD, 10, 3);
            Perk::arm(Perk::EMBER_EDGE, items::Type::SWORD, 9, 2);
            Perk::arm(Perk::BLOOD_FEAST, items::Type::SCYTHE, 8, 2);
            Perk::arm(Perk::BERSERKER, items::Type::GREATAXE, 9, 2);
            Perk::arm(Perk::STORM_EDGE, items::Type::SPEAR, 2, 4);
            Perk::arm(Perk::MERCY, items::Type::GREATSWORD, 5, 5);
            Perk::arm(Perk::STEADY, items::Type::PISTOL, 3, 0);
            Perk::arm(Perk::HAWK, items::Type::RIFLE, 3, 1);
            Perk::arm(Perk::CLOSE, items::Type::SCATTER, 2, 0);
            Perk::arm(Perk::LONG_SHOT, items::Type::RIFLE, 2, 0);
            Perk::arm(Perk::BUCKSHOT, items::Type::SCATTER, 3, 0);
            Perk::arm(Perk::SLINGER, items::Type::PISTOL, 4, 0);
            Perk::arm(Perk::MARKED, items::Type::RIFLE, 8, 2);
            Perk::arm(Perk::RICOCHET, items::Type::PISTOL, 12, 5);
            Perk::item(Perk::BLAST, Items::POWDER, 1);
            Perk::item(Perk::BRIGHT, Spell::WISP.book(), 1);
            Perk::item(Perk::CHANT, Spell::BLINK.book(), 1);
            Perk::item(Perk::MAGE_SKIN, Spell::STONESKIN.book(), 1);
            Perk::item(Perk::ECHO, Spell::CHAIN.book(), 1);
            Perk::arm(Perk::RUNIC, items::Type::STAFF, 11, 3);
            Perk::item(Perk::BLOOD_MAGIC, Spell::FIREBALL.book(), 1);
            Perk::item(Perk::STORM_CALL, Spell::STARFALL.book(), 1);
            Perk::item(Perk::OVERFLOW, Items::STAR_BAR, 1);
            Perk::item(Perk::CLEAR_WATER, Items::TONIC, 1);
            Perk::wear(Perk::TOUGH, wear::Slot::CHEST, 2);
            Perk::wear(Perk::BOOTS, wear::Slot::FEET, 2);
            Perk::item(Perk::WARM, Items::EMBER_BAR, 1);
            Perk::item(Perk::MENDER, Items::TONIC, 1);
            Perk::wear(Perk::BULWARK, wear::Slot::HEAD, 5);
            Perk::wear(Perk::LAST_STAND, wear::Slot::CHEST, 5);
            Perk::item(Perk::PHOENIX, Items::RAW_EMBER, 1);
            Perk::item(Perk::BIG_HEART, Items::RUBY_GEM, 1);
            Perk::wear(Perk::FEET, wear::Slot::FEET, 0);
            Perk::wear(Perk::RUNNER, wear::Slot::FEET, 1);
            Perk::item(Perk::GOAT, Items::ANTLER, 1);
            Perk::item(Perk::DOLPHIN, Items::FISH, 1);
            Perk::item(Perk::PATHFINDER, Blocks::LANTERN, 1);
            Perk::wear(Perk::PERFECT, wear::Slot::CLOAK, 1);
            Perk::item(Perk::NOSE, Blocks::CHEST, 1);
            Perk::item(Perk::COMET, Items::RAW_STAR, 1);
            Perk::item(Perk::ORE_SENSE, Blocks::DIAMOND, 1);
            Perk::arm(Perk::BACK, items::Type::PICK, 3, 0);
            Perk::arm(Perk::WOODCUTTER, items::Type::AXE, 2, 0);
            Perk::arm(Perk::DEEP_MINER, items::Type::PICK, 8, 0);
            Perk::item(Perk::MASON, Blocks::BR_STONE, 1);
            Perk::item(Perk::COOK, Items::STEW, 1);
            Perk::item(Perk::GEM_EYES, Items::PESO, 300);
            Perk::item(Perk::LUCKY_DIG, Items::PESO, 12);
            Perk::arm(Perk::SMITH, items::Type::HAMMER, 3, 0);
            Perk::item(Perk::TONGUE, Items::PESO, 60);
            Perk::item(Perk::CUTPURSE, Items::PESO, 120);
            Perk::item(Perk::HUNTER, Blocks::CHEST, 1);
            Perk::item(Perk::FRIEND, Items::PIE, 1);
            Perk::item(Perk::STORYTELLER, Blocks::SHELF, 1);
            Perk::item(Perk::COLLECTOR, Items::RAW_STAR, 1);
            Perk::arm(Perk::STRONG_ARM, items::Type::MACE, 3, 0);
            Perk::arm(Perk::NIMBLE, items::Type::DAGGERS, 2, 0);
            Perk::wear(Perk::STURDY, wear::Slot::CHEST, 1);
            Perk::item(Perk::KEEN, Blocks::SHELF, 1);
            Perk::wear(Perk::CHARM, wear::Slot::HEAD, 0);
            Perk::wear(Perk::TITAN, wear::Slot::CHEST, 5);
            Perk::wear(Perk::DANCER, wear::Slot::FEET, 1);
            Perk::item(Perk::OLD_SOUL, Spell::WISP.book(), 1);
            Perk::wear(Perk::LEADER, wear::Slot::CLOAK, 1);
            Perk::arm(Perk::WAR_MAGE, items::Type::STAFF, 11, 4);
            Perk::item(Perk::LEGEND, Items::STAR_BAR, 1);
            Perk::wear(Perk::SOFT, wear::Slot::FEET, 2);
            Perk::arm(Perk::AMBUSH, items::Type::DAGGERS, 8, 0);
            Perk::item(Perk::MOONBORN, Items::MOON_BAR, 1);
            Perk::item(Perk::SUNBORN, Items::AMBER_GEM, 1);
            Perk::wear(Perk::VEIL, wear::Slot::CLOAK, 0);
            Perk::item(Perk::MOTH, Blocks::LANTERN, 1);
            Perk::arm(Perk::WAR_CRY, items::Type::GREATAXE, 2, 0);
            Perk::item(Perk::SMOKE, Items::POWDER, 1);
            Perk::arm(Perk::DASH, items::Type::DAGGERS, 11, 4);
            Perk::arm(Perk::SLAM, items::Type::HAMMER, 13, 0);
            Perk::arm(Perk::BLADE_STORM, items::Type::GREATSWORD, 11, 5);
        }
    }
    pub fn construct(self, title: &Str, rarity: Rarity, way: Way, most: i32, icon: i32, text: &Str) { self.construct_8(title, rarity, way, most, icon, text,
        Bonus::NULL, 0.); }
    pub fn construct_7(self, title: &Str, rarity: Rarity, way: Way, most: i32, icon: i32, text: &Str, adds: &Arr<i32>) { self.construct_9(title, rarity, way,
        most, icon, text, Bonus::NULL, 0., adds); }
    pub fn construct_8(self, title: &Str, rarity: Rarity, way: Way, most: i32, icon: i32, text: &Str, bonus: Bonus, each: f64) { self.construct_9(title,
        rarity, way, most, icon, text, bonus, each, &Arr::NULL); }
    pub fn construct_9(self, title: &Str, rarity: Rarity, way: Way, most: i32, icon: i32, text: &Str, bonus: Bonus, each: f64, adds: &Arr<i32>) {
        let mut adds = adds.clone();
        Fin::init(&self.title, title.clone());
        Fin::init(&self.rarity, rarity);
        Fin::init(&self.way, way);
        Fin::init(&self.most, most);
        Fin::init(&self.icon, icon);
        Fin::init(&self.text, text.clone());
        Fin::init(&self.bonus, bonus);
        Fin::init(&self.each, each);
        // whoever masters a rare trick has learned something from it: such cards also raise the skill they need
        if adds.is_null() {
            adds = Arr::<i32>::new(5);
            let s: i32 = if rarity.ordinal() < Rarity::RARE.ordinal() { -1 } else {
                match way {
                    Way::BLADES | Way::WORK => { 0 }
                    Way::GUNS | Way::ROAM | Way::SHADOW => { 1 }
                    Way::BODY => { 2 }
                    Way::MAGIC => { 3 }
                    Way::PEOPLE | Way::PET => { 4 }
                    _ => { -1 }
                }
            };
            if s >= 0 { adds.set(s, 1); }
        }
        Fin::init(&self.adds, adds.clone());
    }
    /// What one copy adds to a skill.
    pub fn adds(self, skill: i32) -> i32 { self.adds[skill] }
    /// The skills this card raises, in words, or nothing.
    pub fn raises(self, copies: i32) -> Str {
        let b: Text = Text::new();
        for i in 0..5 {
            if self.adds[i] > 0 {
                b.append(&(if b.is_empty() { s!("") } else { s!(", ") })).append(&Skill::st().ALL[i].title).append(&s!(" +")).append(&(self.adds[i] * copies));
            }
        }
        b.to_str()
    }
    pub fn arm(p: Perk, t: items::Type, head: i32, gem: i32) {
        Perk::st().THINGS.put_quiet(p, items::Stack::new(&items::Tool::new_7(t, head, 1, gem, p.rarity.get(), Power::NONE, Power::NONE)));
    }
    pub fn wear(p: Perk, s: wear::Slot, made: i32) {
        Perk::st().THINGS.put_quiet(p, items::Stack::new_1(&Wear::new(s, made, p.rarity.get(), wear::Boon::NONE)));
    }
    pub fn item(p: Perk, id: i32, n: i32) { Perk::st().THINGS.put_quiet(p, items::Stack::new_2(id, n)); }
    /// What the picture of the card shows.
    pub fn thing(self) -> Ref<items::Stack> { Perk::st().THINGS.get_or_default(&self, items::Stack::new_2(self.icon.get(), 1)) }
    /// The text for a number of copies: {7} counts per copy, {-3+15} starts at 15 and changes by -3 for every copy.
    pub fn says(self, copies: i32) -> Str {
        let b: Text = Text::new();
        let mut i: i32 = 0;
        loop {
            let a: i32 = self.text.index_of_from('{' as u16 as i32, i);
            let e: i32 = if a < 0 { -1 } else { self.text.index_of_from('}' as u16 as i32, a) };
            if a < 0 { return b.append_part(&self.text, i, self.text.len()).to_str(); }
            let s: Str = self.text.substring_to(a + 1, e);
            let p: i32 = s.index_of_from('+' as u16 as i32, 1);
            let v: f64 = if p < 0 { parse_double(&s) * copies as f64 } else { parse_double(&s.substring_to(0, p)) * copies as f64 + parse_double(&s.substring(p
                + 1)) };
            b.append_part(&self.text, i, a).append(&(if v == rint(v) { cat!(v as i64) } else { say!(&s!("%.1f"), v) }));
            i = e + 1;
        }
    }
}

/// What a card is about.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Way(pub i16);
#[derive(Default)]
pub struct WayData {
    pub title: Fin<Str>,
    pub color: Fin<i32>,
}
rt::kinds!(Way, WayData, WayStatics, "hp.Perk.Way", ["BLADES", "GUNS", "MAGIC", "BODY", "ROAM", "WORK", "SKILL", "PEOPLE", "SHADOW", "PET", "ART", "SPIRIT"]);
/// What all of `Way` share.
#[derive(Default)]
pub struct WayStatics { pub all: rt::shared::Kinds<Way, WayData>, }
static WAY_STATICS: rt::shared::Statics<WayStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Way {
    pub const BLADES: Way = Way(0);
    pub const GUNS: Way = Way(1);
    pub const MAGIC: Way = Way(2);
    pub const BODY: Way = Way(3);
    pub const ROAM: Way = Way(4);
    pub const WORK: Way = Way(5);
    pub const SKILL: Way = Way(6);
    pub const PEOPLE: Way = Way(7);
    pub const SHADOW: Way = Way(8);
    pub const PET: Way = Way(9);
    pub const ART: Way = Way(10);
    pub const SPIRIT: Way = Way(11);
    #[inline]
    pub fn st() -> &'static WayStatics { WAY_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static WayStatics) {
        st.all.make(12, Way);
        Way::BLADES.construct(&s!("Blades"), 0xffe8835a_u32 as i32);
        Way::GUNS.construct(&s!("Guns"), 0xffd8b06a_u32 as i32);
        Way::MAGIC.construct(&s!("Magic"), 0xff6ab0ff_u32 as i32);
        Way::BODY.construct(&s!("Body"), 0xfff0626c_u32 as i32);
        Way::ROAM.construct(&s!("Wandering"), 0xff8ed46a_u32 as i32);
        Way::WORK.construct(&s!("Craft and land"), 0xffc89a6a_u32 as i32);
        Way::SKILL.construct(&s!("Skill"), 0xffffe08a_u32 as i32);
        Way::PEOPLE.construct(&s!("People and luck"), 0xfff2c14e_u32 as i32);
        Way::SHADOW.construct(&s!("Shadow and light"), 0xffa78bfa_u32 as i32);
        Way::PET.construct(&s!("Companion"), 0xff7ad8b0_u32 as i32);
        Way::ART.construct(&s!("Ability"), 0xffff9ec4_u32 as i32);
        Way::SPIRIT.construct(&s!("Guardian spirit"), 0xff9ae4ff_u32 as i32);
    }
    pub fn construct(self, t: &Str, c: i32) {
        Fin::init(&self.title, t.clone());
        Fin::init(&self.color, c);
    }
}

/// Plain numbers a card can raise.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Bonus(pub i16);
#[derive(Default)]
pub struct BonusData {}
rt::kinds!(Bonus, BonusData, BonusStatics, "hp.Perk.Bonus", ["MELEE", "HEAVY", "TEMPO", "LASTS", "GUN", "RELOAD", "SPELL", "MANA", "CLEAR", "REST", "HARM",
    "HEALTH", "STAMINA", "FOODS", "FALL", "REGEN", "SPEED", "SPRINT", "CLIMB", "SWIM", "BOAT_SPEED", "FINDS", "JUMP", "GLIDE", "DODGE", "DIG", "CHOP", "PLANT",
    "BUILD", "OVEN", "ORE", "FORGE", "PRICE", "REACH", "TRUST", "LEARN", "LUCK", "PURSE", "QUIET"]);
/// What all of `Bonus` share.
#[derive(Default)]
pub struct BonusStatics { pub all: rt::shared::Kinds<Bonus, BonusData>, }
static BONUS_STATICS: rt::shared::Statics<BonusStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Bonus {
    pub const MELEE: Bonus = Bonus(0);
    pub const HEAVY: Bonus = Bonus(1);
    pub const TEMPO: Bonus = Bonus(2);
    pub const LASTS: Bonus = Bonus(3);
    pub const GUN: Bonus = Bonus(4);
    pub const RELOAD: Bonus = Bonus(5);
    pub const SPELL: Bonus = Bonus(6);
    pub const MANA: Bonus = Bonus(7);
    pub const CLEAR: Bonus = Bonus(8);
    pub const REST: Bonus = Bonus(9);
    pub const HARM: Bonus = Bonus(10);
    pub const HEALTH: Bonus = Bonus(11);
    pub const STAMINA: Bonus = Bonus(12);
    pub const FOODS: Bonus = Bonus(13);
    pub const FALL: Bonus = Bonus(14);
    pub const REGEN: Bonus = Bonus(15);
    pub const SPEED: Bonus = Bonus(16);
    pub const SPRINT: Bonus = Bonus(17);
    pub const CLIMB: Bonus = Bonus(18);
    pub const SWIM: Bonus = Bonus(19);
    pub const BOAT_SPEED: Bonus = Bonus(20);
    pub const FINDS: Bonus = Bonus(21);
    pub const JUMP: Bonus = Bonus(22);
    pub const GLIDE: Bonus = Bonus(23);
    pub const DODGE: Bonus = Bonus(24);
    pub const DIG: Bonus = Bonus(25);
    pub const CHOP: Bonus = Bonus(26);
    pub const PLANT: Bonus = Bonus(27);
    pub const BUILD: Bonus = Bonus(28);
    pub const OVEN: Bonus = Bonus(29);
    pub const ORE: Bonus = Bonus(30);
    pub const FORGE: Bonus = Bonus(31);
    pub const PRICE: Bonus = Bonus(32);
    pub const REACH: Bonus = Bonus(33);
    pub const TRUST: Bonus = Bonus(34);
    pub const LEARN: Bonus = Bonus(35);
    pub const LUCK: Bonus = Bonus(36);
    pub const PURSE: Bonus = Bonus(37);
    pub const QUIET: Bonus = Bonus(38);
    #[inline]
    pub fn st() -> &'static BonusStatics { BONUS_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static BonusStatics) { st.all.make(39, Bonus); }
    pub fn construct(self) {}
}

