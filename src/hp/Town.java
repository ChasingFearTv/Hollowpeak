package hp;

import static hp.Blocks.*;

import java.util.*;

/**
 * Plans a whole village: a square with a centrepiece and market stalls, the main hall, streets that follow the land,
 * and houses with their doors to the street. Every village has a smith, a farmer, an enchanter and an inn or a market;
 * what else is there differs from place to place.
 */
public final class Town {
    /** Where a village lies and what it is called. Cheap to work out, so the map and the start search can ask for many. */
    public static final class Site { /** Who built it, by Town.FOLK; -1 in worlds of older versions. */ public int folk = -1;
        public int x, y, z, size, bio; public double radius; public String name; public Planet.State state; Houses.Style style; int seed; /** Who troubles the town, and the way to where they live, as an angle from east over south. */ public Actor.Kind foe; double lair;
        /** For example "Market town of the Duchy of Hallmere". */ public String about() { String s = size == 0 ? "small " + style.town() : size == LARGE ? "great " + style.town() : style.town(); return Character.toUpperCase(s.charAt(0)) + s.substring(1) + " of the " + state.full(); }
    }
    /** Trying this many places per grid cell, the flattest wins. */
    private static boolean bioCourt(int b) {return b==22 || b==26;}
    /** The size of a large town: districts inside ring roads, seventy houses and more. */ static final int LARGE = 3;
    /** Blocks of four by four cells may hold one large town, never at their rim, so two never meet. */
    static boolean largeCell(Gen g, int gx, int gz) {
        int bx = Math.floorDiv(gx, 4), bz = Math.floorDiv(gz, 4); return g.S.wilds && g.N.hash(bx, bz, 720) < .95 && Math.floorMod(gx, 4) == (g.N.hash(bx, bz, 721) < .5 ? 1 : 2) && Math.floorMod(gz, 4) == (g.N.hash(bx, bz, 722) < .5 ? 1 : 2);
    }
    /** The town of a cell. Those that would touch a large town next door give way to it. */
    static Site place(Gen g, int gx, int gz) {
        if (!g.S.wilds) return find(g, gx, gz);
        if (largeCell(g, gx, gz)) { Site s = large(g, gx, gz); if (s != null) return s; }
        Site s = find(g, gx, gz); if (s == null) return null;
        for (int i = -1; i <= 1; i++) for (int j = -1; j <= 1; j++) if ((i != 0 || j != 0) && largeCell(g, gx + i, gz + j)) { Site b = g.site(gx + i, gz + j); if (b != null && b.size == LARGE && Math.hypot(b.x - s.x, b.z - s.z) < b.radius + s.radius + 45) return null; }
        return s;
    }
    /** The widest piece of gentle, dry land in the middle of the cell, or null. */
    private static Site large(Gen g, int gx, int gz) {
        int C = g.spacing(); Noise.Rng R = new Noise.Rng((int) (long) (g.N.hash(gx, gz, 723) * 4e9)); Gen.Col c = new Gen.Col(); double score = 7; int X = 0, Z = 0, bio = 0; double top = 0;
        next: for (int t = 0; t < 44; t++) {
            int x = (int) Math.floor((gx + .22 + .56 * R.next()) * C), z = (int) Math.floor((gz + .22 + .56 * R.next()) * C); g.column(x, z, c); if (c.h < SEA + 4 || c.edge < 14 || c.mm > .06) continue; double h = c.h, sum = 0; int b = c.bio, wet = 0;
            for (int ring = 0; ring < 4; ring++) for (int i = 0; i < 8; i++) { double a = i * .7854 + ring * .39, d = new double[]{20, 62, 105, 150}[ring]; g.column(x + StrictMath.cos(a) * d, z + StrictMath.sin(a) * d, c); if (c.h < SEA + 2 || c.edge < 4) { if (ring == 0) continue next; wet++; } else { double k = Math.abs(c.h - h); if (ring == 0 && k > 5) continue next; sum += k / (8 * (1 + ring * .35)); } }
            double s = sum * .42 + wet * .5; if (wet > 7 || s >= score) continue; for (double[] q : g.chasmsNear(x, z, 230)) if (Math.hypot(q[0] - x, q[1] - z) < q[2] + 175) continue next; // a needle of rock slips through so few points: look again, every fourteen metres
            int steep = 0; for (double d = 28; d < 165; d += 14) { int n = (int) (d * 6.283 / 14); for (int i = 0; i < n; i++) { double q = i * 6.283 / n; g.column(x + StrictMath.cos(q) * d, z + StrictMath.sin(q) * d, c); if (c.h > h + 7 + d * .07 || c.h < h - 9 - d * .07) steep += d < 90 ? 2 : 1; } }
            if (steep > 100) continue; s += steep * .05; if (s >= score) continue; score = s; X = x; Z = z; bio = b; top = h;
        }
        if (score >= 7) return null; Site s = new Site(); s.x = X; s.z = Z; s.y = (int) Math.floor(top - .5); s.bio = bio; s.size = LARGE; s.radius = 170; s.seed = (int) (g.N.hash(gx, gz, 704) * 2e9); s.style = Houses.style(bio, s.y > SEA + 62); if (bioCourt(bio)) s.style = Houses.COURT; if (s.style == Houses.STEPPE || s.style == Houses.CAMP) s.style = Houses.VALE; settled(g, s); return s;
    }
    static Site find(Gen g, int gx, int gz) {
        int C = g.spacing(); Noise.Rng R = new Noise.Rng((int) (long) (g.N.hash(gx, gz, 700) * 4e9)); Gen.Col c = new Gen.Col(); Site best = null; double score = 7.5; int tries = g.S.style.villages*(g.S.frontier?2:1); if (g.N.hash(gx, gz, 705) > (g.S.frontier?.97:.84)) return null;
        for (int t = 0; t < tries && score > 2.4; t++) {
            int x = (int) Math.floor((gx + .14 + .72 * R.next()) * C), z = (int) Math.floor((gz + .14 + .72 * R.next()) * C); g.column(x, z, c); if (c.h < SEA + 3 || c.edge < 9 || c.mm > .12) continue; double h = c.h, rg = 0, far = 0; int bio = c.bio, wet = 0;
            for (int i = 0; i < 8 && rg < 6; i++) { double a = i * .7854; g.column(x + StrictMath.cos(a) * 18, z + StrictMath.sin(a) * 18, c); if (c.h < SEA + 1.5) rg = 99; rg = Math.max(rg, Math.abs(c.h - h)); } if (rg > 5.5) continue;
            for (int i = 0; i < 8; i++) { double a = i * .7854 + .39; g.column(x + StrictMath.cos(a) * 44, z + StrictMath.sin(a) * 44, c); if (c.h < SEA + 2 || c.edge < 3) wet++; else far += Math.abs(c.h - h) / 8; } double s = rg + far * .55 + wet * .45; if (s >= score || wet > 3) continue;
            boolean bad = false; for (double[] q : g.chasmsNear(x, z, 90)) bad |= Math.hypot(q[0] - x, q[1] - z) < q[2] + 60; if (bad) continue; /* craters and the pools of floating islands keep away from villages themselves */
            score = s; best = new Site(); best.x = x; best.z = z; best.y = (int) Math.floor(h - .5); best.bio = bio;
        }
        if (best == null) return null; double k = g.N.hash(gx, gz, 703); best.size = score > 5.5 ? 0 : k < .12 ? 0 : k < .52 ? 1 : 2; best.radius = 64 + best.size * 18; best.seed = (int) (g.N.hash(gx, gz, 704) * 2e9); best.style = Houses.style(best.bio, best.y > SEA + 62); if(g.S.frontier) { if(k<.19) {best.style=Houses.CAMP; best.size=0; best.radius=64;} else if(k>.80 || bioCourt(best.bio)) best.style=Houses.COURT; } settled(g, best); return best;
    }
    /** The same place as Rust found it: Site.numbers in build/sites.rs. */
    static Site read(Gen g, Core.Numbers n) { Site s = new Site(); s.x = n.i(); s.y = n.i(); s.z = n.i(); s.size = n.i(); s.bio = n.i(); s.radius = n.d(); s.seed = n.i(); s.style = Houses.ALL[n.i()]; s.foe = Actor.Kind.values()[n.i()]; s.lair = n.d(); s.folk = n.i(); s.state = g.S.planet.state(s.x, s.z, null); s.name = name(s.seed); return s; }
    /** Its state, its name and who troubles it. */
    private static void settled(Gen g, Site best) {
        best.state = g.S.planet.state(best.x, best.z, null); best.name = name(best.seed); double danger = g.N.hash(best.x, best.z, 709); best.foe = switch (best.bio) { case 7, 8, 9 -> danger < .6 ? Actor.Kind.WOLF : Actor.Kind.BONELING; case 4, Gen.BADLANDS -> danger < .5 ? Actor.Kind.BONELING : Actor.Kind.GRUK; case Gen.MARSH, Gen.ELDER, 1, 6 -> danger < .5 ? Actor.Kind.GLOB : Actor.Kind.BONELING; default -> danger < .7 ? Actor.Kind.GRUK : Actor.Kind.BONELING; }; best.lair = g.N.hash(best.x, best.z, 710) * Math.PI * 2;
    }
    static final String[] FIRST = {"Amber", "Alder", "Ash", "Bell", "Bramble", "Briar", "Clay", "Cloud", "Copper", "Crow", "Dawn", "Dove", "Elm", "Ember", "Fern", "Fox", "Frost", "Gold", "Hazel", "Heron", "Honey", "Lark", "Lantern", "Maple", "Mill", "Moon", "Moss", "Oak", "Otter", "Pearl", "Plum", "Raven", "Reed", "Rose", "Rowan", "Silver", "Star", "Stone", "Swan", "Thistle", "Willow", "Winter", "Wren", "Yarrow"}, LAST = {"bury", "brook", "bridge", "cross", "dell", "fall", "field", "ford", "gate", "glen", "haven", "hollow", "holm", "march", "mere", "mill", "mouth", "rest", "stead", "ton", "vale", "watch", "well", "wick"};
    static String name(int s) { Random r = new Random(s); r.nextInt(); return FIRST[r.nextInt(FIRST.length)] + LAST[r.nextInt(LAST.length)]; }

