package hp;

import static hp.Blocks.*;

import hp.Noise.Rng;
import java.util.*;

/**
 * A place under the ground (or high above it) with a past: somebody built it, something went wrong, and those who live there now have a reason.
 * The plan is a walk over a grid of rooms: entrance, halls, a guard room, the keeper's hall behind bars, a vault behind the keeper, and
 * side rooms with stores and the heart, where the story can be ended without a fight.
 */
public final class Dungeon {
    /** Tells it from all others, see Minds. */ final long number = Minds.number();
    public enum Type {
        DEN("den", true, STONE, DIRT, 0), CRYPT("crypt", false, BR_MOSSY, COBBLE, MARBLE), FORT("ruined fort", false, BR_STONE, COBBLE, LOG_OAK), MINE("lost mine", true, STONE, DIRT, LOG_PINE),
        TEMPLE("sunken temple", false, BR_SAND, MARBLE, RUNESTONE), CRYSTAL("crystal cave", true, SLATE, SLATE, 0), ICE("ice vault", true, Blocks.ICE, SNOW, 0), FORGE("fire forge", false, BR_SLATE, COBBLE, M_COPPER),
        ROOTS("root maze", true, MOSS, DIRT, 0), TOWER("sky tower", false, MARBLE, P_BIRCH, BR_SLATE), HIVE("great hive", true, COMB, DIRT, 0),
        /** Only in worlds of the WILDS generator. */ BUNKER("old bunker", false, BR_SLATE, BR_STONE, M_IRON),
        /** From here on only in worlds of the REALMS generator, see core/src/realm/vault.rs. */ CATACOMB("ashen crypt", false, BR_STONE, COBBLE, MARBLE), ABBEY("rootbound abbey", false, BR_MOSSY, COBBLE, MOSS), MINT("flooded mint", false, BR_MOSSY, COBBLE, M_COPPER), REFUGE("silent refuge", false, BR_SLATE, BR_STONE, M_IRON), EMBER("emberworks", false, BR_SLATE, COBBLE, M_IRON), SIGNAL("white signal", false, BR_SLATE, BR_STONE, M_IRON);
        public final String label; /** Grown or dug, with round walls, instead of built. */ final boolean wild; final int wall, floor, trim; /** One of the six families with a puzzle. */ public boolean vault() { return ordinal() > BUNKER.ordinal(); } /** Hidden better than others: nobody dug these to be found. */ public boolean hidden() { return ordinal() >= REFUGE.ordinal(); }
        Type(String l, boolean w, int wall, int floor, int trim) { label = l; wild = w; this.wall = wall; this.floor = floor; this.trim = trim; }
    }
    /** What lives there takes after the place. */
    public enum Breed {
        PLAIN("", 0xffffff), GRAVE("Grave", 0xc8c4a8), EMBER("Ember", 0xff8a48), FROST("Frost", 0xa8dcff), MOSS("Moss", 0x8cc060), CRYSTAL("Crystal", 0x9cf0f0), TIDE("Drowned", 0x7ab8b4), STAR("Star", 0xb8a8ff);
        public final String title; public final int color; Breed(String t, int c) { title = t; color = c; }
    }
    public static final int PLAIN = 0, SORCERER = 1, WARDEN = 2, BOSS = 3;
    /** Where it lies and who is behind it. Quick to work out, long before anybody comes near. */
    public static final class Site {
        public int x, y, z, seed; public Type type; public String name; /** 0 for the first steps of a hero, 1 and more far out. */ public double might; public Actor.Kind foe; /** The town that suffers from it, or null. */ public Town.Site town; public long key; /** Landmark type and grid cell. */ int[] cell; /** Entered from a cave, not from the open land. */ public boolean deep;
        public String about() { return Character.toUpperCase(type.label.charAt(0)) + type.label.substring(1) + (deep ? " under the rock" : "") + (might < .35 ? "" : might < .7 ? ", dangerous" : ", deadly"); }
    }
    enum Use { ENTRY, HALL, GUARD, HEART, STORE, BOSS, VAULT }
    static final class Room { int i, j, x, z, y, hx, hz, h; Use use; final int[] doors = new int[4]; /** Doors on -x +x -z +z. */ Room(int i, int j, Use u) { this.i = i; this.j = j; use = u; } }
    private static final class Link { Room a, b; boolean barred; Link(Room a, Room b) { this.a = a; this.b = b; } }
    /** Somebody who lives here. id is the bit in the memory of the world. */
    public static final class Dweller { public double x, y, z; public Actor.Kind kind; public Breed breed; public int role, id; public double might; public String name; /** Stands watch outside. */ boolean out; }
    /** Bars that open when everybody in need has fallen, or when there is peace. */
    static final class Lock { final ArrayList<int[]> bars = new ArrayList<>(); long need; String word; }

    /** Something of a puzzle that can be used, and the words for it. */ public record Act(int[] at, int[] stand, String word) { }
    /** A room of a deep place of realms: its middle on the floor, how far it reaches and its name. */ public record Hall(int x, int y, int z, int hx, int hz, String name) { }
    /** Only in the six families of realms. exit: in front of the other way out, or null. */ public final ArrayList<Act> acts = new ArrayList<>(); public final ArrayList<Hall> halls = new ArrayList<>(); public int[] exit; /** One order in which the acts solve it: for the tests. */ int[] answer = {}; /** The landings behind the door, from the top. */ final ArrayList<int[]> stairs = new ArrayList<>();
    /** How far from its door a dungeon of realms may reach. */ static final int DEPTH = 122;
    static final int PITCH = 18, REACH = 78, NONE = 0x7fff, CAVES = 560;
    public final Site site; public final ArrayList<Dweller> dwellers = new ArrayList<>(); final ArrayList<Room> rooms = new ArrayList<>(); final ArrayList<Lock> locks = new ArrayList<>();
    /** x, y, z: the heart, the lectern with the old pages, the chest of the vault, the place in front of the entrance. */ public int[] heart, book, vault, door; /** What the heart wants, and how many. */ public int gift, gifts; public String giftWord, relic; public final String[] pages = new String[3];
    final Vol vol; private final ArrayList<Link> links = new ArrayList<>(); private final Gen g; private final Rng r; private final Gen.Col c = new Gen.Col(); private final Type type; private final int top; private float[] hollow; private Breed breed;

    // ------------------------------------------------------------ places
    /** The lair behind the trouble of a town: a few hundred steps away on the side its people point to. */
    static Site lair(Gen g, Town.Site t, int gx, int gz) {
        for (int i = 0; i < 30; i++) {
            double a = t.lair + ((i & 1) == 0 ? 1 : -1) * (i / 5) * .16, d = t.radius + 105 + i * 37 % 5 * 33; int x = (int) (t.x + StrictMath.cos(a) * d), z = (int) (t.z + StrictMath.sin(a) * d); if (!fits(g, x, z)) continue;
            boolean near = false; for (int q = -1; q <= 1; q++) for (int p = -1; p <= 1; p++) if (p != 0 || q != 0) { Town.Site o = g.site(gx + p, gz + q); if (o != null && Math.hypot(o.x - x, o.z - z) < d + 110) near = true; } if (near) continue;
            Site s = new Site(); s.town = t; s.foe = t.foe; s.seed = t.seed ^ 0x5bd1e995; Rng r = new Rng(s.seed); g.column(x, z, g.cC); int bio = g.cC.bio; boolean cold = bio == 7 || bio == 8;
            s.type = switch (t.foe) { case WOLF -> Type.DEN; case BONELING -> cold ? Type.ICE : bio == 4 || bio == Gen.MARSH || r.next() < .3 ? Type.TEMPLE : Type.CRYPT; case GLOB -> Type.ROOTS; default -> r.next() < .55 ? Type.FORT : Type.MINE; };
            s.might = Math.min(1.3, .12 + t.size * .13 + r.next() * .2 + Math.hypot(x, z) / 16000); return done(g, s, x, z, r);
        }
        return null;
    }
    static final int CELL = 640;
    /** Old places that trouble nobody because nobody lives near. */
    static Site wild(Gen g, int gx, int gz) {
        if (g.N.hash(gx, gz, 730) > .74) return null; Rng r = new Rng((int) (long) (g.N.hash(gx, gz, 731) * 4e9));
        next: for (int i = 0; i < 9; i++) {
            int x = (int) ((gx + .1 + .8 * r.next()) * CELL), z = (int) ((gz + .1 + .8 * r.next()) * CELL); if (x * x + z * z < 40000 || !fits(g, x, z)) continue; int C = g.spacing();
            for (int p = (int) Math.floor((x - 560.0) / C); p <= Math.floor((x + 560.0) / C); p++) for (int q = (int) Math.floor((z - 560.0) / C); q <= Math.floor((z + 560.0) / C); q++) { Site o = g.deep(0, p, q); if (o != null && Math.hypot(o.x - x, o.z - z) < 175) continue next; }
            g.column(x, z, g.cC); int bio = g.cC.mm > .3 ? 9 : g.cC.bio; Type[] l = switch (bio) {
                case 7, 8 -> new Type[]{Type.ICE, Type.ICE, Type.CRYPT, Type.FORT, Type.TOWER}; case 9 -> new Type[]{Type.MINE, Type.CRYSTAL, Type.FORGE, Type.TOWER, Type.CRYSTAL}; case 4, 5, Gen.BADLANDS -> new Type[]{Type.TEMPLE, Type.HIVE, Type.FORGE, Type.MINE, Type.CRYPT, Type.TEMPLE};
                case 1, 6, Gen.ELDER -> new Type[]{Type.ROOTS, Type.ROOTS, Type.TEMPLE, Type.CRYPT, Type.CRYSTAL}; case Gen.MARSH -> new Type[]{Type.TEMPLE, Type.CRYPT, Type.ROOTS}; case Gen.GLADE, 3 -> new Type[]{Type.CRYSTAL, Type.ROOTS, Type.TOWER, Type.TEMPLE};
                default -> new Type[]{Type.FORT, Type.CRYPT, Type.MINE, Type.TOWER, Type.FORGE, Type.CRYSTAL}; };
            Site s = new Site(); s.type = l[r.next(l.length)]; s.seed = (int) (r.next() * 2e9); if (g.S.wilds && g.N.hash(x, z, 795) < .15) s.type = Type.BUNKER;
            s.foe = switch (s.type) { case DEN -> Actor.Kind.WOLF; case CRYPT, TEMPLE, ICE, TOWER -> Actor.Kind.BONELING; case FORT, MINE -> Actor.Kind.GRUK; case HIVE -> Actor.Kind.SKITTER; default -> Actor.Kind.GLOB; };
            s.might = Math.min(1.4, .22 + r.next() * .5 + Math.hypot(x, z) / 12000); return done(g, s, x, z, r);
        }
        return null;
    }
    /** Places under places: the way in lies on the floor of a cave, so only those who go down find it. */
    static Site cave(Gen g, int gx, int gz) {
        if (g.N.hash(gx, gz, 740) > .86) return null; Rng r = new Rng((int) (long) (g.N.hash(gx, gz, 741) * 4e9)); Gen.Col c = new Gen.Col();
        next: for (int i = 0; i < 18; i++) {
            int x = (int) ((gx + .13 + .74 * r.next()) * CAVES), z = (int) ((gz + .13 + .74 * r.next()) * CAVES); if (x * x + z * z < 150 * 150) continue;
            g.column(x + .5, z + .5, c); int lo = 38, n = (int) Math.min(c.h - 26, 330) - lo; if (n < 3 || c.h < SEA + 4 || c.edge < 10) continue; int from = r.next(n), y = -1;
            for (int k = 0; k < n && y < 0; k++) { int q = lo + (from + k) % n; if (g.caveD(c, x + .5, q + 1.5, z + .5) < -.8 && g.caveD(c, x + .5, q - .5, z + .5) > 0 && g.caveD(c, x + .5, q + .5, z + .5) < 0 && g.caveD(c, x + .5, q + 4, z + .5) < 0) y = q; } if (y < 0) continue;
            int open = 0; for (int k = 0; k < 8; k++) if (g.caveD(c, x + StrictMath.cos(k * .7854) * 6, y + 2, z + StrictMath.sin(k * .7854) * 6) < 0) open++; if (open < 3) continue;
            for (double[] q : g.chasmsNear(x, z, 150)) if (Math.hypot(q[0] - x, q[1] - z) < 130) continue next; for (Site o : g.doorsNear(x, z, 175)) if (o != null) continue next;
            int bio = c.mm > .3 ? 9 : c.bio; boolean cold = bio == 7 || bio == 8; Site s = new Site();
            Type[] l = bio == 9 ? new Type[]{Type.HIVE, Type.HIVE, Type.CRYSTAL, Type.MINE, Type.FORGE, Type.CRYPT} : cold ? new Type[]{Type.HIVE, Type.ICE, Type.CRYPT, Type.ICE} : bio == 6 || bio == Gen.MARSH || bio == Gen.ELDER ? new Type[]{Type.HIVE, Type.ROOTS, Type.CRYPT, Type.TEMPLE} : bio == 4 || bio == Gen.BADLANDS ? new Type[]{Type.HIVE, Type.HIVE, Type.FORGE, Type.TEMPLE} : new Type[]{Type.HIVE, Type.HIVE, Type.MINE, Type.CRYSTAL, Type.CRYPT, Type.FORGE};
            s.type = l[r.next(l.length)]; s.seed = (int) (r.next() * 2e9); s.deep = true; s.foe = switch (s.type) { case CRYPT, TEMPLE, ICE -> Actor.Kind.BONELING; case MINE -> Actor.Kind.GRUK; case HIVE -> Actor.Kind.SKITTER; default -> Actor.Kind.GLOB; };
            s.might = Math.min(1.4, .28 + r.next() * .45 + Math.hypot(x, z) / 12000 + (c.h - y) / 900); done(g, s, x, z, r); s.y = y - 1; s.key ^= 0x51ed27L << 20; return s;
        }
        return null;
    }
    /** The side on which the cave around the way in is widest. */
    private int widest() { g.column(site.x + .5, site.z + .5, c); int b = 0; double best = 1e9; for (int q = 0; q < 4; q++) { double v = 0; for (int k = 4; k <= 14; k += 3) v += Math.max(-4, Math.min(4, g.caveD(c, site.x + .5 + DX[q] * k, top + 1.5, site.z + .5 + DZ[q] * k))); if (v < best) { best = v; b = q; } } return b; }
    private static String title(Type t, int[] w) { String n = Town.FIRST[w[0]], who = Mob.NAMES[w[1]]; return switch (t) { case DEN -> n + " Den"; case CRYPT -> "Crypt of " + who; case FORT -> "Fort " + n; case MINE -> n + " Mine"; case TEMPLE -> "Temple of the " + n; case CRYSTAL -> n + " Hollow"; case ICE -> "Vault of " + who; case FORGE -> "Forge of " + who; case ROOTS -> n + " Roots"; case TOWER -> n + " Spire"; case HIVE -> n + " Hive"; case BUNKER -> "Shelter " + w[2]; case CATACOMB -> "Ashen Crypt of " + who; case ABBEY -> n + " Abbey"; case MINT -> n + " Mint"; case REFUGE -> "Refuge " + w[2]; case EMBER -> "Emberworks " + w[2]; case SIGNAL -> "Signal Station " + w[2]; }; }
    /** The same place as Rust found it: Den.numbers in build/sites.rs. */
    static Site read(Core.Numbers n, boolean deep, Town.Site town) { Site s = new Site(); s.x = n.i(); s.y = n.i(); s.z = n.i(); s.seed = n.i(); s.type = Type.values()[n.i()]; s.name = title(s.type, n.i(3)); s.might = n.d(); s.foe = Actor.Kind.values()[n.i()]; s.town = town; s.deep = deep; s.key = Chunk.key(s.x, s.z); if (deep) s.key ^= 0x51ed27L << 20; return s; }
    private static Site done(Gen g, Site s, int x, int z, Rng r) {
        g.column(x, z, g.cC); s.x = x; s.z = z; s.y = (int) Math.floor(g.cC.h - .5); s.key = Chunk.key(x, z); s.name = title(s.type, new int[]{r.next(Town.FIRST.length), r.next(Mob.NAMES.length), s.type == Type.BUNKER ? 2 + r.next(97) : 0}); return s;
    }
    /** Level ground for the entrance, away from water, chasms, craters, pools and towns. */
    private static boolean fits(Gen g, int x, int z) {
        Gen.Col c = g.cC; g.column(x, z, c); double h = c.h; if (h < SEA + 6 || c.edge < 17 || c.mm > .75 || g.nearSite(x, z, 30)) return false;
        for (int i = 0; i < 8; i++) { double a = i * .7854; g.column(x + StrictMath.cos(a) * 8, z + StrictMath.sin(a) * 8, c); if (Math.abs(c.h - h) > 2.6 || c.edge < 8) return false; }
        int low = 0; for (int i = 0; i < 16; i++) { double a = i * .7854, d = i < 8 ? 30 : 52; g.column(x + StrictMath.cos(a) * d, z + StrictMath.sin(a) * d, c); if (c.h < h - 9) low++; } if (low > 5) return false; /* there must be a hill to dig into */
        for (double[] q : g.chasmsNear(x, z, 150)) if (Math.hypot(q[0] - x, q[1] - z) < 130) return false;
        return true; /* craters and the pools of floating islands keep away themselves */
    }

