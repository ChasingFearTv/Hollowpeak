package hp;

import engine.anim.*;
import engine.combat.Style;
import engine.gfx.Fx;
import java.util.*;

/**
 * The guardian who is bound to the hero by a card: a glowing, half transparent figure that rises in battle and acts by itself.
 * One stands by the hero at a time. Everyone of them was somebody once, see TALES.
 */
public final class Spirit {
    private static final int[] COLORS = {0xffffa05c, 0xffd0a8ff, 0xff8cf0a8, 0xffff8c4a, 0xffff8ab4, 0xff7cc4ff};
    /** What people say about them, for the hero's notes. */
    public static final EnumMap<Perk, String> TALES = new EnumMap<>(Map.of(
        Perk.STAG, "He was the oldest stag of a wood that burned in a single night. He stood between the fire and the herd until they had all crossed the river.",
        Perk.VEILED, "Sister Veil kept the lamp of a mountain hospice for forty winters. Nobody who slept under her roof was ever harmed.",
        Perk.MARROW, "Marrow never missed, and never forgave himself for the one shot he should not have fired. He is making up for it.",
        Perk.ANVIL, "Kolvar forged a hammer too heavy for any living hand. When raiders came to his town he lifted it once.",
        Perk.HANDS, "A hundred masons raised the first wall of the first town. What they built stands no more, but the hands remember working together.",
        Perk.QUIET_HOUR, "It is told that one hour was left over when the days were made. It has wandered since, looking for someone who needs it."));

    private final Game g; private final Perks p; private final Random rnd = new Random();
    private Actor body; private Perk kind; private double show, stay, wait, act = -1, gx, gy, gz, face, mist; private boolean struck; private Mob foe;
    private int hits; private double hitT; private final double[] run = new double[4]; private final ArrayList<double[]> arms = new ArrayList<>();
    Spirit(Game g, Perks p) { this.g = g; this.p = p; }

    static int color(Perk k) { return COLORS[k.ordinal() - Perk.STAG.ordinal()]; }
    /** Seconds until this one acts again. */ public double waits() { return Math.max(0, wait); }
    public boolean shown() { return show > .1; }
    public Actor body() { return body; }
    /** Shows itself for a moment. */ void greet() { stay = 4; }

    /** The bodies they remember having. */
    Actor make(Perk k) {
        Actor h = g.player.a; Actor b = new Actor(g, k == Perk.STAG ? Actor.Kind.DEER : k == Perk.MARROW ? Actor.Kind.BONELING : Actor.Kind.FOLK, h.m.x(), h.m.y(), h.m.z()); b.ghost = 2 + k.ordinal() - Perk.STAG.ordinal(); b.vis(0); Person w = new Person();
        switch (k) {
            case STAG -> b.scale(1.35);
            case MARROW -> { b.scale(1.12); b.size(1); b.hold(new Items.Tool(Items.Type.RIFLE, 2, 1, 0)); }
            case VEILED -> { b.model(g.cast.get("folk3")); w.hair = 6; w.hairColor = 0xe8e6ec; w.lashes = 2; b.wear = new String[]{"hood"}; b.scale(1.25); }
            case ANVIL -> { b.model(g.cast.get("folk0")); w.beard = 4; w.hair = 0; w.hairColor = 0xe8e6ec; w.brows = 14; b.scale(1.75); b.size(1.45); b.hold(new Items.Tool(Items.Type.HAMMER, 3, 2, 0)); }
            case HANDS -> { b.model(g.cast.get("folk2")); w.hair = 3; w.brows = 12; b.scale(1.45); b.size(1.2); }
            default -> { b.model(g.cast.get("folk4")); w.beard = 5; w.hair = 8; w.hairColor = 0xe8e6ec; b.wear = new String[]{"hood"}; b.scale(1.5); }
        }
        if (k != Perk.STAG && k != Perk.MARROW) { b.person = w; w.looks(b.looks); b.tintA = b.tintB = 0xe8ecf4; } if (b.f != null) { b.f.maxStamina = b.f.stamina = 1000; b.mask(b.mask() & 63); /* they fade out below the waist */ }
        return b;
    }

