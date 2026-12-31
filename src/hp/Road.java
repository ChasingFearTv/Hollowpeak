package hp;

import engine.anim.*;
import engine.gfx.Fx;
import java.util.*;

/**
 * People on the way. Travellers walk from one village to the next, trade, and tell what they have seen. Thieves live off
 * travellers: some with quick fingers, some with a blade. All of them are ordinary villagers with a road instead of a home.
 */
public final class Road {
    public enum Part { TRAVELLER, PEDDLER, CUTPURSE, ROBBER, ASSASSIN; public boolean crook() { return this == CUTPURSE || this == ROBBER || this == ASSASSIN; } }
    /** What somebody on the road is up to. */
    public static final class Walk {
        public final Part part; public final Job job; double[] to; String toName, why; /** Members of one band share this list. */ List<Mob> band = new ArrayList<>(); /** Taken from the hero, and given back by whoever is caught. */ public final List<Items.Stack> loot = new ArrayList<>();
        public boolean asked; boolean waiting, leaving, news, thanked; /** Was in danger and got out of it alive. */ boolean saved, danger; double hold, away, lamp; Walk(Part p, Job j) { part = p; job = j; } /** Name of the village at the end of the road, or null. */ public String aim() { return toName; }
    }
    private static final Job[] TRADES = {Job.SMITH, Job.ENCHANTER, Job.TAILOR, Job.HUNTER, Job.BAKER, Job.JEWELLER, Job.HERBALIST, Job.MERCHANT};
    private static final String[] WHY = {"My sister married there, and I have not seen the child yet", "They say the well there never freezes. I mean to find out", "I owe somebody an apology, and it is a long walk, which helps", "The harvest needs hands, and I have two", "I am carrying letters. No, I do not read them. Not all of them", "I was born there. I want to see whether the big tree is still standing"};
    private final Game g; private double next = 45, t; private volatile boolean busy; /** Results from other threads, picked up by the next update. */ private final java.util.concurrent.ConcurrentLinkedQueue<Runnable> ready = new java.util.concurrent.ConcurrentLinkedQueue<>(); Road(Game g) { this.g = g; }
    void clear() { next = 45; ready.clear(); }