    // ------------------------------------------------------------ a box of voxels that is laid over the land
    /** Cells that are NONE leave the land alone. r is 0 for plain blocks, otherwise the density of round rock. */
    static final class Vol {
        final int x0, y0, z0, w, h, d; final short[] v; final byte[] r;
        Vol(int x0, int y0, int z0, int x1, int y1, int z1) { this.x0 = x0; this.y0 = Math.max(3, y0); this.z0 = z0; w = x1 - x0 + 1; h = Math.min(H - 4, y1) - this.y0 + 1; d = z1 - z0 + 1; v = new short[w * h * d]; r = new byte[v.length]; Arrays.fill(v, (short) NONE); }
        /** One that is finished: x0 y0 z0 w h d. */ Vol(int[] b, short[] v, byte[] r) { x0 = b[0]; y0 = b[1]; z0 = b[2]; w = b[3]; h = b[4]; d = b[5]; this.v = v; this.r = r; }
        int at(int x, int y, int z) { x -= x0; y -= y0; z -= z0; return x < 0 || y < 0 || z < 0 || x >= w || y >= h || z >= d ? -1 : y + h * (x + w * z); }
        void set(int x, int y, int z, int id) { int i = at(x, y, z); if (i < 0) return; if (r[i] >= 0 || id != AIR && KIND[id & 255] != K_FIX && KIND[id & 255] != K_PLANT) r[i] = 0; /* small things leave the round floor as it is */ v[i] = (short) id; }
        int get(int x, int y, int z) { int i = at(x, y, z); return i < 0 ? NONE : v[i] & 0xffff; }
        void rock(int x, int y, int z, int id, double dens) { int i = at(x, y, z); if (i < 0) return; v[i] = (short) (dens > 0 ? id : AIR); r[i] = (byte) ((int) Math.round(Math.max(-1, Math.min(1, dens)) * 127) | 1); }
        /** Lays the part that lies in a chunk over it. */
        void lay(Chunk ck, int X0, int Z0) {
            for (int z = Math.max(z0, Z0); z < Math.min(z0 + d, Z0 + CS); z++) for (int x = Math.max(x0, X0); x < Math.min(x0 + w, X0 + CS); x++) {
                int a = h * (x - x0 + w * (z - z0)), b = y0 + H * (x - X0 + CS * (z - Z0));
                for (int y = 0; y < h; y++) { int id = v[a + y]; if (id == NONE) continue; if (r[a + y] != 0) ck.D[b + y] = r[a + y]; else if (smooth(ck.T[b + y])) ck.D[b + y] = -128; ck.T[b + y] = (short) id; }
            }
        }
    }

    // ------------------------------------------------------------ the plan
    /** The same dungeon as Rust planned it: Dungeon.numbers in build/dungeon.rs. */
    Dungeon(Gen g, Site s, Gen.Feature f, Core.Numbers n) {
        owner = f; this.g = g; site = s; type = s.type; r = null; f.dungeon = this; vol = f.vol; top = s.y + 1; story(n.i(4)); heart = n.place(); book = n.place(); vault = n.place(); door = n.place();
        for (int k = n.i(); k > 0; k--) { Room q = new Room(n.i(), n.i(), null); q.x = n.i(); q.z = n.i(); q.y = n.i(); q.hx = n.i(); q.hz = n.i(); q.h = n.i(); q.use = Use.values()[n.i()]; for (int i = 0; i < 4; i++) q.doors[i] = n.i(); rooms.add(q); }
        for (int k = n.i(); k > 0; k--) { Dweller w = new Dweller(); w.x = n.d(); w.y = n.d(); w.z = n.d(); w.kind = Actor.Kind.values()[n.i()]; w.breed = Breed.values()[n.i()]; w.role = n.i(); w.id = n.i(); w.out = n.i() != 0; w.might = n.d(); w.name = w.role == WARDEN ? title() + " Warden" : w.role == BOSS ? keeper() : null; dwellers.add(w); }
        for (int k = n.i(); k > 0; k--) { Lock o = new Lock(); o.need = n.i(); o.word = new String[]{"The bars to the deepest hall rise", "The vault opens", "The way to the top is open"}[n.i()]; for (int i = n.i(); i > 0; i--) o.bars.add(n.i(4)); locks.add(o); }
        if (!type.vault()) return; for (int k = n.i(); k > 0; k--) halls.add(new Hall(n.i(), n.i(), n.i(), n.i(), n.i(), n.text())); for (int k = n.i(); k > 0; k--) acts.add(new Act(n.i(3), n.i(3), n.text())); answer = n.i(n.i()); for (int k = n.i(); k > 0; k--) stairs.add(n.i(3)); exit = n.place();
    }
    // Preserve identity while this site is in play, even if its weak cache entry ages out.
    private final Gen.Feature owner;
    Dungeon(Gen g, Site s, Gen.Feature f) {
        owner=f;
        this.g = g; site = s; type = s.type; r = new Rng(s.seed * 31 + 7); f.x = s.x; f.y = s.y; f.z = s.z; f.keepClear = s.deep ? 0 : 17; f.dungeon = this; top = s.y + 1;
        breed = switch (type) { case CRYPT -> Breed.GRAVE; case FORGE -> Breed.EMBER; case ICE -> Breed.FROST; case ROOTS -> Breed.MOSS; case CRYSTAL -> Breed.CRYSTAL; case TEMPLE -> Breed.TIDE; case TOWER -> Breed.STAR; default -> Breed.PLAIN; };
        int face = r.next(4); if (s.town != null) { double dx = s.town.x - s.x, dz = s.town.z - s.z; face = Math.abs(dx) > Math.abs(dz) ? dx < 0 ? 0 : 1 : dz < 0 ? 2 : 3; } /* the way out looks at the town: 0 -x, 1 +x, 2 -z, 3 +z */
        if (s.deep) face = widest(); story(r.next(Mob.NAMES.length), r.next(3), 60 + r.next(700), r.next(8)); door = new int[]{s.x + DX[face] * 9, top, s.z + DZ[face] * 9};
        if (type == Type.TOWER) { vol = new Vol(s.x - 9, top - 4, s.z - 9, s.x + 9, top + 66, s.z + 9); tower(f, face); }
        else {
            walk(face); int x0 = s.x - 14, x1 = s.x + 14, z0 = s.z - 14, z1 = s.z + 14, y0 = top; for (Room q : rooms) { x0 = Math.min(x0, q.x - q.hx - 4); x1 = Math.max(x1, q.x + q.hx + 4); z0 = Math.min(z0, q.z - q.hz - 4); z1 = Math.max(z1, q.z + q.hz + 4); y0 = Math.min(y0, q.y); }
            vol = new Vol(x0, y0 - 5, z0, x1, top + (type.wild ? 13 : site.deep ? 11 : 0), z1); if (type.wild) dig(face); else raise(f, face);
        } f.vol = vol;
        for (Room q : rooms) { furnish(q); if (!type.wild) age(q); } people(f, face); if (g.S.wilds && !type.wild) Dressing.dress(g, this, vol); hollow = null; reach = null; int R = Math.max(12, Math.max(Math.max(s.x - vol.x0, vol.x0 + vol.w - s.x), Math.max(s.z - vol.z0, vol.z0 + vol.d - s.z)));
        f.grow(s.x - R, s.z - R); f.grow(s.x + R, s.z + R);
    }
    private static final int[] DX = {-1, 1, 0, 0}, DZ = {0, 0, -1, 1};
    private double ground(double x, double z) { g.column(x + .5, z + .5, c); return c.h; }
    private Room at(int i, int j) { for (Room q : rooms) if (q.i == i && q.j == j) return q; return null; }