    void update(double dt) {
        Perk k = p.guardian; Actor h = g.player.a; if (k == null) return;
        if (k != kind || body == null) { kind = k; body = make(k); wait = 1; act = -1; hits = 0; arms.clear(); show = 0; stay = 4; rest(h); body.m.x(gx); body.m.y(gy); body.m.z(gz); }
        wait -= dt; stay -= dt; hitT -= dt; if (foe != null && foe.dead()) foe = null; boolean fight = g.fighting(); double want = act >= 0 || hits > 0 ? .78 : g.player.first ? 0 : fight ? .42 : stay > 0 ? .62 : 0; show += (want - show) * Math.min(1, dt * (act >= 0 ? 12 : 4)); for (int i = arms.size() - 1; i >= 0; i--) if ((arms.get(i)[3] += dt * 6) > 1) arms.remove(i);
        if (show < .015 && want == 0) return; Actor b = body; rest(h);
        switch (kind) { case ANVIL -> anvil(b, h, fight, dt); case MARROW -> marrow(b, h, fight); case STAG -> stag(b, h, fight, dt); case HANDS -> hands(b, h); case VEILED -> veil(b, dt); default -> { if (act >= 0 && (act += dt) > 3) act = -1; if (act >= 0) gy += .5; } }
        double q = 1 - Math.exp(-dt * (act >= 0 ? 16 : 6)), ox = b.m.x(), oy = b.m.y(), oz = b.m.z(); if (Math.abs(gx - ox) + Math.abs(gz - oz) + Math.abs(gy - oy) > 24) q = 1; if (kind != Perk.STAG || act < 0) { b.m.x(b.m.x() + (gx - ox) * q); b.m.y(b.m.y() + (gy - oy) * q); b.m.z(b.m.z() + (gz - oz) * q); b.m.vx(b.m.vz(0)); b.yaw(Actor.wrap(b.yaw() + Actor.wrap(face - b.yaw()) * Math.min(1, dt * 12))); }
        b.m.ground(true); b.m.vy(0); b.vis(show); if (b.f != null) b.f.stamina = 1000; b.hurt(0); b.animate(dt); int c = color(kind); g.light(b.m.x(), b.m.y() + b.m.h() * .7, b.m.z(), (c >> 16 & 255) / 255.0 * show * 1.3, (c >> 8 & 255) / 255.0 * show * 1.3, (c & 255) / 255.0 * show * 1.3, 7);
        mist += dt * show * (kind == Perk.STAG ? 40 : 26) * b.scale(); while (mist > 1) { mist--; double a = rnd.nextDouble() * 6.283, r = rnd.nextDouble() * .22 * b.scale(); g.fx.add(Fx.PUFF, b.m.x() + Math.sin(a) * r, b.m.y() + (kind == Perk.STAG ? rnd.nextDouble() * 1.2 : .62 + rnd.nextDouble() * .25) * b.scale(), b.m.z() + Math.cos(a) * r, b.m.vx() * .1, -.55, b.m.vz() * .1, .20 * b.scale(), .9, c & 0xffffff | 0x38000000, 2.2, -.25, 0); if (rnd.nextInt(5) == 0) g.fx.add(Fx.STAR, b.m.x() + Math.sin(a) * r * 2, b.m.y() + rnd.nextDouble() * b.scale() * 1.4, b.m.z() + Math.cos(a) * r * 2, 0, .3, 0, .07, 1, c, 4, 0, 1); }
    }
    /** The place at the hero's shoulder. */
    private void rest(Actor h) { double y = g.player.yaw, fx = Math.sin(y), fz = -Math.cos(y), rx = Math.cos(y), rz = Math.sin(y), s = -1.15 * Math.sqrt(body.scale()), k = -.55; gx = h.m.x() + fx * k + rx * s; gz = h.m.z() + fz * k + rz * s; gy = h.m.y() + .30 + .10 * Math.sin(g.clock * 1.7); if (kind == Perk.STAG) gy = Math.max(g.world.floor(gx, h.m.y() + 1.5, gz), h.m.y() - 1.2); face = Math.atan2(fx, fz); }
    private Mob enemy(double r) { Actor h = g.player.a; Mob best = null; for (Mob o : g.mobs) if (o.engaged() && o.dist(h) < r) { r = o.dist(h); best = o; } return best; }

