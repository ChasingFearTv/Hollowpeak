package hp;
import engine.anim.*;
import engine.combat.*;
import engine.gfx.*;
import java.util.*;

/**
 * What makes every species move, sound and fight like itself: jaws that open for bites, cries, yawns and meals; heads that follow what
 * the creature is interested in; its own stance and gait; small habits while nothing happens; and blows and powers of its own.
 */
final class Wild {
    private Wild() { }
    static final int BITE = 0, RAM = 1, STOMP = 2, CLAW = 3, TAIL = 4, SHAKE = 5, CALL = 7, FANGS = 8;
    /** Carriage of a species: how low it goes, how much it bounces, how it sways, how low the head hangs, how much the spine winds from side to side. */
    record Gait(double low, double bob, double sway, double carry, double wind) { }
    private static final Gait PLAIN = new Gait(0, 1, 1, 0, 0);
    static Gait gait(Actor.Kind k) { return switch (k) {
        case CAT -> new Gait(.05, .55, 1.2, .16, .10); case LYNX -> new Gait(.04, .6, 1.1, .12, .08); case WOLF -> new Gait(.02, 1.2, 1, .20, .03); case HOUND -> new Gait(.05, 1.5, 1.4, .26, .04);
        case BEAR -> new Gait(0, 1.1, 3.4, .16, .05); case BOAR, BARROW -> new Gait(0, 1.7, 1.2, .16, 0); case GATOR -> new Gait(.10, .2, 1.6, -.05, .26); case BASILISK -> new Gait(.08, .3, 1.8, 0, .24);
        case TOAD -> new Gait(.08, 5, .6, -.05, 0); case HYDRA -> new Gait(0, .8, 2.2, 0, .12); case MANTICORE -> new Gait(.03, .7, 1.5, .08, .08); case COW -> new Gait(0, .8, 2.2, .10, 0);
        case DEER -> new Gait(0, 1.6, .7, -.16, 0); case HORSE -> new Gait(0, 1.3, .8, -.08, 0); case CAMEL -> new Gait(0, 1.2, 3, -.05, 0); case DONKEY -> new Gait(0, 1.3, 1, .10, 0);
        case PIG -> new Gait(0, 1.4, 1.8, .10, 0); case SHEEP -> new Gait(0, 1.6, 1, 0, 0); case RABBIT -> new Gait(.02, 3, .4, 0, 0); case DRAGON -> new Gait(0, .7, 1.6, 0, .05); case GARGOYLE -> new Gait(.10, .8, 2, .1, .03); default -> PLAIN; }; }