    // ------------------------------------------------------------ the full plan
    /** One building where it stands. x and z are the ground in front of its door, y is the floor level. */
    /** What the people here are afraid of, and the walls they built because of it. */ public final Actor.Kind foe; /** The way to where they live, as an angle from east over south. */ public final double lair; Ward ward; /** Where chimneys smoke. */ final ArrayList<double[]> smoke = new ArrayList<>(); Gen gen() { return g; }
    /** Everybody here has a name of their own. */
    String name(int[] n, int i) { String s = called(n, i); return (n[i + 8] >> 20) > 0 ? Lizard.name(site.seed, n[i] * 3 + n[i + 2], true, s) : Job.of(n[i + 7]) == Job.RULER ? title(Mob.lady(Job.RULER, n[i + 8])) + " " + s : s; }
    /** What the ruler of such a town is called. */ private String title(boolean lady) { Houses.Style s = site.style; return s == Houses.HILL ? lady ? "Countess" : "Count" : s == Houses.PINE ? "Jarl" : s == Houses.DESERT ? "Vizier" : s == Houses.BLOSSOM ? lady ? "Princess" : "Prince" : s == Houses.FEN ? "Reeve" : s == Houses.STEPPE ? lady ? "Khatun" : "Khan" : s == Houses.GROVE ? "Warden" : lady ? "Lady" : "Lord"; }
    private String ruler; /** Who rules here, or "" in small places without a manor. */ public String ruler() { if (ruler == null) { String s = ""; for (int[] n : f.npcs) if (Job.of(n[7]) == Job.RULER) s = name(n, 0); ruler = s; } return ruler; }
    /** Everybody who lives here, as in Chunk.npcs. */ List<int[]> folk() { return f.npcs; }
    /** The door of the house this bed stands in, or null. */ double[] door(int bx, int bz) { for (Lot l : lots) if (bx >= l.x0 && bx <= l.x1 && bz >= l.z0 && bz <= l.z1) return new double[]{l.x + .5, l.y, l.z + .5}; return null; }
    private String called(int[] n, int i) {
        int at = 0; for (int[] q : f.npcs) { if (q[0] == n[i] && q[1] == n[i + 1] && q[2] == n[i + 2]) break; at++; } int N = Mob.NAMES.length, step = new int[]{7, 11, 13, 17, 19, 23}[Math.floorMod(site.seed, 6)]; return Mob.NAMES[Math.floorMod(site.seed / 7 + at * step, N)] + (at < N ? "" : " " + (at / N == 1 ? "the Younger" : "the Third"));
    }
    /** Several of the town's enemy. */ public String many() { return switch (foe) { case WOLF -> "Wolves"; case BONELING -> "Bonelings"; case GLOB -> "Globs"; default -> "Gruks"; }; }
    /** What people here tell about their walls, their enemy and their past. */
    public String tale(int n) {
        String way = Watch.of(lair), wall = ward == null ? "watch" : ward.level == 2 ? "wall" : ward.level == 1 ? "palisade" : "fence"; Random q = new Random(site.x * 73L ^ site.z * 19L); String who = Mob.NAMES[q.nextInt(Mob.NAMES.length)]; int years = 40 + q.nextInt(300);
        String[] why = switch (foe) { case WOLF -> new String[]{"When the deer move on, the wolves in the " + way + " come for our sheep. Hunger, not spite.", "Leave the deer in the " + way + " alone. A fed wolf stays away from the " + wall + ".", "Hear them in the " + way + "? A thin winter for wolves is a bad one for us."};
            case BONELING -> new String[]{"There was a battle in the " + way + " once. Nobody buried the dead, so now they walk.", "The bonelings come from the " + way + ". They still think the war is on.", "They want nothing from us. They only follow their last order, the poor things."};
            case GLOB -> new String[]{"Globs love warmth. Every lamp we light calls them up from the " + way + ".", "The wet ground in the " + way + " breeds globs. Dry feet, safe feet.", "A glob is only hungry water. The " + wall + " keeps the water out."};
            default -> new String[]{"The gruks in the " + way + " plant nothing, so they come for our grain.", "One gruk is a thief. Five are a raid. Count before you draw.", "Their chief in the " + way + " wants this " + wall + " down. It has held so far."}; };
        String[] past = {who + " drove in the first post here " + years + " years ago. The " + wall + " came after the first raid.", "The gates close at dusk. Knock, and the guards let you in.", "If the bell rings, get indoors, or draw a blade and come to the gate."}; return Math.floorMod(n, 2) == 0 ? why[Math.floorMod(n / 2, 3)] : past[Math.floorMod(n / 2, 3)];
    }
    static final class Lot { Houses.Plan p; /** 1 to 5 when lizard folk live here, see Lizard. */ int scaly; int x, y, z, x0, x1, z0, z1; }
    public final Site site; final ArrayList<Lot> lots = new ArrayList<>(); /** Good places to stand and talk. */ public final ArrayList<double[]> spots = new ArrayList<>(); final int plaza;
    private final Gen g; private final Gen.Feature f; private final Random r; private final Houses draw; private final ArrayList<double[]> road = new ArrayList<>(); private final ArrayList<ArrayList<double[]>> streets = new ArrayList<>(); private final ArrayList<int[]> fields = new ArrayList<>(); private final HashMap<Long, double[]> land = new HashMap<>(); private final Gen.Col c = new Gen.Col();
    private final ArrayList<int[]> fieldWork = new ArrayList<>();

