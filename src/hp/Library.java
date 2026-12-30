package hp;

import static hp.Blocks.*;

import engine.core.Log;
import engine.gfx.Pictures;
import engine.gfx.Pictures.Img;
import engine.gfx.Renderer;
import java.nio.file.*;
import java.util.*;
import java.util.stream.IntStream;

/**
 * The material library: building materials with maps of their own in art/library. Three block numbers carry all of them, see Blocks.form, so a
 * material exists as a block, a slab and stairs. As an item it is LIB0 plus its place in this list. Worlds store that place: add new
 * materials at the end and never move one.
 */
final class Library {
    private Library() { }
    /** file, name, kind, light (warm above 0, cool below), n natural or b bark, what it is made of, and what is added. */
    private static final String[] LIST = {
        "glassroot_bedrock|Glassroot Bedrock|S|-4|n|STONE|LUMINITE_GEM",
        "glassroot_loam|Glassroot Loam|E|0|n|DIRT|REED",
        "turquoise_moss|Turquoise Moss|E|0|n|MOSS|FL_BLUE",
        "aquamarine_ore|Aquamarine Ore|S|-6|n|STONE|SAPPHIRE_GEM",
        "luminous_root_bark|Luminous Root Bark|W|-7|b|LOG_BIRCH|LUMINITE_GEM",
        "crystal_crust|Crystal Crust|X|-6|n|CRYSTAL_CYAN|0",
        "polished_glassroot|Polished Glassroot|X|0|.|MARBLE|CRYSTAL_CYAN",
        "mineral_sediment|Mineral Sediment|E|0|n|CLAY|SAND",
        "frostveil_ice|Frostveil Ice|I|0|n|ICE|0",
        "fractured_ice|Fractured Ice|I|0|n|ICE|COBBLE",
        "permafrost|Permafrost|E|0|n|DIRT|SNOW",
        "frosted_granite|Frosted Granite|H|0|n|SLATE|SNOW",
        "compressed_snow|Compressed Snow|E|0|n|SNOW|0",
        "frozen_bark|Frozen Bark|W|0|b|LOG_PINE|SNOW",
        "blue_ice_crystals|Blue Ice Crystals|I|-3|n|ICE|SAPPHIRE_GEM",
        "alpine_slate|Alpine Slate|H|0|n|SLATE|0",
        "ancient_forest_floor|Ancient Forest Floor|E|0|n|GRASS|FERN",
        "ancient_oak_bark|Ancient Oak Bark|W|0|b|LOG_OAK|FIBER",
        "darkwood_bark|Darkwood Bark|W|0|b|LOG_OAK|COALS",
        "silverwood_bark|Silverwood Bark|W|0|b|LOG_BIRCH|FIBER",
        "tangled_roots|Tangled Roots|W|0|n|ANCIENTWOOD|FIBER",
        "decaying_heartwood|Decaying Heartwood|W|0|n|ANCIENTWOOD|DIRT",
        "shelf_fungus|Shelf Fungus|W|-6|n|CAPFLESH|FIBER",
        "forest_moss|Forest Moss|E|0|n|MOSS|FERN",
        "bridge_deck|Bridge Deck|W|0|.|P_OAK|STICK",
        "hewn_limestone|Hewn Limestone|S|0|.|BR_SAND|CLAY",
        "weathered_oak|Weathered Oak|W|0|.|P_OAK|DIRT",
        "blue_slate|Blue Slate|R|0|.|ROOF_BLUE|SLATE",
        "fieldstone|Fieldstone|S|0|.|COBBLE|CLAY",
        "lime_plaster|Lime Plaster|S|0|.|PLASTER|SAND",
        "smoked_oak_beams|Smoked Oak Beams|W|0|.|LOG_OAK|COALS",
        "lane_cobblestone|Lane Cobblestone|S|0|.|COBBLE|SAND",
        "terracotta_pantiles|Terracotta Pantiles|R|0|.|ROOF_RED|CLAY",
        "market_herringbone|Market Herringbone|S|0|.|BR_CLAY|SAND",
        "cathedral_tracery|Cathedral Tracery|S|0|.|MARBLE|BR_STONE",
        "gothic_ashlar|Gothic Ashlar|H|0|.|BR_SLATE|BR_STONE",
        "trefoil_frieze|Trefoil Frieze|S|0|.|BR_STONE|MARBLE",
        "scalloped_black_slate|Scalloped Black Slate|R|0|.|SLATE|COALS",
        "midnight_marble|Midnight Marble|H|0|.|MARBLE|COALS",
        "gargoyle_relief|Gargoyle Relief|H|0|.|BR_SLATE|BONES",
        "stained_glass|Stained Glass|G|0|.|GLASS|RUBY_GEM",
        "darkwood_panels|Darkwood Panels|W|0|.|P_OAK|COALS",
        "pearl_marble|Pearl Marble|H|0|.|MARBLE|FL_WHITE",
        "carved_silverwood|Carved Silverwood|W|0|.|P_BIRCH|IRON_BAR",
        "enchanted_masonry|Enchanted Masonry|H|-7|.|BR_STONE|LUMINITE_GEM",
        "gold_inlaid_stone|Gold Inlaid Stone|H|0|.|MARBLE|GOLD_BAR",
        "sunburst_mosaic|Sunburst Mosaic|C|0|.|BR_SAND|GOLD_BAR",
        "runic_tiles|Runic Tiles|H|-8|.|RUNESTONE|LUMINITE_GEM",
        "polished_granite|Polished Granite|H|0|.|STONE|SAND",
        "aether_glass|Aether Glass|G|0|.|GLASS|LUMINITE_GEM",
        "mossbound_ruins|Mossbound Ruins|S|0|.|BR_MOSSY|FERN",
        "crumbling_masonry|Crumbling Masonry|S|0|.|BR_STONE|SAND",
        "cracked_flagstone|Cracked Flagstone|S|0|.|STONE|COBBLE",
        "sunworn_inscriptions|Sunworn Inscriptions|S|0|.|BR_SAND|SAND",
        "crypt_relief|Crypt Relief|S|0|.|BR_STONE|BONES",
        "broken_mosaic|Broken Mosaic|C|0|.|BR_CLAY|COBBLE",
        "fallen_rubble|Fallen Rubble|S|0|n|COBBLE|STONE",
        "damp_dungeon_wall|Damp Dungeon Wall|S|0|.|BR_MOSSY|CLAY",
        "reinforced_concrete|Reinforced Concrete|H|0|.|STONE|IRON_BAR",
        "riveted_steel|Riveted Steel|M|0|.|M_IRON|IRON_BAR",
        "oxidized_copper|Oxidized Copper|M|0|.|M_COPPER|CLAY",
        "diamond_tread|Diamond Tread|M|0|.|M_IRON|SAND",
        "ventilation_slats|Ventilation Slats|M|0|.|M_IRON|STICK",
        "hazard_plating|Hazard Plating|M|0|.|M_IRON|FL_YELLOW",
        "service_panel|Service Panel|M|0|.|M_IRON|COPPER_BAR",
        "signal_lights|Signal Lights|M|9|.|M_IRON|AMBER_GEM",
        "columnar_basalt|Columnar Basalt|H|0|n|SLATE|STONE",
        "obsidian|Obsidian|H|0|n|OBSIDIAN|0",
        "emberstone|Emberstone|H|8|n|REDROCK|COALS",
        "red_scoria|Red Scoria|S|0|n|REDROCK|SAND",
        "volcanic_ash|Volcanic Ash|E|0|n|SAND|COALS",
        "sulfur_crust|Sulfur Crust|E|0|n|SAND|FL_YELLOW",
        "lava_crust|Lava Crust|H|10|n|OBSIDIAN|RUBY_GEM",
        "black_tuff|Black Tuff|S|0|n|STONE|COALS",
        "blacksmith_hearth|Blacksmith Hearth|S|0|.|BR_CLAY|COALS",
        "dune_sand|Dune Sand|E|0|n|SAND|0",
        "red_badlands_clay|Red Badlands Clay|E|0|n|REDROCK|CLAY",
        "banded_sandstone|Banded Sandstone|S|0|n|REDROCK|BR_SAND",
        "carved_sandstone|Carved Sandstone|S|0|.|BR_SAND|STICK",
        "salt_crust|Salt Crust|E|0|n|SAND|SNOW",
        "adobe_brick|Adobe Brick|S|0|.|BR_CLAY|FIBER",
        "ochre_gravel|Ochre Gravel|E|0|n|SAND|COBBLE",
        "oasis_mosaic|Oasis Mosaic|C|0|.|BR_SAND|FL_BLUE",
        "wetland_peat|Wetland Peat|E|0|n|DIRT|FIBER",
        "tidal_mud|Tidal Mud|E|0|n|CLAY|DIRT",
        "river_gravel|River Gravel|E|0|n|COBBLE|CLAY",
        "reed_thatch|Reed Thatch|T|0|.|THATCH|REED",
        "driftwood|Driftwood|W|0|.|P_PALM|SAND",
        "coastal_limestone|Coastal Limestone|S|0|n|STONE|SAND",
        "shell_sand|Shell Sand|E|0|n|SAND|BONES",
        "algal_stone|Algal Stone|S|0|n|STONE|FERN",
        "rose_marble|Rose Marble|H|0|.|MARBLE|FL_RED",
        "emerald_marble|Emerald Marble|H|0|.|MARBLE|FERN",
        "polished_limestone|Polished Limestone|S|0|.|BR_SAND|STONE",
        "ornate_walnut|Ornate Walnut|W|0|.|P_CHERRY|GOLD_BAR",
        "jade_ceramic|Jade Ceramic|C|0|.|CLAY|FERN",
        "gilded_trim|Gilded Trim|M|0|.|M_GOLD|STICK",
        "ivory_fan_mosaic|Ivory Fan Mosaic|C|0|.|PLASTER|BONES",
        "blue_glazed_roof|Blue Glazed Roof|R|0|.|ROOF_BLUE|CLAY",
        "bronze_grate|Bronze Grate|M|0|.|M_COPPER|STICK",
        "clear_glass|Clear Glass|G|0|.|GLASS|0",
        "smoke_glass|Smoke Glass|G|0|.|GLASS|COALS",
        "rose_glass|Rose Glass|G|0|.|GLASS|FL_RED",
        "amber_glass|Amber Glass|G|0|.|GLASS|FL_YELLOW",
        "leaf_glass|Leaf Glass|G|0|.|GLASS|FERN",
        "sky_glass|Sky Glass|G|0|.|GLASS|FL_BLUE",
        "violet_glass|Violet Glass|G|0|.|GLASS|FL_WHITE",
        "frosted_glass|Frosted Glass|G|0|.|GLASS|SAND"
    };
    /** Those of the picture library come first; the rest are plain glass and need no pictures. */ static final int PICTURED = 100;
    static final int COUNT = LIST.length;
    private static final String[][] ROW = new String[COUNT][];
    /** Kinds: tool, hardness, least tier of the tool. S stone, H hard stone, W wood, E earth, M metal, R roof, T thatch, I ice, C tiles, X crystal, G glass. */
    private static final Map<Character, double[]> KINDS = Map.ofEntries(Map.entry('S', new double[]{1, 1.9, 1}), Map.entry('H', new double[]{1, 2.7, 2}), Map.entry('W', new double[]{2, 1.3, 0}), Map.entry('E', new double[]{3, .7, 0}), Map.entry('M', new double[]{1, 3.2, 2}),
        Map.entry('R', new double[]{1, 1.3, 0}), Map.entry('T', new double[]{0, .35, 0}), Map.entry('I', new double[]{1, .6, 0}), Map.entry('C', new double[]{1, 1.8, 1}), Map.entry('X', new double[]{1, 1.6, 1}), Map.entry('G', new double[]{0, .3, 0}));
    static {
        for (int m = 0; m < COUNT; m++) ROW[m] = LIST[m].split("\\|"); // names first: Items may ask for them while the rest is looked up
        for (int m = 0; m < COUNT; m++) {
            String[] p = ROW[m]; int id = LIB0 + m, l = Integer.parseInt(p[3]); if (l > 0) EMW[id] = (byte) l; else EMC[id] = (byte) -l;
            int[] f = FACE[number(p[5])]; FACE[id] = f != null ? f.clone() : new int[]{X_STONE, X_STONE, X_STONE, 0xffffff}; int[] c = MAT[number(p[5])]; MAT[id] = c != null ? c.clone() : new int[]{150, 146, 140};
        }
    }
    static {
        // what lets light through: kind, panes, share of its own body, colour given to the light
        see("clear_glass", CLEAR, true, 0, 0xf4fbf8); see("smoke_glass", CLEAR, true, 0, 0x8c8a90); see("rose_glass", CLEAR, true, 0, 0xf28a96); see("amber_glass", CLEAR, true, 0, 0xf6c25c); see("leaf_glass", CLEAR, true, 0, 0x8cd68c); see("sky_glass", CLEAR, true, 0, 0x86c4f4); see("violet_glass", CLEAR, true, 0, 0xbc92f0);
        see("frosted_glass", FROSTED, true, .16, 0xeef6f6); see("stained_glass", STAINED, true, .22, 0xc05a78); see("aether_glass", FROSTED, true, .34, 0xc8b4f4); see("frostveil_ice", FROZEN, false, .42, 0xb4e2f4); see("fractured_ice", FROZEN, false, .52, 0xc0e4f0); see("blue_ice_crystals", JEWEL, false, .40, 0x4c9cf0); see("polished_glassroot", JEWEL, false, .46, 0x3cc89c); see("bronze_grate", GRATE, true, 1, 0xffffff);
    }
    private static void see(String file, int how, boolean pane, double body, int tint) { int id = of(file); clear(id - LIB0, how, pane, body, tint); if (id - LIB0 >= PICTURED) { int[] f = FACE[id].clone(); f[3] = tint; FACE[id] = f; MAT[id] = new int[]{tint >> 16 & 255, tint >> 8 & 255, tint & 255}; } }
    static void ready() { }
    static String name(int id) { return ROW[id - LIB0][1]; }
    static char kind(int id) { return ROW[id - LIB0][2].charAt(0); }
    static int tool(int id) { return (int) KINDS.get(kind(id))[0]; }
    static double hardness(int id) { return KINDS.get(kind(id))[1]; }
    static int tier(int id) { return (int) KINDS.get(kind(id))[2]; }
    /** What it is made of: four of the first, one of the second. */
    static int[] recipe(int id) { String[] p = ROW[id - LIB0]; return p[6].equals("0") ? new int[]{number(p[5]), 4} : new int[]{number(p[5]), 4, number(p[6]), 1}; }
    /** The item with this file name. */
    static int of(String file) { for (int m = 0; m < COUNT; m++) if (ROW[m][0].equals(file)) return LIB0 + m; throw new IllegalArgumentException("no material " + file); }
    static int number(String field) {
        for (Class<?> c : new Class<?>[]{Blocks.class, Items.class}) try { return c.getField(field).getInt(null); } catch (NoSuchFieldException ignored) { } catch (IllegalAccessException e) { throw new IllegalStateException(e); }
        throw new IllegalArgumentException("no block or item " + field);
    }

