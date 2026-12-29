package hp;

import static engine.audio.Synth.*;

import engine.audio.*;
import engine.core.Jobs;

/** Every sound and tune in the game, made in code when the game starts. */
final class Sounds {
    private static void s(Jobs j, Audio a, String name, double len, double peak, java.util.function.Function<Synth, Wave> f) { if (!has(name)) j.submit(30, () -> a.define(name, render(len, peak, f.apply(new Synth(name.hashCode()))))); }
    /** A voice: a buzzing tone shaped by two throat filters. */
    private static Wave voice(Wave hz, double f1, double f2, Wave env) { Wave src = tone(hz, 2), a = band(src, f1, .18), b = band(tone(hz, 2), f2, .22); return t -> (a.at(t) + b.at(t) * .6) * env.at(t); }
    private static Wave ring(double base, double[] part, double fall) { Wave[] w = new Wave[part.length]; for (int i = 0; i < w.length; i++) w[i] = tone(base * part[i], 0); return t -> { double v = 0; for (int i = 0; i < w.length; i++) v += w[i].at(t) * fall(t, fall * (1 + i * .5)) / (1 + i * .6); return v; }; }

    private static java.util.Set<String> real = java.util.Set.of();
    /** Is there a recording for this name (or for its woman's and man's voice)? */ private static boolean has(String n) { return real.contains(n) || real.contains(n + "_f"); }
    /** Loads the recordings in res/sounds (name.number.qoa, made by tools/snd; where they come from is written in CREDITS.txt). Long ones are read while they play. Whatever has no recording is drawn. */
    static void load(Jobs j, Audio a) {
        java.util.TreeMap<String, java.util.List<java.nio.file.Path>> m = new java.util.TreeMap<>(); java.nio.file.Path dir = engine.gfx.Gpu.res.resolve("sounds"); if (java.nio.file.Files.isDirectory(dir)) try (java.util.stream.Stream<java.nio.file.Path> f = java.nio.file.Files.list(dir)) { f.sorted().forEach(p -> { String n = p.getFileName().toString(); if (n.endsWith(".qoa") && !n.equals("tune_town.2.qoa")) m.computeIfAbsent(n.substring(0, n.indexOf('.')), k -> new java.util.ArrayList<>()).add(p); }); } catch (java.io.IOException e) { engine.core.Log.info("cannot read the sounds: " + e); }
        for (var e : m.entrySet()) { java.util.List<java.nio.file.Path> l = e.getValue(); if (LONG.contains(e.getKey()) || e.getKey().startsWith("tune_") || e.getKey().startsWith("choir_")) { a.stream(e.getKey(), l.toArray(new java.nio.file.Path[0])); continue; } j.submit(28, () -> { try { short[][] s = new short[l.size()][]; for (int i = 0; i < s.length; i++) { Qoa q = Qoa.open(java.nio.file.Files.readAllBytes(l.get(i))); s[i] = q.all(); if (q.channels == 2) { short[] o = new short[s[i].length / 2]; for (int k = 0; k < o.length; k++) o[k] = (short) ((s[i][k * 2] + s[i][k * 2 + 1]) / 2); s[i] = o; } } a.define(e.getKey(), s); } catch (Exception x) { engine.core.Log.info("cannot read the sound " + e.getKey() + ": " + x); } }); }
        Music.load(j, a, m); real = java.util.Set.copyOf(m.keySet()); drawn(j, a); engine.core.Log.info(m.size() + " sounds from recordings");
    }
    static final java.util.Set<String> LONG = java.util.Set.of("wind", "birds", "dawn", "night", "cave", "dungeon", "river", "falls", "sea", "under");
    /** The drawn sounds: they stand in for a recording that is missing. */
    static void drawn(Jobs j, Audio a) {
        // footsteps and landing
        s(j, a, "step_grass", .16, .5, y -> { Wave n = y.noise(t -> 1500 - t * 5000, .8, 1), m = y.noise(3800, .9, 1); return t -> n.at(t) * hump(t, .02, .13) + m.at(t) * .4 * hump(t - .03, .02, .09); });
        s(j, a, "step_stone", .12, .5, y -> { Wave n = y.noise(2100, .35, 1), b = tone(150, 0); return t -> n.at(t) * fall(t, 60) + b.at(t) * fall(t, 45) * .6; });
        s(j, a, "step_wood", .14, .55, y -> { Wave n = y.noise(700, .3, 1), b = tone(t -> 190 - t * 300, 0); return t -> n.at(t) * fall(t, 50) + b.at(t) * fall(t, 34) * .9; });
        s(j, a, "step_sand", .2, .4, y -> { Wave n = y.noise(t -> 2600 - t * 8000, 1, 1); return t -> n.at(t) * hump(t, .04, .18); });
        s(j, a, "step_snow", .2, .45, y -> { Wave n = y.noise(1100, .5, 1); return t -> n.at(t) * hump(t, .05, .18) * (.6 + .4 * Math.sin(t * 420)); });
        s(j, a, "land", .3, .8, y -> { Wave n = y.noise(500, .7, 0), b = tone(t -> 110 - t * 160, 0); return t -> n.at(t) * fall(t, 20) + b.at(t) * fall(t, 16); });
        s(j, a, "splash", .8, .7, y -> { Wave n = y.noise(t -> 900 + 2200 * fall(t, 6), .7, 1), m = y.noise(5000, .8, 1); return t -> n.at(t) * hump(t, .03, .7) + m.at(t) * .4 * hump(t - .08, .08, .6); });
        // blades and blows
        s(j, a, "swing", .28, .5, y -> { Wave n = y.noise(t -> 600 + 2600 * hump(t, .12, .26), .35, 1); return t -> n.at(t) * hump(t, .11, .26); });
        s(j, a, "bigswing", .45, .7, y -> { Wave n = y.noise(t -> 260 + 1100 * hump(t, .2, .42), .3, 1); return t -> n.at(t) * hump(t, .19, .43); });
        s(j, a, "hit", .28, .9, y -> { Wave n = y.noise(t -> 1400 * fall(t, 12) + 200, .6, 0), m = y.noise(4200, .5, 1), b = tone(t -> 160 - t * 300, 0); return t -> n.at(t) * fall(t, 18) + m.at(t) * fall(t, 45) * .7 + b.at(t) * fall(t, 18) * .8; });
        s(j, a, "smash", .4, .95, y -> { Wave n = y.noise(420, .6, 0), b = tone(t -> 120 * fall(t, 3), 0), k = y.noise(1600, .4, 1); return t -> n.at(t) * fall(t, 12) + b.at(t) * fall(t, 9) + k.at(t) * fall(t, 50) * .6; });
        s(j, a, "punch", .2, .8, y -> { Wave n = y.noise(900, .6, 0), b = tone(t -> 170 - t * 400, 0); return t -> n.at(t) * fall(t, 32) + b.at(t) * fall(t, 24); });
        s(j, a, "slice", .4, .8, y -> { Wave n = y.noise(t -> 5200 - t * 9000, .3, 1), w = y.noise(700, .5, 0); return t -> n.at(t) * fall(t, 13) + w.at(t) * hump(t - .06, .05, .25); });
        s(j, a, "clang", .5, .8, y -> { Wave r = ring(740, new double[]{1, 2.32, 3.87, 5.1, 6.8}, 9), n = y.noise(5000, .5, 1); return t -> r.at(t) + n.at(t) * fall(t, 60); });
        s(j, a, "parry", .9, .95, y -> { Wave r = ring(1180, new double[]{1, 1.51, 2.76, 4.07, 5.4}, 5), n = y.noise(6000, .5, 1); return t -> r.at(t) + n.at(t) * fall(t, 45); });
        s(j, a, "slowtime", .9, .7, y -> { Wave b = tone(t -> 520 * fall(t, 1.8) + 60, 0), n = y.noise(t -> 3000 * fall(t, 3) + 100, .4, 1); return t -> b.at(t) * hump(t, .05, .85) + n.at(t) * .5 * hump(t, .02, .6); });
        s(j, a, "cloth", .35, .5, y -> { Wave n = y.noise(t -> 1800 + 900 * Math.sin(t * 40), .5, 1); return t -> n.at(t) * (hump(t, .05, .16) + .7 * hump(t - .14, .05, .18)); });
        /* magic */
        s(j, a, "spell_bolt", .45, .7, y -> { Wave b = tone(t -> 1500 * fall(t, 6) + 300, 1), n = y.noise(t -> 5000 * fall(t, 5) + 600, .3, 1); return t -> b.at(t) * hump(t, .02, .3) * .6 + n.at(t) * hump(t, .03, .4) * .7; });
        s(j, a, "spell_fire", .8, .85, y -> { Wave n = y.noise(t -> 500 + 1700 * hump(t, .12, .5), .5, 0), m = y.noise(2600, .7, 1), b = tone(t -> 90 + 60 * fall(t, 4), 0); return t -> n.at(t) * hump(t, .10, .7) + m.at(t) * .35 * hump(t, .05, .6) * (.6 + .4 * Math.sin(t * 90)) + b.at(t) * .5 * hump(t, .06, .5); });
        s(j, a, "spell_soft", 1.6, .6, y -> { double[] n = {659.3, 880, 1174.7, 1568}; Wave[] w = new Wave[4]; for (int i = 0; i < 4; i++) w[i] = ring(n[i], new double[]{1, 2.01, 3.5}, 3); return t -> { double v = 0; for (int i = 0; i < 4; i++) if (t > i * .07) v += w[i].at(t - i * .07) * .8; return v * Math.min(1, t * 20); }; });
        s(j, a, "spell_frost", 1.2, .8, y -> { Wave n = y.noise(t -> 7000 * fall(t, 1.5) + 800, .2, 1), r = ring(2093, new double[]{1, 1.41, 2.2, 3.1}, 5), q = ring(1567, new double[]{1, 1.6, 2.7}, 4); return t -> n.at(t) * hump(t, .06, 1) * .6 + r.at(t) * .5 + (t > .09 ? q.at(t - .09) * .5 : 0); });
        s(j, a, "spell_thunder", 1.3, .95, y -> { Wave n = y.noise(t -> 6000 * fall(t, 14) + 300, .6, 0), c = y.noise(5200, .8, 1), l = y.noise(180, .7, 0); return t -> c.at(t) * fall(t, 30) + n.at(t) * fall(t, 6) * (.7 + .3 * Math.sin(t * 220)) + l.at(t) * hump(t, .15, 1.2) * .9; });
        s(j, a, "spell_blink", .6, .7, y -> { Wave b = tone(t -> 300 + 2600 * t * t * 4, 1), n = y.noise(t -> 1200 + 6000 * t, .3, 1); return t -> b.at(t) * hump(t, .22, .42) * .5 + n.at(t) * hump(t, .25, .5); });
        s(j, a, "spell_boom", 1.2, 1, y -> { Wave n = y.noise(t -> 1800 * fall(t, 5) + 120, .7, 0), b = tone(t -> 84 * fall(t, 1.6) + 26, 0), c = y.noise(3400, .8, 1); return t -> n.at(t) * fall(t, 4.5) + b.at(t) * fall(t, 3.4) * 1.1 + c.at(t) * fall(t, 22) * .5; });
        s(j, a, "lock", .12, .35, y -> { Wave b = tone(t -> t < .05 ? 880 : 1320, 1); return t -> b.at(t) * hump(t, .01, .11); });
        s(j, a, "thud", .25, .7, y -> { Wave n = y.noise(300, .8, 0), b = tone(t -> 90 - t * 120, 0); return t -> n.at(t) * fall(t, 22) + b.at(t) * fall(t, 18); });
        // digging and building
        s(j, a, "dig_stone", .16, .7, y -> { Wave r = ring(1650, new double[]{1, 1.62, 2.41}, 55), n = y.noise(1300, .5, 1); return t -> r.at(t) * .5 + n.at(t) * fall(t, 42); });
        s(j, a, "dig_soil", .18, .6, y -> { Wave n = y.noise(t -> 900 - t * 2600, .7, 1); return t -> n.at(t) * hump(t, .02, .16); });
        s(j, a, "dig_wood", .18, .75, y -> { Wave n = y.noise(1000, .35, 1), b = tone(t -> 260 - t * 500, 1); return t -> n.at(t) * fall(t, 38) + b.at(t) * fall(t, 30) * .7; });
        s(j, a, "dig_leaf", .2, .4, y -> { Wave n = y.noise(4200, .8, 1); return t -> n.at(t) * hump(t, .04, .18) * (.6 + .4 * Math.sin(t * 260)); });
        s(j, a, "break", .32, .8, y -> { Wave n = y.noise(t -> 1300 - t * 2800, .5, 1), m = y.noise(2800, .5, 1); return t -> n.at(t) * fall(t, 14) + m.at(t) * (fall(t, 40) + fall(t - .06, 40) + fall(t - .11, 40)) * .5; });
        s(j, a, "place", .14, .6, y -> { Wave n = y.noise(800, .5, 1), b = tone(t -> 240 - t * 500, 0); return t -> n.at(t) * fall(t, 45) + b.at(t) * fall(t, 32); });
        s(j, a, "tree", 1.9, .95, y -> { Wave c = y.noise(1100, .25, 1), l = y.noise(3400, .8, 1), b = tone(t -> 75 - t * 10, 0), n = y.noise(300, .7, 0); return t -> { double v = 0; for (int i = 0; i < 6; i++) v += fall(t - .1 * i * i * .55, 55); return c.at(t) * v + l.at(t) * hump(t - .2, .9, 1.5) * .5 + (b.at(t) + n.at(t) * 1.4) * fall(t - 1.15, 7); }; });
        s(j, a, "crumble", 1.2, .9, y -> { Wave n = y.noise(420, .5, 0), m = y.noise(1500, .4, 1); return t -> { double v = 0; for (int i = 0; i < 9; i++) v += fall(t - .09 * i - (i % 3) * .03, 26) * (1 - i * .08); return n.at(t) * v + m.at(t) * v * .6; }; });
        s(j, a, "door", .35, .55, y -> { Wave c = tone(t -> 260 + 90 * Math.sin(t * 21), 2), n = y.noise(600, .5, 1); Wave f = band(c, 900, .2); return t -> f.at(t) * hump(t, .1, .25) * .5 + n.at(t) * fall(t - .24, 40); });
        s(j, a, "chest", .35, .55, y -> { Wave n = y.noise(700, .4, 1), b = tone(t -> 170 + t * 220, 1); return t -> n.at(t) * fall(t, 30) + b.at(t) * hump(t, .1, .3) * .5; });
        s(j, a, "pluck", 1.4, .45, y -> { Wave r = ring(330, new double[]{1, 2, 3.01, 4.02, 5.05}, 3.2), n = y.noise(2600, .5, 1); return t -> r.at(t) * Math.min(1, t * 400) + n.at(t) * fall(t, 120) * .3; });
        s(j, a, "clink", .5, .5, y -> { Wave r = ring(1480, new double[]{1, 2.71, 4.6}, 11), n = y.noise(4200, .5, 1); return t -> r.at(t) + n.at(t) * fall(t, 90) * .7; });
        s(j, a, "bell", 3.2, .9, y -> { Wave r = ring(392, new double[]{.5, 1, 1.19, 1.5, 2, 2.66, 3.01, 4.1}, 1.5), n = y.noise(3000, .5, 1); return t -> r.at(t) * Math.min(1, t * 300) + n.at(t) * fall(t, 70) * .4; });
        s(j, a, "gate", 1.1, .8, y -> { Wave r = ring(210, new double[]{1, 1.7, 2.9}, 6), n = y.noise(700, .5, 1), m = y.noise(1900, .3, 1); return t -> { double v = 0; for (int i = 0; i < 7; i++) v += fall(t - .12 * i, 40); return m.at(t) * v * .5 + (t > .84 ? r.at(t - .84) * .8 + n.at(t - .84) * fall(t - .84, 20) : 0); }; });
        s(j, a, "bubble", .6, .4, y -> { Wave b = tone(t -> 180 + 420 * (t * 4.2 % 1), 0); return t -> b.at(t) * Math.pow(Math.sin(Math.PI * (t * 4.2 % 1)), 2) * fall(t, 2.5); });
        s(j, a, "hammer", 1.1, .9, y -> { Wave r = ring(920, new double[]{1, 2.7, 4.1, 5.9}, 14), q = ring(1010, new double[]{1, 2.7, 4.1, 5.9}, 12), u = ring(1240, new double[]{1, 2.7, 4.1, 5.9}, 7), n = y.noise(4000, .5, 1); return t -> (t < .28 ? r.at(t) : t < .56 ? q.at(t - .28) : u.at(t - .56)) + n.at(t) * (fall(t, 70) + fall(t - .28, 70) + fall(t - .56, 70)); });
        s(j, a, "fire", .6, .5, y -> { Wave n = y.noise(t -> 500 + 900 * hump(t, .1, .5), .7, 1), c = y.noise(3000, .4, 1); return t -> n.at(t) * hump(t, .06, .55) + c.at(t) * (fall(t - .12, 80) + fall(t - .3, 80)) * .7; });
        // guns
        s(j, a, "shot_pistol", .6, .95, y -> { Wave n = y.noise(t -> 5200 * fall(t, 14) + 300, .7, 0), b = tone(t -> 190 * fall(t, 9) + 40, 0), c = y.noise(6000, .6, 1); return t -> n.at(t) * fall(t, 13) + b.at(t) * fall(t, 13) + c.at(t) * fall(t, 90); });
        s(j, a, "shot_rifle", .9, .98, y -> { Wave n = y.noise(t -> 4200 * fall(t, 9) + 220, .7, 0), b = tone(t -> 150 * fall(t, 7) + 35, 0), c = y.noise(5200, .6, 1); return t -> n.at(t) * fall(t, 7.5) + b.at(t) * fall(t, 10) + c.at(t) * fall(t, 80); });
        s(j, a, "shot_scatter", 1.1, 1, y -> { Wave n = y.noise(t -> 3000 * fall(t, 7) + 160, .7, 0), b = tone(t -> 120 * fall(t, 6) + 30, 0); return t -> n.at(t) * fall(t, 6) + b.at(t) * fall(t, 7) * 1.2; });
        s(j, a, "empty", .08, .4, y -> { Wave n = y.noise(3200, .3, 1); return t -> n.at(t) * fall(t, 90); });
        s(j, a, "reload", .7, .55, y -> { Wave n = y.noise(2400, .3, 1), b = tone(420, 1); return t -> n.at(t) * (fall(t, 70) + fall(t - .3, 60) * hump(t - .29, .001, 1) + fall(t - .52, 55)) + b.at(t) * (fall(t - .52, 60)) * .5; });
        s(j, a, "ricochet", .4, .4, y -> { Wave b = tone(t -> 2600 - t * 3400, 0), n = y.noise(2400, .4, 1); return t -> b.at(t) * fall(t, 12) * .5 + n.at(t) * fall(t, 50); });
        // creatures
        s(j, a, "sheep", .75, .7, y -> voice(t -> 340 + 16 * Math.sin(t * 50) - t * 60, 820, 1750, t -> hump(t, .08, .7) * (.65 + .35 * Math.sin(t * 50))));
        s(j, a, "boar", .5, .8, y -> { Wave v = voice(t -> 82 + 18 * Math.sin(t * 34), 340, 900, t -> hump(t, .06, .45) * (.6 + .4 * Math.sin(t * 74))), n = y.noise(700, .4, 1); return t -> v.at(t) + n.at(t) * hump(t, .06, .4) * .35; });
        s(j, a, "hen", .5, .5, y -> voice(t -> 560 + (t > .25 ? 260 : 0) + 30 * Math.sin(t * 70), 1100, 2300, t -> hump(t, .02, .1) + hump(t - .13, .02, .1) + hump(t - .26, .03, .22)));
        s(j, a, "deer", .5, .5, y -> voice(t -> 480 + 260 * hump(t, .15, .5), 900, 2100, t -> hump(t, .08, .45)));
        s(j, a, "cow", 1.5, .8, y -> voice(t -> 128 + 34 * hump(t, .5, 1.4) - (t > 1 ? (t - 1) * 60 : 0), 330, 760, t -> hump(t, .22, 1.4)));
        s(j, a, "pig", .55, .7, y -> { Wave v = voice(t -> 190 + 50 * Math.sin(t * 24), 560, 1350, t -> hump(t, .04, .2) + hump(t - .24, .04, .26)), n = y.noise(1300, .4, 1); return t -> v.at(t) * (.6 + .4 * Math.sin(t * 190)) + n.at(t) * (hump(t, .04, .2) + hump(t - .24, .04, .26)) * .5; });
        s(j, a, "sniff", .4, .16, y -> { Wave n = y.noise(3400, .5, 1); return t -> n.at(t) * (hump(t, .02, .08) + hump(t - .13, .02, .08) + hump(t - .24, .02, .1)); });
        s(j, a, "squeak", .3, .55, y -> voice(t -> 1300 + 500 * hump(t, .05, .25), 2300, 3600, t -> hump(t, .02, .26)));
        s(j, a, "horse", 1.3, .75, y -> { Wave n = y.noise(1500, .6, 1); Wave v = voice(t -> 820 - 420 * t + 60 * Math.sin(t * 78) * Math.min(1, t * 3), 1100, 2500, t -> hump(t, .12, 1.15) * (.7 + .3 * Math.sin(t * 78))); return t -> v.at(t) + n.at(t) * hump(t - .85, .1, .4) * .6; });
        s(j, a, "donkey", 1.7, .75, y -> { Wave hee = voice(t -> 560 + 60 * Math.sin(t * 60), 1200, 2500, t -> hump(t, .08, .42) + hump(t - .86, .08, .36)), haw = voice(t -> 205 + 14 * Math.sin(t * 90), 620, 1250, t -> hump(t - .42, .06, .40) + hump(t - 1.2, .06, .44)); return t -> hee.at(t) * .8 + haw.at(t); });
        s(j, a, "camel", 1.4, .7, y -> { Wave v = voice(t -> 112 + 30 * Math.sin(t * 5) + 14 * Math.sin(t * 88), 430, 980, t -> hump(t, .3, 1.3) * (.65 + .35 * Math.sin(t * 52))); return v; });
        s(j, a, "gator", 1.2, .8, y -> { Wave v = voice(t -> 52 + 8 * Math.sin(t * 7), 260, 640, t -> hump(t, .2, 1.1) * (.5 + .5 * Math.sin(t * 118))), n = y.noise(2600, .6, 1); return t -> v.at(t) + n.at(t) * hump(t - .1, .3, 1) * .3; });
        s(j, a, "bear", 1.5, .95, y -> { Wave v = voice(t -> 92 + 50 * hump(t, .35, 1.3), 480, 1050, t -> hump(t, .18, 1.35) * (.55 + .45 * Math.sin(t * 132))), n = y.noise(620, .5, 1); return t -> v.at(t) + n.at(t) * hump(t, .2, 1.3) * .5; });
        s(j, a, "cat", 1.1, .9, y -> { Wave v = voice(t -> 150 + 190 * hump(t, .2, .9), 700, 1600, t -> hump(t, .1, 1) * (.55 + .45 * Math.sin(t * 205))), n = y.noise(1900, .5, 1); return t -> v.at(t) + n.at(t) * hump(t, .12, .9) * .45; });
        s(j, a, "ogre", 1.1, .95, y -> { Wave v = voice(t -> 62 + 26 * hump(t, .3, .9), 360, 820, t -> hump(t, .14, .95) * (.6 + .4 * Math.sin(t * 96))), n = y.noise(420, .5, 1); return t -> v.at(t) + n.at(t) * hump(t, .15, .9) * .4; });
        s(j, a, "troll", 1.0, .9, y -> { Wave v = voice(t -> 96 - 34 * t + 10 * Math.sin(t * 23), 640, 1250, t -> hump(t, .10, .9) * (.5 + .5 * Math.sin(t * 118))), n = y.noise(900, .6, 1); return t -> v.at(t) + n.at(t) * hump(t, .1, .8) * .35; });
        s(j, a, "bull", 1.2, .95, y -> { Wave v = voice(t -> 86 + 60 * hump(t, .5, 1.1), 420, 900, t -> hump(t, .22, 1.1)), n = y.noise(1300, .8, 1); return t -> v.at(t) + n.at(t) * hump(t, .06, .3) * .6; });
        s(j, a, "creak", .9, .7, y -> { Wave v = voice(t -> 210 + 120 * t + 40 * Math.sin(t * 31), 900, 2100, t -> hump(t, .2, .8) * (Math.sin(t * 74) > .1 ? 1 : .1)), n = y.noise(700, .3, 0); return t -> v.at(t) * .8 + n.at(t) * hump(t, .3, .8) * .3; });
        s(j, a, "hiss", .8, .6, y -> { Wave n = y.noise(t -> 5200 - 1800 * t, .5, 1), m = y.noise(2600, .4, 1); return t -> (n.at(t) + m.at(t) * .5) * hump(t, .12, .75) * (.7 + .3 * Math.sin(t * 160)); });
        s(j, a, "chitter", .7, .6, y -> { Wave v = voice(t -> 520 + 160 * Math.sin(t * 40), 2200, 3900, t -> hump(t, .1, .62) * (Math.sin(t * 190) > .2 ? 1 : 0)), n = y.noise(4200, .4, 1); return t -> v.at(t) + n.at(t) * hump(t, .08, .6) * (Math.sin(t * 190) > .2 ? .5 : 0); });
        s(j, a, "wraith", 1.8, .6, y -> { Wave v = voice(t -> 330 - 90 * t + 14 * Math.sin(t * 11), 700, 1500, t -> hump(t, .6, 1.7)), n = y.noise(t -> 1400 - 400 * t, .2, 0); return t -> v.at(t) * .6 + n.at(t) * hump(t, .7, 1.7) * .7; });
        s(j, a, "dragon", 2.6, 1, y -> { Wave v = voice(t -> 58 + 64 * hump(t, .6, 2.3), 380, 980, t -> hump(t, .35, 2.4) * (.6 + .4 * Math.sin(t * 84))), u = voice(t -> 121 + 90 * hump(t, .7, 2.2), 900, 2300, t -> hump(t, .5, 2.2) * (.5 + .5 * Math.sin(t * 151))), n = y.noise(700, .4, 1); return t -> v.at(t) + u.at(t) * .45 + n.at(t) * hump(t, .5, 2.4) * .6; });
        s(j, a, "breath", 2.0, .9, y -> { Wave n = y.noise(t -> 620 + 500 * hump(t, .5, 1.9), .7, 1), m = y.noise(180, .6, 0); return t -> (n.at(t) + m.at(t) * .8) * hump(t, .12, 1.95) * (.85 + .15 * Math.sin(t * 47)); });
        s(j, a, "flap", .6, .8, y -> { Wave n = y.noise(t -> 420 - 420 * t, .7, 1), b = tone(t -> 74 - 40 * t, 0); return t -> n.at(t) * hump(t, .10, .5) + b.at(t) * hump(t, .08, .4) * .6; });
        s(j, a, "horn", 2.4, .95, y -> { Wave v = voice(t -> 146 * (1 + .004 * Math.sin(t * 30)) - 6 * hump(t, .1, .3), 560, 1150, t -> hump(t, .18, 2.3)), u = voice(t -> 219, 700, 1500, t -> hump(t, .6, 2.3)); return t -> v.at(t) + u.at(t) * .4; });
        s(j, a, "growl", .9, .7, y -> { Wave v = voice(t -> 74 + 8 * Math.sin(t * 9), 420, 1050, t -> hump(t, .15, .85) * (.5 + .5 * Math.sin(t * 160))); return v; });
        s(j, a, "bark", .38, .8, y -> { Wave v = voice(t -> 260 + 210 * hump(t, .05, .2) - t * 180, 640, 1500, t -> hump(t, .025, .22)), n = y.noise(1500, .5, 1); return t -> v.at(t) + n.at(t) * hump(t, .015, .16) * .7; });
        s(j, a, "snarl", 1.1, .75, y -> { Wave v = voice(t -> 104 + 40 * hump(t, .4, 1) + 8 * Math.sin(t * 13), 560, 1380, t -> hump(t, .25, 1.05) * (.45 + .55 * Math.sin(t * 205))), n = y.noise(1700, .5, 1); return t -> v.at(t) + n.at(t) * hump(t, .3, 1.05) * .35; });
        s(j, a, "chomp", .3, .8, y -> { Wave n = y.noise(t -> 2600 - 5200 * t, .4, 1), b = tone(t -> 150 - 240 * t, 1), c = y.noise(900, .3, 0); return t -> n.at(t) * hump(t, .012, .06) + b.at(t) * hump(t, .015, .16) * .8 + c.at(t) * hump(t - .05, .02, .16) * .6; });
        s(j, a, "claw", .34, .7, y -> { Wave n = y.noise(t -> 3400 - 3000 * t, .45, 1), m = y.noise(1200, .6, 1); return t -> n.at(t) * (hump(t, .03, .09) + hump(t - .045, .02, .09) + hump(t - .09, .02, .12)) + m.at(t) * hump(t, .05, .28) * .4; });
        s(j, a, "whip", .5, .8, y -> { Wave n = y.noise(t -> 380 + 1500 * hump(t, .2, .42), .5, 1), k = y.noise(2800, .4, 1), b = tone(t -> 96 - 60 * t, 0); return t -> n.at(t) * hump(t, .19, .4) + k.at(t) * hump(t - .20, .008, .07) * .9 + b.at(t) * hump(t - .19, .02, .2) * .8; });
        s(j, a, "croak", .7, .8, y -> voice(t -> 118 + 34 * hump(t, .2, .6), 420, 1180, t -> hump(t, .08, .6) * (Math.sin(t * 118) > -.1 ? 1 : .12)));
        s(j, a, "howling", 2.6, .8, y -> { Wave v = voice(t -> 260 + 250 * hump(t, .7, 2.5) + 7 * Math.sin(t * 34) * Math.min(1, t), 620, 1250, t -> hump(t, .5, 2.5)), u = voice(t -> 521 + 498 * hump(t, .7, 2.5), 1100, 2100, t -> hump(t, .7, 2.4)); return t -> v.at(t) + u.at(t) * .18; });
        s(j, a, "yelp", .35, .7, y -> voice(t -> 700 + 520 * hump(t, .06, .3), 1200, 2400, t -> hump(t, .03, .32)));
        s(j, a, "blob", .4, .6, y -> { Wave b = tone(t -> 180 + 240 * hump(t, .12, .36), 0), n = y.noise(t -> 400 + 900 * hump(t, .1, .3), .3, 1); return t -> (b.at(t) + n.at(t) * .6) * hump(t, .04, .37); });
        s(j, a, "hop", .22, .4, y -> { Wave b = tone(t -> 150 + 500 * t, 0); return t -> b.at(t) * hump(t, .03, .2); });
        s(j, a, "gruk", .55, .75, y -> voice(t -> 150 + 60 * Math.sin(t * 13) + (t > .28 ? 50 : 0), 520, 1150, t -> (hump(t, .04, .22) + hump(t - .26, .04, .27)) * (.7 + .3 * Math.sin(t * 180))));
        s(j, a, "grukhurt", .4, .8, y -> voice(t -> 300 - t * 330, 700, 1500, t -> hump(t, .02, .38)));
        s(j, a, "bones", .5, .7, y -> { Wave r = ring(1250, new double[]{1, 1.7}, 60), q = ring(980, new double[]{1, 1.9}, 60), n = y.noise(2200, .3, 1); return t -> { double v = 0; for (int i = 0; i < 6; i++) v += fall(t - i * .07, 75); return n.at(t) * v + r.at(t) + (t > .14 ? q.at(t - .14) : 0); }; });
        s(j, a, "rock", .8, .9, y -> { Wave n = y.noise(260, .5, 0), b = tone(t -> 62 + 10 * Math.sin(t * 20), 2); Wave f = low(b, 300); return t -> n.at(t) * hump(t, .1, .75) * (.7 + .3 * Math.sin(t * 60)) + f.at(t) * hump(t, .1, .7); });
        s(j, a, "folk", .5, .45, y -> voice(t -> 215 + 40 * Math.sin(t * 17) + (t > .2 ? 25 : 0), 620, 1500, t -> hump(t, .03, .16) + hump(t - .17, .03, .13) + hump(t - .31, .03, .18)));
        s(j, a, "laugh", 1.1, .5, y -> voice(t -> 262 - 38 * t + 26 * Math.sin(t * 38), 760, 1500, t -> { double v = 0; for (int i = 0; i < 6; i++) v += hump(t - i * .165, .02, .115) * (1 - i * .11); return v; }));
        s(j, a, "gasp", .42, .5, y -> { Wave n = band(y.noise(1500, .6, 0), 1500, .5), v = voice(t -> 270 + 330 * t, 820, 1700, t -> hump(t, .03, .22) * .5); return t -> n.at(t) * hump(t, .05, .34) * 1.6 + v.at(t); });
        s(j, a, "sob", 1.2, .5, y -> voice(t -> 300 - 70 * ((t * 2.4) % 1) + 14 * Math.sin(t * 44), 560, 1200, t -> hump(t, .05, .32) + hump(t - .42, .05, .30) * .8 + hump(t - .82, .05, .30) * .6));
        s(j, a, "folkhurt", .4, .6, y -> voice(t -> 330 - t * 260, 780, 1600, t -> hump(t, .02, .36)));
        s(j, a, "oof", .28, .55, y -> voice(t -> 250 - t * 330, 560, 1150, t -> hump(t, .015, .26)));
        // interface
        s(j, a, "click", .06, .3, y -> { Wave b = tone(1250, 0); return t -> b.at(t) * fall(t, 80); });
        s(j, a, "open", .18, .3, y -> { Wave b = tone(t -> t < .07 ? 660 : 990, 0); return t -> b.at(t) * (hump(t, .01, .1) + hump(t - .07, .01, .1)); });
        s(j, a, "pickup", .16, .35, y -> { Wave b = tone(t -> 620 + 2600 * t, 0); return t -> b.at(t) * hump(t, .01, .15); });
        s(j, a, "coin", .5, .4, y -> { Wave r = ring(1980, new double[]{1, 1.5}, 12); return t -> r.at(t); });
        s(j, a, "eat", .5, .5, y -> { Wave n = y.noise(1400, .4, 1); return t -> n.at(t) * (hump(t, .02, .1) + hump(t - .17, .02, .1) + hump(t - .34, .02, .1)); });
        s(j, a, "craft", .4, .5, y -> { Wave r = ring(780, new double[]{1, 1.5, 2}, 11), n = y.noise(900, .4, 1); return t -> r.at(t) * .7 + n.at(t) * fall(t, 50); });
        s(j, a, "nope", .2, .3, y -> { Wave b = tone(t -> t < .09 ? 220 : 175, 1); return t -> b.at(t) * hump(t, .01, .19); });
        s(j, a, "goal", 1.5, .5, y -> { double[] n = {523.3, 659.3, 784, 1046.5}; Wave[] w = new Wave[4]; for (int i = 0; i < 4; i++) w[i] = ring(n[i], new double[]{1, 2, 3}, 3.4); return t -> { double v = 0; for (int i = 0; i < 4; i++) if (t > i * .11) v += w[i].at(t - i * .11); return v; }; });
        s(j, a, "level", 2.8, .62, y -> { double[] n = {392, 523.3, 659.3, 784, 1046.5, 1318.5, 1568, 2093}; Wave[] w = new Wave[8]; for (int i = 0; i < 8; i++) w[i] = ring(n[i], new double[]{1, 2, 3.01}, 2.4); Wave air = y.noise(5200, .5, 1); return t -> { double v = air.at(t) * hump(t, .5, 1.6) * .10; for (int i = 0; i < 8; i++) if (t > i * .085) v += w[i].at(t - i * .085) * (.55 + i * .05); return v * (1 + .10 * Math.sin(t * 34)); }; });
        s(j, a, "glitter", 2.2, .5, y -> { double[] n = {1046.5, 1174.7, 1318.5, 1568, 1760, 2093, 2349.3, 2637}; Wave[] w = new Wave[14]; double[] at = new double[14]; java.util.Random q = new java.util.Random(5); for (int i = 0; i < 14; i++) { w[i] = ring(n[(i * 3 + q.nextInt(2)) % 8], new double[]{1, 2.76, 5.4}, 5.5); at[i] = i * .075 + q.nextDouble() * .05; } Wave air = y.noise(6800, .4, 1); return t -> { double v = air.at(t) * hump(t, .3, 1.3) * .08; for (int i = 0; i < 14; i++) if (t > at[i]) v += w[i].at(t - at[i]) * (.30 + .25 * Math.sin(i * 1.9) * Math.sin(i * 1.9)); return v; }; });
        s(j, a, "wake", 1.8, .4, y -> { double[] n = {392, 523.3, 659.3, 784}; Wave[] w = new Wave[4]; for (int i = 0; i < 4; i++) w[i] = tone(n[i], 0); return t -> { double v = 0; for (int i = 0; i < 4; i++) v += w[i].at(t) * hump(t - i * .16, .3, 1.2); return v; }; });
        if (!real.containsAll(LONG)) j.submit(31, () -> ambience(a)); if (!has("tune_day") || !has("tune_night")) j.submit(32, () -> tunes(a)); if (!has("tune_battle")) j.submit(33, () -> battle(a));
    }