    // ------------------------------------------------------------ alive every moment
    /** After the walk has been worked out: jaws, eyes and head, breath. */
    static void live(Actor a, double dt) {
        if (a instanceof Mob z && z.lizard() >= 0) Lizard.live(z, dt); boolean scaly = a instanceof Mob z && z.lizard() >= 0; if (a.kind == Actor.Kind.HERO || a.kind == Actor.Kind.FOLK && !scaly) return; Rig r = a.model.rig; boolean nap = a instanceof Fiend z && (z.asleep || z.stone) || a instanceof Mob s && s.sunk() > .5; Mob b = a instanceof Mob x ? x : null; double t = a.age() + a.phase();
        // the head turns to what matters
        double want = 0, up = 0; Actor o = b == null || nap ? null : b.target(); if (o == null && !nap && b != null && a.dist(a.g.player.a) < 9 && !a.g.player.a.dead() && Math.sin(t * .37) > -.35) o = a.g.player.a;
        if (o != null && o != a) { double[] e = o.eye(); double dx = e[0] - a.m.x(), dz = e[2] - a.m.z(), l = Math.hypot(dx, dz), y = Actor.wrap(Math.atan2(dx, dz) - a.yaw()); if (Math.abs(y) < 2.1) { want = Math.max(-.95, Math.min(.95, y)); up = Math.max(-.6, Math.min(.7, Math.atan2(e[1] - a.m.y() - a.m.h() * .85, Math.max(.6, l)))); } }
        double k = Math.min(1, dt * (o != null && b.target() == o ? 9 : 4)); a.lookYaw += (want - a.lookYaw) * k; a.lookUp += (up - a.lookUp) * k; int hd = r.find("head");
        if (a.q != null) { a.q.look = a.lookYaw; a.q.lookUp = Math.max(-.5, a.lookUp); } else if (hd >= 0 && a.kind != Actor.Kind.MOON) { int nk = r.find("neck"); double s = nk >= 0 ? .5 : 1; if (nk >= 0) a.pose.q[nk] = Q.mul(a.pose.q[nk], Q.euler(-a.lookUp * .4, a.lookYaw * .5, 0)); a.pose.q[hd] = Q.mul(a.pose.q[hd], Q.euler(-a.lookUp * .6 * (nk >= 0 ? .6 : 1), a.lookYaw * s * .85, 0)); }
        // the mouth
        int j = r.find("jaw"); if (j < 0 || a.kind == Actor.Kind.DRAGON) return; double w = 0; a.cry -= dt; a.yawn -= dt; double at = a.q != null ? a.q.attack : a.c != null ? a.c.attack : -1; int way = a.q != null ? a.q.kind : 0;
        if (nap) w = .05 + .05 * Math.sin(t * 1.6);
        else {
            if (o != null && b.target() == o) w = .16 + .05 * Math.sin(t * 7); /* shows its teeth */ else if (Math.hypot(a.m.vx(), a.m.vz()) > a.kind.run * .7) w = .22 + .12 * Math.sin(t * 12); /* pants */
            if (a.q != null && a.q.graze > .4) w = .16 + .16 * Math.sin(t * 8.5); if (a.yawn > 0) w = Math.sin(Math.min(1, a.yawn / 1.9) * Math.PI); else if (a.yawn < -16 - a.phase() % 1 * 30 && (b == null || b.target() == null)) a.yawn = 1.9;
            if (scaly && a.g.voices.speaking(a)) w = .30 + .26 * Math.sin(t * 15) * Math.sin(t * 6.1 + 1);
            if (a.cry > 0) w = Math.max(w, Math.min(1, a.cry * 5) * (.62 + .30 * Math.sin(t * a.trill()))); if (a.hurtBy() < .28) w = Math.max(w, .7);
            if (at >= 0) { if (way == BITE) w = at < .16 ? .3 + at * 4.4 : at < .27 ? 1 : at < .32 ? 1 - (at - .27) * 20 : .1; else if (way == SHAKE) w = at < .24 ? .4 + at * 2.5 : at < .3 ? 1 - (at - .24) * 14 : at < .72 ? .16 : .1; else if (way == CALL) w = Math.sin(Math.min(1, at / .95) * Math.PI) * .95; else w = Math.max(w, .6); }
            if (a.f != null && a.f.attack != null) w = Math.max(w, Math.sin(Math.min(1, a.f.time / Math.max(.1, a.f.attack.cancel)) * Math.PI) * .9); if (a.f != null && a.f.playing("lunge")) { double p = a.f.playTime(); w = p < .26 ? p * 3.8 : p < .36 ? 1 : p < .42 ? 1 - (p - .36) * 16 : .05; } if (a.f != null && a.f.playing("roar")) w = 1; if (a instanceof Fiend z) w = Math.max(w, z.gape());
        }
        a.jaw += (w - a.jaw) * Math.min(1, dt * (w < a.jaw ? 26 : 15)); a.pose.q[j] = Q.euler(a.jaw * a.model.gape, 0, a.q != null && a.q.graze > .4 ? Math.sin(t * 8.5) * .05 : 0);
        if (a.breath < 0 && !nap && a.dist(a.g.player.a) < 14 && a.g.warmth(a.m.x(), a.m.z()) < -.35) { a.breath = 1.7 + a.phase() % 1; double[] e = a.eye(); double fx = Math.sin(a.yaw() + a.lookYaw), fz = Math.cos(a.yaw() + a.lookYaw); a.g.fx.add(Fx.PUFF, e[0] + fx * a.m.w() * .8, e[1] - .05, e[2] + fz * a.m.w() * .8, fx * .5, .15, fz * .5, .10 + a.m.w() * .15, .9, 0x50e8f0f8, 0, -.05, 1); } a.breath -= dt;
    }
    /** Carriage and small habits of an animal on four legs, before it is posed. */
    static void bear(Actor a, Quad.State q, double dt) {
        Gait z = gait(a.kind); boolean hunts = a instanceof Mob b && b.target() != null && !b.dead(); double creep = (a.kind == Actor.Kind.CAT || a.kind == Actor.Kind.LYNX) && hunts && q.attack < 0 && Math.hypot(a.m.vx(), a.m.vz()) < 3.2 ? .16 : hunts && a.kind != Actor.Kind.BEAR ? .04 : 0; double k = Math.min(1, dt * 5);
        q.low += (z.low + creep - q.low) * k; q.bob = z.bob; q.sway = z.sway; q.wind = z.wind; q.carry += (z.carry * (hunts ? 1.6 : 1) - q.carry) * k; q.paw = a.phase() > 3 ? 1 : -1;
        if (q.act > 0) { q.actT += dt; if (q.actT > 2.4 || hunts || q.attack >= 0 || Math.hypot(a.m.vx(), a.m.vz()) > .4) q.act = 0; } else if (!hunts && q.rest < .1 && q.attack < 0 && q.graze < .2 && Math.hypot(a.m.vx(), a.m.vz()) < .1 && a.rnd.nextDouble() < dt * .11) { q.act = 1 + a.rnd.nextInt(3); q.actT = 0; }
        q.spin = q.attack >= 0 && q.kind == TAIL ? 6.2832 * ease((q.attack - .20) / .42) : 0; q.roll = q.attack >= 0 && q.kind == SHAKE && a.kind == Actor.Kind.GATOR ? 6.2832 * ease((q.attack - .30) / .45) : 0;
    }
    private static double ease(double x) { x = Math.max(0, Math.min(1, x)); return x * x * (3 - 2 * x); }

