package hp;

import static hp.Blocks.*;
import static hp.Blueprint.sh;

import hp.Noise.Rng;
import java.util.*;

/**
 * The village of the lizard folk, deep under gentle land. A stone arch and a long stair lead down to a balcony high in the wall of a
 * great cavern; from there a road winds along the wall to the homes, the market, the workshops and the spring that everything is built
 * around. y = 0 is the first free layer of the lowest floor, and the way in comes from +z.
 */
final class Deepwell {
    static final int CELL = 1150, /** Half the width of the cavern. */ R = 30, /** The ledge of the homes, the upper homes and the balcony. */ LEDGE = 4, HIGH = 11, DOOR_Y = 13, /** From the lowest floor to the grass, at least. */ DEEP = 37, /** How far the way in may reach. */ FAR = 92;
    private final Place p; private final Blueprint b; private final Rng r; private final Noise N; private final int ox, oz;
    private Deepwell(Place p) { this.p = p; b = p.b; r = p.r; N = p.g.N; ox = p.site.x; oz = p.site.z; }

    // ------------------------------------------------------------ where
    static Place.Site find(Gen g, int gx, int gz) {
        Rng r = new Rng((int) (long) (g.N.hash(gx, gz, 860) * 4e9)); Gen.Col c = new Gen.Col(); Place.Site best = null; double bs = 1e9;
        for (int i = 0; i < 26; i++) {
            int x = (int) ((gx + .1 + .8 * r.next()) * CELL), z = (int) ((gz + .1 + .8 * r.next()) * CELL); double h = g.column(x + .5, z + .5, c).h; if (h < SEA + 5 || h > SEA + 150 || c.mm > .35 || c.edge < R + 14 || x * x + z * z < 200 * 200) continue; int bio = c.bio;
            if (g.nearSite(x, z, R + 46) || !g.standing(x, z, R + 60).isEmpty() || !g.summitsNear(x, z, 90).isEmpty() || !g.deepNear(x, z, R + 74).isEmpty()) continue; boolean near = false; for (double[] q : g.chasmsNear(x, z, R + 120)) near |= Math.hypot(q[0] - x, q[1] - z) < q[2] + R + 34; if (near) continue;
            double lo = h, hi = h; for (int k = 0; k < 16; k++) for (double q = .5; q <= 1.05; q += .5) { double v = g.column(x + StrictMath.cos(k * .3927) * R * q, z + StrictMath.sin(k * .3927) * R * q, c).h; lo = Math.min(lo, v); hi = Math.max(hi, v); } if (lo < SEA + 3 || hi - lo > 26) continue;
            // the arch stands where the land is driest and flattest
            for (int t = 0; t < 4; t++) { int[] d = way(t); double low = 1e9, high = -1e9; boolean wet = false; for (int k = R + 14; k <= 74; k += 6) for (int s = -5; s <= 5; s += 5) { double v = g.column(x + d[0] * k + d[1] * s, z + d[1] * k + d[0] * s, c).h; low = Math.min(low, v); high = Math.max(high, v); wet |= v < SEA + 2.5 || c.edge < 8; } if (wet || high - low > 16) continue; int[] e = {x + d[0] * 58, z + d[1] * 58}; if (!g.doorsNear(e[0], e[1], 40).isEmpty() || !g.standing(e[0], e[1], 44).isEmpty()) continue;
                double score = (hi - lo) * .06 + (high - low) * .16 + i * .05 + r.next() * .3; if (score >= bs || built(g, x, z, R + 6) || built(g, e[0], e[1], 22)) continue; bs = score; Place.Site s = best = new Place.Site(); s.x = x; s.z = z; s.type = Place.Type.DEEPWELL; s.bio = bio; s.y = (int) Math.floor(Math.min(lo, h)) - DEEP; s.turns = t; s.key = Chunk.key(x, z); }
        }
        if (best == null) return null; Place.Site s = best; s.seed = (int) (long) (r.next() * 4e9); Rng q = new Rng(s.seed); s.state = g.S.planet.state(s.x, s.z, null); s.name = s.type.names[q.next(s.type.names.length)].replace("%", Town.FIRST[q.next(Town.FIRST.length)]); return s;
    }
    /** Where +z looks after so many turns. */ static int[] way(int turns) { int x = 0, z = 1; for (int i = 0; i < turns; i++) { int n = -z; z = x; x = n; } return new int[]{x, z}; }
    /** Somebody built here before the lizard folk came. */
    private static boolean built(Gen g, int x, int z, int far) { for (Set<Long> l : List.of(g.S.old, g.S.older)) if (!l.isEmpty()) for (int i = x - far >> 5; i <= x + far >> 5; i++) for (int k = z - far >> 5; k <= z + far >> 5; k++) if (l.contains(Chunk.key(i, k))) return true; return false; }

    // ------------------------------------------------------------ the brush
    private static final int[] ROCK = {SLATE, SLATE, STONE, SLATE}, WALL = {BR_SLATE, BR_SLATE, SLATE, BR_SLATE, BR_SLATE}; private static final int CREAM = MARBLE;
    private static int cube(int id) { return id > 0 && id < 30 ? id | PLACED : id; }
    private double n(double x, double y, double z, double f) { return N.n3((x + ox) * f, y * f + 7, (z + oz) * f); }
    private double h(int x, int z, int s) { return N.hash(ox + x, oz + z, s); }
    private int of(int x, int y, int z, int... mix) { return cube(mix[(int) Math.min(mix.length - 1, Math.max(0, (n(x, y, z, .23) * .8 + .5 + (N.hash(ox + x + y * 31, oz + z - y * 17, 861) - .5) * .12) * mix.length))]); }
    private static double len(double x, double z) { return Math.hypot(x, z); }
    private boolean air(int x, int y, int z) { int v = b.get(x, y, z); return v == 0 && b.has(x, y, z) || (v & 255) == AIR && b.has(x, y, z); }
    private boolean firm(int x, int y, int z) { int v = b.get(x, y, z) & 255; return v != AIR && v != WATER && FOP[b.get(x, y, z) & 0xffff]; }
    private void prop(int x, int y, int z, int id, int side) { p.prop(x, y, z, id, side); }
    /** A piece of the lizard folk's own furniture; until it has a model, something of the game's stands in for it. */
    private void own(int x, int y, int z, Den d, int side) { if (d.ready()) b.set(x, y, z, d.voxel(side)); else if (d.instead > 0) { if (Props.is(d.instead)) prop(x, y, z, d.instead, side); else b.set(x, y, z, cube(d.instead)); } }

