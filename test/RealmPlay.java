import engine.core.*;
import engine.gfx.*;
import hp.*;
import java.nio.file.*;
import java.util.*;

import static org.lwjgl.glfw.GLFW.*;

/**
 * Plays worlds of the realms generator with the real keys, in a hidden window: RealmPlay vault (-Dtypes=12,13.., walks a whole deep place of each family,
 * saves and loads in the middle of its puzzle). -Dseed, -Dstyle, -Dhome. Pictures go to shots/realm_*.png.
 */
public class RealmPlay {
    static Game g; static Window w; static int bad; static final String NAME = "realm";
    static void ok(String s, boolean v) { if (!v) bad++; System.out.println((v ? "  ok    " : "  FAIL  ") + s); System.out.flush(); }
    static void step(int n) { Play.step(n); }
    static void shot(String s) { boolean b = g.blind; g.blind = false; g.hud(false); step(24); still("realm_" + s); g.hud(true); g.blind = b; }
    /** A picture in full quality: the tests themselves draw a rough one to be quick. */
    static void still(String s) { boolean k = g.R.sketch; g.R.sketch = false; for (int i = 0; i < 40; i++) { g.frame(1e-5); w.swap(); w.poll(); } g.R.screenshot(Path.of("shots", s + ".png")); g.R.sketch = k; }
    public static void main(String[] a) throws Exception {
        System.setProperty("hp.script", "true"); Path home = Path.of(System.getProperty("home", "test-home/realm" + ProcessHandle.current().pid())); Files.createDirectories(Path.of("shots"));
        w = Play.w = new Window("realm", Integer.getInteger("w", 960), Integer.getInteger("h", 540), false, true, false); w.vsync(false); Quality q = new Quality(); q.preset(Integer.getInteger("preset", 2)); q.rt(1); q.dynamic = false; g = Play.g = new Game(w, q, home, false);
        open(); for (String s : a) switch (s) { case "vault" -> { for (String t : System.getProperty("types", "12,13,14,15,16,17").split(",")) try { vault(Integer.parseInt(t)); } catch (RuntimeException e) { bad++; e.printStackTrace(System.out); } } case "journey" -> journey(); case "visit" -> visit(); case "keep" -> keep(); case "ruins" -> { for (String t : System.getProperty("events", "0,1,2").split(",")) try { ruin(Integer.parseInt(t)); } catch (RuntimeException e) { bad++; e.printStackTrace(System.out); } } default -> throw new IllegalArgumentException(s); }
        System.out.println(bad + " problems, errors logged " + Log.errors); g.close(); w.destroy(); System.exit(bad + Log.errors > 0 ? 1 : 0);
    }
    static void open() {
        g.open(NAME, Integer.getInteger("seed", 1), Lands.of(Integer.getInteger("style", 0)), false, false); g.blind = true; long t = System.nanoTime(); int n = 0;
        while (g.state != Game.PLAY && System.nanoTime() - t < 60e9) { if (n++ == 1200) g.blind = false; step(1); } g.blind = false; step(20); g.R.sketch = true; g.opt.levelUps = false; g.opt.difficulty = 0; g.road.quiet = true;
        ok(String.format("the world is open after %.1f s", (System.nanoTime() - t) / 1e9), g.state == Game.PLAY);
    }
    static void stand(double x, double y, double z) { Actor a = g.player.a; a.m.x(x); a.m.y(y); a.m.z(z); a.m.vx(a.m.vy(a.m.vz(0))); a.m.fell(0); }
    /** To a place whose land is not there yet. */
    static void arrive(double x, double y, double z) {
        g.blind = true; long t = System.nanoTime(); int late = 0; while (System.nanoTime() - t < 60e9) { stand(x, y, z); step(1); boolean all = true; for (int i = -7; i <= 7; i++) for (int j = -7; j <= 7; j++) all &= g.world.ready(x + i * 16, z + j * 16); if (all && (g.world.settled() || late++ > 150)) break; } g.blind = false; double f = g.world.floor(x, y + 2, z); stand(x, (f > 0 ? f : y) + .05, z); step(10);
    }
    /** Walks with the keys along a way as villagers find it. */
    static boolean walk(int[] to) { return walk(new double[]{to[0] + .5, to[1], to[2] + .5}); }
    static boolean walk(double[] to) {
        Actor a = g.player.a; g.blind = true; a.hp(a.max()); g.menu.close();
        try {
            for (int go = 0; go < 6; go++) {
                List<double[]> l = RealmTest.way(g, a.m.x(), a.m.y(), a.m.z(), to); if (l == null) return false; int i = 0, stuck = 0; double best = 1e9;
                while (i < l.size() && stuck < 150) {
                    double[] q = l.get(i); double qx = q[0], qz = q[2]; if (qx == Math.floor(qx)) { qx += .5; qz += .5; } double dx = qx - a.m.x(), dz = qz - a.m.z(), d = Math.hypot(dx, dz); if (d < .3 && Math.abs(q[1] - a.m.y()) < 1.3) { i++; stuck = 0; best = 1e9; continue; }
                    int dx0 = (int) Math.floor(qx), dy0 = (int) Math.floor(q[1] + .3), dz0 = (int) Math.floor(qz), v = g.world.get(dx0, dy0, dz0); if ((v & 255) == Blocks.DOOR && (v >> 8 & 4) == 0 && d < 1.8) { RealmTest.door(g, dx0, dy0, dz0); }
                    g.player.yaw = Math.atan2(dx, -dz); g.player.pitch = -.1; w.fake(GLFW_KEY_W, true); if (q[1] - a.m.y() > .62 && d < 1.3) w.fake(GLFW_KEY_SPACE, true); step(1); w.fake(GLFW_KEY_SPACE, false); if (d < best - .02) { best = d; stuck = 0; } else stuck++;
                }
                w.fake(GLFW_KEY_W, false); step(8); if (Math.hypot(a.m.x() - to[0], a.m.z() - to[2]) < 1.2 && Math.abs(a.m.y() - to[1]) < 1.6) return true;
            }
            System.out.printf("        stuck at %.1f %.1f %.1f on the way to %.1f %.1f %.1f%n", a.m.x(), a.m.y(), a.m.z(), to[0], to[1], to[2]); return false;
        } finally { w.fake(GLFW_KEY_W, false); g.blind = false; }
    }
    /** The finder: says nothing in a normal game, else goes to the nearest place of each kind and shows it. */
    static void visit() {
        String[] kinds = System.getProperty("kinds", "hamlet,village,town,large_town,ruin,dungeon,bunker").split(","); Actor a = g.player.a; double x0 = a.m.x(), z0 = a.m.z(); g.time = .42;
        if (!Boolean.getBoolean("hp.finder")) { w.fake(GLFW_KEY_F8, true); step(1); w.fake(GLFW_KEY_F8, false); step(60); ok("the finder is off in a normal game", Math.hypot(a.m.x() - x0, a.m.z() - z0) < 3); return; }
        for (String k : kinds) { RealmTest.Found s = RealmTest.nearest(g, k); if (s == null) { ok("a " + k, false); continue; } System.out.println(k + ": " + s); arrive(s.x(), s.y(), s.z()); step(60); ok("arrived safely at " + s.name(), !a.dead() && a.hp() > a.max() * .9 && Math.hypot(a.m.x() - s.x(), a.m.z() - s.z()) < 4 && !g.world.solidAt(a.m.x(), a.m.y() + 1.2, a.m.z())); g.player.first = g.opt.first = true; Play.look(a.m.x() + 20, a.m.y() + 3, a.m.z() + 12); shot("visit_" + k); }
    }
    /** What somebody changes in a village stays: after a long way there and back, and after a restart. */
    static void keep() {
        RealmTest.Found s = RealmTest.nearest(g, System.getProperty("kind", "village")); if (s == null) { ok("a village", false); return; } g.time = .42; arrive(s.x(), s.y(), s.z()); step(240); Actor a = g.player.a; double x = a.m.x(), y = a.m.y(), z = a.m.z(); int px = (int) Math.floor(x), py = (int) Math.floor(y), pz = (int) Math.floor(z);
        int[] door = null, chest = null, wall = null; double dd = 1e9, dc = 1e9; for (int i = -70; i <= 70; i++) for (int k = -70; k <= 70; k++) for (int j = -14; j <= 20; j++) { int v = g.world.get(px + i, py + j, pz + k); double d = Math.hypot(i, k) + Math.abs(j); if ((v & 255) == Blocks.DOOR && (g.world.get(px + i, py + j - 1, pz + k) & 255) != Blocks.DOOR && d < dd) { dd = d; door = new int[]{px + i, py + j, pz + k}; } if ((v & 255) == Blocks.CHEST && d < dc) { dc = d; chest = new int[]{px + i, py + j, pz + k}; } }
        ok("a door and a chest at " + s.name() + ": " + Arrays.toString(door) + " " + Arrays.toString(chest), door != null && chest != null); if (door == null || chest == null) return; wall = new int[]{px + 2, py + 3, pz + 2};
        var before = RealmTest.people(g, 90); int shut = g.world.get(door[0], door[1], door[2]); RealmTest.door(g, door[0], door[1], door[2]); step(4); int turned = g.world.get(door[0], door[1], door[2]); ok("the door turns", turned != shut);
        RealmTest.put(g, wall, Blocks.M_DIAMOND); int[] hole = {door[0], door[1] + 3, door[2]}; while (g.world.get(hole[0], hole[1], hole[2]) == 0 && hole[1] < door[1] + 9) hole[1]++; int gone = g.world.get(hole[0], hole[1], hole[2]); RealmTest.put(g, hole, 0); Bag b = RealmTest.chest(g, chest); Arrays.fill(b.s, null); b.s[5] = new Items.Stack(Blocks.M_DIAMOND, 7); g.player.bag.s[31] = new Items.Stack(Blocks.M_DIAMOND, 3);
        for (int go = 0; go < 2; go++) {
            String how = go == 0 ? "after a long way there and back" : "after a restart";
            if (go == 0) { arrive(x + 1600, y, z - 1200); step(200); ok("the village was put away meanwhile", !g.world.ready(x, z)); } else { stand(x, y, z); g.save(); g.close(); open(); a = g.player.a; g.time = .42; }
            arrive(x, y, z); int now = g.world.get(door[0], door[1], door[2]); step(240); var after = RealmTest.people(g, 90); int same = 0, other = 0; for (var e : after.entrySet()) if (before.containsKey(e.getKey())) { if (before.get(e.getKey()).equals(e.getValue())) same++; else { other++; System.out.println("        " + before.get(e.getKey()) + " is now " + e.getValue()); } }
            b = RealmTest.chest(g, chest); int n = 0; for (Items.Stack q : b.s) if (q != null) n++;
            ok(how + ": the door", now == turned); ok(how + ": the block that was placed and the one that was taken (" + (gone & 255) + ")", g.world.get(wall[0], wall[1], wall[2]) == Blocks.M_DIAMOND && g.world.get(hole[0], hole[1], hole[2]) == 0); ok(how + ": the chest and the bag", n == 1 && b.s[5] != null && b.s[5].n == 7 && g.player.bag.s[31] != null && g.player.bag.s[31].n == 3);
            ok(how + ": " + same + " of " + before.size() + " people are who they were, " + other + " are not, " + after.size() + " around", other == 0 && same > before.size() / 2);
        }
        for (String q : before.values().stream().limit(4).toList()) System.out.println("        " + q);
    }
    /** Looks at a block and presses the button for use. */
    static void use(int[] p) { g.player.first = g.opt.first = true; step(12); Play.look(p[0] + .5, p[1] + .5, p[2] + .5); step(2); Play.click(1); step(6); }
    /** By the landings of the first stairs when the way in one piece is too long for a search. */
    static boolean by(Dungeon d, int[] to, boolean down) { if (walk(to)) return true; List<int[]> s = new ArrayList<>(RealmTest.stairs(d)); if (!down) Collections.reverse(s); for (int[] q : s) walk(q); return walk(to); }

