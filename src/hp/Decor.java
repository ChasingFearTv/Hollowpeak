package hp;

import static hp.Blocks.*;
import static org.lwjgl.glfw.GLFW.*;

import engine.core.*;
import engine.gfx.*;
import engine.anim.*;
import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.zip.*;

/**
 * Things put somewhere to be looked at: a sword above the fireplace, a helmet on the shelf, a pie on the table. Any item can be
 * placed on the floor, on walls, ceilings and furniture, turned, tipped and resized. What holds it must stay: when the block
 * behind it goes, it falls down as an item. P starts and ends placing, a right click takes something back.
 */
public final class Decor {
    /** How something is placed. */ static final int UPRIGHT = 0, FLAT = 1, OVER = 2; static final String[] POSES = {"upright", "flat", "upside down"}; static final double[] SIZES = {.5, .75, 1, 1.25, 1.5, 2, 2.5, 3}; private static final int MOST = 6000;
    static final class Thing {
        Items.Stack s; double x, y, z, yaw, nx, ny, nz; int pose, size = 2, ax, ay, az; /** Of the look, once it is known. */ double[] q; double cx, cy, cz; Gear.Look l; /** Half its extent in its own directions. */ double hx, hy, hz;
        double scale(Gear.Look k) { return natural(s, k) * SIZES[size]; }
        /** Works out the turn and the middle from where it touches. */
        boolean settle(Gear g) {
            Gear.Look k = g.of(s); if (k == null || k.size <= 0) return false; if (k == l && q != null) return true; l = k; double[][] f = axes(s); double[] n = {nx, ny, nz}; boolean wall = Math.abs(ny) < .5; double[] t; double sy = Math.sin(yaw), cy = Math.cos(yaw);
            if (wall) { double rx = nz, rz = -nx; t = new double[]{rx * sy, cy, rz * sy}; } else t = new double[]{sy, 0, cy};
            double[] up, front; if (wall) { front = n; up = pose == OVER ? new double[]{-t[0], -t[1], -t[2]} : pose == FLAT ? new double[]{n[1] * t[2] - n[2] * t[1], n[2] * t[0] - n[0] * t[2], n[0] * t[1] - n[1] * t[0]} : t; }
            else if (pose == FLAT) { front = n; up = t; } else { double w = pose == OVER ? -1 : 1; up = new double[]{0, w, 0}; front = t; }
            /* first the turn that takes x to the front and z up, then the thing's own front and top to x and z */ double[] world = Q.frame(front, up), own = Q.frame(f[0], f[1]); q = Q.mul(world, Q.inv(own)); double m = scale(l) / l.size; hx = l.dx / 2 * m; hy = l.dy / 2 * m; hz = l.dz / 2 * m; double out = 0; double[][] e = {Q.rot(q, 1, 0, 0), Q.rot(q, 0, 1, 0), Q.rot(q, 0, 0, 1)}; double[] h = {hx, hy, hz}; for (int i = 0; i < 3; i++) out += Math.abs(e[i][0] * n[0] + e[i][1] * n[1] + e[i][2] * n[2]) * h[i];
            /* blades that stand on their tip go into the ground a little */ double sink = s.tool != null && pose != FLAT && ny > .5 ? Math.min(.10, out * .16) : .002; cx = x + nx * (out - sink); cy_(y + ny * (out - sink)); cz = z + nz * (out - sink); return true;
        }
        private void cy_(double v) { cy = v; }
        /** Where a ray meets its box, or -1. */
        double ray(double ox, double oy, double oz, double dx, double dy, double dz) { if (q == null) return -1; double[] i = Q.inv(q), o = Q.rot(i, ox - cx, oy - cy, oz - cz), d = Q.rot(i, dx, dy, dz), h = {Math.max(hx, .05), Math.max(hy, .05), Math.max(hz, .05)}; double a = 0, b = 99; for (int k = 0; k < 3; k++) { if (Math.abs(d[k]) < 1e-9) { if (Math.abs(o[k]) > h[k]) return -1; continue; } double u = (-h[k] - o[k]) / d[k], v = (h[k] - o[k]) / d[k]; a = Math.max(a, Math.min(u, v)); b = Math.min(b, Math.max(u, v)); } return a > b ? -1 : a; }
    }
    /** The front and the top of a thing in its own directions. */
    private static double[][] axes(Items.Stack s) { return s.tool != null ? new double[][]{{1, 0, 0}, {0, 0, -1}} : s.wear != null && s.wear.slot == Wear.Slot.SHIELD ? new double[][]{{1, 0, 0}, {0, 0, 1}} : new double[][]{{0, 0, 1}, {0, 1, 0}}; }
    /** How long its longest side is when nobody changes it: weapons, clothes and furniture as they are, blocks small, everything else as it lies in a hand. */
    static double natural(Items.Stack s, Gear.Look l) { return s.tool != null || s.wear != null || s.id == Items.BOAT ? l.size : Blocks.block(s.id) ? KIND[s.id] == K_CUBE || KIND[s.id] == K_SMOOTH || KIND[s.id] == K_TRUNK ? .35 : Math.min(1, l.size) * .6 : s.id == Items.GLIDER ? l.size : .34; }