    private static void ambience(Audio a) {
        Synth y = new Synth(4); int n = 16 * Audio.RATE; float[] w = new float[n * 2], c = new float[n * 2], b = new float[n * 2], u = new float[n * 2], r = new float[n * 2]; double L = 16, P = 2 * Math.PI;
        for (int ch = 0; ch < 2; ch++) { int k = ch; double q = ch * 1.7; loopNoise(y, w, k, t -> 330 + 190 * Math.sin(P * t / L * 2 + q) + 90 * Math.sin(P * t / L * 5), .5, t -> .6 + .4 * Math.sin(P * t / L * 3 + q)); loopNoise(y, c, k, t -> 130 + 40 * Math.sin(P * t / L + q), .6, t -> .8); loopNoise(y, u, k, t -> 240 + 90 * Math.sin(P * t / L * 3 + q), .4, t -> 1); loopNoise(y, r, k, t -> 700 + 200 * Math.sin(P * t / L * 7 + q), .7, t -> .8); }
        for (int i = 0; i < 8; i++) { double at = i * 2 + y.r.nextDouble(), hz = 700 + y.r.nextInt(6) * 130; Wave d = tone(t -> hz + 500 * fall(t, 60), 0); mix(c, at, .5, .5, y.r.nextDouble() - .5, t -> d.at(t) * fall(t, 14)); }
        for (int i = 0; i < 26; i++) { double at = y.r.nextDouble() * 15, base = 2100 + y.r.nextDouble() * 1700, pan = y.r.nextDouble() * 1.4 - .7; int kind = y.r.nextInt(3), rep = 2 + y.r.nextInt(4); for (int k = 0; k < rep; k++) { Wave d = kind == 0 ? tone(t -> base + 700 * Math.sin(t * 60), 0) : kind == 1 ? tone(t -> base * (1.25 - t * 3), 0) : tone(t -> base * (.9 + t * 2.4), 0); mix(b, at + k * (.13 + kind * .05), .12, .10, pan, t -> d.at(t) * hump(t, .02, .11)); } }
        float[] cr = new float[n * 2]; for (int i = 0; i < 40; i++) { double at = i * .4 + (i % 3) * .06, hz = 4100 + (i % 4) * 160; Wave d = tone(hz, 0); mix(cr, at, .3, .3, (i % 5) * .3 - .6, t -> d.at(t) * hump(t, .05, .28) * (.5 + .5 * Math.sin(t * 190))); }
        for (int i = 0; i < 3; i++) { double at = 2 + i * 5.3; Wave d = tone(t -> 330 + 30 * Math.sin(t * 9), 0); mix(cr, at, .9, .5, .4 - i * .4, t -> d.at(t) * (hump(t, .05, .2) + hump(t - .3, .1, .55))); }
        hall(b, .7, .5); hall(cr, .3, .4); hall(c, .8, .6); hall(w, 0, .6); hall(u, 0, .6); hall(r, 0, .5); a.defineStereo("wind", w); a.defineStereo("cave", c); a.defineStereo("birds", b); a.defineStereo("night", cr); a.defineStereo("under", u); a.defineStereo("river", r);
    }
    /** Filtered noise whose end is blended into its start, so it repeats without a click. */
    private static void loopNoise(Synth y, float[] lr, int ch, Wave hz, double q, Wave env) { int n = lr.length / 2, f = Audio.RATE; Wave w = y.noise(hz, q, 1); float[] m = new float[n + f]; for (int i = 0; i < m.length; i++) m[i] = (float) (w.at(i / (double) Audio.RATE) * env.at(i / (double) Audio.RATE)); for (int i = 0; i < n; i++) { double v = m[i]; if (i < f) { double k = i / (double) f; v = v * Math.sqrt(k) + m[n + i] * Math.sqrt(1 - k); } lr[i * 2 + ch] += (float) v; } }

