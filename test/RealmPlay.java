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
    static void shot(String s) { boolean b = g.blind; g.blind = false; g.hud(false); step(24); g.R.screenshot(Path.of("shots", "realm_" + s + ".png")); g.hud(true); g.blind = b; }
    public static void main(String[] a) throws Exception {
        System.setProperty("hp.script", "true"); Path home = Path.of(System.getProperty("home", "test-home/realm" + ProcessHandle.current().pid())); Files.createDirectories(Path.of("shots"));
        w = Play.w = new Window("realm", Integer.getInteger("w", 960), Integer.getInteger("h", 540), false, true, false); w.vsync(false); Quality q = new Quality(); q.preset(Integer.getInteger("preset", 2)); q.rt(1); q.dynamic = false; g = Play.g = new Game(w, q, home, false);
        open(); for (String s : a) switch (s) { case "vault" -> { for (String t : System.getProperty("types", "12,13,14,15,16,17").split(",")) try { vault(Integer.parseInt(t)); } catch (RuntimeException e) { bad++; e.printStackTrace(System.out); } } case "ruins" -> { for (String t : System.getProperty("events", "0,1,2").split(",")) try { ruin(Integer.parseInt(t)); } catch (RuntimeException e) { bad++; e.printStackTrace(System.out); } } default -> throw new IllegalArgumentException(s); }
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
    /** Looks at a block and presses the button for use. */
    static void use(int[] p) { g.player.first = g.opt.first = true; step(12); Play.look(p[0] + .5, p[1] + .5, p[2] + .5); step(2); Play.click(1); step(6); }
    /** By the landings of the first stairs when the way in one piece is too long for a search. */
    static boolean by(Dungeon d, int[] to, boolean down) { if (walk(to)) return true; List<int[]> s = new ArrayList<>(RealmTest.stairs(d)); if (!down) Collections.reverse(s); for (int[] q : s) walk(q); return walk(to); }

    /** A ruined town of each kind: found on foot, its pages read, its chest opened, kept through saving and loading. */
    static void ruin(int event) {
        Actor a = g.player.a; Ruin u = null; double best = 1e9; for (Ruin o : g.world.gen().ruinsNear(a.m.x(), a.m.z(), Integer.getInteger("far", 1500))) if (o.event == event && Math.hypot(o.x - a.m.x(), o.z - a.m.z()) < best) { u = o; best = Math.hypot(o.x - a.m.x(), o.z - a.m.z()); } if (u == null) { ok("a ruin of kind " + event, false); return; } String n = Ruin.EVENTS[event].toLowerCase().replace(' ', '_');
        System.out.println(u.name + ", " + Ruin.EVENTS[event] + ", seed " + g.seed + " at " + u.x + " " + u.y + " " + u.z + ", " + u.buildings + " buildings, " + u.rooms + " rooms"); g.time = .42; g.mobs.clear(); double[] side = {0, 1, 1, 0, 0, -1, -1, 0};
        double[] start = null; arrive(u.book[0] + .5, u.book[1] + .2, u.book[2] + 1.5); for (int t = 0; t < 90 && g.places.ruin == null; t++) step(4); ok("the game says where one is: " + RealmTest.place(g), g.places.ruin != null && g.places.ruin.x == u.x);
        for (int k = 0; k < 4; k++) { double x = u.x + side[k * 2] * 62, z = u.z + side[k * 2 + 1] * 62; double y = g.world.floor(x, 320, z); if (y < 0) continue; stand(x, y + 9, z); g.player.first = g.opt.first = true; a.m.vy(0); g.blind = true; for (int i = 0; i < 40; i++) { stand(x, y + 9, z); step(1); } g.blind = false; stand(x, y + 9, z); Play.look(u.x, u.y + 3, u.z); g.hud(false); step(2); g.R.screenshot(Path.of("shots", "realm_" + n + "_" + k + ".png")); g.hud(true); }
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
        int[] way = RealmTest.answer(d); boolean down = true; int done = 0; long t0 = System.nanoTime();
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
        boolean out = d.exit != null && by(d, d.exit, false); if (!out) out = by(d, d.door, false); ok("the way out is open" + (d.exit != null ? ", by the other hatch" : ""), out); System.out.printf("        played in %.0f s%n", (System.nanoTime() - t0) / 1e9);
        // rooms, for the eyes
        int k = 0; for (Dungeon.Hall h : d.halls) { if (k++ % 4 != 1) continue; double x = h.x() + (h.hx() - 1.4), z = h.z() + (h.hz() - 1.4); if (g.world.solidAt(x, h.y() + .5, z) || g.world.solidAt(x, h.y() + 1.6, z)) { x = h.x() + .5; z = h.z() + .5; } stand(x, h.y() + .1, z); g.blind = true; step(30); g.blind = false; Play.look(h.x() - h.hx() * .6, h.y() + 1, h.z() - h.hz() * .6); shot(n + "_room_" + h.name().replace(' ', '_')); }
    }
}
