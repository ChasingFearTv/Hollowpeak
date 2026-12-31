package hp;
import engine.anim.*; import engine.anim.Face.Feel; import java.util.*;

/** What people feel, where they look and how they react to what happens around them. */
final class Moods {
    /** Below zero: how bare the hero stands in the cold. */ private static double chill, chillAt;

    static void hero(Game g, Actor a, double dt) {
        Face f = a.face; Player p = g.player; Actor foe = p.lockedFoe() ? p.lock : null; double best = 16; if (foe == null || foe.dead()) { foe = null; for (Mob m : g.mobs) if (!m.dead() && m.foe() && m.target() == a && m.dist(a) < best) { best = m.dist(a); foe = m; } } double[] e = a.eye(); double v = Math.hypot(a.m.vx(), a.m.vz()); boolean fight = foe != null || p.combat > 2, under = g.space.medium(e[0], e[1], e[2]) == 1; chillAt -= dt; if (chillAt < 0) { chillAt = 2; int n = 0; for (Wear w : a.worn) if (w != null) n++; chill = g.warmth(a.m.x(), a.m.z()) < -.55 && g.space.medium(a.m.x(), a.m.y(), a.m.z()) != 2 ? 3 - n : 0; }
        f.mood(a.hp() < a.max() * .28 ? Feel.PAIN : under ? Feel.HOLD : a.burning() > 0 ? Feel.FEAR : a.f.tired > 0 || a.f.stamina < a.f.maxStamina * .16 ? Feel.TIRED : a.frozen() > 0 || chill > 0 && !fight ? Feel.COLD : fight ? Feel.FIERCE : a.bleeding() > 0 ? Feel.PAIN : Feel.CALM);
        if (a.f.attack != null && a.swingSeen != a.f.swing) { a.swingSeen = a.f.swing; f.feel(a.f.attack.heavy ? Feel.SHOUT : Feel.EFFORT, a.f.attack.heavy ? .45 : .22, 1, .04); } if (a.f.guard) f.feel(Feel.EFFORT, .1, .7, .08); if (!a.m.ground() && a.m.vy() < -12 && !p.gliding && !under) f.feel(Feel.FEAR, .25); if (p.gliding) f.feel(a.age() % 9 < 5 ? Feel.JOY : Feel.GLAD, .2, .8, .3); if (p.climbing && v < 3) f.feel(Feel.EFFORT, .15, .45, .3);
        double cx = Math.sin(p.yaw) * Math.cos(p.pitch), cy = Math.sin(p.pitch), cz = -Math.cos(p.yaw) * Math.cos(p.pitch), front = Math.sin(a.yaw()) * cx + Math.cos(a.yaw()) * cz; Game.Drop gem = null; if (foe == null && g.talking == null) for (Game.Drop d : g.drops) if (Rarity.of(d.s).ordinal() >= 2 && Math.abs(d.x() - a.m.x()) + Math.abs(d.z() - a.m.z()) < 5) gem = d; boolean seen = front < -.35 && !p.first && v < .5;
        if (g.talking != null) a.watch(g.talking); else if (foe != null) a.watch(foe); else if (gem != null && front > -.3) { a.watch(gem.x(), gem.y() + .2, gem.z()); if (Rarity.of(gem.s).ordinal() >= 3) f.feel(Feel.AWE, .4); } else if (seen) a.watch(g.cam.x, g.cam.y, g.cam.z); else if (front > .1) a.watch(e[0] + cx * 20, e[1] + cy * 14, e[2] + cz * 20); else a.watch(null);
        // Let quiet breathing carry the idle. Keep the facial reaction and cold-weather exception.
        boolean still = v < .2 && a.m.ground() && !fight && !a.f.busy() && !a.f.guard && !a.f.aiming
            && !g.build.on && g.talking == null && !under && p.boat == null && !a.sitting();
        if (!still && a.f.playing(Gesture.WARM.name())) a.f.stopPlay();
        a.idle = still ? a.idle + dt : 0;
        if (a.idle > a.idleAt && a.f.act() == null) {
            a.idle = 0; a.idleAt = 22 + a.rnd.nextDouble() * 16;
            if (chill > 0) a.act(Gesture.WARM);
            else if (seen) f.feel(a.rnd.nextBoolean() ? Feel.GLAD : Feel.CURIOUS, 1.6);
        }
    }