    private static double note(int semi) { return 220 * Math.pow(2, semi / 12.0); }
    /** Two calm pieces for plucked strings over slow chords: one for daylight, one for night and caves. */
    private static void tunes(Audio a) {
        int[][][] song = {{{5, 9, 12, 16}, {0, 4, 7, 11}, {2, 5, 9, 14}, {7, 11, 14, 17}, {5, 9, 12, 19}, {4, 7, 11, 16}, {2, 9, 12, 17}, {7, 11, 14, 19}}, {{0, 3, 7, 14}, {-4, 0, 3, 10}, {-7, 0, 5, 8}, {-5, -1, 2, 7}, {0, 3, 7, 12}, {-2, 2, 5, 10}, {-4, 3, 7, 12}, {-5, 2, 7, 11}}};
        for (int p = 0; p < 2; p++) {
            Synth y = new Synth(90 + p); double bar = p == 0 ? 4.0 : 5.6; int bars = 16; float[] lr = new float[(int) (bar * bars * Audio.RATE) * 2]; int last = 12;
            for (int b = 0; b < bars; b++) {
                int[] c = song[p][b % 8]; double at = b * bar; for (int k = 0; k < 4; k++) y.pad(lr, at - .4 + (b == 0 ? .4 : 0), bar * 1.35, note(c[k] - (k == 0 ? 12 : 0)), .030, k * .3 - .45); y.pluck(lr, at, note(c[0] - 12), .30, -.1, .35, 3.4);
                int[] pat = p == 0 ? new int[]{0, 1, 2, 3, 2, 1, 3, 2} : new int[]{0, 2, 1, 3}; for (int k = 1; k < pat.length; k++) if (y.r.nextInt(6) > 0) y.pluck(lr, at + k * bar / pat.length, note(c[pat[k]]), .15 + y.r.nextDouble() * .05, .35 - (k % 3) * .3, .4, 2.6);
                if (b % 4 != 3 || p == 0) { int m = p == 0 ? 3 : 2; for (int k = 0; k < m; k++) { int best = c[y.r.nextInt(4)] + 12; if (Math.abs(best - last) > 9) best += best > last ? -12 : 12; last = best; if (y.r.nextInt(4) > 0) y.pluck(lr, at + (k + (k == 2 ? .5 : 0)) * bar / m, note(best), .30, .1, .75, 3.2); } }
            }
            hall(lr, .9, .62); a.defineStereo(p == 0 ? "tune_day" : "tune_night", lr);
        }
    }
    private static void battle(Audio a) {
        Synth y = new Synth(7); double beat = .42; int beats = 32; float[] lr = new float[(int) (beat * beats * Audio.RATE) * 2]; int[] root = {0, 0, -4, -2};
        for (int b = 0; b < beats; b++) { int r = root[b / 8]; double at = b * beat; boolean big = b % 4 == 0 || b % 8 == 3; Wave d = tone(t -> 52 + 70 * fall(t, 22), 0), n = y.noise(240, .7, 0); mix(lr, at, .5, big ? .8 : .28, b % 2 == 0 ? -.2 : .25, t -> d.at(t) * fall(t, 8) + n.at(t) * fall(t, 20)); if (b % 2 == 1) { Wave k = y.noise(3600, .5, 1); mix(lr, at, .12, .16, .3, t -> k.at(t) * fall(t, 40)); } for (int h = 0; h < 2; h++) y.pluck(lr, at + h * beat / 2, note(r - 12 + (h == 1 && b % 4 == 2 ? 7 : h == 1 && b % 4 == 3 ? 3 : 0)), .20, h * .4 - .2, .5, .7); if (b % 8 == 0) for (int s : new int[]{0, 3, 7}) y.pad(lr, at, beat * 8.6, note(r + s), .045, s * .1 - .3); if (b % 8 == 4 || b % 8 == 6) y.pluck(lr, at, note(r + (b % 8 == 4 ? 15 : 14)), .28, 0, .8, 1.6); }
        hall(lr, .4, .6); a.defineStereo("tune_battle", lr);
    }
    private Sounds() { }
}