    private final Game g; final ArrayList<Thing> all = new ArrayList<>(); /** What the hero is about to put down, and whether it fits there. */ private Thing ghost; private boolean fits; boolean on; private int pose, size = 2, next; private double yaw; private Items.Stack last;
    /** The thing under the crosshair. */ public Thing facing;
    Decor(Game g) { this.g = g; }
    void clear() { all.clear(); ghost = null; facing = null; on = false; }

    // ------------------------------------------------------------ putting down and taking
    void toggle() { Items.Stack h = g.player.held(); if (!on && h == null) { g.toast("Hold what you want to place"); return; } on = !on; ghost = null; last = null; g.sound.ui("open", .5, on ? 1.1 : .9); }
    /** Input while something is being placed; true when the hands have nothing else to do. */
    boolean control(boolean active) {
        if (!on) return false; Window w = g.win; Items.Stack h = g.player.held(); if (h == null || g.player.a.dead() || g.build.on || g.player.boat != null) { on = false; ghost = null; return false; }
        if (h != last) { if (last == null || last.id != h.id || h.tool != null || h.wear != null) { pose = h.tool != null || h.wear != null && h.wear.slot == Wear.Slot.SHIELD ? FLAT : UPRIGHT; yaw = 0; size = 2; } last = h; }
        if (active) { int wh = Key.ZOOM.held(w) ? 0 : (int) Math.signum(Key.turn(w)); if (wh != 0) { if (Key.EXTRA.held(w)) size = Math.max(0, Math.min(SIZES.length - 1, size + wh)); else yaw = Actor.wrap(yaw + wh * Math.PI / 12); g.sound.ui("click", .25, 1.2); } if (Key.SHAPE.hit(w)) { pose = (pose + 1) % 3; g.sound.ui("click", .4, 1.1); } }
        aim(h); g.player.prompt = ghost == null ? "Look at a floor, a wall or a table" : "[Attack]: put it here   [Wheel]: turn   [Extra] + [wheel]: size " + (int) (SIZES[size] * 100) + "%   [Shape]: " + POSES[pose] + "   [Lineup]: line up   [Decor]: done";
        if (active && (Key.ATTACK.hit(w) || Key.USE.hit(w)) && ghost != null) { if (!fits) g.toast("There is no room for it here"); else { Thing t = ghost; ghost = null; t.s = h.copy(1); all.add(t); if (!g.creative) { if (--h.n <= 0) g.player.bag.s[g.player.slot] = null; g.player.bag.changes++; } g.sound.at("place", t.x, t.y, t.z, .7, 1.3); g.fx.burst(Fx.PUFF, 5, t.x, t.y, t.z, .12, .5, .12, .35, 0x70e0d4c0, 0, 0); g.goal("decor"); if (h.n <= 0) on = false; } }
        return true;
    }
    private void aim(Items.Stack h) {
        ghost = null; Space.Ray r = g.player.look; if (r == null || (r.v & 255) != 0 && KIND[r.v & 255] == K_PLANT) return; Thing t = new Thing(); t.s = h; t.pose = pose; t.size = size; double l = Math.sqrt(r.n[0] * r.n[0] + r.n[1] * r.n[1] + r.n[2] * r.n[2]); if (l < 1e-6) return; t.nx = r.n[0] / l; t.ny = r.n[1] / l; t.nz = r.n[2] / l; if (Math.abs(t.ny) < .5) { double k = Math.hypot(t.nx, t.nz); t.nx /= k; t.nz /= k; t.ny = 0; } t.x = r.px; t.y = r.py; t.z = r.pz; t.ax = r.x; t.ay = r.y; t.az = r.z;
        if (Key.LINEUP.held(g.win)) { if (Math.abs(t.nx) < .5) t.x = Math.round(t.x * 4) / 4.0; if (Math.abs(t.ny) < .5) t.y = Math.round(t.y * 4) / 4.0; if (Math.abs(t.nz) < .5) t.z = Math.round(t.z * 4) / 4.0; }
        /* on the floor its front looks at whoever puts it there, on a wall it hangs straight */ double face = Math.round(Math.atan2(-Math.sin(g.player.yaw), Math.cos(g.player.yaw)) / (Math.PI / 12)) * (Math.PI / 12); t.yaw = Math.abs(t.ny) < .5 ? yaw : face + yaw; if (!t.settle(g.gear)) return; ghost = t; fits = room(t) && (g.creative || all.size() < MOST);
    }
    /** Nothing solid where its middle is. */ private boolean room(Thing t) { return !solidAt(t.cx, t.cy, t.cz); }
    private boolean solidAt(double x, double y, double z) { return g.world.solidAt(x, y, z); }
    /** The thing somebody looks at, nearer than max. */
    Thing at(double ox, double oy, double oz, double dx, double dy, double dz, double max) { Thing best = null; for (Thing t : all) { double x = t.x - ox, y = t.y - oy, z = t.z - oz; if (x * x + y * y + z * z > 90) continue; double d = t.ray(ox, oy, oz, dx, dy, dz); if (d >= 0 && d < max) { max = d; best = t; } } return best; }
    void take(Thing t) { all.remove(t); facing = null; if (!g.creative && g.player.bag.add(t.s) > 0) g.drop(t.s, t.cx, t.cy, t.cz, 0, 1, 0); g.sound.ui("pickup", .6, 1); g.fx.burst(Fx.SPARK, 5, t.cx, t.cy, t.cz, .1, .6, .04, .4, 0xffffe8b0, 1.5, 0); }