    // ------------------------------------------------------------ the cavern
    /** Where a point lies between the middle (0) and the wall (1). */ private double out(double x, double z) { return len(x, z) / (R + n(x, 40, z, .07) * 3.4); }
    private static double ceiling(double d) { return 12.5 + 13 * Math.sqrt(Math.max(0, 1 - StrictMath.pow(d, 2.5))); }
    /** The road from the balcony along the east wall down to the ledge: its height at a place, or -99. a: 90 at the balcony, 0 at its end. */
    private static double road(double x, double z) { double q = len(x, z), a = Math.toDegrees(Math.atan2(z, x)); if (q < 22 || q > 27.4 || a < 0 || a > 82) return -99; return LEDGE + (DOOR_Y - LEDGE) * Math.min(1, Math.max(0, (a - 4) / 72)); }
    private static final double CX = 0, CZ = -14, CR = 7.4;
    /** Floor of the cavern: the free layer above it. */
    private int floor(int x, int z) {
        double q = len(x, z), a = Math.toDegrees(Math.atan2(z, x)); if (z > 22 && Math.abs(x) < 6 || q > 21.5 && a > 80 && a < 100) return DOOR_Y; double w = road(x, z); if (w > -50) return (int) Math.floor(w + .001);
        if (a > 100 && a < 128 && q > 21) return q > 24 ? HIGH - 2 : 0; if (a < 0 && a > -52 && q > 19 || Math.abs(a) > 128 && q > 19) return LEDGE; if (a <= -52 && a >= -128 && z < -21.5) return 3; return 0;
    }
    private void hollow() {
        int e = R + 7; for (int z = -e; z <= e; z++) for (int x = -e; x <= e; x++) {
            double d = out(x + .0, z); if (d > 1.22) continue; int f = floor(x, z); double top = ceiling(Math.min(1, d)) + n(x, 60, z, .16) * 3.0; boolean in = d < 1;
            for (int y = -5; y <= 31; y++) { double m = n(x, y, z, .14) * .07; boolean open = in && d + m < 1 && y >= f && y < top; if (open) b.set(x, y, z, AIR); else if (d < 1.12 || y < 29) { boolean shell = d + m < 1.13 && y < top + 3.5; if (shell) b.set(x, y, z, y < f && in ? ground(x, y, z, f) : of(x, y, z, ROCK)); } }
        }
        // half steps, so that the road is easy on tired feet
        for (int z = 0; z <= 28; z++) for (int x = 0; x <= 28; x++) { double w = road(x, z); if (w < 0) continue; int f = (int) Math.floor(w + .001); if (!air(x, f, z)) continue; b.set(x, f - 1, z, cube(edge(x, z) ? CREAM : COBBLE)); if (w - f >= .5) b.set(x, f, z, sh(edge(x, z) ? BR_SAND : BR_SLATE, S_SLAB)); }
        for (int z = -e; z <= e; z++) for (int x = -e; x <= e; x++) { /* parapets where a floor ends high above another */ int f = floor(x, z); if (f < 3 || !air(x, f, z) && road(x, z) < 0) continue; boolean brink = false; for (int k = 0; k < 4; k++) { int X = x + (k == 0 ? 1 : k == 1 ? -1 : 0), Z = z + (k == 2 ? 1 : k == 3 ? -1 : 0); brink |= floor(X, Z) < f - 2 && air(X, f, Z); } if (!brink) continue; double w = road(x, z); int y = f + (w - f >= .5 ? 1 : 0); b.set(x, f - 1, z, BR_SLATE); if (y > f) b.set(x, f, z, BR_SLATE); b.set(x, y, z, sh(BR_SLATE, S_CUBE)); if (Math.floorMod(x * 2 + z * 3, 5) == 0) b.set(x, y + 1, z, LANTERN); else b.set(x, y + 1, z, sh(CREAM, S_SLAB)); }
    }
    private static boolean edge(double x, double z) { double q = len(x, z); return q > 26 || q < 23; }
    private int ground(int x, int y, int z, int f) {
        if (y < f - 1) return of(x, y, z, ROCK); if (f == 0) { double c = len(x - CX, z - CZ); /* one line of pale stone from the arch to the water, and a ring around the well */ if (Math.abs(x + (int) Math.round(StrictMath.sin(z * .55) * 1.3)) < 1 && z > -6 && z < 17) return CREAM; if (c > 9.2 && c < 10.3) return CREAM; double q = n(x, 0, z, .11); return q > .28 && len(x, z) > 12 ? cube(MOSS) : h(x, z, 862) < .16 ? COBBLE : h(x, z, 862) < .24 ? cube(SLATE) : BR_SLATE; }
        return h(x, z, 863) < .2 ? BR_MOSSY : n(x, 3, z, .15) > .22 ? cube(MOSS) : COBBLE;
    }

