package hp;

import engine.audio.*;
import engine.core.*;
import java.nio.file.*;
import java.util.*;

/**
 * Spoken words. Every voice is one long recording with a list of its lines, sorted by what they are for (a greeting, a rumour, a cry for help). A voice is read when it is first needed;
 * until then, and for whatever a voice has no words for, people make the sounds they always made. What somebody says is also written above their head.
 */
final class Voices {
    /** The voices the hero can have, in the order of Person.voiceSet. */ static final String[] HERO = {"Classic", "Brave", "Cool", "Noble", "Gruff", "Cheeky"};
    private record Line(String name, String text, double seconds) { }
    private static final class Book { volatile Map<String, Line[]> lines; }
    /** Somebody is saying something. */ static final class Said { Actor who; String text, name; double left, all; boolean shown; }
    private final Game g; private final Map<String, Book> books = new HashMap<>(); private final Map<String, ArrayDeque<Integer>> lately = new HashMap<>(); final List<Said> now = new ArrayList<>(); private final Random rnd = new Random();
    /** How many lines were spoken since the start, for tests. */ int count; String last = "";
    Voices(Game g) { this.g = g; }

    private Map<String, Line[]> book(String v) {
        Book b = books.get(v); if (b == null) { b = new Book(); books.put(v, b); Book n = b; g.jobs.submit(-50, () -> { try { n.lines = read(v); } catch (Exception e) { n.lines = Map.of(); Log.info("cannot read the voice " + v + ": " + e); } }); } return b.lines;
    }
    private Map<String, Line[]> read(String v) throws java.io.IOException {
        Path d = engine.gfx.Gpu.res.resolve("voices"); Qoa q = Qoa.open(Files.readAllBytes(d.resolve(v + ".qoa"))); short[] s = q.all(); Map<String, List<Line>> m = new HashMap<>(); int i = 0;
        for (String l : Files.readAllLines(d.resolve(v + ".txt"))) { String[] p = l.split("\\|", 4); if (p.length < 4) continue; int a = Integer.parseInt(p[1]), b = Math.min(s.length, Integer.parseInt(p[2])); if (b - a < 400) continue; String n = "say_" + v + i++; g.sound.define(n, Arrays.copyOfRange(s, a, b), q.rate); m.computeIfAbsent(p[0], k -> new ArrayList<>()).add(new Line(n, p[3], (b - a) / (double) q.rate)); }
        Map<String, Line[]> o = new HashMap<>(); m.forEach((k, l) -> o.put(k, l.toArray(new Line[0]))); return o;
    }
    /** The voice of this person, or null for children, robbers and whoever does not use words. */
    String of(Mob m) {
        if (m.kind != Actor.Kind.FOLK || m.job() == Job.CHILD || m.outlaw() || m.road != null && m.road.part.crook()) return null; if (m.lizard() >= 0) return m.lizard() == 1 || m.lizard() == 3 ? "l2" : "l1"; if (m.person == null) return null;
        boolean old = m.years >= 58;
        if(!old && m.job()!=Job.GUARD && Math.floorMod(Dialogue.seed(m)>>>8,5)<2)
            return m.person.female ? "w3" : "m3"; return m.person.female ? old ? "w2" : "w1" : m.job() == Job.GUARD ? "g1" : old ? "m2" : "m1";
    }
    private String hero() { Person p = g.player == null ? null : g.player.a.person; return p == null || p.voiceSet <= 0 || p.voiceSet >= HERO.length ? null : "h" + p.voiceSet; }
    boolean speaking(Actor a) { for (Said s : now) if (s.who == a) return true; return false; }
    private Line pick(String v, String kind) {
        Map<String, Line[]> b = book(v); Line[] l = b == null ? null : b.get(kind); if (l == null) return null; ArrayDeque<Integer> q = lately.computeIfAbsent(v + kind, k -> new ArrayDeque<>()); int i; do i = rnd.nextInt(l.length); while (q.contains(i)); q.add(i); if (q.size() > Math.min(8, l.length * 2 / 3)) q.poll(); if (q.size() >= l.length) q.poll(); return l[i];
    }
    /** Says one line of a kind. Returns how long it takes, or 0 when there are no words for it. */
    private double speak(Actor a, String v, String kind, double loud, double pitch, boolean shown) {
        if (v == null) return 0; Line l = pick(v, kind); if (l == null) return 0;
        return playLine(a,v,kind,l,loud,pitch,shown);
    }
    private double playLine(Actor a,String v,String kind,Line l,double loud,double pitch,boolean shown) {
        pitch = Math.max(.86, Math.min(1.16, pitch)); hush(a); Said s = new Said(); s.who = a; s.text = l.text; s.name = l.name; s.left = s.all = l.seconds / pitch; s.shown = shown; now.add(s); count++; last = v + " " + kind + ": " + l.text;
        g.sound.at(l.name, a.m.x(), a.m.y() + 1.6, a.m.z(), Math.min(1, loud * 1.25) * g.opt.voices, pitch); a.say(s.left * .92); return s.left;
    }
    /** Select once. The menu and the playback callback use the very same line. */
    void answer(Mob m,double after) {
        String voice=of(m);
        int turn=m.visits++, mood=Dialogue.mood(m);
        int time=g.time<.23 || g.time>.80 ? 1 : g.time<.42 ? 0 : -1;
        boolean hurt=g.player.a.hp()<g.player.a.max()*.45;
        boolean regional="m3".equals(voice)||"w3".equals(voice);
        String kind=m.trust()<0?"grumble":hurt&&regional?"hurt":
            m.trust()>=2&&regional?"friend":mood==1&&regional?"rude":
            mood==2&&regional?"haste":time==0?"morning":time==1?"evening":"hello";
        Line selected=null;
        if(voice!=null && book(voice)!=null && (turn%2==0 || regional && turn%5==3)){
            selected=pick(voice,kind);
            if(selected!=null && selected.text.equals(m.response))selected=null;
        }
        String text=selected==null && m.trust()>=0 && turn%3==1?m.line():null;
        if(selected!=null)text=selected.text;
        else if(text==null || text.equals(m.response)){
            text=Dialogue.text(m,m.written++,hurt,time);
            if(text.equals(m.response))text=Dialogue.text(m,m.written++,hurt,time);
        }
        m.response=text;
        Line recorded=selected;
        int visit=m.visits;
        hush(m);
        Runnable deliver=()->{
            if(g.talking!=m || m.dead() || m.visits!=visit)return;
            if(recorded!=null)playLine(m,voice,kind,recorded,.9,1+(m.tone()-1)*.25,false);
            else {
                m.say(Math.min(4,1+m.response.length()*.045));
                g.sound.at("folk"+m.sex(),m.m.x(),m.m.y()+1.2,m.m.z(),.45*g.opt.voices,m.tone());
            }
        };
        if(after>0)g.later(after+.15,deliver);else deliver.run();
    }