    /** Rooms on a grid: one way to the keeper, and branches. */
    private void walk(int face) {
        boolean den = type == Type.DEN; int want = den ? 3 : 5 + (int) (site.might * 2.4) + r.next(2), ox = site.x, oz = site.z, bi = DX[face], bj = DZ[face]; if (type.wild) { ox -= DX[face] * 21; oz -= DZ[face] * 21; }
        ArrayList<Room> way = new ArrayList<>(); int[] y = new int[want];
        for (int tr = 0; tr < 60; tr++) {
            way.clear(); rooms.clear(); int i = 0, j = 0; Room a = new Room(0, 0, Use.ENTRY); way.add(a); rooms.add(a);
            while (way.size() < want) { boolean ok = false; int q = r.next(4); for (int k = 0; k < 4 && !ok; k++, q = q + 1 & 3) { int p = i + DX[q], o = j + DZ[q]; if (Math.abs(p) > 3 || Math.abs(o) > 3 || at(p, o) != null || p == bi && o == bj) continue; i = p; j = o; ok = true; } if (!ok) break; Room n = new Room(i, j, way.size() == want - 1 ? Use.BOSS : way.size() == want - 2 && !den ? Use.GUARD : Use.HALL); way.add(n); rooms.add(n); }
            if (way.size() < want) continue; for (Room q : way) size(q, ox, oz);
            for (int k = 0; k < y.length; k++) { Room q = way.get(k); int lim = limit(q), last = k == 0 ? top - (type.wild ? 9 : 12) : y[k - 1] - (den ? r.next(2) : r.next(4)); y[k] = Math.max(16, Math.min(lim, last)); }
        for (int k = y.length - 1; k > 0; k--) y[k - 1] = Math.min(y[k - 1], y[k] + 4); if (!type.wild || y[0] >= top - 13) break; /* otherwise the way down would be too steep */
        }
        for (int k = 0; k < y.length; k++) { way.get(k).y = y[k]; if (k > 0) join(way.get(k - 1), way.get(k), false); }
        if (!den) { Link l = links.get(links.size() - 1); l.barred = true; }
        // side rooms: the vault behind the keeper, the heart, a store, more halls
        Room boss = way.get(way.size() - 1); if (!den) { Room v = beside(boss, Use.VAULT, ox, oz, bi, bj); if (v != null) links.get(links.size() - 1).barred = true; }
        Use[] extra = {Use.HEART, Use.STORE, Use.HALL, Use.HALL}; int n = den ? 1 : 2 + r.next(3); for (int e = 0; e < n; e++) for (int tr = 0; tr < 12; tr++) if (beside(way.get(den ? 1 : r.next(Math.max(1, way.size() - 2))), extra[e], ox, oz, bi, bj) != null) break;
        boolean has = false; for (Room q : rooms) has |= q.use == Use.HEART; if (!has) way.get(1).use = Use.HEART;
        for (Room a : rooms) for (int q = 1; q < 4; q += 2) { Room b = at(a.i + DX[q], a.j + DZ[q]); if (b == null || a.use.ordinal() >= 5 || b.use.ordinal() >= 5 || Math.abs(a.y - b.y) > 3 || a.doors[q] != 0 || r.next() > .4) continue; join(a, b, false); }
    }
    private void size(Room q, int ox, int oz) {
        int[] d = switch (q.use) { case ENTRY -> new int[]{4, 4, 6}; case HALL -> new int[]{3 + r.next(3), 3 + r.next(3), 5 + r.next(2)}; case GUARD -> new int[]{5, 5, 6}; case HEART -> new int[]{4, 4, 6}; case STORE -> new int[]{3, 3, 5}; case BOSS -> new int[]{6, 6, 9}; case VAULT -> new int[]{3, 3, 5}; };
        q.hx = d[0]; q.hz = d[1]; q.h = d[2]; if (type == Type.DEN) { q.hx = Math.min(5, q.hx); q.hz = Math.min(5, q.hz); q.h = Math.min(6, q.h); } q.x = ox + q.i * PITCH; q.z = oz + q.j * PITCH;
    }
    /** The highest floor that keeps the room well under the land above. */
    private int limit(Room q) { double m = 1e9; for (int b = -1; b <= 1; b++) for (int a = -1; a <= 1; a++) m = Math.min(m, ground(q.x + a * (q.hx + 2), q.z + b * (q.hz + 2))); return (int) m - q.h - 5; }
    private Room beside(Room a, Use u, int ox, int oz, int bi, int bj) {
        int q = r.next(4); for (int k = 0; k < 4; k++, q = q + 1 & 3) { int i = a.i + DX[q], j = a.j + DZ[q]; if (Math.abs(i) > 3 || Math.abs(j) > 3 || at(i, j) != null || i == bi && j == bj) continue; Room n = new Room(i, j, u); size(n, ox, oz); n.y = Math.max(16, a.y - (u == Use.VAULT ? 1 : r.next(3))); if (n.y > limit(n)) { n.y = limit(n); if (a.y - n.y > 4 || n.y < 16) continue; } rooms.add(n); join(a, n, false); return n; } return null;
    }
    private void join(Room a, Room b, boolean barred) { Link l = new Link(a, b); l.barred = barred; links.add(l); int q = side(a, b); a.doors[q] = 1; b.doors[q ^ 1] = 1; }
    private static int side(Room a, Room b) { return b.i < a.i ? 0 : b.i > a.i ? 1 : b.j < a.j ? 2 : 3; }

    // ------------------------------------------------------------ built places
    private int brick() { double q = r.next(); return type.wall == BR_MOSSY && q < .35 ? COBBLE : type.wall == BR_STONE && q < .18 ? BR_MOSSY : type.wall == BR_SAND && site.foe == Actor.Kind.BONELING && q < .10 ? RUNESTONE : type.wall == BR_SLATE && type != Type.BUNKER && q < .06 ? M_COPPER : type.wall; }
    private void raise(Gen.Feature f, int face) {
        for (Link l : links) passage(l, false);
        for (Room q : rooms) for (int z = -q.hz - 1; z <= q.hz + 1; z++) for (int x = -q.hx - 1; x <= q.hx + 1; x++) for (int y = -1; y <= q.h; y++) {
            boolean e = Math.abs(x) > q.hx || Math.abs(z) > q.hz; int v = y == -1 ? (x + z & 3) == 0 && (x - z & 3) == 0 && type.trim > 89 ? type.trim : type.floor : e || y == q.h ? brick() : AIR; if (e && y == q.h - 1 && !(Math.abs(x) > q.hx && Math.abs(z) > q.hz)) v = type.trim == LOG_OAK ? COBBLE : type.trim; vol.set(q.x + x, q.y + y, q.z + z, v); }
        for (Link l : links) passage(l, true); well(rooms.get(0)); if (site.deep) cavern(face); else entrance(f, face);
    }
    /** A straight passage with steps in the middle; the doorways are cut when the rooms stand. */
    private void passage(Link l, boolean doors) {
        Room a = l.a, b = l.b; int q = side(a, b), dx = DX[q], dz = DZ[q], ha = dx != 0 ? a.hx : a.hz, hb = dx != 0 ? b.hx : b.hz, n = PITCH - ha - hb - 3, drop = Math.abs(a.y - b.y), from = 1 + (n - drop) / 2, lv = a.y; boolean down = b.y < a.y;
        for (int k = 0; k <= n + 1; k++) {
            int x = a.x + dx * (ha + 1 + k), z = a.z + dz * (ha + 1 + k), was = lv, step = -1; if (k >= from && k < from + drop) { if (down) { lv--; step = lv; } else { step = lv; lv++; } } boolean gap = k == 0 || k == n + 1; if (gap != doors) continue;
            int lo = Math.min(was, lv), hi = Math.max(was, lv) + 4; for (int s = -2; s <= 2; s++) for (int y = lo - 1; y <= hi; y++) { boolean e = Math.abs(s) == 2 || y == hi; int X = x + dz * s, Z = z + dx * s; if (doors) { if (!e && y >= lo) vol.set(X, y, Z, AIR); continue; } vol.set(X, y, Z, y == lo - 1 ? type.floor : e ? brick() : y == step ? Blueprint.sh(type.wall, S_STAIR + (down ? q ^ 1 : q)) : AIR); }
            if (!doors && k == n / 2 + 1 && step < 0) { int s = r.next(2) == 0 ? 1 : -1; vol.set(x + dz * s, lo + 2, z + dx * s, Props.at(Props.WALL_LAMP, dz != 0 ? s * dz > 0 ? 0 : 1 : s * dx > 0 ? 2 : 3)); }
            if (!doors && !l.barred && drop < n - 1 && k == 1 && r.next() < .30 && l.a.use != Use.ENTRY && type != Type.FORT) for (int s = -1; s <= 1; s++) if (s != (site.seed >> 3) % 3 - 1) vol.set(x + dz * s, lo, z + dx * s, Props.at(Props.SPIKES, 3));
            if (doors && l.barred && k == n + 1) { Lock o = new Lock(); for (int s = -1; s <= 1; s++) for (int y = lo; y < hi; y++) o.bars.add(new int[]{x + dz * s, y, z + dx * s, Props.at(Props.BARS, dx != 0 ? 1 : 3)}); lock(l, o); }
        }
    }
    private void lock(Link l, Lock o) { for (int[] q : o.bars) vol.set(q[0], q[1], q[2], q[3]); o.need = l.b.use == Use.VAULT ? 2 : 1; o.word = l.b.use == Use.VAULT ? "The vault opens" : "The bars to the deepest hall rise"; locks.add(o); }
    /** Winding stairs from the surface down into the first room, two steps wide around an open middle. */
    private void well(Room q) {
        for (int y = q.y + q.h; y < top; y++) for (int z = -4; z <= 4; z++) for (int x = -4; x <= 4; x++) { boolean e = Math.abs(x) == 4 || Math.abs(z) == 4; vol.set(q.x + x, y, q.z + z, e ? y == top - 1 ? type.floor : brick() : AIR); }
        int y = top; int[][] turn = {{1, 0}, {0, 1}, {-1, 0}, {0, -1}}; land(q, -3, -3, y - 1);
        for (int s = 0; y > q.y; s = s + 1 & 3) {
            int dx = turn[s][0], dz = turn[s][1]; for (int k = -1; k <= 1 && y > q.y; k++) { y--; for (int w = 2; w <= 3; w++) { int x = dx * k + dz * w, z = dz * k - dx * w; vol.set(q.x + x, y, q.z + z, Blueprint.sh(type.wall, S_STAIR + (dx > 0 ? 1 : dx < 0 ? 0 : dz > 0 ? 3 : 2))); if (y > q.y) vol.set(q.x + x, y - 1, q.z + z, type.wall); } }
            if (y > q.y) { int cx = dx + dz > 0 ? s == 0 ? 2 : 2 : -3, cz = s == 0 || s == 3 ? -3 : 2; land(q, cx, cz, y - 1); if (y + 2 > q.y + q.h) vol.set(q.x + (cx < 0 ? -3 : 3), y + 2, q.z + (cz < 0 ? -3 : 3), Props.at(Props.WALL_LAMP, cx < 0 ? 1 : 0)); }
        }
        for (int k = top - 1; k > q.y + 3; k--) vol.set(q.x, k, q.z, k % 6 == 0 ? LANTERN : Props.at(Props.CHAIN, 3));
    }
    private void land(Room q, int x, int z, int y) { for (int b = 0; b < 2; b++) for (int a = 0; a < 2; a++) vol.set(q.x + x + a, y, q.z + z + b, type.floor); }