    /** How those on two legs hold themselves, by kind; people by their years, their work and their mood. */
    static double[] stand(Actor a, double[] c) {
        if (a.kind == Actor.Kind.HERO) return c; double hunch = 0, sway = 0, crouch = 0, arms = 0, head = 0, bounce = 0; double go = Math.min(1, Math.hypot(a.m.vx(), a.m.vz()) / 1.5), ph = a.f.travel.phase * 6.2832, t = a.age() + a.phase();
        if (a instanceof Mob z && z.lizard() >= 0) { if (a.f.attack != null) return c; boolean old = z.job() == Job.ECHO; hunch = old ? .16 : .06; head = old ? -.12 : -.05; sway = .07; crouch = .02; arms = .05; } else if (a.kind == Actor.Kind.FOLK) { if (!(a instanceof Mob b) || a.person == null) return c; double old = b.job() == Job.ELDER ? 1 : Math.max(0, (a.person.age - 7) / 8.0); hunch = .20 * old; head = -.10 * old; sway = .03 + .03 * old;
            switch (b.job()) { case GUARD -> { hunch -= .07; sway = .01; } case FARMER, MINER, MASON -> { hunch += .05; sway += .03; arms = .03; } case SMITH -> { hunch -= .02; arms = .05; } case BARD, INNKEEPER -> { bounce = .016; sway += .02; } case SCRIBE, STARGAZER, ENCHANTER -> { hunch += .06; head -= .05; } case CHILD -> { bounce = .03; sway += .05; hunch = 0; } default -> { } }
            if (b.nature == Face.Feel.PROUD) { hunch -= .06; head -= .05; } if (b.nature == Face.Feel.SAD) { hunch += .09; head += .10; } if (a.f.attack != null) return c;
        } else switch (a.kind) {
            case GRUK -> { hunch = .20; crouch = .05; sway = .10; bounce = .02; head = -.18; } case GUTTER -> { hunch = .38; crouch = .10; sway = .05; bounce = .025; head = -.34; } case TROLL -> { hunch = .30; sway = .14; arms = .07; head = -.24; crouch = .04; }
            case OGRE -> { hunch = .10; sway = .13; arms = .09; head = -.06; } case BULL -> { hunch = .20; sway = .08; arms = .08; head = .02; } case GARGOYLE -> { hunch = .30; crouch = .10; arms = .05; head = -.26; } case DRAKE -> { hunch = .16; crouch = .05; sway = .05; head = -.14; }
            case GOLEM -> { sway = .11; arms = .08; } case COLOSSUS -> { sway = .09; arms = .10; hunch = .08; } case HAG -> { hunch = .36; sway = .06; head = -.30; arms = .02; } case SEXTON -> { hunch = .20; head = .04; sway = .03; } case WAX -> { sway = .12; hunch = .06; bounce = -.01; } case SALT -> { hunch = .16; sway = .11; head = .10; }
            case BONELING -> { sway = .08; bounce = .012; } case TOLLKEEPER -> { sway = .10; } case LICH -> { hunch = -.05; head = .06; } default -> { } }
        c = c.clone(); double s = Math.sin(ph) * go; c[Motion.CPIT] += hunch + Math.sin(t * 1.3) * .012; c[Motion.NPIT] += head; c[Motion.HY] -= crouch * .9 - Math.abs(Math.sin(ph)) * bounce * go; c[Motion.HROL] += s * sway * .6; c[Motion.CROL] += s * sway * .7; c[Motion.NROL] -= s * sway * .6; if (a.f.attack == null && a.f.act() == null) { c[Motion.RX] -= arms; c[Motion.LX] += arms; } return c;
    }

