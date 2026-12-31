#[allow(unused_imports)]
use crate::prelude::*;

/// What weapons, tools and armor can be made of: how each material looks, where it is found, and what it is good and bad at. The forge, the fight, armor and
/// the guide all read this one table.
pub struct Materials;
/// What all of `Materials` share.
#[derive(Default)]
pub struct MaterialsStatics {
    /// Damage by hit (rows) and body (columns).
    pub VS: Fin<Arr<Arr<f64>>>,
    /// Order matters: tools are saved by number, so new materials go to the end.
    pub HEADS: Fin<Arr<Ref<Head>>>,
    pub HANDLES: Fin<Arr<Ref<Handle>>>,
    /// Armor lines from cloth to starmetal; lets: cut, crush, stab, fire, frost.
    pub GUARDS: Fin<Arr<Ref<Guard>>>,
    pub SOURCES: Fin<Arr<Ref<Source>>>,
    pub COLORS: Fin<Map<i32, i32>>,
}
static MATERIALS_STATICS: rt::shared::Statics<MaterialsStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Materials {
    pub const METAL: i32 = 11;
    pub const WOODY: i32 = 13;
    pub const STONY: i32 = 14;
    pub const BONY: i32 = 15;
    pub const GLASSY: i32 = Sculpt::GLOSS;
    pub const HIDEY: i32 = Sculpt::LEATHER;
    pub const WOVEN: i32 = Sculpt::CLOTH;
    #[inline]
    pub fn st() -> &'static MaterialsStatics { MATERIALS_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static MaterialsStatics) {
        Fin::init(&st.VS, arr![arr![1.10, 1.25, 0.90, 0.65], arr![1., 0.60, 1.40, 1.35], arr![1.10, 0.80, 0.60, 0.70]]);
        Fin::init(&st.HEADS, arr![Head::new(Blocks::P_OAK, &s!("Wooden"), 1, 2.2, 3., 90, 0xa9824e, Materials::WOODY, 1.10, &Materials::v(&arr![1., 1., 1.,
            0.7]), Trait::BURNS, &s!("Light and grows everywhere"), &s!("Dents on stone, burns away in fire")), Head::new(Blocks::COBBLE, &s!("Stone"), 2, 3.6,
            4., 180, 0x8f8c88, Materials::STONY, 0.92, &Materials::v(&arr![1., 0.9, 1.2, 1.]), Trait::CHIPS, &s!("Heavy: breaks bones"), &s!("Slow to swing")),
            Head::new(Items::COPPER_BAR, &s!("Copper"), 3, 5., 5., 320, 0xd98452, Materials::METAL, 1., &Materials::v(&arr![1., 1.35, 1., 0.8]), Trait::SPARKS,
            &s!("Sparks stun jellies"), &s!("Soft: stone wears it down twice as fast")), Head::new(Items::IRON_BAR, &s!("Iron"), 4, 6.4, 6.5, 620, 0xb8c0cc,
            Materials::METAL, 1., &Materials::v(&arr![1., 1., 1., 1.1]), Trait::RUSTS, &s!("Reliable against everything"),
            &s!("Rusts: wears twice as fast in water")), Head::new(Items::GOLD_BAR, &s!("Golden"), 4, 10., 7.4, 820, 0xf0bc48, Materials::METAL, 1.04,
            &Materials::v(&arr![1., 1., 1.35, 0.7]), Trait::SOFT, &s!("Digs fastest, scatters walking bones"), &s!("Bends: triple wear on golems")),
            Head::new(Items::DIAMOND_GEM, &s!("Diamond"), 5, 9., 8.5, 1600, 0x86e4ec, Materials::METAL, 1., &Materials::v(&arr![1., 1., 1., 1.3]),
            Trait::BRITTLE, &s!("Cuts golems and every rock"), &s!("Heavy blows chip it: triple wear")), Head::new(Items::FANG, &s!("Bonefang"), 2, 3., 5.,
            260, 0xf0e6d0, Materials::BONY, 1.14, &Materials::v(&arr![1.3, 1., 0.8, 0.6]), Trait::BLEEDS, &s!("Quick, and wounds keep bleeding"),
            &s!("Snaps on bone and stone")), Head::new(Blocks::ANCIENTWOOD, &s!("Heartwood"), 3, 5.5, 6., 500, 0x86935a, Materials::WOODY, 1.08,
            &Materials::v(&arr![1., 1., 1.15, 0.85]), Trait::MENDS, &s!("Alive: mends itself over time"), &s!("Burns away in fire")),
            Head::new(Items::NIGHTSHARD, &s!("Nightglass"), 4, 6., 10.5, 480, 0x4c3280, Materials::GLASSY, 1.06, &Materials::v(&arr![1.25, 1.2, 0.9, 0.4]),
            Trait::SHATTERS, &s!("The sharpest edge there is"), &s!("Shatters: four times the wear on bone and stone")), Head::new(Items::EMBER_BAR,
            &s!("Emberite"), 4, 8., 7.5, 800, 0xff6a2a, Materials::METAL, 1., &Materials::v(&arr![1.15, 1.2, 1., 1.]), Trait::EMBER,
            &s!("Sets enemies on fire"), &s!("Goes cold in water and snow: a quarter weaker")), Head::new(Items::FROST_BAR, &s!("Froststeel"), 4, 7., 7.5, 950,
            0x9fd8ff, Materials::METAL, 1., &Materials::v(&arr![1.1, 1.35, 1., 1.]), Trait::FROST, &s!("Freezes enemies to a crawl"),
            &s!("Softens in hot lands: a quarter weaker")), Head::new(Items::MOON_BAR, &s!("Moonsilver"), 4, 7.5, 7.8, 850, 0xcdb8ff, Materials::METAL, 1.05,
            &Materials::v(&arr![1., 1.1, 1.5, 0.9]), Trait::MOON, &s!("A third stronger at night and in caves"), &s!("Weaker in daylight")),
            Head::new(Items::SKY_BAR, &s!("Skysilver"), 4, 9., 6.8, 900, 0xc2f4e0, Materials::METAL, 1.25, &Materials::v(&arr![1.05, 1.1, 1., 0.75]),
            Trait::LIGHT, &s!("Feather-light: very fast, hardly tires you"), &s!("Barely pushes, glances off golems")), Head::new(Items::STAR_BAR,
            &s!("Starmetal"), 6, 10., 11.5, 2600, 0x6a52e0, Materials::METAL, 0.84, &Materials::v(&arr![1.1, 1.1, 1.1, 1.5]), Trait::HEAVY,
            &s!("Strongest of all: smashes golems and guards"), &s!("So heavy that it swings slowly and tires you")), Head::new(Items::OGREBONE,
            &s!("Ogrebone"), 3, 4., 8., 520, 0xe0d2b0, Materials::BONY, 0.86, &Materials::v(&arr![1., 0.8, 1.3, 1.15]), Trait::HEAVY,
            &s!("Enormous weight: breaks bones and guards"), &s!("Slow, and it tires you")), Head::new(Items::VENOMFANG, &s!("Venomfang"), 3, 3., 6., 420,
            0x9cc05a, Materials::BONY, 1.16, &Materials::v(&arr![1.15, 0.9, 0.7, 0.5]), Trait::VENOM, &s!("Quick, and poisons everything with blood"),
            &s!("Useless on stone and bone")), Head::new(Items::DRAGONTOOTH, &s!("Dragontooth"), 5, 8., 10.8, 1900, 0xf4ead2, Materials::BONY, 1.06,
            &Materials::v(&arr![1.25, 1.1, 1.1, 1.05]), Trait::BLEEDS, &s!("Bites through everything, and wounds keep bleeding"),
            &s!("Somebody has to take it from a dragon")), Head::new(Items::SHADEHEART, &s!("Shadeheart"), 6, 11., 12.8, 3400, 0x4a3c78, Materials::METAL,
            1.06, &Materials::v(&arr![1.25, 1.15, 1.05, 1.3]), Trait::SHADE, &s!("Dark magic: drinks life with every blow, and strikes harder at night"),
            &s!("Walking bones have little life to give")), Head::new(Items::WINTERHEART, &s!("Winterheart"), 6, 10.5, 12.4, 3600, 0x86d4f4, Materials::METAL,
            1.02, &Materials::v(&arr![1.2, 1.45, 1.1, 1.05]), Trait::WINTER, &s!("Ice: freezes whatever it hits and everybody close by"),
            &s!("Golems hardly feel the cold")), Head::new(Items::CINDERHEART, &s!("Cinderheart"), 6, 12., 13.2, 3200, 0xff7a2c, Materials::METAL, 1.,
            &Materials::v(&arr![1.3, 1.2, 1.2, 1.]), Trait::CINDER, &s!("Fire: sets enemies ablaze, and every third blow bursts into flames"),
            &s!("Dragons and other children of the fire only laugh"))]);
        Fin::init(&st.HANDLES, arr![Handle::new(Items::STICK, &s!("Stick"), 1., 1., 1., 0x7a5638, Materials::WOODY, 1., Trait::NONE,
            &s!("Costs next to nothing"), &s!("Nothing special")), Handle::new(Items::BONES, &s!("Bone"), 1.15, 1., 0.85, 0xdccfae, Materials::BONY, 1.,
            Trait::NONE, &s!("Quick in the hand"), &s!("Cracks early")), Handle::new(Items::COPPER_BAR, &s!("Copper rod"), 1.05, 1.08, 1.4, 0xb86a42,
            Materials::METAL, 1., Trait::NONE, &s!("Sturdy"), &s!("Nothing special")), Handle::new(Items::IRON_BAR, &s!("Iron rod"), 0.94, 1.2, 1.9, 0x767e8c,
            Materials::METAL, 1.1, Trait::NONE, &s!("Strong and lasting"), &s!("Heavy: slower")), Handle::new(Items::ANTLER, &s!("Antler grip"), 1., 1.12,
            0.95, 0xb89a70, Materials::BONY, 1.35, Trait::NONE, &s!("Firm grip: throws enemies back"), &s!("Wears a little sooner")),
            Handle::new(Blocks::ANCIENTWOOD, &s!("Heartwood haft"), 1.05, 1.05, 1.5, 0x6f7a48, Materials::WOODY, 1., Trait::MENDS,
            &s!("Mends the whole weapon slowly"), &s!("Burns away in fire")), Handle::new(Items::SKY_BAR, &s!("Skysilver rod"), 1.22, 0.95, 1.3, 0xb2e6d2,
            Materials::METAL, 0.8, Trait::LIGHT, &s!("Very light and quick"), &s!("Less weight behind each blow")), Handle::new(Items::MOON_BAR,
            &s!("Moonsilver rod"), 1.08, 1.12, 1.5, 0xb8a6ea, Materials::METAL, 1., Trait::NONE, &s!("Good at everything"), &s!("Hard to come by")),
            Handle::new(Items::SINEW, &s!("Sinew grip"), 1.10, 1.08, 1.7, 0x7c8c6c, Materials::HIDEY, 1.05, Trait::MENDS, &s!("Mends the whole weapon slowly"),
            &s!("Smells of troll")), Handle::new(Items::MIMICWOOD, &s!("Mimicwood grip"), 1.05, 1.10, 1.3, 0x8c5a34, Materials::WOODY, 1., Trait::NONE,
            &s!("Smells out gems: foes drop half as many pesoGems again"), &s!("Now and then it chews"))]);
        Fin::init(&st.GUARDS, arr![Guard::new(Items::FIBER, &s!("Linen"), 0xd8c8a0, Materials::WOVEN, 0.04, 0., &Materials::v(&arr![1., 1., 1., 1.2, 1.1]),
            &s!("Weighs nothing"), &s!("Hardly protects, catches fire")), Guard::new(Blocks::WOOL, &s!("Woollen"), 0xe8e0d0, Materials::WOVEN, 0.07, 0.02,
            &Materials::v(&arr![1., 0.9, 1., 1.25, 0.55]), &s!("Keeps the cold out"), &s!("Catches fire")), Guard::new(Items::HIDE, &s!("Leather"), 0x8a5c3a,
            Materials::HIDEY, 0.13, 0.05, &Materials::v(&arr![0.95, 0.95, 1.05, 1.05, 0.85]), &s!("Tough and quiet"), &s!("Arrows and fangs go through")),
            Guard::new(Items::BONES, &s!("Bone"), 0xdccfae, Materials::BONY, 0.16, 0.08, &Materials::v(&arr![0.8, 1.3, 0.8, 0.9, 1.]),
            &s!("Turns blades and points"), &s!("Shatters under hammers")), Guard::new(Items::COPPER_BAR, &s!("Copper"), 0xd98452, Materials::METAL, 0.20,
            0.12, &Materials::v(&arr![0.95, 1., 1., 0.95, 1.1]), &s!("Cheap plate"), &s!("Dents easily, cold in winter")), Guard::new(Items::IRON_BAR,
            &s!("Iron"), 0xb8c0cc, Materials::METAL, 0.28, 0.18, &Materials::v(&arr![0.9, 1., 0.95, 1., 1.1]), &s!("Solid all round"),
            &s!("Heavy, rusts in water")), Guard::new(Items::GOLD_BAR, &s!("Golden"), 0xf0bc48, Materials::METAL, 0.32, 0.20, &Materials::v(&arr![1., 1.1, 1.,
            0.8, 0.8]), &s!("Turns magic, fire and frost aside"), &s!("Soft under hammers, and heavy")), Guard::new(Blocks::ANCIENTWOOD, &s!("Heartwood"),
            0x86935a, Materials::WOODY, 0.22, 0.09, &Materials::v(&arr![1., 0.8, 0.95, 1.35, 0.9]), &s!("Mends itself, swallows blows"), &s!("Burns")),
            Guard::new(Items::NIGHTSHARD, &s!("Nightglass"), 0x4c3280, Materials::GLASSY, 0.35, 0.12, &Materials::v(&arr![0.7, 1.45, 0.9, 0.8, 1.]),
            &s!("Blades slide off"), &s!("Hammers shatter it")), Guard::new(Items::EMBER_BAR, &s!("Emberite"), 0xff6a2a, Materials::METAL, 0.30, 0.15,
            &Materials::v(&arr![1., 1., 1., 0.15, 1.3]), &s!("Fire cannot hurt you, attackers get burned"), &s!("Cold bites")), Guard::new(Items::FROST_BAR,
            &s!("Froststeel"), 0x9fd8ff, Materials::METAL, 0.32, 0.16, &Materials::v(&arr![0.95, 1., 0.95, 1.35, 0.1]), &s!("Frost cannot hurt you"),
            &s!("Weak to fire")), Guard::new(Items::MOON_BAR, &s!("Moonsilver"), 0xcdb8ff, Materials::METAL, 0.34, 0.10, &Materials::v(&arr![0.95, 1., 0.95,
            0.85, 0.85]), &s!("Light plate, heals you a little at night"), &s!("Rare")), Guard::new(Items::SKY_BAR, &s!("Skysilver"), 0xc2f4e0,
            Materials::METAL, 0.30, 0.02, &Materials::v(&arr![1., 1.15, 1., 1., 0.9]), &s!("Weighs nothing, softens falls"), &s!("Hammers dent it")),
            Guard::new(Items::DIAMOND_GEM, &s!("Diamond"), 0x86e4ec, Materials::GLASSY, 0.36, 0.20, &Materials::v(&arr![0.8, 1.15, 0.75, 0.9, 0.9]),
            &s!("Nearly nothing cuts it"), &s!("Heavy, cracks under hammers")), Guard::new(Items::STAR_BAR, &s!("Starmetal"), 0x6a52e0, Materials::METAL, 0.44,
            0.24, &Materials::v(&arr![0.9, 0.85, 0.9, 0.8, 0.8]), &s!("The best protection there is"), &s!("Very heavy")), Guard::new(Blocks::MOONBLOOM,
            &s!("Moonweave"), 0x8f86d8, Materials::WOVEN, 0.21, 0., &Materials::v(&arr![1., 1., 1., 1.05, 0.8]), &s!("Light as air, magic comes back sooner"),
            &s!("Little help against steel")), Guard::new(Items::LUMINITE_GEM, &s!("Lumisilk"), 0xe6e2f4, Materials::WOVEN, 0.24, 0., &Materials::v(&arr![0.95,
            1., 1., 0.7, 0.7]), &s!("Woven light: cloth that turns fire and frost"), &s!("Heavy blows still bruise")), Guard::new(Items::FANG, &s!("Direhide"),
            0x54485a, Materials::HIDEY, 0.24, 0.06, &Materials::v(&arr![0.85, 0.95, 1., 1.05, 0.7]), &s!("Thick hide that hardly slows you"),
            &s!("Fire bites through it")), Guard::new(Items::SILK, &s!("Silken"), 0xe8e8f0, Materials::WOVEN, 0.19, 0., &Materials::v(&arr![0.85, 1.1, 0.8,
            1.3, 0.9]), &s!("Points and blades catch in the threads"), &s!("Burns like paper")), Guard::new(Items::CHITIN, &s!("Chitin"), 0xb4702c,
            Materials::METAL, 0.27, 0.07, &Materials::v(&arr![0.85, 1.25, 0.85, 1.1, 1.]), &s!("Light plate that turns blades and points"),
            &s!("Hammers crack it")), Guard::new(Items::WRAITHCLOTH, &s!("Wraith"), 0x4a5270, Materials::WOVEN, 0.28, 0., &Materials::v(&arr![0.9, 0.9, 0.9,
            1., 0.6]), &s!("Foes hear you much later"), &s!("Not much between you and a hammer")), Guard::new(Items::DRAGONSCALE, &s!("Dragonscale"), 0xa84030,
            Materials::METAL, 0.40, 0.08, &Materials::v(&arr![0.8, 0.95, 0.85, 0.05, 0.6]), &s!("As good as starmetal, light, and fire cannot get through"),
            &s!("Dragons take it personally")), Guard::new(Items::LIVINGSTONE, &s!("Living Stone"), 0x9a9c98, Materials::STONY, 0.42, 0.26,
            &Materials::v(&arr![0.7, 1.05, 0.7, 0.6, 0.8]), &s!("Mends itself, and hardly notices blades"), &s!("Very heavy")), Guard::new(Blocks::P_OAK,
            &s!("Wooden"), 0xa9824e, Materials::WOODY, 0.11, 0.06, &Materials::v(&arr![0.95, 0.95, 1.05, 1.35, 0.9]),
            &s!("Carved in an afternoon, better than a shirt"), &s!("Burns, and points go through")), Guard::new(Blocks::COBBLE, &s!("Stone"), 0x8f8c88,
            Materials::STONY, 0.19, 0.22, &Materials::v(&arr![0.8, 1.1, 0.8, 0.9, 0.95]), &s!("Blades and points glance off"),
            &s!("Heavy, cracks under hammers")), Guard::new(Items::SHADEHEART, &s!("Shadeheart"), 0x4a3c78, Materials::METAL, 0.50, 0.10,
            &Materials::v(&arr![0.85, 0.9, 0.85, 0.7, 0.7]), &s!("Dark magic: blows give you back a little life, and foes hear you late"),
            &s!("Horses do not like it")), Guard::new(Items::WINTERHEART, &s!("Winterheart"), 0x86d4f4, Materials::METAL, 0.52, 0.12, &Materials::v(&arr![0.85,
            0.95, 0.85, 0.8, 0.]), &s!("Ice: frost cannot touch you, attackers freeze"), &s!("Fire bites a little deeper than elsewhere")),
            Guard::new(Items::CINDERHEART, &s!("Cinderheart"), 0xff7a2c, Materials::METAL, 0.52, 0.14, &Materials::v(&arr![0.85, 0.9, 0.9, 0., 0.8]),
            &s!("Fire: flames cannot touch you, attackers burn"), &s!("It is always warm in there"))]);
        Fin::init(&st.SOURCES, arr![Source::new(Blocks::P_OAK, &s!("Any tree. Every kind of wood works"), &s!("Bare hands or an axe")),
            Source::new(Blocks::COBBLE, &s!("Rock anywhere"), &s!("Any pickaxe")), Source::new(Items::COPPER_BAR,
            &s!("Orange ore in hills and upper caves. Smelt it"), &s!("Stone pickaxe or better")), Source::new(Items::IRON_BAR,
            &s!("Pale brown ore at any depth. Smelt it"), &s!("Stone pickaxe or better")), Source::new(Items::GOLD_BAR,
            &s!("Yellow ore deep below the sea's level. Smelt it"), &s!("Copper pickaxe or better")), Source::new(Items::DIAMOND_GEM,
            &s!("White-blue crystals near the bottom of the world"), &s!("Iron pickaxe or better")), Source::new(Items::FANG, &s!("Wolves and boars"),
            &s!("Win the fight")), Source::new(Items::BONES, &s!("Bone walkers, who come out at night"), &s!("Win the fight")), Source::new(Items::ANTLER,
            &s!("Deer"), &s!("Hunt them")), Source::new(Items::HIDE, &s!("Boars, deer and wolves"), &s!("Hunt them")), Source::new(Items::FIBER,
            &s!("Tall grass"), &s!("Bare hands")), Source::new(Blocks::WOOL, &s!("Sheep"), &s!("Hunt or trade")), Source::new(Blocks::ANCIENTWOOD,
            &s!("The giant ancient trees, and roots under floating isles"), &s!("Any axe")), Source::new(Items::NIGHTSHARD,
            &s!("Black-violet glass in the deepest caves, beside lava"), &s!("Iron pickaxe or better")), Source::new(Items::EMBER_BAR,
            &s!("Glowing orange ore in the Painted Badlands, in deserts and beside lava. Smelt it"), &s!("Iron pickaxe or better")),
            Source::new(Items::FROST_BAR, &s!("Pale blue ore high up in cold mountains. Smelt it"), &s!("Iron pickaxe or better")),
            Source::new(Items::MOON_BAR, &s!("Lilac ore under the Shimmercap Glade and in glowing hollows. Smelt it"), &s!("Iron pickaxe or better")),
            Source::new(Items::SKY_BAR, &s!("Mint-green ore on the undersides of floating isles. Smelt it"), &s!("Copper pickaxe or better")),
            Source::new(Items::STAR_BAR, &s!("Violet ore in fresh craters where stars fell, and on the very highest peaks. Smelt it"),
            &s!("Diamond or starmetal pickaxe")), Source::new(Items::OGREBONE, &s!("Ogres, who sleep by day in woods, on moors and in the hills"),
            &s!("Win the fight, or wake it gently with meat")), Source::new(Items::SINEW, &s!("Trolls, in cold lands and caves. Sunlight turns them to stone"),
            &s!("Fire stops them from mending")), Source::new(Items::MIMICWOOD, &s!("Mimics, who look like chests in deep places"),
            &s!("Look closely before you open one")), Source::new(Items::SILK, &s!("Weavers, the great spiders of deep woods and caves"),
            &s!("Win the fight")), Source::new(Items::VENOMFANG, &s!("Weavers, the great spiders of deep woods and caves"), &s!("Win the fight")),
            Source::new(Items::CHITIN, &s!("Hives, deep under hills and mountains"), &s!("Win the fight")), Source::new(Items::WRAITHCLOTH,
            &s!("Wraiths, at night on moors, in marshes and old woods"), &s!("Magic, gems, gold or moonsilver, beside a light")),
            Source::new(Items::DRAGONSCALE, &s!("Dragons, on the highest peaks"), &s!("Win the fight, or bring five hundred pesoGems")),
            Source::new(Items::DRAGONTOOTH, &s!("Dragons, on the highest peaks"), &s!("Win the fight")), Source::new(Items::LIVINGSTONE,
            &s!("Gargoyles on castles and towers, and trolls"), &s!("Blunt weapons break them")), Source::new(Items::SHADEHEART,
            &s!("Wraiths, at night on moors, in marshes and old woods, and the lords of old halls"), &s!("Win the fight. Some wraiths have none left")),
            Source::new(Items::WINTERHEART, &s!("Now and then inside Froststeel ore, in trolls, and in frozen lords of old halls"),
            &s!("Iron pickaxe or better, or win the fight")), Source::new(Items::CINDERHEART,
            &s!("Now and then inside Emberite ore, in dragons, and in burning lords of old halls"), &s!("Iron pickaxe or better, or win the fight"))]);
        Fin::init(&st.COLORS, Map::new());
        {
            for h in Materials::st().HEADS.slice() { Materials::st().COLORS.put_quiet(h.item, h.color); }
            let raw: Arr<Arr<i32>> = arr![arr![Items::RAW_COPPER, 0xd0764a], arr![Items::RAW_IRON, 0xc8a888], arr![Items::RAW_GOLD, 0xf0b840],
                arr![Items::RAW_EMBER, 0xff6a2a], arr![Items::RAW_FROST, 0xa8dcff], arr![Items::RAW_MOON, 0xcdb8ff], arr![Items::RAW_SKY, 0xb8f4dc],
                arr![Items::RAW_STAR, 0x7a60ff]];
            for r in raw.slice() { Materials::st().COLORS.put_quiet(r[0], r[1]); }
        }
    }
    pub fn v(d: &Arr<f64>) -> Arr<f64> { d.clone() }
    pub fn source(item: i32) -> Ref<Source> {
        for s in Materials::st().SOURCES.slice() {
            if s.item == item { return s.clone(); }
        }
        Ref::NULL
    }
    // ------------------------------------------------------------ in a fight
    pub fn hit(t: items::Type) -> Hit {
        if t.is_null() { Hit::BLUNT } else {
            match t {
                items::Type::HAMMER | items::Type::MACE | items::Type::STAFF | items::Type::SHOVEL | items::Type::FLAIL => { Hit::BLUNT }
                items::Type::RAPIER | items::Type::SPEAR | items::Type::PICK | items::Type::PISTOL | items::Type::RIFLE | items::Type::SCATTER => { Hit::PIERCE }
                _ => { Hit::CUT }
            }
        }
    }
    pub fn body(k: actor::Kind) -> Body {
        match k {
            actor::Kind::GLOB => { Body::JELLY }
            actor::Kind::BONELING => { Body::BONE }
            actor::Kind::GOLEM | actor::Kind::GARGOYLE | actor::Kind::WIDOW | actor::Kind::BASILISK => { Body::STONE }
            _ => { Body::FLESH }
        }
    }
    /// Damage of a tool against a body, without regard to weather and place.
    pub fn versus(t: &Ref<items::Tool>, b: Body) -> f64 {
        if t.type_.get() == items::Type::PICK && b == Body::STONE { 1.6 * Materials::st().HEADS[t.head.get()].vs[3] } else {
            Materials::st().VS[Materials::hit(t.type_.get()).ordinal()].clone()[b.ordinal()] * Materials::st().HEADS[t.head.get()].vs[b.ordinal()]
        }
    }
    /// 1 when the surroundings do not matter; below when they weaken the material, above when they help it.
    pub fn mood(t: &Ref<items::Tool>, wet: bool, warmth: f64, dark: bool) -> f64 {
        match Materials::st().HEADS[t.head.get()].trait_ {
            Trait::EMBER => { if wet || warmth < -0.55 { 0.75 } else { 1. } }
            Trait::FROST => { if warmth > 0.55 { 0.75 } else { 1. } }
            Trait::MOON => { if dark { 1.33 } else { 0.88 } }
            Trait::SHADE => { if dark { 1.2 } else { 1. } }
            _ => { 1. }
        }
    }
    /// How fast one use wears a tool down. body is null when digging.
    pub fn wear(t: &Ref<items::Tool>, b: Body, rock: bool, heavy: bool, wet: bool) -> i32 {
        let hard: bool = rock || b == Body::STONE;
        let n: i32 = match Materials::st().HEADS[t.head.get()].trait_ {
            Trait::SPARKS => { if hard && !b.is_null() { 2 } else { 1 } }
            Trait::RUSTS => { if wet { 2 } else { 1 } }
            Trait::SOFT => { if b == Body::STONE { 3 } else { 1 } }
            Trait::BRITTLE => { if heavy { 3 } else { 1 } }
            Trait::BLEEDS => { if hard || b == Body::BONE { 3 } else { 1 } }
            Trait::SHATTERS => { if hard || b == Body::BONE { 4 } else { 1 } }
            Trait::BURNS => { if hard { 2 } else { 1 } }
            _ => { 1 }
        };
        n
    }
    pub fn burns(t: &Ref<items::Tool>) -> bool {
        Materials::st().HEADS[t.head.get()].trait_ == Trait::BURNS || Materials::st().HEADS[t.head.get()].trait_ == Trait::MENDS
            || Materials::st().HANDLES[t.handle.get()].item == Blocks::ANCIENTWOOD || Materials::st().HANDLES[t.handle.get()].item == Items::STICK
            && t.head.get() == 0
    }
    pub fn mends(t: &Ref<items::Tool>) -> bool {
        Materials::st().HEADS[t.head.get()].trait_ == Trait::MENDS || Materials::st().HANDLES[t.handle.get()].trait_ == Trait::MENDS
    }
    pub fn effort(t: &Ref<items::Tool>) -> f64 {
        let e: f64 = if Materials::st().HEADS[t.head.get()].trait_ == Trait::LIGHT { 0.55 } else if Materials::st().HEADS[t.head.get()].trait_ == Trait::HEAVY { 1.45 } else { 1. };
        if Materials::st().HANDLES[t.handle.get()].trait_ == Trait::LIGHT { e * 0.8 } else { e }
    }
    pub fn push(t: &Ref<items::Tool>) -> f64 {
        Materials::st().HANDLES[t.handle.get()].push * (if Materials::st().HEADS[t.head.get()].trait_ == Trait::LIGHT { 0.6 } else if Materials::st().HEADS[t.head.get()].trait_ == Trait::HEAVY { 1.45 } else { 1. })
    }
    /// Told to the player when blows barely hurt.
    pub fn advice(b: Body) -> Str {
        match b {
            Body::STONE => { s!("Golems shrug this off. Crush them with a hammer or mace, or use a pickaxe") }
            Body::BONE => { s!("Points slip between the bones. Crush them, or use gold or moonsilver") }
            Body::JELLY => { s!("Jelly swallows heavy blows. Cut it, or use copper or froststeel") }
            _ => { s!("This weapon is a poor match here") }
        }
    }
    pub fn color(item: i32) -> i32 { Materials::st().COLORS.get_or_default(&item, 0xb0b0b0) }
}

