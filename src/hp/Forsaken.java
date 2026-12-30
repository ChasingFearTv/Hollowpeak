package hp;

import static hp.Blocks.*;
import static hp.Blueprint.sh;

import hp.Noise.Rng;
import java.util.*;

/**
 * A village nobody lives in any more. It is planned like a living one, houses of the region around a well, each on its own ground with a way
 * to its door. Only then the years go over it: storms open the roofs, walls come down from the top, and what has lost its hold falls.
 */
final class Forsaken {
    private record Yard(int x0, int z0, int x1, int z1) { }

    static void draw(Place p, Gen.Feature f) {
        Gen g = p.g; Place.Site s = p.site; Rng r = p.r; Random dice = new Random(s.seed * 55L + 9); Houses houses = new Houses(Houses.style(s.bio, false), dice, s.state.a, s.state.b); Gen.Col c = new Gen.Col();
        int reach = s.type.reach, want = 6 + r.next(4), years = 1 + r.next(4); ArrayList<Yard> yards = new ArrayList<>(); Job[] jobs = {Job.SMITH, Job.INNKEEPER, Job.BAKER, Job.CARPENTER, Job.VILLAGER, Job.VILLAGER, Job.VILLAGER, Job.HUNTER, Job.VILLAGER, Job.POTTER}; int hoard = r.next(want), built = 0; boolean held = r.next() < .55;
        for (int n = 0; n < want; n++) {
            Houses.Plan plan = houses.build(jobs[n]); Houses.Plan[] turned = new Houses.Plan[4]; for (int i = 0; i < 160; i++) {
                double a = r.next() * 6.2832, d = 9 + r.next() * (reach - 13) * (.55 + i / 350.); int x = (int) Math.round(StrictMath.cos(a) * d), z = (int) Math.round(StrictMath.sin(a) * d), t = Math.abs(x) > Math.abs(z) ? x > 0 ? 1 : 3 : z > 0 ? 2 : 0; if (turned[t] == null) turned[t] = plan.turned(t); Houses.Plan q = turned[t];
                Yard y = new Yard(x + q.x0, z + q.z0, x + q.x1, z + q.z1); if (Math.max(Math.max(-y.x0, y.x1), Math.max(-y.z0, y.z1)) > reach || y.x0 < 6 && y.x1 > -6 && y.z0 < 6 && y.z1 > -6) continue; boolean hit = false; for (Yard o : yards) hit |= y.x0 < o.x1 + 3 && y.x1 > o.x0 - 3 && y.z0 < o.z1 + 3 && y.z1 > o.z0 - 3; if (hit) continue;
                double lo = 1e9, hi = -1e9; boolean wet = false; for (int e = 0; e <= 2; e++) for (int k = 0; k <= 2; k++) { g.column(s.x + y.x0 + (y.x1 - y.x0) * e / 2. + .5, s.z + y.z0 + (y.z1 - y.z0) * k / 2. + .5, c); lo = Math.min(lo, c.h); hi = Math.max(hi, c.h); wet |= c.h < SEA + 1.4 || c.edge < 3; } if (wet || hi - lo > 4.2) continue;
                g.column(s.x + x + .5, s.z + z + .5, c); int Y = (int) Math.floor(Math.max(lo, Math.min(hi, (lo + hi) * .3 + c.h * .4)) - .5) + 1; yards.add(y); int level = Math.max(1, Math.min(5, years + r.next(3) - 1)); boolean best = n == hoard; if (best) level = Math.min(level, 2);
                int[] chest = age(p, plan.b, level, s.seed + n * 977, best); Blueprint b = plan.b.rotated(t); g.stamp(f, b, s.x + x, Y, s.z + z, 0); if (chest != null) { int X = chest[0], Z = chest[2]; for (int k = 0; k < t; k++) { int w = -Z; Z = X; X = w; } p.chest = new int[]{s.x + x + X, Y + chest[1], s.z + z + Z}; }
                way(g, f, s, x, z, yards); if (held && built % 2 == 0) p.foes.add(new double[]{s.x + x + .5 - Integer.signum(x) * 2, g.groundY(s.x + x - Integer.signum(x) * 2 + .5, s.z + z - Integer.signum(z) * 2 + .5) + 1, s.z + z + .5 - Integer.signum(z) * 2, r.next() * 6.28}); built++; break; }
        }
        p.houses = built; square(p, r); if (p.chest == null) { p.b.set(4, 0, 1, CHEST); p.b.set(4, -1, 1, COBBLE); p.chest0 = new int[]{4, 0, 1}; } if (held && !p.foes.isEmpty()) p.foe(3, 0, 3, 0);
        String who = Mob.NAMES[r.next(Mob.NAMES.length)], other = Mob.NAMES[r.next(Mob.NAMES.length)]; p.page = switch (r.next(4)) {
            case 0 -> "The well gave sand on the ninth day of summer. " + who + " dug for a week and found a dry stair going down, and nobody wanted to know where it led.\nWe are going to the river. If you are thirsty, so were we.";
            case 1 -> "They came three winters in a row. The first winter we fought. The second we paid. This winter there is nothing left to pay with, and " + who + " says a door is only wood.\nTake what you need from my house. Somebody should.";
            case 2 -> "The last to leave shuts the gate, that was the rule. But " + who + " would not go without " + other + ", and " + other + " would not go without the goat.\nSo nobody shut the gate. I hope the goat is well.";
            default -> "They are founding a great town a few days from here, with ring roads and every trade there is. " + who + " went first, to look. Then the baker went. You cannot keep a village without a baker.\nWe were happy here. Please do not think it was a sad place."; };
    }
    /** Overgrown square with the old well, a bench and a stand with what the last one wrote. */
    private static void square(Place p, Rng r) {
        for (int[] c : Blueprint.well().cells) p.b.set(c[0], c[1], c[2], c[3]);
        p.prop(4, 0, -1, Props.LECTERN, 1, 6); p.book0 = new int[]{4, 0, -1}; for (int[] q : new int[][]{{4, -1, -1}, {-4, -1, 1}}) p.b.set(q[0], q[1], q[2], COBBLE); p.prop(-4, 0, 1, r.next() < .5 ? Props.CRATE : Props.BARREL, r.next(4));
    }
    /** The way from a door to the well. Grass has taken parts of it. */
    private static void way(Gen g, Gen.Feature f, Place.Site s, int x, int z, List<Yard> yards) {
        double d = Math.hypot(x, z); for (double t = 0; t < d - 3; t += .7) for (int dx = -1; dx <= 1; dx++) for (int dz = -1; dz <= 1; dz++) { int X = (int) Math.floor(x * (1 - t / d)) + dx, Z = (int) Math.floor(z * (1 - t / d)) + dz; if (g.N.n2((s.x + X) * .19, (s.z + Z) * .19) > .22) continue; boolean in = false; for (Yard y : yards) in |= X > y.x0 && X < y.x1 && Z > y.z0 && Z < y.z1; if (!in) f.paint(s.x + X, g.groundY(s.x + X + .5, s.z + Z + .5) + 1, s.z + Z, PATH, 0, 0); }
    }