    // ------------------------------------------------------------ the way down
    private void wayIn() {
        Gen.Col c = new Gen.Col(); int[] d = way(p.site.turns); int y = DOOR_Y, z = R - 3, flat = 5; boolean done = false; int[][] steps = new int[80][]; int k = 0;
        while (z < FAR - 8 && !done) { steps[k++] = new int[]{z, y, flat > 0 ? 0 : 1}; double land = p.g.column(ox + d[0] * z + .5, oz + d[1] * z + .5, c).h; if (flat <= 0) { y++; if ((k - 5) % 9 == 0) flat = 3; } else flat--; done = p.top + y >= Math.floor(land + .5) && z > R + 8; z++; }
        int end = k; for (int i = 0; i < end; i++) { int Z = steps[i][0], Y = steps[i][1]; boolean stair = steps[i][2] == 1; double land = p.g.column(ox + d[0] * Z + .5, oz + d[1] * Z + .5, c).h - p.top; boolean open = Y + 5 > land;
            for (int x = -4; x <= 4; x++) for (int q = Y - 2; q <= Y + 6; q++) { int ax = Math.abs(x); boolean in = q >= Y && ax < 3 && q < Y + (ax == 2 ? 4 : 5); if (in) b.set(x, q, Z, AIR); else if (Z < R && out(x, Z) < 1 && q >= Y) continue; else if (q < Y) b.set(x, q, Z, ax == 3 ? BR_SLATE : of(x, q, Z, COBBLE, BR_SLATE)); else if (q > land + (open ? 1 : 0) && ax != 3) continue; else if (q > land + 1) continue; else if (ax == 3 || q == Y + 4 || q == Y + 5) b.set(x, q, Z, q == Y + 2 && ((Z + x) % 4 & 3) < 2 || q == Y + 1 && Math.floorMod(Z, 4) == 1 ? CREAM : of(x, q, Z, WALL)); else if (ax == 4) b.set(x, q, Z, of(x, q, Z, ROCK)); }
            if (stair) for (int x = -2; x <= 2; x++) b.set(x, Y, Z, sh(x == 0 ? CREAM : BR_SLATE, S_STAIR + 2)); if (i % 6 == 3) for (int s = -1; s <= 1; s += 2) if (Y + 2 < land + 1) b.set(s * 3, Y + 2, Z, LAMP); }
        // the arch of the five stones
        int Z = steps[end - 1][0] + 2, Y = steps[end - 1][1] + steps[end - 1][2]; Blueprint b = p.arch; p.archY = Y; int Y0 = Y; Y = 0; int[] stones = {M_COPPER, CAPFLESH, SAPPHIRE, AMBER, RUNESTONE}; for (int q = Z - 1; q <= Z + 4; q++) for (int x = -4; x <= 4; x++) { b.set(x, Y - 1, q, Math.abs(x) == 0 ? CREAM : h(x, q, 864) < .3 ? BR_MOSSY : COBBLE); for (int up = 0; up < 6; up++) b.set(x, Y + up, q, AIR); }
        for (int x = -4; x <= 4; x++) for (int q = 0; q < 8; q++) { double e = len(x, Math.max(0, q - 2.4) * .95); if (e < 3.1 || e > 4.6) continue; for (int t = 0; t < 2; t++) b.set(x, Y + q, Z + t, e > 4.1 ? BR_SLATE : (x + q & 1) == 0 && q > 0 ? CREAM : BR_SLATE); } for (int i = 0; i < 5; i++) b.set(i - 2, Y + (i == 0 || i == 4 ? 5 : 6), Z + 1, cube(stones[i])); for (int s = -1; s <= 1; s += 2) { b.set(s * 4, Y, Z + 3, BR_SLATE).set(s * 4, Y + 1, Z + 3, LANTERN); b.set(s * 5, Y, Z + 2, Props.at(Props.SHRUB, 3)); b.set(s * 5, Y - 1, Z + 2, BR_MOSSY); }
        // a short way leads from the forecourt onto the land, up or down as the land wants it
        int L = 0, q1 = Z + 5, calm = 0; for (; q1 < Z + 24 && calm < 3; q1++) { double sum = 0; for (int x = -2; x <= 2; x++) sum += p.g.column(ox + d[0] * q1 + d[1] * x + .5, oz + d[1] * q1 + d[0] * x + .5, c).h; int H = (int) Math.floor(sum / 5) - p.top - Y0; int to = calm == 0 && (q1 - Z) % 2 == 1 ? Integer.signum(H - L) : 0; calm = H == L && to == 0 ? calm + 1 : 0;
            for (int x = -3; x <= 3; x++) { boolean rim = Math.abs(x) == 3; int land = (int) Math.floor(p.g.column(ox + d[0] * q1 + d[1] * x + .5, oz + d[1] * q1 + d[0] * x + .5, c).h) - p.top - Y0; int base = to > 0 ? L : L + to; if (rim) { if (land < base) for (int v = land; v < base; v++) b.set(x, v, q1, BR_SLATE); else for (int v = base + 1; v < base + 6; v++) b.set(x, v, q1, AIR); if (land > base) b.set(x, base, q1, sh(BR_SLATE, S_SLAB)); continue; }
                for (int v = Math.min(land, base - 1); v < base - 1; v++) b.set(x, v, q1, COBBLE); b.set(x, base - 1, q1, x == 0 ? CREAM : h(x, q1, 864) < .3 + calm * .2 ? BR_MOSSY : COBBLE); for (int v = base; v < base + 6; v++) b.set(x, v, q1, AIR); if (to != 0) b.set(x, base, q1, sh(x == 0 ? CREAM : BR_SLATE, S_STAIR + (to > 0 ? 2 : 3))); } L += to; }
        p.gate0 = new int[]{0, Y0 + L, q1};
    }