    /** The building over the stairs. The origin is the ground in front of the door, the stairs lie at z -6. */
    private void entrance(Gen.Feature f, int face) {
        Blueprint b = new Blueprint(type.label); int w = type.wall, t = type.trim; boolean ruin = type == Type.FORT || type == Type.TEMPLE; int tall = type == Type.FORT ? 7 : type == Type.FORGE ? 6 : type == Type.BUNKER ? 4 : 5;
        b.fill(-5, -1, -11, 5, -1, -1, type.floor); b.fill(-1, -1, 0, 1, -1, 1, type.floor);
        for (int z = -11; z <= -1; z++) for (int x = -5; x <= 5; x++) for (int y = 0; y < tall; y++) {
            boolean ex = Math.abs(x) == 5, ez = z == -11 || z == -1, post = ex && (z + 11) % 5 == 0 || ez && Math.abs(x) % 5 == 0 && x != 0; if (!ex && !ez) { b.set(x, y, z, AIR); continue; } if (z == -1 && Math.abs(x) < 2 && y < 4) { b.set(x, y, z, AIR); continue; }
            double broken = ruin ? 2.5 + 5 * Math.abs(g.N.n2(x * .35 + site.x, z * .35 + site.z)) + (post ? 2 : 0) : 99; if (y > broken) continue; if (type == Type.TEMPLE && !post && y > 0) continue; b.set(x, y, z, post ? type == Type.TEMPLE ? Blueprint.sh(MARBLE, S_PILLAR) : t : y == 2 && !ez && (z & 1) == 0 && type != Type.FORT ? AIR : brick()); }
        if (type == Type.BUNKER) for (int x = -6; x <= 6; x++) for (int z = -12; z <= 0; z++) { boolean e = Math.abs(x) == 6 || z == -12 || z == 0; b.set(x, 4, z, e ? Blueprint.sh(w, S_SLAB) : w); if (!e) b.set(x, 5, z, Math.abs(x) == 5 || z == -11 || z == -1 ? Blueprint.sh(w, S_SLAB) : GRASS | PLACED); } // a slab of masonry under turf
        else if (!ruin) { Blueprint.gable(b, -5, 5, -11, -1, tall, type == Type.FORGE ? ROOF_RED : ROOF_TEAL, w); for (int x = -4; x <= 4; x++) for (int z = -10; z <= -2; z++) if (b.get(x, tall, z) == 0) b.set(x, tall, z, AIR); }
        else if (type == Type.TEMPLE) for (int x = -5; x <= 5; x += 10) for (int z = -11; z <= -1; z++) if (r.next() < .72) b.set(x, tall, z, MARBLE);
        b.set(-2, 2, 0, Props.at(Props.WALL_LAMP, 3)); b.set(2, 2, 0, Props.at(Props.WALL_LAMP, 3)); b.set(-4, 0, -2, Props.at(type == Type.FORT ? Props.BARREL : type == Type.FORGE ? Props.ANVIL : Props.BRAZIER, 3)); b.set(4, 0, -2, Props.at(type == Type.FORT ? Props.RACK : Props.BRAZIER, 3)); b.set(4, 0, -10, Props.at(type == Type.CRYPT ? Props.STATUE : Props.CRATE, 3));
        if (type == Type.FORGE) { b.fill(-7, -1, -8, -6, 10, -7, BR_SLATE); b.set(-7, 11, -8, Props.at(Props.BRAZIER, 0)); b.set(-6, 11, -7, Props.at(Props.BRAZIER, 0)); }
        int turns = face == 3 ? 0 : face == 0 ? 1 : face == 2 ? 2 : 3, ox = site.x - spin(0, -6, turns)[0], oz = site.z - spin(0, -6, turns)[1]; f.stamp(g, b.rotated(turns), ox, top, oz);
        // what stands around it
        for (int i = 0; i < (type == Type.CRYPT ? 46 : 26); i++) {
            double a = r.next() * 6.283, d = 10 + r.next() * 9; int x = site.x + (int) (StrictMath.cos(a) * d), z = site.z + (int) (StrictMath.sin(a) * d), y = g.groundY(x + .5, z + .5) + 1; if (Math.abs(y - top) > 2 || Math.abs(x - door[0]) + Math.abs(z - door[2]) < 5) continue; int s = r.next(4);
            switch (type) {
                case CRYPT -> { f.add(x, y, z, Blueprint.sh(r.next(3) == 0 ? BR_MOSSY : COBBLE, (s & 1) == 0 ? S_PANEL_X : S_PANEL_Z), 0); if (r.next(3) == 0) f.add(x + 1, y, z, r.next(2) == 0 ? FL_WHITE : Props.at(Props.CANDLES, 3), 0); }
                case FORT -> { if (i % 4 == 0) { f.add(x, y, z, Props.at(Props.CRATE, s), 0); f.add(x + 1, y, z, Props.at(Props.BARREL, s), 0); } else if (i % 4 == 1) for (int k = 0; k < 2 + r.next(4); k++) f.add(x, y + k, z, brick(), 0); else if (i % 4 == 2) f.add(x, y, z, Props.at(Props.HAY, s), 0); else { f.add(x, y, z, Blueprint.sh(LOG_OAK, S_FENCE), 0); f.add(x, y + 1, z, Blueprint.sh(LOG_OAK, S_FENCE), 0); f.add(x, y + 2, z, Props.at(Props.BONEPILE, s), 0); } }
                case TEMPLE -> { int h = 1 + r.next(6); if (i < 11) for (int k = 0; k < h; k++) f.add(x, y + k, z, Blueprint.sh(MARBLE, S_PILLAR), 0); else if (i == 12) f.add(x, y, z, Props.at(Props.STATUE, s), 0); }
                default -> { if (i % 3 == 0) f.add(x, y, z, Props.at(i % 2 == 0 ? Props.GOODS : Props.CRATE, s), 0); else if (i < 8) f.add(x, y, z, Blueprint.sh(COBBLE, S_SLAB), 0); }
            }
        }
    }
    /** Deep down there is no house over the stairs: a dome cut into the rock, a paved ring with pillars, and lights that somebody left burning. */
    private void cavern(int face) {
        Noise N = g.N; for (int z = -11; z <= 11; z++) for (int x = -11; x <= 11; x++) for (int y = 0; y <= 10; y++) { double a = x / 9.2, b = (y - .5) / 8.2, k = z / 9.2, d = (Math.sqrt(a * a + b * b + k * k) - 1) * 8 + .7 * N.n3((site.x + x) * .2, y * .2, (site.z + z) * .2); int i = vol.at(site.x + x, top + y, site.z + z); if (d < .8 && i >= 0 && vol.v[i] == NONE) { if (d < 0) vol.rock(site.x + x, top + y, site.z + z, AIR, d); } }
        for (int z = -7; z <= 7; z++) for (int x = -7; x <= 7; x++) { int m = Math.max(Math.abs(x), Math.abs(z)); if (m <= 4 || x * x + z * z > 62) continue; for (int y = 1; y <= 3; y++) vol.set(site.x + x, top - y, site.z + z, y == 1 ? (x + z & 3) == 0 && type.trim > 89 ? type.trim : type.floor : brick()); }
        for (int a = -1; a <= 1; a += 2) for (int b = -1; b <= 1; b += 2) { int x = site.x + a * 5, z = site.z + b * 5; for (int y = 0; y < 6; y++) vol.set(x, top + y, z, y == 0 || y == 5 ? type.trim : Blueprint.sh(type.trim == LOG_OAK ? BR_STONE : type.trim, S_PILLAR)); vol.set(x - a, top + 4, z, Props.at(Props.WALL_LAMP, a > 0 ? 0 : 1)); }
        int dx = DX[face], dz = DZ[face]; for (int s = -1; s <= 1; s += 2) { vol.set(site.x + dx * 6 + dz * s * 2, top, site.z + dz * 6 + dx * s * 2, Props.at(Props.STATUE, face)); vol.set(site.x + dx * 6 + dz * s * 3, top, site.z + dz * 6 + dx * s * 3, Props.at(Props.CANDLES, 3)); }
        for (int s = -4; s <= 4; s++) if (Math.abs(s) > 1) for (int q = 0; q < 4; q++) { int w = 4; if (q == face) continue; vol.set(site.x + (DX[q] != 0 ? DX[q] * w : s), top, site.z + (DZ[q] != 0 ? DZ[q] * w : s), Blueprint.sh(type.wall, S_SLAB)); }
    }
    private static int[] spin(int x, int z, int turns) { for (int t = 0; t < turns; t++) { int n = -z; z = x; x = n; } return new int[]{x, z}; }

    /** One room over the other; the stairs climb along the walls. The keeper lives on top, close to the sky. */
    private void tower(Gen.Feature f, int face) {
        int n = 5 + (int) (site.might * 3) + r.next(2), high = 6; Blueprint base = new Blueprint("tower"); for (int z = -8; z <= 8; z++) for (int x = -8; x <= 8; x++) if (in(x, z) || edge(x, z)) base.set(x, -1, z, type.trim); f.stamp(g, base, site.x, top, site.z);
        for (int k = 0; k <= n; k++) {
            Room q = new Room(0, k, k == 0 ? Use.ENTRY : k == n - 1 ? Use.BOSS : k == n - 2 ? Use.GUARD : k == 1 ? Use.HEART : k == n ? Use.VAULT : k == 2 ? Use.STORE : Use.HALL); q.x = site.x; q.z = site.z; q.y = top + k * high; q.hx = q.hz = 6; q.h = high - 1; rooms.add(q); boolean roof = k == n;
            for (int z = -8; z <= 8; z++) for (int x = -8; x <= 8; x++) {
                boolean in = in(x, z), ed = !in && edge(x, z); if (!in && !ed) { if (roof && Math.max(Math.abs(x), Math.abs(z)) <= 8 && Math.abs(x) + Math.abs(z) <= 13) { vol.set(q.x + x, q.y - 1, q.z + z, type.trim); if ((x + z & 1) == 0) vol.set(q.x + x, q.y, q.z + z, type.wall); } continue; }
                for (int y = -1; y < (roof ? 2 : high - 1); y++) { boolean corner = Math.abs(x) + Math.abs(z) >= 11, window = !roof && y >= 1 && y <= 2 && (x == 0 || z == 0) && k > 0; int v = y == -1 ? in ? k == 0 ? MARBLE : type.floor : type.trim : in ? AIR : roof ? y == 0 || (x + z & 1) == 0 ? type.wall : AIR : window ? Blueprint.sh(GLASS, x == 0 ? S_PANEL_X : S_PANEL_Z) : corner && y < high - 2 ? type.trim : y == high - 2 ? type.trim : type.wall; vol.set(q.x + x, q.y + y, q.z + z, v); }
            }
        }
        for (int k = 0; k < n; k++) { int q = k & 3, y = rooms.get(k).y; Lock o = null; if (k == n - 2) o = new Lock(); // stairs along a wall, then a hole in the ceiling
            for (int j = 0; j < high; j++) for (int w = 5; w <= 6; w++) { int[] p = lane(q, j - 3, w); for (int u = 0; u < j; u++) vol.set(site.x + p[0], y + u, site.z + p[1], type.trim); vol.set(site.x + p[0], y + j, site.z + p[1], Blueprint.sh(type.trim, S_STAIR + p[2])); if (j >= 2) vol.set(site.x + p[0], y + high - 1, site.z + p[1], j == high - 1 ? Blueprint.sh(type.trim, S_STAIR + p[2]) : AIR); if (o != null && j >= 2 && j < high - 1) o.bars.add(new int[]{site.x + p[0], y + high - 1, site.z + p[1], Props.at(Props.BARS, 3)}); }
            if (o != null) { for (int[] e : o.bars) vol.set(e[0], e[1], e[2], e[3]); o.need = 1; o.word = "The way to the top is open"; locks.add(o); }
            int[] l = lane(q + 2, 2, 6); if (k > 0) vol.set(site.x + l[0], y + 2, site.z + l[1], Props.at(Props.WALL_LAMP, new int[]{3, 0, 2, 1}[q + 2 & 3])); }
        for (int s = -1; s <= 1; s++) for (int y = 0; y < 4; y++) vol.set(site.x + (DX[face] != 0 ? DX[face] * 7 : s), top + y, site.z + (DZ[face] != 0 ? DZ[face] * 7 : s), y == 3 ? type.trim : AIR); vol.set(site.x - 2, top, site.z - 2, Props.at(Props.BRAZIER, 3)); vol.set(site.x + 2, top, site.z + 2, Props.at(Props.BRAZIER, 3));
        door = new int[]{site.x + DX[face] * 9, top, site.z + DZ[face] * 9};
    }
    /** Along wall q: a runs with the stairs, w away from the middle. The third number is the side the steps rise to, as a stair shape. */
    private static int[] lane(int q, int a, int w) { return switch (q & 3) { case 0 -> new int[]{a, -w, 0}; case 1 -> new int[]{w, a, 2}; case 2 -> new int[]{-a, w, 1}; default -> new int[]{-w, -a, 3}; }; }
    private static boolean in(int x, int z) { return Math.abs(x) <= 6 && Math.abs(z) <= 6 && Math.abs(x) + Math.abs(z) <= 10; }
    private static boolean edge(int x, int z) { for (int b = -1; b <= 1; b++) for (int a = -1; a <= 1; a++) if (in(x + a, z + b)) return true; return false; }

