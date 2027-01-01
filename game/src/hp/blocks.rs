#[allow(unused_imports)]
use crate::prelude::*;

/// Block ids, texture layers, shapes and per-block properties.
/// A voxel is a short: id | shape << 8 | PLACED. Natural ground (ids 1-29) has a density value next to it. The world shows it as
/// full blocks (CUBIC) or as a smooth surface; the same material with the PLACED bit set is always a crisp building block.
pub struct Blocks;
/// What all of `Blocks` share.
#[derive(Default)]
pub struct BlocksStatics {
    // Its materials as items and in the tables below.
    /// How a library material lets light through: 0 not at all, else one of the kinds below. Only how it looks: what it is to walk on and to break stays with
    /// KIND, SOLID and the item.
    pub SEE: Fin<Arr<i8>>,
    /// Share of light its body holds back, and the colour it gives to the rest.
    pub BODY: Fin<Arr<f32>>,
    pub TINT: Fin<Arr<i32>>,
    /// Comes as panes where others have stairs.
    pub PANE: Fin<Arr<bool>>,
    pub KIND: Fin<Arr<i8>>,
    pub SOLID: Fin<Arr<bool>>,
    // collides
    pub OPQ: Fin<Arr<bool>>,
    // full cube hides neighbours and blocks light
    pub ATT: Fin<Arr<i8>>,
    pub EMW: Fin<Arr<i8>>,
    pub EMC: Fin<Arr<i8>>,
    pub FACE: Fin<Arr<Arr<i32>>>,
    // {top, side, bottom, rgb tint}
    pub MAT: Fin<Arr<Arr<i32>>>,
    // average colour, used by far terrain, the map and particles
    pub CRYSTAL: Fin<Arr<Arr<f32>>>,
    // crystal rgb + glow
    pub LEAFC: Fin<Arr<i32>>,
    pub GLOW: Fin<Arr<f32>>,
    /// Property tables indexed by the whole voxel (& 0xffff), for the hot meshing loops.
    pub LOP: Fin<Arr<bool>>,
    pub FOP: Fin<Arr<bool>>,
    pub KV: Fin<Arr<i8>>,
    /// Is natural ground made of blocks? Otherwise it is one smooth surface. Change it with look().
    pub CUBIC: Var<bool>,
    pub solid: Vol<Arr<i8>>,
    pub full: Vol<Arr<i8>>,
    /// Smooth ground surface weights: grass, rock, soft (sand, snow, soil), bark.
    pub SURF: Fin<Arr<Arr<f32>>>,
    pub FULL: Fin<Arr<Arr<f32>>>,
    pub NONE: Fin<Arr<Arr<f32>>>,
    pub SHAPES: Fin<Arr<Arr<Arr<f32>>>>,
    // door meta: bits 0-1 side it sits on (0:-x 1:+x 2:-z 3:+z), bit 2 open, bit 3 upper half
    pub DOORB: Fin<Arr<Arr<Arr<f32>>>>,
    pub TRUNKB: Fin<Arr<Arr<f32>>>,
    pub BEDB: Fin<Arr<Arr<f32>>>,
    pub CHESTB: Fin<Arr<Arr<f32>>>,
}
static BLOCKS_STATICS: rt::shared::Statics<BlocksStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Blocks {
    pub const CS: i32 = 32;
    pub const HB: i32 = 9;
    pub const H: i32 = 1_i32 << Blocks::HB;
    pub const SEA: i32 = 114;
    pub const VOX: i32 = Blocks::CS * Blocks::CS * Blocks::H;
    // Bits of the height: 1 << HB is H.
    // terrain
    pub const MOWN: i32 = 1 | 127_i32 << 8;
    pub const AIR: i32 = 0;
    pub const GRASS: i32 = 1;
    pub const DIRT: i32 = 2;
    pub const STONE: i32 = 3;
    pub const SAND: i32 = 4;
    pub const SNOW: i32 = 5;
    pub const REDROCK: i32 = 6;
    pub const CLAY: i32 = 7;
    pub const SLATE: i32 = 8;
    pub const MOSS: i32 = 9;
    pub const ICE: i32 = 10;
    pub const SKYSTONE: i32 = 11;
    pub const COAL: i32 = 12;
    pub const COPPER: i32 = 13;
    pub const IRON: i32 = 14;
    pub const GOLD: i32 = 15;
    pub const RUBY: i32 = 16;
    pub const SAPPHIRE: i32 = 17;
    pub const DIAMOND: i32 = 18;
    pub const LUMINITE: i32 = 19;
    pub const AMBER: i32 = 20;
    pub const BEDROCK: i32 = 21;
    pub const CRYSTAL_CYAN: i32 = 22;
    pub const CRYSTAL_PINK: i32 = 23;
    pub const ANCIENTWOOD: i32 = 24;
    pub const CAPFLESH: i32 = 25;
    pub const STEMFLESH: i32 = 26;
    pub const PATH: i32 = 27;
    pub const TILTH: i32 = 28;
    pub const COMB: i32 = 29;
    pub const WATER: i32 = 30;
    pub const LAVA: i32 = 31;
    pub const T_OAK: i32 = 32;
    pub const T_BIRCH: i32 = 33;
    pub const T_PINE: i32 = 34;
    pub const T_PALM: i32 = 35;
    pub const T_CHERRY: i32 = 36;
    pub const T_JUNGLE: i32 = 37;
    pub const CACTUS: i32 = 38;
    pub const HOARD: i32 = 39;
    pub const L_OAK: i32 = 40;
    pub const L_BIRCH: i32 = 41;
    pub const L_PINE: i32 = 42;
    pub const L_AUTUMN: i32 = 43;
    pub const L_CHERRY: i32 = 44;
    pub const L_JUNGLE: i32 = 45;
    pub const L_ACACIA: i32 = 46;
    pub const L_ANCIENT: i32 = 47;
    pub const L_WILLOW: i32 = 48;
    pub const L_ELDER: i32 = 49;
    pub const TALLGRASS: i32 = 50;
    pub const FL_RED: i32 = 51;
    pub const FL_YELLOW: i32 = 52;
    pub const FL_BLUE: i32 = 53;
    pub const FL_WHITE: i32 = 54;
    pub const MUSHROOM: i32 = 55;
    pub const GLOWCAP: i32 = 56;
    pub const BERRY: i32 = 57;
    pub const REED: i32 = 58;
    pub const FERN: i32 = 59;
    pub const DEADBUSH: i32 = 60;
    pub const PALMTOP: i32 = 61;
    pub const STALAG: i32 = 62;
    pub const STALAC: i32 = 63;
    pub const SAPLING: i32 = 64;
    pub const LILY: i32 = 65;
    pub const BIGGLOW: i32 = 66;
    pub const GLOWFRUIT: i32 = 67;
    pub const MOONBLOOM: i32 = 68;
    pub const HEATHER: i32 = 69;
    pub const TORCH: i32 = 75;
    pub const LANTERN: i32 = 76;
    pub const DOOR: i32 = 77;
    pub const LADDER: i32 = 78;
    pub const P_OAK: i32 = 80;
    pub const P_BIRCH: i32 = 81;
    pub const P_PINE: i32 = 82;
    pub const P_PALM: i32 = 83;
    pub const P_CHERRY: i32 = 84;
    pub const LOG_OAK: i32 = 85;
    pub const LOG_BIRCH: i32 = 86;
    pub const LOG_PINE: i32 = 87;
    pub const LOG_PALM: i32 = 88;
    pub const LOG_CHERRY: i32 = 89;
    pub const BR_STONE: i32 = 90;
    pub const BR_CLAY: i32 = 91;
    pub const BR_SAND: i32 = 92;
    pub const BR_MOSSY: i32 = 93;
    pub const BR_SLATE: i32 = 94;
    pub const MARBLE: i32 = 95;
    pub const RUNESTONE: i32 = 96;
    pub const PLASTER: i32 = 97;
    pub const TIMBER: i32 = 98;
    pub const GLASS: i32 = 99;
    pub const ROOF_RED: i32 = 100;
    pub const ROOF_BLUE: i32 = 101;
    pub const ROOF_TEAL: i32 = 102;
    pub const THATCH: i32 = 103;
    pub const WOOL: i32 = 104;
    pub const WOOL_RED: i32 = 105;
    pub const WOOL_BLUE: i32 = 106;
    pub const WOOL_GOLD: i32 = 107;
    pub const BENCH: i32 = 108;
    pub const FURNACE: i32 = 109;
    pub const CHEST: i32 = 110;
    pub const BED: i32 = 111;
    pub const LAMP: i32 = 112;
    pub const SHELF: i32 = 113;
    pub const M_IRON: i32 = 114;
    pub const M_GOLD: i32 = 115;
    pub const M_DIAMOND: i32 = 116;
    pub const M_COPPER: i32 = 117;
    pub const COBBLE: i32 = 118;
    pub const OBSIDIAN: i32 = 119;
    pub const NIGHTGLASS: i32 = 120;
    pub const EMBERITE: i32 = 121;
    pub const FROSTSTEEL: i32 = 122;
    pub const MOONSILVER: i32 = 123;
    pub const SKYSILVER: i32 = 124;
    pub const STARMETAL: i32 = 125;
    pub const PESO_ORE: i32 = 126;
    pub const PESO_DEEP: i32 = 127;
    // Trodden earth of village roads.
    // Ploughed field.
    // Wax of the great hives.
    // natural trunks (chopping one fells the tree)
    // Coins, cups and stones a dragon sleeps on. Smooth ground, although it stands among the trunks.
    // building materials
    // rare ores
    // money grows in the rock: green gems near the surface, purple ones in the deep
    // texture array layers, painted by Textures.java
    pub const X_NONE: i32 = 0;
    pub const X_DIRT: i32 = 1;
    pub const X_STONE: i32 = 2;
    pub const X_SAND: i32 = 3;
    pub const X_SNOW: i32 = 4;
    pub const X_REDROCK: i32 = 5;
    pub const X_CLAY: i32 = 6;
    pub const X_SLATE: i32 = 7;
    pub const X_MOSS: i32 = 8;
    pub const X_ICE: i32 = 9;
    pub const X_SKYSTONE: i32 = 10;
    pub const X_TURF_TOP: i32 = 11;
    pub const X_TURF_SIDE: i32 = 12;
    pub const X_SNOW_SIDE: i32 = 13;
    pub const X_BEDROCK: i32 = 14;
    pub const X_CRYSTAL: i32 = 15;
    pub const X_ORE: i32 = 16;
    pub const X_LEAFCUBE: i32 = 17;
    pub const X_BARK_OAK: i32 = 18;
    pub const X_BARK_BIRCH: i32 = 19;
    pub const X_BARK_PINE: i32 = 20;
    pub const X_BARK_PALM: i32 = 21;
    pub const X_BARK_CHERRY: i32 = 22;
    pub const X_BARK_ANCIENT: i32 = 23;
    pub const X_LOGTOP: i32 = 24;
    pub const X_CACTUS: i32 = 25;
    pub const X_P_OAK: i32 = 26;
    pub const X_P_BIRCH: i32 = 27;
    pub const X_P_PINE: i32 = 28;
    pub const X_P_PALM: i32 = 29;
    pub const X_P_CHERRY: i32 = 30;
    pub const X_BR_STONE: i32 = 31;
    pub const X_BR_CLAY: i32 = 32;
    pub const X_BR_SAND: i32 = 33;
    pub const X_BR_MOSSY: i32 = 34;
    pub const X_BR_SLATE: i32 = 35;
    pub const X_MARBLE: i32 = 36;
    pub const X_RUNE: i32 = 37;
    pub const X_PLASTER: i32 = 38;
    pub const X_TIMBER: i32 = 39;
    pub const X_ROOF: i32 = 40;
    pub const X_THATCH: i32 = 41;
    pub const X_WOOL: i32 = 42;
    pub const X_BENCH_TOP: i32 = 43;
    pub const X_BENCH_SIDE: i32 = 44;
    pub const X_FURN_FRONT: i32 = 45;
    pub const X_FURN_SIDE: i32 = 46;
    pub const X_CHEST_SIDE: i32 = 47;
    pub const X_CHEST_TOP: i32 = 48;
    pub const X_BED_TOP: i32 = 49;
    pub const X_BED_SIDE: i32 = 50;
    pub const X_LAMP: i32 = 51;
    pub const X_SHELF: i32 = 52;
    pub const X_METAL: i32 = 53;
    pub const X_COBBLE: i32 = 54;
    pub const X_MOSS_SIDE: i32 = 55;
    pub const X_COMB: i32 = 56;
    pub const X_COINS: i32 = 57;
    pub const X_GLASS: i32 = 60;
    pub const X_LEAF: i32 = 61;
    pub const X_NEEDLE: i32 = 62;
    pub const X_BLOSSOM: i32 = 63;
    pub const X_TALLGRASS: i32 = 64;
    pub const X_FL_RED: i32 = 65;
    pub const X_FL_YELLOW: i32 = 66;
    pub const X_FL_BLUE: i32 = 67;
    pub const X_FL_WHITE: i32 = 68;
    pub const X_REED: i32 = 69;
    pub const X_FERN: i32 = 70;
    pub const X_DEADBUSH: i32 = 71;
    pub const X_FROND: i32 = 72;
    pub const X_SAPLING: i32 = 73;
    pub const X_LILY: i32 = 74;
    pub const X_DOOR_LO: i32 = 75;
    pub const X_DOOR_HI: i32 = 76;
    pub const X_LADDER: i32 = 77;
    pub const X_MOONBLOOM: i32 = 78;
    pub const X_HEATHER: i32 = 79;
    pub const X_LEAFB: i32 = 80;
    pub const X_NEEDLEB: i32 = 81;
    pub const X_BLOSSOMB: i32 = 82;
    pub const X_PATH: i32 = 83;
    pub const X_TILTH: i32 = 84;
    pub const X_CAP: i32 = 85;
    pub const X_STEM: i32 = 86;
    pub const X_DEEPORE: i32 = 87;
    pub const LAYERS: i32 = 88;
    // cut-out layers (alpha = opacity)
    // Foliage that fills a whole block, with gaps to see through.
    // Trodden road, ploughed field, the cap and the stem of giant mushrooms, dark rock around rare ores.
    // shapes (high byte of the voxel)
    pub const S_CUBE: i32 = 0;
    pub const S_SLAB: i32 = 1;
    pub const S_SLAB_TOP: i32 = 2;
    pub const S_STAIR: i32 = 3;
    pub const S_SLOPE: i32 = 7;
    pub const S_PILLAR: i32 = 11;
    pub const S_PANEL_X: i32 = 12;
    pub const S_PANEL_Z: i32 = 13;
    pub const S_FENCE: i32 = 14;
    pub const S_STAIR_TOP: i32 = 15;
    pub const S_CORNER: i32 = 19;
    pub const S_VALLEY: i32 = 23;
    pub const S_SLOPE_TOP: i32 = 27;
    pub const S_SIDE: i32 = 31;
    pub const S_LEDGE: i32 = 35;
    pub const S_LEDGE_TOP: i32 = 39;
    pub const S_BOARD: i32 = 43;
    pub const S_RAMP: i32 = 47;
    pub const S_RAMP_HIGH: i32 = 51;
    pub const S_ARCH: i32 = 55;
    pub const S_OUTER: i32 = 59;
    pub const S_OUTER_TOP: i32 = 63;
    pub const S_INNER: i32 = 67;
    pub const S_INNER_TOP: i32 = 71;
    pub const S_QUARTER: i32 = 75;
    pub const S_BIT: i32 = 79;
    pub const S_BIT_TOP: i32 = 83;
    pub const S_WEDGE: i32 = 87;
    pub const S_BOARD_FLOOR: i32 = 91;
    pub const S_BOARD_TOP: i32 = 92;
    pub const S_POLE: i32 = 93;
    pub const S_ROUND: i32 = 96;
    pub const S_FRAME: i32 = 99;
    pub const S_LATTICE: i32 = 101;
    pub const S_LOW: i32 = 103;
    pub const S_POINT: i32 = 105;
    pub const S_DOME: i32 = 106;
    pub const S_BALL: i32 = 107;
    pub const S_END: i32 = 108;
    pub const S_COUNT: i32 = 27;
    // +x -x +z -z: direction of the tall side
    // Hips of a roof: high at one corner (+x+z, -x+z, -x-z, +x-z).
    // Valleys of a roof: low at the corner opposite to that one.
    // More shapes, see Shapes. Families of four: tall or solid side +x -x +z -z.
    // In a corner: +x+z, -x+z, -x-z, +x-z.
    // Upright, along x, along z.
    // Across x, across z.
    // the material library: three block numbers, bits 8 to 14 say which material, the highest bit which of two forms
    pub const LIB: i32 = 79;
    pub const LIB_X: i32 = 252;
    pub const LIB_Z: i32 = 253;
    pub const LIB0: i32 = 512;
    pub const LIBS: i32 = 128;
    pub const IDS: i32 = Blocks::LIB0 + Blocks::LIBS;
    pub const CLEAR: i32 = 1;
    pub const STAINED: i32 = 2;
    pub const FROSTED: i32 = 3;
    pub const FROZEN: i32 = 4;
    pub const JEWEL: i32 = 5;
    pub const GRATE: i32 = 6;
    pub const WINDOW: i32 = 7;
    // kinds
    pub const PLACED: i32 = 0x8000;
    pub const K_AIR: i8 = 0;
    pub const K_SMOOTH: i8 = 1;
    pub const K_FLUID: i8 = 2;
    pub const K_TRUNK: i8 = 3;
    pub const K_LEAF: i8 = 4;
    pub const K_PLANT: i8 = 5;
    pub const K_CUBE: i8 = 6;
    pub const K_FIX: i8 = 7;
    #[inline]
    pub fn st() -> &'static BlocksStatics { BLOCKS_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static BlocksStatics) {
        Fin::init(&st.SEE, Arr::<i8>::new(Blocks::LIBS));
        Fin::init(&st.BODY, Arr::<f32>::new(Blocks::LIBS));
        Fin::init(&st.TINT, Arr::<i32>::new(Blocks::LIBS));
        Fin::init(&st.PANE, Arr::<bool>::new(Blocks::LIBS));
        Fin::init(&st.KIND, Arr::<i8>::new(Blocks::IDS));
        Fin::init(&st.SOLID, Arr::<bool>::new(Blocks::IDS));
        Fin::init(&st.OPQ, Arr::<bool>::new(Blocks::IDS));
        Fin::init(&st.ATT, Arr::<i8>::new(Blocks::IDS));
        Fin::init(&st.EMW, Arr::<i8>::new(Blocks::IDS));
        Fin::init(&st.EMC, Arr::<i8>::new(Blocks::IDS));
        Fin::init(&st.FACE, Arr::<Arr<i32>>::new(Blocks::IDS));
        Fin::init(&st.MAT, Arr::<Arr<i32>>::new(Blocks::IDS));
        Fin::init(&st.CRYSTAL, Arr::<Arr<f32>>::new(Blocks::IDS));
        Fin::init(&st.LEAFC, Arr::<i32>::new(256));
        Fin::init(&st.GLOW, Arr::<f32>::new(Blocks::IDS));
        {
            Blocks::range(1, 29, Blocks::K_SMOOTH as i32, true, true);
            Blocks::range(30, 31, Blocks::K_FLUID as i32, false, false);
            Blocks::st().ATT.set(Blocks::WATER, 1);
            Blocks::range(32, 38, Blocks::K_TRUNK as i32, true, false);
            Blocks::range(Blocks::HOARD, Blocks::HOARD, Blocks::K_SMOOTH as i32, true, true);
            Blocks::range(40, 49, Blocks::K_LEAF as i32, false, false);
            for i in 40..50 { Blocks::st().ATT.set(i, 1); }
            Blocks::range(50, 74, Blocks::K_PLANT as i32, false, false);
            Blocks::range(75, 76, Blocks::K_FIX as i32, false, false);
            Blocks::range(77, 78, Blocks::K_FIX as i32, true, false);
            Blocks::st().SOLID.set(Blocks::LADDER, false);
            Blocks::range(80, 119, Blocks::K_CUBE as i32, true, true);
            Blocks::range(Blocks::NIGHTGLASS, Blocks::PESO_DEEP, Blocks::K_SMOOTH as i32, true, true);
            Blocks::range(Blocks::LIB, Blocks::LIB, Blocks::K_CUBE as i32, true, true);
            Blocks::range(Blocks::LIB_X, Blocks::LIB_Z, Blocks::K_CUBE as i32, true, true);
            Blocks::range(Blocks::LIB0, Blocks::IDS - 1, Blocks::K_CUBE as i32, true, true);
            Blocks::st().OPQ.set(Blocks::GLASS, Blocks::st().OPQ.put(Blocks::BENCH, Blocks::st().OPQ.put(Blocks::BED, Blocks::st().OPQ.put(Blocks::CHEST,
                false))));
            Blocks::range(Props::FIRST, Props::LAST, Blocks::K_FIX as i32, true, false);
            Blocks::range(Props::WHEAT, Props::CROPS, Blocks::K_PLANT as i32, false, false);
            for i in Props::FIRST..=Props::LAST { Blocks::face(i, Blocks::X_P_OAK, 0x9a7048); }
            for i in arr![Props::ANVIL, Props::CAULDRON, Props::LAMPPOST, Props::BRAZIER, Props::CHAIN, Props::BARS, Props::SPIKES].iter() { Blocks::face(i,
                Blocks::X_METAL, 0x6a6e7c); }
            for i in arr![Props::ALTAR, Props::COFFIN, Props::STATUE, Props::THRONE].iter() { Blocks::face(i, Blocks::X_MARBLE, 0xb8b4bc); }
            Blocks::range(Props::FIRST2, Props::LAST2, Blocks::K_FIX as i32, true, false);
            for i in Props::FIRST2..=Props::LAST2 {
                Blocks::face(i, Blocks::X_P_OAK, if i == Props::IVY { 0x5a9c46 } else if i == Props::REEDWALL { 0xd8b45c } else { 0x7a5a40 });
            }
            Blocks::st().EMW.set(Props::WALL_LAMP, 14);
            for h in Home::st().ALL.look() {
                Blocks::range(h.id, h.id, Blocks::K_FIX as i32, true, false);
                Blocks::face(h.id, Blocks::X_P_OAK, if h.vale { 0xa87c4c } else { 0x5a4a4a });
                Blocks::st().EMW.set(h.id, h.light as i8);
            }
            Blocks::face_6(Blocks::PATH, Blocks::X_PATH, Blocks::X_DIRT, Blocks::X_DIRT, 0xffffff, 0xb89a72);
            Blocks::face_6(Blocks::TILTH, Blocks::X_TILTH, Blocks::X_DIRT, Blocks::X_DIRT, 0xffffff, 0x6e4c34);
            for i in arr![Den::PLAIN, Den::BRIGHT, Den::CLOTH, Den::MORE].iter() {
                Blocks::range(i, i, Blocks::K_FIX as i32, true, false);
                Blocks::face(i, Blocks::X_P_OAK, if i == Den::CLOTH { 0x8a5a3a } else { 0x4a4a54 });
            }
            Blocks::st().EMW.set(Den::BRIGHT, 12);
            Blocks::st().EMW.set(Props::LAMPPOST, 15);
            Blocks::st().EMW.set(Props::BRAZIER, 15);
            Blocks::st().EMW.set(Props::CANDLES, 13);
            Blocks::st().EMW.set(Props::CAULDRON, 6);
            Blocks::st().EMC.set(Props::ALTAR, 11);
            Blocks::st().EMW.set(Blocks::LAVA, 14);
            Blocks::st().EMW.set(Blocks::TORCH, 14);
            Blocks::st().EMW.set(Blocks::LANTERN, 15);
            Blocks::st().EMW.set(Blocks::AMBER, 5);
            Blocks::st().EMW.set(Blocks::RUBY, 4);
            Blocks::st().EMW.set(Blocks::GLOWFRUIT, 13);
            Blocks::st().EMC.set(Blocks::LUMINITE, 9);
            Blocks::st().EMC.set(Blocks::GLOWCAP, 8);
            Blocks::st().EMC.set(Blocks::BIGGLOW, 13);
            Blocks::st().EMC.set(Blocks::LAMP, 15);
            Blocks::st().EMC.set(Blocks::DIAMOND, 4);
            Blocks::st().EMC.set(Blocks::SAPPHIRE, 4);
            Blocks::st().EMC.set(Blocks::RUNESTONE, 9);
            Blocks::st().EMC.set(Blocks::CRYSTAL_CYAN, 11);
            Blocks::st().EMC.set(Blocks::CRYSTAL_PINK, 11);
            Blocks::st().EMC.set(Blocks::MOONBLOOM, 7);
            Blocks::st().GLOW.set(Blocks::LAMP, 1.);
            Blocks::st().GLOW.set(Blocks::RUNESTONE, 0.5);
            Blocks::st().GLOW.set(Blocks::CRYSTAL_CYAN, 0.45);
            Blocks::st().GLOW.set(Blocks::CRYSTAL_PINK, 0.45);
            Blocks::face_6(Blocks::GRASS, Blocks::X_TURF_TOP, Blocks::X_TURF_SIDE, Blocks::X_DIRT, 0xffffff, 0x6fa03e);
            Blocks::face(Blocks::DIRT, Blocks::X_DIRT, 0x8e6644);
            Blocks::face(Blocks::STONE, Blocks::X_STONE, 0x9a968e);
            Blocks::face(Blocks::SAND, Blocks::X_SAND, 0xecd096);
            Blocks::face_6(Blocks::SNOW, Blocks::X_SNOW, Blocks::X_SNOW_SIDE, Blocks::X_DIRT, 0xffffff, 0xecf3fc);
            Blocks::face(Blocks::REDROCK, Blocks::X_REDROCK, 0xcc764c);
            Blocks::face(Blocks::CLAY, Blocks::X_CLAY, 0xb29e92);
            Blocks::face(Blocks::SLATE, Blocks::X_SLATE, 0x5e6377);
            Blocks::face_6(Blocks::MOSS, Blocks::X_MOSS, Blocks::X_MOSS_SIDE, Blocks::X_STONE, 0xffffff, 0x628a48);
            Blocks::face(Blocks::ICE, Blocks::X_ICE, 0xb2def0);
            Blocks::face(Blocks::SKYSTONE, Blocks::X_SKYSTONE, 0xd8cfae);
            waterbeds::blocks();
            Blocks::face(Blocks::BEDROCK, Blocks::X_BEDROCK, 0x302e3a);
            let ores: Arr<i32> = arr![Blocks::COAL, Blocks::COPPER, Blocks::IRON, Blocks::GOLD, Blocks::RUBY, Blocks::SAPPHIRE, Blocks::DIAMOND,
                Blocks::LUMINITE, Blocks::AMBER, Blocks::FROSTSTEEL, Blocks::MOONSILVER, Blocks::SKYSILVER, Blocks::PESO_ORE];
            for o in ores.iter() { Blocks::face(o, Blocks::X_ORE, 0x8f8b86); }
            Blocks::face_6(Blocks::NIGHTGLASS, Blocks::X_DEEPORE, Blocks::X_DEEPORE, Blocks::X_DEEPORE, 0x8c7cb0, 0x3a3548);
            Blocks::face_6(Blocks::EMBERITE, Blocks::X_DEEPORE, Blocks::X_DEEPORE, Blocks::X_DEEPORE, 0xe89478, 0x5a4640);
            Blocks::face_6(Blocks::STARMETAL, Blocks::X_DEEPORE, Blocks::X_DEEPORE, Blocks::X_DEEPORE, 0xb8b4e0, 0x55506a);
            Blocks::face(Blocks::PESO_DEEP, Blocks::X_DEEPORE, 0x58526a);
            Blocks::face(Blocks::COMB, Blocks::X_COMB, 0xd99a3a);
            Blocks::face(Blocks::HOARD, Blocks::X_COINS, 0xf0c048);
            Blocks::st().EMW.set(Blocks::COMB, 7);
            Blocks::st().EMW.set(Blocks::HOARD, 3);
            Blocks::face_6(Blocks::CRYSTAL_CYAN, Blocks::X_CRYSTAL, Blocks::X_CRYSTAL, Blocks::X_CRYSTAL, 0x7af4ff, 0x7af4ff);
            Blocks::face_6(Blocks::CRYSTAL_PINK, Blocks::X_CRYSTAL, Blocks::X_CRYSTAL, Blocks::X_CRYSTAL, 0xf49aff, 0xf49aff);
            let tr: Arr<i32> = arr![Blocks::X_BARK_OAK, Blocks::X_BARK_BIRCH, Blocks::X_BARK_PINE, Blocks::X_BARK_PALM, Blocks::X_BARK_CHERRY,
                Blocks::X_BARK_OAK, Blocks::X_CACTUS];
            let tc: Arr<i32> = arr![0x7a5638, 0xe4ddcc, 0x6a4a36, 0xa8845a, 0x5e4048, 0x7a5638, 0x5a9a48];
            Blocks::face_6(Blocks::ANCIENTWOOD, Blocks::X_LOGTOP, Blocks::X_BARK_ANCIENT, Blocks::X_LOGTOP, 0xffffff, 0x7c6a62);
            Blocks::face(Blocks::CAPFLESH, Blocks::X_CAP, 0xb2486a);
            Blocks::face(Blocks::STEMFLESH, Blocks::X_STEM, 0xdcd0c0);
            Blocks::st().GLOW.set(Blocks::CAPFLESH, 0.10);
            Blocks::st().EMC.set(Blocks::CAPFLESH, 5);
            for i in 0..7 {
                Blocks::face_6(Blocks::T_OAK + i, if i == 6 { Blocks::X_CACTUS } else { Blocks::X_LOGTOP }, tr[i],
                    if i == 6 { Blocks::X_CACTUS } else { Blocks::X_LOGTOP }, 0xffffff, tc[i]);
            }
            let pc: Arr<i32> = arr![0xc29254, 0xe6cf9c, 0x9c6e44, 0xd8a868, 0xdc8f86];
            for i in 0..5 {
                Blocks::face(Blocks::P_OAK + i, Blocks::X_P_OAK + i, pc[i]);
                Blocks::face_6(Blocks::LOG_OAK + i, Blocks::X_LOGTOP, Blocks::X_BARK_OAK + i, Blocks::X_LOGTOP, 0xffffff, tc[i]);
            }
            Blocks::face(Blocks::BR_STONE, Blocks::X_BR_STONE, 0xa29e98);
            Blocks::face(Blocks::BR_CLAY, Blocks::X_BR_CLAY, 0xb8604a);
            Blocks::face(Blocks::BR_SAND, Blocks::X_BR_SAND, 0xe0c088);
            Blocks::face(Blocks::BR_MOSSY, Blocks::X_BR_MOSSY, 0x8a9670);
            Blocks::face(Blocks::BR_SLATE, Blocks::X_BR_SLATE, 0x5c6278);
            Blocks::face(Blocks::MARBLE, Blocks::X_MARBLE, 0xf0ebe0);
            Blocks::face(Blocks::RUNESTONE, Blocks::X_RUNE, 0x6e84a0);
            Blocks::face(Blocks::PLASTER, Blocks::X_PLASTER, 0xf0e2c4);
            Blocks::face_6(Blocks::TIMBER, Blocks::X_P_OAK, Blocks::X_TIMBER, Blocks::X_P_OAK, 0xffffff, 0xd8c29a);
            Blocks::face(Blocks::GLASS, Blocks::X_GLASS, 0xcfeaf4);
            Blocks::face_6(Blocks::ROOF_RED, Blocks::X_ROOF, Blocks::X_ROOF, Blocks::X_P_OAK, 0xd8604c, 0xc8584a);
            Blocks::face_6(Blocks::ROOF_BLUE, Blocks::X_ROOF, Blocks::X_ROOF, Blocks::X_P_OAK, 0x4f7fd0, 0x4a74bc);
            Blocks::face_6(Blocks::ROOF_TEAL, Blocks::X_ROOF, Blocks::X_ROOF, Blocks::X_P_OAK, 0x3fae9c, 0x3a9c8c);
            Blocks::face(Blocks::THATCH, Blocks::X_THATCH, 0xd8b45c);
            Blocks::face_6(Blocks::WOOL, Blocks::X_WOOL, Blocks::X_WOOL, Blocks::X_WOOL, 0xf6f0e2, 0xf0eadc);
            Blocks::face_6(Blocks::WOOL_RED, Blocks::X_WOOL, Blocks::X_WOOL, Blocks::X_WOOL, 0xd6463e, 0xd6463e);
            Blocks::face_6(Blocks::WOOL_BLUE, Blocks::X_WOOL, Blocks::X_WOOL, Blocks::X_WOOL, 0x4076ce, 0x4076ce);
            Blocks::face_6(Blocks::WOOL_GOLD, Blocks::X_WOOL, Blocks::X_WOOL, Blocks::X_WOOL, 0xf0ba46, 0xf0ba46);
            Blocks::face_6(Blocks::BENCH, Blocks::X_BENCH_TOP, Blocks::X_BENCH_SIDE, Blocks::X_P_OAK, 0xffffff, 0xb88850);
            Blocks::face_6(Blocks::FURNACE, Blocks::X_FURN_SIDE, Blocks::X_FURN_FRONT, Blocks::X_FURN_SIDE, 0xffffff, 0x8a8680);
            Blocks::face_6(Blocks::CHEST, Blocks::X_CHEST_TOP, Blocks::X_CHEST_SIDE, Blocks::X_CHEST_TOP, 0xffffff, 0xb07838);
            Blocks::face_6(Blocks::BED, Blocks::X_BED_TOP, Blocks::X_BED_SIDE, Blocks::X_P_OAK, 0xffffff, 0xc85a50);
            Blocks::face(Blocks::LAMP, Blocks::X_LAMP, 0x9ef4ee);
            Blocks::face_6(Blocks::SHELF, Blocks::X_P_OAK, Blocks::X_SHELF, Blocks::X_P_OAK, 0xffffff, 0x9a6a44);
            Blocks::face_6(Blocks::M_IRON, Blocks::X_METAL, Blocks::X_METAL, Blocks::X_METAL, 0xd6dae2, 0xd6dae2);
            Blocks::face_6(Blocks::M_GOLD, Blocks::X_METAL, Blocks::X_METAL, Blocks::X_METAL, 0xffd050, 0xffd050);
            Blocks::face_6(Blocks::M_DIAMOND, Blocks::X_METAL, Blocks::X_METAL, Blocks::X_METAL, 0x96f0f6, 0x96f0f6);
            Blocks::face_6(Blocks::M_COPPER, Blocks::X_METAL, Blocks::X_METAL, Blocks::X_METAL, 0xe88a58, 0xe88a58);
            Blocks::face(Blocks::COBBLE, Blocks::X_COBBLE, 0x928e88);
            Blocks::face(Blocks::OBSIDIAN, Blocks::X_SLATE, 0x352942);
            Blocks::st().CRYSTAL.set(Blocks::COAL, arr![44., 42., 52., 0.]);
            Blocks::st().CRYSTAL.set(Blocks::COPPER, arr![240., 128., 70., 0.03]);
            Blocks::st().CRYSTAL.set(Blocks::IRON, arr![232., 206., 180., 0.03]);
            Blocks::st().CRYSTAL.set(Blocks::GOLD, arr![255., 206., 60., 0.12]);
            Blocks::st().CRYSTAL.set(Blocks::RUBY, arr![255., 52., 72., 0.4]);
            Blocks::st().CRYSTAL.set(Blocks::SAPPHIRE, arr![66., 132., 255., 0.4]);
            Blocks::st().CRYSTAL.set(Blocks::DIAMOND, arr![176., 250., 255., 0.45]);
            Blocks::st().CRYSTAL.set(Blocks::LUMINITE, arr![80., 255., 214., 0.85]);
            Blocks::st().CRYSTAL.set(Blocks::AMBER, arr![255., 166., 40., 0.45]);
            Blocks::st().CRYSTAL.set(Blocks::NIGHTGLASS, arr![64., 40., 96., 0.10]);
            Blocks::st().CRYSTAL.set(Blocks::EMBERITE, arr![255., 104., 32., 0.75]);
            Blocks::st().CRYSTAL.set(Blocks::FROSTSTEEL, arr![150., 214., 255., 0.35]);
            Blocks::st().CRYSTAL.set(Blocks::MOONSILVER, arr![206., 184., 255., 0.45]);
            Blocks::st().CRYSTAL.set(Blocks::SKYSILVER, arr![190., 255., 226., 0.35]);
            Blocks::st().CRYSTAL.set(Blocks::STARMETAL, arr![122., 96., 255., 0.60]);
            Blocks::st().CRYSTAL.set(Blocks::PESO_ORE, arr![95., 226., 112., 0.45]);
            Blocks::st().CRYSTAL.set(Blocks::PESO_DEEP, arr![186., 112., 255., 0.70]);
            Blocks::st().EMW.set(Blocks::EMBERITE, 8);
            Blocks::st().EMC.set(Blocks::FROSTSTEEL, 4);
            Blocks::st().EMC.set(Blocks::MOONSILVER, 6);
            Blocks::st().EMC.set(Blocks::SKYSILVER, 5);
            Blocks::st().EMC.set(Blocks::STARMETAL, 7);
            Blocks::st().EMC.set(Blocks::PESO_ORE, 4);
            Blocks::st().EMC.set(Blocks::PESO_DEEP, 7);
            Blocks::st().LEAFC.set(Blocks::L_OAK, 0x5ea23a);
            Blocks::st().LEAFC.set(Blocks::L_BIRCH, 0x93ad50);
            Blocks::st().LEAFC.set(Blocks::L_PINE, 0x357a52);
            Blocks::st().LEAFC.set(Blocks::L_AUTUMN, 0xe87a2c);
            Blocks::st().LEAFC.set(Blocks::L_CHERRY, 0xf8a6c6);
            Blocks::st().LEAFC.set(Blocks::L_JUNGLE, 0x3a9430);
            Blocks::st().LEAFC.set(Blocks::L_ACACIA, 0x90a83e);
            Blocks::st().LEAFC.set(Blocks::L_ANCIENT, 0x3cc0a8);
            Blocks::st().LEAFC.set(Blocks::L_WILLOW, 0x8e9e48);
            Blocks::st().LEAFC.set(Blocks::L_ELDER, 0x47763c);
            for i in 40..50 {
                Blocks::st().MAT.set(i, arr![Blocks::st().LEAFC[i] >> 16 & 255, Blocks::st().LEAFC[i] >> 8 & 255, Blocks::st().LEAFC[i] & 255]);
            }
            Blocks::st().MAT.set(Blocks::WATER, arr![70, 170, 210]);
            Blocks::st().MAT.set(Blocks::LAVA, arr![255, 130, 40]);
        }
        Fin::init(&st.LOP, Arr::<bool>::new(65536));
        Fin::init(&st.FOP, Arr::<bool>::new(65536));
        Fin::init(&st.KV, Arr::<i8>::new(65536));
        {
            for v in 0..65536 {
                let id: i32 = v & 255;
                let s: i32 = if v == Blocks::MOWN { 0 } else { Blocks::shape(v) };
                Blocks::st().LOP.set(v, Blocks::st().OPQ[Blocks::what(v)] && Shapes::st().SHUT[s]);
                Blocks::st().FOP.set(v, Blocks::st().OPQ[Blocks::what(v)] && s == 0);
                Blocks::st().KV.set(v, if Blocks::st().KIND[id] as i32 == Blocks::K_SMOOTH as i32
                    && v & Blocks::PLACED != 0 { Blocks::K_CUBE } else { Blocks::st().KIND[id] });
            }
        }
        Fin::init(&st.SURF, Arr::<Arr<f32>>::new(256));
        {
            let rock: Arr<f32> = arr![0., 1., 0., 0.];
            let soft: Arr<f32> = arr![0., 0., 1., 0.];
            Blocks::st().SURF.fill(rock.clone());
            Blocks::st().SURF.set(Blocks::GRASS, arr![1., 0., 0., 0.]);
            Blocks::st().SURF.set(Blocks::DIRT, arr![0., 0.15, 0.85, 0.]);
            Blocks::st().SURF.set(Blocks::SAND, Blocks::st().SURF.put(Blocks::SNOW, soft.clone()));
            Blocks::st().SURF.set(Blocks::CLAY, arr![0., 0.2, 0.8, 0.]);
            Blocks::st().SURF.set(Blocks::PATH, arr![0., 0.42, 0.58, 0.]);
            Blocks::st().SURF.set(Blocks::TILTH, arr![0., 0.05, 0.95, 0.]);
            Blocks::st().SURF.set(Blocks::COMB, arr![0., 0.3, 0.3, 0.]);
            Blocks::st().SURF.set(Blocks::HOARD, arr![0., 0.6, 0.2, 0.]);
            Blocks::st().SURF.set(Blocks::MOSS, arr![0.6, 0.3, 0.1, 0.]);
            Blocks::st().SURF.set(Blocks::ICE, arr![0., 0.25, 0.3, 0.]);
            Blocks::st().SURF.set(Blocks::ANCIENTWOOD, arr![0., 0., 0., 1.]);
            for i in waterbeds::FIRST..=waterbeds::LAST {
                let kin: Arr<f32> = Blocks::st().SURF[waterbeds::family(i)].clone();
                Blocks::st().SURF.set(i, kin);
            }
            Blocks::st().SURF.set(Blocks::CAPFLESH, Blocks::st().SURF.put(Blocks::STEMFLESH, arr![0., 0.1, 0.5, 0.]));
        }
        Fin::init(&st.FULL, arr![arr![0., 0., 0., 1., 1., 1.]]);
        Fin::init(&st.NONE, Arr::<Arr<f32>>::new(0));
        Fin::init(&st.SHAPES, Arr::<Arr<Arr<f32>>>::new(Blocks::S_COUNT));
        {
            Blocks::st().SHAPES.set(0, Blocks::st().FULL.clone());
            Blocks::st().SHAPES.set(Blocks::S_SLAB, arr![arr![0., 0., 0., 1., 0.5, 1.]]);
            Blocks::st().SHAPES.set(Blocks::S_SLAB_TOP, arr![arr![0., 0.5, 0., 1., 1., 1.]]);
            for d in 0..4 {
                let hi: Arr<f32> = if d == 0 { arr![0.5, 0.5, 0., 1., 1., 1.] } else if d == 1 { arr![0., 0.5, 0., 0.5, 1., 1.] } else if d == 2 { arr![0.,
                    0.5, 0.5, 1., 1., 1.] } else { arr![0., 0.5, 0., 1., 1., 0.5] };
                Blocks::st().SHAPES.set(Blocks::S_STAIR + d, arr![arr![0., 0., 0., 1., 0.5, 1.], hi.clone()]);
                let lo: Arr<f32> = hi.copy();
                lo.set(1, 0.);
                lo.set(4, 0.5);
                Blocks::st().SHAPES.set(Blocks::S_STAIR_TOP + d, arr![arr![0., 0.5, 0., 1., 1., 1.], lo.clone()]);
                let st: Arr<Arr<f32>> = Arr::<Arr<f32>>::new(4);
                // slopes collide as four shallow steps
                for k in 0..4 {
                    let a: f32 = k as f32 * 0.25;
                    let h: f32 = (k + 1) as f32 * 0.25;
                    st.set(k, if d == 0 { arr![a, 0., 0., a + 0.25, h, 1.] } else if d == 1 { arr![0.75 - a, 0., 0., 1. - a, h, 1.] } else if d == 2 { arr![0.,
                        0., a, 1., h, a + 0.25] } else { arr![0., 0., 0.75 - a, 1., h, 1. - a] });
                }
                Blocks::st().SHAPES.set(Blocks::S_SLOPE + d, st.clone());
            }
            for d in 0..4 {
                let px: bool = d == 0 || d == 3;
                let pz: bool = d < 2;
                let c: Arr<Arr<f32>> = Arr::<Arr<f32>>::new(4);
                let w: Arr<Arr<f32>> = Arr::<Arr<f32>>::new(8);
                for k in 0..4 {
                    let a: f32 = k as f32 * 0.25;
                    let h: f32 = a + 0.25;
                    c.set(k, arr![if px { a } else { 0. }, 0., if pz { a } else { 0. }, if px { 1. } else { 1. - a }, h, if pz { 1. } else { 1. - a }]);
                    w.set(k, arr![if px { a } else { 0.75 - a }, 0., 0., if px { a + 0.25 } else { 1. - a }, h, 1.]);
                    w.set(k + 4, arr![0., 0., if pz { a } else { 0.75 - a }, 1., h, if pz { a + 0.25 } else { 1. - a }]);
                }
                Blocks::st().SHAPES.set(Blocks::S_CORNER + d, c.clone());
                Blocks::st().SHAPES.set(Blocks::S_VALLEY + d, w.clone());
            }
            Blocks::st().SHAPES.set(Blocks::S_PILLAR, arr![arr![0.22, 0., 0.22, 0.78, 1., 0.78]]);
            Blocks::st().SHAPES.set(Blocks::S_PANEL_X, arr![arr![0., 0., 0.42, 1., 1., 0.58]]);
            Blocks::st().SHAPES.set(Blocks::S_PANEL_Z, arr![arr![0.42, 0., 0., 0.58, 1., 1.]]);
            Blocks::st().SHAPES.set(Blocks::S_FENCE, arr![arr![0.36, 0., 0.36, 0.64, 1.3, 0.64]]);
        }
        Fin::init(&st.DOORB, arr![arr![arr![0., 0., 0., 0.16, 1., 1.]], arr![arr![0.84, 0., 0., 1., 1., 1.]], arr![arr![0., 0., 0., 1., 1., 0.16]],
            arr![arr![0., 0., 0.84, 1., 1., 1.]]]);
        Fin::init(&st.TRUNKB, arr![arr![0.16, 0., 0.16, 0.84, 1., 0.84]]);
        Fin::init(&st.BEDB, arr![arr![0., 0., 0., 1., 0.55, 1.]]);
        Fin::init(&st.CHESTB, arr![arr![0.06, 0., 0.06, 0.94, 0.86, 0.94]]);
        { Blocks::look(!s!("false").equals(&rt::text::setting(&s!("cubic")))); }
    }
    /// Is this voxel made of a material of the library?
    pub fn lib(v: i32) -> bool {
        let i: i32 = v & 255;
        i == Blocks::LIB || i == Blocks::LIB_X || i == Blocks::LIB_Z
    }
    /// The block or material a voxel is made of: its item, and its place in the tables.
    pub fn what(v: i32) -> i32 { if Blocks::lib(v) { Blocks::LIB0 + (v >> 8 & 127) } else { v & 255 } }
    /// Does this number stand for a block, and not for a thing in the bag?
    pub fn block(id: i32) -> bool { id < 256 || id >= Blocks::LIB0 && id < Blocks::IDS }
    /// Lets light through a material of the library from now on.
    pub fn clear(m: i32, see: i32, pane: bool, body: f64, tint: i32) {
        Blocks::st().SEE.set(m, see as i8);
        Blocks::st().PANE.set(m, pane);
        Blocks::st().BODY.set(m, body as f32);
        Blocks::st().TINT.set(m, tint);
        Blocks::st().OPQ.set(Blocks::LIB0 + m, false);
        for id in arr![Blocks::LIB, Blocks::LIB_X, Blocks::LIB_Z].iter() {
            {
                let mut hi: i32 = 0;
                while hi <= Blocks::PLACED {
                    Blocks::st().LOP.set(id | m << 8 | hi, Blocks::st().FOP.put(id | m << 8 | hi, false));
                    hi += Blocks::PLACED;
                }
            }
        }
        Blocks::st().solid.set(Blocks::st().full.put(Arr::NULL));
    }
    /// The voxel of a library material in a shape. It exists as a block, a slab and stairs; whatever else is asked for becomes the nearest of them.
    pub fn form(id: i32, s: i32) -> i32 {
        let m: i32 = id - Blocks::LIB0 << 8;
        let d: i32 = if s >= Blocks::S_STAIR && s < Blocks::S_SLOPE + 4 { s - Blocks::S_STAIR & 3 } else if s >= Blocks::S_STAIR_TOP
            && s < Blocks::S_CORNER { s - Blocks::S_STAIR_TOP } else { -1 };
        if Blocks::st().PANE[id - Blocks::LIB0] {
            return if s == Blocks::S_PANEL_X { Blocks::LIB_X | m } else if s == Blocks::S_PANEL_Z { Blocks::LIB_Z | m } else { Blocks::LIB | m | (if s == Blocks::S_SLAB || s == Blocks::S_SLAB_TOP { Blocks::PLACED } else { 0 }) };
        }
        if d >= 0 {
            (if d < 2 { Blocks::LIB_X } else { Blocks::LIB_Z }) | m | (if d & 1 != 0 { Blocks::PLACED } else { 0 })
        } else { Blocks::LIB | m | (if s == Blocks::S_SLAB || s == Blocks::S_SLAB_TOP { Blocks::PLACED } else { 0 }) }
    }
    pub fn range(a: i32, b: i32, k: i32, solid: bool, opq: bool) {
        for i in a..=b {
            Blocks::st().KIND.set(i, k as i8);
            Blocks::st().SOLID.set(i, solid);
            Blocks::st().OPQ.set(i, opq);
        }
    }
    pub fn face_6(id: i32, t: i32, s: i32, b: i32, tint: i32, avg: i32) {
        Blocks::st().FACE.set(id, arr![t, s, b, tint]);
        Blocks::st().MAT.set(id, arr![avg >> 16 & 255, avg >> 8 & 255, avg & 255]);
    }
    pub fn face(id: i32, x: i32, avg: i32) { Blocks::face_6(id, x, x, x, 0xffffff, avg); }
    /// Chooses how natural ground and trees look and feel. Everything meshed before has to be built again.
    pub fn look(blocks: bool) {
        Blocks::st().CUBIC.set(blocks);
        for i in Blocks::T_OAK..=Blocks::CACTUS { Blocks::st().OPQ.set(i, blocks); }
        for v in 0..65536 {
            let id: i32 = v & 255;
            let s: i32 = if v == Blocks::MOWN { 0 } else { Blocks::shape(v) };
            Blocks::st().LOP.set(v, Blocks::st().OPQ[Blocks::what(v)] && Shapes::st().SHUT[s]);
            Blocks::st().FOP.set(v, Blocks::st().OPQ[Blocks::what(v)] && s == 0);
        }
        Blocks::st().solid.set(Blocks::st().full.put(Arr::NULL));
    }
    /// From now on one sees past this block, because something of another shape stands there.
    pub fn open(id: i32) {
        Blocks::st().OPQ.set(id, false);
        for s in 0..256 { Blocks::st().LOP.set(id | s << 8, Blocks::st().FOP.put(id | s << 8, false)); }
        Blocks::st().solid.set(Blocks::st().full.put(Arr::NULL));
    }
    /// FOP as bytes, for Rust.
    pub fn full() -> Arr<i8> {
        let mut a: Arr<i8> = Blocks::st().full.get();
        if a.is_null() {
            a = Arr::<i8>::new(65536);
            for v in 0..65536 { a.set(v, (if Blocks::st().FOP[v] { 1 } else { 0 }) as i8); }
            Blocks::st().full.set(a.clone());
        }
        a
    }
    /// LOP as bytes, for Rust.
    pub fn solid() -> Arr<i8> {
        let mut a: Arr<i8> = Blocks::st().solid.get();
        if a.is_null() {
            a = Arr::<i8>::new(65536);
            for v in 0..65536 { a.set(v, (if Blocks::st().LOP[v] { 1 } else { 0 }) as i8); }
            Blocks::st().solid.set(a.clone());
        }
        a
    }
    /// Slabs, stairs and slopes made of an opaque material still block light, so roofs keep rooms dark.
    pub fn light_opaque(v: i32) -> bool { Blocks::st().OPQ[Blocks::what(v)] && Shapes::st().SHUT[Blocks::shape(v)] }
    pub fn full_opaque(v: i32) -> bool { Blocks::st().OPQ[Blocks::what(v)] && Blocks::shape(v) == 0 }
    pub fn kind(v: i32) -> i32 {
        let k: i32 = Blocks::st().KIND[v & 255] as i32;
        if k == Blocks::K_SMOOTH as i32 && v & Blocks::PLACED != 0 { Blocks::K_CUBE as i32 } else { k }
    }
    pub fn smooth(v: i32) -> bool { Blocks::st().KIND[v & 255] as i32 == Blocks::K_SMOOTH as i32 && v & Blocks::PLACED == 0 }
    pub fn shape(v: i32) -> i32 {
        let i: i32 = v & 255;
        if i == Blocks::LIB { if v & Blocks::PLACED != 0 { Blocks::S_SLAB } else { Blocks::S_CUBE } } else if i == Blocks::LIB_X || i == Blocks::LIB_Z {
            if Blocks::st().PANE[v >> 8 & 127] { if i == Blocks::LIB_X { Blocks::S_PANEL_X } else { Blocks::S_PANEL_Z } } else {
                Blocks::S_STAIR + (if i == Blocks::LIB_X { 0 } else { 2 }) + (if v & Blocks::PLACED != 0 { 1 } else { 0 })
            }
        } else { v >> 8 & 127 }
    }
    /// Collision boxes for a voxel, in block-local coordinates.
    pub fn boxes(v: i32) -> Arr<Arr<f32>> {
        let id: i32 = v & 255;
        if !Blocks::st().SOLID[id] || !Blocks::st().CUBIC.get() && Blocks::smooth(v) { return Blocks::st().NONE.clone(); }
        let s: i32 = Blocks::shape(v);
        if Blocks::lib(v) { return Blocks::st().SHAPES[s].clone(); }
        if Blocks::st().KIND[id] as i32 == Blocks::K_TRUNK as i32 {
            return if Blocks::st().CUBIC.get() { Blocks::st().FULL.clone() } else { Blocks::st().TRUNKB.clone() };
        }
        if id == Blocks::GLASS && s >= 122 { return Blocks::st().DOORB[arr![2, 3, 1, 0][Openings::facing(s, 0)]].clone(); }
        if id == Blocks::DOOR {
            let mut d: i32 = s & 3;
            if s & 4 != 0 { d ^= 2; }
            return Blocks::st().DOORB[d].clone();
        }
        if id == Blocks::BED { return Blocks::st().BEDB.clone(); }
        if id == Blocks::CHEST { return Blocks::st().CHESTB.clone(); }
        if id >= Props::FIRST { return if Den::is(id) { Den::boxes(v) } else { Props::boxes(v) }; }
        if s < Blocks::S_COUNT { Blocks::st().SHAPES[s].clone() } else if s < Blocks::S_END { Shapes::st().BOX[s].clone() } else { Blocks::st().FULL.clone() }
    }
    /// The number with this name.
    pub fn constant(name: &Str) -> Option<i32> {
        Some(match name.as_str() {
            "CS" => Self::CS,
            "HB" => Self::HB,
            "H" => Self::H,
            "SEA" => Self::SEA,
            "VOX" => Self::VOX,
            "MOWN" => Self::MOWN,
            "AIR" => Self::AIR,
            "GRASS" => Self::GRASS,
            "DIRT" => Self::DIRT,
            "STONE" => Self::STONE,
            "SAND" => Self::SAND,
            "SNOW" => Self::SNOW,
            "REDROCK" => Self::REDROCK,
            "CLAY" => Self::CLAY,
            "SLATE" => Self::SLATE,
            "MOSS" => Self::MOSS,
            "ICE" => Self::ICE,
            "SKYSTONE" => Self::SKYSTONE,
            "COAL" => Self::COAL,
            "COPPER" => Self::COPPER,
            "IRON" => Self::IRON,
            "GOLD" => Self::GOLD,
            "RUBY" => Self::RUBY,
            "SAPPHIRE" => Self::SAPPHIRE,
            "DIAMOND" => Self::DIAMOND,
            "LUMINITE" => Self::LUMINITE,
            "AMBER" => Self::AMBER,
            "BEDROCK" => Self::BEDROCK,
            "CRYSTAL_CYAN" => Self::CRYSTAL_CYAN,
            "CRYSTAL_PINK" => Self::CRYSTAL_PINK,
            "ANCIENTWOOD" => Self::ANCIENTWOOD,
            "CAPFLESH" => Self::CAPFLESH,
            "STEMFLESH" => Self::STEMFLESH,
            "PATH" => Self::PATH,
            "TILTH" => Self::TILTH,
            "COMB" => Self::COMB,
            "WATER" => Self::WATER,
            "LAVA" => Self::LAVA,
            "T_OAK" => Self::T_OAK,
            "T_BIRCH" => Self::T_BIRCH,
            "T_PINE" => Self::T_PINE,
            "T_PALM" => Self::T_PALM,
            "T_CHERRY" => Self::T_CHERRY,
            "T_JUNGLE" => Self::T_JUNGLE,
            "CACTUS" => Self::CACTUS,
            "HOARD" => Self::HOARD,
            "L_OAK" => Self::L_OAK,
            "L_BIRCH" => Self::L_BIRCH,
            "L_PINE" => Self::L_PINE,
            "L_AUTUMN" => Self::L_AUTUMN,
            "L_CHERRY" => Self::L_CHERRY,
            "L_JUNGLE" => Self::L_JUNGLE,
            "L_ACACIA" => Self::L_ACACIA,
            "L_ANCIENT" => Self::L_ANCIENT,
            "L_WILLOW" => Self::L_WILLOW,
            "L_ELDER" => Self::L_ELDER,
            "TALLGRASS" => Self::TALLGRASS,
            "FL_RED" => Self::FL_RED,
            "FL_YELLOW" => Self::FL_YELLOW,
            "FL_BLUE" => Self::FL_BLUE,
            "FL_WHITE" => Self::FL_WHITE,
            "MUSHROOM" => Self::MUSHROOM,
            "GLOWCAP" => Self::GLOWCAP,
            "BERRY" => Self::BERRY,
            "REED" => Self::REED,
            "FERN" => Self::FERN,
            "DEADBUSH" => Self::DEADBUSH,
            "PALMTOP" => Self::PALMTOP,
            "STALAG" => Self::STALAG,
            "STALAC" => Self::STALAC,
            "SAPLING" => Self::SAPLING,
            "LILY" => Self::LILY,
            "BIGGLOW" => Self::BIGGLOW,
            "GLOWFRUIT" => Self::GLOWFRUIT,
            "MOONBLOOM" => Self::MOONBLOOM,
            "HEATHER" => Self::HEATHER,
            "TORCH" => Self::TORCH,
            "LANTERN" => Self::LANTERN,
            "DOOR" => Self::DOOR,
            "LADDER" => Self::LADDER,
            "P_OAK" => Self::P_OAK,
            "P_BIRCH" => Self::P_BIRCH,
            "P_PINE" => Self::P_PINE,
            "P_PALM" => Self::P_PALM,
            "P_CHERRY" => Self::P_CHERRY,
            "LOG_OAK" => Self::LOG_OAK,
            "LOG_BIRCH" => Self::LOG_BIRCH,
            "LOG_PINE" => Self::LOG_PINE,
            "LOG_PALM" => Self::LOG_PALM,
            "LOG_CHERRY" => Self::LOG_CHERRY,
            "BR_STONE" => Self::BR_STONE,
            "BR_CLAY" => Self::BR_CLAY,
            "BR_SAND" => Self::BR_SAND,
            "BR_MOSSY" => Self::BR_MOSSY,
            "BR_SLATE" => Self::BR_SLATE,
            "MARBLE" => Self::MARBLE,
            "RUNESTONE" => Self::RUNESTONE,
            "PLASTER" => Self::PLASTER,
            "TIMBER" => Self::TIMBER,
            "GLASS" => Self::GLASS,
            "ROOF_RED" => Self::ROOF_RED,
            "ROOF_BLUE" => Self::ROOF_BLUE,
            "ROOF_TEAL" => Self::ROOF_TEAL,
            "THATCH" => Self::THATCH,
            "WOOL" => Self::WOOL,
            "WOOL_RED" => Self::WOOL_RED,
            "WOOL_BLUE" => Self::WOOL_BLUE,
            "WOOL_GOLD" => Self::WOOL_GOLD,
            "BENCH" => Self::BENCH,
            "FURNACE" => Self::FURNACE,
            "CHEST" => Self::CHEST,
            "BED" => Self::BED,
            "LAMP" => Self::LAMP,
            "SHELF" => Self::SHELF,
            "M_IRON" => Self::M_IRON,
            "M_GOLD" => Self::M_GOLD,
            "M_DIAMOND" => Self::M_DIAMOND,
            "M_COPPER" => Self::M_COPPER,
            "COBBLE" => Self::COBBLE,
            "OBSIDIAN" => Self::OBSIDIAN,
            "NIGHTGLASS" => Self::NIGHTGLASS,
            "EMBERITE" => Self::EMBERITE,
            "FROSTSTEEL" => Self::FROSTSTEEL,
            "MOONSILVER" => Self::MOONSILVER,
            "SKYSILVER" => Self::SKYSILVER,
            "STARMETAL" => Self::STARMETAL,
            "PESO_ORE" => Self::PESO_ORE,
            "PESO_DEEP" => Self::PESO_DEEP,
            "X_NONE" => Self::X_NONE,
            "X_DIRT" => Self::X_DIRT,
            "X_STONE" => Self::X_STONE,
            "X_SAND" => Self::X_SAND,
            "X_SNOW" => Self::X_SNOW,
            "X_REDROCK" => Self::X_REDROCK,
            "X_CLAY" => Self::X_CLAY,
            "X_SLATE" => Self::X_SLATE,
            "X_MOSS" => Self::X_MOSS,
            "X_ICE" => Self::X_ICE,
            "X_SKYSTONE" => Self::X_SKYSTONE,
            "X_TURF_TOP" => Self::X_TURF_TOP,
            "X_TURF_SIDE" => Self::X_TURF_SIDE,
            "X_SNOW_SIDE" => Self::X_SNOW_SIDE,
            "X_BEDROCK" => Self::X_BEDROCK,
            "X_CRYSTAL" => Self::X_CRYSTAL,
            "X_ORE" => Self::X_ORE,
            "X_LEAFCUBE" => Self::X_LEAFCUBE,
            "X_BARK_OAK" => Self::X_BARK_OAK,
            "X_BARK_BIRCH" => Self::X_BARK_BIRCH,
            "X_BARK_PINE" => Self::X_BARK_PINE,
            "X_BARK_PALM" => Self::X_BARK_PALM,
            "X_BARK_CHERRY" => Self::X_BARK_CHERRY,
            "X_BARK_ANCIENT" => Self::X_BARK_ANCIENT,
            "X_LOGTOP" => Self::X_LOGTOP,
            "X_CACTUS" => Self::X_CACTUS,
            "X_P_OAK" => Self::X_P_OAK,
            "X_P_BIRCH" => Self::X_P_BIRCH,
            "X_P_PINE" => Self::X_P_PINE,
            "X_P_PALM" => Self::X_P_PALM,
            "X_P_CHERRY" => Self::X_P_CHERRY,
            "X_BR_STONE" => Self::X_BR_STONE,
            "X_BR_CLAY" => Self::X_BR_CLAY,
            "X_BR_SAND" => Self::X_BR_SAND,
            "X_BR_MOSSY" => Self::X_BR_MOSSY,
            "X_BR_SLATE" => Self::X_BR_SLATE,
            "X_MARBLE" => Self::X_MARBLE,
            "X_RUNE" => Self::X_RUNE,
            "X_PLASTER" => Self::X_PLASTER,
            "X_TIMBER" => Self::X_TIMBER,
            "X_ROOF" => Self::X_ROOF,
            "X_THATCH" => Self::X_THATCH,
            "X_WOOL" => Self::X_WOOL,
            "X_BENCH_TOP" => Self::X_BENCH_TOP,
            "X_BENCH_SIDE" => Self::X_BENCH_SIDE,
            "X_FURN_FRONT" => Self::X_FURN_FRONT,
            "X_FURN_SIDE" => Self::X_FURN_SIDE,
            "X_CHEST_SIDE" => Self::X_CHEST_SIDE,
            "X_CHEST_TOP" => Self::X_CHEST_TOP,
            "X_BED_TOP" => Self::X_BED_TOP,
            "X_BED_SIDE" => Self::X_BED_SIDE,
            "X_LAMP" => Self::X_LAMP,
            "X_SHELF" => Self::X_SHELF,
            "X_METAL" => Self::X_METAL,
            "X_COBBLE" => Self::X_COBBLE,
            "X_MOSS_SIDE" => Self::X_MOSS_SIDE,
            "X_COMB" => Self::X_COMB,
            "X_COINS" => Self::X_COINS,
            "X_GLASS" => Self::X_GLASS,
            "X_LEAF" => Self::X_LEAF,
            "X_NEEDLE" => Self::X_NEEDLE,
            "X_BLOSSOM" => Self::X_BLOSSOM,
            "X_TALLGRASS" => Self::X_TALLGRASS,
            "X_FL_RED" => Self::X_FL_RED,
            "X_FL_YELLOW" => Self::X_FL_YELLOW,
            "X_FL_BLUE" => Self::X_FL_BLUE,
            "X_FL_WHITE" => Self::X_FL_WHITE,
            "X_REED" => Self::X_REED,
            "X_FERN" => Self::X_FERN,
            "X_DEADBUSH" => Self::X_DEADBUSH,
            "X_FROND" => Self::X_FROND,
            "X_SAPLING" => Self::X_SAPLING,
            "X_LILY" => Self::X_LILY,
            "X_DOOR_LO" => Self::X_DOOR_LO,
            "X_DOOR_HI" => Self::X_DOOR_HI,
            "X_LADDER" => Self::X_LADDER,
            "X_MOONBLOOM" => Self::X_MOONBLOOM,
            "X_HEATHER" => Self::X_HEATHER,
            "X_LEAFB" => Self::X_LEAFB,
            "X_NEEDLEB" => Self::X_NEEDLEB,
            "X_BLOSSOMB" => Self::X_BLOSSOMB,
            "X_PATH" => Self::X_PATH,
            "X_TILTH" => Self::X_TILTH,
            "X_CAP" => Self::X_CAP,
            "X_STEM" => Self::X_STEM,
            "X_DEEPORE" => Self::X_DEEPORE,
            "LAYERS" => Self::LAYERS,
            "S_CUBE" => Self::S_CUBE,
            "S_SLAB" => Self::S_SLAB,
            "S_SLAB_TOP" => Self::S_SLAB_TOP,
            "S_STAIR" => Self::S_STAIR,
            "S_SLOPE" => Self::S_SLOPE,
            "S_PILLAR" => Self::S_PILLAR,
            "S_PANEL_X" => Self::S_PANEL_X,
            "S_PANEL_Z" => Self::S_PANEL_Z,
            "S_FENCE" => Self::S_FENCE,
            "S_STAIR_TOP" => Self::S_STAIR_TOP,
            "S_CORNER" => Self::S_CORNER,
            "S_VALLEY" => Self::S_VALLEY,
            "S_SLOPE_TOP" => Self::S_SLOPE_TOP,
            "S_SIDE" => Self::S_SIDE,
            "S_LEDGE" => Self::S_LEDGE,
            "S_LEDGE_TOP" => Self::S_LEDGE_TOP,
            "S_BOARD" => Self::S_BOARD,
            "S_RAMP" => Self::S_RAMP,
            "S_RAMP_HIGH" => Self::S_RAMP_HIGH,
            "S_ARCH" => Self::S_ARCH,
            "S_OUTER" => Self::S_OUTER,
            "S_OUTER_TOP" => Self::S_OUTER_TOP,
            "S_INNER" => Self::S_INNER,
            "S_INNER_TOP" => Self::S_INNER_TOP,
            "S_QUARTER" => Self::S_QUARTER,
            "S_BIT" => Self::S_BIT,
            "S_BIT_TOP" => Self::S_BIT_TOP,
            "S_WEDGE" => Self::S_WEDGE,
            "S_BOARD_FLOOR" => Self::S_BOARD_FLOOR,
            "S_BOARD_TOP" => Self::S_BOARD_TOP,
            "S_POLE" => Self::S_POLE,
            "S_ROUND" => Self::S_ROUND,
            "S_FRAME" => Self::S_FRAME,
            "S_LATTICE" => Self::S_LATTICE,
            "S_LOW" => Self::S_LOW,
            "S_POINT" => Self::S_POINT,
            "S_DOME" => Self::S_DOME,
            "S_BALL" => Self::S_BALL,
            "S_END" => Self::S_END,
            "S_COUNT" => Self::S_COUNT,
            "LIB" => Self::LIB,
            "LIB_X" => Self::LIB_X,
            "LIB_Z" => Self::LIB_Z,
            "LIB0" => Self::LIB0,
            "LIBS" => Self::LIBS,
            "IDS" => Self::IDS,
            "CLEAR" => Self::CLEAR,
            "STAINED" => Self::STAINED,
            "FROSTED" => Self::FROSTED,
            "FROZEN" => Self::FROZEN,
            "JEWEL" => Self::JEWEL,
            "GRATE" => Self::GRATE,
            "WINDOW" => Self::WINDOW,
            "PLACED" => Self::PLACED,
            _ => return None,
        })
    }
}