    // ------------------------------------------------------------ houses
    /** A round house of black stone with a stepped band of cream. The door looks along dx, dz. */
    private void dome(int cx, int cy, int cz, double q, int dx, int dz, int dye) {
        int e = (int) q + 1; for (int y = -1; y <= q + 1; y++) for (int z = -e; z <= e; z++) for (int x = -e; x <= e; x++) { double up = Math.max(0, y - 2) * 1.15, d = Math.sqrt(x * x + z * z + up * up); if (d > q + .35) continue; int X = cx + x, Y = cy + y, Z = cz + z; if (y < 0) { b.set(X, Y, Z, len(x, z) < 1.6 ? CREAM : P_PINE); continue; }
            boolean wall = d > q - .75; int side = dx != 0 ? z : x, front = x * dx + z * dz; if (front > 0 && Math.abs(side) <= 1 && y < (side == 0 ? 4 : 3)) { b.set(X, Y, Z, AIR); continue; } if (!wall) { b.set(X, Y, Z, AIR); continue; }
            boolean win = y == 1 && Math.abs(Math.abs(side) - (int) (q * .72)) < 1 && front > 0; int a = (int) Math.round(Math.atan2(z, x) * q); b.set(X, Y, Z, win ? LAMP : y == 2 + (Math.floorMod(a, 6) < 2 ? 1 : Math.floorMod(a, 6) < 4 ? 0 : 1) ? CREAM : y > q - 1 ? BR_SLATE : of(X, Y, Z, WALL)); }
        int fx = cx + dx * ((int) q + 1), fz = cz + dz * ((int) q + 1); b.set(fx, cy - 1, fz, CREAM); for (int s = -1; s <= 1; s += 2) { int X = fx + (dx != 0 ? 0 : s * 2), Z = fz + (dx != 0 ? s * 2 : 0); if (b.has(X, cy, Z) && air(X, cy, Z) && floor(X + dx * 3, Z + dz * 3) == cy) prop(X, cy, Z, Props.VASES, dx > 0 ? 1 : dx < 0 ? 0 : dz > 0 ? 3 : 2); }
        int side = dx > 0 ? 1 : dx < 0 ? 0 : dz > 0 ? 3 : 2; b.set(cx, cy + (int) q - 1, cz, Props.at(Props.CHAIN, side)); b.set(cx, cy + (int) q - 2, cz, LANTERN); b.set(cx, cy, cz, Props.at(Props.RUG, side, dye));
    }
    /** Furnishes a round house for two: beds at the back, shelves beside the door. l: their trades. */
    private void home(int cx, int cy, int cz, int dx, int dz, int dye, int[][] work, Job... l) {
        dome(cx, cy, cz, 4.4, dx, dz, dye); int side = dx > 0 ? 1 : dx < 0 ? 0 : dz > 0 ? 3 : 2; for (int i = 0; i < 2; i++) { int s = i == 0 ? 1 : -1, bx = cx - dx * 2 + (dx != 0 ? 0 : s * 2), bz = cz - dz * 2 + (dx != 0 ? s * 2 : 0); if (Den.BED.ready()) b.set(bx, cy, bz, Den.BED.voxel(side)); else b.set(bx, cy, bz, BED);
            int sx = cx - dx * 1 + (dx != 0 ? 0 : s), sz = cz - dz * 1 + (dx != 0 ? s : 0); if (i < l.length) { int[] w = work[i]; p.lives(l[i], sx, cy, sz, w[0], w[1], w[2], w[3]); } }
        int X = cx - dx * 3, Z = cz - dz * 3; own(X, cy, Z, Den.CHEST, side); int ax = cx + dx * 2 + (dx != 0 ? 0 : 2), az = cz + dz * 2 + (dx != 0 ? 2 : 0); own(ax, cy, az, Den.PANTRY, side); own(cx + dx * 2 - (dx != 0 ? 0 : 2), cy, cz + dz * 2 - (dx != 0 ? 2 : 0), Den.CHAIR, side ^ 1);
    }
    /** Steps between two floors, w wide on either side of the line, going up along dx, dz. */
    private void steps(int x, int z, int y0, int y1, int dx, int dz, int w) { for (int i = 0; i < y1 - y0; i++) for (int s = -w; s <= w; s++) { int X = x + dx * i + (dx != 0 ? 0 : s), Z = z + dz * i + (dx != 0 ? s : 0), y = y0 + i; for (int q = y0 - 1; q < y; q++) b.set(X, q, Z, BR_SLATE); b.set(X, y, Z, sh(Math.abs(s) == w ? CREAM : BR_SLATE, S_STAIR + (dx > 0 ? 0 : dx < 0 ? 1 : dz > 0 ? 2 : 3))); for (int q = 1; q < 5; q++) b.set(X, y + q, Z, AIR); } }

    /** A floor at the height of the ledge with nothing standing on it, as far out as far. */
    private void deck(int x0, int x1, int z0, int z1, double far) { for (int z = z0; z <= z1; z++) for (int x = x0; x <= x1; x++) if (len(x, z) < far) { b.set(x, LEDGE - 1, z, (x + z & 3) == 0 ? CREAM : BR_SLATE); for (int y = 0; y < 5; y++) b.set(x, LEDGE + y, z, AIR); } }
    /** A parapet at the edge of a deck. */
    private void rail(int x, int z) { b.set(x, LEDGE - 1, z, BR_SLATE).set(x, LEDGE, z, sh(BR_SLATE, S_CUBE)); b.set(x, LEDGE + 1, z, Math.floorMod(x * 2 + z * 3, 5) == 0 ? LANTERN : sh(CREAM, S_SLAB)); }