    private void hush(Actor a) { for (Iterator<Said> i = now.iterator(); i.hasNext(); ) { Said s = i.next(); if (s.who == a) { if (s.name != null) g.sound.stop(s.name); i.remove(); } } }
    void clear() { for (Said s : now) if (s.name != null) g.sound.stop(s.name); now.clear(); }

    /** A person says something of this kind. Returns false when they have no words for it, so that the caller can fall back to a sound. */
    boolean person(Mob m, String kind, double loud) {
        String v = of(m); if (v == null) return false; double d = m.dist(g.player.a); if (d > 24) return true; boolean urgent = kind.equals("fear") || kind.equals("help"); Map<String, Line[]> b = book(v); if (b == null || !b.containsKey(kind)) return false; if (speaking(m) && !urgent) return true;
        int others = 0; for (Said s : now) if (s.who != m && s.who != g.player.a && s.who.dist(m) < 14) others++; if (others > (urgent ? 1 : 2)) return true; /* not everybody at once */ return speak(m, v, kind, loud, 1 + (m.tone() - 1) * .35, true) > 0;
    }
    /** Words nobody has recorded: written above the head, and heard as a murmur. */
    void write(Mob m, String text, double loud) { if (m.dist(g.player.a) > 24) return; hush(m); Said s = new Said(); s.who = m; s.text = text; s.left = s.all = 1.2 + text.length() * .055; s.shown = true; now.add(s); count++; last = "written: " + text; m.say(s.left * .8); g.sound.at("folk" + m.sex(), m.m.x(), m.m.y() + 1.2, m.m.z(), loud * g.opt.voices, m.tone()); }
    /** Sings or hums a recorded part, from so many seconds into it. A null name only moves the mouth. */
    void sing(Mob m, String sound, double seconds, double from, double loud, String title, boolean open) { hush(m); Said s = new Said(); s.who = m; s.text = title == null ? "" : title; s.name = sound; s.left = s.all = seconds; s.shown = title != null; now.add(s); if (sound != null) g.sound.at(sound, m.m.x(), m.m.y() + 1.6, m.m.z(), loud * g.opt.voices, 1, from); if (open) m.say(seconds * .97); }
    void quiet(Actor a) { hush(a); }
    double left(Actor a) { for (Said s : now) if (s.who == a) return s.left; return 0; }
    /**
     * One beat of a conversation between two people: whoever's turn it is says a line, and then it is the other one's turn to answer. Returns false when words are not possible here.
     */
    boolean turn(Mob m, int topic, boolean end) {
        Mob o = m.mate(); if (o == null || m.dist(g.player.a) > 18 || of(m) == null || of(o) == null || book(of(m)) == null || book(of(o)) == null) return false; if (speaking(m) || speaking(o)) return true; if (!m.teller) return true;
        String kind; int k = m.step; if (end) kind = topic == 0 && k > 0 ? "joke" : k > 1 && rnd.nextInt(3) > 0 ? "bye" : null; else if (topic == 5) kind = k % 2 == 0 ? "care" : "back"; else if (topic == 0) kind = k % 2 == 0 ? "gossip" : rnd.nextBoolean() ? "joke" : "reply"; else kind = k % 2 == 0 ? "gossip" : "reply";
        if (kind != null) { String own = kind.equals("gossip") || kind.equals("care") ? g.gossip.tell(m, o, topic) : null; if (own != null) write(m, own, .5); else if (!person(m, kind, .62)) write(m, Dialogue.fallback(kind,rnd.nextInt(3)), .4); } m.teller = false; o.teller = true; if (!end) o.turnT(left(m) + .15 + rnd.nextDouble() * .5); m.step = o.step = k + 1; double stay = left(m) + (end ? .8 : 3.4); m.chat(Math.max(m.chat(), stay)); o.chat(Math.max(o.chat(), stay)); return true;
    }