    // ------------------------------------------------------------ blows
    /** Which blow an animal chooses. */
    static int blow(Mob m, double gap) {
        int r = m.rnd.nextInt(10); return switch (m.kind) {
            case BOAR, BARROW -> r < 8 ? RAM : BITE; case DONKEY, CAMEL -> r < 7 ? STOMP : BITE; case COW, SHEEP, DEER -> RAM; case HORSE -> STOMP; case BEAR -> r < 6 ? CLAW : r < 8 ? STOMP : BITE;
            case CAT, LYNX -> r < 6 ? CLAW : r < 8 ? SHAKE : BITE; case WOLF, HOUND -> r < 3 ? SHAKE : r < 5 ? CLAW : BITE; case GATOR -> r < 4 ? SHAKE : r < 7 ? TAIL : BITE; case BASILISK -> r < 5 ? TAIL : BITE; case HYDRA -> r < 4 ? TAIL : r < 6 ? STOMP : BITE;
            case MANTICORE -> r < 4 ? STOMP : r < 8 ? CLAW : BITE; case TOAD -> r < 3 ? STOMP : BITE; case GARGOYLE -> r < 5 ? CLAW : r < 7 ? STOMP : BITE; default -> BITE; };
    }
    /** When it lands. */ static double lands(int blow) { return switch (blow) { case RAM -> .36; case STOMP -> .42; case CLAW -> .30; case TAIL -> .38; default -> .29; }; }
    /** The sound and the traces of a blow that lands. */
    static void struck(Mob m, Actor o, int blow, double ux, double uz) {
        Game g = m.g; double x = m.m.x() + ux * (m.m.w() + .5), z = m.m.z() + uz * (m.m.w() + .5), y = m.m.y() + m.m.h() * .7; boolean safe = o.f != null && o.f.safe > 0;
        switch (blow) {
            case CLAW -> { g.sound.at("claw", x, y, z, .8, .9 + m.rnd.nextDouble() * .3); for (int i = -1; i <= 1; i++) for (int j = 0; j < 9; j++) { double t = j / 8.0 - .5, s = (t * 1.1 + i * .13) * m.q.paw; g.fx.add(Fx.STAR, x + uz * s, y + .5 * (.25 - t * t) * 2 - t * .5 + i * .10, z - ux * s, ux * .6, -.3, uz * .6, .055, .20 + .01 * j, 0xffffe8d0, 3.4, 0, 0); } if (!safe) o.bleeding(Math.max(o.bleeding(), 2.4)); }
            case TAIL -> { g.sound.at("whip", m.m.x(), m.m.y() + .5, m.m.z(), .9, 1.1 - m.m.w() * .5); for (int i = 0; i < 26; i++) { double a = i * .2417; g.fx.add(Fx.PUFF, m.m.x() + Math.sin(a) * (m.m.w() + .5), m.m.y() + .12, m.m.z() + Math.cos(a) * (m.m.w() + .5), Math.sin(a + .9) * 3, .5, Math.cos(a + .9) * 3, .22, .5, 0x60d8ccb0, 0, 0, 2); } }
            case SHAKE, BITE -> { g.sound.at("chomp", x, y, z, .75, 1.25 - m.m.w() * .6); if (blow == SHAKE && !safe) { o.webbed(Math.max(o.webbed(), .5)); o.splash(x, y, z, ux, uz * .3, uz, 5); } }
            case STOMP -> { g.sound.at("thud", x, m.m.y(), z, .8, .8); g.fx.burst(Fx.PUFF, 9, x, m.m.y() + .1, z, .4, 2.4, .25, .5, 0x70d8ccb0, 0, 0); } default -> { }
        }
    }
    /** Something only this species does. True if it is busy with it. */
    static boolean power(Mob m, Actor o, double gap, double ux, double uz) {
        if (m.power() > 0 || m.stun() > 0 || !m.m.ground() || m.q == null || m.q.attack >= 0) return false; Game g = m.g;
        switch (m.kind) {
            case WOLF, HOUND -> { /* calls the pack, and all of them run faster for a while */
                if (gap < 5 || gap > 22 || !m.sees(o, 24)) return false; int n = 0; for (Mob b : g.mobs) if (b != m && b.kind == m.kind && !b.dead() && b.slumber() <= 0 && Tame.own(b) == Tame.own(m) && b.dist(m) < 26) n++; if (n == 0 && m.rnd.nextInt(3) > 0) { m.power(6); return false; } call(m, "howling", 2.2, m.kind == Actor.Kind.HOUND ? 0xff9ad8ff : 0xfff0e8d0); m.power(16 + m.rnd.nextDouble() * 8);
                g.later(.7, () -> { if (m.dead()) return; for (Mob b : g.mobs) if (b.kind == m.kind && !b.dead() && b.slumber() <= 0 && Tame.own(b) == Tame.own(m) && b.dist(m) < 26) { b.haste(7); if (b.target() == null && !Tame.own(b)) b.target(o); if (b != m) { b.cry = .8; if (b.dist(g.player.a) < 40) g.sound.at("bark", b.m.x(), b.m.y() + .8, b.m.z(), .7, .8 + b.rnd.nextDouble() * .3); } } }); return true; }
            case BEAR -> { /* rears up, roars, and comes down hard */ if (gap > 3 || m.hp() > m.max() * .8) return false; m.power(9 + m.rnd.nextDouble() * 4); m.q.kind = STOMP; m.q.attack = 0; m.spent(); m.cry = .5; g.sound.at("bear", m.m.x(), m.m.y() + 1.4, m.m.z(), 1, .8); g.later(.45, () -> quake(m, 4.6, 5)); return true; }
            case GARGOYLE -> { /* comes down like a falling rock */ if (gap > 2.2 || m instanceof Fiend z && z.aloft) return false; m.power(8 + m.rnd.nextDouble() * 4); m.q.kind = STOMP; m.q.attack = 0; m.spent(); m.cry = .6; g.sound.at("flap", m.m.x(), m.m.y() + 1.2, m.m.z(), 1, .7); g.later(.42, () -> quake(m, 3.8, 4)); return true; }
            case LYNX -> { /* breathes winter */ if (gap < 1.6 || gap > 6.5 || !m.sees(o, 9)) return false; m.power(8 + m.rnd.nextDouble() * 4); m.q.kind = CALL; m.q.attack = 0; m.spent(); m.cry = .9; g.sound.at("hiss", m.m.x(), m.m.y() + 1, m.m.z(), 1, .7);
                for (int w = 0; w < 6; w++) g.later(.25 + w * .07, () -> { if (m.dead()) return; double[] e = m.eye(); double a = m.yaw(); for (int i = 0; i < 9; i++) { double b = a + m.rnd.nextGaussian() * .22, s = 7 + m.rnd.nextDouble() * 4; g.fx.add(i % 3 == 0 ? Fx.PUFF : Fx.STAR, e[0] + Math.sin(a) * .5, e[1] - .05, e[2] + Math.cos(a) * .5, Math.sin(b) * s, m.rnd.nextGaussian() * .8 - .6, Math.cos(b) * s, i % 3 == 0 ? .3 : .12, .6, i % 3 == 0 ? 0x60d0ecff : 0xffb8e8ff, i % 3 == 0 ? 0 : 4, 0, 1.4); } });
                g.later(.5, () -> { if (!m.dead() && !o.dead() && m.dist(o) < 7.5 && Math.cos(Actor.wrap(m.yawTo(o.m.x(), o.m.z()) - m.yaw())) > .8) { if (o.f != null && o.f.safe > 0) g.dodged(o, m); else { m.bump(o, Math.sin(m.yaw()), Math.cos(m.yaw()), 2); o.frozen(Math.max(o.frozen(), 2.8)); } } }); return true; }
            case TOAD, BASILISK -> { /* a cloud of bad air for whoever stands too close */ if (gap > 1.8) return false; m.power(10 + m.rnd.nextDouble() * 5); m.q.kind = CALL; m.q.attack = 0; m.spent(); m.cry = 1; boolean toad = m.kind == Actor.Kind.TOAD; g.sound.at(toad ? "croak" : "hiss", m.m.x(), m.m.y() + .7, m.m.z(), 1, .7); int col = toad ? 0x2690b048 : 0x2664ccbc;
                for (int w = 0; w < 4; w++) { int at = w; g.later(.35 + w * .5, () -> { if (m.dead()) return; if (at == 0) for (int i = 0; i < 46; i++) { double a = m.rnd.nextDouble() * 6.283, s = 1.2 + m.rnd.nextDouble() * 2.4; g.fx.add(Fx.PUFF, m.m.x(), m.m.y() + m.m.h() * .6, m.m.z(), Math.sin(a) * s, .2 + m.rnd.nextDouble() * .5, Math.cos(a) * s, .34 + m.rnd.nextDouble() * .4, 2.0, col, 0, -.02, 1.6); } if (at == 0) for (int i = 0; i < 26; i++) { double a = m.rnd.nextDouble() * 6.283, s = .8 + m.rnd.nextDouble() * 2.6; g.fx.add(Fx.STAR, m.m.x(), m.m.y() + m.m.h() * .6, m.m.z(), Math.sin(a) * s, .3 + m.rnd.nextDouble() * .7, Math.cos(a) * s, .06, 1.8, toad ? 0xffb8e060 : 0xff9af0e0, 3, -.05, 1.4); } if (!o.dead() && o.reachableFrom(m) && m.dist(o) < 3.2 && !(o.f != null && o.f.safe > 0)) { if (toad && o.reachableFrom(m)) o.venom(m,4); else o.frozen(Math.max(o.frozen(), 1.4)); } }); } return true; }
            case MANTICORE -> { /* a volley of spines from the tail */ if (gap < 4 || gap > 15 || !m.sees(o, 18)) return false; m.power(8 + m.rnd.nextDouble() * 4); m.q.kind = STOMP; m.q.attack = 0; m.spent(); m.cry = .7; g.sound.at("cat", m.m.x(), m.m.y() + 1.2, m.m.z(), 1, .7);
                for (int i = 0; i < 5; i++) { double off = (i - 2) * .11; g.later(.40 + i * .05, () -> { if (m.dead() || o.dead()) return; double d = Math.max(2, m.dist(o)), a = Math.atan2(o.m.x() + o.m.vx() * d / 20 - m.m.x(), o.m.z() + o.m.vz() * d / 20 - m.m.z()) + off, y = m.m.y() + m.m.h() * 1.25; g.sound.at("whip", m.m.x(), y, m.m.z(), .4, 1.5); g.rock(m, m.m.x(), y, m.m.z(), Math.sin(a) * 20, (o.m.y() + 1 - y) / (d / 20) + 9.8 * d / 40, Math.cos(a) * 20); }); } return true; }
            default -> { return false; }
        }
    }
    private static void call(Mob m, String sound, double secs, int col) { m.q.kind = CALL; m.q.attack = 0; m.spent(); m.cry = secs; m.g.sound.at(sound, m.m.x(), m.m.y() + 1, m.m.z(), 1, .9 + m.rnd.nextDouble() * .2); for (int w = 0; w < 3; w++) m.g.later(.2 + w * .22, () -> { if (m.dead()) return; double[] e = m.eye(); for (int i = 0; i < 22; i++) { double a = i * .2856; m.g.fx.add(Fx.STAR, e[0], e[1] + .1, e[2], Math.sin(a) * 4.4, .5, Math.cos(a) * 4.4, .07, .7, col, 3, 0, .6); } }); }
    /** The ground jumps around it. */
    static void quake(Mob m, double r, double hurts) {
        if (m.dead()) return; Game g = m.g; double fx = Math.sin(m.yaw()), fz = Math.cos(m.yaw()), x = m.m.x() + fx * m.m.w(), z = m.m.z() + fz * m.m.w(); g.sound.at("smash", x, m.m.y(), z, 1, .6); g.shake(.6 * Math.max(0, 1 - m.dist(g.player.a) / 20)); for (int w = 0; w < 3; w++) { double R = r * (w + 1) / 3; g.later(w * .06, () -> { for (int i = 0; i < 34; i++) { double a = i * .1848; g.fx.add(i % 3 == 0 ? Fx.CHUNK : Fx.PUFF, x + Math.sin(a) * R, m.m.y() + .1, z + Math.cos(a) * R, Math.sin(a) * 1.4, i % 3 == 0 ? 3 : .9, Math.cos(a) * 1.4, i % 3 == 0 ? .07 : .34, .7, i % 3 == 0 ? 0xff7a6a54 : 0x80d0c4a8, 0, i % 3 == 0 ? 9 : 0, 1); } }); }
        ArrayList<Actor> all = new ArrayList<>(g.mobs); all.add(g.player.a); for (Actor o : all) if (o != m && !o.dead() && Math.hypot(o.m.x() - x, o.m.z() - z) < r + o.m.w() && Math.abs(o.m.y() - m.m.y()) < 2.5 && g.hostile(m, o) && o.m.ground() && !(o.f != null && o.f.safe > 0)) { double dx = o.m.x() - x, dz = o.m.z() - z, l = Math.hypot(dx, dz) + 1e-6; Actor.Blow b = new Actor.Blow(); b.by = m; b.damage = hurts * m.force(); b.dx = dx / l; b.dz = dz / l; b.dy = .3; b.push = 5; b.lift = 4; b.heavy = true; o.take(b); }
    }