    /** A town that build/town.rs has planned, from what Town.numbers says there. */
    Town(Gen g, Site s, Gen.Feature f, Core.Numbers n) {
        this.g = g; site = s; this.f = f; r = null; draw = null; plaza = g.S.realms ? new int[]{8, 11, 13, 17}[s.size] : 10 + s.size; f.town = this; foe = s.foe; s.y = n.i(); lair = n.d(); mixed = n.i() != 0;
        for (int k = n.i(); k > 0; k--) { Lot l = new Lot(); l.p = new Houses.Plan(); l.p.job = Job.of(n.i()); l.scaly = n.i(); l.x = n.i(); l.y = n.i(); l.z = n.i(); l.x0 = n.i(); l.z0 = n.i(); l.x1 = n.i(); l.z1 = n.i(); for (int i = n.i(); i > 0; i--) l.p.beds.add(n.i(4)); lots.add(l); }
        for (int k = n.i(); k > 0; k--) spots.add(n.d(3)); for (int k = n.i(); k > 0; k--) smoke.add(n.d(3)); int level = n.i(); ward = level < 0 ? null : new Ward(this, level, n); realm = g.S.realms ? new Realm(n.i(), n.i(), rows(n, 3), rows(n, 4)) : null;
    }
    private static List<int[]> rows(Core.Numbers n, int wide) { ArrayList<int[]> l = new ArrayList<>(); for (int k = n.i(); k > 0; k--) l.add(n.i(wide)); return l; }
    /** What only the settlements of realms have (core/src/realm/town.rs): finished buildings and their rooms, quarters (name, x, z) and sights (kind, x, y, z). */
    public record Realm(int buildings, int rooms, List<int[]> quarters, List<int[]> sights) { }
    /** Null in worlds of older versions. */ public final Realm realm; static final String[] FOLK = {"Greenwake", "Starfall", "Thornwatch", "Ashenveil", "Blackharbor", "Frostbell"}, QUARTERS = {"Market", "Upper Ward", "Temple Rise", "Foundry", "Farm Belt", "Green", "Fields", "Craft Row"}, TIERS = {"Hamlet", "Village", "Town", "Large town"};
    /** build/town.rs does the same: change both. */
    Town(Gen g, Site s, Gen.Feature f) {
        realm = null;
        this.g = g; site = s; this.f = f; r = new Random(s.seed); draw = new Houses(s.style, r, s.state.a, s.state.b); plaza = 10 + s.size; f.x = s.x; f.y = s.y; f.z = s.z; f.town = this;
        double danger = g.N.hash(s.x, s.z, 709); foe = s.foe; Dungeon.Site den = g.deep(0, Math.floorDiv(s.x, g.spacing()), Math.floorDiv(s.z, g.spacing())); lair = den == null ? s.lair : Math.atan2(den.z - s.z, den.x - s.x); int level = Math.max(0, Math.min(2, s.size + (danger * 7 % 1 < (s.bio == 7 || s.bio == 8 || s.bio == Gen.BADLANDS || s.bio == Gen.MARSH ? .6 : .4) ? 1 : danger * 7 % 1 > .85 && s.size == 1 ? -1 : 0))); Houses.Plan mid = draw.centre(s.style == Houses.BLOSSOM ? r.nextInt(3) + 2 : r.nextInt(5)); double hall = square(mid); int n = s.size == LARGE ? 6 : 3 + (s.size > 0 ? 1 : 0) + (s.size > 1 && r.nextBoolean() ? 1 : 0); for (int i = 0; i < n; i++) street(s.x + .5, s.z + .5, hall + 6.2832 * (i + 1) / (n + 1) + (r.nextDouble() - .5) * .35, plaza - 1, s.size == LARGE ? 122 + r.nextInt(12) : 36 + s.size * 17 + r.nextInt(8)); if (s.size == LARGE) { ring(56); ring(102); for (int i = 0; i < 12; i++) branch(); } else if (s.size > 0) for (int i = 0; i < s.size * 2 + 1; i++) branch();
        stalls(); for (Job j : people()) settle(j); staff(); for (Lot l : new ArrayList<>(lots)) if (l.p.job == Job.FARMER && !l.p.beds.isEmpty()) farm(l, 2 + r.nextInt(2)); if (s.size >= 2) manor(); share();
        Ward w = new Ward(this, f, draw, r, level); ArrayList<double[]> ways = new ArrayList<>(road); for (Lot l : lots) ways.add(new double[]{l.x + .5, l.z + .5}); if (w.plan(new ArrayList<>(streets.subList(0, Math.min(n, streets.size()))), ways, fields)) { ward = w; for (double[] q : w.gatehouses()) { double gl = Math.hypot(q[2] - q[0], q[3] - q[1]); ArrayList<double[]> through = new ArrayList<>(); for (double d = 0; d <= gl; d += 1.4) through.add(new double[]{q[0] + (q[2] - q[0]) * d / gl, q[1] + (q[3] - q[1]) * d / gl}); double best = 1e9; double[] to = {s.x + .5, s.z + .5}; for (double[] p : road) { double d = Math.hypot(p[0] - q[0], p[1] - q[1]); if (d < best) { best = d; to = p; } } double in = Math.hypot(to[0] - q[0], to[1] - q[1]); for (double d = 0; d < in; d += 1.4) through.add(new double[]{q[0] + (to[0] - q[0]) * d / in, q[1] + (to[1] - q[1]) * d / in}); gateways.addAll(through); } w.build(); }
        lamps(); for (Lot l : lots) { f.stamp(g, l.p.b, l.x, l.y, l.z); for (int[] q : l.p.smoke) smoke.add(new double[]{l.x + q[0] + .5, l.y + q[1] + .8, l.z + q[2] + .5}); } paint(); residents(); clear();
    }
    double[] at(int x, int z) { return land.computeIfAbsent(Settle.key(x, z), k -> { g.column(x + .5, z + .5, c); return new double[]{c.h, c.edge}; }); }
    double h(double x, double z) { return at((int) Math.floor(x), (int) Math.floor(z))[0]; }
    int floor(double x, double z) { return (int) Math.floor(h(x, z) - .5) + 1; }