/// How a weapon hurts, and what a body is made of.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Hit(pub i16);
#[derive(Default)]
pub struct HitData { pub verb: Fin<Str>, }
rt::kinds!(Hit, HitData, HitStatics, "hp.Materials.Hit", ["CUT", "BLUNT", "PIERCE"]);
/// What all of `Hit` share.
#[derive(Default)]
pub struct HitStatics { pub all: rt::shared::Kinds<Hit, HitData>, }
static HIT_STATICS: rt::shared::Statics<HitStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Hit {
    pub const CUT: Hit = Hit(0);
    pub const BLUNT: Hit = Hit(1);
    pub const PIERCE: Hit = Hit(2);
    #[inline]
    pub fn st() -> &'static HitStatics { HIT_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static HitStatics) {
        st.all.make(3, Hit);
        Hit::CUT.construct(&s!("cuts"));
        Hit::BLUNT.construct(&s!("crushes"));
        Hit::PIERCE.construct(&s!("stabs"));
    }
    pub fn construct(self, v: &Str) { Fin::init(&self.verb, v.clone()); }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Body(pub i16);
#[derive(Default)]
pub struct BodyData { pub label: Fin<Str>, }
rt::kinds!(Body, BodyData, BodyStatics, "hp.Materials.Body", ["FLESH", "JELLY", "BONE", "STONE"]);
/// What all of `Body` share.
#[derive(Default)]
pub struct BodyStatics { pub all: rt::shared::Kinds<Body, BodyData>, }
static BODY_STATICS: rt::shared::Statics<BodyStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Body {
    pub const FLESH: Body = Body(0);
    pub const JELLY: Body = Body(1);
    pub const BONE: Body = Body(2);
    pub const STONE: Body = Body(3);
    #[inline]
    pub fn st() -> &'static BodyStatics { BODY_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static BodyStatics) {
        st.all.make(4, Body);
        Body::FLESH.construct(&s!("Beasts and raiders"));
        Body::JELLY.construct(&s!("Jellies"));
        Body::BONE.construct(&s!("Bones"));
        Body::STONE.construct(&s!("Golems"));
    }
    pub fn construct(self, l: &Str) { Fin::init(&self.label, l.clone()); }
}