    // ------------------------------------------------------------ grown and dug places
    private void dig(int face) {
        hollow = new float[vol.v.length]; Arrays.fill(hollow, 9); Noise N = g.N; int bx = -DX[face], bz = -DZ[face]; Room e = rooms.get(0);
        for (Room q : rooms) { double hx = q.hx + 1.4, hz = q.hz + 1.4, hy = q.h * .82, cy = q.y + q.h * .22; carve(q.x - q.hx - 3, q.y - 3, q.z - q.hz - 3, q.x + q.hx + 3, q.y + q.h + 3, q.z + q.hz + 3, (x, y, z) -> { double a = (x - q.x - .5) / hx, b = (y - cy) / hy, k = (z - q.z - .5) / hz, l = Math.sqrt(a * a + b * b + k * k); return Math.max((l - 1) * Math.min(hy, hx) + .8 * N.n3(x * .23, y * .23, z * .23), q.y - y); }); }
        for (Link l : links) { Room a = l.a, b = l.b; tunnel(a.x + .5, a.y, a.z + .5, b.x + .5, b.y, b.z + .5, (side(a, b) < 2 ? a.hx : a.hz) - 1, (side(a, b) < 2 ? b.hx : b.hz) - 1); }
        tunnel(site.x + .5 - bx * 11, top, site.z + .5 - bz * 11, e.x + .5, e.y, e.z + .5, 6, 3); boolean deep = site.deep; double qx = site.x + .5 - bx * 8, qz = site.z + .5 - bz * 8; Gen.Col here = new Gen.Col();
        if (deep) carve((int) qx - 9, top - 3, (int) qz - 9, (int) qx + 9, top + 9, (int) qz + 9, (x, y, z) -> { double a = (x - qx) / 6.4, b = (y - top - .6) / 5.2, k = (z - qz) / 6.4; return Math.max((Math.sqrt(a * a + b * b + k * k) - 1) * 5.4 + .9 * N.n3(x * .2, y * .2, z * .2), top - y); });
        // a knoll over the way in
        double mx = site.x + .5 + bx * 2.5, mz = site.z + .5 + bz * 2.5; int rock = type == Type.ROOTS ? ANCIENTWOOD : type == Type.ICE ? ICE : type == Type.CRYSTAL ? SLATE : STONE;
        for (int z = vol.z0; z < vol.z0 + vol.d; z++) for (int x = vol.x0; x < vol.x0 + vol.w; x++) {
            double gy = ground(x, z), dq = deep ? Math.hypot(x + .5 - qx, z + .5 - qz) : 99; if (dq < 13) g.column(x + .5, z + .5, here); double da = Math.hypot(x + .5 - mx, z + .5 - mz), ang = Math.atan2(z + .5 - mz, x + .5 - mx), R = type == Type.ROOTS ? 5.4 + 1.5 * StrictMath.cos(ang * 6) : 7.6; boolean near = da < 13 && !deep;
            for (int y = vol.y0; y < vol.y0 + vol.h; y++) {
                int i = vol.at(x, y, z); double h = hollow[i], land = gy - (y + .5), knoll = -9; if (near) { double u = (y + .5 - top + 2); knoll = type == Type.ROOTS ? Math.min(R + StrictMath.exp(-Math.max(0, u - 1) * .5) * 2.2 - u * .22 - da, 9.4 - u) : (1 - Math.sqrt(da * da / (R * R) + u * u / 60)) * 5 + .9 * N.n3(x * .21, y * .21, z * .21); }
                double solid = Math.max(land, knoll); if (dq < 13 && h < 1.9 && h > 0 && y >= top) { double cd = g.caveD(here, x + .5, y + .5, z + .5); if (cd <= 0) { vol.rock(x, y, z, AIR, Math.max(-1, cd)); continue; } solid = Math.min(solid, cd); } if (h < 1.9 && (solid > -.2 || h < 0)) { double d = Math.min(solid, h); if (h >= 1 && knoll <= land && land > 1) d = 1; if (d <= 0 && land < -1 && knoll < -1) continue; vol.rock(x, y, z, knoll > land ? rock : h > .2 && y + 1 <= floorAt(x, z, y) ? type.floor : type.wall, d); } else if (knoll > -1 && knoll > land - .5 && y > gy - 3) vol.rock(x, y, z, rock, solid);
            }
        }
        for (Link l : links) if (l.barred) bars(l); if (type == Type.MINE) for (Link l : links) if (!l.barred) frame(l); mouth(bx, bz);
    }
    private interface Field { double at(double x, double y, double z); }
    private void carve(int x0, int y0, int z0, int x1, int y1, int z1, Field f) { for (int z = z0; z <= z1; z++) for (int x = x0; x <= x1; x++) for (int y = y0; y <= y1; y++) { int i = vol.at(x, y, z); if (i >= 0) hollow[i] = (float) Math.min(hollow[i], f.at(x + .5, y + .5, z + .5)); } }
    /** A round passage with a flat floor; it stays level for la and lb metres at its ends and slopes between them. */
    private void tunnel(double ax, double ay, double az, double bx, double by, double bz, double la, double lb) {
        double l = Math.hypot(bx - ax, bz - az), ux = (bx - ax) / l, uz = (bz - az) / l; Noise N = g.N;
        carve((int) Math.min(ax, bx) - 5, (int) Math.min(ay, by) - 4, (int) Math.min(az, bz) - 5, (int) Math.max(ax, bx) + 5, (int) Math.max(ay, by) + 7, (int) Math.max(az, bz) + 5, (x, y, z) -> {
            double t = (x - ax) * ux + (z - az) * uz, p = Math.abs((x - ax) * uz - (z - az) * ux), k = Math.max(0, Math.min(1, (t - la) / Math.max(1, l - la - lb))), fl = ay + (by - ay) * k, over = Math.max(0, Math.max(-t, t - l)); p = Math.hypot(p, over);
            return Math.max((Math.hypot(p / 2.0, (y - fl - 1.35) / 2.25) - 1) * 2 + .45 * N.n3(x * .3, y * .3, z * .3), fl - y); });
    }
    /** Is this the rock right under a floor? */
    private double floorAt(int x, int z, int y) { int i = vol.at(x, y + 1, z), k = vol.at(x, y + 2, z); return i >= 0 && hollow[i] < 0 || k >= 0 && hollow[k] < 0 ? y + 1 : -1; }
    private void bars(Link l) {
        Lock o = new Lock(); int q = side(l.a, l.b), mx = (l.a.x + l.b.x) / 2, mz = (l.a.z + l.b.z) / 2; for (int s = -4; s <= 4; s++) for (int y = Math.min(l.a.y, l.b.y) - 1; y <= Math.max(l.a.y, l.b.y) + 6; y++) { int x = mx + DZ[q] * s, z = mz + DX[q] * s, i = vol.at(x, y, z); if (i >= 0 && hollow[i] < .5 && vol.v[i] != NONE) o.bars.add(new int[]{x, y, z, Props.at(Props.BARS, DX[q] != 0 ? 1 : 3)}); } lock(l, o);
    }
    /** Pit props: two posts and a beam. */
    private void frame(Link l) {
        int q = side(l.a, l.b), dx = DX[q], dz = DZ[q], ha = dx != 0 ? l.a.hx : l.a.hz, hb = dx != 0 ? l.b.hx : l.b.hz; for (int k = ha + 2; k < PITCH - hb - 1; k += 3) { int x = l.a.x + dx * k, z = l.a.z + dz * k, fy = floor(x, z, Math.max(l.a.y, l.b.y) + 2); if (fy < 0) continue; for (int s = -2; s <= 2; s++) for (int y = 0; y <= 3; y++) if (Math.abs(s) == 2 || y == 3) vol.set(x + dz * s, fy + y, z + dx * s, y == 3 ? LOG_PINE : Blueprint.sh(LOG_PINE, S_PILLAR)); vol.set(x, fy + 2, z, k % 2 == 0 ? LANTERN : AIR); }
    }
    /** The first free cell over the floor, searching down from y; -1 when there is none. */
    private int floor(int x, int z, int y) { for (int k = 0; k < 14; k++, y--) if (open(x, y, z) && !open(x, y - 1, z)) return y; return -1; }
    private boolean open(int x, int y, int z) { int i = vol.at(x, y, z); return i >= 0 && vol.v[i] == AIR && (vol.r[i] == 0 || vol.r[i] < -20); }
    /** Adds a spike or a root: a tapering rod of round material. */
    private void grow(double x, double y, double z, double dx, double dy, double dz, double len, double r0, double r1, int id) {
        double l = Math.sqrt(dx * dx + dy * dy + dz * dz); dx /= l; dy /= l; dz /= l; double e = Math.max(r0, r1) + 1.2, ex = x + dx * len, ey = y + dy * len, ez = z + dz * len;
        for (int k = (int) (Math.min(z, ez) - e); k <= Math.max(z, ez) + e; k++) for (int i = (int) (Math.min(x, ex) - e); i <= Math.max(x, ex) + e; i++) for (int j = (int) (Math.min(y, ey) - e); j <= Math.max(y, ey) + e; j++) {
            double px = i + .5 - x, py = j + .5 - y, pz = k + .5 - z, t = Math.max(0, Math.min(len, px * dx + py * dy + pz * dz)), d = r0 + (r1 - r0) * t / len - Math.sqrt(sq(px - dx * t) + sq(py - dy * t) + sq(pz - dz * t)); if (d <= -.9) continue; int q = vol.at(i, j, k); if (q < 0) continue; boolean none = vol.v[q] == NONE; if (none ? d <= 0 || j < (site.deep ? top : ground(i, k)) - 1 : vol.r[q] == 0 || d * 127 <= vol.r[q] || vol.v[q] != AIR && !smooth(vol.v[q])) continue; vol.rock(i, j, k, d > 0 ? id : AIR, d); }
    }
    private static double sq(double v) { return v * v; }
    /** A cluster of eggs on the floor. */
    private void eggs(double x, double y, double z, int n) { for (int k = 0; k < n; k++) { double a = r.next() * 6.283, d = k * .5; int fx = (int) Math.floor(x + StrictMath.cos(a) * d), fz = (int) Math.floor(z + StrictMath.sin(a) * d), fy = floor(fx, fz, (int) y + 2); if (fy < 0) continue; grow(fx + .5, fy + .1, fz + .5, 0, 1, 0, .5 + r.next() * .3, .62, .46, STEMFLESH); } }
    /** Signs of what waits inside. */
    private void mouth(int bx, int bz) {
        int fx = site.x - bx * 6, fz = site.z - bz * 6; switch (type) {
            case MINE -> { for (int k = 0; k < 2; k++) for (int s = -3; s <= 3; s++) for (int y = 0; y <= 4; y++) if (Math.abs(s) == 3 || y == 4) vol.set(fx + bx * k * 3 + bz * s, top + y, fz + bz * k * 3 + bx * s, y == 4 ? LOG_PINE : Blueprint.sh(LOG_PINE, S_PILLAR)); vol.set(fx, top + 3, fz, LANTERN); vol.set(fx - bx * 2 + bz * 5, top, fz - bz * 2 + bx * 5, Props.at(Props.LOGPILE, 3)); vol.set(fx - bx * 2 - bz * 5, top, fz - bz * 2 - bx * 5, Props.at(Props.BARREL, 3)); }
            case CRYSTAL -> { for (int k = 0; k < 7; k++) { double a = k * .9 + r.next() * .5, d = 5.5 + r.next() * 2.5, x = site.x + bx * 2.5 + StrictMath.cos(a) * d, z = site.z + bz * 2.5 + StrictMath.sin(a) * d; if ((x - site.x) * -bx + (z - site.z) * -bz > 3) continue; grow(x, top - 1, z, StrictMath.cos(a) * .35, 1, StrictMath.sin(a) * .35, 3 + r.next() * 5, .9, .15, r.next(3) == 0 ? CRYSTAL_PINK : CRYSTAL_CYAN); } }
            case ICE -> { for (int k = 0; k < 8; k++) { double a = k * .8, d = 6.6; double x = site.x + bx * 2.5 + StrictMath.cos(a) * d, z = site.z + bz * 2.5 + StrictMath.sin(a) * d; if ((x - site.x) * -bx + (z - site.z) * -bz > 3) continue; grow(x, top - 1, z, StrictMath.cos(a) * .15, 1, StrictMath.sin(a) * .15, 4 + r.next() * 5, 1, .1, ICE); } }
            case HIVE -> { /* a lip of wax around the way in, with drips and the first eggs */
                for (int k = 0; k < 11; k++) { double a = k * .571, d = 4.6 + r.next() * 1.2, x = site.x + .5 + bx * 1.5 + StrictMath.cos(a) * d, z = site.z + .5 + bz * 1.5 + StrictMath.sin(a) * d; if ((x - site.x) * -bx + (z - site.z) * -bz > 3.4) continue; grow(x, top - 1, z, -StrictMath.cos(a) * .22, 1, -StrictMath.sin(a) * .22, 3.4 + r.next() * 4, 1.15, .35, COMB); }
                for (int k = 0; k < 6; k++) { double a = r.next() * 6.283, d = 5 + r.next() * 3; eggs(fx + StrictMath.cos(a) * d, top, fz + StrictMath.sin(a) * d, 2); } }
            case ROOTS -> { for (int k = 0; k < 7; k++) { double a = k * .9 + .3, x = site.x + bx * 2.5 + StrictMath.cos(a) * 5, z = site.z + bz * 2.5 + StrictMath.sin(a) * 5; if ((x - site.x) * -bx + (z - site.z) * -bz > 3) continue; grow(x, top + 2.4, z, StrictMath.cos(a), -.42, StrictMath.sin(a), 7, 1.1, .3, ANCIENTWOOD); } vol.set(fx + bz * 3, top, fz + bx * 3, GLOWCAP); vol.set(fx - bz * 3, top, fz - bx * 3, GLOWCAP); }
            default -> { for (int k = 0; k < 5; k++) { int x = fx - bx * r.next(4) + bz * (r.next(9) - 4), z = fz - bz * r.next(4) + bx * (r.next(9) - 4), y = site.deep ? floor(x, z, top + 2) : g.groundY(x + .5, z + .5) + 1; if (y > 0 && vol.at(x, y, z) >= 0) vol.set(x, y, z, Props.at(Props.BONEPILE, r.next(4))); } }
        }
    }