    // ------------------------------------------------------------ who comes along
    /** Nobody comes along by chance: for test scenes and stories that must not be disturbed. */ public boolean quiet;
    void update(double dt) {
        for (Runnable r; (r = ready.poll()) != null; ) r.run(); t -= dt; next -= dt; if (t > 0) return; t = .5; Actor a = g.player.a; if (quiet || next > 0 || busy || a.dead() || g.state != Game.PLAY) return; double x = a.m.x(), z = a.m.z(); Gen q = g.world.main;
        next = 12; if (g.delve.holds(x, a.m.y() + 1, z) || a.m.y() < q.column(x, z, new Gen.Col()).h - 7 || q.townAt(x, z, 50) != null || g.places.here != null) return; int n = 0; for (Mob m : g.mobs) if (m.road != null && !m.dead()) n++; if (n > 2) return;
        next = 33 + g.rnd.nextDouble() * 60; boolean night = g.time < .24 || g.time > .77; int k = g.rnd.nextInt(100); if (g.peaceful || g.quietSpawn>0 || g.day == 1 && g.playTime < 240) k = 0;
        if(k<69) traveller(false); else if(k<(night?91:95)) traveller(true); else if(k<98) cutpurse(); else if(k==98) robbers(2); else if(night && g.day>1) assassin(); else ambush();
    }
    /** A place on open ground some way off, or null. dir: which way from the hero, NaN for any. */
    private double[] spot(double dir, double near, double far) {
        Actor a = g.player.a; for (int i = 0; i < 24; i++) { double d = Double.isNaN(dir) ? g.rnd.nextDouble() * 6.283 : dir + g.rnd.nextGaussian() * .4, r = near + g.rnd.nextDouble() * (far - near), x = a.m.x() + Math.sin(d) * r, z = a.m.z() + Math.cos(d) * r; if (!g.world.ready(x, z)) continue; double y = g.world.floor(x, Blocks.H - 6, z); if (y > Blocks.SEA + .4 && Math.abs(y - a.m.y()) < 16 && g.world.id((int) Math.floor(x), (int) Math.floor(y - .3), (int) Math.floor(z)) < 32) return new double[]{x, y + .05, z}; } return null;
    }
    /** What the next one on the road is: 0 a human, 1 to 5 one of the lizard folk. */ private int kin;
    /** Now and then it is one of the lizard folk, and often so near one of their villages. */ private void who(double[] at) { boolean near = !g.world.main.wellsNear(at[0], at[2], 420).isEmpty(); kin = g.rnd.nextInt(100) < (near ? 45 : 14) ? 1 + g.rnd.nextInt(5) : 0; }
    private Mob person(Part p, Job j, double[] at) {
        Mob m = new Mob(g, Actor.Kind.FOLK, at[0], at[1], at[2]); m.road = new Walk(p, j); m.npcKey(g.rnd.nextLong() | 1L << 62); m.folk(j, g.rnd.nextInt(1 << 20) | kin << 20); m.hx(at[0]); m.hy(at[1]); m.hz(at[2]); m.yaw(m.yawTo(g.player.a.m.x(), g.player.a.m.z())); m.road.band.add(m); g.mobs.add(m); return m;
    }
    /** Somebody on the way to the nearest village that is not behind them. */
    public Mob traveller(boolean peddler) {
        double[] at = spot(Double.NaN, 42, 62); if (at == null) return null; who(at); Mob m = person(peddler ? Part.PEDDLER : Part.TRAVELLER, peddler ? TRADES[g.rnd.nextInt(TRADES.length)] : g.rnd.nextInt(3) == 0 ? Job.HUNTER : Job.VILLAGER, at); Walk w = m.road; w.why = WHY[g.rnd.nextInt(WHY.length)]; Actor a = g.player.a;
        /* walks past the hero until the way is known */ w.to = new double[]{a.m.x() * 2 - at[0], a.m.z() * 2 - at[2]}; World here = g.world; busy = true;
        here.jobs.submit(30, () -> { try { Gen q = here.gen(); int cx = Math.floorDiv((int) at[0], q.spacing()), cz = Math.floorDiv((int) at[2], q.spacing()); Town.Site b = null; double bd = 1e18; for (int i = -1; i <= 1; i++) for (int k = -1; k <= 1; k++) { Town.Site s = q.site(cx + i, cz + k); if (s == null) continue; double d = Math.hypot(s.x - at[0], s.z - at[2]), toHero = Math.hypot(s.x - a.m.x(), s.z - a.m.z()); if (d > 90 && d + (toHero > d ? 400 : 0) < bd) { bd = d + (toHero > d ? 400 : 0); b = s; } } if (b != null) { w.toName = b.name; w.to = new double[]{b.x, b.z}; } } finally { busy = false; } }); return m;
    }
    /** Looks like any other traveller, but takes more interest in the hero's bag than in the road. */
    public Mob cutpurse() { double[] at = spot(Double.NaN, 34, 50); if (at == null) return null; who(at); Mob m = person(Part.CUTPURSE, Job.VILLAGER, at); if (m.lizard() < 0) m.wear = new String[]{"hood", "scarf"}; m.nature = Face.Feel.CURIOUS; m.max(m.hp(30)); return m; }
    // A lone night encounter. The player sees a warning before combat starts.
    Mob assassin(){
        double[] at=spot(Double.NaN,36,52);
        if(at==null)return null;
        who(at);
        Mob m=person(Part.ASSASSIN,Job.HUNTER,at);
        m.name+=" the Nightblade";
        if(m.lizard()<0)m.wear=new String[]{"hood","scarf"};
        m.max(m.hp(38+Math.min(18,g.player.growth.level)));
        m.hold(Loot.weapon(m.rnd,Items.Type.DAGGERS,Rarity.UNCOMMON,2));
        m.f.weapon.damage=4.8;
        return m;
    }
    public List<Mob> robbers(int n) {
        double[] at = spot(Double.NaN, 36, 52); if (at == null) return List.of(); List<Mob> l = band(n, at); return l;
    }
    private List<Mob> band(int n, double[] at) {
        List<Mob> l = new ArrayList<>(); double might = Math.min(1.1, .15 + g.player.growth.level * .05); Items.Type[] arms = {Items.Type.SWORD, Items.Type.DAGGERS, Items.Type.AXE, Items.Type.MACE, Items.Type.SPEAR};
        for (int i = 0; i < n; i++) { double x = at[0] + (i == 0 ? 0 : g.rnd.nextGaussian() * 1.8), z = at[2] + (i == 0 ? 0 : g.rnd.nextGaussian() * 1.8), y = g.world.floor(x, at[1] + 3, z); if (y < 0 || Math.abs(y - at[1]) > 3) { x = at[0]; z = at[2]; y = at[1]; } who(at); Mob m = person(Part.ROBBER, Job.VILLAGER, new double[]{x, y + .05, z}); m.might(might); if (m.lizard() < 0) m.wear = new String[]{i == 0 ? "bandana" : "hood", "scarf"}; m.max(m.hp(30 + might * 26 + (i == 0 ? 14 : 0))); if (i == 0) m.scale(m.scale() * 1.06); m.hold(Loot.weapon(m.rnd, arms[g.rnd.nextInt(arms.length)], i == 0 && g.rnd.nextInt(3) == 0 ? Rarity.RARE : i == 0 ? Rarity.UNCOMMON : Rarity.COMMON, 2)); m.f.weapon.damage = 5 + might * 6; m.nature = Face.Feel.PROUD; l.add(m); }
        for (Mob m : l) m.road.band = l; return l;
    }
    /** Robbers have found somebody else before they found the hero. */
    public Mob ambush() {
        Mob v = traveller(true); if (v == null) return null; v.road.danger = true; v.max(v.hp(90)); double[] at = {v.m.x() + 3, v.m.y(), v.m.z() + 2}; for (Mob m : band(2, at)) { m.outlaw(true); m.road.asked = true; m.target(v); } g.hud.word("Somebody is calling for help"); v.cry("gasp", 1.2); return v;
    }

