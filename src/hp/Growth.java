package hp;

import engine.anim.*;
import engine.gfx.Fx;
import java.io.*;

/** Experience and levels. Fights, finds, work and good deeds count; making peace is worth as much as winning a fight. */
public final class Growth {
    private final Game g;
    public int level = 1; public double xp; /** Level-ups whose choices are still open. */ public int open;
    /** The latest gain, for the display. */ public double gained, gainedT;
    private double burst = -1; private boolean asked = true;
    /** Enchantment Points, spent at the Enchanter. */ public double ep; /** The latest gain of them, for the display. */ public double epGained, epT;
    Growth(Game g) { this.g = g; }
    /** Everything the hero does brings Enchantment Points, also small things that teach nothing new. */
    public void deed(double v) { if (v <= 0 || g.state != Game.PLAY || g.creative) return; v*=.22; ep += v; epGained = epT > 0 ? epGained + v : v; epT = 2.6; }
    /** Pays for an enchantment. */ public boolean pay(int n) { if (g.creative) return true; if ((int) ep < n) return false; ep -= n; return true; }
    private double way, wx = Double.NaN, wz; /** A point for every hundred metres on one's own feet, wings or boat. */
    void walked(engine.phys.Mover m, double dt) { double d = Double.isNaN(wx) ? 0 : Math.hypot(m.x() - wx, m.z() - wz); wx = m.x(); wz = m.z(); if (d < 40 * dt + .5) way += d; if (way > 100) { way -= 100; deed(1); } }

    /** The highest level. */ public static final int MAX = 50;
    /** Experience needed to leave a level: every one takes longer than the one before, and the late ones much longer. */
    public static int need(int level) { double n = Math.min(level, MAX) - 1; return (int) Math.round(80 + 50 * n + 8 * n * n); }
    public boolean done() { return level >= MAX; }
    public double share() { return g.creative || done() ? 1 : Math.min(1, xp / need(level)); }

    // ------------------------------------------------------------ what is worth how much
    public static final double GOAL = 15, LAND = 20, TOWN = 25, PLACE = 25, PAGES = 20, SPELL = 25, FIRST = 4, TREE = 2;
    static double foe(Mob m) { double v = m.foe() ? m.kind.hp * .5 : m.kind == Actor.Kind.FOLK ? 0 : 2; return v * (1 + Math.max(0, m.might())) * (m.role() == Dungeon.BOSS ? 4 : m.role() == Dungeon.WARDEN ? 2 : 1); }
    /** The end of a dungeon, by sword or by peace. */ static double quiet(double might) { return 90 + might * 170; }
    static double ore(int id) { return switch (id) { case Blocks.COAL, Blocks.PESO_ORE -> 1; case Blocks.COPPER, Blocks.IRON, Blocks.AMBER -> 2; case Blocks.PESO_DEEP -> 3; case Blocks.GOLD, Blocks.RUBY, Blocks.SAPPHIRE, Blocks.LUMINITE, Blocks.FROSTSTEEL -> 5; case Blocks.DIAMOND, Blocks.MOONSILVER, Blocks.SKYSILVER, Blocks.NIGHTGLASS, Blocks.EMBERITE -> 8; case Blocks.STARMETAL -> 14; default -> 0; }; }
    static double work(Rarity r) { return new double[]{5, 9, 16, 28, 50}[r.ordinal()]; }

    // ------------------------------------------------------------ growing
    public void gain(double v) { gain(v,v); }
    // Large milestones award extra experience without inflating enchanting income.
    void milestone(double xp) { gain(xp,GOAL); }
    private void gain(double v,double credit) {
        if (v <= 0 || g.state != Game.PLAY || g.creative) return; deed(credit * .6); if (done()) return;
        v *= 1 + g.player.perks.of(Perk.Bonus.LEARN); xp += v; gained = gainedT > 0 ? gained + v : v; gainedT = 2.6;
        while (!done() && xp >= need(level)) { xp -= need(level); level++; open++; burst = 0; asked = false; } if (done()) xp = 0;
    }

    /** Something new was discovered. */ public void find(double v) { gain(v * (1 + g.player.perks.of(Perk.Bonus.FINDS))); }

    /** Stars burst out of the hero; the choice opens as soon as nobody is attacking. */
    void update(double dt) {
        gainedT -= dt; epT -= dt; Actor a = g.player.a;
        if (burst >= 0) {
            if (burst == 0) explode(a); burst += dt; double k = burst / 1.5;
            for (int i = 0; i < 3; i++) { double q = burst * 7 + i * 2.094, r = .75 - k * .35; g.fx.add(Fx.STAR, a.m.x() + Math.cos(q) * r, a.m.y() + k * 2.1, a.m.z() + Math.sin(q) * r, 0, .5, 0, .16, .8, COLORS[i], 6, -.3, 1); }
            g.light(a.m.x(), a.m.y() + 1.1, a.m.z(), 1.5 * (1 - k), 1.2 * (1 - k), .7 * (1 - k), 9); if (burst > 1.5) burst = -1; return;
        }
        if (!g.creative && open > 0 && !asked && g.opt.levelUps && calm()) { asked = true; g.menu.open(Menu.LEVEL, false); }
    }
    private static final int[] COLORS = {0xffffe08a, 0xffff9ec4, 0xff9ae4ff, 0xffc8ff9a, 0xffffffff};
    private boolean calm() { Actor a = g.player.a; return !g.fighting() && !g.menu.isOpen() && !a.dead() && (a.m.ground() || g.player.boat != null) && !g.build.on && !g.player.lockedFoe(); }
    private void explode(Actor a) {
        double x = a.m.x(), y = a.m.y() + 1.05, z = a.m.z();
        for (int c = 0; c < COLORS.length; c++) { g.fx.burst(Fx.STAR, 26, x, y, z, .25, 3.2 + c * .9, .20, 1.3, COLORS[c], 7, .9); g.fx.burst(Fx.SPARK, 14, x, y, z, .2, 5 + c, .05, .9, COLORS[c], 6, 3); }
        g.fx.add(Fx.RING, x, a.m.y() + .15, z, 0, 0, 0, 1.1, .6, 0xffffe8a0, 3, 0, 0); g.fx.upright("Level Up", x, y + .3, z, 1.9, 1.2, 0xffffe8a0, 5);
        a.act(Gesture.CHEER); a.feel(Face.Feel.JOY, 3); a.hp(a.max()); a.f.stamina = a.f.maxStamina; g.player.mana = g.player.maxMana();
        g.sound.ui("level", .8, 1); g.later(.8, () -> g.voices.remark("level")); g.slow(.45, .5); int more = Perks.places(level) - Perks.places(level - 1); g.hud.banner("Level " + level, more > 0 ? "You can carry " + more + " more cards" : done() ? "Nobody stands above you" : "You feel stronger");
    }

    /** One level-up is decided: one more HP (0), ten stamina (1) or magic power (2). Skills grow through cards. */
    void choose(int gauge) {
        if (g.creative) { if(!done()) level++; }
        else { if (open <= 0) return; open--; }
        Player p = g.player; p.grown[gauge]++; p.limits(); p.a.hp(p.a.max()); p.a.f.stamina = p.a.f.maxStamina; p.mana = p.maxMana();
    }

    void write(DataOutput o) throws IOException { o.writeInt(level); o.writeDouble(xp); o.writeInt(open); }
    void read(DataInput i) throws IOException { level = i.readInt(); xp = i.readDouble(); open = i.readInt(); }
}