    // ------------------------------------------------------------ every frame
    /** Looks after a few things at a time: whatever lost its hold falls down. */
    void update() { for (int k = Math.min(all.size(), 24); k > 0 && !all.isEmpty(); k--) { next = (next + 1) % all.size(); Thing t = all.get(next); if (!g.world.ready(t.x, t.z)) continue; if (g.world.solidAt(t.x - t.nx * .015, t.y - t.ny * .015, t.z - t.nz * .015) && !(t.q != null && solidAt(t.cx, t.cy, t.cz))) continue; all.remove(next); if (t == facing) facing = null; g.drop(t.s, t.x + t.nx * .3, t.y + Math.max(0, t.ny) * .3 + .05, t.z + t.nz * .3, t.nx * .5, .6, t.nz * .5); g.sound.at("cloth", t.x, t.y, t.z, .5, 1); } }
    void draw(double clock) {
        Camera c = g.cam; double fx = c.fx(), fy = c.fy(), fz = c.fz(); int lights = 0; for (Thing t : all) { double x = t.x - c.x, y = t.y - c.y, z = t.z - c.z, d = x * x + y * y + z * z; if (d > 110 * 110) continue; if (!t.settle(g.gear)) continue; double size = t.scale(t.l), far = 26 + size * 60; if (d > far * far || x * fx + y * fy + z * fz < -size - 3) continue; one(t, 0, t == facing ? .16f : 0); if (lights < 14 && d < 45 * 45 && Blocks.block(t.s.id)) { int e = Math.max(EMW[t.s.id], EMC[t.s.id]); if (e > 5) { lights++; boolean w = EMW[t.s.id] >= EMC[t.s.id]; double p = e / 15.0 * 1.1; g.light(t.cx + t.nx * .1, t.cy + t.ny * .1, t.cz + t.nz * .1, w ? p : p * .45, w ? p * .66 : p * .92, w ? p * .33 : p, 4 + e * .4); } } }
        if (on && ghost != null) one(ghost, fits ? 0 : .6f, (float) (.30 + .12 * Math.sin(clock * 5)));
    }
    private void one(Thing t, float hurt, float glow) {
        Camera c = g.cam; double k = t.scale(t.l); if (t.s.tool != null && t.s.tool.type == Items.Type.FLAIL) { flail(t, k / t.l.size, hurt, glow); return; } g.gear.draw(t.l, t.cx - c.x, t.cy - c.y, t.cz - c.z, t.q, k, hurt, -1, glow); if (t.l.pair) { double[] o = Q.rot(t.q, 0, .16 * k, 0); g.gear.draw(t.l, t.cx + o[0] - c.x, t.cy + o[1] - c.y, t.cz + o[2] - c.z, Q.mul(t.q, Q.axis(1, 0, 0, .35)), k, hurt, -1, glow); }
    }
    /** The ball of a flail lies beside its handle, with the chain between them. */
    private void flail(Thing t, double k, float hurt, float glow) {
        Camera c = g.cam; Gear.Look l = t.l; g.gear.draw(l, t.cx - c.x, t.cy - c.y, t.cz - c.z, t.q, k * l.size, hurt, -1, glow); double[] a = Q.rot(t.q, -l.cx * k, -l.cy * k, (l.ringZ - l.cz) * k); Gear.Look b = g.gear.ball(t.s.tool), n = g.gear.link(); if (b == null || n == null) return; double[] e; if (t.pose == FLAT && Math.abs(t.ny) > .5) e = Q.rot(t.q, 0, -.34 * k, -.12 * k); else e = new double[]{0, -.36 * k, 0};
        for (int i = 1; i < 7; i++) { double u = i / 7.0; g.gear.draw(n, t.cx + a[0] + e[0] * u - c.x, t.cy + a[1] + e[1] * u - c.y, t.cz + a[2] + e[2] * u - c.z, Q.mul(Q.between(0, 0, 1, e[0], e[1], e[2]), Q.axis(0, 0, 1, i * Math.PI / 2)), n.size * k, hurt, -1, glow); } g.gear.draw(b, t.cx + a[0] + e[0] - c.x, t.cy + a[1] + e[1] - c.y, t.cz + a[2] + e[2] - c.z, t.q, b.size * k, hurt, -1, glow);
    }