    /** The robbers who took the best thing out of a tombstone are still around when the hero comes back for it. */
    void loiter(Marks.Grave q) { double y = g.world.floor(q.x + 4, q.y + 3, q.z + 3); double[] at = y < 0 || Math.abs(y - q.y) > 3 ? new double[]{q.x, q.y + .05, q.z} : new double[]{q.x + 4, y + .05, q.z + 3}; List<Mob> l = band(2, at); Mob m = l.getFirst(); if (!q.thief.isEmpty()) m.name = q.thief; m.road.loot.add(q.kept); q.kept = null; for (Mob o : l) { o.outlaw(true); o.road.asked = true; } g.hud.word("They are still here"); }

    // ------------------------------------------------------------ on the way
    /** Where somebody on the road goes now: speed along x and z, and where to look. */
    double[] step(Mob m, double dt, double run) {
        Walk w = m.road; Actor h = g.player.a; double d = m.dist(h); double[] still = {0, 0, m.yawTo(h.m.x(), h.m.z())}; if (g.talking == m) return still; w.hold -= dt; w.lamp -= dt;
        if (!w.part.crook()) {
            if (g.time < .24 || g.time > .77) g.light(m.m.x(), m.m.y() + 1.2, m.m.z(), 1.6, 1.05, .5, 9); if (w.saved && !w.thanked) return d < 3 ? still : to(m, h.m.x(), h.m.z(), m.kind.walk * 1.8);
            if (w.danger && w.band.isEmpty()) w.danger = false; if (d < 5 && w.hold < -20) { w.hold = 2.5; m.act(Gesture.WAVE); m.feel(Face.Feel.GLAD, 2); } if (w.hold > 0 && d < 7) return still; if (Math.hypot(w.to[0] - m.m.x(), w.to[1] - m.m.z()) < 14) { nextTown(m,w); return still; } return to(m, w.to[0], w.to[1], m.kind.walk * 1.25);
        }
        if (w.leaving) { w.away += dt; double k = w.loot.isEmpty() ? 1.6 * m.kind.walk : run * 1.02; if (d > 62 || w.away > 45 && d > 30) { gone(m); return still; } return to(m, m.m.x() * 2 - h.m.x() + Math.sin(m.hx() + w.away * .5) * 3, m.m.z() * 2 - h.m.z() + Math.cos(m.hz() + w.away * .5) * 3, k); }
        if (h.dead() || g.places.here != null || g.world.main.townAt(h.m.x(), h.m.z(), 20) != null) { w.leaving = true; return still; } if(w.part==Part.ASSASSIN){
            if(g.sky.day>=.3 || g.quietSpawn>0 || g.peaceful){w.leaving=true;return still;}
            if(w.asked && w.hold>0)return still;
            if(d<13 && !g.player.perks.hidden() && m.sees(h,14) && m.canAttackHero()){
                if(!w.asked){
                    w.asked=true; w.hold=1.7;
                    m.act(Gesture.POINT);
                    g.toast(m.name+" draws two blades. Watch your back!");
                }else anger(m);
                return still;
            }
            return to(m,h.m.x(),h.m.z(),m.kind.walk*1.55);
        }
        return w.part == Part.CUTPURSE ? sneak(m, w, h, d, still) : rob(m, w, h, d, still);
    }
    private void nextTown(Mob m,Walk w) {
        Gen q=g.world.main;
        Town.Site b=Frontier.next(q,m.m.x(),m.m.z());
        if(b!=null) { w.toName=b.name; w.to=new double[]{b.x,b.z}; w.news=false; }
        else {w.toName=null; w.to=new double[]{m.hx(),m.hz()};}
    }
    private static double[] to(Mob m, double x, double z, double sp) { double dx = x - m.m.x(), dz = z - m.m.z(), l = Math.hypot(dx, dz) + 1e-6; return new double[]{dx / l * sp, dz / l * sp, Double.NaN}; }
    /** Does the hero look this way? */ private boolean watched(Mob m) { Actor h = g.player.a; return Math.abs(Actor.wrap(h.yawTo(m.m.x(), m.m.z()) - Math.atan2(Math.sin(g.player.yaw), -Math.cos(g.player.yaw)))) < .75; }