    /** The trades of this village, most needed first. */
    private List<Job> people() {
        ArrayList<Job> l = new ArrayList<>(List.of(Job.SMITH, Job.ENCHANTER, Job.FARMER)); if (site.size > 0) l.add(2, Job.INNKEEPER); if (site.style == Houses.FEN && r.nextBoolean()) l.add(Job.FISHER); if (site.style == Houses.HILL && r.nextBoolean()) l.add(Job.MINER); l.add(1, Job.GUARD);
        if (g.S.wilds && lots.stream().noneMatch(q -> q.p.job == Job.MERCHANT)) l.add(0, Job.MERCHANT); // no room for the stall by the square
        List<Job> useful = Job.of(1, r), pretty = Job.of(2, r); int a = 2 + site.size * 3, b = 1 + site.size * 2, homes = 2 + site.size * 4; int i = 0, k = 0; while (a + b + homes > 0) { int q = r.nextInt(a + b + homes); if (q < a) { a--; if (i < useful.size()) { Job j = useful.get(i++); if (!l.contains(j)) l.add(j); } } else if (q < a + b) { b--; if (k < pretty.size()) l.add(pretty.get(k++)); } else { l.add(Job.VILLAGER); homes--; } } if (site.size > 0 && r.nextBoolean()) l.add(Job.FARMER);
        if (site.size == LARGE) { // every trade there is, the busy ones more than once, and streets of homes
            for (Job j : Job.of(1, r)) if (!l.contains(j)) l.add(j); for (Job j : Job.of(2, r)) if (!l.contains(j)) l.add(j);
            l.addAll(List.of(Job.INNKEEPER, Job.SMITH, Job.GUARD, Job.BAKER, Job.TAILOR, Job.GUARD, Job.CARPENTER, Job.MASON, Job.INNKEEPER, Job.HERBALIST, Job.GUARD, Job.FARMER, Job.FARMER)); int families = 42 + r.nextInt(14); for (int q = 0; q < families; q++) l.add(Math.min(l.size(), 12 + r.nextInt(l.size())), Job.VILLAGER);
        }
        return l;
    }