/// What a material does beyond its numbers.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Trait(pub i16);
#[derive(Default)]
pub struct TraitData {}
rt::kinds!(Trait, TraitData, TraitStatics, "hp.Materials.Trait", ["NONE", "BURNS", "CHIPS", "SPARKS", "RUSTS", "SOFT", "BRITTLE", "BLEEDS", "MENDS",
    "SHATTERS", "EMBER", "FROST", "MOON", "LIGHT", "HEAVY", "VENOM", "SHADE", "WINTER", "CINDER"]);
/// What all of `Trait` share.
#[derive(Default)]
pub struct TraitStatics { pub all: rt::shared::Kinds<Trait, TraitData>, }
static TRAIT_STATICS: rt::shared::Statics<TraitStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Trait {
    pub const NONE: Trait = Trait(0);
    pub const BURNS: Trait = Trait(1);
    pub const CHIPS: Trait = Trait(2);
    pub const SPARKS: Trait = Trait(3);
    pub const RUSTS: Trait = Trait(4);
    pub const SOFT: Trait = Trait(5);
    pub const BRITTLE: Trait = Trait(6);
    pub const BLEEDS: Trait = Trait(7);
    pub const MENDS: Trait = Trait(8);
    pub const SHATTERS: Trait = Trait(9);
    pub const EMBER: Trait = Trait(10);
    pub const FROST: Trait = Trait(11);
    pub const MOON: Trait = Trait(12);
    pub const LIGHT: Trait = Trait(13);
    pub const HEAVY: Trait = Trait(14);
    pub const VENOM: Trait = Trait(15);
    pub const SHADE: Trait = Trait(16);
    pub const WINTER: Trait = Trait(17);
    pub const CINDER: Trait = Trait(18);
    #[inline]
    pub fn st() -> &'static TraitStatics { TRAIT_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static TraitStatics) { st.all.make(19, Trait); }
    pub fn construct(self) {}
}