    // ------------------------------------------------------------ the spring
    private void spring() {
        for (int z = -24; z <= -4; z++) for (int x = -11; x <= 11; x++) { double d = len(x - CX, z - CZ); if (d > CR + 1.1) continue; if (d > CR) { b.set(x, -1, z, BR_SLATE); int a = (int) Math.round(Math.atan2(z - CZ, x - CX) * CR); b.set(x, 0, z, Math.floorMod(a, 4) == 1 ? SAPPHIRE | PLACED : Math.floorMod(a, 2) == 0 ? CREAM : BR_SLATE); b.set(x, 1, z, sh(Math.floorMod(a, 3) == 0 ? BR_SLATE : CREAM, S_SLAB)); if (!air(x, 2, z)) for (int y = 2; y < 6; y++) b.set(x, y, z, AIR); continue; } for (int y = -3; y <= 0; y++) b.set(x, y, z, y == -3 ? d < 3 ? cube(LUMINITE) : BR_SLATE : WATER); for (int y = 1; y < 8; y++) b.set(x, y, z, AIR); }
        // the fall: out of the rock high above, over two ledges, into the well
        int top = 17; for (int y = 1; y <= top; y++) { int back = y > 11 ? -26 : y > 6 ? -24 : -22; for (int x = -4; x <= 4; x++) for (int z = -30; z <= back + 2; z++) { int ax = Math.abs(x); if (z <= back - 1) b.set(x, y, z, of(x, y, z, ROCK)); else if (z == back) b.set(x, y, z, ax < 3 ? WATER : of(x, y, z, SLATE, MOSS, SLATE)); else if (ax < 4 && y > 1) b.set(x, y, z, AIR); } if (y == 11 || y == 6) for (int x = -2; x <= 2; x++) { b.set(x, y, back - 1, WATER); b.set(x, y, back - 2, of(x, y, back, ROCK)); } } for (int x = -2; x <= 2; x++) for (int z = -21; z <= -20; z++) b.set(x, 0, z, WATER);
        for (int y = 2; y <= top; y += 3) for (int s = -1; s <= 1; s += 2) { int back = y > 11 ? -26 : y > 6 ? -24 : -22; b.set(s * 3, y, back, cube(LUMINITE)); b.set(s, y, back - 1, cube(LUMINITE)); } for (int s = -1; s <= 1; s += 2) { b.set(s * 4, 1, -21, CRYSTAL_CYAN); b.set(s * 5, 0, -21, CRYSTAL_CYAN); }
        p.fall0 = new double[]{0, 1, -21, 0};
        // a runnel leads what the well does not need to the warm pool
        for (int i = 0; i <= 14; i++) { int x = -7 - i / 2, z = -11 + i; b.set(x, -1, z, WATER); b.set(x, -2, z, BR_SLATE); b.set(x + 1, -1, z, i % 5 == 2 ? sh(BR_SLATE, S_SLAB_TOP) : WATER); b.set(x + 1, -2, z, BR_SLATE); b.set(x, 0, z, AIR); b.set(x + 1, 0, z, AIR); }
        for (int z = 1; z <= 11; z++) for (int x = -18; x <= -8; x++) { double d = len((x + 13) / 4.6, (z - 6) / 3.9) + n(x, 5, z, .3) * .12; if (d > 1.24) continue; b.set(x, 0, z, AIR); if (d > 1) { b.set(x, -1, z, (x + z & 1) == 0 ? CREAM : BR_SLATE); continue; } int k = d < .7 ? 2 : 1; for (int y = 1; y <= k; y++) b.set(x, -y, z, WATER); b.set(x, -k - 1, z, d < .4 ? cube(LUMINITE) : COBBLE); }
        // copper pipes along the wall
        for (int s = -1; s <= 1; s += 2) { for (int x = 5; x <= 12; x++) pipe(s * x, 8, -23 + Math.max(0, x - 8), 1); for (int y = 1; y < 8; y++) pipe(s * 5, y, -23, 0); }
    }
    private void pipe(int x, int y, int z, int way) { if (firm(x, y, z) && y > 1) { /* sunk into the rock */ return; } b.set(x, y, z, sh(M_COPPER, S_ROUND + way)); }

