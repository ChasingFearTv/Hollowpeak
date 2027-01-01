#[allow(unused_imports)]
use crate::prelude::*;

/// Everything that can be carried: blocks (ids below 256, same numbers as Blocks), materials, food, ammunition, and forged tools.
pub struct Items;
/// What all of `Items` share.
#[derive(Default)]
pub struct ItemsStatics {
    pub DEF: Fin<Arr<Ref<Def>>>,
    /// Hearts and stamina restored by food, or null.
    pub FOOD: Fin<Arr<Arr<f32>>>,
    /// Heads and handles with everything they are good and bad at: see Materials.
    pub HEADS: Fin<Arr<Ref<materials::Head>>>,
    pub HANDLES: Fin<Arr<Ref<materials::Handle>>>,
    pub GEMS: Fin<Arr<Ref<Gem>>>,
    pub RECIPES: Fin<List<Ref<Recipe>>>,
    /// Furnace: input, output.
    pub SMELT: Fin<Arr<Arr<i32>>>,
}
static ITEMS_STATICS: rt::shared::Statics<ItemsStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Items {
    pub const STICK: i32 = 256;
    pub const COALS: i32 = 257;
    pub const RAW_COPPER: i32 = 258;
    pub const RAW_IRON: i32 = 259;
    pub const RAW_GOLD: i32 = 260;
    pub const COPPER_BAR: i32 = 261;
    pub const IRON_BAR: i32 = 262;
    pub const GOLD_BAR: i32 = 263;
    pub const RUBY_GEM: i32 = 264;
    pub const SAPPHIRE_GEM: i32 = 265;
    pub const DIAMOND_GEM: i32 = 266;
    pub const LUMINITE_GEM: i32 = 267;
    pub const AMBER_GEM: i32 = 268;
    pub const BONES: i32 = 269;
    pub const HIDE: i32 = 270;
    pub const FEATHER: i32 = 271;
    pub const MEAT: i32 = 272;
    pub const ROAST: i32 = 273;
    pub const EGG: i32 = 274;
    pub const FRIED_EGG: i32 = 275;
    pub const JELLY: i32 = 276;
    pub const FANG: i32 = 277;
    pub const ANTLER: i32 = 278;
    pub const PESO: i32 = 279;
    pub const BERRIES: i32 = 280;
    pub const SHROOM: i32 = 281;
    pub const STEW: i32 = 282;
    pub const FIBER: i32 = 283;
    pub const SHOT: i32 = 284;
    pub const SHELLS: i32 = 285;
    pub const POWDER: i32 = 286;
    pub const CORE: i32 = 287;
    pub const GLIDER: i32 = 288;
    pub const TONIC: i32 = 289;
    pub const PIE: i32 = 290;
    pub const RAW_EMBER: i32 = 291;
    pub const RAW_FROST: i32 = 292;
    pub const RAW_MOON: i32 = 293;
    pub const RAW_SKY: i32 = 294;
    pub const RAW_STAR: i32 = 295;
    pub const EMBER_BAR: i32 = 296;
    pub const FROST_BAR: i32 = 297;
    pub const MOON_BAR: i32 = 298;
    pub const SKY_BAR: i32 = 299;
    pub const STAR_BAR: i32 = 300;
    pub const NIGHTSHARD: i32 = 301;
    pub const BOAT: i32 = 302;
    pub const BOOK0: i32 = 303;
    /// Books of the spells from the fifteenth on.
    pub const BOOK1: i32 = 420;
    pub const SAIL: i32 = 317;
    pub const WEAR: i32 = 318;
    pub const TOOL: i32 = 320;
    pub const BREAD: i32 = 321;
    pub const HONEY: i32 = 322;
    pub const FISH: i32 = 323;
    pub const GRILLED_FISH: i32 = 324;
    pub const RELIC: i32 = 325;
    pub const BREW0: i32 = 326;
    pub const OGREBONE: i32 = Meat::MEAT0 + Meat::KINDS * 2;
    pub const SINEW: i32 = Items::OGREBONE + 1;
    pub const MIMICWOOD: i32 = Items::OGREBONE + 2;
    pub const SILK: i32 = Items::OGREBONE + 3;
    pub const VENOMFANG: i32 = Items::OGREBONE + 4;
    pub const CHITIN: i32 = Items::OGREBONE + 5;
    pub const ROYALJELLY: i32 = Items::OGREBONE + 6;
    pub const WRAITHCLOTH: i32 = Items::OGREBONE + 7;
    pub const DRAGONSCALE: i32 = Items::OGREBONE + 8;
    pub const DRAGONTOOTH: i32 = Items::OGREBONE + 9;
    pub const DRAGONHEART: i32 = Items::OGREBONE + 10;
    pub const MINOHORN: i32 = Items::OGREBONE + 11;
    pub const LIVINGSTONE: i32 = Items::OGREBONE + 12;
    pub const SHADEHEART: i32 = Items::OGREBONE + 13;
    pub const WINTERHEART: i32 = Items::OGREBONE + 14;
    pub const CINDERHEART: i32 = Items::OGREBONE + 15;
    pub const BUTTER: i32 = Items::OGREBONE + 16;
    pub const APPLE: i32 = Items::OGREBONE + 17;
    pub const GRAVEBELL: i32 = Items::OGREBONE + 18;
    pub const QUILTS: i32 = Items::OGREBONE + 19;
    pub const MENDING: i32 = Items::OGREBONE + 20;
    pub const TEACUPS: i32 = Items::OGREBONE + 21;
    pub const DROWSE: i32 = Items::OGREBONE + 22;
    pub const TRINKET: i32 = Items::OGREBONE + 23;
    pub const BOW: i32 = Items::TRINKET + 9;
    pub const ARROW: i32 = Items::BOW + 1;
    pub const FIRE_ARROW: i32 = Items::BOW + 2;
    pub const ICE_ARROW: i32 = Items::BOW + 3;
    pub const VENOM_ARROW: i32 = Items::BOW + 4;
    pub const THINGS: i32 = Items::BOW + 5;
    pub const COUNT: i32 = Blocks::IDS;
    pub const ANYPLANK: i32 = -1;
    pub const ANYLOG: i32 = -2;
    pub const ANYSTONE: i32 = -3;
    #[inline]
    pub fn st() -> &'static ItemsStatics { ITEMS_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static ItemsStatics) {
        Fin::init(&st.DEF, Arr::<Ref<Def>>::new(Items::COUNT));
        Fin::init(&st.FOOD, Arr::<Arr<f32>>::new(Items::COUNT));
        {
            let b: Arr<Any> = arr![Any::of(Blocks::DIRT), Any::of(s!("Soil")), Any::of(Blocks::STONE), Any::of(s!("Stone")), Any::of(Blocks::SAND),
                Any::of(s!("Sand")), Any::of(Blocks::SNOW), Any::of(s!("Snow")), Any::of(Blocks::REDROCK), Any::of(s!("Red Rock")), Any::of(Blocks::CLAY),
                Any::of(s!("Clay")), Any::of(Blocks::SLATE), Any::of(s!("Slate")), Any::of(Blocks::MOSS), Any::of(s!("Moss Stone")), Any::of(Blocks::ICE),
                Any::of(s!("Ice")), Any::of(Blocks::SKYSTONE), Any::of(s!("Skystone")), Any::of(Blocks::COMB), Any::of(s!("Wax Comb")), Any::of(Blocks::HOARD),
                Any::of(s!("Coins and Treasure")), Any::of(Blocks::ANCIENTWOOD), Any::of(s!("Ancient Wood")), Any::of(Blocks::CAPFLESH),
                Any::of(s!("Giant Mushroom Cap")), Any::of(Blocks::STEMFLESH), Any::of(s!("Giant Mushroom Stem")), Any::of(Blocks::HEATHER),
                Any::of(s!("Heather")), Any::of(Blocks::CRYSTAL_CYAN), Any::of(s!("Cyan Crystal")), Any::of(Blocks::CRYSTAL_PINK), Any::of(s!("Rose Crystal")),
                Any::of(Blocks::GRASS), Any::of(s!("Turf")), Any::of(Blocks::CACTUS), Any::of(s!("Cactus")), Any::of(Blocks::FL_RED), Any::of(s!("Poppy")),
                Any::of(Blocks::FL_YELLOW), Any::of(s!("Sunbloom")), Any::of(Blocks::FL_BLUE), Any::of(s!("Skybell")), Any::of(Blocks::FL_WHITE),
                Any::of(s!("Daisy")), Any::of(Blocks::GLOWCAP), Any::of(s!("Glowcap")), Any::of(Blocks::FERN), Any::of(s!("Fern")), Any::of(Blocks::REED),
                Any::of(s!("Reeds")), Any::of(Blocks::SAPLING), Any::of(s!("Sapling")), Any::of(Blocks::LILY), Any::of(s!("Lily Pad")),
                Any::of(Blocks::MOONBLOOM), Any::of(s!("Moonbloom")), Any::of(Blocks::GLOWFRUIT), Any::of(s!("Glowfruit")), Any::of(Blocks::TORCH),
                Any::of(s!("Torch")), Any::of(Blocks::LANTERN), Any::of(s!("Lantern")), Any::of(Blocks::DOOR), Any::of(s!("Door")), Any::of(Blocks::LADDER),
                Any::of(s!("Ladder")), Any::of(Blocks::P_OAK), Any::of(s!("Oak Planks")), Any::of(Blocks::P_BIRCH), Any::of(s!("Birch Planks")),
                Any::of(Blocks::P_PINE), Any::of(s!("Pine Planks")), Any::of(Blocks::P_PALM), Any::of(s!("Palm Planks")), Any::of(Blocks::P_CHERRY),
                Any::of(s!("Cherry Planks")), Any::of(Blocks::LOG_OAK), Any::of(s!("Oak Log")), Any::of(Blocks::LOG_BIRCH), Any::of(s!("Birch Log")),
                Any::of(Blocks::LOG_PINE), Any::of(s!("Pine Log")), Any::of(Blocks::LOG_PALM), Any::of(s!("Palm Log")), Any::of(Blocks::LOG_CHERRY),
                Any::of(s!("Cherry Log")), Any::of(Blocks::BR_STONE), Any::of(s!("Stone Bricks")), Any::of(Blocks::BR_CLAY), Any::of(s!("Clay Bricks")),
                Any::of(Blocks::BR_SAND), Any::of(s!("Sandstone Bricks")), Any::of(Blocks::BR_MOSSY), Any::of(s!("Mossy Bricks")), Any::of(Blocks::BR_SLATE),
                Any::of(s!("Slate Bricks")), Any::of(Blocks::MARBLE), Any::of(s!("Marble")), Any::of(Blocks::RUNESTONE), Any::of(s!("Runestone")),
                Any::of(Blocks::PLASTER), Any::of(s!("Plaster")), Any::of(Blocks::TIMBER), Any::of(s!("Timber Frame")), Any::of(Blocks::GLASS),
                Any::of(s!("Glass")), Any::of(Blocks::ROOF_RED), Any::of(s!("Red Roof Tiles")), Any::of(Blocks::ROOF_BLUE), Any::of(s!("Blue Roof Tiles")),
                Any::of(Blocks::ROOF_TEAL), Any::of(s!("Teal Roof Tiles")), Any::of(Blocks::THATCH), Any::of(s!("Thatch")), Any::of(Blocks::WOOL),
                Any::of(s!("Wool")), Any::of(Blocks::WOOL_RED), Any::of(s!("Red Wool")), Any::of(Blocks::WOOL_BLUE), Any::of(s!("Blue Wool")),
                Any::of(Blocks::WOOL_GOLD), Any::of(s!("Golden Wool")), Any::of(Blocks::BENCH), Any::of(s!("Workbench")), Any::of(Blocks::FURNACE),
                Any::of(s!("Furnace")), Any::of(Blocks::CHEST), Any::of(s!("Chest")), Any::of(Blocks::BED), Any::of(s!("Bed")), Any::of(Blocks::LAMP),
                Any::of(s!("Crystal Lamp")), Any::of(Blocks::SHELF), Any::of(s!("Bookshelf")), Any::of(Blocks::M_IRON), Any::of(s!("Iron Block")),
                Any::of(Blocks::M_GOLD), Any::of(s!("Gold Block")), Any::of(Blocks::M_DIAMOND), Any::of(s!("Diamond Block")), Any::of(Blocks::M_COPPER),
                Any::of(s!("Copper Block")), Any::of(Blocks::COBBLE), Any::of(s!("Cobblestone")), Any::of(Blocks::OBSIDIAN), Any::of(s!("Obsidian")),
                Any::of(Blocks::PATH), Any::of(s!("Village Path")), Any::of(Blocks::TILTH), Any::of(s!("Ploughed Soil")), Any::of(Props::ANVIL),
                Any::of(s!("Anvil")), Any::of(Props::BARREL), Any::of(s!("Barrel")), Any::of(Props::CRATE), Any::of(s!("Crate")), Any::of(Props::TABLE),
                Any::of(s!("Table")), Any::of(Props::CHAIR), Any::of(s!("Chair")), Any::of(Props::CAULDRON), Any::of(s!("Cauldron")), Any::of(Props::ALTAR),
                Any::of(s!("Enchanter")), Any::of(Props::LOOM), Any::of(s!("Loom")), Any::of(Props::EASEL), Any::of(s!("Painting")), Any::of(Props::WHEEL),
                Any::of(s!("Potter's Wheel")), Any::of(Props::VASES), Any::of(s!("Painted Vases")), Any::of(Props::HAY), Any::of(s!("Hay Bale")),
                Any::of(Props::SIGN), Any::of(s!("Smith's Sign")), Any::of(Props::BANNER), Any::of(s!("Banner")), Any::of(Props::FLOWERBOX),
                Any::of(s!("Flower Box")), Any::of(Props::RACK), Any::of(s!("Weapon Rack")), Any::of(Props::GOODS), Any::of(s!("Market Crate")),
                Any::of(Props::SCARECROW), Any::of(s!("Scarecrow")), Any::of(Props::GRINDSTONE), Any::of(s!("Grindstone")), Any::of(Props::HIVE),
                Any::of(s!("Beehive")), Any::of(Props::THRONE), Any::of(s!("Throne")), Any::of(Props::RUG), Any::of(s!("Rug")), Any::of(Props::CANDLES),
                Any::of(s!("Candles")), Any::of(Props::LECTERN), Any::of(s!("Lectern")), Any::of(Props::TELESCOPE), Any::of(s!("Telescope")),
                Any::of(Props::FISHRACK), Any::of(s!("Fish Rack")), Any::of(Props::DOLLS), Any::of(s!("Shelf of Clay Dolls")), Any::of(Props::SACKS),
                Any::of(s!("Sacks of Grain")), Any::of(Props::LOGPILE), Any::of(s!("Stacked Firewood")), Any::of(Props::BREAD), Any::of(s!("Bread Counter")),
                Any::of(Props::DUMMY), Any::of(s!("Tailor's Dummy")), Any::of(Props::SHRUB), Any::of(s!("Potted Shrub")), Any::of(Props::LAMPPOST),
                Any::of(s!("Lamp Post")), Any::of(Props::TROUGH), Any::of(s!("Trough")), Any::of(Props::STATUE), Any::of(s!("Founder's Statue")),
                Any::of(Props::BELL), Any::of(s!("Village Bell")), Any::of(Props::BRAZIER), Any::of(s!("Brazier")), Any::of(Props::COFFIN),
                Any::of(s!("Stone Coffin")), Any::of(Props::WEB), Any::of(s!("Cobweb")), Any::of(Props::BONEPILE), Any::of(s!("Pile of Bones")),
                Any::of(Props::CHAIN), Any::of(s!("Chain")), Any::of(Props::BARS), Any::of(s!("Iron Bars")), Any::of(Props::SPIKES), Any::of(s!("Spikes")),
                Any::of(Props::HARP), Any::of(s!("Harp")), Any::of(Props::MAPTABLE), Any::of(s!("Map Table")), Any::of(Props::BOTTLES),
                Any::of(s!("Shelf of Potions")), Any::of(Props::SHUTTERS), Any::of(s!("Window Shutters")), Any::of(Props::WINDOWBOX),
                Any::of(s!("Window Flower Box")), Any::of(Props::BRACE), Any::of(s!("Crossed Timber Brace")), Any::of(Props::BRACE_L),
                Any::of(s!("Timber Brace, rising right")), Any::of(Props::BRACE_R), Any::of(s!("Timber Brace, rising left")), Any::of(Props::STUD),
                Any::of(s!("Timber Stud")), Any::of(Props::IVY), Any::of(s!("Climbing Ivy")), Any::of(Props::CORBEL), Any::of(s!("Carved Bracket")),
                Any::of(Props::RAILING), Any::of(s!("Railing")), Any::of(Props::FINIAL), Any::of(s!("Carved Roof Boards")), Any::of(Props::VANE),
                Any::of(s!("Weather Vane")), Any::of(Props::CHIMNEYPOT), Any::of(s!("Chimney Pot")), Any::of(Props::PENNANT), Any::of(s!("Pennant")),
                Any::of(Props::PALISADE), Any::of(s!("Palisade Log")), Any::of(Props::PALISADE_TOP), Any::of(s!("Pointed Palisade Log")),
                Any::of(Props::REEDWALL), Any::of(s!("Reed Wall")), Any::of(Props::WALL_LAMP), Any::of(s!("Wall Lantern")), Any::of(Props::WHEAT),
                Any::of(s!("Wheat")), Any::of(Props::CABBAGE), Any::of(s!("Cabbage")), Any::of(Props::PUMPKIN), Any::of(s!("Pumpkin")), Any::of(Props::CARROT),
                Any::of(s!("Carrot")), Any::of(Props::GRAPES), Any::of(s!("Grapes"))];
            for i in (0..b.len()).step_by(2) { Items::d(b[i].clone().take::<i32>(), &b[i + 1].clone().take::<Str>()); }
            Items::d_4(Blocks::BENCH, &s!("Workbench"), &s!("Place it to craft more things and to forge tools, blades and guns."), 99);
            Items::d_4(Blocks::FURNACE, &s!("Furnace"), &s!("Smelts ore, cooks food. Needs coal or wood."), 99);
            Items::d_4(Blocks::CHEST, &s!("Chest"), &s!("Holds your belongings."), 99);
            Items::d_4(Blocks::BED, &s!("Bed"), &s!("Sleep through the night and wake up here, well rested for 30 minutes."), 9);
            Items::d_4(Blocks::DOOR, &s!("Door"), &s!("[Use] opens it."), 99);
            Items::d_4(Items::STICK, &s!("Stick"), &s!("A handle for simple tools."), 99);
            Items::d_4(Items::COALS, &s!("Coal"), &s!("Burns well."), 99);
            Items::d_4(Items::RAW_COPPER, &s!("Raw Copper"), &s!("Smelt it in a furnace."), 99);
            Items::d_4(Items::RAW_IRON, &s!("Raw Iron"), &s!("Smelt it in a furnace."), 99);
            Items::d_4(Items::RAW_GOLD, &s!("Raw Gold"), &s!("Smelt it in a furnace."), 99);
            Items::d(Items::COPPER_BAR, &s!("Copper Bar"));
            Items::d(Items::IRON_BAR, &s!("Iron Bar"));
            Items::d(Items::GOLD_BAR, &s!("Gold Bar"));
            Items::d_4(Items::RUBY_GEM, &s!("Ruby"), &s!("In a tool: fire. Smelts what you mine and burns enemies."), 99);
            Items::d_4(Items::SAPPHIRE_GEM, &s!("Sapphire"), &s!("In a tool: frost. Slows enemies and makes the tool last."), 99);
            Items::d_4(Items::DIAMOND_GEM, &s!("Diamond"), &s!("Makes the hardest heads. As a gem: more drops."), 99);
            Items::d_4(Items::LUMINITE_GEM, &s!("Luminite"), &s!("In a tool: light wherever you carry it."), 99);
            Items::d_4(Items::AMBER_GEM, &s!("Amber"), &s!("In a tool: speed."), 99);
            Items::d_4(Items::BONES, &s!("Bone"), &s!("A light, quick handle."), 99);
            Items::d_4(Items::HIDE, &s!("Hide"), &s!("Tough leather."), 99);
            Items::d(Items::FEATHER, &s!("Feather"));
            Items::d_4(Items::MEAT, &s!("Raw Meat"), &s!("Nobody can say what it was. Better roasted."), 99);
            Items::d_4(Items::ROAST, &s!("Roast Meat"), &s!("Restores hearts."), 99);
            Items::d(Items::EGG, &s!("Egg"));
            Items::d(Items::FRIED_EGG, &s!("Fried Egg"));
            Items::d_4(Items::JELLY, &s!("Jelly"), &s!("Wobbly. Used in tonics and powder."), 99);
            Items::d_4(Items::FANG, &s!("Fang"), &s!("Sharp enough for a blade."), 99);
            Items::d(Items::ANTLER, &s!("Antler"));
            Items::d_4(Items::RELIC, &s!("Old Relic"), &s!("Somebody has been looking for this for a very long time."), 9);
            Items::d_4(Items::PESO, &s!("pesoGems"), &s!("The money of every land. Mined from pesoGem ore, carried by monsters and villagers, hidden in chests."), 9999);
            Items::d(Items::BERRIES, &s!("Berries"));
            Items::d(Items::SHROOM, &s!("Mushroom"));
            Items::d(Items::STEW, &s!("Mushroom Stew"));
            Items::d_4(Items::FIBER, &s!("Plant Fibre"), &s!("Twist it into cord."), 99);
            Items::d_4(Items::BOW, &s!("Yew Bow"), &s!("Hold Attack to draw. Release to shoot. Use changes the tip."), 1);
            Items::d_4(Items::ARROW, &s!("Flint Arrow"), &s!("A light hunting arrow."), 120);
            Items::d_4(Items::FIRE_ARROW, &s!("Ember Arrow"), &s!("Sets the target alight."), 120);
            Items::d_4(Items::ICE_ARROW, &s!("Rime Arrow"), &s!("Freezes the target."), 120);
            Items::d_4(Items::VENOM_ARROW, &s!("Venom Arrow"), &s!("Poisons a living target."), 120);
            Items::d_4(Items::SHOT, &s!("Shot"), &s!("For pistols and rifles."), 200);
            Items::d_4(Items::SHELLS, &s!("Shells"), &s!("For scatterguns."), 99);
            Items::d_4(Items::POWDER, &s!("Spark Powder"), &s!("Goes bang."), 99);
            Items::d_4(Items::CORE, &s!("Golem Core"), &s!("Still warm. Powers the strongest guns."), 99);
            Items::d_4(Items::GLIDER, &s!("Glider"), &s!("Carry it and press [jump] in the air."), 1);
            Items::d_4(Items::TONIC, &s!("Tonic"), &s!("Restores all stamina and some hearts."), 20);
            Items::d_4(Items::PIE, &s!("Berry Pie"), &s!(""), 20);
            Items::d_4(Items::BREAD, &s!("Bread"), &s!("Baked from three sheaves of wheat."), 99);
            Items::d_4(Items::HONEY, &s!("Honey"), &s!("Sweet and golden. Never spoils."), 99);
            Items::d_4(Items::FISH, &s!("Raw Fish"), &s!("Better grilled."), 99);
            Items::d(Items::GRILLED_FISH, &s!("Grilled Fish"));
            Items::d_4(Items::TOOL, &s!("Tool"), &s!(""), 1);
            for s in Spell::values().iter() {
                Items::d_4(s.book(), &cat!("Spell Book: ", s.title), &cat!("[Use.] to learn it. ", s.about, " Costs ", s.mana.get() as i32, " magic."), 9);
            }
            Items::d_4(Items::WEAR, &s!("Garment"), &s!(""), 1);
            Items::d_4(Items::BOAT, &s!("Boat"), &s!("[Use.] on water to launch it, [use.] again to board. Hold [sprint] to set the sail."), 1);
            Items::d_4(Items::RAW_EMBER, &s!("Raw Emberite"), &s!("Still glowing. Smelt it in a furnace."), 99);
            Items::d_4(Items::RAW_FROST, &s!("Raw Froststeel"), &s!("Cold to the touch. Smelt it in a furnace."), 99);
            Items::d_4(Items::RAW_MOON, &s!("Raw Moonsilver"), &s!("Shimmers at night. Smelt it in a furnace."), 99);
            Items::d_4(Items::RAW_SKY, &s!("Raw Skysilver"), &s!("Almost floats out of your hand. Smelt it in a furnace."), 99);
            Items::d_4(Items::RAW_STAR, &s!("Star Fragment"), &s!("Fell from the sky. Smelt it in a furnace."), 99);
            Items::d_4(Items::NIGHTSHARD, &s!("Nightglass Shard"), &s!("Forge: the sharpest edge there is, but it shatters."), 99);
            Items::d_4(Items::EMBER_BAR, &s!("Emberite Bar"), &s!("Forge: sets enemies on fire. Goes cold in water and snow."), 99);
            Items::d_4(Items::FROST_BAR, &s!("Froststeel Bar"), &s!("Forge: freezes enemies. Softens in hot lands."), 99);
            Items::d_4(Items::MOON_BAR, &s!("Moonsilver Bar"), &s!("Forge: stronger at night and against bones."), 99);
            Items::d_4(Items::SKY_BAR, &s!("Skysilver Bar"), &s!("Forge: feather-light and very fast."), 99);
            Items::d_4(Items::STAR_BAR, &s!("Starmetal Bar"), &s!("Forge: the strongest metal, and the heaviest."), 99);
            Items::d_4(Blocks::ANCIENTWOOD, &s!("Heartwood"), &s!("Living wood. A weapon made of it mends itself."), 99);
            Items::d_4(Items::FANG, &s!("Fang"), &s!("Forge: a quick blade that leaves bleeding wounds."), 99);
            Items::d_4(Items::ANTLER, &s!("Antler"), &s!("Forge: a firm grip that throws enemies back."), 99);
            Items::d_4(Items::OGREBONE, &s!("Ogre Bone"), &s!("As thick as a fence post. A weapon head for strong arms."), 99);
            Items::d_4(Items::SINEW, &s!("Troll Sinew"), &s!("Pulls itself together when it is cut. As a grip it mends the weapon."), 99);
            Items::d_4(Items::MIMICWOOD, &s!("Mimic Wood"), &s!("It grins when nobody looks, and it can smell pesoGems. A grip for treasure hunters."), 99);
            Items::d_4(Items::SILK, &s!("Weaver Silk"), &s!("Light as air and hard to tear. For clothes, and for gliders."), 99);
            Items::d_4(Items::VENOMFANG, &s!("Venom Fang"), &s!("Still dripping. As a weapon head it poisons."), 99);
            Items::d_4(Items::CHITIN, &s!("Hive Chitin"), &s!("The shell of a hive. Light plates for armor."), 99);
            Items::d_4(Items::ROYALJELLY, &s!("Royal Jelly"), &s!("Food for queens. Heals everything."), 20);
            Items::d_4(Items::WRAITHCLOTH, &s!("Wraith Cloth"), &s!("Hardly there. Whoever wears it is hard to hear."), 99);
            Items::d_4(Items::DRAGONSCALE, &s!("Dragon Scale"), &s!("Lighter than steel, and no fire goes through."), 99);
            Items::d_4(Items::DRAGONTOOTH, &s!("Dragon Tooth"), &s!("A weapon head that bites through everything."), 99);
            Items::d_4(Items::DRAGONHEART, &s!("Dragon Heart"), &s!("Still beating. [Use]: one more heart, for ever."), 9);
            Items::d_4(Items::MINOHORN, &s!("Maze Horn"), &s!("[Use.] to blow it: smaller foes run for their lives. It needs a minute between two calls."), 9);
            Items::d_4(Items::LIVINGSTONE, &s!("Living Stone"), &s!("Breathes about once a day. Armor made of it hardly notices blows."), 99);
            Items::d_4(Items::SHADEHEART, &s!("Shade Heart"), &s!("Dark magic beats in it. The last step for a weapon, a tool or armor: [use>] an anvil or a workbench."), 20);
            Items::d_4(Items::WINTERHEART, &s!("Winter Heart"), &s!("It has never thawed. The last step for a weapon, a tool or armor: [use>] an anvil or a workbench."), 20);
            Items::d_4(Items::CINDERHEART, &s!("Cinder Heart"), &s!("It has never gone out. The last step for a weapon, a tool or armor: [use>] an anvil or a workbench."), 20);
            for h in Home::st().ALL.look() { Items::d_4(h.id, &h.name, &h.about, 99); }
            Items::d_4(Items::BUTTER, &s!("Butter"), &s!("Fresh from the churn. Good on bread, better on a troll's good side."), 40);
            Items::d_4(Items::APPLE, &s!("Apple"), &s!("Red, round and a little sour."), 40);
            Items::d_4(Items::GRAVEBELL, &s!("Gravebell"), &s!("[Use.] to ring it: every pet you have comes to you at once, wherever it was."), 1);
            Items::d_4(Items::QUILTS, &s!("Quilt Ladder"), &s!("A ladder full of quilts, for a corner that needs one."), 9);
            Items::d_4(Items::MENDING, &s!("Mending Basket"), &s!("[Use.] with thread and needle: mends everything you wear by a third."), 9);
            Items::d_4(Items::TEACUPS, &s!("Teacup Shelf"), &s!("No two cups are alike."), 9);
            Items::d_4(Items::DROWSE, &s!("Drowse Bread"), &s!("Sweet bread with moonbloom in it. Throw it at a creature with [use]: it falls asleep, and somebody asleep can be fed and tamed."), 20);
            for t in Trinket::st().ALL.iter() {
                Items::d_4(t.item.get(), &t.title, &cat!(t.text, " Also: ", t.gifts(), ". Wear it in one of three trinket places."), 1);
            }
            if Items::THINGS > Blocks::LIB0 { Ex::text(ExKind::IllegalState, &s!("items run into the material library")).throw(); }
            for i in 0..Library::st().COUNT.get() {
                Items::d_4(Blocks::LIB0 + i, &Library::name(Blocks::LIB0 + i), &s!("Comes as a block, a slab and stairs."), 99);
            }
            waterbeds::items();
            for br in Brew::st().ALL.iter() {
                Items::d_4(br.item(), &br.title, &cat!(br.about, if br.lasts.get() > 0. { cat!(" for ", br.time()) } else { s!("") }, ". [Use.] to drink."),
                    12);
            }
            for m in Meat::st().ALL.iter() {
                Items::d_4(m.raw(), &m.raw, &s!("Heals a little. Roast it in a furnace and it heals much more."), 99);
                Items::d_4(m.roast(), &m.roast, &s!("Heals well. Nobody goes hungry here, but everybody likes a good meal."), 99);
                Items::st().FOOD.set(m.raw(), arr![m.raw_hearts.get() as f32, 10.]);
                Items::st().FOOD.set(m.roast(), arr![m.roast_hearts.get() as f32, m.roast_hearts.get() as f32 * 10.]);
            }
            Items::st().FOOD.set(Items::BUTTER, arr![3., 20.]);
            Items::st().FOOD.set(Items::APPLE, arr![1.5, 20.]);
            Items::st().FOOD.set(Items::ROYALJELLY, arr![60., 300.]);
            Items::st().FOOD.set(Items::MEAT, arr![1., 10.]);
            Items::st().FOOD.set(Items::ROAST, arr![4., 40.]);
            Items::st().FOOD.set(Items::EGG, arr![0.5, 5.]);
            Items::st().FOOD.set(Items::FRIED_EGG, arr![2., 20.]);
            Items::st().FOOD.set(Items::BERRIES, arr![1., 15.]);
            Items::st().FOOD.set(Items::SHROOM, arr![0.5, 5.]);
            Items::st().FOOD.set(Items::STEW, arr![5., 60.]);
            Items::st().FOOD.set(Items::TONIC, arr![3., 200.]);
            Items::st().FOOD.set(Items::PIE, arr![6., 80.]);
            Items::st().FOOD.set(Blocks::GLOWFRUIT, arr![1., 60.]);
            Items::st().FOOD.set(Items::BREAD, arr![4., 40.]);
            Items::st().FOOD.set(Items::HONEY, arr![2., 90.]);
            Items::st().FOOD.set(Items::FISH, arr![1., 10.]);
            Items::st().FOOD.set(Items::GRILLED_FISH, arr![4., 50.]);
            Items::st().FOOD.set(Props::CARROT, arr![1., 20.]);
            Items::st().FOOD.set(Props::GRAPES, arr![1., 30.]);
            Items::st().FOOD.set(Props::CABBAGE, arr![1., 15.]);
        }
        Fin::init(&st.HEADS, Materials::st().HEADS.clone());
        Fin::init(&st.HANDLES, Materials::st().HANDLES.clone());
        Fin::init(&st.GEMS, arr![Gem::new(0, &s!("No gem"), &s!(""), &s!(""), 0), Gem::new(Items::AMBER_GEM, &s!("Amber"), &s!("Swift"),
            &s!("faster swings and digging"), 0xffa628), Gem::new(Items::RUBY_GEM, &s!("Ruby"), &s!("Blazing"), &s!("smelts what you mine, burns enemies"),
            0xff3448), Gem::new(Items::SAPPHIRE_GEM, &s!("Sapphire"), &s!("Frozen"), &s!("slows enemies, lasts much longer"), 0x4284ff),
            Gem::new(Items::LUMINITE_GEM, &s!("Luminite"), &s!("Shining"), &s!("lights your way"), 0x50ffd6), Gem::new(Items::DIAMOND_GEM, &s!("Diamond"),
            &s!("Lucky"), &s!("more drops"), 0xb0faff)]);
        Fin::init(&st.RECIPES, List::new());
        {
            for i in 0..5 { Items::r(Blocks::P_OAK + i, 4, false, &arr![Blocks::LOG_OAK + i, 1]); }
            Items::r(Items::STICK, 4, false, &arr![Items::ANYPLANK, 2]);
            Items::r(Blocks::TORCH, 4, false, &arr![Items::STICK, 1, Items::COALS, 1]);
            Items::r(Blocks::TORCH, 3, false, &arr![Items::STICK, 1, Items::FIBER, 1]);
            Items::r(Blocks::BENCH, 1, false, &arr![Items::ANYPLANK, 4]);
            Items::r(Blocks::FURNACE, 1, true, &arr![Items::ANYSTONE, 8]);
            Items::r(Blocks::CHEST, 1, true, &arr![Items::ANYPLANK, 8]);
            Items::r(Blocks::BED, 1, true, &arr![Blocks::WOOL, 3, Items::ANYPLANK, 3]);
            Items::r(Blocks::DOOR, 2, true, &arr![Items::ANYPLANK, 6]);
            Items::r(Blocks::LADDER, 4, false, &arr![Items::STICK, 6]);
            Items::r(Blocks::LANTERN, 2, true, &arr![Items::IRON_BAR, 1, Blocks::TORCH, 1]);
            Items::r(Blocks::LANTERN, 1, true, &arr![Items::COPPER_BAR, 1, Blocks::TORCH, 1]);
            Items::r(Items::GLIDER, 1, true, &arr![Items::HIDE, 4, Items::STICK, 6, Items::FIBER, 4]);
            Items::r(Items::GLIDER, 1, true, &arr![Blocks::WOOL, 4, Items::STICK, 6]);
            Items::r(Items::GLIDER, 1, true, &arr![Items::SILK, 2, Items::STICK, 6]);
            Items::r(Blocks::WOOL, 3, false, &arr![Items::SILK, 1]);
            Items::r(Items::FIBER, 4, false, &arr![Items::SILK, 1]);
            Items::r(Items::BOAT, 1, true, &arr![Items::ANYPLANK, 10, Items::STICK, 4, Items::SILK, 1]);
            Items::r(Blocks::BR_SLATE, 8, true, &arr![Items::LIVINGSTONE, 1]);
            Items::r(Items::BOAT, 1, true, &arr![Items::ANYPLANK, 10, Items::STICK, 4, Items::FIBER, 6]);
            Items::r(Items::BOAT, 1, true, &arr![Items::ANYPLANK, 10, Items::STICK, 4, Blocks::WOOL, 3]);
            Items::r(Blocks::TIMBER, 4, false, &arr![Items::ANYLOG, 1, Blocks::PLASTER, 2]);
            Items::r(Blocks::PLASTER, 4, false, &arr![Blocks::CLAY, 1, Blocks::SAND, 1]);
            Items::r(Blocks::BR_STONE, 4, false, &arr![Items::ANYSTONE, 4]);
            Items::r(Blocks::BR_MOSSY, 4, false, &arr![Blocks::BR_STONE, 4, Items::FIBER, 1]);
            Items::r(Blocks::BR_SAND, 4, false, &arr![Blocks::SAND, 4]);
            Items::r(Blocks::BR_CLAY, 4, true, &arr![Blocks::CLAY, 4]);
            Items::r(Blocks::BR_SLATE, 4, false, &arr![Blocks::SLATE, 4]);
            Items::r(Blocks::MARBLE, 4, true, &arr![Blocks::SKYSTONE, 4]);
            Items::r(Blocks::ROOF_RED, 6, false, &arr![Blocks::CLAY, 2, Blocks::FL_RED, 1]);
            Items::r(Blocks::ROOF_BLUE, 6, false, &arr![Blocks::CLAY, 2, Blocks::FL_BLUE, 1]);
            Items::r(Blocks::ROOF_TEAL, 6, false, &arr![Blocks::CLAY, 2, Items::COPPER_BAR, 1]);
            Items::r(Blocks::THATCH, 4, false, &arr![Items::FIBER, 4]);
            Items::r(Blocks::THATCH, 4, false, &arr![Blocks::REED, 2]);
            Items::r(Blocks::WOOL_RED, 2, false, &arr![Blocks::WOOL, 2, Blocks::FL_RED, 1]);
            Items::r(Blocks::WOOL_BLUE, 2, false, &arr![Blocks::WOOL, 2, Blocks::FL_BLUE, 1]);
            Items::r(Blocks::WOOL_GOLD, 2, false, &arr![Blocks::WOOL, 2, Blocks::FL_YELLOW, 1]);
            Items::r(Blocks::SHELF, 1, true, &arr![Items::ANYPLANK, 6, Items::HIDE, 1]);
            Items::r(Blocks::LAMP, 2, true, &arr![Items::LUMINITE_GEM, 2, Blocks::GLASS, 1]);
            Items::r(Blocks::RUNESTONE, 2, true, &arr![Blocks::SLATE, 2, Items::LUMINITE_GEM, 1]);
            Items::r(Blocks::M_IRON, 1, true, &arr![Items::IRON_BAR, 6]);
            Items::r(Blocks::M_GOLD, 1, true, &arr![Items::GOLD_BAR, 6]);
            Items::r(Blocks::M_COPPER, 1, true, &arr![Items::COPPER_BAR, 6]);
            Items::r(Blocks::M_DIAMOND, 1, true, &arr![Items::DIAMOND_GEM, 6]);
            Items::r(Items::POWDER, 4, true, &arr![Items::COALS, 1, Items::JELLY, 1]);
            Items::r(Items::POWDER, 3, true, &arr![Items::COALS, 2, Blocks::SAND, 1]);
            Items::r(Items::BOW, 1, true, &arr![Items::STICK, 4, Items::FIBER, 3]);
            for i in 0..Library::st().COUNT.get() { Items::r(Blocks::LIB0 + i, 4, true, &Library::recipe(Blocks::LIB0 + i)); }
            Items::r(Items::ARROW, 8, false, &arr![Items::STICK, 2, Items::FEATHER, 1, Blocks::STONE, 1]);
            Items::r(Items::FIRE_ARROW, 4, true, &arr![Items::ARROW, 4, Items::COALS, 1]);
            Items::r(Items::ICE_ARROW, 4, true, &arr![Items::ARROW, 4, Blocks::ICE, 1]);
            Items::r(Items::VENOM_ARROW, 6, true, &arr![Items::ARROW, 6, Items::VENOMFANG, 1]);
            Items::r(Items::SHOT, 16, true, &arr![Items::POWDER, 1, Items::COPPER_BAR, 1]);
            Items::r(Items::SHOT, 20, true, &arr![Items::POWDER, 1, Items::IRON_BAR, 1]);
            Items::r(Items::SHELLS, 8, true, &arr![Items::POWDER, 2, Items::COPPER_BAR, 1]);
            Items::r(Items::TONIC, 1, true, &arr![Items::JELLY, 1, Items::BERRIES, 3, Blocks::GLASS, 1]);
            Items::r(Items::STEW, 1, false, &arr![Items::SHROOM, 3]);
            Items::r(Items::PIE, 1, true, &arr![Items::BERRIES, 5, Items::EGG, 1]);
            Items::r(Items::BREAD, 1, true, &arr![Props::WHEAT, 3]);
            Items::r(Props::TABLE, 1, true, &arr![Items::ANYPLANK, 4]);
            Items::r(Props::CHAIR, 2, true, &arr![Items::ANYPLANK, 3, Items::STICK, 2]);
            Items::r(Props::BARREL, 1, true, &arr![Items::ANYPLANK, 5, Items::IRON_BAR, 1]);
            Items::r(Props::CRATE, 1, true, &arr![Items::ANYPLANK, 4]);
            Items::r(Props::HAY, 1, false, &arr![Props::WHEAT, 6]);
            Items::r(Props::SACKS, 1, true, &arr![Blocks::WOOL, 2, Props::WHEAT, 4]);
            Items::r(Props::LOGPILE, 1, false, &arr![Items::ANYLOG, 4]);
            Items::r(Props::FLOWERBOX, 1, true, &arr![Items::ANYPLANK, 2, Blocks::DIRT, 1, Blocks::FL_RED, 1, Blocks::FL_YELLOW, 1]);
            Items::r(Props::SHRUB, 1, true, &arr![Blocks::CLAY, 3, Blocks::SAPLING, 1]);
            Items::r(Props::VASES, 1, true, &arr![Blocks::CLAY, 6]);
            Items::r(Props::CANDLES, 2, true, &arr![Items::HONEY, 1, Items::COPPER_BAR, 1]);
            Items::r(Props::RUG, 2, true, &arr![Blocks::WOOL, 2, Blocks::WOOL_RED, 1]);
            Items::r(Props::BANNER, 1, true, &arr![Blocks::WOOL, 3, Items::STICK, 2]);
            Items::r(Props::LAMPPOST, 1, true, &arr![Items::IRON_BAR, 3, Blocks::LANTERN, 1]);
            Items::r(Props::BRAZIER, 1, true, &arr![Items::IRON_BAR, 2, Items::COALS, 4]);
            Items::r(Props::LECTERN, 1, true, &arr![Items::ANYPLANK, 3, Items::HIDE, 1]);
            Items::r(Props::SCARECROW, 1, true, &arr![Items::STICK, 3, Props::HAY, 1, Props::PUMPKIN, 1]);
            Items::r(Props::HIVE, 1, true, &arr![Items::ANYPLANK, 2, Items::FIBER, 8, Items::HONEY, 1]);
            Items::r(Props::TROUGH, 1, true, &arr![Items::ANYPLANK, 5]);
            Items::r(Props::RACK, 1, true, &arr![Items::ANYPLANK, 4, Items::IRON_BAR, 2]);
            Items::r(Props::GRINDSTONE, 1, true, &arr![Items::ANYSTONE, 4, Items::ANYPLANK, 2]);
            Items::r(Props::ANVIL, 1, true, &arr![Items::IRON_BAR, 8, Items::ANYLOG, 1]);
            Items::r(Props::CAULDRON, 1, true, &arr![Items::IRON_BAR, 5]);
            Items::r(Props::LOOM, 1, true, &arr![Items::ANYPLANK, 4, Items::FIBER, 6]);
            Items::r(Props::EASEL, 1, true, &arr![Items::STICK, 4, Blocks::WOOL, 1, Blocks::FL_BLUE, 1, Blocks::FL_RED, 1]);
            Items::r(Props::CHAIN, 3, true, &arr![Items::IRON_BAR, 1]);
            for h in Home::st().ALL.look() {
                if h.in_.len() > 0 { Items::r(h.id, 1, true, &h.in_); }
            }
            Items::r(Items::GRAVEBELL, 1, true, &arr![Items::GOLD_BAR, 3, Items::BONES, 4]);
            Items::r(Items::QUILTS, 1, true, &arr![Items::STICK, 6, Blocks::WOOL, 1, Blocks::WOOL_RED, 1]);
            Items::r(Items::MENDING, 1, true, &arr![Items::FIBER, 6, Blocks::WOOL, 2, Items::IRON_BAR, 1]);
            Items::r(Items::TEACUPS, 1, true, &arr![Items::ANYPLANK, 2, Blocks::CLAY, 3]);
            Items::r(Items::DROWSE, 2, false, &arr![Items::BREAD, 1, Blocks::MOONBLOOM, 1, Items::HONEY, 1]);
            Items::r(Props::SHUTTERS, 2, true, &arr![Items::ANYPLANK, 2]);
            Items::r(Props::WINDOWBOX, 1, true, &arr![Items::ANYPLANK, 2, Blocks::FL_RED, 1]);
            Items::r(Props::BRACE, 4, true, &arr![Items::ANYPLANK, 2]);
            Items::r(Props::BRACE_L, 4, true, &arr![Items::ANYPLANK, 1]);
            Items::r(Props::BRACE_R, 4, true, &arr![Items::ANYPLANK, 1]);
            Items::r(Props::STUD, 4, true, &arr![Items::ANYPLANK, 1]);
            Items::r(Props::IVY, 2, false, &arr![Blocks::FERN, 1, Items::STICK, 1]);
            Items::r(Props::CORBEL, 2, true, &arr![Items::ANYLOG, 1]);
            Items::r(Props::RAILING, 2, true, &arr![Items::ANYPLANK, 2, Items::STICK, 2]);
            Items::r(Props::FINIAL, 1, true, &arr![Items::ANYPLANK, 2]);
            Items::r(Props::VANE, 1, true, &arr![Items::IRON_BAR, 1, Items::COPPER_BAR, 1]);
            Items::r(Props::CHIMNEYPOT, 1, true, &arr![Blocks::CLAY, 3]);
            Items::r(Props::PENNANT, 1, true, &arr![Blocks::WOOL, 2, Items::ANYLOG, 1]);
            Items::r(Props::PALISADE, 2, false, &arr![Items::ANYLOG, 1]);
            Items::r(Props::PALISADE_TOP, 2, false, &arr![Items::ANYLOG, 1]);
            Items::r(Props::REEDWALL, 2, false, &arr![Blocks::REED, 3]);
            Items::r(Props::WALL_LAMP, 1, true, &arr![Blocks::LANTERN, 1, Items::IRON_BAR, 1]);
            Items::r(Props::BARS, 4, true, &arr![Items::IRON_BAR, 2]);
            Items::r(Props::ALTAR, 1, true, &arr![Blocks::RUNESTONE, 4, Items::LUMINITE_GEM, 2, Items::GOLD_BAR, 2]);
            Items::r(Blocks::PATH, 6, false, &arr![Blocks::DIRT, 4, Blocks::COBBLE, 2]);
        }
        Fin::init(&st.SMELT, Items::with_meat(&arr![arr![Items::RAW_COPPER, Items::COPPER_BAR], arr![Items::RAW_IRON, Items::IRON_BAR], arr![Items::RAW_GOLD,
            Items::GOLD_BAR], arr![Items::RAW_EMBER, Items::EMBER_BAR], arr![Items::RAW_FROST, Items::FROST_BAR], arr![Items::RAW_MOON, Items::MOON_BAR],
            arr![Items::RAW_SKY, Items::SKY_BAR], arr![Items::RAW_STAR, Items::STAR_BAR], arr![Items::MEAT, Items::ROAST], arr![Items::FISH,
            Items::GRILLED_FISH], arr![Items::EGG, Items::FRIED_EGG], arr![Blocks::SAND, Blocks::GLASS], arr![Blocks::CLAY, Blocks::BR_CLAY],
            arr![Blocks::COBBLE, Blocks::STONE]]));
    }
    pub fn d_4(id: i32, n: &Str, a: &Str, max: i32) { Items::st().DEF.set(id, Def::new(n, a, max)); }
    pub fn d(id: i32, n: &Str) { Items::d_4(id, n, &s!(""), 99); }
    pub fn placeable(id: i32) -> bool { id > 0 && Blocks::block(id) && !Items::st().DEF[id].is_null() }
    // ---- mining: which tool helps, how hard, and what tier is needed
    /// 0 anything, 1 pickaxe, 2 axe, 3 shovel
    pub fn tool_for(id: i32) -> i32 {
        if id >= Blocks::LIB0 { Library::tool(id) } else {
            let id: i32 = waterbeds::family(id);
            match id {
                Blocks::GRASS | Blocks::DIRT | Blocks::SAND | Blocks::SNOW | Blocks::CLAY | Blocks::COMB | Blocks::HOARD => { 3 }
                Blocks::CAPFLESH | Blocks::STEMFLESH => { 2 }
                Blocks::T_OAK | Blocks::T_BIRCH | Blocks::T_PINE | Blocks::T_PALM | Blocks::T_CHERRY | Blocks::T_JUNGLE | Blocks::CACTUS | Blocks::ANCIENTWOOD | Blocks::P_OAK | Blocks::P_BIRCH | Blocks::P_PINE | Blocks::P_PALM | Blocks::P_CHERRY | Blocks::LOG_OAK | Blocks::LOG_BIRCH | Blocks::LOG_PINE | Blocks::LOG_PALM | Blocks::LOG_CHERRY | Blocks::TIMBER | Blocks::BENCH | Blocks::CHEST | Blocks::BED | Blocks::SHELF | Blocks::DOOR | Blocks::LADDER => { 2 }
                Blocks::PATH | Blocks::TILTH => { 3 }
                Props::ANVIL | Props::CAULDRON | Props::ALTAR | Props::LAMPPOST | Props::STATUE | Props::THRONE | Props::BELL | Props::BRAZIER | Props::COFFIN | Props::CHAIN | Props::BARS | Props::SPIKES => { 1 }
                Props::WEB | Props::RUG | Props::BANNER | Props::CANDLES | Props::BONEPILE | Props::SACKS | Props::HAY | Props::VASES => { 0 }
                Blocks::THATCH | Blocks::WOOL | Blocks::WOOL_RED | Blocks::WOOL_BLUE | Blocks::WOOL_GOLD | Blocks::TORCH | Blocks::LANTERN | Blocks::GLASS | Blocks::LAMP => { 0 }
                _ => {
                    if Blocks::st().KIND[id] as i32 == Blocks::K_PLANT as i32 || Blocks::st().KIND[id] as i32 == Blocks::K_LEAF as i32 { 0 } else if Props::is(id) { 2 } else { 1 }
                }
            }
        }
    }
    /// Hidden strength: how long a material holds out. Every kind of wood, stone, brick and ore has its own; see Player.time.
    pub fn hardness(id: i32) -> f64 {
        if id >= Blocks::LIB0 { Library::hardness(id) } else {
            let id: i32 = waterbeds::family(id);
            match id {
                Blocks::SNOW => { 0.3 }
                Blocks::SAND => { 0.45 }
                Blocks::TILTH => { 0.5 }
                Blocks::DIRT => { 0.55 }
                Blocks::GRASS => { 0.62 }
                Blocks::CLAY => { 0.75 }
                Blocks::PATH => { 0.85 }
                Blocks::COMB => { 0.6 }
                Blocks::HOARD => { 0.8 }
                Blocks::P_PALM | Blocks::LOG_PALM | Blocks::T_PALM => { 0.9 }
                Blocks::P_PINE | Blocks::LOG_PINE | Blocks::T_PINE => { 1. }
                Blocks::P_BIRCH | Blocks::LOG_BIRCH | Blocks::T_BIRCH => { 1.1 }
                Blocks::P_CHERRY | Blocks::LOG_CHERRY | Blocks::T_CHERRY => { 1.2 }
                Blocks::P_OAK | Blocks::LOG_OAK | Blocks::T_OAK | Blocks::TIMBER => { 1.3 }
                Blocks::T_JUNGLE => { 1.45 }
                Blocks::ANCIENTWOOD => { 2.4 }
                Blocks::CACTUS => { 0.5 }
                Blocks::CAPFLESH | Blocks::STEMFLESH => { 0.5 }
                Blocks::GLASS | Blocks::LAMP => { 0.3 }
                Blocks::THATCH => { 0.35 }
                Blocks::WOOL | Blocks::WOOL_RED | Blocks::WOOL_BLUE | Blocks::WOOL_GOLD => { 0.5 }
                Blocks::ICE => { 0.6 }
                Blocks::PLASTER => { 0.9 }
                Blocks::REDROCK | Blocks::MOSS => { 1.45 }
                Blocks::OBSIDIAN => { 12. }
                Blocks::COBBLE => { 1.5 }
                Blocks::STONE => { 1.6 }
                Blocks::SKYSTONE => { 1.8 }
                Blocks::SLATE => { 2.6 }
                Blocks::BR_SAND => { 1.5 }
                Blocks::BR_CLAY | Blocks::BR_MOSSY => { 1.8 }
                Blocks::BR_STONE => { 2. }
                Blocks::MARBLE => { 2.4 }
                Blocks::BR_SLATE => { 2.8 }
                Blocks::RUNESTONE => { 3.2 }
                Blocks::ROOF_RED | Blocks::ROOF_BLUE | Blocks::ROOF_TEAL => { 1.3 }
                Blocks::COAL => { 1.9 }
                Blocks::AMBER => { 2. }
                Blocks::COPPER | Blocks::PESO_ORE => { 2.2 }
                Blocks::GOLD => { 2.4 }
                Blocks::IRON => { 2.8 }
                Blocks::SKYSILVER => { 3. }
                Blocks::RUBY | Blocks::SAPPHIRE | Blocks::LUMINITE => { 3.3 }
                Blocks::PESO_DEEP | Blocks::NIGHTGLASS => { 3.4 }
                Blocks::EMBERITE | Blocks::FROSTSTEEL | Blocks::MOONSILVER => { 4. }
                Blocks::DIAMOND => { 4.6 }
                Blocks::STARMETAL => { 6. }
                Blocks::M_GOLD => { 2.6 }
                Blocks::M_COPPER => { 2.8 }
                Blocks::M_IRON => { 3.4 }
                Blocks::M_DIAMOND => { 4.6 }
                Props::WEB | Props::RUG | Props::CANDLES | Props::VASES | Props::BONEPILE => { 0.3 }
                Blocks::TORCH | Blocks::LANTERN => { 0.05 }
                Blocks::BEDROCK => { 1e9 }
                _ => {
                    if Blocks::st().KIND[id] as i32 == Blocks::K_PLANT as i32 { 0.05 } else if Blocks::st().KIND[id] as i32 == Blocks::K_LEAF as i32 { 0.2 } else { 1.2 }
                }
            }
        }
    }
    /// Lowest head tier that yields the drop.
    pub fn tier(id: i32) -> i32 {
        if id >= Blocks::LIB0 { Library::tier(id) } else {
            let id: i32 = waterbeds::family(id);
            match id {
                Blocks::STONE | Blocks::REDROCK | Blocks::SKYSTONE | Blocks::MOSS | Blocks::COAL | Blocks::PESO_ORE | Blocks::COBBLE | Blocks::BR_STONE | Blocks::BR_CLAY | Blocks::BR_SAND | Blocks::BR_MOSSY | Blocks::FURNACE | Blocks::MARBLE => { 1 }
                Blocks::SLATE | Blocks::COPPER | Blocks::IRON | Blocks::BR_SLATE | Blocks::AMBER => { 2 }
                Blocks::GOLD | Blocks::RUBY | Blocks::SAPPHIRE | Blocks::LUMINITE | Blocks::RUNESTONE | Blocks::SKYSILVER | Blocks::PESO_DEEP => { 3 }
                Blocks::OBSIDIAN | Blocks::DIAMOND | Blocks::NIGHTGLASS | Blocks::EMBERITE | Blocks::FROSTSTEEL | Blocks::MOONSILVER => { 4 }
                Blocks::STARMETAL => { 5 }
                _ => { 0 }
            }
        }
    }
    /// Item and amount for a broken voxel (never null; amount may be 0).
    pub fn drops(v: i32, r: &Random, luck: i32) -> Arr<Arr<i32>> {
        if Blocks::lib(v) { return arr![arr![Blocks::what(v), 1]]; }
        let id: i32 = v & 255;
        let placed: bool = v & Blocks::PLACED != 0;
        let more: i32 = if luck > 0 && r.next_int_below(3) == 0 { 1 } else { 0 };
        // what a river or the sea laid down is clay, sand or stone to whoever digs it up; laid by hand it stays what it is
        if waterbeds::is(id) {
            return arr![arr![if placed { id } else if waterbeds::family(id) == Blocks::STONE { Blocks::COBBLE } else { waterbeds::family(id) }, 1]];
        }
        match id {
            Blocks::GRASS => { arr![arr![if placed { Blocks::GRASS } else { Blocks::DIRT }, 1]] }
            Blocks::PATH | Blocks::TILTH => { arr![arr![if placed { id } else { Blocks::DIRT }, 1]] }
            Props::WHEAT => { arr![arr![Props::WHEAT, 1 + r.next_int_below(2)]] }
            Props::CARROT => { arr![arr![Props::CARROT, 1 + r.next_int_below(3)]] }
            Props::GRAPES => { arr![arr![Props::GRAPES, 1 + r.next_int_below(3)]] }
            Props::WEB => { arr![arr![Items::FIBER, 1]] }
            Props::BONEPILE => { arr![arr![Items::BONES, 1 + r.next_int_below(3)]] }
            Blocks::STONE => { arr![arr![if placed { Blocks::STONE } else { Blocks::COBBLE }, 1]] }
            Blocks::COMB => {
                if placed || r.next_int_below(5) > 0 { arr![arr![Blocks::COMB, 1]] } else { arr![arr![Blocks::COMB, 1], arr![Items::HONEY, 1]] }
            }
            Blocks::HOARD => {
                if placed { arr![arr![Blocks::HOARD, 1]] } else {
                    arr![arr![Items::PESO, 4 + r.next_int_below(9) + more * 4], arr![if r.next_int_below(3) == 0 { arr![Items::GOLD_BAR, Items::RUBY_GEM,
                        Items::SAPPHIRE_GEM, Items::AMBER_GEM][r.next_int_below(4)] } else { Items::PESO }, 1]]
                }
            }
            Blocks::COAL => { arr![arr![Items::COALS, 1 + r.next_int_below(2) + more]] }
            Blocks::COPPER => { arr![arr![Items::RAW_COPPER, 1 + r.next_int_below(2) + more]] }
            Blocks::IRON => { arr![arr![Items::RAW_IRON, 1 + more]] }
            Blocks::GOLD => { arr![arr![Items::RAW_GOLD, 1 + more]] }
            Blocks::RUBY => { arr![arr![Items::RUBY_GEM, 1 + more]] }
            Blocks::SAPPHIRE => { arr![arr![Items::SAPPHIRE_GEM, 1 + more]] }
            Blocks::DIAMOND => { arr![arr![Items::DIAMOND_GEM, 1 + more]] }
            Blocks::LUMINITE => { arr![arr![Items::LUMINITE_GEM, 1 + r.next_int_below(2) + more]] }
            Blocks::AMBER => { arr![arr![Items::AMBER_GEM, 1 + more]] }
            Blocks::NIGHTGLASS => { arr![arr![Items::NIGHTSHARD, 1 + r.next_int_below(2) + more]] }
            Blocks::EMBERITE => {
                if !placed && r.next_int_below(if more > 0 { 9 } else { 14 }) == 0 { arr![arr![Items::RAW_EMBER, 1 + more], arr![Items::CINDERHEART,
                    1]] } else { arr![arr![Items::RAW_EMBER, 1 + more]] }
            }
            Blocks::FROSTSTEEL => {
                if !placed && r.next_int_below(if more > 0 { 9 } else { 14 }) == 0 { arr![arr![Items::RAW_FROST, 1 + more], arr![Items::WINTERHEART,
                    1]] } else { arr![arr![Items::RAW_FROST, 1 + more]] }
            }
            Blocks::MOONSILVER => { arr![arr![Items::RAW_MOON, 1 + more]] }
            Blocks::SKYSILVER => { arr![arr![Items::RAW_SKY, 1 + more]] }
            Blocks::STARMETAL => { arr![arr![Items::RAW_STAR, 1 + more]] }
            Blocks::PESO_ORE => { arr![arr![Items::PESO, 1 + r.next_int_below(2) + more]] }
            Blocks::PESO_DEEP => { arr![arr![Items::PESO, 3 + r.next_int_below(4) + more]] }
            Blocks::T_OAK | Blocks::T_JUNGLE => { arr![arr![Blocks::LOG_OAK, 1]] }
            Blocks::T_BIRCH => { arr![arr![Blocks::LOG_BIRCH, 1]] }
            Blocks::T_PINE => { arr![arr![Blocks::LOG_PINE, 1]] }
            Blocks::T_PALM => { arr![arr![Blocks::LOG_PALM, 1]] }
            Blocks::T_CHERRY => { arr![arr![Blocks::LOG_CHERRY, 1]] }
            Blocks::TALLGRASS => { arr![arr![Items::FIBER, if r.next_int_below(3) == 0 { 1 } else { 0 }]] }
            Blocks::DEADBUSH => { arr![arr![Items::STICK, 1 + r.next_int_below(2)]] }
            Blocks::BERRY => { arr![arr![Items::BERRIES, 1 + r.next_int_below(3)]] }
            Blocks::MUSHROOM => { arr![arr![Items::SHROOM, 1]] }
            Blocks::BIGGLOW => { arr![arr![Blocks::GLOWCAP, 1 + r.next_int_below(2)]] }
            Blocks::PALMTOP | Blocks::STALAG | Blocks::STALAC | Blocks::WATER | Blocks::LAVA | Blocks::BEDROCK => { Arr::<Arr<i32>>::new(0) }
            _ => {
                if Blocks::st().KIND[id] as i32 == Blocks::K_LEAF as i32 {
                    if (id == Blocks::L_OAK || id == Blocks::L_CHERRY) && r.next_int_below(14) == 0 { arr![arr![Items::APPLE,
                        1]] } else if r.next_int_below(12) == 0 { arr![arr![Blocks::SAPLING, 1]] } else if r.next_int_below(8) == 0 { arr![arr![Items::STICK,
                        1]] } else { Arr::<Arr<i32>>::new(0) }
                } else if Items::st().DEF[id].is_null() { Arr::<Arr<i32>>::new(0) } else { arr![arr![id, 1]] }
            }
        }
    }
    pub fn r(out: i32, n: i32, bench: bool, in_: &Arr<i32>) {
        let q: Arr<Arr<i32>> = Arr::<Arr<i32>>::new(in_.len() / 2);
        for i in 0..q.len() { q.set(i, arr![in_[i * 2], in_[i * 2 + 1]]); }
        Items::st().RECIPES.add(Recipe::new(out, n, &q, bench));
    }
    pub fn with_meat(l: &Arr<Arr<i32>>) -> Arr<Arr<i32>> {
        let n: i32 = l.len();
        let o: Arr<Arr<i32>> = l.copy_of(n + Meat::KINDS);
        for i in 0..Meat::KINDS { o.set(n + i, arr![Meat::st().ALL[i].raw(), Meat::st().ALL[i].roast()]); }
        o
    }
    pub fn smelt(id: i32) -> i32 {
        for s in Items::st().SMELT.slice() {
            if s[0] == id { return s[1]; }
        }
        if id >= Blocks::LOG_OAK && id <= Blocks::LOG_CHERRY { Items::COALS } else { 0 }
    }
    pub fn fuel(id: i32) -> i32 {
        if id == Items::COALS { 8 } else if id >= Blocks::P_OAK && id <= Blocks::P_CHERRY || id == Items::STICK { 1 } else if id >= Blocks::LOG_OAK
            && id <= Blocks::LOG_CHERRY { 2 } else { 0 }
    }
    pub fn fits(want: i32, id: i32) -> bool {
        want == id || want == Items::MEAT && Meat::set_raw(id) || want == Items::ROAST && Meat::roasted(id) || want == Items::ANYPLANK && id >= Blocks::P_OAK
            && id <= Blocks::P_CHERRY || want == Items::ANYLOG && id >= Blocks::LOG_OAK && id <= Blocks::LOG_CHERRY || want == Items::ANYSTONE
            && (id == Blocks::COBBLE || id == Blocks::STONE || id == Blocks::SLATE || id == Blocks::REDROCK || id == Blocks::MOSS || id == Blocks::SKYSTONE)
    }
    pub fn want(w: i32) -> Str {
        if w == Items::MEAT { s!("Any raw meat") } else if w == Items::ROAST { s!("Any roast meat") } else if w == Items::ANYPLANK { s!("Any planks") } else if w == Items::ANYLOG { s!("Any log") } else if w == Items::ANYSTONE { s!("Any stone") } else { Items::st().DEF[w].name.clone() }
    }
    pub fn show(w: i32) -> i32 {
        if w == Items::ANYPLANK { Blocks::P_OAK } else if w == Items::ANYLOG { Blocks::LOG_OAK } else if w == Items::ANYSTONE { Blocks::COBBLE } else { w }
    }
    /// The number with this name.
    pub fn constant(name: &Str) -> Option<i32> {
        Some(match name.as_str() {
            "STICK" => Self::STICK,
            "COALS" => Self::COALS,
            "RAW_COPPER" => Self::RAW_COPPER,
            "RAW_IRON" => Self::RAW_IRON,
            "RAW_GOLD" => Self::RAW_GOLD,
            "COPPER_BAR" => Self::COPPER_BAR,
            "IRON_BAR" => Self::IRON_BAR,
            "GOLD_BAR" => Self::GOLD_BAR,
            "RUBY_GEM" => Self::RUBY_GEM,
            "SAPPHIRE_GEM" => Self::SAPPHIRE_GEM,
            "DIAMOND_GEM" => Self::DIAMOND_GEM,
            "LUMINITE_GEM" => Self::LUMINITE_GEM,
            "AMBER_GEM" => Self::AMBER_GEM,
            "BONES" => Self::BONES,
            "HIDE" => Self::HIDE,
            "FEATHER" => Self::FEATHER,
            "MEAT" => Self::MEAT,
            "ROAST" => Self::ROAST,
            "EGG" => Self::EGG,
            "FRIED_EGG" => Self::FRIED_EGG,
            "JELLY" => Self::JELLY,
            "FANG" => Self::FANG,
            "ANTLER" => Self::ANTLER,
            "PESO" => Self::PESO,
            "BERRIES" => Self::BERRIES,
            "SHROOM" => Self::SHROOM,
            "STEW" => Self::STEW,
            "FIBER" => Self::FIBER,
            "SHOT" => Self::SHOT,
            "SHELLS" => Self::SHELLS,
            "POWDER" => Self::POWDER,
            "CORE" => Self::CORE,
            "GLIDER" => Self::GLIDER,
            "TONIC" => Self::TONIC,
            "PIE" => Self::PIE,
            "RAW_EMBER" => Self::RAW_EMBER,
            "RAW_FROST" => Self::RAW_FROST,
            "RAW_MOON" => Self::RAW_MOON,
            "RAW_SKY" => Self::RAW_SKY,
            "RAW_STAR" => Self::RAW_STAR,
            "EMBER_BAR" => Self::EMBER_BAR,
            "FROST_BAR" => Self::FROST_BAR,
            "MOON_BAR" => Self::MOON_BAR,
            "SKY_BAR" => Self::SKY_BAR,
            "STAR_BAR" => Self::STAR_BAR,
            "NIGHTSHARD" => Self::NIGHTSHARD,
            "BOAT" => Self::BOAT,
            "BOOK0" => Self::BOOK0,
            "BOOK1" => Self::BOOK1,
            "SAIL" => Self::SAIL,
            "WEAR" => Self::WEAR,
            "TOOL" => Self::TOOL,
            "BREAD" => Self::BREAD,
            "HONEY" => Self::HONEY,
            "FISH" => Self::FISH,
            "GRILLED_FISH" => Self::GRILLED_FISH,
            "RELIC" => Self::RELIC,
            "BREW0" => Self::BREW0,
            "OGREBONE" => Self::OGREBONE,
            "SINEW" => Self::SINEW,
            "MIMICWOOD" => Self::MIMICWOOD,
            "SILK" => Self::SILK,
            "VENOMFANG" => Self::VENOMFANG,
            "CHITIN" => Self::CHITIN,
            "ROYALJELLY" => Self::ROYALJELLY,
            "WRAITHCLOTH" => Self::WRAITHCLOTH,
            "DRAGONSCALE" => Self::DRAGONSCALE,
            "DRAGONTOOTH" => Self::DRAGONTOOTH,
            "DRAGONHEART" => Self::DRAGONHEART,
            "MINOHORN" => Self::MINOHORN,
            "LIVINGSTONE" => Self::LIVINGSTONE,
            "SHADEHEART" => Self::SHADEHEART,
            "WINTERHEART" => Self::WINTERHEART,
            "CINDERHEART" => Self::CINDERHEART,
            "BUTTER" => Self::BUTTER,
            "APPLE" => Self::APPLE,
            "GRAVEBELL" => Self::GRAVEBELL,
            "QUILTS" => Self::QUILTS,
            "MENDING" => Self::MENDING,
            "TEACUPS" => Self::TEACUPS,
            "DROWSE" => Self::DROWSE,
            "TRINKET" => Self::TRINKET,
            "BOW" => Self::BOW,
            "ARROW" => Self::ARROW,
            "FIRE_ARROW" => Self::FIRE_ARROW,
            "ICE_ARROW" => Self::ICE_ARROW,
            "VENOM_ARROW" => Self::VENOM_ARROW,
            "THINGS" => Self::THINGS,
            "COUNT" => Self::COUNT,
            "ANYPLANK" => Self::ANYPLANK,
            "ANYLOG" => Self::ANYLOG,
            "ANYSTONE" => Self::ANYSTONE,
            _ => return None,
        })
    }
}