/// Head: item, name in the weapon's name, tier for mining, dig speed, damage, uses, colour, surface, swing speed, damage against each Body, trait, strength,
/// weakness.
#[derive(Default)]
#[repr(C)]
pub struct Head {
    pub item: i32,
    pub name: Str,
    pub tier: i32,
    pub speed: f64,
    pub damage: f64,
    pub uses: i32,
    pub color: i32,
    pub mat: i32,
    pub swing: f64,
    pub vs: Arr<f64>,
    pub trait_: Trait,
    pub good: Str,
    pub bad: Str,
}
impl rt::Obj for Head {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 310, name: "hp.Materials$Head", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) {
        rt::cycles::see(&self.vs, to);
        rt::cycles::see(&self.trait_, to);
    }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.item, &o.item) && rt::Key::same(&self.name, &o.name) && rt::Key::same(&self.tier, &o.tier) && rt::Key::same(&self.speed,
            &o.speed) && rt::Key::same(&self.damage, &o.damage) && rt::Key::same(&self.uses, &o.uses) && rt::Key::same(&self.color, &o.color)
            && rt::Key::same(&self.mat, &o.mat) && rt::Key::same(&self.swing, &o.swing) && rt::Key::same(&self.vs, &o.vs) && rt::Key::same(&self.trait_,
            &o.trait_) && rt::Key::same(&self.good, &o.good) && rt::Key::same(&self.bad, &o.bad))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.item)), rt::Key::hash(&self.name)), rt::Key::hash(&self.tier)), rt::Key::hash(&self.speed)), rt::Key::hash(&self.damage)), rt::Key::hash(&self.uses)), rt::Key::hash(&self.color)), rt::Key::hash(&self.mat)), rt::Key::hash(&self.swing)), rt::Key::hash(&self.vs)), rt::Key::hash(&self.trait_)), rt::Key::hash(&self.good)), rt::Key::hash(&self.bad)))
    }
}
#[allow(dead_code)]
impl Head {
    pub fn new(item: i32, name: &Str, tier: i32, speed: f64, damage: f64, uses: i32, color: i32, mat: i32, swing: f64, vs: &Arr<f64>, trait_: Trait,
        good: &Str, bad: &Str) -> Ref<Head> {
        Ref::new(Head {
            item, name: name.clone(), tier, speed, damage, uses, color, mat, swing, vs: vs.clone(), trait_, good: good.clone(), bad: bad.clone()
        })
    }
}