    // ------------------------------------------------------------ the places of the village
    private void market() {
        stall(-7, 16, 1, 4, Job.TENDER); stall(8, 15, 0, 7, Job.KEEPER); 
        // the sitting room of the village: open to all sides, one step up
        for (int z = -4; z <= 6; z++) for (int x = 8; x <= 18; x++) { double d = len(x - 13, z - 1); if (d > 5.4) continue; b.set(x, 0, z, d > 4.5 ? sh(CREAM, S_SLAB) : sh(BR_SLATE, S_SLAB)); }
        // furniture stands on half steps: the floor under it is whole
        for (int z = -3; z <= 5; z++) for (int x = 9; x <= 17; x++) if (len(x - 13, z - 1) <= 4.4) { b.set(x, 0, z, (Math.abs(x - 13) + Math.abs(z - 1)) % 3 == 0 ? CREAM : P_PINE); }
        own(13, 1, 1, Den.TABLE, 3); for (int k = 0; k < 4; k++) { int dx = k == 0 ? 1 : k == 1 ? -1 : 0, dz = k == 2 ? 1 : k == 3 ? -1 : 0; own(13 + dx * 2, 1, 1 + dz * 2, Den.CHAIR, k ^ 1); } for (int[] q : new int[][]{{10, 4}, {16, 4}, {16, -2}, {10, -2}}) { b.set(q[0], 1, q[1], sh(BR_SLATE, S_PILLAR)).set(q[0], 2, q[1], sh(BR_SLATE, S_PILLAR)).set(q[0], 3, q[1], LANTERN); }
        prop(13, 1, 4, Props.SHRUB, 3);
    }
    /** A stall with an awning; side: where its front looks (0 to -x, 1 to +x). */
    private void stall(int x, int z, int side, int dye, Job who) {
        int f = side == 1 ? 1 : -1; for (int q = -2; q <= 2; q++) { b.set(x + f, 0, z + q, q == 2 ? P_PINE : Math.abs(q) == 2 ? P_PINE : sh(P_PINE, S_SLAB_TOP)); for (int k = -1; k <= 2; k++) { int X = x + f * k; int cloth = (q & 1) == 0 ? dye == 4 ? ROOF_TEAL : WOOL_RED : WOOL; b.set(X, k == 2 ? 3 : 4, z + q, sh(cloth, k == 2 ? S_SLAB_TOP : S_SLAB)); } } for (int s = -2; s <= 2; s += 4) { for (int y = 0; y < 4; y++) { b.set(x - f, y, z + s, sh(LOG_PINE, S_FENCE)); if (y > 0) b.set(x + f, y, z + s, sh(LOG_PINE, S_FENCE)); } }
        prop(x + f, 1, z - 1, dye == 4 ? Props.GOODS : Props.VASES, side); prop(x + f, 1, z + 1, dye == 4 ? Props.BREAD : Props.CANDLES, side); if (dye == 4) b.set(x + f, 1, z, GLOWCAP); else b.set(x + f, 1, z, LANTERN); own(x - f, 0, z + 1, dye == 4 ? Den.STALL : Den.BEADS, side); prop(x - f, 0, z - 1, Props.CRATE, side); stands.put(who, new int[]{x, 0, z, side});
    }
    private final EnumMap<Job, int[]> stands = new EnumMap<>(Job.class);
    /** Under the balcony: the mason at the block, the potter at the kiln, and air for both. */
    private void workshop() {
        for (int z = 17; z <= 28; z++) for (int x = -10; x <= 10; x++) { double q = Math.abs(x) / 9.6, up = 7 - q * q * 3.2 + n(x, 2, z, .3) * .8; if (q > 1 || z > 27.5 - q * 3) continue; for (int y = 0; y < up; y++) b.set(x, y, z, AIR); b.set(x, -1, z, h(x, z, 865) < .3 ? BR_CLAY : COBBLE); }
        for (int x = -9; x <= 9; x++) for (int y = 0; y < 9; y++) { double e = len(x / 9.0, Math.max(0, y - 1.5) / 6.4); if (e > .98 && e < 1.25 && y < DOOR_Y - 2) { b.set(x, y, 20, (x + y & 3) < 2 ? CREAM : BR_SLATE); b.set(x, y, 21, BR_SLATE); } }
        for (int s = -1; s <= 1; s += 2) { b.set(s * 3, 0, 21, sh(BR_SLATE, S_PILLAR)); for (int y = 1; y < 7; y++) if (air(s * 3, y, 21)) b.set(s * 3, y, 21, sh(BR_SLATE, S_PILLAR)); }
        own(-5, 0, 25, Den.BLOCK, 2); prop(-7, 0, 24, Props.GRINDSTONE, 1); b.set(-8, 0, 23, cube(SLATE)).set(-8, 1, 23, sh(SLATE, S_SLAB)).set(-7, 0, 26, COBBLE); prop(-3, 0, 26, Props.RACK, 2); stands.put(Job.HEWER, new int[]{-5, 0, 23, 3});
        for (int y = 0; y < 3; y++) for (int z = 25; z <= 27; z++) for (int x = 4; x <= 6; x++) { boolean in = x == 5 && z < 27 && y < 2; if (!Den.KILN.ready()) b.set(x, y, z, in ? z == 25 ? AIR : cube(EMBERITE) : y == 2 && (x != 5 || z != 26) ? sh(BR_CLAY, S_SLAB) : BR_CLAY); } if (Den.KILN.ready()) own(5, 0, 26, Den.KILN, 2); else b.set(5, 1, 26, FURNACE); own(5, Den.KILN.ready() ? 2 : 3, 26, Den.VENT, 2); prop(7, 0, 23, Props.WHEEL, 0); prop(3, 0, 27, Props.VASES, 2); prop(8, 0, 22, Props.VASES, 0); own(1, 0, 26, Den.BASIN, 2); stands.put(Job.KILNER, new int[]{5, 0, 23, 3}); b.set(0, 5, 24, Props.at(Props.CHAIN, 3)).set(0, 4, 24, LANTERN); own(-1, 6, 21, Den.CHIMES, 2); for (int s = -1; s <= 1; s += 2) { own(s * 6, 4, 23, Den.LAMP, 2); for (int y = 5; y < 8 && air(s * 6, y, 23); y++) b.set(s * 6, y, 23, Props.at(Props.CHAIN, 3)); }
    }
    /** The damp alcove under the road, where the light is grown. */
    private void nursery() {
        for (int z = 6; z <= 21; z++) for (int x = 12; x <= 27; x++) { double q = len(x, z), a = Math.toDegrees(Math.atan2(z, x)); if (q < 17.5 || q > 26.5 || a < 22 || a > 58) continue; double w = road(x, z), up = Math.min(5.2, (w > -50 ? w : 9) - 2.4) - Math.abs(a - 40) * .08 + n(x, 8, z, .3) * .7; for (int y = 0; y < up; y++) b.set(x, y, z, AIR); if (q > 19) { b.set(x, -1, z, h(x, z, 866) < .5 ? cube(MOSS) : cube(DIRT)); if (b.get(x, 0, z) == 0 || air(x, 0, z)) { double k = h(x, z, 867); if (k < .06) b.set(x, 0, z, BIGGLOW); else if (k < .22) b.set(x, 0, z, GLOWCAP); else if (k < .30) b.set(x, 0, z, MUSHROOM); else if (k < .42) b.set(x, 0, z, FERN); } } }
        own(17, 0, 14, Den.NURSERY, 0); stands.put(Job.TENDER, new int[]{16, 0, 13, 1});
    }
    /** Across the water: a seat on steps for the one who remembers, and room for everybody who listens. */
    private void council() {
        int cx = 19, cy = LEDGE, cz = -13; for (int y = -1; y <= 8; y++) for (int z = -8; z <= 8; z++) for (int x = -8; x <= 8; x++) { double up = Math.max(0, y - 2), d = Math.sqrt(x * x + z * z + up * up * 1.5); if (d > 7.6) continue; int X = cx + x, Y = cy + y, Z = cz + z; if (y < 0) { if (d < 7.2) { b.set(X, Y, Z, (int) (len(x, z) + .5) % 3 == 0 ? CREAM : P_PINE); for (int q = Y - 1; q > -2 && (air(X, q, Z) || !b.has(X, q, Z)); q--) b.set(X, q, Z, of(X, q, Z, WALL)); } continue; } boolean wall = d > 6.7, front = x < -2 && Math.abs(z) < 4 && y < 5; if (front || !wall) b.set(X, Y, Z, AIR); else b.set(X, Y, Z, y == 3 && ((int) Math.round(Math.atan2(z, x) * 7) & 1) == 0 ? CREAM : of(X, Y, Z, WALL)); }
        for (int z = -2; z <= 2; z++) for (int x = 3; x <= 5; x++) b.set(cx + x, cy, cz + z, x == 3 ? sh(CREAM, S_STAIR) : BR_SLATE); own(cx + 4, cy + 1, cz, Den.SEAT, 0); for (int s = -1; s <= 1; s += 2) { b.set(cx + 4, cy + 1, cz + s * 2, LANTERN); own(cx - 1, cy, cz + s * 3, Den.BENCH, s > 0 ? 2 : 3); own(cx + 1, cy, cz + s * 4, Den.SCONCE, 0); } b.set(cx, cy, cz, Props.at(Props.RUG, 0, 5)); prop(cx + 2, cy, cz - 5, Props.LECTERN, 0); stands.put(Job.ECHO, new int[]{cx + 2, cy, cz, 0}); p.book0 = new int[]{cx + 2, cy, cz - 5}; p.seat0 = new double[]{cx + 2.5, cy, cz + .5, -Math.PI / 2};
        // from the ring around the well up to the council
        steps(9, -9, 0, LEDGE, 1, 0, 1);
    }
    /** Life on every bare piece of rock: mushrooms, crystals, hanging green and stone teeth. */
    private void grow() {
        for (int z = -R; z <= R; z++) for (int x = -R; x <= R; x++) {
            double d = out(x, z), q = h(x, z, 868); if (d > 1) continue; int top = -1; for (int y = 28; y > 8; y--) if (air(x, y, z)) { if (firm(x, y + 1, z)) top = y; break; }
            if (top > 12 && q < .055) { int l = 1 + (int) (h(x, z, 869) * (q < .012 ? 6 : 3)); for (int k = 0; k < l && air(x, top - k, z); k++) b.set(x, top - k, z, k == l - 1 ? STALAC : of(x, top - k, z, ROCK)); } else if (top > 10 && q > .985) b.set(x, top, z, cube(LUMINITE)); else if (top > 10 && q > .965) b.set(x, top, z, cube(CRYSTAL_CYAN));
            for (int y = 1; y < 22; y++) { if (!air(x, y, z)) continue; double k = N.hash(ox + x + y * 57, oz + z - y * 23, 870); boolean side = natural(x + 1, y, z) || natural(x - 1, y, z) || natural(x, y, z + 1) || natural(x, y, z - 1); if (natural(x, y - 1, z) && y > 4 && k < .30) b.set(x, y, z, k < .10 ? BIGGLOW : k < .20 ? GLOWCAP : FERN); else if (side && k > .975) b.set(x, y, z, Props.at(Props.IVY, natural(x + 1, y, z) ? 0 : natural(x - 1, y, z) ? 1 : natural(x, y, z + 1) ? 2 : 3)); }
        }
        for (int[] q : new int[][]{{0, 0, 11}, {-9, 3, 12}, {9, 6, 10}, {4, -8, 13}, {-7, -9, 12}, {13, 1, 8}, {-3, 12, 10}, {18, -12, 14}, {-18, 6, 13}, {-19, -8, 13}, {7, 17, 9}}) { int y = 30; while (y > q[2] && !air(q[0], y, q[1])) y--; if (y <= q[2] + 1) continue; for (int k = y; k > q[2]; k--) b.set(q[0], k, q[1], Props.at(Props.CHAIN, 3)); b.set(q[0], q[2], q[1], LANTERN); }
        for (int x = -R; x <= R; x++) for (int z = -R; z <= R; z++) { int f = floor(x, z); if (f != LEDGE && f != 0 || out(x, z) > .97 || !air(x, f, z) || !air(x, f + 2, z)) continue; boolean wall = natural(x + 1, f + 1, z) || natural(x - 1, f + 1, z) || natural(x, f + 1, z + 1) || natural(x, f + 1, z - 1); double k = h(x, z, 871); if (wall && k < .11) b.set(x, f, z, k < .06 ? BIGGLOW : GLOWCAP); }
        int[][] pots = {{-3, 12}, {4, 12}, {-4, 4}, {5, -4}, {6, 9}, {-6, 12}}; for (int[] q : pots) if (air(q[0], 0, q[1])) prop(q[0], 0, q[1], q[0] % 2 == 0 ? Props.SHRUB : Props.VASES, 3); int[][] lamps = {{-4, 9}, {4, 7}, {-5, -3}, {5, 1}, {-3, 16}, {3, 16}}; for (int[] q : lamps) if (air(q[0], 0, q[1]) && air(q[0], 2, q[1])) { if (Den.BEACON.ready()) own(q[0], 0, q[1], Den.BEACON, 3); else b.set(q[0], 0, q[1], BR_SLATE).set(q[0], 1, q[1], sh(BR_SLATE, S_PILLAR)).set(q[0], 2, q[1], LANTERN); }
    }
    /** Rock that nobody has worked. */ private boolean natural(int x, int y, int z) { int v = b.get(x, y, z) & 255; return v == SLATE || v == STONE || v == MOSS; }

