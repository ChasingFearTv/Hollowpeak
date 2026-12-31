package hp;

import engine.gfx.Fx;
import java.util.*;

/** An animal that came with a card. It follows the hero, helps in its own way, and never turns on anyone friendly. */
public final class Pet extends Mob {
    public final Perk card; private int copies, level; double job, lost, hx2, hz2, strollT; private final ArrayList<Game.Drop> load = new ArrayList<>(); private Game.Drop wanted;

    private static Kind body(Perk p) { return switch (p) { case GLOBLING -> Kind.GLOB; case HEN -> Kind.HEN; case WOLF -> Kind.WOLF; case TUSKER -> Kind.BOAR; case FAWN -> Kind.DEER; default -> Kind.GOLEM; }; }
    private static double small(Perk p) { return switch (p) { case GLOBLING -> 1.05; case HEN -> 1.45; case WOLF -> 1.12; case TUSKER -> 1.05; case FAWN -> .88; default -> .56; }; }

    Pet(Game g, Perk card, int copies) {
        super(g, body(card), g.player.a.m.x(), g.player.a.m.y(), g.player.a.m.z()); this.card = card; name = card.title; scale(1); job = 12 + rnd.nextDouble() * 20;
        switch (card) { case GLOBLING -> tintA = 0x58e0c8; case HEN -> tintA = tintB = 0xffe2a0; case WOLF -> tintA = tintB = 0xc8d8f0; case TUSKER -> tintA = tintB = 0xe0a878; case FAWN -> { tintA = tintB = 0xe4ecff; } default -> tintA = tintB = 0xb0d8c8; }
        if (card == Perk.GLOBLING || card == Perk.FAWN) job = 2; if (f != null) { f.tempo = 1; f.maxStamina = f.stamina = 1000; } grow(copies); hp(max());
    }
    @Override public boolean foe() { return false; }
    @Override boolean prey() { return false; }
    /** Pets look for their own way around things, see towards. */ @Override boolean guided() { return true; }
    @Override boolean fair() { return false; }
    @Override public int purse() { return 0; }
    /** A little stronger with every level of the hero and with every copy of the card. */
    private double strength() { return (1 + .5 * (copies - 1)) * (1 + .07 * (level - 1)); }
    @Override double force() { return card == Perk.PEBBLE ? 1.1 * strength() : 1.5 * strength(); }
    /** Follows the hero's progress. */
    void grow(int n) {
        int l = g.player.growth.level; if (n == copies && l == level) return; double share = max() > 0 ? hp() / max() : 1; copies = n; level = l;
        scale(small(card) * (1 + .10 * (n - 1))); if (kind == Kind.GOLEM) size(1.55 * scale()); m.w(Math.max(.16, kind.w * scale())); m.h(kind.h * scale()); max((kind == Kind.GOLEM ? 60 : Math.max(16, kind.hp * 1.3)) * strength()); hp(max() * share);
    }
    /** Appears next to the hero. */
    void beside() {
        Actor h = g.player.a; for (int i = 0; i < 24; i++) {
            double a = h.yaw() + Math.PI + rnd.nextGaussian() * (.5 + i * .1), r = 1.4 + rnd.nextDouble() * 1.6 + i * .05, x = h.m.x() + Math.sin(a) * r, z = h.m.z() + Math.cos(a) * r, y = g.world.floor(x, h.m.y() + 1.9, z);
            if (Math.abs(y - h.m.y()) > 2.2 || !m.free(x, y + .06, z) || g.space.medium(x, y + .2, z) == 2) continue; m.x(x); m.y(y + .06); m.z(z); m.vx(m.vz(0)); m.vy(0); m.fell(0); yaw(yawTo(h.m.x(), h.m.z())); lost = 0; g.fx.burst(Fx.STAR, 16, x, y + m.h() * .5, z, .3, 1.4, .14, .7, 0xff000000 | card.way.color, 4, -.4); return;
        }
        m.x(h.m.x()); m.y(h.m.y() + .05); m.z(h.m.z()); lost = 0;
    }
    /** A friendly hand between the ears. */
    public void pat() {
        hp(Math.min(max(), hp() + max() * .2)); g.sound.at(voice(false), m.x(), m.y() + m.h(), m.z(), .7, 1.25); if (m.ground()) { m.vy(3.4); m.ground(false); } for (int i = 0; i < 9; i++) g.fx.add(g.fx.or("Heart", Fx.STAR), m.x() + rnd.nextGaussian() * .22, m.y() + m.h() + .1, m.z() + rnd.nextGaussian() * .22, 0, .8, 0, .15, .9, 0xffff8ab0, 4, -.4, 1);
        g.player.a.act(engine.anim.Gesture.NOD); g.player.a.feel(engine.anim.Face.Feel.FOND, 2);
    }