    /** Takes a finished house down as far as its years ask: 1 has holes in the roof, 5 is little more than its foundations. The way in stays open. Returns where the chest stands. */
    static int[] age(Place p, Blueprint b, int level, int seed, boolean hoard) {
        Noise N = p.g.N; int top = 0; for (int[] c : b.cells) if (c[3] != AIR) top = Math.max(top, c[1]); double keep = switch (level) { case 1 -> 1.02; case 2 -> .82; case 3 -> .58; case 4 -> .36; default -> .20; } * top; double ox = seed % 997, oz = seed % 881; int[] chest = null;
        for (int[] c : b.cells) { int x = c[0], y = c[1], z = c[2], id = c[3] & 255; if (y < 0 || id == AIR) continue;
            boolean lane = Math.abs(x) < 2 && y < 3 && z > -5; double cut = keep + (N.n2(x * .13 + ox, z * .13 + oz) * .8 + N.n2(x * .45 + oz, z * .45 + ox) * .25) * top * .42; if (y > Math.max(.4, cut)) { c[3] = AIR; continue; }
            if (y > 2 && N.n3(x * .33 + ox, y * .33, z * .33 + oz) > .52 - level * .05) { c[3] = AIR; continue; } // a branch came through here
            if (id == DOOR || lane && KIND[id] != K_CUBE) { c[3] = AIR; continue; } if (id == GLASS && N.hash(x + seed, z + y * 7, 791) < .55 + level * .1 || id == LANTERN || id == Props.WALL_LAMP || id == Props.CANDLES || id == Props.LAMPPOST || id == Props.BRAZIER || id == TORCH) { c[3] = AIR; continue; }
            if (id == CHEST) c[3] = AIR; else if (id == BED) c[3] = Props.at(Props.WEB, 1); else if (y >= 0 && KIND[id] != K_CUBE && N.hash(x * 3 + seed, z * 5 + y, 792) < .18 * level) c[3] = AIR; else if ((id == BR_STONE || id == COBBLE) && N.hash(x + y * 13, z + y * 7 + seed, 793) < .4) c[3] = c[3] & ~255 | BR_MOSSY; }
        fall(b); // inside: what came down, and what grew since
        ArrayList<int[]> floor = new ArrayList<>(); for (int[] c : b.cells) if (c[1] == -1 && c[2] < -1 && KIND[c[3] & 255] == K_CUBE) { int v = b.get(c[0], 0, c[2]); if (v == AIR && !(Math.abs(c[0]) < 2 && c[2] > -5)) floor.add(new int[]{c[0], c[2]}); }
        for (int[] q : floor) { boolean open = true; for (int y = 1; y <= top && open; y++) { int v = b.get(q[0], y, q[1]); open = v == 0 || v == AIR; } double h = N.hash(q[0] + seed, q[1], 794); if (hoard && chest == null && !open) { b.set(q[0], 0, q[1], CHEST); chest = new int[]{q[0], 0, q[1]}; continue; } if (open && h < .30) b.set(q[0], 0, q[1], p.site.bio == 4 ? DEADBUSH : h < .2 ? FERN : TALLGRASS); else if (h > .93) b.set(q[0], 0, q[1], sh(COBBLE, S_SLAB)); }
        if (hoard && chest == null && !floor.isEmpty()) { int[] q = floor.get(floor.size() / 2); b.set(q[0], 0, q[1], CHEST); chest = new int[]{q[0], 0, q[1]}; } return chest;
    }
    /** Whatever no longer holds on to the ground by a chain of blocks is gone. */
    private static void fall(Blueprint b) {
        HashMap<Long, int[]> all = new HashMap<>(); ArrayDeque<int[]> next = new ArrayDeque<>(); for (int[] c : b.cells) if (c[3] != AIR && c[3] != 0) { all.put(at(c[0], c[1], c[2]), c); if (c[1] <= 0 && KIND[c[3] & 255] == K_CUBE) next.add(c); }
        for (int[] c : next) all.remove(at(c[0], c[1], c[2])); while (!next.isEmpty()) { int[] c = next.poll(); for (int dy = -1; dy <= 1; dy++) for (int dz = -1; dz <= 1; dz++) for (int dx = -1; dx <= 1; dx++) if (Math.abs(dx) + Math.abs(dy) + Math.abs(dz) < 3) { int[] o = all.remove(at(c[0] + dx, c[1] + dy, c[2] + dz)); if (o != null) next.add(o); } }
        for (int[] c : all.values()) if (c[1] >= 0) c[3] = AIR;
    }
    private static long at(int x, int y, int z) { return (long) (x + 512) << 40 | (long) (y + 512) << 20 | z + 512; }
}