    static void folk(Game g, Mob m, double dt) {
        Face f = m.face; Actor p = g.player.a; double d = m.dist(p); boolean night = g.time < .23 || g.time > .80; f.mood(m.flee() > 0 ? Feel.FEAR : m.hp() < m.max() * .35 ? Feel.PAIN : m.trust() < 0 ? Feel.ANGRY : night ? Feel.SLEEPY : m.nature); Actor foe = null; if (m.flee() > 0) for (Mob o : g.mobs) if (o.foe() && !o.dead() && o.dist(m) < 13) { foe = o; break; } if (m.flee() > 0 && foe == null && d < 13) foe = p;
        if (foe != null) { if (Math.sin(m.age() * 1.9) > .2) m.watch(foe); else m.watch(null); } else if (g.talking == m) m.watch(p); else if (m.mate() != null && m.chatting()) { if (Math.sin(m.age() * .8 + m.hx()) > -.75) m.watch(m.mate()); else m.watch(null); } else if (d < 6.5 && !p.dead() && Math.sin(m.age() * .55 + m.hz()) > -.45) m.watch(p); else m.watch(null);
        m.idle -= dt; if (m.idle > 0 || d > 14) return; m.idle = .5; if (m.flee() > 0 || m.f.act() != null || p.dead()) return;
        for (Mob o : g.mobs) if (o.dead() && o.dieAge() < 8 && o.dist(m) < 8 && m.mourned != o) { m.mourned = o; if (o.kind == Actor.Kind.FOLK) { m.cry("sob", 1); m.act(Gesture.CRY); } else if (o.foe()) { m.cry("gasp", .8); m.act(Gesture.GASP); } return; }
        if (d < 6 && g.talking != m && m.trust() >= 0) { int best = g.player.tool() == null ? 0 : g.player.tool().rarity.ordinal(); for (Wear w : p.worn) if (w != null) best = Math.max(best, w.rarity.ordinal()); if (best >= 3 && g.clock > m.amazed) { m.amazed = g.clock + 70 + m.rnd.nextDouble() * 60; m.tell("awe", "gasp", .8); m.act(best == 4 ? Gesture.ADMIRE : Gesture.GASP); if (best == 3) f.feel(Feel.AWE, 2.5); } else if (p.hp() < p.max() * .4) { f.feel(Feel.WORRY, 1.5); if (g.clock > m.amazed) { m.amazed = g.clock + 60; m.tell("warn", null, .9); } } }
    }
    /** What two villagers talk about: a joke, gossip, bad news, business, a quarrel, or something sweet. Each line: what the teller does, what the listener does, how both end it. */
    private static final Gesture[][][] TOPICS = {{{Gesture.TALK, Gesture.EXPLAIN, Gesture.GIGGLE}, {Gesture.NOD, Gesture.GIGGLE, Gesture.LAUGH}, {Gesture.LAUGH, Gesture.LAUGH}}, {{Gesture.EXPLAIN, Gesture.TALK, Gesture.GIGGLE}, {Gesture.GASP, Gesture.NOD, Gesture.GIGGLE}, {Gesture.GIGGLE, Gesture.GASP}}, {{Gesture.SHAKE, Gesture.TALK, Gesture.SHRUG}, {Gesture.SHAKE, Gesture.NOD, Gesture.GASP}, {Gesture.CRY, Gesture.SHAKE}}, {{Gesture.POINT, Gesture.EXPLAIN, Gesture.TALK}, {Gesture.THINK, Gesture.NOD, Gesture.SCRATCH}, {Gesture.GREET, Gesture.GREET}}, {{Gesture.FUME, Gesture.POINT, Gesture.TALK}, {Gesture.SHAKE, Gesture.FUME, Gesture.SHRUG}, {Gesture.FUME, Gesture.SHRUG}}, {{Gesture.SHY, Gesture.TALK, Gesture.GIGGLE}, {Gesture.SHY, Gesture.NOD, Gesture.GIGGLE}, {Gesture.SHY, Gesture.ADMIRE}}, {{Gesture.TALK, Gesture.POINT, Gesture.EXPLAIN}, {Gesture.NOD, Gesture.THINK, Gesture.CLAP}, {Gesture.CLAP, Gesture.WAVE}}};
    private static final Feel[][] TONES = {{Feel.GLAD, Feel.GLAD}, {Feel.CURIOUS, Feel.AWE}, {Feel.SAD, Feel.WORRY}, {Feel.CURIOUS, Feel.THINK}, {Feel.ANGRY, Feel.DISGUST}, {Feel.FOND, Feel.FOND}, {Feel.GLAD, Feel.CURIOUS}}; static final int KINDS = TOPICS.length;
    /** One beat of a conversation: speaking or listening, and laughing or parting at the end. */
    static boolean chat(Mob m, boolean speaks, int topic, boolean end) { Gesture[][] t = TOPICS[topic]; Gesture k = end ? t[2][speaks ? 0 : 1] : t[speaks ? 0 : 1][m.rnd.nextInt(3)]; m.act(k); if (g(m).voices.turn(m, topic, end)) { m.face.feel(TONES[topic][speaks ? 0 : 1], k.seconds * .8); return true; } if (speaks && !end) { m.say(k.seconds * .9); m.face.feel(TONES[topic][0], k.seconds); m.cry("folk", .5); } else if (!end) m.face.feel(TONES[topic][1], k.seconds * .8); if (k == Gesture.LAUGH || k == Gesture.GIGGLE) m.cry("laugh", k == Gesture.LAUGH ? .7 : .35); if (k == Gesture.CRY) m.cry("sob", .6); if (k == Gesture.GASP) m.cry("gasp", .5); return false; }
    private static Game g(Mob m) { return m.g; }
}
