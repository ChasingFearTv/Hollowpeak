package hp;
import engine.core.Window;
import java.util.*;

/**
 * Small kindnesses: the hand is filled again from the bag, the right tool is picked by itself, chests nearby lend what they hold and take back
 * what belongs in them, running goes on by itself, and the screen grows quiet when nothing happens.
 */
final class Ease {
    private final Game g; Ease(Game g) { this.g = g; }
    static final double REACH = 10;

    // ------------------------------------------------------------ chests nearby
    /** The hero's own chests within reach: placed by hand, or already looked into. */
    List<Bag> chests() {
        ArrayList<Bag> l = new ArrayList<>(); engine.phys.Mover m = g.player.a.m; for (var e : g.chests.entrySet()) { int[] p = at(e.getKey()); if (Math.abs(p[0] + .5 - m.x()) > REACH || Math.abs(p[2] + .5 - m.z()) > REACH || Math.abs(p[1] - m.y()) > 5) continue; int v = g.world.get(p[0], p[1], p[2]); if ((v & 255) == Blocks.CHEST && (v & Blocks.PLACED) != 0) l.add(e.getValue()); } return l;
    }
    /** The place behind a key of Game.key. */ private int[] at(long k) { return Game.at(k); }
    /** Puts everything from the bag (not the bar) into the chests that already hold the same. Returns how many things went. */
    static int stow(Bag from, List<Bag> to) {
        int n = 0; for (int i = 9; i < from.s.length; i++) { Items.Stack q = from.s[i]; if (q == null || q.tool != null || q.wear != null) continue; for (Bag b : to) { if (q.n <= 0) break; boolean has = false; for (Items.Stack o : b.s) has |= o != null && o.same(q); if (!has) continue; int left = b.add(q); n += q.n - left; q.n = left; } if (q.n <= 0) from.s[i] = null; } if (n > 0) from.changes++; return n;
    }
    /** Everything from one into the other, as far as it fits. */
    static int all(Bag from, Bag to) { int n = 0; for (int i = 0; i < from.s.length; i++) { Items.Stack q = from.s[i]; if (q == null) continue; int left = to.add(q); n += q.n - left; q.n = left; if (left <= 0) from.s[i] = null; } from.changes++; return n; }

    // ------------------------------------------------------------ hands
    private int slot = -1, lent = -1, chosen = -1; private Items.Stack was; private double idle;
    /** Every moment of play: fills an emptied hand, and puts a borrowed tool back. */
    void update(double dt, boolean active) {
        Player p = g.player; Items.Stack h = p.held(); boolean dropped = active && Key.DROP.hit(g.win);
        if (g.opt.refill && active && !dropped && h == null && was != null && slot == p.slot) { for (int i = 9; i < 36; i++) { Items.Stack q = p.bag.s[i]; if (q == null || !(was.tool != null ? q.tool != null && q.tool.type == was.tool.type : q.same(was))) continue; p.bag.s[p.slot] = q; p.bag.s[i] = null; p.bag.changes++; h = q; g.sound.ui("pickup", .25, 1.3); break; } }
        was = h == null ? null : h.tool != null || h.wear != null ? h : h.copy(Math.max(1, h.n)); slot = p.slot;
        if (lent >= 0) { if (p.slot != chosen) lent = -1; else if (Key.ATTACK.held(g.win)) idle = 0; else if ((idle += dt) > .9) { p.slot = lent; lent = -1; slot = -1; } }
    }
    /** The best tool on the bar for a block, if it is clearly better than the one in the hand. */
    void tool(int id) {
        Player p = g.player; if (!g.opt.rightTool || g.creative || g.decor.on) return; double best = Player.time(p.tool(), id) * .72; int at = -1; for (int i = 0; i < 9; i++) { Items.Stack q = p.bag.s[i]; if (q == null || q.tool == null || !q.tool.type.digs()) continue; double t = Player.time(q.tool, id); if (!Player.yields(q.tool, id)) t *= 4; if (t < best) { best = t; at = i; } }
        if (at < 0 || at == p.slot) return; if (lent < 0) lent = p.slot; p.slot = chosen = at; slot = -1; idle = 0;
    }
    /** Running on by itself. */ boolean on; /** Is it walking by itself now? */ boolean onward(boolean active) { Window w = g.win; if (active && Key.ONWARD.hit(w)) { on = !on; g.toast(on ? "Walking on by itself" : "Stopped"); } if (on && (g.player.a.dead() || Key.BACK.held(w) || Key.FORWARD.hit(w) || g.player.a.seat != null)) on = false; return on && active; }

    // ------------------------------------------------------------ quiet
    private double calm; private int slotSeen = -1; private float hpSeen; /** How clearly hearts and bars are shown, 0 to 1. */ float shown = 1;
    void quiet(double dt) {
        Player p = g.player; engine.combat.Fighter f = p.a.f; boolean busy = !g.opt.quiet || g.creative || g.fighting() || p.a.hp() < p.a.max() - .5 || f.stamina < f.maxStamina - 1 || p.mana < p.maxMana() - 1 || p.slot != slotSeen || p.lock != null || g.build.on || g.menu.isOpen() || p.breath < 19.5 || p.tool() != null && p.tool().weapon.gun != null; slotSeen = p.slot;
        calm = busy ? 0 : calm + dt; float want = calm > 5 ? 0 : 1; shown += (want - shown) * (float) Math.min(1, dt * (want > shown ? 10 : 2.2)); if (Math.abs(want - shown) < .01) shown = want;
    }
}