    /** Kolvar: one blow of the hammer that nobody living could lift. */
    private void anvil(Actor b, Actor h, boolean fight, double dt) {
        if (act < 0) { if (wait <= 0 && fight && (foe = enemy(9)) != null) { act = 0; struck = false; b.f.press(2); g.sound.at("bigswing", b.m.x(), b.m.y() + 2, b.m.z(), .8, .5); } return; }
        act += dt; if (foe != null) { double dx = foe.m.x() - h.m.x(), dz = foe.m.z() - h.m.z(), l = Math.hypot(dx, dz) + 1e-6, r = 1.9 + foe.m.w(); gx = foe.m.x() - dx / l * r; gz = foe.m.z() - dz / l * r; gy = foe.m.y() + .1; face = Math.atan2(dx, dz); run[0] = foe.m.x(); run[1] = foe.m.y(); run[2] = foe.m.z(); }
        if (!struck && (act > .3 && b.f.live() || act > 1)) { struck = true; int n = p.n(Perk.ANVIL); p.shock(run[0], run[1] + .5, run[2], 3.4, 18 * n, 7, 4.5, null, color(kind)); g.fx.burst(Fx.SPARK, 34, run[0], run[1] + .2, run[2], .4, 6, .10, .7, 0xffffb060, 6, 8); g.fx.burst(Fx.PUFF, 10, run[0], run[1] + .1, run[2], 1, 2, .7, .9, 0x90b0a088, 0, 0); g.sound.at("smash", run[0], run[1], run[2], 1, .55); g.sound.at("clang", run[0], run[1], run[2], .8, .5); g.shake(.6); }
        if (act > 1.5) { act = -1; wait = 7; foe = null; }
    }
    /** Old Marrow: a careful shot at whoever attacks. */
    private void marrow(Actor b, Actor h, boolean fight) {
        b.f.aiming = false; if (!fight) return; Mob o = enemy(26); if (o == null) return; b.f.aiming = true; double[] e = o.mid(); double dx = e[0] - b.m.x(), dz = e[2] - b.m.z(), dy = e[1] - b.m.y() - 1.42 * b.scale(); face = Math.atan2(dx, dz); b.f.aimYaw = 0; b.f.aimPitch = Math.atan2(dy, Math.hypot(dx, dz)); if (wait > 0 || Math.abs(Actor.wrap(face - b.yaw())) > .25) return;
        double[] q = b.muzzle; double x = e[0] - q[0], y = e[1] - q[1], z = e[2] - q[2], l = Math.sqrt(x * x + y * y + z * z) + 1e-6; if (g.space.ray(q[0], q[1], q[2], x / l, y / l, z / l, l - o.m.w(), false) != null) { wait = .4; return; }
        wait = 1.7; b.f.shot(.05); p.line(q[0], q[1], q[2], e[0], e[1], e[2], color(kind), .035, .16); p.hurt(o, 5 * p.n(Perk.MARROW), x, z, 1.2, 0, 0); g.fx.add(Fx.STAR, q[0], q[1], q[2], 0, 0, 0, .34, .1, color(kind), 6, 0, 0); g.fx.burst(Fx.STAR, 8, e[0], e[1], e[2], .1, 2, .12, .4, color(kind), 5, 0); g.sound.at("shot_rifle", q[0], q[1], q[2], .45, 1.45);
    }
    /** The Ashen Stag: one long charge straight through everybody. */
    private void stag(Actor b, Actor h, boolean fight, double dt) {
        if (act < 0) { if (wait <= 0 && fight && (foe = enemy(14)) != null) { act = 0; double dx = foe.m.x() - b.m.x(), dz = foe.m.z() - b.m.z(), l = Math.hypot(dx, dz) + 1e-6; run[0] = dx / l; run[1] = dz / l; run[2] = l + 6; b.yaw(Math.atan2(dx, dz)); passed.clear(); g.sound.at("deer", b.m.x(), b.m.y() + 1.4, b.m.z(), 1, .6); g.sound.at("bigswing", b.m.x(), b.m.y() + 1, b.m.z(), .8, .7); } return; }
        act += dt; double v = 17; b.m.vx(run[0] * v); b.m.vz(run[1] * v); b.m.x(b.m.x() + b.m.vx() * dt); b.m.z(b.m.z() + b.m.vz() * dt); double y = g.world.floor(b.m.x(), b.m.y() + 2.2, b.m.z()); if (y > 0 && Math.abs(y - b.m.y()) < 3) b.m.y(b.m.y() + (y - b.m.y()) * Math.min(1, dt * 14)); run[2] -= v * dt;
        for (int i = 0; i < 3; i++) g.fx.add(Fx.SPARK, b.m.x() + rnd.nextGaussian() * .3, b.m.y() + rnd.nextDouble() * 1.3, b.m.z() + rnd.nextGaussian() * .3, -run[0] * 2, 1, -run[1] * 2, .11, .7, 0xffff9a50, 5, -1, 1);
        for (Mob o : new ArrayList<>(g.mobs)) if (o.fair() && g.hostile(h, o) && Math.hypot(o.m.x() - b.m.x(), o.m.z() - b.m.z()) < 1.3 + o.m.w() && Math.abs(o.m.y() - b.m.y()) < 2.4 && passed.add(o)) { p.hurt(o, 8 * p.n(Perk.STAG), run[0], run[1], 7, 3.5, 0); g.sound.at("thud", o.m.x(), o.m.y(), o.m.z(), .9, .8); }
        if (run[2] <= 0) { act = -1; wait = 6; g.fx.burst(Fx.PUFF, 14, b.m.x(), b.m.y() + .9, b.m.z(), .5, 1.6, .5, .9, 0x80ffb080, 3, -.4); show = 0; Actor q = g.player.a; b.m.x(q.m.x()); b.m.z(q.m.z()); }
    }
    private final Set<Mob> passed = new HashSet<>();
    /** The Hundred Hands: a hail of fists that follows the hero's own blow. */
    void follow(Mob o) { if (kind != Perk.HANDS || p.guardian != kind || o.dead()) return; foe = o; if (hits <= 0) hitT = .12; hits = 6; stay = Math.max(stay, 1.5); }
    private void hands(Actor b, Actor h) {
        if (hits <= 0 || foe == null) { hits = 0; return; } double dx = foe.m.x() - h.m.x(), dz = foe.m.z() - h.m.z(), l = Math.hypot(dx, dz) + 1e-6; face = Math.atan2(dx, dz); gx = h.m.x() + dx / l * .3 - dz / l * .8; gz = h.m.z() + dz / l * .3 + dx / l * .8; gy = h.m.y() + .35; if (b.f.attack == null) b.f.press(1); if (hitT > 0) return; hitT = .07; hits--;
        double x = foe.m.x() + rnd.nextGaussian() * foe.m.w() * .6, y = foe.m.y() + foe.m.h() * (.3 + rnd.nextDouble() * .6), z = foe.m.z() + rnd.nextGaussian() * foe.m.w() * .6; arms.add(new double[]{x, y, z, 0, dx / l, dz / l}); p.hurt(foe, p.n(Perk.HANDS), dx, dz, .5, 0, 0); g.fx.burst(Fx.STAR, 5, x, y, z, .05, 2.5, .13, .25, color(kind), 6, 0); g.sound.at("punch", x, y, z, .55, 1.2 + rnd.nextDouble() * .5);
    }
    /** Sister Veil: steps in front of a blow. */
    boolean shield(Actor.Blow b) {
        if (kind != Perk.VEILED || p.guardian != kind || wait > 0 || body == null || b.damage <= 0) return false; Actor h = g.player.a; wait = 15 - 3 * p.n(Perk.VEILED); act = 0; run[0] = -b.dx; run[1] = -b.dz; show = .9; body.m.x(h.m.x() - b.dx * .8); body.m.y(h.m.y() + .2); body.m.z(h.m.z() - b.dz * .8); body.yaw(Math.atan2(-b.dx, -b.dz)); if (body.f != null) body.f.play("cast", Style.CASTUP, Motion.UPPER, .8);
        double x = body.m.x() - b.dx * .5, y = h.m.y() + 1.2, z = body.m.z() - b.dz * .5; g.fx.burst(Fx.STAR, 30, x, y, z, .3, 3, .17, .6, color(kind), 6, 0); g.sound.at("parry", x, y, z, .9, .7); g.sound.at("spell_soft", x, y, z, .7, 1.4); g.hud.word("Sister Veil catches the blow"); if (b.by instanceof Mob o && !b.bullet) o.stagger(.8); return true;
    }
    private void veil(Actor b, double dt) { if (act < 0) return; act += dt; Actor h = g.player.a; gx = h.m.x() + run[0] * .9; gz = h.m.z() + run[1] * .9; gy = h.m.y() + .2; face = Math.atan2(run[0], run[1]); if (act > 1.3) act = -1; }
    /** The Quiet Hour: after a perfect dodge everything but the hero stands still. */
    void hush() { if (kind != Perk.QUIET_HOUR || p.guardian != kind || body == null) return; g.magic.still = Math.max(g.magic.still, 3); act = 0; Actor h = g.player.a; body.f.play("cast", Style.CASTUP, Motion.UPPER, .5); g.fx.add(Fx.RING, h.m.x(), h.m.y() + .2, h.m.z(), 0, 0, 0, 11, .8, color(kind), 3, 0, 0); g.fx.add(Fx.RING, h.m.x(), h.m.y() + 1.2, h.m.z(), 0, 0, 0, 7, 1.1, color(kind), 3, 0, 0); g.sound.ui("slowtime", .8, .7); }

    void draw() {
        if (body == null || p.guardian != kind || show < .015) return; body.draw(false);
        for (double[] a : arms) { double k = 1 - Math.pow(1 - Math.min(1, a[3] * 1.6), 3), back = (1 - k) * 1.3; double[] q = body.hand(0, body.model.scale * body.scale()); body.arm(a[0] - a[4] * back - q[0], a[1] - q[1], a[2] - a[5] * back - q[2], (float) Math.max(.2, 1 - (a[3] > .6 ? (1 - a[3]) * 2.2 : .85))); }
    }
}