    // ------------------------------------------------------------ saving, in a file of its own so that older worlds stay readable
    void save(Path dir) throws IOException { Path t = dir.resolve("decor.tmp"); try (DataOutputStream o = new DataOutputStream(new BufferedOutputStream(new GZIPOutputStream(Files.newOutputStream(t))))) { o.writeInt(0x48504431); o.writeInt(all.size()); for (Thing i : all) { Bag.write(o, i.s); for (double v : new double[]{i.x, i.y, i.z, i.yaw, i.nx, i.ny, i.nz}) o.writeDouble(v); o.writeByte(i.pose); o.writeByte(i.size); o.writeInt(i.ax); o.writeInt(i.ay); o.writeInt(i.az); } } Files.move(t, dir.resolve("decor.dat"), StandardCopyOption.REPLACE_EXISTING, StandardCopyOption.ATOMIC_MOVE); }
    void load(Path dir) { all.clear(); Path f = dir.resolve("decor.dat"); if (!Files.isRegularFile(f)) return; try (DataInputStream i = new DataInputStream(new BufferedInputStream(new GZIPInputStream(Files.newInputStream(f))))) { if (i.readInt() != 0x48504431) throw new IOException("not a list of decorations"); for (int n = i.readInt(); n > 0; n--) { Thing t = new Thing(); t.s = Bag.read(i); t.x = i.readDouble(); t.y = i.readDouble(); t.z = i.readDouble(); t.yaw = i.readDouble(); t.nx = i.readDouble(); t.ny = i.readDouble(); t.nz = i.readDouble(); t.pose = i.readByte(); t.size = Math.max(0, Math.min(SIZES.length - 1, i.readByte())); t.ax = i.readInt(); t.ay = i.readInt(); t.az = i.readInt(); if (t.s != null) all.add(t); } } catch (IOException e) { Log.error("could not read the decorations", e); } }
}
