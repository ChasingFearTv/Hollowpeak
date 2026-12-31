package hp;

import engine.anim.*;
import engine.audio.Qoa;
import engine.core.*;
import java.nio.file.*;
import java.util.*;

/**
 * Songs of the villages. One person starts to sing where the village meets, up to four others leave what they are doing and join in, and whoever stands by dances or claps.
 * Five songs belong to the towns and five to the lizard folk. Companions remember them on the road and hum one now and then.
 */
public final class Choir {
    /** file, title */ static final String[][] TOWN = {{"reel", "Market Day Reel"}, {"waltz", "The Miller's Daughter Waltz"}, {"mugs", "Seven Mugs Deep"}, {"lanterns", "Lanterns on the Water"}, {"boots", "Boots Over the Bridge"}}, DEEP = {{"badonkers", "Badonkers On My Face"}, {"belly", "Stone Belly Bounce"}, {"stomp", "Tail Slap Stomp"}, {"lullaby", "Warm Rock Lullaby"}, {"beads", "Beads and Embers"}};
    private final Game g; private final Map<String, Double> length = new java.util.concurrent.ConcurrentHashMap<>(); private final Set<String> asked = new HashSet<>();
    /** Those who sing or are on their way; the first one has started it. */ final List<Mob> singers = new ArrayList<>(); private final Map<Mob, String> part = new HashMap<>(); private String[] song; private final ArrayDeque<String> lately = new ArrayDeque<>(); private double passT, pass, callT, waitT, humT = 60; private int passes, want; private boolean on, whole; private double[] spot;
    /** Seconds until somebody starts again. */ double rest = 12; /** For tests: songs begun, tunes hummed, the last title. */ public int begun, hummed; public String last = "";
    Choir(Game g) { this.g = g; }
    void clear() { stop(); rest = 12; humT = 60; }
    public int voices() { int n = 0; for (Mob m : singers) if (on && m.life.duty() == Folk.SING && m.life.there()) n++; return n; }
    /** Seconds until a companion hums, for tests. */ public void hurry() { rest = Math.min(rest, 0); humT = Math.min(humT, 0); }
    /** Is somebody singing within so many blocks? */ boolean near(Actor a, double d) { return on && !singers.isEmpty() && singers.get(0).dist(a) < d; }

    /** A recorded part, read when it is first needed. Returns its length, or 0 while it is not there. */
    private double need(String n) {
        Double l = length.get(n); if (l != null) return l; if (asked.add(n)) g.jobs.submit(-50, () -> { try { Qoa q = Qoa.open(Files.readAllBytes(engine.gfx.Gpu.res.resolve("sing").resolve(n + ".qoa"))); g.sound.define("sing_" + n, q.all(), q.rate); length.put(n, q.samples / (double) q.rate); } catch (Exception e) { Log.info("cannot read the song " + n + ": " + e); } }); return 0;
    }
    /** A voice nobody else in the group has yet. */
    private String voice(Mob m) {
        String v = g.voices.of(m); if (v == null) return null; String[] l = m.lizard() >= 0 ? new String[]{v, "l3", "l1", "l2", "h_l2", "h_l1", "h_l3"} : m.person.female ? new String[]{v, "w1", "w2", "h_w1", "h_w2"} : new String[]{v, "m1", "m2", "g1", "h_m1", "h_m2", "h_g1"}; for (String s : l) if (!part.containsValue(s)) return s; return null;
    }
    private boolean may(Mob m, Town t, Place p) { return m.life != null && !m.dead() && m.tame == null && m.life.town == t && m.life.place == p && m.life.job != Job.CHILD && m.life.job != Job.GUARD && m.life.job != Job.RULER && m.target() == null && m.flee() <= 0 && m.trust() >= 0 && !m.life.grieving() && m.life.duty() != Folk.BED && m.life.duty() != Folk.ALARM && g.talking != m && g.voices.of(m) != null; }
    private void stop() { for (Mob m : singers) { if (m.life != null) m.life.slot = null; g.voices.quiet(m); } if (whole && on) g.sound.fade("choir", 3); singers.clear(); part.clear(); on = whole = false; song = null; }
    /** A free place to stand near the middle, or null. */
    private double[] place(double a, double r) { double x = spot[0] + Math.sin(a) * r, z = spot[2] + Math.cos(a) * r; if (!g.world.ready(x, z)) return null; double y = g.world.floor(x, spot[1] + 1.4, z); return y < 0 || Math.abs(y - spot[1]) > 1.1 || g.world.solidAt(x, y + .6, z) || g.world.solidAt(x, y + 1.6, z) ? null : new double[]{x, y, z, Math.atan2(spot[0] - x, spot[2] - z)}; }
    private boolean call(Mob m) { int i = singers.size(); String v = voice(m); if (v == null) return false; for (int k = 0; k < 9; k++) { double[] q = place(i * 1.2566 + k * .13, 1.35 + k * .08); if (q == null) continue; m.stand(); m.life.slot = q; singers.add(m); part.put(m, v); return true; } return false; }
    private void sing(Mob m, double from) { String n = part.get(m) + "_" + song[0]; double l = whole ? pass : need(n); if (l <= 0 || from > l - 1) return; g.voices.sing(m, whole ? null : "sing_" + n, l - from, from, m.lizard() >= 0 ? .95 : .8, from == 0 && passes == 0 && m == singers.get(0) ? "sings \u201c" + song[1] + "\u201d" : null, true); }