    // ------------------------------------------------------------ pictures
    /** First texture layer of the library, and how many there are; 0 while its pictures are missing. */
    static int first, layers;
    private static Path file(int m, String map) { return Pictures.dir.resolve("library").resolve(ROW[m][0]).resolve(map + ".png"); }
    static boolean there() { for (int m = 0; m < PICTURED; m++) if (!Files.isRegularFile(file(m, "basecolor"))) { Log.info("material library: no pictures for " + ROW[m][0] + ", the library borrows those of other blocks"); return false; } return true; }
    /** Gives every material its layer. Bark shows the rings of the tree at its ends. */
    static void place(int layer) { first = layer; layers = PICTURED; for (int m = 0; m < PICTURED; m++) { boolean bark = ROW[m][4].equals("b"); FACE[LIB0 + m] = new int[]{bark ? X_LOGTOP : layer + m, layer + m, bark ? X_LOGTOP : layer + m, 0xffffff}; } }
    private static Img load(int m, String map) { Img a = Pictures.load(file(m, map)); if (a == null) throw new IllegalStateException("cannot read material " + file(m, map)); return a; }
    /** Colour with height in the fourth channel, at this size; crevices are a little darker, as the game does with its own. Also notes the mean colour. */
    static byte[] colour(int m, int size) {
        Img c = Pictures.scale(load(m, "basecolor"), size, size), h = Pictures.scale(load(m, "height"), size, size), o = Pictures.scale(load(m, "orm"), size, size); byte[] d = new byte[size * size * 4]; long[] sum = new long[3];
        for (int i = 0; i < c.p.length; i++) { double ao = .55 + .45 * (o.p[i] >> 16 & 255) / 255; for (int k = 0; k < 3; k++) { int v = (int) Math.round((c.p[i] >> 16 - 8 * k & 255) * ao); d[i * 4 + k] = (byte) v; sum[k] += v; } d[i * 4 + 3] = (byte) (h.p[i] & 255); }
        MAT[LIB0 + m] = new int[]{(int) (sum[0] / c.p.length), (int) (sum[1] / c.p.length), (int) (sum[2] / c.p.length)}; return d;
    }
    /** What Surfaces.map makes for the painted blocks: slope across and down, roughness, glow. The library's normals point up the picture, the game's down. */
    static byte[] surface(int m, int size) {
        Img n = Pictures.scale(load(m, "normal"), size, size), o = Pictures.scale(load(m, "orm"), size, size), e = Files.isRegularFile(file(m, "emissive")) ? Pictures.scale(load(m, "emissive"), size, size) : null; byte[] d = new byte[size * size * 4];
        for (int i = 0; i < n.p.length; i++) { d[i * 4] = (byte) (n.p[i] >> 16); d[i * 4 + 1] = (byte) (255 - (n.p[i] >> 8 & 255)); d[i * 4 + 2] = (byte) (o.p[i] >> 8); if (e != null) { int q = e.p[i]; d[i * 4 + 3] = (byte) Math.max(q >> 16 & 255, Math.max(q >> 8 & 255, q & 255)); } }
        return d;
    }
    static void looks(int[] k) { for (int m = 0; m < layers; m++) k[first + m] = 120 | (EMW[LIB0 + m] + EMC[LIB0 + m] > 0 ? Renderer.GLOW_FIRE : 0); }
}
