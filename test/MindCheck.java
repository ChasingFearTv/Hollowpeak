package hp;
import engine.core.*;
import engine.gfx.*;
import java.io.*;
import java.nio.file.*;
import java.util.*;

/** Writes down what creatures do when nobody plays: every kind in a dozen set scenes, always with the same chances, so that two versions of the game can be compared number by number.
 * MindCheck record &lt;file&gt; [scenes...] plays and writes, MindCheck compare &lt;a&gt; &lt;b&gt; says where two of them part. Scenes play in one hidden window, one after the other. Needs --add-opens java.base/java.lang=ALL-UNNAMED and -XX:+UnlockExperimentalVMOptions -XX:hashCode=2, so that nothing is left to chance. */
public final class MindCheck {
    private static final String[] NAMES = {"x", "y", "z", "vx", "vy", "vz", "yaw", "hp", "target", "last", "cool", "wait", "flee", "goal", "tx", "tz", "fed", "stuck", "slumber", "stun", "role", "bits", "blow", "blow time", "frozen", "webbed", "burning", "poison", "bleeding"};
    private static final Actor.Kind[] TAME = {Actor.Kind.SHEEP, Actor.Kind.DEER, Actor.Kind.HEN, Actor.Kind.BOAR, Actor.Kind.COW, Actor.Kind.PIG, Actor.Kind.RABBIT, Actor.Kind.DONKEY, Actor.Kind.HORSE, Actor.Kind.CAMEL}, WILD = {Actor.Kind.WOLF, Actor.Kind.BEAR, Actor.Kind.CAT, Actor.Kind.GATOR};
    static final List<String> SCENES = List.of("grazers", "hunters", "swimmers", "raiders", "foes0", "foes1", "foes2", "foes3", "foes4", "folk", "town", "friends", "hurt", "things");
    private static Game g; private static Window w; private static double X, Z;
    private static void step(int n) { for (int i = 0; i < n; i++) { g.frame(1 / 30.); w.swap(); w.poll(); } } /** A frame in which no time goes by, for waiting: how long the land takes must not change anything. */ private static void still() { g.frame(0); w.swap(); w.poll(); }
    /** The hero stands there once the land is made. */
    private static void go(double x, double z) { Actor a = g.player.a; X = x; Z = z; g.blind = false; /* the land counts as made when it can be drawn */ long late = System.nanoTime() + 40_000_000_000L; do { a.m.x(x); a.m.z(z); a.m.y(200); a.m.vx(a.m.vy(a.m.vz(0))); still(); } while (!(g.world.ready(x, z) && g.world.settled()) && System.nanoTime() < late); g.blind = true; a.m.y(Math.max(g.world.floor(x, Blocks.H - 6, z), Blocks.SEA) + .1); a.m.vy(0); }
    private static Mob put(Actor.Kind k, double r, double turn) { double x = X + Math.sin(turn) * r, z = Z + Math.cos(turn) * r; Mob m = Mob.of(g, k, x, g.world.floor(x, Blocks.H - 6, z) + .05, z); g.mobs.add(m); return m; }
    private static void ring(double r, int each, Actor.Kind... l) { int n = l.length * each; for (int i = 0; i < n; i++) put(l[i % l.length], r + i % 3 * 3, i * 6.283 / n); }
    /** Water or land near the start that suits. */
    private static double[] near(boolean wet) { for (int r = 0; r < 400; r += 12) for (int i = 0; i < 16; i++) { double x = 0, z = 0; double[] s = g.world.main.findSpawn(); x = s[0] + Math.sin(i * .3927) * r; z = s[1] + Math.cos(i * .3927) * r; Gen.Col c = new Gen.Col(); boolean all = true; for (int k = 0; k < 5 && all; k++) { double h = g.world.main.column(x + (k == 1 ? 7 : k == 2 ? -7 : 0), z + (k == 3 ? 7 : k == 4 ? -7 : 0), c).h; all = wet ? h < Blocks.SEA - 2.5 : h > Blocks.SEA + 1.5 && h < 90; } if (all) return new double[]{x, z}; } return g.world.main.findSpawn(); }
    private static void scene(String s) {
        Actor.Kind[] foes = Arrays.stream(Actor.Kind.values()).filter(k -> k.foe() && !k.hunter()).toArray(Actor.Kind[]::new);
        switch (s) {
            case "grazers" -> { ring(9, 2, TAME); ring(17, 1, WILD); } case "hunters" -> { ring(6, 1, WILD); ring(14, 2, WILD); ring(20, 1, TAME); }
            case "swimmers" -> { ring(5, 1, TAME); ring(9, 1, WILD); ring(12, 1, Actor.Kind.GRUK, Actor.Kind.BONELING, Actor.Kind.GLOB, Actor.Kind.FOLK); }
            case "raiders" -> { ring(9, 3, Actor.Kind.GRUK, Actor.Kind.BONELING, Actor.Kind.GLOB); ring(16, 1, Actor.Kind.GOLEM, Actor.Kind.WOLF); for (Mob m : g.mobs) if (g.mobs.indexOf(m) % 4 == 0) m.march = new double[]{X, Z}; }
            case "folk" -> { ring(5, 6, Actor.Kind.FOLK); ring(18, 2, Actor.Kind.GRUK, Actor.Kind.WOLF); int i = 0; for (Mob m : g.mobs) if (m.kind == Actor.Kind.FOLK) { m.folk(i % 3 == 0 ? Job.GUARD : i % 3 == 1 ? Job.HEWER : Job.CHILD, 40 + i); i++; } }
            case "town" -> { }
            case "things" -> { ring(11, 1, WILD); int y = (int) Math.floor(g.world.floor(X + 5, Blocks.H - 6, Z + 5)); for (int i = 0; i < 3; i++) for (int k = 0; k < 3; k++) g.world.set((int) X + 4 + i, y, (int) Z + 4 + k, Blocks.LAVA, 0); }
            case "friends" -> { ring(5, 1, Actor.Kind.WOLF, Actor.Kind.BEAR, Actor.Kind.HORSE, Actor.Kind.GRUK); for (Mob m : List.copyOf(g.mobs)) g.pets.win(m); ring(16, 2, Actor.Kind.GRUK, Actor.Kind.BONELING); }
            case "hurt" -> { ring(7, 1, TAME); ring(10, 1, WILD); ring(13, 1, Actor.Kind.GRUK, Actor.Kind.BONELING, Actor.Kind.GOLEM, Actor.Kind.FOLK, Actor.Kind.GLOB); }
            default -> { int part = s.charAt(4) - '0'; for (int i = part; i < foes.length; i += 5) put(foes[i], 8 + i % 4 * 3, i * 2.4); }
        }
    }
    /** The hero holds up a weapon or a shield against all sorts of blows. What is left of the hero then. */
    private static double[] held(int f) {
        Actor a = g.player.a; Random c = new Random(f * 31L); Wear was = a.worn[Wear.Slot.SHIELD.ordinal()]; a.worn[Wear.Slot.SHIELD.ordinal()] = c.nextBoolean() ? new Wear(Wear.Slot.SHIELD, c.nextInt(3), Rarity.at(0), Wear.Boon.NONE) : null; a.f.shield = c.nextBoolean(); a.f.attack = null; a.f.guard = c.nextInt(5) > 0; a.f.guardTime = c.nextDouble() * .8; a.f.stamina = c.nextDouble() * 60; double vx = a.m.vx(), vy = a.m.vy(), vz = a.m.vz();
        Actor.Blow b = new Actor.Blow(); b.damage = c.nextDouble() * 9; b.push = c.nextDouble() * 8; b.lift = c.nextInt(3); double w = c.nextDouble() * 6.283; b.dx = StrictMath.sin(w); b.dz = StrictMath.cos(w); b.gem = c.nextInt(5); b.bullet = c.nextInt(4) == 0; b.magic = c.nextInt(5) == 0; a.take(b);
        double[] r = {-1, a.hp(), a.m.vx(), a.m.vy(), a.m.vz(), a.burning(), a.frozen(), a.f.stamina, b.push, b.lift, a.stun()}; a.worn[Wear.Slot.SHIELD.ordinal()] = was; a.f.guard = false; a.f.stamina = 100; a.hp(a.max()); a.dead(false); a.burning(0); a.frozen(0); a.stun(0); a.m.vx(vx); a.m.vy(vy); a.m.vz(vz); return r;
    }
    /** Trouble that comes at set times. */
    private static void event(String s, int f) {
        Player p = g.player; if (f % 200 == 60) w.fake(org.lwjgl.glfw.GLFW.GLFW_KEY_W, true); if (f % 200 == 100) { w.fake(org.lwjgl.glfw.GLFW.GLFW_KEY_W, false); p.yaw += 1.9; }
        if (s.equals("hurt") && f % 25 == 5) { int i = 0; for (Mob m : List.copyOf(g.mobs)) if (!m.dead() && i++ % 4 == f / 25 % 4) { Actor.Blow b = new Actor.Blow(); b.by = f % 50 == 5 ? p.a : null; b.damage = m.max() * .3; b.dx = Math.sin(f); b.dz = Math.cos(f); b.gem = f / 25 % 7; b.heavy = f % 3 == 0; b.magic = b.gem > 4; m.take(b); } }
        if (s.equals("hunters") && f == 300) g.drop(new Items.Stack(Meat.MEAT0, 4), X + 3, p.a.m.y() + 1, Z, 0, 0, 0); if (s.equals("hunters") && f == 420) g.drop(new Items.Stack(Items.DROWSE, 3), X - 4, p.a.m.y() + 1, Z, 0, 0, 0);
        if (s.equals("things") && f % 60 == 10) { int[] ids = {Items.DROWSE, Items.SHROOM, Items.PESO, Items.HONEY, Items.FISH, Meat.MEAT0}; Random c = new Random(f); for (int i = 0; i < 24; i++) { boolean fire = i % 8 == 0; g.drop(i % 11 == 5 ? new Items.Stack(new Items.Tool(Items.Type.SWORD, 1, 0, 0)) : new Items.Stack(ids[c.nextInt(ids.length)], 1 + c.nextInt(30)), fire ? X + 5.5 : p.a.m.x() + c.nextGaussian() * 6, p.a.m.y() + 2 + c.nextDouble() * 4, fire ? Z + 5.5 : p.a.m.z() + c.nextGaussian() * 6, c.nextGaussian() * 3, c.nextDouble() * 4, c.nextGaussian() * 3); } if (f > 700) g.drops.getFirst().age(419.5); }
        if (s.equals("town") && f == 250) { double x = p.a.m.x(), z = p.a.m.z(); X = x; Z = z; ring(12, 2, Actor.Kind.GRUK, Actor.Kind.WOLF); }
    }
    private static double[] state(Mob m) {
        int bits = (m.dead() ? 1 : 0) | (m.m.ground() ? 2 : 0) | (m.m.wall() ? 4 : 0) | (m.routed() ? 8 : 0) | (m.crossing() ? 16 : 0) | (m.left() ? 32 : 0) | (m.outlaw() ? 64 : 0) | (m.swim.in() ? 128 : 0); double blow = m.q != null ? m.q.kind : m.f != null && m.f.act() != null ? m.f.act().hashCode() * 0 + 1 : m.f != null && m.f.attack != null ? 2 : 0;
        return new double[]{m.m.x(), m.m.y(), m.m.z(), m.m.vx(), m.m.vy(), m.m.vz(), m.yaw(), m.hp(), who(m.target()), who(m.last()), m.cool(), m.pause(), m.flee(), m.goal(), m.tx(), m.tz(), m.fed(), m.stuck(), m.slumber(), m.stun(), m.role(), bits, blow, m.q != null ? m.q.attack : m.f != null ? m.f.time : 0, m.frozen(), m.webbed(), m.burning(), m.poison(), m.bleeding()};
    }
    private static int who(Actor a) { return a == null ? -1 : a == g.player.a ? 0 : a instanceof Mob m && g.mobs.contains(m) ? g.mobs.indexOf(m) + 1 : -2; }
    private static void record(Path to, List<String> scenes) throws Exception {
        Path home = to.toAbsolutePath().resolveSibling(to.getFileName() + "-home"); Files.createDirectories(home); System.setProperty("hp.script", "true"); w = new Window("minds", 320, 200, false, true, false); w.vsync(false); Quality q = new Quality(); q.preset(0); q.rt(0); q.dynamic = false; g = new Game(w, q, home, false); g.opt.difficulty = 2;
        g.open("minds" + System.nanoTime() % 100000, 1337, Lands.WILD, false, false); long late = System.nanoTime() + 60_000_000_000L; while (g.state != Game.PLAY && System.nanoTime() < late) still(); if (g.state != Game.PLAY) throw new IllegalStateException("the world did not open"); g.blind = true; step(80);
        var seeded = Perks.class.getDeclaredField("rnd"); seeded.setAccessible(true); var dice = Class.forName("java.lang.Math$RandomNumberGeneratorHolder").getDeclaredField("randomNumberGenerator"); dice.setAccessible(true); var speech = Voices.class.getDeclaredField("rnd"); speech.setAccessible(true); var book = Voices.class.getDeclaredMethod("book", String.class); book.setAccessible(true); for (String v : new String[]{"w1", "w2", "w3", "m1", "m2", "m3", "g1", "l1", "l2", "h1", "h2", "h3", "h4"}) for (int i = 0; i < 400 && book.invoke(g.voices, v) == null; i++) Thread.sleep(25); var clock = Game.class.getDeclaredField("spawnT"); clock.setAccessible(true); long ms = 0, all = 0; try (DataOutputStream o = new DataOutputStream(new BufferedOutputStream(Files.newOutputStream(to)))) {
            for (String s : scenes) {
                double[] at = near(s.equals("swimmers") || s.equals("things")); if (s.equals("town")) { Town t = null; for (int r = 0; r < 60 && t == null; r++) for (int i = 0; i < 24 && t == null; i++) t = g.world.main.townAt(at[0] + Math.sin(i * .2618) * r * 40, at[1] + Math.cos(i * .2618) * r * 40, 20); if (t != null) at = new double[]{t.site.x, t.site.z}; }
                go(at[0], at[1]); g.mobs.clear(); g.drops.clear(); g.pets.clear(); ((Random) seeded.get(g.player.perks)).setSeed(5); g.rnd.setSeed(s.hashCode()); ((Random) dice.get(null)).setSeed(3); g.voices.clear(); ((Random) speech.get(g.voices)).setSeed(4); g.player.a.rnd.setSeed(9); g.time = .42; clock.setDouble(g, .2); Actor a = g.player.a; a.m.x(X); a.m.z(Z); a.m.y(Math.max(g.world.floor(X, Blocks.H - 6, Z), Blocks.SEA) + .1); a.m.vx(a.m.vy(a.m.vz(0))); g.player.yaw = 0; scene(s); int most = 0;
                int things = 0; for (int f = 0; f < 900; f++) { event(s, f); a.hp(a.max()); a.dead(false); long n = System.nanoTime(); step(1); ms += System.nanoTime() - n; all++; o.writeUTF(s); o.writeInt(f); o.writeInt(g.mobs.size()); most = Math.max(most, g.mobs.size()); for (Mob m : g.mobs) { o.writeInt(m.kind.ordinal()); for (double v : state(m)) o.writeDouble(v); } boolean holds = s.equals("hurt"); if (holds) { o.writeInt(g.drops.size() + 1); for (double v : held(f)) o.writeDouble(v); } else o.writeInt(g.drops.size()); for (Game.Drop d : g.drops) for (double v : new double[]{d.s.id, d.s.n, d.x(), d.y(), d.z(), d.vx(), d.vy(), d.vz(), d.age(), d.lift(), d.rest() ? 1 : 0}) o.writeDouble(v); things = Math.max(things, g.drops.size()); }
                w.fake(org.lwjgl.glfw.GLFW.GLFW_KEY_W, false); System.out.println(s + ": at most " + most + " creatures, " + g.mobs.stream().filter(m -> !m.dead()).count() + " alive at the end, at most " + things + " things, " + g.drops.size() + " at the end");
            } }
        System.out.printf("%d frames, %.2f ms each, %d errors%n", all, ms / 1e6 / all, Log.errors); Runtime.getRuntime().halt(Log.errors > 0 ? 1 : 0);
    }
    private static boolean compare(Path a, Path b, double near) throws IOException {
        long n = 0, same = 0; String broken = ""; int bad = 0; double worst = 0; try (DataInputStream i = new DataInputStream(new BufferedInputStream(Files.newInputStream(a))); DataInputStream k = new DataInputStream(new BufferedInputStream(Files.newInputStream(b)))) {
            while (true) {
                String s; try { s = i.readUTF(); } catch (EOFException e) { break; } String t = k.readUTF(); int f = i.readInt(), fk = k.readInt(), c = i.readInt(), ck = k.readInt(); if (!s.equals(t) || f != fk) throw new IOException("not the same scenes"); String first = c != ck ? c + " and " + ck + " creatures" : null;
                double[][] p = new double[c][NAMES.length + 1], q = new double[ck][NAMES.length + 1]; for (double[] v : p) { v[0] = i.readInt(); for (int j = 1; j < v.length; j++) v[j] = i.readDouble(); } for (double[] v : q) { v[0] = k.readInt(); for (int j = 1; j < v.length; j++) v[j] = k.readDouble(); }
                if (first == null) for (int m = 0; m < c && first == null; m++) for (int j = 0; j < p[m].length; j++) { n++; double d = Math.abs(p[m][j] - q[m][j]); if (Double.compare(p[m][j], q[m][j]) == 0 || d <= near) { same++; if (d > worst) worst = d; } else { first = "number " + m + ", " + Actor.Kind.values()[(int) p[m][0]] + ", " + (j == 0 ? "kind" : NAMES[j - 1]) + ": " + p[m][j] + " and " + q[m][j]; break; } }
                int d = i.readInt(), dk = k.readInt(); double[] u = new double[d * 11], v = new double[dk * 11]; for (int j = 0; j < u.length; j++) u[j] = i.readDouble(); for (int j = 0; j < v.length; j++) v[j] = k.readDouble(); if (first == null && d != dk) first = d + " and " + dk + " things";
                if (first == null) for (int j = 0; j < u.length; j++) { n++; if (Double.compare(u[j], v[j]) == 0 || Math.abs(u[j] - v[j]) <= near) same++; else { first = "thing " + j / 11 + ", number " + j % 11 + ": " + u[j] + " and " + v[j]; break; } }
                if (first != null && !s.equals(broken)) { broken = s; bad++; System.out.println("DIFFERENT " + s + " from frame " + f + ": " + first); }
            } }
        System.out.println(n + " numbers, " + (n - same) + " different in " + bad + " scenes, at most " + worst + " apart otherwise"); return bad == 0;
    }
    public static void main(String[] a) throws Exception { if (a[0].equals("compare")) System.exit(compare(Path.of(a[1]), Path.of(a[2]), a.length > 3 ? Double.parseDouble(a[3]) : 0) ? 0 : 1); else record(Path.of(a[1]), a.length > 2 ? Arrays.asList(a).subList(2, a.length) : SCENES); }
}