    /** From the start to the next great town on foot, only by what the signposts say. */
    static void journey() {
        Actor a = g.player.a; Gen q = g.world.gen(); g.time = .3; double x0 = a.m.x(), z0 = a.m.z(), t0 = RealmTest.clock(g); g.player.first = g.opt.first = true; arrive(x0, a.m.y(), z0); shot("journey_start");
        Trail.Post p = null; for (Trail.Post o : q.postsNear(x0, z0, 200)) if (p == null || Math.hypot(o.x() - x0, o.z() - z0) < Math.hypot(p.x() - x0, p.z() - z0)) p = o; if (p == null) { ok("a signpost near the start", false); return; }
        System.out.printf("start %.0f %.0f %.0f, the first signpost stands %.0f blocks away%n", x0, a.m.y(), z0, Math.hypot(p.x() - x0, p.z() - z0)); Trail.Arrow goal = null; for (Trail.Arrow w : p.arrows()) if (w.kind() == 3 && (goal == null || w.far() < goal.far())) goal = w; if (goal == null) { ok("the first signpost knows a great town", false); System.out.println(p.arrows()); return; }
        double walked = 0; HashSet<Trail.Post> been = new HashSet<>(); int towns = 0;
        for (int leg = 0; leg < 40; leg++) {
            double bx = a.m.x(), bz = a.m.z(); if (!towards(p.x(), p.y(), p.z(), 3.2)) { ok("the way to the signpost at " + p.x() + " " + p.y() + " " + p.z(), false); return; } walked += Math.hypot(a.m.x() - bx, a.m.z() - bz); been.add(p);
            use(new int[]{p.x(), p.y() + 1, p.z()}); boolean read = RealmTest.reading(g); if (leg == 0) { shot("journey_sign"); } g.menu.close(); step(2); if (!read) ok("the signpost can be read", false); if (leg == 0) { for (int k = 0; k < 4; k++) { double an = k * 1.57 + .5, sx = p.x() + .5 + Math.cos(an) * 5, sz = p.z() + .5 + Math.sin(an) * 5, sy = g.world.floor(sx, p.y() + 4, sz); if (sy < 0) continue; double[] was = {a.m.x(), a.m.y(), a.m.z()}; stand(sx, sy + .05, sz); step(4); Play.look(p.x() + .5, p.y() + 1.8, p.z() + .5); shot("journey_post" + k); stand(was[0], was[1], was[2]); step(4); } } if (leg + 1 >= Integer.getInteger("legs", 99)) return;
            Trail.Arrow far = null, next = null; for (Trail.Arrow w : p.arrows()) if (w.x() == goal.x() && w.z() == goal.z() && (far == null || w.far() < far.far())) far = w; if (far == null) { ok("the signpost still knows " + goal.name(), false); return; } for (Trail.Arrow w : p.arrows()) if (w.way() == far.way() && w.kind() != 4) { next = w; break; }
            System.out.printf("  %5.0f s, %4.0f blocks: signpost at %d %d %d says %s to %s, %d blocks, and %s further on, %d blocks%n", RealmTest.clock(g) - t0, walked, p.x(), p.y(), p.z(), Trail.WAY(far.way()), next.name(), next.far(), goal.name(), far.far());
            Trail.Post on = null; int rest = next.far(); for (Trail.Post o : q.postsNear(a.m.x(), a.m.z(), 420)) if (!been.contains(o)) for (Trail.Arrow w : o.arrows()) if (w.kind() == next.kind() && w.x() == next.x() && w.z() == next.z() && w.far() < next.far() - 8 && next.far() - w.far() < 330 && Math.hypot(o.x() - a.m.x(), o.z() - a.m.z()) <= next.far() - w.far() + 14 && (on == null || w.far() > rest)) { on = o; rest = w.far(); }
            if (on != null) { p = on; continue; }
            // the last one before the gate: into the town, and out again on the other side
            bx = a.m.x(); bz = a.m.z(); Town t = q.townAt(next.x(), next.z(), 5); double[] heart = RealmTest.heart(t); if (!towards(heart[0], heart[1], heart[2], 9)) { ok("the way into " + next.name(), false); return; } walked += Math.hypot(a.m.x() - bx, a.m.z() - bz); towns++; Play.look(next.x() + 40, a.m.y() + 6, next.z() + 40); shot("journey_town" + towns);
            System.out.printf("  %5.0f s, %4.0f blocks: in %s, %s, at %.0f %.0f %.0f%n", RealmTest.clock(g) - t0, walked, next.name(), Trail.KIND(next.kind()), a.m.x(), a.m.y(), a.m.z()); if (next.x() == goal.x() && next.z() == goal.z()) { ok("on foot to " + goal.name() + " by the signposts alone, through " + towns + " settlements", true); return; }
            Trail.Post out = null; int least = 1 << 30; for (Trail.Post o : q.postsNear(next.x(), next.z(), 330)) if (!been.contains(o)) for (Trail.Arrow w : o.arrows()) if (w.x() == goal.x() && w.z() == goal.z() && w.far() < far.far() && back(o, next, w)) { int d = (int) Math.hypot(o.x() - next.x(), o.z() - next.z()); if (d < least) { least = d; out = o; } }
            if (out == null) { ok("a signpost behind " + next.name(), false); return; } p = out;
        }
    }
    /** Does this post stand behind the place, seen on the way along the arrow? */
    private static boolean back(Trail.Post o, Trail.Arrow place, Trail.Arrow on) { for (Trail.Arrow w : o.arrows()) if (w.x() == place.x() && w.z() == place.z()) return w.way() != on.way() && w.far() < 40; return false; }
    /** The road in sight as a list of points, from here to where it passes closest to a place; null when there is none. */
    static List<double[]> road(double x, double z) {
        Actor a = g.player.a; int bx = (int) Math.floor(a.m.x()), bz = (int) Math.floor(a.m.z()); HashMap<Long, long[]> seen = new HashMap<>(); ArrayDeque<int[]> q = new ArrayDeque<>();
        for (int r = 0; r < 14 && q.isEmpty(); r++) for (int i = -r; i <= r; i++) for (int j = -r; j <= r; j++) { if (Math.max(Math.abs(i), Math.abs(j)) != r) continue; int y = paved(bx + i, (int) a.m.y(), bz + j, 5); if (y > 0 && q.isEmpty()) { q.add(new int[]{bx + i, y, bz + j}); seen.put(key(bx + i, bz + j), new long[]{Long.MIN_VALUE, y}); } }
        int[] best = null; double least = 1e9; while (!q.isEmpty() && seen.size() < 60000) { int[] c = q.poll(); double d = Math.hypot(c[0] - x, c[2] - z); if (d < least) { least = d; best = c; } for (int i = -2; i <= 2; i++) for (int j = -2; j <= 2; j++) { long k = key(c[0] + i, c[2] + j); if (seen.containsKey(k)) continue; int y = paved(c[0] + i, c[1], c[2] + j, 2); if (y > 0) { seen.put(k, new long[]{key(c[0], c[2]), y}); q.add(new int[]{c[0] + i, y, c[2] + j}); } } }
        if (best == null) return null; ArrayList<double[]> l = new ArrayList<>(); long k = key(best[0], best[2]); while (k != Long.MIN_VALUE) { long[] s = seen.get(k); l.add(new double[]{(int) (k >> 32) + .5, s[1] + 1, (int) k + .5}); k = s[0]; } Collections.reverse(l); return l;
    }
    static long key(int x, int z) { return (long) x << 32 | z & 0xffffffffL; }
    /** Height of road or planks near y with room above, or -1. */
    static int paved(int x, int y, int z, int up) { for (int h = 0; h <= up; h++) for (int s = -1; s <= 1; s += 2) { int b = g.world.get(x, y + h * s, z) & 255; if ((b == Blocks.PATH || b == Blocks.P_OAK) && !g.world.solidAt(x + .5, y + h * s + 1.6, z + .5)) return y + h * s; } return -1; }
    /** Walks somewhere far away, in pieces that the search for a way can manage, and stops within so many blocks. */
    static boolean towards(double x, double y, double z, double near) {
        Actor a = g.player.a; for (int go = 0; go < 14; go++) {
            double d = Math.hypot(x - a.m.x(), z - a.m.z()); if (d < near) return true; boolean went = false;
            for (double part : new double[]{1, .75, .5, .3, .18}) { double l = Math.min(d, 90) * part; for (double turn : new double[]{0, .35, -.35, .8, -.8, 1.3, -1.3}) { double b = Math.atan2(z - a.m.z(), x - a.m.x()) + turn, tx = l >= d ? x - Math.cos(b) * near * .6 : a.m.x() + Math.cos(b) * l, tz = l >= d ? z - Math.sin(b) * near * .6 : a.m.z() + Math.sin(b) * l; double f = g.world.floor(tx, a.m.y() + 14, tz); if (f < 0 || RealmTest.way(g, a.m.x(), a.m.y(), a.m.z(), new double[]{tx, f, tz}) == null) continue; double was = d; if (walk(new double[]{tx, f, tz}) && Math.hypot(x - a.m.x(), z - a.m.z()) < was - 3) { went = true; break; } } if (went) break; }
            if (went || Math.hypot(x - a.m.x(), z - a.m.z()) < near) continue;
            List<double[]> l = road(x, z); System.out.printf("        along the road from %.0f %.0f %.0f: %s%n", a.m.x(), a.m.y(), a.m.z(), l == null ? "none in sight" : l.size() + " steps to " + Arrays.toString(l.get(l.size() - 1))); if (l == null || l.size() < 6) return false; double sx = a.m.x(), sz = a.m.z(); int i = 0; while (i < l.size() - 1) { i = Math.min(l.size() - 1, i + 22); if (!walk(l.get(i))) { i = Math.min(l.size() - 1, i + 5); if (!walk(l.get(i))) return false; } if (Math.hypot(x - a.m.x(), z - a.m.z()) < near) return true; } if (Math.hypot(a.m.x() - sx, a.m.z() - sz) < 3) return false;
        }
        return false;
    }