    // ------------------------------------------------------------ square and streets
    boolean overlaps(int x0, int z0, int x1, int z1, double street) {
        for (Lot l : lots) if (x0 <= l.x1 && x1 >= l.x0 && z0 <= l.z1 && z1 >= l.z0) return true; for (int[] q : fields) if (x0 <= q[2] + 1 && x1 >= q[0] - 1 && z0 <= q[3] + 1 && z1 >= q[1] - 1) return true;
        int m = (int) Math.ceil(street); for (int i = x0 - m >> 4; i <= x1 + 1 + m >> 4; i++) for (int k = z0 - m >> 4; k <= z1 + 1 + m >> 4; k++) { var l = roadAt.get(Settle.key(i, k)); if (l != null) for (double[] p : l) { double dx = Math.max(0, Math.max(x0 - p[0], p[0] - x1 - 1)), dz = Math.max(0, Math.max(z0 - p[1], p[1] - z1 - 1)); if (dx * dx + dz * dz < street * street) return true; } } return false;
    }
    /** The points of the road by squares of 16 m, for quick questions. */ private final HashMap<Long, ArrayList<double[]>> roadAt = new HashMap<>();
    private void pave(ArrayList<double[]> l) { if (l.size() <= 5) return; streets.add(l); road.addAll(l); for (double[] p : l) roadAt.computeIfAbsent(Settle.key((int) Math.floor(p[0]) >> 4, (int) Math.floor(p[1]) >> 4), k -> new ArrayList<>()).add(p); }
    /** Puts a building down when the ground allows it: dry, not too uneven, nothing in the way. */
    private Lot fit(Houses.Plan p, int x, int z, double relief, double street) {
        Lot l = new Lot(); l.p = p; l.x = x; l.z = z; l.x0 = x + p.x0 - 1; l.x1 = x + p.x1 + 1; l.z0 = z + p.z0 - 1; l.z1 = z + p.z1 + 1; if (overlaps(l.x0, l.z0, l.x1, l.z1, street)) return null; double lo = 1e9, hi = -1e9, sum = 0; int n = 0;
        for (int i = 0; i <= 4; i++) for (int k = 0; k <= 4; k++) { double[] q = at(l.x0 + (l.x1 - l.x0) * i / 4, l.z0 + (l.z1 - l.z0) * k / 4); if (q[0] < SEA + 1.2 || q[1] < 5) return null; lo = Math.min(lo, q[0]); hi = Math.max(hi, q[0]); sum += q[0]; n++; } if (hi - lo > relief) return null;
        double want = h(x, z) * .55 + sum / n * .45; l.y = (int) Math.floor(want - .5) + 1; if (hi > l.y + 2.6) l.y = (int) Math.ceil(hi - 2.6); return l;
    }
    /** Lays out the square and puts the main hall on its best side. Returns the direction of the hall. */
    private double square(Houses.Plan mid) {
        Lot m = new Lot(); m.p = mid; m.x = site.x; m.z = site.z; m.x0 = m.x - 5; m.x1 = m.x + 5; m.z0 = m.z - 5; m.z1 = m.z + 5; double s = 0; for (int i = 0; i < 9; i++) s += h(m.x + (i % 3 - 1) * 4, m.z + (i / 3 - 1) * 4) / 9; m.y = (int) Math.floor(s - .5) + 1; site.y = m.y - 1; lots.add(m);
        Houses.Plan hall = draw.build(Job.ELDER); Lot best = null; double bs = 1e9; int side = 0; for (int t = 0; t < 4; t++) for (int o = -4; o <= 4; o += 4) for (int far = 0; far < 9; far += 4) { int dx = t == 1 ? 1 : t == 3 ? -1 : 0, dz = t == 0 ? -1 : t == 2 ? 1 : 0, d = plaza + 3 + far; Lot l = fit(hall.turned(t), site.x + dx * d + (dx == 0 ? o : 0), site.z + dz * d + (dz == 0 ? o : 0), 99, 0); if (l == null) continue; double lo = 1e9, hi = -1e9; for (int i = 0; i < 9; i++) { double q = h(l.x0 + (l.x1 - l.x0) * (i % 3) / 2.0, l.z0 + (l.z1 - l.z0) * (i / 3) / 2.0); lo = Math.min(lo, q); hi = Math.max(hi, q); } double q = hi - lo + Math.abs(l.y - m.y) * .4 + far * .12 + Math.abs(o) * .05; if (q < bs) { bs = q; best = l; side = t; } }
        if (best != null) { lots.add(best); walk(site.x + .5, site.z + .5, best.x + .5, best.z + .5); } return new double[]{-1.5708, 0, 1.5708, 3.1416}[side];
    }
    /** A street winds away from a point, following ground that is easy to walk. */
    private void street(double x, double z, double a, double from, double len) {
        ArrayList<double[]> l = new ArrayList<>(); double dir = a; x += StrictMath.cos(a) * from; z += StrictMath.sin(a) * from; for (double d = 0; d < len; d += 2) {
            l.add(new double[]{x, z, StrictMath.cos(dir), StrictMath.sin(dir)}); double y = h(x, z), bs = 1e9, bd = dir; for (int k = -3; k <= 3; k++) { double q = dir + k * .10, X = x + StrictMath.cos(q) * 6, Z = z + StrictMath.sin(q) * 6; double[] w = at((int) Math.floor(X), (int) Math.floor(Z)); double s = Math.abs(w[0] - y) * .6 + Math.abs(k) * .05 + Math.abs(q - a) * .30 + (w[0] < SEA + 1.4 || w[1] < 3 ? 50 : 0) + r.nextDouble() * .12; for (Lot o : lots) if (X > o.x0 - 3 && X < o.x1 + 4 && Z > o.z0 - 3 && Z < o.z1 + 4) s += 20; if (s < bs) { bs = s; bd = q; } }
            if (bs > 12 || Math.abs(h(x + StrictMath.cos(bd) * 2, z + StrictMath.sin(bd) * 2) - y) > 2.2) break; dir = bd; x += StrictMath.cos(dir) * 2; z += StrictMath.sin(dir) * 2; }
        pave(l);
    }
    /** A road around the middle that ties the main streets together. It leaves out what is wet, steep or built on. */
    private void ring(double R) {
        ArrayList<double[]> l = new ArrayList<>(); double wob = r.nextDouble() * 6.28, y0 = -1; int n = (int) (R * 2 * Math.PI / 2);
        for (int i = 0; i <= n; i++) { double a = i * 2 * Math.PI / n, q = R * (1 + .07 * StrictMath.sin(a * 3 + wob) + .04 * StrictMath.sin(a * 5 - wob)), x = site.x + .5 + StrictMath.cos(a) * q, z = site.z + .5 + StrictMath.sin(a) * q; double[] w = at((int) Math.floor(x), (int) Math.floor(z)); boolean bad = w[0] < SEA + 1.4 || w[1] < 3 || y0 >= 0 && Math.abs(w[0] - y0) > 2.2; for (Lot o : lots) bad |= x > o.x0 - 3 && x < o.x1 + 4 && z > o.z0 - 3 && z < o.z1 + 4; y0 = w[0];
            if (bad || l.size() >= 34) { pave(l); double[] e = l.isEmpty() ? null : l.get(l.size() - 1); l = new ArrayList<>(); if (bad) continue; if (e != null) l.add(e); } l.add(new double[]{x, z, -StrictMath.sin(a), StrictMath.cos(a)}); }
        pave(l);
    }
    private void branch() { if (streets.isEmpty()) return; ArrayList<double[]> s = streets.get(r.nextInt(site.size == LARGE ? streets.size() : Math.min(5, streets.size()))); double[] p = s.get(s.size() / 2 + r.nextInt(Math.max(1, s.size() / 4))); street(p[0], p[1], Math.atan2(p[3], p[2]) + (r.nextBoolean() ? 1.35 : -1.35), 2, 24 + r.nextInt(12)); }
    /** A short straight way between two points. */
    private void walk(double x0, double z0, double x1, double z1) { double d = Math.hypot(x1 - x0, z1 - z0); for (double t = 0; t <= d; t += 1.5) paths.add(new double[]{x0 + (x1 - x0) * t / d, z0 + (z1 - z0) * t / d}); }
    private final ArrayList<double[]> paths = new ArrayList<>();