    // ------------------------------------------------------------ what is in the rooms
    /** A free place for a thing on the floor along a wall, away from the doors, or null. */
    private int[] wallside(Room q) {
        for (int tr = 0; tr < 30; tr++) { int s = r.next(4), len = s < 2 ? q.hz : q.hx, o = r.next(len * 2 + 1) - len; if (Math.abs(o) < 2) continue; int in = type.wild ? r.next(2) : 0, x = q.x + (s == 0 ? -q.hx + in : s == 1 ? q.hx - in : o), z = q.z + (s == 2 ? -q.hz + in : s == 3 ? q.hz - in : o), y = type.wild ? floor(x, z, q.y + 2) : q.y; if (y < 0 || Math.abs(y - q.y) > 1 || !open(x, y, z) || open(x, y - 1, z)) continue; if (type == Type.TOWER && (!in(x - site.x, z - site.z) || !open(x, y + 1, z) || vol.get(x, y - 1, z) == Props.at(Props.BARS, 3))) continue; return new int[]{x, y, z, s ^ 1}; }
        return null;
    }
    private void put(Room q, int id, int n) { for (int i = 0; i < n; i++) { int[] p = wallside(q); if (p == null) continue; int a = old(id, p); if (a != id) { vol.set(p[0], p[1], p[2], Props.at(a, p[3])); r.next(16); } else vol.set(p[0], p[1], p[2], Props.is(id) ? Props.at(id, p[3], r.next(16)) : id); } }
    /** The dark furniture of old places instead of the everyday kind, where it belongs. */
    private int old(int id, int[] p) {
        double h = shade(p), k = h * 7 % 1; if (h > .55) return id; String n = switch (type) {
            case CRYPT, TEMPLE, ICE -> switch (id) { case Props.VASES, Props.BONEPILE -> k < .5 ? "Ossuary Urn" : k < .7 ? "Vigil Kneeler" : null; case Props.STATUE -> "Saint Reliquary"; case Props.LECTERN -> "Vigil Kneeler"; case Props.CANDLES -> k < .3 ? "Saint Reliquary" : null; default -> null; };
            case TOWER -> switch (id) { case Props.BOTTLES -> k < .5 ? "Stillroom Bench" : "Apothecary Drawers"; case Props.MAPTABLE, Props.LECTERN -> "Raven Bureau"; case Props.CHAIR -> "Mourning Settee"; case Props.CRATE -> "Vesper Wardrobe"; case Props.VASES -> k < .5 ? "Crypt Mirror" : "Ossuary Urn"; default -> null; };
            case FORT -> switch (id) { case Props.CAULDRON -> "Iron Cookstove"; case Props.RACK -> "Fletchers Rack"; case Props.HAY -> "Pilgrim Cot"; case Props.BARREL -> "Tavern Tap"; case Props.DUMMY -> "Tanners Frame"; case Props.CRATE -> k < .4 ? "Tithe Coffer" : null; default -> null; };
            case MINE -> id == Props.BARREL ? "Tavern Tap" : id == Props.SACKS ? "Pilgrim Cot" : null; default -> null; }; return n == null ? id : Home.id(n);
    }
    private double shade(int[] p) { long h = (p[0] + site.x) * 73428767L ^ (p[2] + site.z) * 912931L ^ p[1] * 19349663L; h = (h ^ h >>> 13) * 1274126177L; return ((h ^ h >>> 16) & 0xffff) / 65536.; }
    private void free(int x, int y, int z, int v) { if (open(x, y, z) && !open(x, y - 1, z)) vol.set(x, y, z, v); }
    private int[] chest(Room q, int dx, int dz) { for (int[] o : new int[][]{{dx, dz}, {0, 0}, {1, 1}, {-1, 1}, {1, -1}, {-1, -1}, {2, 0}, {0, 2}}) { int x = q.x + o[0], z = q.z + o[1], y = type.wild ? floor(x, z, q.y + 2) : q.y; if (y >= 0 && open(x, y, z) && !open(x, y - 1, z)) { vol.set(x, y, z, CHEST); return new int[]{x, y, z}; } } return null; }
    private void furnish(Room q) {
        int k = r.next(3), big = Math.min(q.hx, q.hz); boolean wild = type.wild;
        if (!wild && big >= 5 && type != Type.TOWER) for (int b = -1; b <= 1; b += 2) for (int a = -1; a <= 1; a += 2) { int x = q.x + a * (q.hx - 2), z = q.z + b * (q.hz - 2); for (int y = 0; y < q.h; y++) vol.set(x, q.y + y, z, y == 0 || y == q.h - 1 ? type.trim : Blueprint.sh(type.trim == LOG_OAK ? BR_STONE : type.trim, S_PILLAR)); }
        if (!wild && type != Type.TOWER && q.use != Use.ENTRY) for (int s = 0; s < 4; s++) if (q.doors[s] == 0 || q.use == Use.BOSS) { int o = q.use == Use.BOSS ? 3 : 0, x = q.x + (s < 2 ? DX[s] * q.hx : o), z = q.z + (s < 2 ? o : DZ[s] * q.hz); vol.set(x, q.y + 2, z, Props.at(Props.WALL_LAMP, s ^ 1)); if (q.use != Use.BOSS && r.next() < .5) break; }
        if (wild) for (int i = 0; i < (q.use == Use.BOSS ? 8 : 4) + (type == Type.CRYSTAL ? 4 : 0); i++) grown(q, i);
        switch (q.use) {
            case HEART -> { heart(q); return; } case VAULT -> { vault = chest(q, 0, 0); put(q, type == Type.FORT ? Props.CRATE : Props.VASES, 2); put(q, M_GOLD, 1 + (int) (site.might * 2)); return; }
            case STORE -> { chest(q, 0, 0); put(q, Props.CRATE, 2); put(q, Props.BARREL, 2); put(q, Props.WEB, 1); return; } case ENTRY -> { put(q, type == Type.CRYPT ? Props.BONEPILE : Props.VASES, wild ? 0 : 2); if (type == Type.TEMPLE) for (int z = -1; z <= 1; z++) for (int x = -1; x <= 1; x++) { vol.set(q.x + x, q.y - 1, q.z + z, WATER); vol.set(q.x + x, q.y - 2, q.z + z, type.floor); } return; } default -> { } }
        if (q.use == Use.BOSS) { if (type != Type.TOWER && type != Type.DEN && !wild) free(q.x, q.y, q.z, Props.at(type == Type.FORGE ? Props.ANVIL : Props.THRONE, 3)); if (type == Type.TOWER) free(q.x + 2, q.y, q.z + 2, Props.at(Props.TELESCOPE, 0)); if (type == Type.CRYPT || type == Type.TEMPLE) free(q.x - 3, q.y, q.z, Props.at(Home.id("Bone Altar"), 3)); put(q, Props.BRAZIER, wild && type != Type.MINE ? 0 : 2); if (type == Type.ROOTS || type == Type.DEN) put(q, GLOWCAP, 6); put(q, Props.BONEPILE, 2); if (vaultless()) vault = chest(q, 0, 3); return; }
        switch (type) {
            case CRYPT -> { if (k == 0) for (int s = -1; s <= 1; s += 2) for (int o = -q.hz + 1; o < q.hz; o += 3) free(q.x + s * (q.hx - 1), q.y, q.z + o, Props.at(Props.COFFIN, 3)); else if (k == 1) { put(q, Props.BONEPILE, 4); put(q, Props.WEB, 2); } else { free(q.x, q.y, q.z, Props.at(Props.STATUE, r.next(4))); put(q, Props.CANDLES, 3); } }
            case FORT -> { if (k == 0) { put(q, Props.RACK, 2); put(q, Props.DUMMY, 1); put(q, Props.CRATE, 2); } else if (k == 1) { free(q.x, q.y, q.z, Props.at(Props.TABLE, 0)); put(q, Props.CHAIR, 2); put(q, Props.CAULDRON, 1); put(q, Props.SACKS, 2); } else put(q, Props.HAY, 5); put(q, Props.BARREL, 1); }
            case HIVE -> { ore(q, 9); put(q, k == 0 ? Props.WEB : k == 1 ? Props.BONEPILE : GLOWCAP, 2); }
            case MINE -> { put(q, Props.LOGPILE, 1); put(q, Props.CRATE, 2); put(q, k == 0 ? Props.BARREL : k == 1 ? Props.GRINDSTONE : Props.SACKS, 2); ore(q, 26); }
            case TEMPLE -> { if (k == 0 && big > 2) for (int z = -big + 2; z <= big - 2; z++) for (int x = -big + 2; x <= big - 2; x++) { if (Math.abs(x) == big - 2 && Math.abs(z) == big - 2 && big > 3) continue; vol.set(q.x + x, q.y - 1, q.z + z, WATER); vol.set(q.x + x, q.y - 2, q.z + z, type.floor); } else if (k == 1) { put(q, SHELF, 4); put(q, Props.LECTERN, 1); } else { free(q.x, q.y, q.z, Props.at(Props.STATUE, r.next(4))); put(q, Props.VASES, 3); } }
            case FORGE -> { if (k == 0) for (int s = -1; s <= 1; s += 2) for (int o = -q.hz + 1; o < q.hz; o++) { if (Math.abs(o) < 2) continue; vol.set(q.x + s * (q.hx - 1), q.y - 1, q.z + o, LAVA); vol.set(q.x + s * (q.hx - 1), q.y - 2, q.z + o, type.wall); } else if (k == 1) { put(q, FURNACE, 2); put(q, Props.ANVIL, 1); put(q, Props.LOGPILE, 1); } else { put(q, Props.RACK, 2); put(q, Props.GOODS, 1); put(q, Props.GRINDSTONE, 1); } }
            case TOWER -> { if (k == 0) { put(q, SHELF, 4); put(q, Props.LECTERN, 1); } else if (k == 1) { put(q, Props.MAPTABLE, 1); put(q, Props.CHAIR, 1); put(q, Props.VASES, 2); } else { put(q, Props.BOTTLES, 2); put(q, Props.CAULDRON, 1); put(q, Props.CRATE, 1); } put(q, Props.CANDLES, 1); }
            case BUNKER -> { if (k == 0) { for (int s = -1; s <= 1; s += 2) for (int o = -q.hz + 1; o < q.hz; o += 2) if (Math.abs(o) > 1) free(q.x + s * (q.hx - 1), q.y, q.z + o, Props.at(Props.HAY, 3)); put(q, Props.CRATE, 1); } else if (k == 1) { put(q, BENCH, 1); put(q, FURNACE, 1); put(q, Props.RACK, 1); put(q, Props.ANVIL, 1); put(q, Props.BARREL, 1); } else { free(q.x, q.y, q.z, Props.at(Props.TABLE, 0)); put(q, Props.CHAIR, 2); put(q, SHELF, 3); put(q, Props.MAPTABLE, 1); put(q, Props.SACKS, 2); } }
            case ICE -> { put(q, Props.STATUE, k); put(q, Props.COFFIN, k == 0 ? 2 : 0); } case ROOTS -> { put(q, Props.WEB, 2); put(q, GLOWCAP, 5); put(q, MOONBLOOM, 1); } case CRYSTAL -> ore(q, 16); default -> { put(q, Props.BONEPILE, 3); put(q, Props.HAY, 2); }
        }
        if (r.next() < .30 + site.might * .2 && type != Type.DEN) { int[] p = wallside(q); if (p != null) vol.set(p[0], p[1], p[2], CHEST); }
    }
    /** What time leaves in a built room: webs in the corners, faded banners, chains, fallen stones. */
    private void age(Room q) {
        boolean tower = type == Type.TOWER; int dye = r.next(16), up = q.y + q.h - 1 - (tower ? 1 : 0); for (int b = -1; b <= 1; b += 2) for (int a = -1; a <= 1; a += 2) if (!tower && r.next() < .45) air(q.x + a * q.hx, up, q.z + b * q.hz, Props.at(Props.WEB, a < 0 ? 1 : 0));
        for (int s = 0; s < 4; s++) { int len = s < 2 ? q.hz : q.hx; for (int o = -len + 1; o < len; o += 2) { if (Math.abs(o) < 2 || r.next() > .30) continue; int x = q.x + (s < 2 ? DX[s] * q.hx : o), z = q.z + (s < 2 ? o : DZ[s] * q.hz), y = q.y + Math.min(q.h - 2, 3); if (vol.get(x + DX[s], y, z + DZ[s]) == NONE || !solid(x + DX[s], y, z + DZ[s])) continue; air(x, y, z, Props.at(type == Type.FORGE ? Props.CHAIN : Props.BANNER, s ^ 1, site.foe == Actor.Kind.GRUK ? 14 : dye)); } }
        if (q.use != Use.ENTRY && !tower) for (int i = 0; i < 2 + q.hx; i++) { int x = q.x + r.next(q.hx * 2 + 1) - q.hx, z = q.z + r.next(q.hz * 2 + 1) - q.hz; if (Math.min(Math.abs(x - q.x), Math.abs(z - q.z)) < 2 && r.next(3) > 0) continue; if (i % 3 == 0) { for (int k = 0; k < 1 + r.next(3); k++) if (q.h > 5 && Math.abs(x - q.x) + Math.abs(z - q.z) > 1) air(x, q.y + q.h - 1 - k, z, Props.at(Props.CHAIN, r.next(4))); } else if (r.next(2) == 0) free(x, q.y, z, Blueprint.sh(r.next(2) == 0 ? COBBLE : type.wall, S_SLAB)); else free(x, q.y, z, type == Type.TEMPLE || type == Type.CRYPT ? r.next(3) == 0 ? FERN : Props.at(Props.BONEPILE, r.next(4)) : Props.at(Props.BONEPILE, r.next(4))); }
    }
    private boolean solid(int x, int y, int z) { int v = vol.get(x, y, z); return v != NONE && SOLID[v & 255] && !Props.is(v & 255); }
    private void air(int x, int y, int z, int v) { if (vol.get(x, y, z) == AIR) vol.set(x, y, z, v); }
    private boolean vaultless() { for (Room q : rooms) if (q.use == Use.VAULT) return false; return true; }
    /** Something of the place itself reaches into the room, and lights it. */
    private void grown(Room q, int n) {
        double w = q.hx > 4 ? .33 : .19, a = r.next(4) * 1.5708 + .7854 + (r.next() * 2 - 1) * w, x = q.x + .5 + StrictMath.cos(a) * (q.hx + .1), z = q.z + .5 + StrictMath.sin(a) * (q.hz + .1); /* between the doors */ double ix = (q.x + .5 - x) * .10, iz = (q.z + .5 - z) * .10;
        switch (type) {
            case CRYSTAL -> { int id = r.next(3) == 0 ? CRYSTAL_PINK : CRYSTAL_CYAN; double tall = (n % 3 == 0 ? 3.4 : 1.6) + r.next() * 1.6; if (n % 4 == 3) grow(x, q.y + q.h * .9, z, ix, -1, iz, tall, .8, .12, id); else { grow(x, q.y - .8, z, ix, 1, iz, tall, .85, .12, id); grow(x, q.y - .8, z, ix * 4 + .3, 1, iz * 4 - .3, tall * .55, .55, .1, id); } } case ICE -> { if (n % 3 == 0) grow(x, q.y - 1, z, 0, 1, 0, q.h + 3, 1, .8, Blocks.ICE); else grow(x, q.y - .8, z, ix, 1, iz, 1.6 + r.next() * 1.7, .62, .1, CRYSTAL_CYAN); }
            case ROOTS -> { grow(x, q.y + q.h, z, ix, -1.3, iz, q.h + 1.5, .75, .35, ANCIENTWOOD); int fy = floor((int) x, (int) z, q.y + 2); if (fy > 0) vol.set((int) x, fy, (int) z, GLOWCAP); } case HIVE -> { if (n % 3 == 0) grow(x, q.y - 1, z, 0, 1, 0, q.h + 3, 1.05, .7, COMB); else if (n % 3 == 1) eggs(q.x + .5 + StrictMath.cos(a) * q.hx * .7, q.y, q.z + .5 + StrictMath.sin(a) * q.hz * .7, q.use == Use.BOSS ? 5 : 3); else { grow(x, q.y + q.h * .9, z, ix, -1, iz, 2 + r.next() * 1.6, .7, .12, COMB); grow(q.x + .5 + StrictMath.cos(a + .6) * q.hx * .6, q.y + q.h, q.z + .5 + StrictMath.sin(a + .6) * q.hz * .6, 0, -1, 0, 1.6 + r.next(), .5, .1, COMB); } } case MINE -> { int[] p = wallside(q); if (p != null) { vol.set(p[0], p[1], p[2], Blueprint.sh(LOG_PINE, S_FENCE)); vol.set(p[0], p[1] + 1, p[2], LANTERN); } } default -> { grow(x, q.y - .8, z, ix, 1, iz, 1.4 + r.next() * 1.4, .7, .15, STONE); int[] p = wallside(q); if (p != null && r.next(2) == 0) vol.set(p[0], p[1], p[2], GLOWCAP); } }
    }
    private void ore(Room q, int n) { int[] l = type == Type.HIVE ? new int[]{AMBER} : site.might < .4 ? new int[]{COPPER, IRON, COAL, IRON} : site.might < .8 ? new int[]{IRON, GOLD, SAPPHIRE, PESO_ORE} : new int[]{GOLD, DIAMOND, LUMINITE, PESO_DEEP}; for (int i = 0; i < n * 4 && n > 0; i++) { int x = q.x + r.next(q.hx * 2 + 5) - q.hx - 2, z = q.z + r.next(q.hz * 2 + 5) - q.hz - 2, y = q.y + r.next(5), k = vol.at(x, y, z); if (k < 0 || vol.v[k] != type.wall || vol.r[k] <= 0) continue; vol.v[k] = (short) l[r.next(l.length)]; n--; } }
    /** The room where the story lies open: the thing that wants its due, and the pages that tell of it. */
    private void heart(Room q) {
        int id = site.foe == Actor.Kind.WOLF ? Props.BONEPILE : site.foe == Actor.Kind.GRUK ? Props.TROUGH : site.foe == Actor.Kind.GLOB ? Props.CAULDRON : site.foe == Actor.Kind.SKITTER ? Props.HIVE : Props.ALTAR; int y = type.wild ? floor(q.x, q.z, q.y + 2) : q.y; if (y < 0) y = q.y; vol.set(q.x, y, q.z, Props.at(id, 3)); vol.set(q.x, y - 1, q.z, RUNESTONE); heart = new int[]{q.x, y, q.z};
        int s = 0; for (int k = 0; k < 4; k++) if (q.doors[k] == 0) s = k; int[] at = null; for (int d = 2; d < 5 && at == null; d++) { int x = q.x + DX[s] * d + (DX[s] == 0 ? 1 : 0), z = q.z + DZ[s] * d + (DZ[s] == 0 ? 1 : 0), fy = type.wild ? floor(x, z, q.y + 2) : q.y; if (fy >= 0 && open(x, fy, z) && !open(x, fy - 1, z)) at = new int[]{x, fy, z}; } if (at == null) at = new int[]{q.x + 2, y, q.z + 1}; vol.set(at[0], at[1], at[2], Props.at(Props.LECTERN, s ^ 1)); book = at;
        put(q, type.wild && type != Type.MINE ? GLOWCAP : Props.CANDLES, type == Type.ROOTS ? 7 : 3); put(q, Props.VASES, 1);
    }

