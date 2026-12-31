package hp;

import static org.lwjgl.glfw.GLFW.*;
import java.util.*;

/**
 * For developers only, and off unless the game starts with -Dhp.finder=true: F6 chooses a kind of place, F7 says where the nearest one is, F8 goes there.
 * The log keeps every answer with its lasting number, so that somebody else finds the same place.
 */
final class Finder {
    static final boolean ON = Boolean.getBoolean("hp.finder"); static final String[] KINDS = {"hamlet", "village", "town", "large_town", "ruin", "dungeon", "bunker"};
    private final Game g; private int kind = 1; Finder(Game g) { this.g = g; }
    /** One place: its lasting number, its name, a safe spot to arrive at and how far that is. */ public record Site(String id, String name, String about, double x, double y, double z, double far) { }
    void keys() {
        if (g.win.pressed(GLFW_KEY_F6)) { kind = (kind + 1) % KINDS.length; g.toast("Finder: " + KINDS[kind].replace('_', ' ')); } boolean go = g.win.pressed(GLFW_KEY_F8); if (!go && !g.win.pressed(GLFW_KEY_F7)) return;
        Actor a = g.player.a; Site s = nearest(g.world.gen(), KINDS[kind], a.m.x(), a.m.z()); if (s == null) { g.toast("No " + KINDS[kind].replace('_', ' ') + " within 6000 blocks"); return; }
        String at = Math.round(s.x) + " " + Math.round(s.y) + " " + Math.round(s.z); engine.core.Log.info("finder: " + KINDS[kind] + " " + s.id + " \"" + s.name + "\" (" + s.about + ") at " + at + ", " + Math.round(s.far) + " blocks away, seed " + g.seed + ", version " + Updates.installed()); g.toast(s.name + ", " + at + ", " + Math.round(s.far) + " blocks");
        if (go) { a.m.x(s.x); a.m.y(s.y + .1); a.m.z(s.z); a.m.vx(a.m.vy(a.m.vz(0))); a.m.fell(0); landing = 90; to = s; }
    }
    private int landing; private Site to;
    /** Holds the hero until the ground is there. */ void step() { if (landing <= 0) return; Actor a = g.player.a; if (!g.world.ready(to.x, to.z)) { a.m.x(to.x); a.m.y(to.y + .1); a.m.z(to.z); a.m.vx(a.m.vy(a.m.vz(0))); a.m.fell(0); return; } double y = g.world.floor(to.x, to.y + 3, to.z); if (landing == 90 && y > 0) a.m.y(y + .05); a.m.fell(0); landing--; }
    /** The nearest place of a kind, or null within 6000 blocks. */
    public static Site nearest(Gen q, String kind, double x, double z) {
        Site best = null; int size = Arrays.asList(KINDS).indexOf(kind);
        for (double r = 900; r <= 6000 && best == null; r = r < 6000 ? Math.min(6000, r * 1.9) : 6001) {
            if (size < 4) { int C = q.spacing(); for (int i = (int) Math.floor((x - r) / C); i <= Math.floor((x + r) / C); i++) for (int j = (int) Math.floor((z - r) / C); j <= Math.floor((z + r) / C); j++) { Town.Site s = q.site(i, j); if (s == null || s.size != size) continue; double d = Math.hypot(s.x - x, s.z - z); if (d < r && (best == null || d < best.far)) { Town t = q.townAt(s.x, s.z, 5); double[] p = t == null || t.spots.isEmpty() ? new double[]{s.x + .5, s.y, s.z + .5} : t.spots.get(0); best = new Site("settlement:" + i + ":" + j, s.name, s.about(), p[0], p[1], p[2], d); } } }
            else if (size == 4) for (Ruin u : q.ruinsNear(x, z, r)) { double d = Math.hypot(u.x - x, u.z - z); if (d < r && (best == null || d < best.far)) best = new Site("ruin:" + u.x + ":" + u.z, u.name, Ruin.EVENTS[u.event], u.start[0] + .5, u.start[1] + .2, u.start[2] + .5, d); }
            else for (Dungeon.Site s : q.deepNear(x, z, r)) { int n = s.type.ordinal(); if (size == 5 ? n < 12 || n > 14 : n < 15) continue; double d = Math.hypot(s.x - x, s.z - z); if (d >= r || best != null && d >= best.far) continue; Dungeon u = q.dungeon(s); if (u != null) best = new Site("deep:" + s.type.name().toLowerCase() + ":" + s.x + ":" + s.z, s.name, s.about(), u.door[0] + .5, u.door[1] + .2, u.door[2] + .5, d); }
        }
        return best;
    }
}