    void update(double dt) {
        if (g.state != Game.PLAY || g.world == null) return; Actor h = g.player.a; hum(dt); Town t = g.town; Place p = g.places.here != null && g.places.here.site.type == Place.Type.DEEPWELL ? g.places.here : null; if (p != null) t = null;
        if (singers.isEmpty()) {
            rest -= dt; if (rest > 0) return; rest = 5; List<double[]> l = p != null ? p.spots : t != null ? t.spots : null; if (l == null || l.isEmpty() || g.fighting() || t != null && g.watch.alarmed(t)) return;
            if (song == null) { String[][] all = p != null ? DEEP : TOWN; do song = all[g.rnd.nextInt(all.length)]; while (lately.contains(song[0])); whole = song[0].equals("badonkers") && g.sound.knows("choir_badonkers"); }
            Mob lead = null; spot = null; double best = 45; for (int i = 0; i < Math.min(8, l.size()) && spot == null; i++) { spot = l.get(i); int free = 0; for (int k = 0; k < 5; k++) if (place(k * 1.2566, 1.35) != null) free++; if (free < 5) spot = null; } if (spot == null) spot = l.get(0); if (Math.hypot(h.m.x() - spot[0], h.m.z() - spot[2]) > 65) return;
            for (Mob m : g.mobs) if (may(m, t, p)) { double d = Math.hypot(m.m.x() - spot[0], m.m.z() - spot[2]) - (m.life.job == Job.BARD ? 25 : 0); if (d < best) { best = d; lead = m; } } if (lead == null || !call(lead)) return; for (String v : new String[]{"w1", "w2", "m1", "m2", "l1", "l2", "l3"}) if (!whole && v.startsWith("l") == (p != null)) need(v + "_" + song[0]); want = 1 + g.rnd.nextInt(5); if (want == 1 && g.rnd.nextInt(3) > 0) want = 4; passes = 0; waitT = 0; passT = 0; on = false; return;
        }
        Mob lead = singers.get(0); waitT += dt; if (!lead.life.there() && !on && waitT > 40 || lead.dead() || lead.left() || lead.target() != null || lead.flee() > 0 || g.fighting() || lead.dist(h) > 80 || lead.life.duty() == Folk.ALARM || g.talking == lead) { stop(); rest = 40 + g.rnd.nextDouble() * 40; return; }
        for (Iterator<Mob> i = singers.iterator(); i.hasNext(); ) { Mob m = i.next(); if (m != lead && (m.dead() || m.left() || m.target() != null || m.flee() > 0 || g.talking == m || !g.mobs.contains(m))) { m.life.slot = null; g.voices.quiet(m); part.remove(m); i.remove(); } }
        if (!on) { if (lead.life.duty() != Folk.SING || !lead.life.there()) return; if (!whole && need(part.get(lead) + "_" + song[0]) <= 0) return; on = true; begun++; last = song[1]; lately.add(song[0]); if (lately.size() > 3) lately.poll(); callT = 4 + g.rnd.nextDouble() * 3; if (whole) { g.sound.track("choir", "choir_badonkers", .8, 1); pass = 999; } else pass = need(part.get(lead) + "_" + song[0]); passT = 0; sing(lead, 0); }
        passT += dt; callT -= dt; if (callT < 0 && singers.size() < want) { callT = 2 + g.rnd.nextDouble() * 4; final Town T = t; final Place P = p; Mob next = null; double best = 40; for (Mob m : g.mobs) if (!singers.contains(m) && may(m, T, P) && m.dist(lead) < best) { best = m.dist(lead); next = m; } if (next == null || !call(next)) want = singers.size(); }
        for (Mob m : singers) { boolean at = m.life.duty() == Folk.SING && m.life.there(); if (at && !g.voices.speaking(m)) sing(m, passT); if (at) m.feel(Face.Feel.JOY, 2); }
        if (whole) { double d = Math.sqrt(Math.pow(lead.m.x() - g.cam.x, 2) + Math.pow(lead.m.y() - g.cam.y, 2) + Math.pow(lead.m.z() - g.cam.z, 2)); g.sound.level("choir", .95 * Math.min(1, 9 / (d + 4)) * Math.max(0, 1 - d / 70)); if (passT > 3 && g.sound.left("choir") <= 0) end(); }
        else if (passT >= pass) { if (++passes * pass > 48) end(); else { passT = 0; for (Mob m : singers) if (m.life.there() && m.life.duty() == Folk.SING) { g.voices.quiet(m); sing(m, 0); } } }
    }
    private void end() { for (Mob m : singers) { m.act(m.rnd.nextBoolean() ? Gesture.BOW : Gesture.LAUGH); } on = false; stop(); rest = 70 + g.rnd.nextDouble() * 120; }
    /** Somebody who came along hums a tune from home. */
    private void hum(double dt) {
        humT -= dt; if (humT > 0) return; humT = 6; if (g.battle > 0 || g.fighting() || on || g.player.a.dead()) return; List<Mob> l = new ArrayList<>(); for (Mob m : g.pets.list) if (m.kind == Actor.Kind.FOLK && !m.dead() && !m.tame.stay && m.target() == null && m.dist(g.player.a) < 14 && g.voices.of(m) != null && !g.voices.speaking(m) && g.talking != m) l.add(m); if (l.isEmpty()) return;
        Mob m = l.get(g.rnd.nextInt(l.size())); String[][] all = m.lizard() >= 0 ? DEEP : TOWN; String[] s = all[(int) Math.floorMod(m.npcKey() + g.day * 3L + hummed, (long) all.length)]; String n = "h_" + g.voices.of(m) + "_" + s[0]; double d = need(n); if (d <= 0) { humT = 1; return; } g.voices.sing(m, "sing_" + n, d, 0, .5, "hums \u201c" + s[1] + "\u201d", false); m.feel(Face.Feel.GLAD, d); hummed++; last = s[1]; humT = 90 + g.rnd.nextDouble() * 150;
    }
}