#[derive(Default)]
#[repr(C)]
pub struct Handle {
    pub item: i32,
    pub name: Str,
    pub speed: f64,
    pub damage: f64,
    pub uses: f64,
    pub color: i32,
    pub mat: i32,
    pub push: f64,
    pub trait_: Trait,
    pub good: Str,
    pub bad: Str,
}
impl rt::Obj for Handle {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 311, name: "hp.Materials$Handle", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.trait_, to); }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.item, &o.item) && rt::Key::same(&self.name, &o.name) && rt::Key::same(&self.speed, &o.speed) && rt::Key::same(&self.damage,
            &o.damage) && rt::Key::same(&self.uses, &o.uses) && rt::Key::same(&self.color, &o.color) && rt::Key::same(&self.mat, &o.mat)
            && rt::Key::same(&self.push, &o.push) && rt::Key::same(&self.trait_, &o.trait_) && rt::Key::same(&self.good, &o.good) && rt::Key::same(&self.bad,
            &o.bad))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0,
            rt::Key::hash(&self.item)), rt::Key::hash(&self.name)), rt::Key::hash(&self.speed)), rt::Key::hash(&self.damage)), rt::Key::hash(&self.uses)),
            rt::Key::hash(&self.color)), rt::Key::hash(&self.mat)), rt::Key::hash(&self.push)), rt::Key::hash(&self.trait_)), rt::Key::hash(&self.good)),
            rt::Key::hash(&self.bad)))
    }
}
#[allow(dead_code)]
impl Handle {
    pub fn new(item: i32, name: &Str, speed: f64, damage: f64, uses: f64, color: i32, mat: i32, push: f64, trait_: Trait, good: &Str,
        bad: &Str) -> Ref<Handle> {
        Ref::new(Handle {
            item, name: name.clone(), speed, damage, uses, color, mat, push, trait_, good: good.clone(), bad: bad.clone()
        })
    }
}