// What the dead of an old place are looking for.
// Potions, see Brew.
// From Meat.MEAT0 on: the meat of every animal, raw and roasted.
// For the last step of the upgrade tree.
// Nine of them, see Trinket.
/// The material library follows from LIB0 on.
#[derive(Default)]
#[repr(C)]
pub struct Def {
    pub name: Str,
    pub about: Str,
    pub max: i32,
}
impl rt::Obj for Def {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 276, name: "hp.Items$Def", above: &[] };
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.name, &o.name) && rt::Key::same(&self.about, &o.about) && rt::Key::same(&self.max, &o.max))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.name)), rt::Key::hash(&self.about)), rt::Key::hash(&self.max)))
    }
}
#[allow(dead_code)]
impl Def {
    pub fn new(name: &Str, about: &Str, max: i32) -> Ref<Def> { Ref::new(Def { name: name.clone(), about: about.clone(), max }) }
}

// ---- forged tools and weapons
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Type(pub i16);
#[derive(Default)]
pub struct TypeData {
    pub label: Fin<Str>,
    pub kind: Fin<weapon::Kind>,
    pub heads: Fin<i32>,
    pub power: Fin<f64>,
}
rt::kinds!(Type, TypeData, TypeStatics, "hp.Items.Type", ["PICK", "AXE", "SHOVEL", "HAMMER", "SWORD", "RAPIER", "GREATSWORD", "DAGGERS", "GREATAXE", "MACE",
    "SPEAR", "STAFF", "SCYTHE", "PISTOL", "RIFLE", "SCATTER", "HALBERD", "FLAIL"]);