    /** Fighters go for whoever fights the hero; the others keep out of the way. */
    @Override void mind() {
        Actor h = g.player.a; boolean fights = card == Perk.WOLF || card == Perk.TUSKER || card == Perk.PEBBLE; if (target() != null && (target().dead() || target().dist(h) > 24 || dist(h) > 27 || !((Mob) target()).fair())) target(null);
        if (fights && target() == null && !h.dead()) { double best = 17; for (Mob o : g.mobs) if (o.engaged() && o.dist(this) < best && o.dist(h) < 20) { best = o.dist(this); target(o); } }
        if (!fights) { target(null); if (flee() < 0) for (Mob o : g.mobs) if (o.target() == this && !o.dead() && o.dist(this) < 5) { bolt(o.m.x(), o.m.z(), false); flee(1.6); break; } }
        if (target() == null && last() == null && hurtBy() > 5) hp(Math.min(max(), hp() + max() * .012)); if (hurtBy() > 5) last(null);
    }
    @Override double[] intent(double dt, double run) {
        Actor h = g.player.a; double d = dist(h), pace = Math.hypot(h.m.vx(), h.m.vz()); round -= dt; if (round > 0) calmed = 0; else if ((calmed += dt) > 2.5) tries = 0; if (tries > 4) { tries = 0; round = 0; if (wanted != null) { given.add(wanted); wanted = null; } if (d > 3) beside(); } if (target() != null) return fight(dt, run); if (d > 5 && stuck() > .6) lost += dt * 3; else if (d > 13) lost += dt; else lost = Math.max(0, lost - dt);
        if (d > 27 || lost > 2.6) { beside(); return new double[]{0, 0, Double.NaN}; } if (flee() > 0) return super.intent(dt, run);
        double[] v = task(dt, h, d, run); if (v != null) return v;
        double near = 2.2 + m.w(); if (d > near + 1.6 || pace > 1 && d > near) { double s = d > 7 ? Math.max(run, pace + 1.6) : Math.max(pace * 1.02, kind.walk * 1.5); return towards(h.m.x(), h.m.z(), s, d - near * .8, Double.NaN); }
        // nothing to do: a few steps here and there, or a look at the hero
        strollT -= dt; if (strollT < 0) { strollT = 2.5 + rnd.nextDouble() * 6; double a = rnd.nextDouble() * 6.283, r = 1.4 + rnd.nextDouble() * 1.5; hx2 = h.m.x() + Math.sin(a) * r; hz2 = h.m.z() + Math.cos(a) * r; }
        double e = Math.hypot(hx2 - m.x(), hz2 - m.z()); if (e > .5 && strollT > 1.2 && e < 5) return towards(hx2, hz2, kind.walk, e, Double.NaN); pause(Math.max(pause(), .5)); return new double[]{0, 0, strollT < 1.6 ? yawTo(h.m.x(), h.m.z()) : Double.NaN};
    }
    /** The way towards a place; when something is in the way, along it for a moment, first on one side and then on the other. */
    private double[] towards(double x, double z, double speed, double left, double face) {
        double dx = x - m.x(), dz = z - m.z(), l = Math.hypot(dx, dz) + 1e-6, s = Math.min(speed, Math.max(.6, left * 3)); dx /= l; dz /= l;
        if (round > 0) { double c = Math.cos(turn), q = Math.sin(turn), ox = dx; dx = dx * c - dz * q; dz = ox * q + dz * c; s = Math.max(s, kind.walk * 1.5); }
        else if (stuck() > .4) { round = .55 + tries * .25; turn = (tries++ % 2 == 0 ? 1.25 : -1.25) * (1 + .15 * tries); stuck(0); }
        return new double[]{dx * s, dz * s, face};
    }
    /** Walking around an obstacle: seconds left, the angle, and how often it was needed lately. */ private double round, turn, calmed; private int tries;