    /** Comes closer only while the hero looks the other way. */
    private double[] sneak(Mob m, Walk w, Actor h, double d, double[] still) {
        if (d < 1.5 && !g.menu.isOpen()) { steal(m); return still; } if (d < 11 && watched(m)) { if (w.lamp < 0) { w.lamp = 6; m.act(m.rnd.nextBoolean() ? Gesture.WAVE : Gesture.NOD); m.feel(Face.Feel.GLAD, 2); } still[2] += 1.2; return still; } return to(m, h.m.x(), h.m.z(), d > 14 ? m.kind.run * .6 : m.kind.walk * 1.7);
    }
    private void steal(Mob m) {
        Walk w = m.road; Bag b = g.player.bag; int peso = b.count(Items.PESO); Items.Stack got = null; if (peso >= 8 && m.rnd.nextInt(3) > 0) got = new Items.Stack(Items.PESO, Math.max(4, Math.min(peso / 3, 150)));
        else { List<Integer> l = new ArrayList<>(); for (int i = 9; i < 36; i++) if (b.s[i] != null && b.s[i].tool == null && !Blocks.block(b.s[i].id)) l.add(i); if (!l.isEmpty()) { Items.Stack s = b.s[l.get(m.rnd.nextInt(l.size()))]; got = new Items.Stack(s.id, Math.min(s.n, 6)); } else if (peso > 0) got = new Items.Stack(Items.PESO, Math.min(peso, 10)); }
        w.leaving = true; m.act(Gesture.POINT); if (got == null) { m.feel(Face.Feel.WORRY, 4); g.toast(m.name + " had a hand in your bag, and found nothing worth the trouble"); return; }
        b.take(got.id, got.n); w.loot.add(got); m.outlaw(true); g.sound.ui("click", .8, .6); g.shake(.2); g.hud.word("Thief!"); g.toast(m.name + " took " + got.n + " " + got.name() + ". One good hit, and they will let go of it"); g.player.a.feel(Face.Feel.ANGRY, 3);
    }
    /** Steps into the way, says what they want, and waits for an answer. */
    private double[] rob(Mob m, Walk w, Actor h, double d, double[] still) {
        Mob boss = w.band.getFirst(); boolean lead = boss == m || boss.dead(); boolean night = g.time < .24 || g.time > .77;
        if (w.waiting) { if (!g.menu.isOpen()) { if (lead) refuse(m, "Wrong answer"); } return still; }
        if (lead && d < 4.6 && !w.asked && !g.menu.isOpen() && m.sees(h, 8)) { if (night && m.rnd.nextInt(3) == 0) refuse(m, "Nobody walks here at night for free"); else ask(m); return still; }
        if (d < 3.4 + (lead ? 0 : w.band.indexOf(m) * .8)) return still; return to(m, h.m.x() + (lead ? 0 : Math.sin(m.hx()) * 3), h.m.z() + (lead ? 0 : Math.cos(m.hx()) * 3), d > 16 ? m.kind.run * .7 : m.kind.walk * 1.5);
    }
    private void ask(Mob m) {
        Walk w = m.road; Player p = g.player; int peso = p.bag.count(Items.PESO), want = Math.max(10, Math.min(400, 12 + peso / 3)), n = 0; for (Mob o : w.band) { if (!o.dead()) n++; o.road.asked = o.road.waiting = true; } List<Choice.Answer> l = new ArrayList<>(); int crew = n;
        if (peso >= want) l.add(new Choice.Answer("Pay " + want + " pesoGems", "They keep their word, mostly", new Items.Stack(Items.PESO, want), Hud.GOLD, () -> { p.bag.take(Items.PESO, want); w.loot.add(new Items.Stack(Items.PESO, want)); m.act(Gesture.BOW); g.toast("They count the gems, nod, and walk away"); off(w); }));
        int odds = odds(crew); l.add(new Choice.Answer("Look them in the eye", odds + " in 100 that they think better of it", null, Hud.TEAL, () -> { if (g.rnd.nextInt(100) < odds) { m.act(Gesture.RECOIL); for (Mob o : w.band) o.feel(Face.Feel.FEAR, 5); g.toast("They look at you, then at each other, and find that they have to be somewhere else"); p.growth.gain(25); off(w); } else refuse(m, "Nice try"); }));
        l.add(new Choice.Answer("Fight", crew == 1 ? "It is only one" : "There are " + crew + " of them", null, 0xffff7a5a, () -> refuse(m, "Have it your way"))); m.act(Gesture.POINT); m.say(1.6);
        String you = p.a.person.name; g.menu.choice.ask(m, crew > 1 ? m.name + " and friends" : m.name, new String[]{"That is a heavy bag you have there. Heavy bags are bad for the back. Let us help.", "This road costs something. It did not yesterday, but today it does.", "Nobody has to get hurt. That is a nice sentence, is it not? Let us keep it true."}[m.rnd.nextInt(3)] + "\n" + (peso >= want ? want + " pesoGems, and you walk on with all your fingers." : "What, no gems? Then we take what you are wearing."), l);
    }
    /** How likely it is, out of 100, that a band backs down: a strong and experienced hero with a good blade makes them think. */
    int odds(int crew) { Player p = g.player; Items.Stack s = p.bag.s[p.slot]; int v = 22 + (p.stats[0] - 10) * 4 + (p.stats[4] - 10) * 4 + p.growth.level * 3 + (s != null && s.tool != null ? 6 + s.tool.rarity.ordinal() * 7 : -10) - (crew - 1) * 9; return Math.max(5, Math.min(95, v)); }
    private void off(Walk w) { for (Mob o : w.band) { o.road.waiting = false; o.road.leaving = true; } }
    private void refuse(Mob m, String word) { g.hud.word(word); anger(m); m.cry("grumble", 1); }
    /** The whole band draws its blades. */
    void anger(Mob m) { for (Mob o : m.road.band) { o.road.waiting = false; o.road.asked = true; o.road.leaving = false; if (o.road.part.crook()) o.outlaw(true); if (!o.dead() && (o.road.part == Part.ROBBER || o.road.part==Part.ASSASSIN)) { o.target(g.player.a); g.noticed(o); } } }

