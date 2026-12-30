package hp;

import static hp.Blocks.*;

import java.util.*;

/**
 * Dresses buildings in the material library. What is built stays as it was planned; only the material of its blocks, slabs and stairs is
 * exchanged, and only where nearly every piece of that material can follow, so no wall is left in two minds. Worlds of the WILDS generator only.
 */
final class Dressing {
    private Dressing() { }
    /** Per kind of building: old block = what may stand in its place, one of them for the whole building ("-" keeps the old one), then after ":" what is worked in here and there. */
    private static final Map<String, String> RULES = Map.ofEntries(
        Map.entry("town", "COBBLE=-,fieldstone,fieldstone BR_STONE=-,hewn_limestone,gothic_ashlar BR_SLATE=-,gothic_ashlar,polished_granite PLASTER=-,lime_plaster MARBLE=-,pearl_marble,polished_limestone P_OAK=-,weathered_oak P_BIRCH=-,carved_silverwood P_CHERRY=-,ornate_walnut P_PALM=-,driftwood LOG_OAK=-,smoked_oak_beams BR_SAND=-,carved_sandstone,banded_sandstone,adobe_brick BR_CLAY=-,adobe_brick THATCH=-,reed_thatch ROOF_RED=terracotta_pantiles ROOF_BLUE=blue_slate ROOF_TEAL=blue_glazed_roof"),
        Map.entry("gothic", "COBBLE=fieldstone,gothic_ashlar BR_STONE=gothic_ashlar:trefoil_frieze BR_SLATE=gothic_ashlar:gargoyle_relief PLASTER=lime_plaster,cathedral_tracery MARBLE=midnight_marble,cathedral_tracery P_OAK=darkwood_panels LOG_OAK=smoked_oak_beams BR_SAND=hewn_limestone BR_CLAY=lane_cobblestone ROOF_RED=scalloped_black_slate ROOF_BLUE=scalloped_black_slate ROOF_TEAL=scalloped_black_slate"),
        Map.entry("bright", "COBBLE=polished_limestone,fieldstone BR_STONE=polished_limestone,pearl_marble:enchanted_masonry BR_SLATE=polished_granite PLASTER=-,lime_plaster MARBLE=pearl_marble:gold_inlaid_stone P_OAK=carved_silverwood P_BIRCH=carved_silverwood P_CHERRY=ornate_walnut BR_SAND=polished_limestone,ivory_fan_mosaic BR_CLAY=jade_ceramic,rose_marble ROOF_RED=blue_glazed_roof ROOF_BLUE=blue_glazed_roof ROOF_TEAL=blue_glazed_roof"),
        Map.entry("ruin", "COBBLE=-,fieldstone BR_STONE=crumbling_masonry:mossbound_ruins BR_MOSSY=mossbound_ruins BR_SLATE=-,cracked_flagstone P_OAK=weathered_oak LOG_OAK=-,decaying_heartwood BR_SAND=sunworn_inscriptions,carved_sandstone MARBLE=-,cathedral_tracery"),
        Map.entry("CASTLE", "COBBLE=-,fieldstone BR_STONE=-,gothic_ashlar,hewn_limestone:gargoyle_relief BR_SLATE=-,gothic_ashlar P_OAK=darkwood_panels,weathered_oak MARBLE=-,midnight_marble"),
        Map.entry("INN", "COBBLE=fieldstone P_OAK=-,weathered_oak PLASTER=lime_plaster LOG_OAK=smoked_oak_beams"), Map.entry("FARM", "COBBLE=fieldstone P_OAK=weathered_oak PLASTER=lime_plaster"),
        Map.entry("LIGHT", "COBBLE=coastal_limestone BR_STONE=coastal_limestone,polished_limestone P_OAK=driftwood P_PALM=driftwood"), Map.entry("WATCH", "COBBLE=-,fieldstone BR_STONE=-,hewn_limestone,crumbling_masonry P_OAK=weathered_oak"),
        Map.entry("VILLA", "MARBLE=pearl_marble,rose_marble,emerald_marble P_CHERRY=-,ornate_walnut P_BIRCH=-,carved_silverwood"), Map.entry("SHRINE", "MARBLE=-,pearl_marble BR_STONE=-,trefoil_frieze"),
        Map.entry("TOMB", "BR_STONE=gothic_ashlar:crypt_relief BR_SLATE=gothic_ashlar:crypt_relief MARBLE=midnight_marble"), Map.entry("CHAPEL", "BR_STONE=gothic_ashlar:cathedral_tracery BR_SLATE=gothic_ashlar MARBLE=cathedral_tracery P_OAK=darkwood_panels"),
        Map.entry("CRYPT", "BR_MOSSY=damp_dungeon_wall COBBLE=cracked_flagstone MARBLE=crypt_relief"), Map.entry("FORT", "BR_STONE=crumbling_masonry BR_MOSSY=mossbound_ruins COBBLE=cracked_flagstone"),
        Map.entry("TEMPLE", "BR_SAND=carved_sandstone:sunworn_inscriptions MARBLE=broken_mosaic,oasis_mosaic"), Map.entry("FORGE", "BR_SLATE=black_tuff:emberstone COBBLE=blacksmith_hearth,columnar_basalt M_COPPER=oxidized_copper"),
        Map.entry("TOWER", "MARBLE=pearl_marble P_BIRCH=carved_silverwood BR_SLATE=gothic_ashlar:runic_tiles"),
        Map.entry("BUNKER", "BR_SLATE=reinforced_concrete:service_panel BR_STONE=diamond_tread M_IRON=riveted_steel:signal_lights,ventilation_slats,hazard_plating"));
    private record Swap(int[] whole, int[] here) { }
    private static final Map<String, Map<Integer, Swap>> READ = new HashMap<>();
    static {
        for (var e : RULES.entrySet()) { Map<Integer, Swap> m = new HashMap<>(); for (String s : e.getValue().split(" ")) { int q = s.indexOf('='); String[] p = s.substring(q + 1).split(":"); m.put(Library.number(s.substring(0, q)), new Swap(items(p[0]), p.length > 1 ? items(p[1]) : new int[0])); } READ.put(e.getKey(), m); }
    }
    private static int[] items(String s) { return Arrays.stream(s.split(",")).mapToInt(n -> n.equals("-") ? 0 : Library.of(n)).toArray(); }