/// As armor: damage kept out by a full suit, weight (slows and tires), and how much of each kind of harm gets through (cut, crush, stab, fire, frost).
#[derive(Default)]
#[repr(C)]
pub struct Guard {
    pub item: i32,
    pub name: Str,
    pub color: i32,
    pub mat: i32,
    pub armor: f64,
    pub weight: f64,
    pub lets: Arr<f64>,
    pub good: Str,
    pub bad: Str,
}
impl rt::Obj for Guard {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 312, name: "hp.Materials$Guard", above: &[] };
    fn trace_(&self, to: &mut rt::cycles::Trace) { rt::cycles::see(&self.lets, to); }
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.item, &o.item) && rt::Key::same(&self.name, &o.name) && rt::Key::same(&self.color, &o.color) && rt::Key::same(&self.mat,
            &o.mat) && rt::Key::same(&self.armor, &o.armor) && rt::Key::same(&self.weight, &o.weight) && rt::Key::same(&self.lets, &o.lets)
            && rt::Key::same(&self.good, &o.good) && rt::Key::same(&self.bad, &o.bad))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(rt::key::mix(0,
            rt::Key::hash(&self.item)), rt::Key::hash(&self.name)), rt::Key::hash(&self.color)), rt::Key::hash(&self.mat)), rt::Key::hash(&self.armor)),
            rt::Key::hash(&self.weight)), rt::Key::hash(&self.lets)), rt::Key::hash(&self.good)), rt::Key::hash(&self.bad)))
    }
}
#[allow(dead_code)]
impl Guard {
    pub fn new(item: i32, name: &Str, color: i32, mat: i32, armor: f64, weight: f64, lets: &Arr<f64>, good: &Str, bad: &Str) -> Ref<Guard> {
        Ref::new(Guard {
            item, name: name.clone(), color, mat, armor, weight, lets: lets.clone(), good: good.clone(), bad: bad.clone()
        })
    }
}

/// Where a material comes from: item, what it is, where to look, and the tool that gets it.
#[derive(Default)]
#[repr(C)]
pub struct Source {
    pub item: i32,
    pub where_: Str,
    pub how: Str,
}
impl rt::Obj for Source {
    const CLASS: rt::shared::Class = rt::shared::Class { id: 313, name: "hp.Materials$Source", above: &[] };
    fn same_(&self, o: &Self) -> Option<bool> {
        Some(rt::Key::same(&self.item, &o.item) && rt::Key::same(&self.where_, &o.where_) && rt::Key::same(&self.how, &o.how))
    }
    fn hash_(&self) -> Option<i32> {
        Some(rt::key::mix(rt::key::mix(rt::key::mix(0, rt::Key::hash(&self.item)), rt::Key::hash(&self.where_)), rt::Key::hash(&self.how)))
    }
}
#[allow(dead_code)]
impl Source {
    pub fn new(item: i32, where_: &Str, how: &Str) -> Ref<Source> { Ref::new(Source { item, where_: where_.clone(), how: how.clone() }) }
}