    /** A ruined town of each kind: found on foot, its pages read, its chest opened, kept through saving and loading. */
    static void ruin(int event) {
        Actor a = g.player.a; Ruin u = null; double best = 1e9; for (Ruin o : g.world.gen().ruinsNear(a.m.x(), a.m.z(), Integer.getInteger("far", 1500))) if (o.event == event && Math.hypot(o.x - a.m.x(), o.z - a.m.z()) < best) { u = o; best = Math.hypot(o.x - a.m.x(), o.z - a.m.z()); } if (u == null) { ok("a ruin of kind " + event, false); return; } String n = Ruin.EVENTS[event].toLowerCase().replace(' ', '_');
        System.out.println(u.name + ", " + Ruin.EVENTS[event] + ", seed " + g.seed + " at " + u.x + " " + u.y + " " + u.z + ", " + u.buildings + " buildings, " + u.rooms + " rooms"); g.time = .42; g.mobs.clear(); double[] side = {0, 1, 1, 0, 0, -1, -1, 0};
        double[] start = null; arrive(u.book[0] + .5, u.book[1] + .2, u.book[2] + 1.5); for (int t = 0; t < 90 && g.places.ruin == null; t++) step(4); ok("the game says where one is: " + RealmTest.place(g), g.places.ruin != null && g.places.ruin.x == u.x);
        for (int k = 0; k < 4; k++) { double x = u.x + side[k * 2] * 62, z = u.z + side[k * 2 + 1] * 62; double y = g.world.floor(x, 320, z); if (y < 0) continue; stand(x, y + 9, z); g.player.first = g.opt.first = true; a.m.vy(0); g.blind = true; for (int i = 0; i < 40; i++) { stand(x, y + 9, z); step(1); } g.blind = false; stand(x, y + 9, z); Play.look(u.x, u.y + 3, u.z); g.hud(false); step(2); still("realm_" + n + "_" + k); g.hud(true); }
        boolean read = false; for (int r = 0; r < 4 && !read; r++) { double x = u.book[0] + .5 + side[r * 2] * 1.4, z = u.book[2] + .5 + side[r * 2 + 1] * 1.4; if (g.world.solidAt(x, u.book[1] + .6, z)) continue; stand(x, u.book[1] + .1, z); step(10); use(u.book); read = RealmTest.reading(g); g.menu.close(); step(3); } ok("the pages can be read", read);
        boolean near = false; int[] c = u.prize; for (int k = 0; k < 4 && !near; k++) { int x = c[0] + (int) side[k * 2], z = c[2] + (int) side[k * 2 + 1]; if (!g.world.solidAt(x + .5, c[1] + .5, z + .5) && !g.world.solidAt(x + .5, c[1] + 1.5, z + .5)) near = walk(new int[]{x, c[1], z}); }
        ok("the prize can be reached on foot", near); if (!near) return; shot(n + "_prize"); Bag b = RealmTest.chest(g, c); int k = 0; for (Items.Stack s : b.s) if (s != null) k++; ok("the chest holds " + k + " things", k > 1);
        int people = 0; for (Mob m : g.mobs) if (m.kind == Actor.Kind.FOLK) { double d = Math.hypot(m.m.x() - u.x, m.m.z() - u.z); if (d < u.radius) people++; if (people < 4) System.out.println("        " + m.name + " " + RealmTest.home(m) + ", " + Math.round(d) + " blocks from the middle"); } ok("nobody lives here", people == 0); int left = 0; for (int i = 0; i < b.s.length; i++) if (b.s[i] != null && ++left > 2) { b.s[i] = null; left = 2; } double x = a.m.x(), y = a.m.y(), z = a.m.z(); g.save(); g.close(); open(); a = g.player.a; arrive(x, y, z); step(20);
        b = RealmTest.chest(g, c); k = 0; for (Items.Stack s : b.s) if (s != null) k++; ok("what was taken stays taken: " + k + " things left of " + left, k == left && (g.world.get(c[0], c[1], c[2]) & 255) == Blocks.CHEST); ok("the map knows it", RealmTest.charted(g, u));
    }
    static void vault(int type) {
        Actor a = g.player.a; Dungeon d = RealmTest.find(g, type, a.m.x(), a.m.z()); if (d == null) { ok("a place of type " + type, false); return; } String n = d.site.type.name().toLowerCase(); int[] e = d.door;
        System.out.println(d.site.name + ", " + d.site.about() + ", seed " + g.seed + " at " + e[0] + " " + e[1] + " " + e[2] + ", " + d.halls.size() + " rooms, " + d.acts.size() + " things to use"); g.time = .42; g.mobs.clear();
        arrive(e[0] + .5, e[1] + .2, e[2] + .5); int gates = RealmTest.gates(g, d); double ox = e[0] - d.site.x, oz = e[2] - d.site.z, l = Math.hypot(ox, oz) + .01; g.player.first = g.opt.first = true; double sx = e[0] + ox / l * 12 + oz / l * 6, sz = e[2] + oz / l * 12 - ox / l * 6; stand(sx, g.world.floor(sx, 320, sz) + .1, sz); step(10); Play.look(d.site.x, e[1] + 3, d.site.z); shot(n + "_outside"); stand(e[0] + .5, e[1] + .2, e[2] + .5); step(10);
        int[] way = RealmTest.answer(d); if (Boolean.getBoolean("answers")) for (int i : way) System.out.println("        answer: " + d.acts.get(i).word() + " at " + Arrays.toString(d.acts.get(i).at())); boolean down = true; int done = 0; long t0 = System.nanoTime();
        for (int k = 0; k < way.length; k++) {
            Dungeon.Act q = d.acts.get(way[k]); boolean there = by(d, q.stand(), down); down = false; if (!there) { ok("reaches " + q.word(), false); return; }
            byte[] was = RealmTest.state(g, d); boolean first = k < 3 || k == way.length - 1; use(q.at()); byte[] is = RealmTest.state(g, d); if (first) shot(n + "_act" + k); if (!Arrays.equals(was, is) || is.length > 0 && was.length == 0) done++; else ok("[" + q.word() + "] does something, looking at " + (g.player.look == null ? "nothing" : g.player.look.x + " " + g.player.look.y + " " + g.player.look.z) + ", it is at " + Arrays.toString(q.at()), false);
            if (k == way.length / 2) {
                double x = a.m.x(), y = a.m.y(), z = a.m.z(); int bars = RealmTest.gates(g, d); g.save(); g.close(); open(); a = g.player.a; Dungeon o = RealmTest.find(g, type, x, z); arrive(x, y, z); step(60);
                ok("after saving and loading the puzzle stands as it was " + Arrays.toString(is), Arrays.equals(is, RealmTest.state(g, o)) && o.site.x == d.site.x && o.site.z == d.site.z && RealmTest.gates(g, o) == bars); d = o; g.time = .42;
            }
        }
        step(60); ok(done + " of " + way.length + " uses worked, the puzzle is solved, bars " + gates + " before and " + RealmTest.gates(g, d) + " now", done == way.length && RealmTest.solved(g, d) && RealmTest.gates(g, d) < gates);
        int[] c = d.vault; boolean near = false; for (int r = 1; r < 3 && !near; r++) for (int i = -r; i <= r && !near; i++) for (int j = -r; j <= r && !near; j++) if (Math.abs(i) + Math.abs(j) == r && !g.world.solidAt(c[0] + i + .5, c[1] + .5, c[2] + j + .5) && !g.world.solidAt(c[0] + i + .5, c[1] + 1.5, c[2] + j + .5)) near = walk(new int[]{c[0] + i, c[1], c[2] + j});
        ok("the reward can be reached", near); if (near) { shot(n + "_vault"); Bag b = RealmTest.chest(g, c); int k = 0; for (Items.Stack s : b.s) if (s != null) k++; ok("the chest holds " + k + " things", k > 0); use(c); g.menu.close(); step(3); }
        g.opt.difficulty = 1; g.peaceful = false; /* some only rise after dark */ g.time = 0; step(4); for (Dungeon.Hall h : d.halls) if (Math.hypot(h.x() - a.m.x(), h.z() - a.m.z()) < 40) step(1); step(60); ok(RealmTest.dwellers(g, d) + " of " + d.dwellers.size() + " dwellers wake near the reward", RealmTest.dwellers(g, d) > 0); g.opt.difficulty = 0; g.time = .42; g.mobs.clear();
        boolean out = d.exit != null && by(d, d.exit, false); if (!out) out = by(d, d.door, false); ok("the way out is open" + (d.exit != null ? ", by the other hatch" : ""), out); if (out) shot(n + "_exit"); System.out.printf("        played in %.0f s%n", (System.nanoTime() - t0) / 1e9);
        // rooms, for the eyes
        int k = 0; for (Dungeon.Hall h : d.halls) { if (k++ % 4 != 1) continue; double x = h.x() + (h.hx() - 1.4), z = h.z() + (h.hz() - 1.4); if (g.world.solidAt(x, h.y() + .5, z) || g.world.solidAt(x, h.y() + 1.6, z)) { x = h.x() + .5; z = h.z() + .5; } stand(x, h.y() + .1, z); g.blind = true; step(30); g.blind = false; Play.look(h.x() - h.hx() * .6, h.y() + 1, h.z() - h.hz() * .6); shot(n + "_room_" + h.name().replace(' ', '_')); }
    }
}