    // ------------------------------------------------------------ walking through it
    private static boolean passable(int v, boolean bars) { int id = v & 255; return v != NONE && (id == AIR || id == WATER || !SOLID[id] || id == Props.SPIKES || id == Props.WEB || id == Props.CANDLES || id == Props.RUG || Props.hangs(id) || id == Props.BARS && bars); }
    boolean feet(int x, int y, int z, boolean bars) { int i = vol.at(x, y, z); return i >= 0 && passable(vol.v[i] & 0xffff, bars) && (vol.r[i] == 0 || vol.r[i] < -20) && vol.get(x, y - 1, z) != NONE; }
    /** The first place under a roof when one comes from outside, or null. */
    public int[] start() {
        Room e = rooms.get(0); if (type == Type.TOWER) return new int[]{site.x + Integer.signum(door[0] - site.x) * 5, top, site.z + Integer.signum(door[2] - site.z) * 5}; if (!type.wild) return new int[]{e.x + 2, top - 3, e.z - 3};
        for (int y = top + 3; y > top - 9; y--) if (feet(site.x, y, site.z, false) && !feet(site.x, y - 1, site.z, false)) return new int[]{site.x, y, site.z}; return null;
    }
    /** Every place a walker can get to, with the bars open or shut. */
    HashSet<Long> walk(boolean bars) {
        HashSet<Long> seen = new HashSet<>(); int[] from = start(); if (from == null) return seen; ArrayDeque<int[]> q = new ArrayDeque<>(); q.add(from); seen.add(Game.key(from[0], from[1], from[2]));
        while (!q.isEmpty()) { int[] c = q.poll(); for (int e = 0; e < 4; e++) for (int up = 1; up >= -4; up--) { int x = c[0] + DX[e], y = c[1] + up, z = c[2] + DZ[e]; if (up == 1 && !feet(c[0], c[1] + 2, c[2], bars) || !feet(x, y, z, bars) || !feet(x, y + 1, z, bars) || feet(x, y - 1, z, bars)) continue; boolean clear = true; for (int k = y; k < c[1]; k++) clear &= feet(x, k + 1, z, bars); if (!clear) continue; if (seen.add(Game.key(x, y, z))) q.add(new int[]{x, y, z}); break; } }
        return seen;
    }