    // ------------------------------------------------------------ how it ends
    /** Somebody on the road was hit. */
    void hurt(Mob m, Actor by) {
        Walk w = m.road; if (!w.part.crook()) return; if (w.part == Part.CUTPURSE) { letGo(m); w.leaving = true; m.outlaw(true); return; } if (by == g.player.a || Tame.own(by)) anger(m); int up = 0; for (Mob o : w.band) if (!o.dead()) up++;
        if (up == 1 && m.hp() > 0 && m.hp() < m.max() * .3) { letGo(m); m.target(null); w.leaving = true; m.outlaw(false); m.feel(Face.Feel.FEAR, 6); m.act(Gesture.RECOIL); g.hud.word("Keep it! Keep it all!"); g.pay(8 + m.rnd.nextInt(20), m.m.x(), m.m.y() + 1, m.m.z()); }
    }
    private void letGo(Mob m) { for (Items.Stack s : m.road.loot) if (s.id == Items.PESO) g.pay(s.n, m.m.x(), m.m.y() + 1, m.m.z()); else g.drop(s, m.m.x(), m.m.y() + 1.1, m.m.z(), m.rnd.nextGaussian(), 3, m.rnd.nextGaussian()); if (!m.road.loot.isEmpty()) g.toast("Your things are on the ground"); m.road.loot.clear(); }
    void fallen(Mob m, Actor by) {
        Walk w = m.road; if (w.part.crook()) { letGo(m); boolean all = true; for (Mob o : w.band) all &= o.dead(); if (!all) return; if (by == g.player.a) g.goal("road"); for (Mob o : g.mobs) if (o.road != null && o.road.danger && !o.dead() && o.dist(m) < 60) { o.road.danger = false; o.road.saved = true; o.flee(0); o.feel(Face.Feel.JOY, 8); } }
    }
    private void gone(Mob m) { if (!m.road.loot.isEmpty()) { g.toast(m.name + " got away with your things"); g.done.add("robbed"); } m.road.loot.clear(); m.hp(0); m.left(true); }