    // ------------------------------------------------------------ houses along the streets
    private void settle(Job j) {
        Houses.Plan p = j == Job.GUARD ? site.size == 0 ? draw.build(j) : draw.barracks(site.size == 1 ? 4 : 6) : draw.build(j); Lot l = null; boolean out = j == Job.FARMER || j == Job.MILLER, deep = j == Job.ENCHANTER || j == Job.STARGAZER || j == Job.GUARD;
        for (int pass = 0; pass < 2 && l == null; pass++) { ArrayList<Integer> o = new ArrayList<>(); for (int i = 0; i < streets.size(); i++) o.add(i); Collections.shuffle(o, r); int most = 0; for (var s : streets) most = Math.max(most, s.size()); search: for (int t = 0; t < most; t++) for (int i : o) { var s = streets.get(i); int k = out ? s.size() - 1 - t : deep ? (t + s.size() / 2) % s.size() : t; if (t >= s.size()) continue; for (int e = 0; e < 2; e++) { l = beside(p, s.get(k), (e == 0) == (i % 2 == 0) ? 1 : -1, pass == 0 ? 2.4 : 3.8); if (l != null) break search; } } }
        // no street has room: anywhere near the village will do, with a way of its own
        for (int k = 0; k < 260 && l == null; k++) { double a = r.nextDouble() * 6.2832, d = plaza + 8 + r.nextDouble() * (k < 160 ? site.radius - plaza - 18 : site.radius); int x = (int) (site.x + StrictMath.cos(a) * d), z = (int) (site.z + StrictMath.sin(a) * d); l = fit(turn(p, r.nextInt(4)), x, z, k < 100 ? 3 : 5.5, 2.4); }
        if (l == null) return; lots.add(l); double best = 1e9; double[] to = {site.x + .5, site.z + .5}; for (double[] q : road) { double d = Math.hypot(q[0] - l.x - .5, q[1] - l.z - .5); if (d < best) { best = d; to = q; } } walk(l.x + .5, l.z + .5, to[0], to[1]);
    }
    /** The house of the ruler: as close to the square as the ground allows. It comes last and rolls its own dice, so that the rest of the town stays as it was. */
    private void manor() {
        Houses.Plan p = new Houses(site.style, new Random(site.seed * 31L + 7), site.state.a, site.state.b).build(Job.RULER), q[] = new Houses.Plan[4]; for (int t = 0; t < 4; t++) q[t] = p.turned(t); Lot l = null;
        for (int pass = 0; pass < 3 && l == null; pass++) for (double d = plaza + 14; d < site.radius - 8 + pass * 6 && l == null; d += 2.5) for (int i = 0; i < 40 && l == null; i++) { double a = i * .15708 + site.seed % 7, nx = StrictMath.cos(a), nz = StrictMath.sin(a); int t = Math.abs(nx) > Math.abs(nz) ? nx > 0 ? 1 : 3 : nz > 0 ? 2 : 0; l = fit(q[t], (int) Math.floor(site.x + nx * d), (int) Math.floor(site.z + nz * d), pass == 0 ? 2.8 : pass == 1 ? 4 : 6, 1.9); }
        if (l == null) return; lots.add(l); double best = 1e9; double[] to = {site.x + .5, site.z + .5}; for (double[] o : road) { double e = Math.hypot(o[0] - l.x - .5, o[1] - l.z - .5); if (e < best) { best = e; to = o; } } walk(l.x + .5, l.z + .5, to[0], to[1]);
    }
    /** Do humans and lizard folk live here side by side? */ public boolean mixed;
    /** In two towns of five some of the houses belong to lizard folk, first of all where their old trades are needed. Their doors are higher. */
    private void share() {
        mixed = g.N.hash(site.x, site.z, 711) < .42; if (!mixed) return; int homes = 0, most = 2 + site.size * 2; Random q = new Random(site.seed * 17L + 3); ArrayList<Lot> l = new ArrayList<>(lots); Collections.shuffle(l, q);
        for (int pass = 0; pass < 2; pass++) for (Lot o : l) { if (homes >= most) return; Job j = o.p.job; if (o.scaly > 0 || o.p.beds.isEmpty() || j == Job.RULER) continue; int k = switch (j) { case MASON -> 0; case HERBALIST -> 1; case FISHER -> 2; case POTTER -> 3; case STARGAZER -> 4; case VILLAGER -> q.nextInt(5); default -> -1; }; if (k < 0 || pass == 0 && j == Job.VILLAGER) continue; o.scaly = k + 1; homes++;
            for (int[] c : new ArrayList<>(o.p.b.cells)) if ((c[3] & 255) == DOOR && c[1] == 1) { int v = o.p.b.get(c[0], 2, c[2]); if (KIND[v & 255] == K_CUBE) o.p.b.set(c[0], 2, c[2], AIR); } }
    }
    /** Turning a plan copies every block of it, and a house is tried in many places. */ private Houses.Plan turning; private Houses.Plan[] turns;
    private Houses.Plan turn(Houses.Plan p, int t) { if (turning != p) { turning = p; turns = new Houses.Plan[4]; } return turns[t] != null ? turns[t] : (turns[t] = p.turned(t)); }
    private Lot beside(Houses.Plan p, double[] s, int e, double relief) {
        double nx = -s[3] * e, nz = s[2] * e; boolean ax = Math.abs(nx) > Math.abs(nz); int t = ax ? nx > 0 ? 1 : 3 : nz > 0 ? 2 : 0; double q = 3.6 / Math.max(.72, Math.abs(ax ? nx : nz)); int x = (int) Math.floor(s[0] + (ax ? Math.signum(nx) * q : 0)), z = (int) Math.floor(s[1] + (ax ? 0 : Math.signum(nz) * q)); Houses.Plan turned = turn(p, t); Lot l = fit(turned, x, z, relief, 1.9);
        // where a road runs askew the corners of a house would stand on it: further back there is room
        if (l == null && g.S.wilds) for (int back = 2; back <= 7 && l == null; back += 2) l = fit(turned, x + (ax ? (int) Math.signum(nx) * back : 0), z + (ax ? 0 : (int) Math.signum(nz) * back), relief, 1.9); return l;
    }
    private void stalls() {
        int n = 1 + site.size + r.nextInt(2); double a0 = r.nextDouble() * 6.28; for (int i = 0, made = 0; i < 72 && made < n; i++) { double a = a0 + i * 2.4, d = plaza - 2 + (i / 14) * 1.5; int x = (int) Math.floor(site.x + .5 + StrictMath.cos(a) * d), z = (int) Math.floor(site.z + .5 + StrictMath.sin(a) * d); boolean ax = Math.abs(StrictMath.cos(a)) > Math.abs(StrictMath.sin(a)); int t = ax ? StrictMath.cos(a) > 0 ? 1 : 3 : StrictMath.sin(a) > 0 ? 2 : 0; Job j = made == 0 ? Job.MERCHANT : Job.of(r.nextBoolean() ? 2 : 1, r).get(0); Lot l = fit(draw.stall(j, made == 0).turned(t), x, z, 3, 1.7); if (l != null) { lots.add(l); made++; } }
    }