/// What all of `Type` share.
#[derive(Default)]
pub struct TypeStatics { pub all: rt::shared::Kinds<Type, TypeData>, }
static TYPE_STATICS: rt::shared::Statics<TypeStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Type {
    pub const PICK: Type = Type(0);
    pub const AXE: Type = Type(1);
    pub const SHOVEL: Type = Type(2);
    pub const HAMMER: Type = Type(3);
    pub const SWORD: Type = Type(4);
    pub const RAPIER: Type = Type(5);
    pub const GREATSWORD: Type = Type(6);
    pub const DAGGERS: Type = Type(7);
    pub const GREATAXE: Type = Type(8);
    pub const MACE: Type = Type(9);
    pub const SPEAR: Type = Type(10);
    pub const STAFF: Type = Type(11);
    pub const SCYTHE: Type = Type(12);
    pub const PISTOL: Type = Type(13);
    pub const RIFLE: Type = Type(14);
    pub const SCATTER: Type = Type(15);
    pub const HALBERD: Type = Type(16);
    pub const FLAIL: Type = Type(17);
    #[inline]
    pub fn st() -> &'static TypeStatics { TYPE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static TypeStatics) {
        st.all.make(18, Type);
        Type::PICK.construct(&s!("Pickaxe"), weapon::Kind::AXE, 3, 1.);
        Type::AXE.construct(&s!("Axe"), weapon::Kind::AXE, 3, 1.35);
        Type::SHOVEL.construct(&s!("Shovel"), weapon::Kind::STAFF, 2, 0.8);
        Type::HAMMER.construct(&s!("Great Hammer"), weapon::Kind::HAMMER, 6, 1.9);
        Type::SWORD.construct(&s!("Sword"), weapon::Kind::SWORD, 3, 1.25);
        Type::RAPIER.construct(&s!("Rapier"), weapon::Kind::RAPIER, 3, 1.1);
        Type::GREATSWORD.construct(&s!("Greatsword"), weapon::Kind::GREATSWORD, 6, 1.9);
        Type::DAGGERS.construct(&s!("Twin Daggers"), weapon::Kind::DAGGERS, 2, 0.95);
        Type::GREATAXE.construct(&s!("Battle Axe"), weapon::Kind::GREATAXE, 6, 2.1);
        Type::MACE.construct(&s!("Mace"), weapon::Kind::MACE, 4, 1.4);
        Type::SPEAR.construct(&s!("Spear"), weapon::Kind::SPEAR, 2, 1.3);
        Type::STAFF.construct(&s!("Staff"), weapon::Kind::STAFF, 2, 1.05);
        Type::SCYTHE.construct(&s!("Scythe"), weapon::Kind::SCYTHE, 5, 1.7);
        Type::PISTOL.construct(&s!("Pistol"), weapon::Kind::PISTOL, 4, 1.);
        Type::RIFLE.construct(&s!("Rifle"), weapon::Kind::RIFLE, 7, 1.);
        Type::SCATTER.construct(&s!("Scattergun"), weapon::Kind::SHOTGUN, 6, 1.);
        Type::HALBERD.construct(&s!("Halberd"), weapon::Kind::HALBERD, 5, 1.8);
        Type::FLAIL.construct(&s!("Flail"), weapon::Kind::FLAIL, 4, 1.55);
    }
    pub fn construct(self, l: &Str, k: weapon::Kind, h: i32, p: f64) {
        Fin::init(&self.label, l.clone());
        Fin::init(&self.kind, k);
        Fin::init(&self.heads, h);
        Fin::init(&self.power, p);
    }
    pub fn gun(self) -> bool { self.kind.get().gun() }
    pub fn digs(self) -> bool { self == Type::PICK || self == Type::AXE || self == Type::SHOVEL || self == Type::HAMMER }
}

