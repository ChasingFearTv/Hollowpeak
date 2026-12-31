package hp;

import engine.gfx.Fx; import engine.phys.Body;

/** life.rs does the same: change both. Everybody but the hero in the water. Those who can swim cross it, come up for air and look for the nearest shore. The others keep away from deep water, and when they are pushed in they go under within a few seconds. */
final class Swim {
    private final Mob o; private final long rec; /** Is in water too deep to stand in. */ boolean in() { return Body.is(rec, 109); } boolean in(boolean v) { return Body.is(rec, 109, v); }
    private double under() { return Body.number(rec, 110); } private double under(double v) { return Body.number(rec, 110, v); }
    private double bite() { return Body.number(rec, 111); } private double bite(double v) { return Body.number(rec, 111, v); }
    private double look() { return Body.number(rec, 112); } private double look(double v) { return Body.number(rec, 112, v); }
    private double shoreX() { return Body.number(rec, 113); } private double shoreX(double v) { return Body.number(rec, 113, v); }
    private double shoreZ() { return Body.number(rec, 114); } private double shoreZ(double v) { return Body.number(rec, 114, v); }
    private double splash() { return Body.number(rec, 115); } private double splash(double v) { return Body.number(rec, 115, v); }
    Swim(Mob o) { this.o = o; rec = o.rec; shoreX(Double.NaN); }

    /** Wool soaks, bones and stone sink, and eight legs are good for walls only. */
    static boolean swims(Actor.Kind k) { return switch (k) { case SHEEP, HEN, RABBIT, CAMEL, BONELING, GOLEM, TROLL, GARGOYLE, WEAVER, SKITTER, QUEEN, HOUND, BARROW, COLOSSUS, TOLLKEEPER, SEXTON, WAX, WIDOW, BASILISK, MANTICORE, DRAKE, MOON, PAL -> false; default -> true; }; }
    /** One grown villager in six never learned it. Companions of the hero always can. */
    boolean able() { return Tame.own(o) || o.lizard() >= 0 || o.kin != null && Kin.wet(o.kin) || (o.kind == Actor.Kind.FOLK && o.life != null ? o.life.job == Job.CHILD || Math.floorMod(o.npcKey(), 6) != 0 : swims(o.kind)); }

    /** How deep the water is at a place, counted from its surface; 0 on dry land. */
    double depth(double x, double z) {
        int top = -1, y0 = (int) Math.floor(o.m.y() + 1.3); for (int y = y0; y > y0 - 9; y--) { if (o.g.space.medium(x, y + .2, z) == 1) { if (top < 0) top = y; } else if (o.g.world.solidAt(x, y + .5, z)) return top < 0 ? 0 : top - y; else if (top >= 0) return top - y; }
        return top < 0 ? 0 : 9;
    }
    boolean deep(double x, double z) { return depth(x, z) > o.m.h() * .62 + .15; }
    /** Must this one not go there? */
    boolean feared(double x, double z) { return !able() && deep(x, z); }

    /** Dry land on the other side of the water in that direction, or null: x, z. */
    double[] across(double dx, double dz, double far) { boolean wet = false; for (double r = 2; r < far; r += 1.5) { double x = o.m.x() + dx * r, z = o.m.z() + dz * r; if (!o.g.world.ready(x, z)) return null; if (deep(x, z)) wet = true; else if (wet && depth(x, z) < .5 && Math.abs(o.g.world.floor(x, o.m.y() + 3, z) - o.m.y()) < 3) return new double[]{x + dx * 1.5, z + dz * 1.5}; } return null; }
    private void shore() {
        shoreX(Double.NaN); double best = 1e9; for (int i = 0; i < 16; i++) { double a = i * .3927, sx = StrictMath.sin(a), sz = StrictMath.cos(a); for (double r = 1; r < Math.min(best, 34); r += r < 6 ? .75 : 2) { double x = o.m.x() + sx * r, z = o.m.z() + sz * r; if (!deep(x, z) && o.g.world.floor(x, o.m.y() + 2.6, z) < o.m.y() + 2.4) { best = r; shoreX(x + sx * .8); shoreZ(z + sz * .8); break; } } }
    }

