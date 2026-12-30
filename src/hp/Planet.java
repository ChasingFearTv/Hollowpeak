package hp;

import static hp.Noise.*;

import java.util.concurrent.ConcurrentHashMap;

/** The endless planet: continents, oceans with groups of islands, and the states that share the land. Everything is worked out from the seed, so any place can be asked for at any time. */
public final class Planet {
    /** A state: its name, what it calls itself, its two colours, where it lies, and the landmass it is part of. */
    public static final class State { public long key; public String name, kind; public int a, b; public double x, z; public String full() { return kind + " " + name; } }
    /** Middle, main radius, turn and stretch of a continent. */
    private static final class Mass { double x, z, r, c, s, w; String name; }
    private static final class Isle { double x, z, r; }
    static final double CC = 15000, IC = 2600, SC = 3700;
    private final Noise N; private final ConcurrentHashMap<Long, Mass> masses = new ConcurrentHashMap<>(); private final ConcurrentHashMap<Long, Isle> islands = new ConcurrentHashMap<>(); private final ConcurrentHashMap<Long, State> states = new ConcurrentHashMap<>();
    Planet(Noise n) { N = n; }
    private Mass mass(int i, int j) {
        return masses.computeIfAbsent(Chunk.key(i, j), k -> { Mass m = new Mass(); boolean home = i == 0 && j == 0; double g = home ? .08 : .27; m.x = (i + g * (2 * N.hash(i, j, 601) - 1)) * CC; m.z = (j + g * (2 * N.hash(i, j, 602) - 1)) * CC; m.r = home ? 5600 + 900 * N.hash(i, j, 603) : N.hash(i, j, 604) < .12 ? 900 : 3700 + 2900 * N.hash(i, j, 603); double a = N.hash(i, j, 605) * 3.1416; m.c = Math.cos(a); m.s = Math.sin(a); m.w = 1 + .30 * N.hash(i, j, 606); m.name = name(i * 7919 + j * 104729 + 17, true); return m; });
    }
    private Isle island(int i, int j) {
        return islands.computeIfAbsent(Chunk.key(i, j), k -> { Isle m = new Isle(); double g = .16 + .62 * ss(-.05, .35, N.n2(i * .31 + 8.3, j * .31 - 2.7)), h = N.hash(i, j, 611); m.x = (i + .18 + .64 * N.hash(i, j, 612)) * IC; m.z = (j + .18 + .64 * N.hash(i, j, 613)) * IC; m.r = h > g ? 0 : 150 + 800 * Math.pow(N.hash(i, j, 614), 2); return m; });
    }
    /** 1 in the middle of a continent, 0 at its rough edge, -1 far out at sea. */
    double inland(double x, double z) { double best = -1; int ci = (int) Math.floor(x / CC + .5), cj = (int) Math.floor(z / CC + .5); for (int i = ci - 1; i <= ci + 1; i++) for (int j = cj - 1; j <= cj + 1; j++) best = Math.max(best, field(mass(i, j), x, z)); return best; }
    private static double field(Mass m, double x, double z) { double dx = x - m.x, dz = z - m.z, u = (dx * m.c + dz * m.s) / m.w, v = (dz * m.c - dx * m.s) * Math.sqrt(m.w); return Math.max(-1, 1 - Math.sqrt(u * u + v * v) / m.r); }
    private double isle(double x, double z, double rough) { double best = -1; int ci = (int) Math.floor(x / IC), cj = (int) Math.floor(z / IC); for (int i = ci - 1; i <= ci + 1; i++) for (int j = cj - 1; j <= cj + 1; j++) { Isle m = island(i, j); if (m.r > 0) best = Math.max(best, 1 - Math.hypot(x - m.x, z - m.z) / (m.r * (1 + rough))); } return best; }
    /** Height above the coast in noise units: below -.1 is sea, above .12 dry land, about 1 deep inland. */
    double coast(double x, double z, double wx, double wz) {
        double k = inland(x + 700 * N.n2(x * .00021, z * .00021 + 61), z + 700 * N.n2(x * .00021 + 47, z * .00021)), fine = N.n2(wx * .0027 + 50, wz * .0027), mid = N.n2(wx * .00058, wz * .00058);
        double c = 1.75 * k + .06 + mid * (k > 0 ? .62 - .25 * Math.min(1, k) : .40) + fine * .24 + .7 * StrictMath.exp(-(x * x + z * z) / 1400000);
        if (c < .5) { double i = isle(x, z, .45 * mid + .30 * fine); if (i > -.4) { double e = i * .85 + .05 + fine * .10, h = clamp(.5 + .5 * (e - c) / .2, 0, 1); c = lerp(c, e, h) + .2 * h * (1 - h); } }
        return c;
    }
    /** The continents and islands that decide about the coast between two corners, for Rust: first square and size of both into c, then their numbers. */
    double[] cells(double x0, double z0, double x1, double z1, int[] c) {
        c[0] = (int) Math.floor((x0 - 800) / CC + .5) - 1; c[1] = (int) Math.floor((z0 - 800) / CC + .5) - 1; c[2] = (int) Math.floor((x1 + 800) / CC + .5) + 2 - c[0]; c[3] = (int) Math.floor((z1 + 800) / CC + .5) + 2 - c[1];
        c[4] = (int) Math.floor(x0 / IC) - 1; c[5] = (int) Math.floor(z0 / IC) - 1; c[6] = (int) Math.floor(x1 / IC) + 2 - c[4]; c[7] = (int) Math.floor(z1 / IC) + 2 - c[5]; double[] o = new double[c[2] * c[3] * 6 + c[6] * c[7] * 3]; int n = 0;
        for (int j = 0; j < c[3]; j++) for (int i = 0; i < c[2]; i++) { Mass m = mass(c[0] + i, c[1] + j); o[n++] = m.x; o[n++] = m.z; o[n++] = m.r; o[n++] = m.c; o[n++] = m.s; o[n++] = m.w; } for (int j = 0; j < c[7]; j++) for (int i = 0; i < c[6]; i++) { Isle m = island(c[4] + i, c[5] + j); o[n++] = m.x; o[n++] = m.z; o[n++] = m.r; } return o;
    }
    private double warp(double x, double z, double o) { return 460 * N.n2(x * .00082 + o, z * .00082 - o) + 110 * N.n2(x * .0041 - o, z * .0041 + o); }
    private double jx(int i, int j) { return (i + .5 + .76 * (N.hash(i, j, 621) - .5)) * SC; } private double jz(int i, int j) { return (j + .5 + .76 * (N.hash(i, j, 622) - .5)) * SC; }
    /** The state that claims a place, and how far away its border is, in metres (in out[0]). */
    public State state(double x, double z, double[] out) {
        double wx = x + warp(x, z, 13), wz = z + warp(x, z, 87), d1 = 1e18, d2 = 1e18; int ci = (int) Math.floor(wx / SC), cj = (int) Math.floor(wz / SC), bi = 0, bj = 0;
        for (int i = ci - 1; i <= ci + 1; i++) for (int j = cj - 1; j <= cj + 1; j++) { double dx = jx(i, j) - wx, dz = jz(i, j) - wz, d = Math.sqrt(dx * dx + dz * dz); if (d < d1) { d2 = d1; d1 = d; bi = i; bj = j; } else if (d < d2) d2 = d; }
        if (out != null) out[0] = (d2 - d1) / 2; int I = bi, J = bj;
        return states.computeIfAbsent(Chunk.key(bi, bj), k -> { State s = new State(); s.key = k; s.x = jx(I, J); s.z = jz(I, J); s.name = name(I * 73856093 ^ J * 19349663, false); s.kind = KINDS[(int) (N.hash(I, J, 623) * KINDS.length)]; int[] c = COLORS[(int) (N.hash(I, J, 624) * COLORS.length)]; s.a = c[0]; s.b = c[1]; return s; });
    }
    /** Name of the continent or sea around a place. c is the coast value there. */
    public String region(double x, double z, double c) {
        double X = x + 700 * N.n2(x * .00021, z * .00021 + 61), Z = z + 700 * N.n2(x * .00021 + 47, z * .00021), best = -2; Mass at = null; int ci = (int) Math.floor(X / CC + .5), cj = (int) Math.floor(Z / CC + .5); for (int i = ci - 1; i <= ci + 1; i++) for (int j = cj - 1; j <= cj + 1; j++) { Mass m = mass(i, j); double f = field(m, X, Z); if (f > best) { best = f; at = m; } }
        if (best > -.12 && c > -.1) return at.name; int i = (int) Math.floor(x / 14000 + .5), j = (int) Math.floor(z / 14000 + .5); String n = name(i * 6151 + j * 12289 + 5, true); return c > -.1 ? name(i * 6151 + j * 12289 + 6, true) + " Isles" : N.hash(i, j, 631) < .5 ? "Sea of " + n : n + " Ocean";
    }
    private static final String[] KINDS = {"Kingdom of", "Duchy of", "Free Lands of", "Realm of", "March of", "Crown of", "League of", "Dominion of", "Freehold of", "Principality of"};
    private static final int[][] COLORS = {{0x2f5fa8, 0xf0d070}, {0xa83232, 0xf2e6cc}, {0x2f7d4f, 0xe8e0b0}, {0x6a3f98, 0xe8c860}, {0xc8782c, 0x2c3440}, {0x2b8a92, 0xf4f0e0}, {0x3a3f4c, 0xd84c3c}, {0xe0b43c, 0x5a2f22}, {0x8a2f58, 0xb8d8e0}, {0x5c7a34, 0xf0c090}, {0x20466a, 0xa8e0d8}, {0xd8d4c8, 0x3860a0}};
    private static final String[] A = {"Vael", "Thor", "Quen", "Mar", "Osk", "Bryn", "Il", "Ser", "Kal", "Dun", "Eth", "Ro", "Lys", "Hal", "Tir", "Mor", "Cae", "Wen", "Aur", "Fen", "Gal", "Nor", "Sil", "Ard", "Bel", "Ess", "Har", "Ys", "Oro", "Vin"}, B = {"a", "e", "o", "an", "en", "il", "or", "ar", "", "", "i", "um"}, C = {"mark", "wyn", "holt", "dale", "gard", "eth", "une", "ast", "mere", "ria", "loss", "stead", "vane", "moor", "ora", "is", "wick", "tan", "relle", "keth"}, D = {"ia", "ara", "eon", "ora", "und", "aris", "essa", "oth", "ael", "une"};
    private String name(int s, boolean big) { double a = N.hash(s, 1, 641), b = N.hash(s, 2, 642), c = N.hash(s, 3, 643); String p = A[(int) (a * A.length)], q = B[(int) (b * B.length)], r = big ? D[(int) (c * D.length)] : C[(int) (c * C.length)]; if (q.length() > 0 && "aeiouy".indexOf(q.charAt(q.length() - 1)) >= 0 && "aeiou".indexOf(r.charAt(0)) >= 0) q = big ? q.charAt(0) + "n" : ""; return p + (big && q.isEmpty() ? "an" : q) + r; }
}