    // ------------------------------------------------------------ flags, carpets and pictures
    /** Hangs something on a wall that looks along side, where there is one. */ private void hang(Den d, int x, int y, int z, int side) { if (d.ready()) b.set(x, y, z, d.voxel(side)); else if (d.instead > 0) prop(x, y, z, d.instead, side); }
    private void colours() {
        for (int s = -1; s <= 1; s += 2) hang(s < 0 ? Den.QUARRY_FLAG : Den.KILN_FLAG, s * 6, 7, 19, 2); hang(Den.COMMONS_FLAG, 0, DOOR_Y - 3, 21, 2); for (int s = -1; s <= 1; s += 2) hang(Den.SPRING_FLAG, s * 4, 5, -21, 3); hang(Den.COUNCIL_FLAG, 25, LEDGE + 2, -10, 0); hang(Den.COMMONS_PIC, 25, LEDGE + 3, -13, 0); hang(Den.COUNCIL_FLAG, 25, LEDGE + 2, -16, 0);
    }

    static void draw(Place p) { new Deepwell(p).draw(); }
    private void draw() {
        hollow(); spring(); workshop(); nursery(); council(); market(); steps(-15, -3, 0, LEDGE, -1, 0, 1); deck(-20, -19, -4, -2, 99);
        Job[] l = {Job.KEEPER, Job.TENDER, Job.HEWER, Job.KILNER}; stands.put(Job.KEEPER, new int[]{8, 0, 15, 0}); int[] well = {-3, 0, -5, 2}, stallA = {-7, 0, 16, 1}, bench = stands.get(Job.HEWER), kiln = stands.get(Job.KILNER), bed = stands.get(Job.TENDER), beads = {8, 0, 15, 0}, seat = stands.get(Job.ECHO);
        // the ledge in the west, four round houses that look over the water; a higher one for the oldest
        home(-25, LEDGE, -10, 1, 0, 2, new int[][]{well, beads}, Job.KEEPER, Job.MERCHANT); home(-26, LEDGE, 2, 1, 0, 4, new int[][]{bed, stallA}, Job.TENDER, Job.TENDER); home(-23, LEDGE, 13, 1, 0, 7, new int[][]{kiln, {7, 0, 24, 1}}, Job.KILNER, Job.KILNER); home(24, LEDGE, -3, -1, 0, 9, new int[][]{bench, {-6, 0, 22, 0}}, Job.HEWER, Job.HEWER); home(12, LEDGE, -24, 0, 1, 5, new int[][]{seat, {-1, 0, 8, 3}}, Job.ECHO, Job.BARD);
        // what joins the terraces: a gallery from the council past the masons' door to the road, and a stair to the house over the well
        deck(17, 19, -7, 1, 99); deck(17, 23, 2, 4, 23.6); for (int z = -4; z <= 4; z++) rail(17, z); for (int k = 18; k <= 21; k++) rail(k, 5); for (int z = -4; z <= 4; z += 4) for (int y = 0; y < LEDGE - 1; y++) b.set(17, y, z, sh(BR_SLATE, S_PILLAR)); for (int y = 0; y < LEDGE - 1; y++) b.set(21, y, 5, sh(BR_SLATE, S_PILLAR));
        deck(13, 13, -10, -8, 99); steps(10, -14, 0, LEDGE, 0, -1, 1); deck(9, 13, -19, -18, 99); for (int k = 9; k <= 13; k++) for (int z = -19; z <= -18; z++) for (int y = 0; y < LEDGE - 1; y++) b.set(k, y, z, BR_SLATE); rail(12, -17); rail(13, -17); for (int z = -19; z <= -18; z++) { rail(14, z); rail(8, z); }
        wayIn(); grow(); colours(); p.chest0 = new int[]{24, LEDGE, -17}; b.set(24, LEDGE, -17, CHEST);
        for (int[] q : new int[][]{{0, 3}, {-2, 10}, {3, 10}, {-5, 13}, {5, 14}, {0, -4}, {7, -6}, {-7, -5}, {9, 6}, {13, 6}, {-8, 9}, {-12, 11}, {0, 17}, {-16, 3}}) p.spots0.add(new double[]{q[0], 0, q[1], 0}); for (int[] q : new int[][]{{-20, -6}, {-20, 7}, {20, 1}}) p.spots0.add(new double[]{q[0], LEDGE, q[1], 0}); p.spots0.add(new double[]{0, DOOR_Y, 25, 0});
        p.page = "Five stones, five hands.\nThe mason's is black, the tender's is alive, the keeper's is wet, the potter's is warm. The fifth is mine, and it is only a stone that has listened for a long time.\n\nWe did not come down here to hide. We followed the water. It was singing, and nobody up there had asked it to.\n\nWhoever comes in peace may drink. Whoever raises a hand against one of us raises it against the well.";
    }
}