#[derive(Default)]
#[repr(C)]
pub struct Gem {
    pub item: i32,
    pub name: Str,
    pub title: Str,
    pub about: Str,
    pub color: i32,
}
impl rt::Obj for Gem {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 278, name: "hp.Items$Gem", above: &[] };
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.item, &o.item) && rt::Key::same(&self.name, &o.name) && rt::Key::same(&self.title, &o.title) && rt::Key::same(&self.about,
            &o.about) && rt::Key::same(&self.color, &o.color))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.item)), rt::Key::hash(&self.name)),
            rt::Key::hash(&self.title)), rt::Key::hash(&self.about)), rt::Key::hash(&self.color)))
    }
}
#[allow(dead_code)]
impl Gem {
    pub fn new(item: i32, name: &Str, title: &Str, about: &Str, color: i32) -> Ref<Gem> {
        Ref::new(Gem { item, name: name.clone(), title: title.clone(), about: about.clone(), color })
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Tool {
    pub type_: Fin<Type>,
    pub head: Fin<i32>,
    pub handle: Fin<i32>,
    pub gem: Fin<i32>,
    pub rarity: Fin<Rarity>,
    /// Special powers, NONE when there are fewer.
    pub power: Fin<Power>,
    pub power2: Fin<Power>,
    pub used: Var<i32>,
    pub name: Var<Str>,
    pub weapon: Fin<Ref<Weapon>>,
    /// Levels of the enchantments on it, by number.
    pub charms: Fin<Arr<i8>>,
}
impl rt::Obj for Tool {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 279, name: "hp.Items$Tool", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.type_, to);
        rt::cycles::see(&self.rarity, to);
        rt::cycles::see(&self.power, to);
        rt::cycles::see(&self.power2, to);
        rt::cycles::see(&self.weapon, to);
        rt::cycles::see(&self.charms, to);
    }
}
#[allow(dead_code)]
impl Tool {
    pub fn new(t: Type, h: i32, d: i32, g: i32) -> Ref<Tool> {
        let it = Ref::<Tool>::alloc(); it.construct(t, h, d, g); it
    }
    pub fn construct(&self, t: Type, h: i32, d: i32, g: i32) { self.construct_7(t, h, d, g, Rarity::COMMON, Power::NONE, Power::NONE); }
    pub fn new_7(t: Type, h: i32, d: i32, g: i32, r: Rarity, a: Power, b: Power) -> Ref<Tool> {
        let it = Ref::<Tool>::alloc(); it.construct_7(t, h, d, g, r, a, b); it
    }
    pub fn construct_7(&self, t: Type, h: i32, d: i32, g: i32, r: Rarity, a: Power, b: Power) {
        Fin::init(&self.charms, Arr::<i8>::new(Charm::st().LIST.len()));
        Fin::init(&self.type_, t);
        Fin::init(&self.head, h);
        Fin::init(&self.handle, d);
        Fin::init(&self.gem, g);
        Fin::init(&self.rarity, r);
        Fin::init(&self.power, a);
        Fin::init(&self.power2, b);
        self.name.set(cat!(if a != Power::NONE { cat!(a.title, " ") } else if g > 0 { cat!(Items::st().GEMS[g].title, " ") } else { s!("") },
            Items::st().HEADS[h].clone().name, " ", t.label));
        let dmg: f64 = (if t.gun() {
            2.2 + Items::st().HEADS[h].damage * (if t == Type::RIFLE { 1.25 } else if t == Type::SCATTER { 0.42 } else { 0.75 })
        } else { Items::st().HEADS[h].damage * t.power.get() * Items::st().HANDLES[d].damage }) * r.might.get();
        Fin::init(&self.weapon, Weapon::new(&t.label, t.kind.get(), dmg));
        if t == Type::PICK { self.weapon.primary.set(s!("Stonehook")); }
        if t == Type::SHOVEL { self.weapon.primary.set(s!("Spade")); }
        self.weapon.speed.set(t.kind.get().speed.get() * (if g == 1 { 1.18 } else { 1. }) * (if t.gun() { 1. } else { Items::st().HEADS[h].swing * (1.
            + (Items::st().HANDLES[d].speed - 1.) * 0.4) }));
        self.weapon.effort.set(Materials::effort(&me(self)));
        if self.has(Power::QUICK) {
            self.weapon.speed.mul(1.2);
            self.weapon.effort.mul(0.6);
        }
        let q: i32 = if h == 4 || Items::st().HEADS[h].tier >= 5 { 3 } else if Items::st().HEADS[h].tier == 4 { if h == 3 { 2 } else { 3 } } else if Items::st().HEADS[h].tier >= 3 { 1 } else { 0 };
        // how far the gunsmith gets with this material
        if t == Type::PICK { self.weapon.sever.set(0.4); }
        if t == Type::PISTOL {
            self.weapon.gun(&Gun::new(gun::Mode::SINGLE, if g == 1 { 6. } else { 4.5 }, 0.018, 0.05, 9 + q * 2, 1.25, 1, 95., 90.));
        }
        if t == Type::RIFLE {
            self.weapon.gun(&Gun::new(if q >= 3 { gun::Mode::AUTO } else if q == 2 { gun::Mode::BURST } else { gun::Mode::SINGLE },
                if q >= 3 { 8. } else if q == 2 { 10. } else { 2.4 }, 0.010, 0.042, if q >= 3 { 28 } else if q == 2 { 18 } else { 6 }, 1.8, 1, 160., 170.));
        }
        if t == Type::SCATTER { self.weapon.gun(&Gun::new(gun::Mode::PUMP, 1.35, 0.075, 0.16, 4 + q / 2, 2., 8, 80., 34.)); }
    }
    pub fn charm(&self, c: Charm) -> i32 { self.charms[c.ordinal()] as i32 }
    /// A tool with rolled powers and, when legendary, a name of its own.
    pub fn make(t: Type, h: i32, d: i32, g: i32, r: Rarity, q: &Random) -> Ref<Tool> {
        let a: Power = if r.ordinal() >= 2 { Power::pick(q, t, Power::NONE) } else { Power::NONE };
        let b: Power = if r == Rarity::LEGENDARY { Power::pick(q, t, a) } else { Power::NONE };
        let o: Ref<Tool> = Tool::new_7(t, h, d, g, r, a, b);
        if r == Rarity::LEGENDARY { o.name.set(Power::name_(q, t)); }
        o
    }
    pub fn has(&self, p: Power) -> bool { self.power.get() == p || self.power2.get() == p }
    pub fn uses(&self) -> i32 {
        (Items::st().HEADS[self.head.get()].uses as f64 * Items::st().HANDLES[self.handle.get()].uses * (if self.gem.get() == 3 { 1.8 } else { 1. }) * (if self.type_.get().gun() { 1.6 } else { 1. }) * self.rarity.get().lasts.get()) as i32
    }
    pub fn dig_speed(&self) -> f64 {
        Items::st().HEADS[self.head.get()].speed * Items::st().HANDLES[self.handle.get()].speed * (if self.gem.get() == 1 { 1.35 } else { 1. }) * (0.5
            + self.rarity.get().might.get() * 0.5)
    }
    pub fn tier(&self) -> i32 { Items::st().HEADS[self.head.get()].tier }
    pub fn key(&self) -> Str {
        cat!(self.type_.get(), "/", self.head.get(), "/", self.handle.get(), "/", self.gem.get(), "/", self.rarity.get().ordinal())
    }
    pub fn copy(&self) -> Ref<Tool> {
        let t: Ref<Tool> = Tool::new_7(self.type_.get(), self.head.get(), self.handle.get(), self.gem.get(), self.rarity.get(), self.power.get(),
            self.power2.get());
        t.used.set(self.used.get());
        t.name.set(self.name.get());
        t.weapon.style.set(self.weapon.style.get());
        Charm::keep(&me(self), &t)
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Stack {
    pub id: Var<i32>,
    pub n: Var<i32>,
    pub tool: Var<Ref<Tool>>,
    /// Armor or clothing.
    pub wear: Var<Ref<Wear>>,
}
impl rt::Obj for Stack {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 280, name: "hp.Items$Stack", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.tool, to);
        rt::cycles::see(&self.wear, to);
    }
}
#[allow(dead_code)]
impl Stack {
    pub fn new_2(id: i32, n: i32) -> Ref<Stack> {
        let it = Ref::<Stack>::alloc(); it.construct_2(id, n); it
    }
    pub fn construct_2(&self, id: i32, n: i32) {
        self.id.set(id);
        self.n.set(n);
    }
    pub fn new(t: &Ref<Tool>) -> Ref<Stack> {
        let it = Ref::<Stack>::alloc(); it.construct(t); it
    }
    pub fn construct(&self, t: &Ref<Tool>) {
        self.id.set(Items::TOOL);
        self.n.set(1);
        self.tool.set(t.clone());
    }
    pub fn new_1(w: &Ref<Wear>) -> Ref<Stack> {
        let it = Ref::<Stack>::alloc(); it.construct_1(w); it
    }
    pub fn construct_1(&self, w: &Ref<Wear>) {
        self.id.set(Items::WEAR);
        self.n.set(1);
        self.wear.set(w.clone());
    }
    pub fn name(&self) -> Str {
        if !self.tool.peek().is_null() { self.tool.peek().name.get() } else if !self.wear.peek().is_null() { self.wear.peek().name.get() } else if Items::st().DEF[self.id.get()].is_null() { s!("?") } else { Items::st().DEF[self.id.get()].name.clone() }
    }
    pub fn copy(&self, k: i32) -> Ref<Stack> {
        let s: Ref<Stack> = Stack::new_2(self.id.get(), k);
        if !self.tool.peek().is_null() { s.tool.set(self.tool.peek().copy()); }
        if !self.wear.peek().is_null() { s.wear.set(self.wear.peek().copy()); }
        s
    }
    pub fn max(&self) -> i32 {
        if Items::st().DEF[self.id.get()].is_null() { 99 } else { Items::st().DEF[self.id.get()].max }
    }
    pub fn same(&self, o: &Ref<Stack>) -> bool {
        !o.is_null() && self.id.get() == o.id.get() && self.tool.peek().is_null() && o.tool.peek().is_null() && self.wear.peek().is_null()
            && o.wear.peek().is_null()
    }
}

// ---- recipes
#[derive(Default)]
#[repr(C)]
pub struct Recipe {
    pub out: i32,
    pub n: i32,
    pub in_: Arr<Arr<i32>>,
    pub bench: bool,
}
impl rt::Obj for Recipe {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 281, name: "hp.Items$Recipe", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.in_, to); }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.out, &o.out) && rt::Key::same(&self.n, &o.n) && rt::Key::same(&self.in_, &o.in_) && rt::Key::same(&self.bench, &o.bench))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.out)), rt::Key::hash(&self.n)), rt::Key::hash(&self.in_)),
            rt::Key::hash(&self.bench)))
    }
}
#[allow(dead_code)]
impl Recipe {
    pub fn new(out: i32, n: i32, in_: &Arr<Arr<i32>>, bench: bool) -> Ref<Recipe> { Ref::new(Recipe { out, n, in_: in_.clone(), bench }) }
}