    /** Can this voxel keep its form in another material? */ private static boolean fits(int v) { int s = shape(v); return s == S_CUBE || s == S_SLAB || s >= S_STAIR && s < S_STAIR + 4; }
    private static int pick(int[] l, double h) { return l[Math.min(l.length - 1, (int) (h * l.length))]; }
    private static String kind(Gen.Feature f) {
        if (f.town != null) { Town.Site s = f.town.site; if (s.size < Town.LARGE) return "town"; return switch (Math.floorMod(s.seed, 3)) { case 0 -> "town"; case 1 -> "gothic"; default -> "bright"; }; }
        if (f.dungeon != null) return f.dungeon.site.type.name(); if (f.place == null) return "town"; Place.Type t = f.place.site.type; return READ.containsKey(t.name()) ? t.name() : "ruin";
    }
    /** The materials chosen for a building: old block to library item. Houses of one town mostly agree. */
    private static Map<Integer, Integer> choose(Noise n, Map<Integer, Swap> rules, int[] all, int[] odd, int x, int z, int tx, int tz) {
        Map<Integer, Integer> to = new HashMap<>(); for (var e : rules.entrySet()) { int id = e.getKey(); if (all[id] == 0 || odd[id] * 7 > all[id]) continue; boolean own = n.hash(x, z, 811 + id) < .35; int m = pick(e.getValue().whole, own ? n.hash(x, z, 821 + id) : n.hash(tx, tz, 831 + id)); if (m > 0) to.put(id, m); } return to;
    }
    /** Dresses a building that will stand at x, z. */
    static void dress(Gen g, Gen.Feature f, Blueprint b, int x, int z) {
        Map<Integer, Swap> rules = READ.get(kind(f)); if (rules == null) return; int[] all = new int[256], odd = new int[256]; for (int[] c : b.cells) { int id = c[3] & 255; all[id]++; if (!fits(c[3])) odd[id]++; }
        Map<Integer, Integer> to = choose(g.N, rules, all, odd, x, z, f.x, f.z); if (to.isEmpty()) return;
        for (int[] c : b.cells) { Integer m = to.get(c[3] & 255); if (m == null || !fits(c[3])) continue; int[] here = rules.get(c[3] & 255).here; double h = here.length == 0 ? 1 : g.N.hash(x + c[0] + c[1] * 31, z + c[2], 841); c[3] = form(h < .045 && shape(c[3]) == S_CUBE ? pick(here, h / .045) : m, shape(c[3])); }
    }
    /** The same for the rooms of a dungeon, once they are finished. */
    static void dress(Gen g, Dungeon d, Dungeon.Vol v) {
        Map<Integer, Swap> rules = READ.get(d.site.type.name()); if (rules == null) return; int[] all = new int[256], odd = new int[256]; for (short q : v.v) if (q != (short) Dungeon.NONE) { int id = q & 255; all[id]++; if (!fits(q & 0xffff)) odd[id]++; }
        Map<Integer, Integer> to = choose(g.N, rules, all, odd, d.site.x, d.site.z, d.site.x, d.site.z); for (int i = 0; i < v.v.length; i++) { int q = v.v[i] & 0xffff; if (v.v[i] == (short) Dungeon.NONE || v.r[i] != 0) continue; int id = q & 255; if (id == d.site.type.floor && i + 1 < v.v.length && KIND[v.v[i + 1] & 255] == K_CUBE) id = d.site.type.wall; /* floor stones that mend a wall look like the wall */ Integer m = to.get(id); if (m == null || !fits(q)) continue; int[] here = rules.get(id).here; double h = here.length == 0 ? 1 : g.N.hash(i, d.site.x, 851); v.v[i] = (short) form(h < .045 && shape(q) == S_CUBE ? pick(here, h / .045) : m, shape(q)); }
    }
}