    // ------------------------------------------------------------ who lives here
    private HashSet<Long> reach;
    private void people(Gen.Feature f, int face) {
        reach = walk(true); Actor.Kind main = site.foe; double m = site.might; boolean magic = main == Actor.Kind.BONELING;
        Room guard = null, boss = null; for (Room q : rooms) { if (q.use == Use.GUARD) guard = q; if (q.use == Use.BOSS) boss = q; } boolean golem = type == Type.CRYSTAL || type == Type.FORGE || type == Type.BUNKER || type == Type.ICE && m > .5;
        if (guard != null) add(guard, golem ? Actor.Kind.GOLEM : type == Type.CRYPT ? Actor.Kind.SEXTON : main, WARDEN, m + .35, title() + " Warden"); add(boss, type == Type.CRYSTAL || type == Type.FORGE || type == Type.BUNKER ? Actor.Kind.GOLEM : type == Type.HIVE ? Actor.Kind.QUEEN : type == Type.TOWER || type == Type.CRYPT && m > .45 ? Actor.Kind.LICH : main, BOSS, m + .8, keeper()); /* the warden is bit 0 and the keeper bit 1, see lock() */
        if (guard == null) { Dweller b = dwellers.get(0); b.id = 1; }
        for (Room q : rooms) { int n = switch (q.use) { case ENTRY, HEART, VAULT -> 0; case STORE -> 1; case GUARD -> 1 + (m > .5 ? 1 : 0); case BOSS -> type == Type.DEN ? 2 : 1 + (int) (m * 1.8); default -> 1 + r.next(2) + (m > .7 ? 1 : 0); } + (type == Type.HIVE && q.use != Use.ENTRY && q.use != Use.HEART && q.use != Use.VAULT ? 1 : 0);
            for (int i = 0; i < n; i++) { boolean odd = r.next() < .28; Actor.Kind k = !odd || type == Type.DEN || type == Type.HIVE ? main : switch (type) { case TEMPLE -> r.next() < .5 ? Actor.Kind.WAX : Actor.Kind.GLOB; case MINE, BUNKER -> Actor.Kind.GUTTER; case CRYSTAL, FORGE -> Actor.Kind.GLOB; case ROOTS, FORT -> main == Actor.Kind.GLOB ? Actor.Kind.BONELING : main; case ICE -> m > .3 ? Actor.Kind.LYNX : Actor.Kind.WOLF; case CRYPT -> Actor.Kind.HOUND; default -> main; }; boolean caster = magic && k == main && r.next() < (type == Type.TOWER ? .5 : .24); add(q, k, caster ? SORCERER : PLAIN, m * (.6 + r.next() * .5), null); } }
        if (type == Type.FORT || type == Type.DEN || type == Type.HIVE || site.town != null && type != Type.TOWER) for (int i = 0; i < 2; i++) { double a = r.next() * 6.283, d = 11 + r.next() * 4; double x = door[0] + StrictMath.cos(a) * 4, z = door[2] + StrictMath.sin(a) * 4; Dweller w = new Dweller(); w.x = x + .5; w.z = z + .5; w.y = site.deep ? Math.max(top, floor((int) Math.floor(w.x), (int) Math.floor(w.z), top + 2)) : g.groundY(w.x, w.z) + 1; w.kind = main; w.breed = breed; w.might = m * .6; w.id = Math.min(62, dwellers.size() + 1); w.out = true; dwellers.add(w); }
    }
    private void add(Room q, Actor.Kind k, int role, double might, String name) {
        if (dwellers.size() > 58) return; Dweller w = new Dweller(); w.kind = k; w.role = role; w.might = might; w.name = name; w.breed = k == Actor.Kind.WOLF && type != Type.ICE || k == Actor.Kind.LYNX || k == Actor.Kind.HOUND || k == Actor.Kind.GUTTER || k == Actor.Kind.WAX || k == Actor.Kind.SEXTON || k == Actor.Kind.GRUK ? Breed.PLAIN : breed;
        for (int tr = 0; tr < 60; tr++) { int hx = Math.max(1, q.hx - 1), hz = Math.max(1, q.hz - 1), x = q.x + r.next(hx * 2 + 1) - hx, z = q.z + r.next(hz * 2 + 1) - hz, y = type.wild ? floor(x, z, q.y + 2) : q.y; if (y < 0 || !reach.contains(Game.key(x, y, z)) || !open(x, y, z) || !open(x, y + 1, z) || !open(x, y + 2, z) || open(x, y - 1, z) || vol.get(x, y - 1, z) == LAVA || vol.get(x, y - 1, z) == WATER || type == Type.TOWER && !in(x - site.x, z - site.z)) continue; if (tr < 30 && (k == Actor.Kind.GOLEM || role == BOSS)) { boolean tight = false; for (int b = -1; b <= 1; b++) for (int a = -1; a <= 1; a++) tight |= !open(x + a, y, z + b) || !open(x + a, y + 2, z + b); if (tight) continue; } w.x = x + .5; w.y = y; w.z = z + .5; w.id = role == WARDEN ? 0 : role == BOSS ? 1 : dwellers.size() + 1; dwellers.add(w); return; }
        w.x = q.x + .5; w.y = q.y; w.z = q.z + 1.5; w.id = role == WARDEN ? 0 : role == BOSS ? 1 : dwellers.size() + 1; dwellers.add(w);
    }
    private String title() { return switch (type) { case DEN -> "Den"; case CRYPT -> "Crypt"; case FORT -> "Gate"; case MINE -> "Shaft"; case TEMPLE -> "Temple"; case CRYSTAL -> "Crystal"; case ICE -> "Frost"; case FORGE -> "Forge"; case ROOTS -> "Root"; case TOWER -> "Spire"; case HIVE -> "Hive"; case BUNKER, REFUGE -> "Shelter"; case CATACOMB -> "Crypt"; case ABBEY -> "Abbey"; case MINT -> "Mint"; case EMBER -> "Foundry"; case SIGNAL -> "Signal"; }; }
    private String keeper; public String keeper() { return keeper; }
    private static String[] keepers(Type type) { return switch (type) { case DEN -> new String[]{"Old Greypelt", "Mother Longtooth", "Lame Moonhowl"}; case CRYPT -> new String[]{"Sir Marrow", "Lady Ossary", "The Unburied Judge"}; case FORT -> new String[]{"Chief Brakka", "Gurn Ironbelly", "Ugga Wallbreaker"}; case MINE -> new String[]{"Foreman Grubb", "Dig-Boss Mokka", "Old Lampjaw"}; case TEMPLE -> new String[]{"The Drowned Reader", "Brother Silt", "The Ninth Priest"}; case CRYSTAL -> new String[]{"The Singing Colossus", "Facet", "The Slow Heart"}; case ICE -> new String[]{"The Winter Warden", "Rimebeard", "The Pale Steward"}; case FORGE -> new String[]{"Cinderheart", "The Last Bellows", "Anvilfather"}; case ROOTS -> new String[]{"Rootmaw", "The Green Hunger", "Mossmother"}; case TOWER -> new String[]{"The Last Stargazer", "Magister Umbra", "The Night Clerk"}; case HIVE -> new String[]{"Mother Amber", "The Ninth Queen", "Old Thousandfold"}; case BUNKER -> new String[]{"The Night Shift", "Doorman Twelve", "The Caretaker"}; case CATACOMB -> new String[]{"The Ashen Prior", "Sister Cinder", "The Last Cantor"}; case ABBEY -> new String[]{"The Garden Below", "Old Taproot", "The Cellarer"}; case MINT -> new String[]{"The Drowned Paymaster", "Assayer Brine", "The False Coin"}; case REFUGE -> new String[]{"The Quartermaster", "Watchman Zero", "The Last Shift"}; case EMBER -> new String[]{"The Slag Foreman", "Number Nine Furnace", "The Iron Tally"}; case SIGNAL -> new String[]{"The Listener", "Captain Static", "The White Noise"}; }; }
    // ------------------------------------------------------------ the past
    private void story(int... q) {
        String who = Mob.NAMES[q[0]], where = site.town != null ? site.town.name : g.S.planet.region(site.x, site.z, 1), boss = keeper = keepers(type)[q[1]]; int years = q[2]; relic = new String[]{"silver bell", "wedding crown", "blue lantern", "book of names", "ivory comb", "first spade", "golden scales", "little flute"}[q[3]]; String few = site.town != null ? "the people of " + where : "travellers";
        String[] p = switch (type) {
            case DEN -> new String[]{"Shepherd " + who + "'s notes: The wolves had these caves long before " + where + " had a name. They took deer and left our sheep alone.", "Then the deer were hunted thin. " + boss + " leads a pack that is only bones and hunger. They come at night because there is nothing else to eat.", "I think they would stay away if somebody fed them. Fresh raw meat on the old bone heap, enough for all of them."};
            case CRYPT -> new String[]{"Here " + who + " laid the fallen of " + where + " to rest, " + years + " years ago, each with a name and a light.", "Robbers broke in and took the " + relic + " from the altar. That night the dead got up to look for it. " + boss + " has not lain down since.", "They do not hate the living. They search. Lay the " + relic + " back on the altar and they will sleep."};
            case FORT -> new String[]{who + " of " + where + " built this fort " + years + " years ago to guard the road. When the road moved, the soldiers left.", "The gruks came in from a hard winter and found a roof. " + boss + " counts everything that passes as owed to the fort.", "A gruk keeps a bargain to the letter. Whoever pays the toll into the trough may pass, and so may " + few + "."};
            case MINE -> new String[]{"Ledger of " + who + ": " + years + " cartloads this season. The seam runs deeper than anybody hoped.", "The owners left without paying the diggers. The gruks who dug here kept the mine as their wages, and " + boss + " keeps the tally.", "Pay what the owners owed into the trough, and the tally is closed. I would have done it, had they left me a coin."};
            case TEMPLE -> new String[]{"The readers of " + where + " built this temple " + years + " years ago to ask the water what was coming.", "The water told them. They stayed when it rose, and they are reading still. " + boss + " will not end a service that lacks its " + relic + ".", "Return the " + relic + " to the altar. Then the service can end and the readers can go."};
            case CRYSTAL -> new String[]{"Journal of " + who + ": the stones here hum. " + years + " steps down they answer when you sing.", "We cut a cartload and the hum turned into a groan. Something put itself together out of what was left. We call it " + boss + ".", "It wants its light back. Luminite in the basin: the crystals drink it, and the groaning stops."};
            case ICE -> new String[]{who + " had this vault cut " + years + " years ago, to keep the seeds and names of " + where + " safe from the great thaw.", "The stewards swore to guard it until the " + relic + " came back from the south. It never came. " + boss + " froze at the post and guards it still.", "The oath is simple. Bring the " + relic + " to the altar, and the watch is over."};
            case FORGE -> new String[]{"Master " + who + " lit this forge " + years + " years ago with fire from under the mountain. It made the best blades in " + where + ".", "When the master died nobody told the fire. " + boss + " still hammers, and the embers run after everyone who might be the next master.", "Feed the quenching basin with luminite. It is the only light that fire bows to."};
            case ROOTS -> new String[]{"The old tree of " + where + " was " + years + " years old when " + who + " cut it down for a hall that was never built.", "The roots did not notice. They still drink, and what they cannot drink turns to slime and walks. " + boss + " grew fat on it.", "Clean light would heal the spring. Put luminite into the basin where the roots drink, and the slime runs clear."};
            case TOWER -> new String[]{"Magister " + who + " raised this spire " + years + " years ago to count the stars over " + where + ". One was missing.", "The counting never ended. The clerks grew thin, then thinner. " + boss + " starts again from one every night and strikes down whoever interrupts.", "The missing star is no star at all, it is the " + relic + " of the magister. Put it on the altar and the count comes out even."};
            case HIVE -> new String[]{"Beekeeper " + who + " of " + where + ": I followed one of my own bees down here, " + years + " years ago. The great ones let her pass. They let me pass too.", "We traded. They like the honey of the open land, and wax grows down here like bread. Then others came with torches and took the comb and gave nothing. " + boss + " has shut the hive since.", "I left them a skep of my own to remember me by. Fill it with honey, and they will know that somebody up there still keeps the bargain."};
            case BUNKER -> new String[]{"Shift book of " + who + ": " + years + " years ago the mountain smoked for a whole summer, and " + where + " dug this shelter. There is bread for four hundred and room for sixty.", "The smoke cleared. We went up one by one to look, and nobody told the machines that it was over. " + boss + " still locks up every evening and counts who is missing.", "It goes by the light in the great basin. While the basin is dark, it is night, and at night the doors stay shut. Put luminite into it, and it will be morning."};
            case CATACOMB -> new String[]{"Ash fell on " + where + " for nine days, and " + who + " carried the dead below, " + years + " years ago. A choir was walled off so that nobody would sing for them too early.", "The choir opens to whoever rings for the three saints in the order in which they walk. The fresco in the scriptorium shows the order. Each saint in the chapels has a stone behind it, and each bell has the same kind of stone.", "A false note does no harm, it only begins the procession again. " + boss + " waits in the reliquary and keeps what was given for the dead."};
            case ABBEY -> new String[]{"Brother " + who + " led water through the abbey of " + where + " to keep one root alive, " + years + " years ago. The root is as wide as a house now and holds the garden shut.", "It lets go when it drinks. The water comes in at the east wing, crosses below the cloister and must reach the garden through the west wing. Turn the bent channels. If water leaks or runs into a grate, the root stays dry.", "Whoever loses the thread can let all channels fall back at once. " + boss + " sleeps under the seeds of everything that ever grew here."};
            case MINT -> new String[]{"Paymaster " + who + ": the river found the mint of " + where + " in one night, " + years + " years ago. We could drain one floor at a time and never both.", "The die for gate tokens still lies on the east floor, and the press stands on the west floor. The sluice moves the water from one to the other as often as you like. A token opens the strongroom.", "The water never rises above the walk along the walls, so nobody has to drown for money. " + boss + " did not believe that."};
            case REFUGE -> new String[]{"Refuge book, " + who + ": " + years + " days behind the door. The battery still gives two units. The archive reader takes one, the vault motor one, the pumps both.", "The reserve vault opens for somebody who is on record, once its shaft is dry. The archive writes a name down for good, and water that was pumped out stays out. So nothing has to run at the same time.", "When the vault opens, the second hatch unlocks too. Go up and look at the sky for us. " + boss + " never let anybody."};
            case EMBER -> new String[]{"Tally of " + who + ": " + years + " heats, and then the slag ran into the foundry. Steam cools it if the pressure is right, not more and not less.", "The feeds are rated 2, 3 and 4 and add up on the gauge. The old bypass leaks 1 and lets nothing hold, so shut it first. The gold mark shows what the foundry wants. The small valves by the locker are for practice.", "Too much is no danger, the vent takes it all back. " + boss + " keeps the wages of the last heat in the vault behind."};
            case SIGNAL -> new String[]{"Log of the white station, " + who + ": day " + years + ". The three masts were turned away when we were told to stop listening.", "The plotting table shows where each mast has to look. The gold stone on it marks north. Each dial turns its mast by a quarter, and the light at the mast burns steadily when it is right.", "I would like to know whether they still send. " + boss + " says that they do, and that we must never answer."};
        };
        System.arraycopy(p, 0, pages, 0, 3); if (type.vault()) { gift = gifts = 0; giftWord = ""; return; } int m = 1 + (int) (site.might * 2);
        switch (site.foe) { case SKITTER -> { gift = Items.HONEY; gifts = 3 + m * 2; giftWord = gifts + " honey"; } case WOLF -> { gift = Items.MEAT; gifts = 5 + m * 2; giftWord = gifts + " raw meat"; } case GRUK -> { gift = Items.PESO; gifts = 40 + m * 45; giftWord = gifts + " pesoGems"; } case GLOB -> { gift = Items.LUMINITE_GEM; gifts = 1 + m / 2; giftWord = gifts == 1 ? "a luminite" : gifts + " luminites"; } default -> { gift = Items.RELIC; gifts = 1; giftWord = "the " + relic; } }
    }
    /** Is a place inside the rooms and passages? */
    public boolean holds(double x, double y, double z) { int i = vol.at((int) Math.floor(x), (int) Math.floor(y), (int) Math.floor(z)); return i >= 0 && vol.v[i] != NONE && (type == Type.TOWER || y < top - 2); }
}