    /** A trade that has both a workshop and a stall would stand twice in the village: such a stall sells what the fields give. */
    private void staff() { for (Lot l : lots) if (l.p.beds.isEmpty() && l.p.work != null) for (Lot o : lots) if (o != l && o.p.job == l.p.job) { l.p.job = Job.FARMER; break; } }

    // ------------------------------------------------------------ fields, lamps, paths
    private static final int[] CROP = {Props.WHEAT, Props.WHEAT, Props.CABBAGE, Props.PUMPKIN, Props.CARROT, Props.GRAPES};
    private void farm(Lot l, int n) {
        for (int k = 0, made = 0; k < 120 && made < n; k++) { int w = 9 + 2 * r.nextInt(3), d = 9 + 2 * r.nextInt(4); double a = r.nextDouble() * 6.2832, q = 9 + r.nextDouble() * (14 + k * .15); int cx = (int) ((l.x0 + l.x1) / 2.0 + StrictMath.cos(a) * q), cz = (int) ((l.z0 + l.z1) / 2.0 + StrictMath.sin(a) * q), x0 = cx - w / 2, z0 = cz - d / 2, x1 = x0 + w - 1, z1 = z0 + d - 1; if (Math.hypot(cx - site.x, cz - site.z) < plaza + 9 || overlaps(x0 - 1, z0 - 1, x1 + 1, z1 + 1, 2.6)) continue;
            if (g.S.wilds) { boolean crossed = false; for (double[] p : paths) crossed |= p[0] > x0 - 2 && p[0] < x1 + 3 && p[1] > z0 - 2 && p[1] < z1 + 3; if (crossed) continue; } // nobody's way home leads through a fence
            double lo = 1e9, hi = -1e9; boolean wet = false; for (int i = 0; i <= 3; i++) for (int j = 0; j <= 3; j++) { double[] v = at(x0 + (x1 - x0) * i / 3, z0 + (z1 - z0) * j / 3); lo = Math.min(lo, v[0]); hi = Math.max(hi, v[0]); wet |= v[0] < SEA + 1.2 || v[1] < 3; } if (wet || hi - lo > 4.5) continue;
            fields.add(new int[]{x0, z0, x1, z1}); made++; int crop = CROP[r.nextInt(site.style == Houses.PINE || site.style == Houses.HILL ? 5 : 6)], other = CROP[r.nextInt(5)]; boolean ax = w > d; int gate = (ax ? cx : cz) + r.nextInt(3) - 1; for (int z = z0; z <= z1; z++) for (int x = x0; x <= x1; x++) {
                boolean ex = x == x0 || x == x1, ez = z == z0 || z == z1; if (ex || ez) { boolean open = ax ? z == z1 && Math.abs(x - gate) < 2 : x == x1 && Math.abs(z - gate) < 2; if (!open) f.paint(x, floor(x, z), z, 0, Blueprint.sh(LOG_OAK, S_FENCE), 0); else f.paint(x, floor(x, z), z, PATH, 0, 0); continue; }
                int row = ax ? z - z0 : x - x0, half = (ax ? z1 - z0 : x1 - x0) / 2; boolean furrow = row % 3 == 0; f.paint(x, floor(x, z), z, TILTH, furrow ? 0 : x == cx && z == cz ? Props.at(Props.SCARECROW, r.nextInt(4), r.nextInt(8)) : row < half ? crop : other, 0); }
            fieldWork.add(new int[]{ax ? cx : x0 + 3, floor(ax ? cx : x0 + 3, ax ? z0 + 3 : cz), ax ? z0 + 3 : cz, ax ? 3 : 1}); }
    }
    private void lamps() {
        boolean fine = site.style != Houses.PINE && site.style != Houses.STEPPE && site.style != Houses.FEN && site.size > 0; for (var s : streets) for (int i = 3; i < s.size(); i += 7) { double[] p = s.get(i); int e = i / 7 % 2 == 0 ? 1 : -1, x = (int) Math.floor(p[0] - p[3] * e * 2.3), z = (int) Math.floor(p[1] + p[2] * e * 2.3); if (overlaps(x, z, x, z, 0) || ward != null && ward.on(x, z)) continue; boolean ax = Math.abs(p[3]) > Math.abs(p[2]); int side = ax ? -p[3] * e > 0 ? 0 : 1 : p[2] * e > 0 ? 2 : 3; if (fine) f.paint(x, floor(x, z), z, 0, Props.at(Props.LAMPPOST, side), 0); else f.paint(x, floor(x, z), z, 0, Blueprint.sh(LOG_OAK, S_FENCE), LANTERN); }
        for (int i = 0; i < 10 + site.size * 8; i++) { double a = r.nextDouble() * 6.2832, d = plaza + r.nextDouble() * (site.radius - plaza - 14); int x = (int) (site.x + StrictMath.cos(a) * d), z = (int) (site.z + StrictMath.sin(a) * d); if (overlaps(x - 1, z - 1, x + 1, z + 1, 1.9) || ward != null && (ward.on(x, z) || ward.on(x + 2, z) || ward.on(x - 2, z) || ward.on(x, z + 2) || ward.on(x, z - 2))) continue; int[] k = {Props.BARREL, Props.SHRUB, Props.HAY, Props.LOGPILE, Props.CRATE, Props.SHRUB, Props.SACKS, Props.TROUGH}; f.paint(x, floor(x, z), z, 0, Props.at(k[r.nextInt(k.length)], r.nextInt(4), new int[]{1, 3, 8, 10, 2}[r.nextInt(5)]), 0); }
    }
    private void paint() {
        for (int z = -plaza - 2; z <= plaza + 2; z++) for (int x = -plaza - 2; x <= plaza + 2; x++) if (Math.hypot(x, z) < plaza + 1.4 * g.N.n2((site.x + x) * .23, (site.z + z) * .23)) way(site.x + x, site.z + z); for (double[] p : road) around(p, 1.75); for (double[] p : gateways) around(p, 1.9); for (double[] p : paths) around(p, 1.05);
    }
    /** The roads that lead out through the gates. */ private final ArrayList<double[]> gateways = new ArrayList<>();
    private void around(double[] p, double q) { int n = 3; for (int dz = -n; dz <= n; dz++) for (int dx = -n; dx <= n; dx++) { int x = (int) Math.floor(p[0]) + dx, z = (int) Math.floor(p[1]) + dz; if (Math.hypot(x + .5 - p[0], z + .5 - p[1]) < q + .45 * g.N.n2(x * .31, z * .31)) way(x, z); } }
    private void way(int x, int z) { for (int[] q : fields) if (x >= q[0] && x <= q[2] && z >= q[1] && z <= q[3]) return; f.paint(x, floor(x, z), z, PATH, 0, 0); }