    // ------------------------------------------------------------ a talk by the wayside
    boolean talk(Mob m) {
        Walk w = m.road; if (w == null || m.outlaw()) return w != null; String you = g.player.a.person.name; List<Choice.Answer> l = new ArrayList<>(); w.hold = 4; m.say(1.5);
        if(w.part==Part.ASSASSIN){g.toast(m.name+" watches you in silence.");return true;}
        if (w.part == Part.ROBBER) { if (!w.leaving) ask(m); return true; }
        if (w.part == Part.CUTPURSE) { l.add(new Choice.Answer("Keep your hands where I can see them", "", null, Hud.TEAL, () -> { w.leaving = true; m.feel(Face.Feel.WORRY, 5); g.toast(m.name + " smiles, shows two empty hands, and is suddenly in a hurry"); g.player.growth.gain(15); })); l.add(new Choice.Answer("Good day to you too", "", null, Hud.GOLD, () -> m.act(Gesture.BOW))); g.menu.choice.ask(m, m.name, "Oh! You turned around. I mean: hello. Lovely weather. Lovely bag, too. Is that a good lock?", l); return true; }
        if (w.saved && !w.thanked) { w.thanked = true; Items.Stack gift = Loot.prize(g.rnd, g.rnd.nextInt(5) == 0 ? Rarity.VERY_RARE : Rarity.RARE, 2); l.add(new Choice.Answer("Thank you", gift.name(), gift, Hud.TEAL, () -> { if (g.player.bag.room(gift)) { g.player.bag.add(gift); g.hud.got(gift); } else g.drop(gift, m.m.x(), m.m.y() + 1, m.m.z(), 0, 2, 0); m.trust(m.trust() + 2); m.act(Gesture.WAVE); g.player.growth.gain(60); })); m.act(Gesture.BOW); g.menu.choice.ask(m, m.name, "You came. I shouted, and somebody actually came. Do you know how rarely that happens, " + you + "?\nPlease take this. I was going to sell it, but now it has a better story.", l); return true; }
        String way = w.toName == null ? "wherever the road goes" : w.toName; if (w.part == Part.PEDDLER) l.add(new Choice.Answer("Show me what you carry", m.job().title + " on the road", null, Hud.GOLD, () -> g.trade(m)));
        l.add(new Choice.Answer(w.news ? "Safe travels" : "Any news from the road?", w.news ? "" : "Travellers see a lot", null, Hud.TEAL, () -> { if (w.news) { m.act(Gesture.WAVE); return; } w.news = true; news(m); })); if (w.toName != null) l.add(new Choice.Answer("Where are you going?", "", null, Hud.GOLD, () -> { m.act(Gesture.POINT); g.menu.read(m.name, "To " + w.toName + ", " + Watch.of(Math.atan2(w.to[1] - m.m.z(), w.to[0] - m.m.x())) + " of here. " + w.why + ". You may walk with me for a while, if you like. Two are better than one, these days."); }));
        g.menu.choice.ask(m, m.name, (g.time > .77 || g.time < .24 ? "You gave me a fright! Nobody good is out this late. Except us, of course. " : "Well met, " + you + ". ") + "I am on my way to " + way + ".", l); return true;
    }
    /** Tells of a building or a dungeon that the hero does not know yet. */
    private void news(Mob m) {
        World here = g.world; double x = m.m.x(), z = m.m.z(); here.jobs.submit(20, () -> { Gen q = here.gen(); Place b = null; double bd = 1e18; List<Place> all = new ArrayList<>(q.placesNear(x, z, 1100)); all.addAll(q.wellsNear(x, z, 1100)); for (Place p : all) { double d = Math.hypot(p.site.x - x, p.site.z - z); if (d < bd && d > 80 && !g.places.knows(p)) { bd = d; b = p; } } Place f = b; double fd = bd; ready.add(() -> { if (g.world != here || g.menu.isOpen()) return; if (f == null) { g.menu.read(m.name, "We are in "+Gen.BIOMES[here.biome(x,z)]+". "+(m.road.toName==null?"I have no news from further afield.":"I am bound for "+m.road.toName+", about "+Math.round(Math.hypot(m.road.to[0]-x,m.road.to[1]-z))+" steps "+Watch.of(Math.atan2(m.road.to[1]-z,m.road.to[0]-x))+".")); return; } g.places.learn(f); if (f.site.type == Place.Type.DEEPWELL) { g.menu.read(m.name, (m.lizard() >= 0 ? "My people live " : "There are lizard folk living ") + Watch.of(Math.atan2(f.gate[2] - z, f.gate[0] - x)) + " of here, about " + Math.round(Math.hypot(f.gate[0] - x, f.gate[2] - z) / 50) * 50 + " steps, and then a good many more straight down. " + f.site.name + ", " + (m.lizard() >= 0 ? "we" : "they") + " call it. Look for an arch with five coloured stones. " + (m.lizard() >= 0 ? "You will be welcome, as long as your hands stay where they are." : "Do not be afraid of the teeth. They will ask whether you have eaten.") + "\n\n(It is on your map now.)"); return; } g.menu.read(m.name, "There is a " + f.site.type.label.toLowerCase() + " " + Watch.of(Math.atan2(f.site.z - z, f.site.x - x)) + " of here, about " + Math.round(fd / 50) * 50 + " steps. " + f.site.name + ", they call it. " + (f.foes.isEmpty() ? "Good people. Tell them I said hello." : "I would not go there alone. Something is still living in it, if living is the word.") + "\n\n(It is on your map now.)"); }); });
    }
}