    // ------------------------------------------------------------ the hero
    /** A cry of the hero in a fight. Returns false for the classic voice, which has sounds of its own. */
    boolean yell(String kind, double loud) { String v = hero(); if (v == null) return false; if (book(v) == null) return false; Actor a = g.player.a; if (kind.equals("die")) { speak(a, v, kind, loud, a.pitch(), false); return true; } if (clock < cryAt || speaking(a) && kind.equals("attack")) return true; cryAt = clock + (kind.equals("attack") ? 1.1 : .5); return speak(a, v, kind, loud, a.pitch(), false) > 0; }
    private double clock, cryAt, talkAt = 14, fight, dark, lit = 99, away = 99, idleAt = 140, lowWas = 1, time = -1, look; private final Map<String, Double> next = new HashMap<>(); private final Set<Mob> known = Collections.newSetFromMap(new WeakHashMap<>());
    private static double gap(String k) { return switch (k) { case "level" -> 0; case "hello" -> 8; case "loot", "low", "win" -> 45; case "heal" -> 35; case "boss" -> 60; case "idle" -> 150; default -> 260; }; }
    /** The hero says something about what is going on, but not too often. Returns how long it takes, 0 when they keep it to themselves. */
    double remark(String kind) {
        String v = hero(); Actor a = g.player.a; if (v == null || !g.opt.remarks || a.dead() || g.state != Game.PLAY || speaking(a) || book(v) == null || clock < next.getOrDefault(kind, 0.0) || clock < talkAt && !kind.equals("level") && !kind.equals("hello") && !kind.equals("boss")) return 0;
        double s = speak(a, v, kind, .75, a.pitch(), true); next.put(kind, clock + gap(kind) * (.8 + rnd.nextDouble() * .5)); talkAt = clock + s + 12; return s;
    }
    void update(double dt, double cave) {
        clock += dt; for (Iterator<Said> i = now.iterator(); i.hasNext(); ) { Said s = i.next(); s.left -= dt; if (s.left <= 0) { i.remove(); continue; } if (s.who.dead() && s.who != g.player.a) { if (s.name != null) g.sound.stop(s.name); i.remove(); continue; } if (s.name != null) g.sound.move(s.name, s.who.m.x(), s.who.m.y() + 1.6, s.who.m.z()); }
        look -= dt; if (look > 0) return; double el = .5 - look; look = .5;
        for(Mob m:g.mobs)if(!m.dead() && m.kind==Actor.Kind.FOLK && m.dist(g.player.a)<10) {
            String voice=of(m); if(voice!=null)book(voice);
        }
        String v = hero(); if (v == null) return; book(v); Actor a = g.player.a; if (a.dead()) { fight = 0; lowWas = 1; return; }
        double h = a.hp() / Math.max(1, a.max()); if (h < .28 && lowWas >= .28) remark("low"); lowWas = h; if (g.battle > 0) fight += el; else { if (fight > 7 && h > .1) remark("win"); fight = 0; }
        if (cave > .7) { dark += el; if (dark > 4 && lit > 60) { remark("cave"); lit = 0; } } else { dark = 0; lit += el; } if (g.town != null) { if (away > 60) remark("town"); away = 0; } else away += el;
        if (time >= 0) { if (time < .80 && g.time >= .80) remark("night"); if (time < .92 && g.time >= .92) remark("tired"); } time = g.time; if (g.battle > 0) for (Mob m : g.mobs) if (!m.dead() && m.target() == a && m.dist(a) < 26 && m.max() >= 260 && known.add(m)) { remark("boss"); break; }
        if (g.battle <= 0 && !g.menu.isOpen()) idleAt -= el; if (idleAt < 0) { idleAt = 150 + rnd.nextDouble() * 200; remark("idle"); }
    }
    /** Lets the voice be heard in the character maker. Returns false while it is still being read. */
    boolean sample(int set, double pitch) { if (set <= 0 || set >= HERO.length) return true; String v = "h" + set; if (book(v) == null) return false; if (sampled != null) g.sound.stop(sampled); Line l = pick(v, new String[]{"hello", "idle", "attack", "win", "level", "loot"}[(taste = (taste + 1) % 6)]); if (l == null) return true; sampled = l.name; g.sound.ui(l.name, .85 * g.opt.voices, pitch); last = v + ": " + l.text; count++; return true; }
    private String sampled; private int taste = -1;
}