    // ------------------------------------------------------------ people
    /** Everyone gets a bed, a place of work and a face of their own. */
    private void residents() {
        ArrayList<Lot> free = new ArrayList<>(); for (Lot l : lots) if (l.p.beds.isEmpty() && l.p.work != null) free.add(l); int fw = 0, gp = 0; for (Lot l : lots) for (int i = 0; i < l.p.beds.size(); i++) {
            int[] b = l.p.beds.get(i); Job j = l.p.folk.get(i); int[] w = i == 0 ? l.p.work : null; Lot at = l; if (j == Job.VILLAGER && !free.isEmpty()) { at = free.remove(0); j = at.p.job; w = at.p.work; } int wx, wy, wz, ws; if (j == Job.GUARD && l.p.job == Job.RULER) { int[] q = l.p.posts.get(i & 1); wx = l.x + q[0]; wy = l.y + q[1]; wz = l.z + q[2]; ws = q[3]; } else if (j == Job.FARMER && fw < fieldWork.size()) { int[] q = fieldWork.get(fw++); wx = q[0]; wy = q[1]; wz = q[2]; ws = q[3]; } else if (j == Job.GUARD && ward != null && gp < ward.posts.size()) { int[] q = ward.posts.get(gp); gp++; wx = q[0]; wy = q[1]; wz = q[2]; ws = q[3]; } else if (w != null && !(j == Job.SCRIBE || j == Job.GUARD && l.p.job == Job.ELDER)) { wx = at.x + w[0]; wy = at.y + w[1]; wz = at.z + w[2]; ws = w[3]; } else if (j == Job.GUARD && ward != null) { wx = site.x; wy = -1; wz = site.z; ws = 0; /* the others walk along the wall */ } else if (j == Job.GUARD && !streets.isEmpty()) { double[] q = streets.get((i + l.x & 0xff) % streets.size()).get(0); wx = (int) q[0]; wz = (int) q[1]; wy = floor(wx, wz); ws = Math.abs(q[2]) > Math.abs(q[3]) ? q[2] > 0 ? 1 : 0 : q[3] > 0 ? 3 : 2; } else { wx = site.x; wy = -1; wz = site.z; ws = 0; }
            f.npcs.add(new int[]{l.x + b[0], l.y + b[1], l.z + b[2], wx, wy, wz, ws, j.ordinal(), r.nextInt(1 << 20) | (i == 0 && j != Job.CHILD && j != Job.GUARD ? l.scaly << 20 : 0)}); }
        for (int i = 0; i < 40 && spots.size() < 14; i++) { double a = i * 2.4, d = 6.5 + r.nextDouble() * (plaza - 7); double x = site.x + .5 + StrictMath.cos(a) * d, z = site.z + .5 + StrictMath.sin(a) * d; if (!overlaps((int) Math.floor(x), (int) Math.floor(z), (int) Math.floor(x), (int) Math.floor(z), 0)) spots.add(new double[]{x, h(x, z), z}); } for (Lot l : lots) if (l.p.beds.size() > 0) spots.add(new double[]{l.x + .5, l.y, l.z + .5});
    }
    /** Trees and boulders stay away from everything built. */
    private void clear() { for (Lot l : lots) f.busy(l.x0 - 4, l.z0 - 4, l.x1 + 4, l.z1 + 4); for (int[] q : fields) f.busy(q[0] - 3, q[1] - 3, q[2] + 3, q[3] + 3); for (double[] p : road) f.busy((int) p[0] - 3, (int) p[1] - 3, (int) p[0] + 3, (int) p[1] + 3); for (double[] p : paths) f.busy((int) p[0] - 2, (int) p[1] - 2, (int) p[0] + 2, (int) p[1] + 2); f.busy(site.x - plaza - 3, site.z - plaza - 3, site.x + plaza + 3, site.z + plaza + 3); }
    private ArrayList<int[]> chairs; private double chairT = -1e9;
    /** Everything to sit on, outside and where guests are welcome: x, y, z, side. Looked up again now and then, since people build. */
    ArrayList<int[]> seats(World w, double now) {
        if (chairs != null && now - chairT < 40) return chairs; chairT = now; ArrayList<int[]> l = new ArrayList<>(); scan(w, l, site.x - plaza - 6, (int) h(site.x, site.z), site.z - plaza - 6, site.x + plaza + 6, site.z + plaza + 6); for (Lot q : lots) if (q.p.job == Job.INNKEEPER || q.p.job == Job.ELDER) scan(w, l, q.x0, q.y + 2, q.z0, q.x1, q.z1); return chairs = l;
    }
    private static void scan(World w, ArrayList<int[]> l, int x0, int y, int z0, int x1, int z1) { for (int x = x0; x <= x1; x++) for (int z = z0; z <= z1; z++) if (w.ready(x, z)) for (int k = y - 4; k <= y + 4; k++) { int v = w.get(x, k, z); if (Props.seat(v & 255) > 0) { int[] q = {x, k, z, v >> 8 & 3}; boolean had = false; for (int[] o : l) if (o[0] == x && o[1] == k && o[2] == z) { had = true; break; } if (!had) l.add(q); } } }
    /** Is this place inside one of the houses or right next to it? */ public boolean indoors(double x, double z) { for (Lot l : lots) if (x >= l.x0 && x <= l.x1 && z >= l.z0 && z <= l.z1) return true; return false; }
}
