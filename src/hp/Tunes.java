package hp;

import engine.audio.*;

/**
 * What is heard of the place itself: wind, birds, water and caves, far calls of animals that live there, and now and then music that fits where the hero is.
 * Music never goes round in circles: a piece swells up out of the quiet, is heard once, dies away, and for some minutes there is only the world itself.
 */
final class Tunes {
    private final Game g; private double t, callT = 12, moodT, water, beatT; private String mood = "tune_title", next = mood; private boolean wasDead;
    /** Seconds of nothing but the world until the next piece. */ double quiet = 2; private double enough, since = 999, still = 1, drift; private String playing;
    Tunes(Game g) { this.g = g; }
    /** The piece of music for this moment. */
    private String mood(boolean night, boolean cave) {
        if (g.state == Game.TITLE) return "tune_title"; if (g.battle > 0) { for (Mob m : g.mobs) if (!m.dead() && m.foe() && m.dist(g.player.a) < 45 && (m.role() == Dungeon.BOSS || m.kind == Actor.Kind.DRAGON || m.kind == Actor.Kind.QUEEN)) return "tune_boss"; return "tune_battle"; }
        if (g.delve.inside != null) return "tune_dungeon"; if (cave) return "tune_cave"; if (g.world.main.townAt(g.player.a.m.x(), g.player.a.m.z(), 6) != null) return night ? "tune_inn" : "tune_town"; return night ? "tune_night" : "tune_day";
    }
    /** The same moment, but told by music of its own if the player has put some there: the land the hero is in, a siege of a certain monster, the lizards' halls. */
    private String own(String m) { if (g.state != Game.PLAY) return m; if (g.places.here != null && g.places.here.site.type == Place.Type.DEEPWELL && !fight(m) && g.sound.knows("tune_deepwell")) return "tune_deepwell"; int b = g.world.biome(g.cam.x, g.cam.z); boolean open = m.equals("tune_day") || m.equals("tune_night"); if (open && b >= 0 && b < Gen.BIOMES.length) { String s = "tune_" + Music.key(Gen.BIOMES[b]); if (m.equals("tune_night") && Music.has(s + "night")) return s + "night"; if (Music.has(s)) return s; } if (m.equals("tune_boss")) for (Mob q : g.mobs) if (!q.dead() && q.foe() && q.dist(g.player.a) < 45 && Music.has("tune_" + Music.key(q.kind.model))) return "tune_" + Music.key(q.kind.model); return m; }
    void update(double dt, double cave, boolean under, double murmur, double roar) {
        Audio a = g.sound; Actor me = g.player.a; if (me.dead() != wasDead) { wasDead = me.dead(); if (wasDead) a.ui("lost", .8, 1); } boolean weak = !me.dead() && g.state == Game.PLAY && !g.creative && me.hp() <= Math.min(5, me.max() * .25); beatT -= dt; if (weak && beatT < 0) { beatT = .55 + me.hp() * .09; a.ui("heart", .8, 1); }
        t -= dt; if (t > 0 || g.state == Game.LOADING) return; t = .5; water += (murmur - water) * .4; double out = 1 - cave, high = Math.min(1, Math.max(0, (g.cam.y - Blocks.SEA - 30) / 150)); boolean night = g.sky.day < .3, morning = g.time > .19 && g.time < .30; int b = Math.max(0, g.world.biome(g.cam.x, g.cam.z)); drift += .5; double near = .85 + .30 * still, gust = .82 + .18 * Math.sin(drift * .061) + .12 * Math.sin(drift * .147 + 2), song = .80 + .20 * Math.sin(drift * .043 + 1) + .14 * Math.sin(drift * .111); boolean bare = b == 4 || b == 7 || b == 9 || b == 17, inside = g.delve.inside != null;
        a.loop("wind", "wind", under ? 0 : out * (.18 + high * .75 + (bare ? .15 : 0)) * near * gust, false); a.loop("life", morning ? "dawn" : night ? "night" : "birds", under ? 0 : out * (bare ? .10 : .55) * (1 - high) * near * song, false); a.loop("falls", "falls", under ? .1 : Math.min(1, roar * 1.3), false); a.loop("cave", inside ? "dungeon" : "cave", under ? 0 : cave * .6 * near * gust, false); a.loop("water", under ? "under" : b == 10 ? "sea" : "river", under ? .7 : water * .7, false);
        String m = own(mood(night, cave > .6)); if (!m.equals(next)) { next = m; moodT = 0; } moodT += .5; /* a step across a border is not a change of scene, a fight is */ if (!next.equals(mood) && (moodT > 4 || g.battle > 0 || g.state == Game.TITLE)) mood = next; music(a, .5);
        callT -= .5; if (callT < 0 && g.state == Game.PLAY && out > .7 && !under) { callT = 16 + g.rnd.nextDouble() * 34; call(b, night, morning); }
    }
    private double some(double a, double b) { return a + g.rnd.nextDouble() * (b - a); }
    /** How long the world is heard alone after a piece. */ private double pause(String m) { return switch (m) { case "tune_title" -> some(7, 14); case "tune_town", "tune_inn", "tune_deepwell" -> some(70, 170); case "tune_dungeon" -> some(60, 150); case "tune_cave" -> some(110, 260); case "tune_night" -> some(150, 330); default -> some(110, 280); }; }
    private static boolean fight(String m) { return m.equals("tune_battle") || m.equals("tune_boss"); }
    private void music(Audio a, double dt) {
        double left = a.left("music"); boolean on = left > 0, fight = fight(mood); if (g.state == Game.PLAY && !fight && g.choir.near(g.player.a, 55)) { /* the village makes its own music */ if (on) { if (!fading) end(a, 4, some(30, 70)); } else quiet = Math.max(quiet, 25); return; } quiet -= dt; since = on ? 0 : since + dt; still += ((on ? 0 : 1) - still) * .06;
        if (on) { enough -= dt; if (playing.equals(mood) || fight(playing) && fight || playing.equals("tune_day") && mood.equals("tune_night") || playing.equals("tune_night") && mood.equals("tune_day")) { if (left < 9 || enough < 0) end(a, fight ? 3 : 9, fight ? some(1, 3) : pause(mood)); } else end(a, fight ? 1.2 : g.state == Game.TITLE || playing.equals("tune_title") ? 3 : 7, fight ? 0 : fight(playing) ? some(45, 110) : some(20, 60)); return; }
        if (playing != null && !fight(playing) && !mood.equals(playing) && !fight && since > 45 && quiet > 25 && !mood.equals("tune_day") && !mood.equals("tune_night")) { quiet = some(5, 20); playing = null; } /* a town, a cave or a dungeon greets whoever comes in */
        if (quiet > 0 && !fight) return; if (a.track("music", land(mood), fight ? .85 : .7, fight ? 1.2 : g.state == Game.TITLE ? 2.5 : 8)) { playing = mood; enough = fight ? 999 : some(120, 210); fading = false; } else quiet = 5;
    }
    /** Pieces that belong to a land, played in turn with the ones for everywhere. */
    private String land(String m) { if (!m.equals("tune_day") && !m.equals("tune_night") || g.state != Game.PLAY) return m; int b = g.world.biome(g.cam.x, g.cam.z); String s = switch (b) { case 7, 9 -> "tune_snow"; case 4, 17 -> "tune_desert"; case 1, 2, 3, 6, 8, 16, 18 -> "tune_forest"; default -> null; }; return s != null && !Music.has(m) && g.sound.knows(s) && g.rnd.nextInt(5) < 3 ? s : m; }
    private boolean fading; private void end(Audio a, double seconds, double then) { if (fading) { if (fight(mood) && !fight(playing)) a.fade("music", 1); return; } fading = true; a.fade("music", seconds); quiet = seconds + then; }
    /** An animal calls from far away: one that really is there if there is one, else one that lives in this land. */
    private void call(int b, boolean night, boolean morning) {
        for (Mob m : g.mobs) if (!m.dead() && m.dist(g.player.a) > 18) { if (night && m.kind == Actor.Kind.WOLF) { far("howl", m.m.x(), m.m.y() + 1, m.m.z()); return; } if (morning && m.kind == Actor.Kind.HEN) { far("rooster", m.m.x(), m.m.y() + 1, m.m.z()); return; } if (!night && m.kind == Actor.Kind.DEER && g.rnd.nextInt(3) == 0) { far("elk", m.m.x(), m.m.y() + 1, m.m.z()); return; } }
        boolean wood = b == 1 || b == 2 || b == 3 || b == 8 || b == 16, wet = b == 14 || b == 6 || water > .25, cold = b == 7 || b == 9; String s = night ? wood ? g.rnd.nextInt(3) == 0 ? "howl" : "owl" : wet ? "frog" : cold ? "howl" : null : wood || cold || b == 15 || b == 17 ? "raven" : null; if (s == null) return; double w = g.rnd.nextDouble() * Math.PI * 2, d = s.equals("howl") ? 55 : 24 + g.rnd.nextDouble() * 14; far(s, g.cam.x + Math.cos(w) * d, g.cam.y + 5, g.cam.z + Math.sin(w) * d);
    }
    private void far(String s, double x, double y, double z) { double dx = x - g.cam.x, dz = z - g.cam.z, d = Math.hypot(dx, dz), k = d > 40 ? 40 / d : 1; g.sound.at(s, g.cam.x + dx * k, y, g.cam.z + dz * k, 1, .94 + g.rnd.nextDouble() * .12); }
}
