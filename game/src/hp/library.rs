#[allow(unused_imports)]
use crate::prelude::*;

/// The material library: building materials with maps of their own in art/library. Three block numbers carry all of them, see Blocks.form, so a
/// material exists as a block, a slab and stairs. As an item it is LIB0 plus its place in this list. Worlds store that place: add new
/// materials at the end and never move one.
pub struct Library;
/// What all of `Library` share.
#[derive(Default)]
pub struct LibraryStatics {
    /// file, name, kind, light (warm above 0, cool below), n natural or b bark, what it is made of, and what is added.
    pub LIST: Fin<Arr<Str>>,
    pub COUNT: Fin<i32>,
    pub ROW: Fin<Arr<Arr<Str>>>,
    /// Kinds: tool, hardness, least tier of the tool. S stone, H hard stone, W wood, E earth, M metal, R roof, T thatch, I ice, C tiles, X crystal, G glass.
    pub KINDS: Fin<Map<u16, Arr<f64>>>,
    // ------------------------------------------------------------ pictures
    /// First texture layer of the library, and how many there are; 0 while its pictures are missing.
    pub first: Var<i32>,
    pub layers: Var<i32>,
}
static LIBRARY_STATICS: rt::shared::Statics<LibraryStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Library {
    /// Those of the picture library come first; the rest are plain glass and need no pictures.
    pub const PICTURED: i32 = 100;
    #[inline]
    pub fn st() -> &'static LibraryStatics { LIBRARY_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static LibraryStatics) {
        Fin::init(&st.LIST, arr![s!("glassroot_bedrock|Glassroot Bedrock|S|-4|n|STONE|LUMINITE_GEM"), s!("glassroot_loam|Glassroot Loam|E|0|n|DIRT|REED"),
            s!("turquoise_moss|Turquoise Moss|E|0|n|MOSS|FL_BLUE"), s!("aquamarine_ore|Aquamarine Ore|S|-6|n|STONE|SAPPHIRE_GEM"),
            s!("luminous_root_bark|Luminous Root Bark|W|-7|b|LOG_BIRCH|LUMINITE_GEM"), s!("crystal_crust|Crystal Crust|X|-6|n|CRYSTAL_CYAN|0"),
            s!("polished_glassroot|Polished Glassroot|X|0|.|MARBLE|CRYSTAL_CYAN"), s!("mineral_sediment|Mineral Sediment|E|0|n|CLAY|SAND"),
            s!("frostveil_ice|Frostveil Ice|I|0|n|ICE|0"), s!("fractured_ice|Fractured Ice|I|0|n|ICE|COBBLE"), s!("permafrost|Permafrost|E|0|n|DIRT|SNOW"),
            s!("frosted_granite|Frosted Granite|H|0|n|SLATE|SNOW"), s!("compressed_snow|Compressed Snow|E|0|n|SNOW|0"),
            s!("frozen_bark|Frozen Bark|W|0|b|LOG_PINE|SNOW"), s!("blue_ice_crystals|Blue Ice Crystals|I|-3|n|ICE|SAPPHIRE_GEM"),
            s!("alpine_slate|Alpine Slate|H|0|n|SLATE|0"), s!("ancient_forest_floor|Ancient Forest Floor|E|0|n|GRASS|FERN"),
            s!("ancient_oak_bark|Ancient Oak Bark|W|0|b|LOG_OAK|FIBER"), s!("darkwood_bark|Darkwood Bark|W|0|b|LOG_OAK|COALS"),
            s!("silverwood_bark|Silverwood Bark|W|0|b|LOG_BIRCH|FIBER"), s!("tangled_roots|Tangled Roots|W|0|n|ANCIENTWOOD|FIBER"),
            s!("decaying_heartwood|Decaying Heartwood|W|0|n|ANCIENTWOOD|DIRT"), s!("shelf_fungus|Shelf Fungus|W|-6|n|CAPFLESH|FIBER"),
            s!("forest_moss|Forest Moss|E|0|n|MOSS|FERN"), s!("bridge_deck|Bridge Deck|W|0|.|P_OAK|STICK"),
            s!("hewn_limestone|Hewn Limestone|S|0|.|BR_SAND|CLAY"), s!("weathered_oak|Weathered Oak|W|0|.|P_OAK|DIRT"),
            s!("blue_slate|Blue Slate|R|0|.|ROOF_BLUE|SLATE"), s!("fieldstone|Fieldstone|S|0|.|COBBLE|CLAY"),
            s!("lime_plaster|Lime Plaster|S|0|.|PLASTER|SAND"), s!("smoked_oak_beams|Smoked Oak Beams|W|0|.|LOG_OAK|COALS"),
            s!("lane_cobblestone|Lane Cobblestone|S|0|.|COBBLE|SAND"), s!("terracotta_pantiles|Terracotta Pantiles|R|0|.|ROOF_RED|CLAY"),
            s!("market_herringbone|Market Herringbone|S|0|.|BR_CLAY|SAND"), s!("cathedral_tracery|Cathedral Tracery|S|0|.|MARBLE|BR_STONE"),
            s!("gothic_ashlar|Gothic Ashlar|H|0|.|BR_SLATE|BR_STONE"), s!("trefoil_frieze|Trefoil Frieze|S|0|.|BR_STONE|MARBLE"),
            s!("scalloped_black_slate|Scalloped Black Slate|R|0|.|SLATE|COALS"), s!("midnight_marble|Midnight Marble|H|0|.|MARBLE|COALS"),
            s!("gargoyle_relief|Gargoyle Relief|H|0|.|BR_SLATE|BONES"), s!("stained_glass|Stained Glass|G|0|.|GLASS|RUBY_GEM"),
            s!("darkwood_panels|Darkwood Panels|W|0|.|P_OAK|COALS"), s!("pearl_marble|Pearl Marble|H|0|.|MARBLE|FL_WHITE"),
            s!("carved_silverwood|Carved Silverwood|W|0|.|P_BIRCH|IRON_BAR"), s!("enchanted_masonry|Enchanted Masonry|H|-7|.|BR_STONE|LUMINITE_GEM"),
            s!("gold_inlaid_stone|Gold Inlaid Stone|H|0|.|MARBLE|GOLD_BAR"), s!("sunburst_mosaic|Sunburst Mosaic|C|0|.|BR_SAND|GOLD_BAR"),
            s!("runic_tiles|Runic Tiles|H|-8|.|RUNESTONE|LUMINITE_GEM"), s!("polished_granite|Polished Granite|H|0|.|STONE|SAND"),
            s!("aether_glass|Aether Glass|G|0|.|GLASS|LUMINITE_GEM"), s!("mossbound_ruins|Mossbound Ruins|S|0|.|BR_MOSSY|FERN"),
            s!("crumbling_masonry|Crumbling Masonry|S|0|.|BR_STONE|SAND"), s!("cracked_flagstone|Cracked Flagstone|S|0|.|STONE|COBBLE"),
            s!("sunworn_inscriptions|Sunworn Inscriptions|S|0|.|BR_SAND|SAND"), s!("crypt_relief|Crypt Relief|S|0|.|BR_STONE|BONES"),
            s!("broken_mosaic|Broken Mosaic|C|0|.|BR_CLAY|COBBLE"), s!("fallen_rubble|Fallen Rubble|S|0|n|COBBLE|STONE"),
            s!("damp_dungeon_wall|Damp Dungeon Wall|S|0|.|BR_MOSSY|CLAY"), s!("reinforced_concrete|Reinforced Concrete|H|0|.|STONE|IRON_BAR"),
            s!("riveted_steel|Riveted Steel|M|0|.|M_IRON|IRON_BAR"), s!("oxidized_copper|Oxidized Copper|M|0|.|M_COPPER|CLAY"),
            s!("diamond_tread|Diamond Tread|M|0|.|M_IRON|SAND"), s!("ventilation_slats|Ventilation Slats|M|0|.|M_IRON|STICK"),
            s!("hazard_plating|Hazard Plating|M|0|.|M_IRON|FL_YELLOW"), s!("service_panel|Service Panel|M|0|.|M_IRON|COPPER_BAR"),
            s!("signal_lights|Signal Lights|M|9|.|M_IRON|AMBER_GEM"), s!("columnar_basalt|Columnar Basalt|H|0|n|SLATE|STONE"),
            s!("obsidian|Obsidian|H|0|n|OBSIDIAN|0"), s!("emberstone|Emberstone|H|8|n|REDROCK|COALS"), s!("red_scoria|Red Scoria|S|0|n|REDROCK|SAND"),
            s!("volcanic_ash|Volcanic Ash|E|0|n|SAND|COALS"), s!("sulfur_crust|Sulfur Crust|E|0|n|SAND|FL_YELLOW"),
            s!("lava_crust|Lava Crust|H|10|n|OBSIDIAN|RUBY_GEM"), s!("black_tuff|Black Tuff|S|0|n|STONE|COALS"),
            s!("blacksmith_hearth|Blacksmith Hearth|S|0|.|BR_CLAY|COALS"), s!("dune_sand|Dune Sand|E|0|n|SAND|0"),
            s!("red_badlands_clay|Red Badlands Clay|E|0|n|REDROCK|CLAY"), s!("banded_sandstone|Banded Sandstone|S|0|n|REDROCK|BR_SAND"),
            s!("carved_sandstone|Carved Sandstone|S|0|.|BR_SAND|STICK"), s!("salt_crust|Salt Crust|E|0|n|SAND|SNOW"),
            s!("adobe_brick|Adobe Brick|S|0|.|BR_CLAY|FIBER"), s!("ochre_gravel|Ochre Gravel|E|0|n|SAND|COBBLE"),
            s!("oasis_mosaic|Oasis Mosaic|C|0|.|BR_SAND|FL_BLUE"), s!("wetland_peat|Wetland Peat|E|0|n|DIRT|FIBER"), s!("tidal_mud|Tidal Mud|E|0|n|CLAY|DIRT"),
            s!("river_gravel|River Gravel|E|0|n|COBBLE|CLAY"), s!("reed_thatch|Reed Thatch|T|0|.|THATCH|REED"), s!("driftwood|Driftwood|W|0|.|P_PALM|SAND"),
            s!("coastal_limestone|Coastal Limestone|S|0|n|STONE|SAND"), s!("shell_sand|Shell Sand|E|0|n|SAND|BONES"),
            s!("algal_stone|Algal Stone|S|0|n|STONE|FERN"), s!("rose_marble|Rose Marble|H|0|.|MARBLE|FL_RED"),
            s!("emerald_marble|Emerald Marble|H|0|.|MARBLE|FERN"), s!("polished_limestone|Polished Limestone|S|0|.|BR_SAND|STONE"),
            s!("ornate_walnut|Ornate Walnut|W|0|.|P_CHERRY|GOLD_BAR"), s!("jade_ceramic|Jade Ceramic|C|0|.|CLAY|FERN"),
            s!("gilded_trim|Gilded Trim|M|0|.|M_GOLD|STICK"), s!("ivory_fan_mosaic|Ivory Fan Mosaic|C|0|.|PLASTER|BONES"),
            s!("blue_glazed_roof|Blue Glazed Roof|R|0|.|ROOF_BLUE|CLAY"), s!("bronze_grate|Bronze Grate|M|0|.|M_COPPER|STICK"),
            s!("clear_glass|Clear Glass|G|0|.|GLASS|0"), s!("smoke_glass|Smoke Glass|G|0|.|GLASS|COALS"), s!("rose_glass|Rose Glass|G|0|.|GLASS|FL_RED"),
            s!("amber_glass|Amber Glass|G|0|.|GLASS|FL_YELLOW"), s!("leaf_glass|Leaf Glass|G|0|.|GLASS|FERN"), s!("sky_glass|Sky Glass|G|0|.|GLASS|FL_BLUE"),
            s!("violet_glass|Violet Glass|G|0|.|GLASS|FL_WHITE"), s!("frosted_glass|Frosted Glass|G|0|.|GLASS|SAND")]);
        Fin::init(&st.COUNT, Library::st().LIST.len());
        Fin::init(&st.ROW, Arr::<Arr<Str>>::new(Library::st().COUNT.get()));
        Fin::init(&st.KINDS, Map::of([('S' as u16, arr![1., 1.9, 1.]), ('H' as u16, arr![1., 2.7, 2.]), ('W' as u16, arr![2., 1.3, 0.]), ('E' as u16, arr![3.,
            0.7, 0.]), ('M' as u16, arr![1., 3.2, 2.]), ('R' as u16, arr![1., 1.3, 0.]), ('T' as u16, arr![0., 0.35, 0.]), ('I' as u16, arr![1., 0.6, 0.]),
            ('C' as u16, arr![1., 1.8, 1.]), ('X' as u16, arr![1., 1.6, 1.]), ('G' as u16, arr![0., 0.3, 0.])]));
        {
            for m in 0..Library::st().COUNT.get() { Library::st().ROW.set(m, Library::st().LIST[m].clone().split(&s!("\\|"))); }
            // names first: Items may ask for them while the rest is looked up
            for m in 0..Library::st().COUNT.get() {
                let p: Arr<Str> = Library::st().ROW[m].clone();
                let id: i32 = Blocks::LIB0 + m;
                let l: i32 = parse_int(&p[3].clone());
                if l > 0 { Blocks::st().EMW.set(id, l as i8); } else { Blocks::st().EMC.set(id, -l as i8); }
                let f: Arr<i32> = Blocks::st().FACE[Library::number(&p[5].clone())].clone();
                Blocks::st().FACE.set(id, if !f.is_null() { f.copy() } else { arr![Blocks::X_STONE, Blocks::X_STONE, Blocks::X_STONE, 0xffffff] });
                let c: Arr<i32> = Blocks::st().MAT[Library::number(&p[5].clone())].clone();
                Blocks::st().MAT.set(id, if !c.is_null() { c.copy() } else { arr![150, 146, 140] });
            }
        }
        {
            // what lets light through: kind, panes, share of its own body, colour given to the light
            Library::see(&s!("clear_glass"), Blocks::CLEAR, true, 0., 0xf4fbf8);
            Library::see(&s!("smoke_glass"), Blocks::CLEAR, true, 0., 0x8c8a90);
            Library::see(&s!("rose_glass"), Blocks::CLEAR, true, 0., 0xf28a96);
            Library::see(&s!("amber_glass"), Blocks::CLEAR, true, 0., 0xf6c25c);
            Library::see(&s!("leaf_glass"), Blocks::CLEAR, true, 0., 0x8cd68c);
            Library::see(&s!("sky_glass"), Blocks::CLEAR, true, 0., 0x86c4f4);
            Library::see(&s!("violet_glass"), Blocks::CLEAR, true, 0., 0xbc92f0);
            Library::see(&s!("frosted_glass"), Blocks::FROSTED, true, 0.16, 0xeef6f6);
            Library::see(&s!("stained_glass"), Blocks::STAINED, true, 0.22, 0xc05a78);
            Library::see(&s!("aether_glass"), Blocks::FROSTED, true, 0.34, 0xc8b4f4);
            Library::see(&s!("frostveil_ice"), Blocks::FROZEN, false, 0.42, 0xb4e2f4);
            Library::see(&s!("fractured_ice"), Blocks::FROZEN, false, 0.52, 0xc0e4f0);
            Library::see(&s!("blue_ice_crystals"), Blocks::JEWEL, false, 0.40, 0x4c9cf0);
            Library::see(&s!("polished_glassroot"), Blocks::JEWEL, false, 0.46, 0x3cc89c);
            Library::see(&s!("bronze_grate"), Blocks::GRATE, true, 1., 0xffffff);
        }
    }
    pub fn see(file: &Str, how: i32, pane: bool, body: f64, tint: i32) {
        let id: i32 = Library::of(file);
        Blocks::clear(id - Blocks::LIB0, how, pane, body, tint);
        if id - Blocks::LIB0 >= Library::PICTURED {
            let f: Arr<i32> = Blocks::st().FACE[id].clone().copy();
            f.set(3, tint);
            Blocks::st().FACE.set(id, f.clone());
            Blocks::st().MAT.set(id, arr![tint >> 16 & 255, tint >> 8 & 255, tint & 255]);
        }
    }
    pub fn ready() {}
    pub fn name(id: i32) -> Str { Library::st().ROW[id - Blocks::LIB0][1].clone() }
    pub fn kind(id: i32) -> u16 { Library::st().ROW[id - Blocks::LIB0][2].clone().char_at(0) }
    pub fn tool(id: i32) -> i32 { Library::st().KINDS.get(&Library::kind(id))[0] as i32 }
    pub fn hardness(id: i32) -> f64 { Library::st().KINDS.get(&Library::kind(id))[1] }
    pub fn tier(id: i32) -> i32 { Library::st().KINDS.get(&Library::kind(id))[2] as i32 }
    /// What it is made of: four of the first, one of the second.
    pub fn recipe(id: i32) -> Arr<i32> {
        let p: Arr<Str> = Library::st().ROW[id - Blocks::LIB0].clone();
        if p[6].clone().equals(&s!("0")) { arr![Library::number(&p[5].clone()), 4] } else { arr![Library::number(&p[5].clone()), 4,
            Library::number(&p[6].clone()), 1] }
    }
    /// The item with this file name.
    pub fn of(file: &Str) -> i32 {
        for m in 0..Library::st().COUNT.get() {
            if Library::st().ROW[m][0].clone().equals(file) { return Blocks::LIB0 + m; }
        }
        Ex::text(ExKind::IllegalArgument, &cat!("no material ", file)).throw();
    }
    pub fn number(field: &Str) -> i32 {
        Blocks::constant(field).or_else(|| Items::constant(field)).unwrap_or_else(|| Ex::text(ExKind::IllegalArgument, &cat!("no block or item ",
            field)).throw())
    }
    pub fn file(m: i32, map: &Str) -> Path {
        Pictures::st().dir.get().resolve(&s!("library")).resolve(&Library::st().ROW[m][0].clone()).resolve(&cat!(map, ".png"))
    }
    pub fn there() -> bool {
        for m in 0..Library::PICTURED {
            if !Files::is_regular_file(&Library::file(m, &s!("basecolor"))) {
                Log::info(&cat!("material library: no pictures for ", Library::st().ROW[m][0].clone(), ", the library borrows those of other blocks"));
                return false;
            }
        }
        true
    }
    /// Gives every material its layer. Bark shows the rings of the tree at its ends.
    pub fn place(layer: i32) {
        Library::st().first.set(layer);
        Library::st().layers.set(Library::PICTURED);
        for m in 0..Library::PICTURED {
            let bark: bool = Library::st().ROW[m][4].clone().equals(&s!("b"));
            Blocks::st().FACE.set(Blocks::LIB0 + m, arr![if bark { Blocks::X_LOGTOP } else { layer + m }, layer + m, if bark { Blocks::X_LOGTOP } else { layer
                + m }, 0xffffff]);
        }
    }
    pub fn load(m: i32, map: &Str) -> Ref<pictures::Img> {
        let a: Ref<pictures::Img> = Pictures::load(&Library::file(m, map));
        if a.is_null() { Ex::text(ExKind::IllegalState, &cat!("cannot read material ", Library::file(m, map))).throw(); }
        a
    }
    /// Colour with height in the fourth channel, at this size; crevices are a little darker, as the game does with its own. Also notes the mean colour.
    pub fn colour(m: i32, size: i32) -> Arr<i8> {
        let c: Ref<pictures::Img> = Pictures::scale(&Library::load(m, &s!("basecolor")), size, size);
        let h: Ref<pictures::Img> = Pictures::scale(&Library::load(m, &s!("height")), size, size);
        let o: Ref<pictures::Img> = Pictures::scale(&Library::load(m, &s!("orm")), size, size);
        let d: Arr<i8> = Arr::<i8>::new(size * size * 4);
        let sum: Arr<i64> = Arr::<i64>::new(3);
        {
            let mut i: i32 = 0;
            while i < c.p.len() {
                let ao: f64 = 0.55 + 0.45 * (o.p[i] >> 16 & 255) as f64 / 255.;
                for k in 0..3 {
                    let v: i32 = round((c.p[i] >> 16 - 8 * k & 255) as f64 * ao) as i32;
                    d.set(i * 4 + k, v as i8);
                    sum.add(k, v as i64);
                }
                d.set(i * 4 + 3, (h.p[i] & 255) as i8);
                i += 1;
            }
        }
        Blocks::st().MAT.set(Blocks::LIB0 + m, arr![(sum[0] / c.p.len() as i64) as i32, (sum[1] / c.p.len() as i64) as i32,
            (sum[2] / c.p.len() as i64) as i32]);
        d
    }
    /// What Surfaces.map makes for the painted blocks: slope across and down, roughness, glow. The library's normals point up the picture, the game's down.
    pub fn surface(m: i32, size: i32) -> Arr<i8> {
        let n: Ref<pictures::Img> = Pictures::scale(&Library::load(m, &s!("normal")), size, size);
        let o: Ref<pictures::Img> = Pictures::scale(&Library::load(m, &s!("orm")), size, size);
        let e: Ref<pictures::Img> = if Files::is_regular_file(&Library::file(m, &s!("emissive"))) { Pictures::scale(&Library::load(m, &s!("emissive")), size,
            size) } else { Ref::NULL };
        let d: Arr<i8> = Arr::<i8>::new(size * size * 4);
        {
            let mut i: i32 = 0;
            while i < n.p.len() {
                d.set(i * 4, (n.p[i] >> 16) as i8);
                d.set(i * 4 + 1, (255 - (n.p[i] >> 8 & 255)) as i8);
                d.set(i * 4 + 2, (o.p[i] >> 8) as i8);
                if !e.is_null() {
                    let q: i32 = e.p[i];
                    d.set(i * 4 + 3, max(q >> 16 & 255, max(q >> 8 & 255, q & 255)) as i8);
                }
                i += 1;
            }
        }
        d
    }
    pub fn looks(k: &Arr<i32>) {
        {
            let mut m: i32 = 0;
            while m < Library::st().layers.get() {
                k.set(Library::st().first.get() + m, 120 | (if Blocks::st().EMW[Blocks::LIB0 + m] as i32 + Blocks::st().EMC[Blocks::LIB0
                    + m] as i32 > 0 { Renderer::GLOW_FIRE } else { 0 }));
                m += 1;
            }
        }
    }
}