    /** For tests: what it is up to. */ public String thought() { return "wants " + (wanted == null ? "nothing" : wanted.s.id) + ", carries " + load.size() + ", job " + String.format("%.1f", job) + ", stuck " + String.format("%.1f", stuck()) + ", flees " + String.format("%.1f", flee()) + ", fetched " + given.size(); }
    /** Things out of reach. */ private final java.util.HashSet<Game.Drop> given = new java.util.HashSet<>();
    /** What this one does besides following: gather, scratch or heal. */
    private double[] task(double dt, Actor h, double d, double run) {
        job -= dt;
        switch (card) {
            case GLOBLING -> {
                load.removeIf(q -> !g.drops.contains(q)); for (int i = 0; i < load.size(); i++) { Game.Drop q = load.get(i); q.x(m.x()); q.y(m.y() + m.h() * .9 + i * .25); q.z(m.z()); q.vx(q.vy(q.vz(0))); q.age(Math.max(q.age(), 1)); }
                if (wanted != null && (!g.drops.contains(wanted) || load.contains(wanted))) wanted = null; given.removeIf(q -> !g.drops.contains(q));
                if (load.size() < copies * 3 && wanted == null && job < 0) { job = .5; double best = 14; for (Game.Drop q : g.drops) { double e = Math.hypot(q.x() - m.x(), q.z() - m.z()) + Math.abs(q.y() - m.y()) * 2; if (e < best && q.rest() && q.age() > 1.5 && !load.contains(q) && !given.contains(q) && Math.hypot(q.x() - h.m.x(), q.z() - h.m.z()) < 14 && Math.hypot(q.x() - h.m.x(), q.z() - h.m.z()) > 2.6 && g.player.bag.room(q.s)) { best = e; wanted = q; } } }
                if (wanted != null) { double e = Math.hypot(wanted.x() - m.x(), wanted.z() - m.z()); if (e < 1) { load.add(wanted); wanted = null; g.sound.at("pickup", m.x(), m.y(), m.z(), .4, 1.4); return null; } return towards(wanted.x(), wanted.z(), run * 1.3, 9, Double.NaN); }
                if (!load.isEmpty()) { if (d < 2.3) { load.clear(); return null; } return towards(h.m.x(), h.m.z(), run * 1.5, 9, Double.NaN); } return null;
            }
            case HEN -> { if (job < 0 && !g.fighting() && m.ground() && d < 9) { job = (70 + rnd.nextDouble() * 40) / copies; int q = rnd.nextInt(100); Items.Stack s = q < 34 ? new Items.Stack(Items.EGG, 1) : q < 52 ? new Items.Stack(Items.FEATHER, 1 + rnd.nextInt(2)) : q < 70 ? new Items.Stack(Items.BERRIES, 1 + rnd.nextInt(3)) : q < 88 ? new Items.Stack(Items.PESO, 1 + rnd.nextInt(6)) : q < 96 ? new Items.Stack(Items.AMBER_GEM, 1) : new Items.Stack(rnd.nextBoolean() ? Items.RUBY_GEM : Items.SAPPHIRE_GEM, 1); g.drop(s, m.x(), m.y() + .3, m.z(), 0, 2.4, 0); g.sound.at("hen", m.x(), m.y(), m.z(), .9, 1.1); g.fx.burst(Fx.CHUNK, 8, m.x(), m.y() + .05, m.z(), .1, 1.8, .04, .5, 0xff8a6a48, 0, 10); } return null; }
            case FAWN -> { if (job < 0 && !g.fighting() && d < 11 && h.hp() < h.max() && !h.dead()) { job = 5; g.player.perks.heal(copies); for (int i = 0; i < 12; i++) { double k = i / 11.0; g.fx.add(Fx.STAR, m.x() + (h.m.x() - m.x()) * k, m.y() + m.h() * .8 + (h.m.y() + 1 - m.y() - m.h() * .8) * k + Math.sin(k * 3.14) * .5, m.z() + (h.m.z() - m.z()) * k, 0, .15, 0, .14, .5 + k * .7, 0xffcfe6ff, 5, 0, 1); } g.sound.at("clink", m.x(), m.y() + 1, m.z(), .4, 1.5); } else if (job < 0) job = 1; return null; }
            default -> { return null; }
        }
    }
    @Override public void update(double dt) {
        super.update(dt); if (dead()) return;
        if (card == Perk.FAWN && g.sky.day < .5) { g.light(m.x(), m.y() + m.h() * .7, m.z(), .5, .6, .85, 7); if (rnd.nextDouble() < dt * 4) g.fx.add(Fx.STAR, m.x() + rnd.nextGaussian() * .3, m.y() + rnd.nextDouble() * m.h(), m.z() + rnd.nextGaussian() * .3, 0, .2, 0, .07, 1, 0xffcfe6ff, 4, 0, 1); }
    }
}