    /** One moment in deep water. wx and wz are where they want to go. Returns false on land and in the shallows, where everybody walks. */
    boolean step(double dt, double wx, double wz, double face) {
        engine.phys.Mover m = o.m; boolean was = in(); in(in() ? !(m.ground() && m.wet() < .6) && (m.wet() > .2 || deep(m.x(), m.z()) && o.g.world.floor(m.x(), m.y() + .5, m.z()) < m.y() - .8) : m.wet() > .55); if (o.f != null && in() != was) { o.f.travel.swim = in(); o.f.flow.change(); }
        if (!in()) { under(Math.max(0, under() - dt)); return false; }
        if (!was && o.age() < .6 && !able()) { o.left(true); return true; } /* came into the world under water */
        if (!was) { splashes(); look(0); }
        if (!able()) { drown(dt); return true; }
        double sp = Math.hypot(wx, wz), run = o.kind.run * .45; look(look() - dt); boolean own = o.target() != null || o.flee() > 0 || Tame.own(o) || o.crossing();
        if (!own && o.kind != Actor.Kind.GATOR || sp < .1 && o.kind != Actor.Kind.GATOR && !(Tame.own(o))) { if (look() <= 0) { look(1.5); shore(); } if (shoreX() == shoreX()) { double dx = shoreX() - m.x(), dz = shoreZ() - m.z(), l = Math.max(.01, Math.hypot(dx, dz)); wx = dx / l * run; wz = dz / l * run; sp = run; } }
        double v = o.kind == Actor.Kind.GATOR ? o.kind.run * .8 : Math.max(1.5, Math.min(3.4, run)); if (sp > v) { wx *= v / sp; wz *= v / sp; sp = v; } if (o.stun() > 0) wx = wz = 0;
        o.steer(wx, wz, 3.5, dt); if (sp > .15 || !Double.isNaN(face)) o.turnTo(sp > .15 ? Math.atan2(wx, wz) : face, dt * 4);
        double up = m.wet() > .95 ? 1.3 : m.wet() > .6 ? .35 : -.5; boolean out = m.wet() < .2; if (!out) m.vy(m.vy() + (up - m.vy()) * Math.min(1, dt * 5)); if (sp > .3 && m.wall() && !out && m.wet() < .95) m.vy(6.4); /* up over the edge */ m.fell(0); o.physics(dt, out ? 22 : 0); m.fell(0);
        splash(splash() - dt); if (splash() < 0 && sp > .5) { splash(.8 + o.rnd.nextDouble() * .5); if (o.dist(o.g.player.a) < 24) ripples(); }
        return true;
    }
    /** Thrashes, sinks and is gone after about five seconds. Whoever pushed them in has beaten them. */
    private void drown(double dt) {
        engine.phys.Mover m = o.m; under(under() + dt); look(look() - dt); if (look() <= 0) { look(1); shore(); } double a = shoreX() == shoreX() ? Math.atan2(shoreX() - m.x(), shoreZ() - m.z()) : o.yaw(); o.steer(StrictMath.sin(a) * .8, StrictMath.cos(a) * .8, 2, dt); o.turnTo(a + StrictMath.sin(o.age() * 9) * .5, dt * 6);
        double up = under() < 1.6 && m.wet() > .6 ? .5 : -.9; m.vy(m.vy() + (up + StrictMath.sin(o.age() * 11) * .5 - m.vy()) * Math.min(1, dt * 5)); m.fell(0); o.physics(dt, 0); m.fell(0); if (o.dead()) return;
        if (o.rnd.nextDouble() < dt * 14) bubbles(o.rnd.nextGaussian(), o.rnd.nextGaussian());
        bite(bite() - dt); if (under() > .8 && bite() <= 0) { bite(.5); chokes(); }
    }

    // what is to be seen and heard, and what drowning does
    void splashes() { engine.phys.Mover m = o.m; o.g.sound.at("splash", m.x(), m.y() + m.h() * .6, m.z(), Math.min(.8, .25 + m.w()), 1); o.g.fx.upright("Splash", m.x(), m.y() + m.h() * .75, m.z(), .5 + m.w(), .7, 0xe0e4f4fa, .6); o.g.fx.burst(Fx.SPARK, 18, m.x(), m.y() + m.h() * .7, m.z(), m.w(), 2.6, .11, .6, 0xffcfeef8, .7, 9); }
    void ripples() { engine.phys.Mover m = o.m; o.g.sound.at("splash", m.x(), m.y() + m.h() * .6, m.z(), .14, 1.4); o.g.fx.burst(Fx.SPARK, 5, m.x() + StrictMath.sin(o.yaw()) * m.w(), m.y() + m.h() * .75, m.z() + StrictMath.cos(o.yaw()) * m.w(), m.w() * .6, 1.1, .07, .45, 0xffcfeef8, .7, 9); }
    void bubbles(double a, double b) { engine.phys.Mover m = o.m; o.g.fx.add(Fx.SPARK, m.x() + a * m.w() * .7, m.y() + m.h() * .9, m.z() + b * m.w() * .7, 0, under() < 1.6 ? 2.2 : .8, 0, .08, .6, 0xffcfeef8, .7, under() < 1.6 ? 9 : -.6, 0); }
    void chokes() { engine.phys.Mover m = o.m; o.g.sound.at("splash", m.x(), m.y() + m.h(), m.z(), .3, 1.2); Actor.Blow b = new Actor.Blow(); b.damage = o.max() * .13; b.push = 0; b.dy = 1; b.echo = true; b.magic = true; if (o.last() == o.g.player.a) b.by = o.last(); o.take(b); }
}