    // ------------------------------------------------------------ those on two legs
    private static Motion.Clip clip(String... l) { return new Motion.Clip(Motion.rest(), l); }
    private static final Motion.Clip RAKE = clip("0:", ".24: cyaw=-.75 cpit=-.12 r=-.50,1.62,-.10 l=.25,1.15,.35 hyaw=-.3 hz=-.05", ".34: cyaw=.55 cpit=.35 r=.16,.95,.62 hyaw=.25 hz=.16", ".46: cyaw=.75 cpit=.02 l=.50,1.62,-.05 r=-.05,.95,.35", ".56: cyaw=-.55 cpit=.38 l=-.16,.92,.62 hyaw=-.25 hz=.22", ".90: end"),
        BUTT = clip("0:", ".28: cpit=-.38 npit=-.45 hz=-.14 r=-.42,1.05,-.22 l=.42,1.05,-.22", ".38: cpit=.72 npit=.35 hz=.30 hy=-.08", ".50: cpit=.40 npit=-.1 hz=.20", ".85: end"),
        STAMP = clip("0:", ".34: fr=-.14,.62,.22 cpit=-.16 r=-.62,1.35,.02 l=.62,1.35,.02 hrol=.08", ".44: fr=-.14,0,.24 cpit=.38 hy=-.16 r=-.48,.8,.2 l=.48,.8,.2 hrol=0", ".58: hy=-.10", ".95: end"),
        SLAM = clip("0:", ".36: cpit=-.35 npit=-.2 r=-.16,1.98,-.04 l=.16,1.98,-.04 hy=.02", ".47: cpit=.80 npit=-.3 r=-.15,.42,.62 l=.15,.42,.62 hy=-.24 hz=.12", ".62: hy=-.22", "1.0: end"),
        LUNGE = clip("0:", ".24: cpit=-.20 npit=-.35 hy=-.14 hz=-.12 r=-.40,1.15,.05 l=.40,1.15,.05", ".34: cpit=.62 npit=-.45 hz=.36 hy=-.10 r=-.26,1.2,.5 l=.26,1.2,.5", ".44: cpit=.45 npit=-.15 nyaw=.35", ".54: nyaw=-.35", ".64: nyaw=.2", ".92: end"),
        WHIP = clip("0:", ".16: hy=-.10 cyaw=-.40 cpit=.10 r=-.46,1.15,.16 l=.46,1.15,.16", ".38: hy=-.13 cpit=.24 cyaw=.25 npit=-.15 r=-.60,1.22,.02 l=.60,1.22,.02", ".60: hy=-.06 cpit=.10 cyaw=.08", ".88: end"),
        BUFFET = clip("0:", ".30: cpit=-.25 r=-.62,1.62,-.30 l=.62,1.62,-.30 hy=-.08", ".42: cpit=.35 r=-.18,1.15,.62 l=.18,1.15,.62 hz=.10", ".90: end"), ROAR = clip("0:", ".25: cpit=.25 hy=-.10 r=-.30,.9,.2 l=.30,.9,.2 npit=.2", ".50: cpit=-.28 npit=-.45 r=-.66,1.15,-.10 l=.66,1.15,-.10 hy=0", "1.15: cpit=-.25 npit=-.40", "1.5: end");
    /** A blow of its own besides the weapon: claws, horns, teeth, feet, wings. True if it starts one. */
    static boolean feat(Mob m, Actor o, double gap, double ux, double uz) {
        if (m.feat() > 0 || m.stun() > 0 || m.f.attack != null || m.f.act() != null || !m.m.ground() && !(m instanceof Fiend z && z.aloft)) return false; boolean bare = m.tool == null; int r = m.rnd.nextInt(10); double s = m.size();
        switch (m.kind) {
            case FOLK -> { /* the lizard folk: between two blows of their weapon they whirl round and strike with the tail, or bite, and the bite is poisonous */
                if (m.lizard() < 0) return false; int near = 0; for (Mob x : m.g.mobs) if (x != m && !x.dead() && x.dist(m) < 3.2 && (x == o || m.g.hostile(m, x))) near++;
                if (gap > 2 || r < 4) { m.feat(gap > 2 ? .4 : 1); return false; } if (r < (near > 1 ? 5 : 7)) { go(m, o, "lunge", LUNGE, .34, 0, 1.6, 1, 3, FANGS); double v = 1.4 + Math.max(0, gap - .7) * 3.2; m.m.vx(m.m.vx() + ux * v); m.m.vz(m.m.vz() + uz * v); return true; }
                m.feat(3 + m.rnd.nextDouble() * 3); m.spent(); m.f.play("whip", WHIP, Motion.ALL, 1); m.cry = .4; m.g.sound.at(m.voice(false), m.m.x(), m.m.y() + m.m.h() * .8, m.m.z(), .8, .9); m.g.later(.22, () -> m.g.sound.at("swing", m.m.x(), m.m.y() + .8, m.m.z(), .9, .55)); m.g.later(.36, () -> whip(m, o)); }
            case TROLL -> { if (gap > 1.5) return false; if (r < 6) go(m, o, "rake", RAKE, .32, .53, 1.7, .8, 4, CLAW); else go(m, o, "lunge", LUNGE, .34, 0, 1.6, 1.2, 4, BITE); } case BULL -> { if (gap > 1.7) return false; if (r < 5) go(m, o, "butt", BUTT, .38, 0, 1.8, 1.2, 10, RAM); else stamp(m, STAMP, .44, 3.4, 4); }
            case OGRE -> { if (gap > 3 || r < 5) { if (gap > 5 && gap < 14 && r < 2) { roar(m, "ogre"); return true; } m.feat(1.5); return false; } stamp(m, r < 8 ? STAMP : SLAM, r < 8 ? .44 : .47, 4, 5); } case GRUK -> { if (gap > 1.3 || r < 5) { m.feat(1); return false; } go(m, o, r < 8 ? "butt" : "lunge", r < 8 ? BUTT : LUNGE, .37, 0, 1.3, .9, 6, r < 8 ? RAM : BITE); }
            case DRAKE -> { if (gap > 2 || m instanceof Fiend z && z.aloft) return false; if (r < 5) go(m, o, "rake", RAKE, .32, .53, 1.6, .7, 4, CLAW); else { go(m, o, "buffet", BUFFET, .40, 0, 2.6, .5, 11, RAM); m.g.sound.at("flap", m.m.x(), m.m.y() + 1.4, m.m.z(), 1, .8); m.g.later(.36, () -> { if (m.dead()) return; double a = m.yaw(); for (int i = 0; i < 24; i++) { double b = a + m.rnd.nextGaussian() * .5, v = 5 + m.rnd.nextDouble() * 4; m.g.fx.add(Fx.PUFF, m.m.x() + Math.sin(a) * .7, m.m.y() + .3 + m.rnd.nextDouble() * 1.2, m.m.z() + Math.cos(a) * .7, Math.sin(b) * v, .4, Math.cos(b) * v, .28, .5, 0x58e0d8c8, 0, 0, 2.2); } }); } }
            case GUTTER -> { if (gap > 1.8 || r < 4) { m.feat(.8); return false; } go(m, o, "lunge", LUNGE, .33, 0, 1.4, .8, 3, BITE); m.m.vx(m.m.vx() + ux * 2.6); m.m.vz(m.m.vz() + uz * 2.6); } case GOLEM -> { if (gap > 2.4) return false; stamp(m, SLAM, .47, 4.4, 5); } case HAG -> { if (gap > 1.5) return false; go(m, o, "rake", RAKE, .32, .53, 1.5, .7, 3, CLAW); }
            case BONELING, SEXTON, SALT -> { if (gap > 1.1 || r < 6) { m.feat(1.4); return false; } go(m, o, "butt", BUTT, .38, 0, 1.3, .7, 5, RAM); } case WAX, TOLLKEEPER -> { if (gap > 3 || r < 6) { m.feat(2); return false; } stamp(m, SLAM, .47, 3.6, 4); } default -> { return false; }
        }
        return true;
    }
    /** One of these movements by its name, for tests. */ static Motion.Clip way(String n) { return switch (n) { case "rake" -> RAKE; case "butt" -> BUTT; case "stamp" -> STAMP; case "slam" -> SLAM; case "lunge" -> LUNGE; case "buffet" -> BUFFET; case "whip" -> WHIP; default -> ROAR; }; }
    private static void roar(Mob m, String sound) { m.feat(12); m.f.play("roar", ROAR, Motion.ALL, 1); m.cry = 1.2; m.haste(5); m.pause(1.1); m.g.sound.at(sound, m.m.x(), m.m.y() + m.m.h(), m.m.z(), 1, .8); m.g.later(.45, () -> m.g.shake(.3 * Math.max(0, 1 - m.dist(m.g.player.a) / 18))); }
    private static void stamp(Mob m, Motion.Clip c, double at, double r, double hurts) { m.feat(6 + m.rnd.nextDouble() * 4); m.spent(); m.f.play("stamp", c, Motion.ALL, 1); m.cry = .5; m.g.sound.at(m.voice(false), m.m.x(), m.m.y() + m.m.h() * .8, m.m.z(), .9, .85); m.g.later(at, () -> { if (m.stun() <= 0) quake(m, r, hurts); }); }
    private static void go(Mob m, Actor o, String name, Motion.Clip c, double first, double second, double reach, double part, double push, int kind) {
        m.feat(3 + m.rnd.nextDouble() * 3); m.spent(); m.f.play(name, c, Motion.ALL, 1); m.g.sound.at(m.voice(false), m.m.x(), m.m.y() + m.m.h() * .8, m.m.z(), .85, 1.05); m.g.sound.at("swing", m.m.x(), m.m.y() + 1, m.m.z(), .5, .8);
        for (double t : second > 0 ? new double[]{first, second} : new double[]{first}) m.g.later(t, () -> { if (m.dead() || m.stun() > 0 || o.dead() || !m.f.playing(name)) return; double dx = o.m.x() - m.m.x(), dz = o.m.z() - m.m.z(), d = Math.hypot(dx, dz) + 1e-6; if (d - o.m.w() - m.m.w() > reach || Math.abs(o.m.y() - m.m.y()) > m.m.h() || Math.cos(Actor.wrap(m.yawTo(o.m.x(), o.m.z()) - m.yaw())) < .35) return; blow2(m, o, dx / d, dz / d, part, push, kind); });
    }
    /** The tail comes round and sweeps away whoever stands near and means harm. */
    private static void whip(Mob m, Actor o) {
        if (m.dead() || m.stun() > 0 || !m.f.playing("whip")) return; List<Actor> l = new ArrayList<>(m.g.mobs); l.add(m.g.player.a); for (Actor x : l) { if (x == m || x.dead() || x != o && !m.g.hostile(m, x)) continue; double dx = x.m.x() - m.m.x(), dz = x.m.z() - m.m.z(), d = Math.hypot(dx, dz) + 1e-6; if (d - x.m.w() - m.m.w() > 1.9 || Math.abs(x.m.y() - m.m.y()) > 1.4) continue; blow2(m, x, dx / d, dz / d, .85, 9, RAM); }
        for (int i = 0; i < 22; i++) { double a = m.yaw() + i * .2856, d = 1.1 + m.rnd.nextDouble() * .9; m.g.fx.add(Fx.PUFF, m.m.x() + Math.sin(a) * d, m.m.y() + .12, m.m.z() + Math.cos(a) * d, Math.cos(a) * 2.2, .5, -Math.sin(a) * 2.2, .16, .45, 0x60d8ccb8, 0, 0, 1.8); }
    }
    private static void blow2(Mob m, Actor o, double ux, double uz, double part, double push, int kind) { if(!o.reachableFrom(m)) return; if (o.f != null && o.f.safe > 0) { m.g.dodged(o, m); return; } Actor.Blow b = new Actor.Blow(); b.by = m; b.dx = ux; b.dz = uz; b.dy = .2; b.push = push; b.lift = push > 6 ? 3 : 0; b.damage = (m.lizard() >= 0 ? 6 : m.kind.dmg) * m.force() * part; o.take(b); if (o.kind == Actor.Kind.HERO) m.g.shake(.35); if (kind == FANGS && !bloodless(o)) { if (o.poison() < 1) for (int i = 0; i < 10; i++) m.g.fx.add(m.g.fx.or("Poison", Fx.STAR), o.m.x(), o.m.y() + o.m.h() * .7, o.m.z(), m.rnd.nextGaussian(), .8, m.rnd.nextGaussian(), .10, .6, 0xffa0e050, 1, 2, 1); o.venom(m,6); } if (kind == CLAW || kind == BITE || kind == FANGS) { if (kind == CLAW) claws(m, ux, uz); else m.g.sound.at("chomp", o.m.x(), o.m.y() + 1, o.m.z(), .8, .9); if (kind == CLAW) o.bleeding(Math.max(o.bleeding(), 2)); } else m.g.sound.at("punch", o.m.x(), o.m.y() + 1, o.m.z(), 1, .7); }
    /** Nothing in them that could be poisoned. */ private static boolean bloodless(Actor o) { return switch (o.kind) { case GOLEM, BONELING, GARGOYLE, WRAITH, SEXTON, WAX, TOLLKEEPER -> true; default -> false; }; }
    private static void claws(Mob m, double ux, double uz) { double x = m.m.x() + ux * (m.m.w() + .55), z = m.m.z() + uz * (m.m.w() + .55), y = m.m.y() + m.m.h() * .6; int side = m.rnd.nextBoolean() ? 1 : -1; m.g.sound.at("claw", x, y, z, .8, .8); for (int i = -1; i <= 1; i++) for (int j = 0; j < 10; j++) { double t = j / 9.0 - .5, s = (t * 1.3 + i * .15) * side; m.g.fx.add(Fx.STAR, x + uz * s, y - t * .8 + i * .12, z - ux * s, ux * .5, -.3, uz * .5, .06, .2 + .01 * j, 0xffffe8d0, 3.4, 0, 0); } }
}
