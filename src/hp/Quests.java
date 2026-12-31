package hp;

import hp.Items.Stack;
import java.io.*;
import java.util.*;

/**
 * What the hero has promised to people. Who needs something is settled by the person and the day, so everybody in a town has
 * their own troubles and new ones after a while. Promises kept are remembered: by the town, and by the one who asked.
 */
public final class Quests {
    public static final class Quest {
        public Ask ask; public long who, town; public String giver = "", home = "", other = "", lair = "", way = "", name = ""; /** Middle of the giver's town. */ public int hx, hz; /** Where to go, when it is not just anywhere. */ public int tx, tz; public boolean place;
        public int have, day, pay; long seed;
        /** Fills in the names. */ public String fill(String s) { return s.replace("{town}", home).replace("{other}", other).replace("{lair}", lair).replace("{way}", way).replace("{name}", name); }
        public String text() { return fill(ask.text); }
    }
    /** A promise that was kept. */ public record Past(String title, String giver, String home, String thanks, int day) { }

    private final Game g; public final ArrayList<Quest> open = new ArrayList<>(); public final ArrayList<Past> past = new ArrayList<>(); /** The one shown on the display. */ public Quest tracked;
    private final HashMap<Long, String> later = new HashMap<>(); private final HashMap<Long, Quest> offers = new HashMap<>(); private int offersFor = -1;
    public static final int MOST = 12;
    Quests(Game g) { this.g = g; }

    // ------------------------------------------------------------ who needs what
    /** What this person would like to ask, or null. */
    public Quest offer(Mob m) {
        if (m.life == null || m.town() == null || m.trust() < 0 || open.size() >= MOST || g.renown(m.town().site) <= Game.OUTLAW) return null; for (Quest q : open) if (q.who == m.npcKey()) return null;
        if (offersFor != g.day) { offersFor = g.day; offers.clear(); } if (offers.containsKey(m.npcKey())) return offers.get(m.npcKey()); Quest q = think(m); offers.put(m.npcKey(), q); return q;
    }
    private Quest think(Mob m) {
        int period = (g.day + (int) Math.floorMod(m.npcKey(), 3L)) / 3; if (g.done.contains("asked " + m.npcKey() + " " + period)) return null; Job job = m.job() == Job.RULER ? Job.ELDER : m.job(); Random r = new Random(m.npcKey() * 0x9E3779B97F4A7C15L + period * 7717L); r.nextInt(); Town t = m.town(); Town.Site s = t.site; Dungeon.Site lair = g.delve.lair(t); boolean calm = lair == null || g.delve.tamed(t);
        if (job != Job.ELDER && r.nextDouble() > (job == Job.CHILD || job == Job.GUARD ? .5 : .45)) return null; ArrayList<Ask> can = new ArrayList<>(); Town.Site other = null;
        EnumSet<Ask> asked = EnumSet.noneOf(Ask.class); for (Mob o : g.mobs) { Quest q = o == m || o.town() != t ? null : offers.get(o.npcKey()); if (q != null) asked.add(q.ask); } for (Quest q : open) if (q.town == Settle.key(s.x, s.z)) asked.add(q.ask);
        for (Ask a : Ask.ALL) if (a.job == job && !asked.contains(a) && !g.done.contains("quest " + m.npcKey() + " " + a.name())) {
            if (a.kind == Ask.Kind.LAIR && calm || a.kind == Ask.Kind.READ && (lair == null || g.delve.deed(lair).is(Delve.READ)) || a.kind == Ask.Kind.CARRY && (other = other != null ? other : near(s)) == null) continue; can.add(a);
        }
        if (can.isEmpty()) return null; Ask a = job == Job.ELDER && !calm ? Ask.THE_TROUBLE : can.get(r.nextInt(can.size())); if (!can.contains(a)) return null;
        Quest q = new Quest(); q.ask = a; q.who = m.npcKey(); q.town = Settle.key(s.x, s.z); q.giver = m.name; q.home = s.name; q.hx = s.x; q.hz = s.z; q.day = g.day; q.seed = r.nextLong(); do q.name = Mob.NAMES[r.nextInt(Mob.NAMES.length)]; while (m.name.startsWith(q.name));
        if (lair != null) { q.lair = lair.name; q.way = Watch.of(t.lair); if (a.kind == Ask.Kind.LAIR || a.kind == Ask.Kind.READ) { q.tx = lair.x; q.tz = lair.z; q.place = true; } } if (other != null) { q.other = other.name; if (a.kind == Ask.Kind.CARRY) { q.tx = other.x; q.tz = other.z; q.place = true; } }
        q.pay = job == Job.CHILD ? 1 : (int) switch (a.kind) { case BRING -> 10 + Shop.value(new Stack(a.what, 1)) * a.n * 1.7; case HUNT -> 12 + Actor.Kind.values()[a.what].hp * a.n * .55; case CARRY -> 25 + Math.hypot(q.tx - s.x, q.tz - s.z) / 22; case LAIR -> 110 + lair.might * 220; case READ -> 60 + lair.might * 60; }; return q;
    }
    /** The nearest other village within a day's walk. */
    private Town.Site near(Town.Site s) { int C = g.world.main.spacing(), gx = Math.floorDiv(s.x, C), gz = Math.floorDiv(s.z, C); Town.Site best = null; double d = 1e9; for (int i = -3; i <= 3; i++) for (int j = -3; j <= 3; j++) { Town.Site o = i == 0 && j == 0 ? null : g.world.gen().site(gx + i, gz + j); if (o == null) continue; double e = Math.hypot(o.x - s.x, o.z - s.z); if (e < d) { d = e; best = o; } } return best; }

    // ------------------------------------------------------------ how it goes
    private Dungeon.Site lair(Quest q) { int C = g.world.main.spacing(); return g.world.gen().deep(0, Math.floorDiv(q.hx, C), Math.floorDiv(q.hz, C)); }
    public int have(Quest q) {
        return switch (q.ask.kind) { case BRING -> Math.min(q.ask.n, g.player.bag.count(q.ask.what)); case HUNT -> Math.min(q.ask.n, q.have); case CARRY -> 1; case LAIR -> { Dungeon.Site s = lair(q); yield s != null && g.delve.deed(s).is(Delve.WON | Delve.PEACE) ? 1 : 0; } case READ -> { Dungeon.Site s = lair(q); yield s != null && g.delve.deed(s).is(Delve.READ) ? 1 : 0; } };
    }
    public boolean ready(Quest q) { return have(q) >= q.ask.n; }
    /** What has to be done, in a few words. */
    public String task(Quest q) {
        int n = have(q); Ask a = q.ask; return switch (a.kind) {
            case BRING -> n >= a.n ? "Bring the " + Items.DEF[a.what].name() + " to " + q.giver + " in " + q.home : Items.DEF[a.what].name() + " " + n + " of " + a.n; case HUNT -> n >= a.n ? "Tell " + q.giver + " in " + q.home : foes(a.what) + " near " + q.home + " " + n + " of " + a.n;
            case CARRY -> "Speak to the elder of " + q.other; case LAIR -> n > 0 ? "Tell " + q.giver + " in " + q.home : "End the trouble at " + q.lair; case READ -> n > 0 ? "Tell " + q.giver + " in " + q.home : "Read the old pages in " + q.lair; };
    }
    private static String foes(int kind) { return switch (Actor.Kind.values()[kind]) { case WOLF -> "Wolves"; case GRUK -> "Gruks"; case GLOB -> "Globs"; case BONELING -> "Bonelings"; case BOAR -> "Tuskers"; case GOLEM -> "Golems"; case OGRE -> "Ogres"; case TROLL -> "Trolls"; case WEAVER -> "Weavers"; case WRAITH -> "Wraiths"; case HOUND -> "Crypt hounds"; case LYNX -> "Rime lynxes"; case BARROW -> "Barrow boars"; case COLOSSUS -> "Root colossi"; case TOLLKEEPER -> "Tollkeepers"; case LICH -> "Liches"; case HAG -> "Briar hags"; case SEXTON -> "Pale sextons"; case GUTTER -> "Gutterkin"; case WAX -> "Wax pilgrims"; case WIDOW -> "Iron widows"; case SALT -> "Saltbound"; case TOAD -> "Mire toads"; case BASILISK -> "Glass basilisks"; case DRAKE -> "Belfry drakes"; case MANTICORE -> "Manticores"; case HYDRA -> "Hydras"; case MOON -> "Moon eaters"; default -> "Foes"; }; }
    /** Where to go next, x and z. */ public double[] to(Quest q) { return ready(q) && q.ask.kind != Ask.Kind.CARRY ? new double[]{q.hx, q.hz} : q.place ? new double[]{q.tx, q.tz} : null; }
    /** Metres around a town that count as "near" when somebody asks to have foes driven off. */ private static final double NEAR = 900;
    void killed(Mob m) {
        for (Quest q : open) { if (q.ask.kind != Ask.Kind.HUNT || q.ask.what != m.kind.ordinal() || q.have >= q.ask.n || Math.hypot(m.m.x() - q.hx, m.m.z() - q.hz) > NEAR) continue; q.have++; g.hud.goal(q.ask.title + ": " + (q.have < q.ask.n ? q.have + " of " + q.ask.n : "go back to " + q.giver)); if (q.have == q.ask.n) { g.sound.ui("goal", .35, 1.1); guide(q); } }
    }
    /** Marks the way on the map. */ public void guide(Quest q) { tracked = q; double[] p = to(q); if (p != null) g.mark = p; }

    public void accept(Mob m, Quest q) { offers.remove(m.npcKey()); open.add(q); q.day = g.day; g.player.lore.fresh++; g.sound.ui("goal", .35, .95); m.act(engine.anim.Gesture.NOD); m.trust(m.trust() + .5); guide(q); g.goal("quest"); }
    /** A promise is taken back. It costs a little trust, not more. */ public void drop(Quest q) { open.remove(q); if (tracked == q) tracked = open.isEmpty() ? null : open.get(0); g.done.add("asked " + q.who + " " + (g.day + (int) Math.floorMod(q.who, 3L)) / 3); offers.remove(q.who); for (Mob m : g.mobs) if (m.npcKey() == q.who && m.life != null) m.trust(m.trust() - 1); }
    /** The open promise this person is waiting for, or can take a delivery of. */
    public Quest at(Mob m) {
        if (m.life == null) return null; for (Quest q : open) if (q.ask.kind != Ask.Kind.CARRY && q.who == m.npcKey()) return q;
        if (m.job() == Job.ELDER && m.town() != null) for (Quest q : open) if (q.ask.kind == Ask.Kind.CARRY && Settle.key(q.tx, q.tz) == Settle.key(m.town().site.x, m.town().site.z)) return q; for (Quest q : open) if (q.who == m.npcKey()) return q; return null;
    }
    public boolean here(Mob m, Quest q) { return ready(q) && (q.ask.kind != Ask.Kind.CARRY || m.job() == Job.ELDER && m.town() != null && m.town().site.x == q.tx && m.town().site.z == q.tz); }

    // ------------------------------------------------------------ promises kept
    /** Hands it in. Returns what the person says. */
    public String finish(Mob m, Quest q) {
        if (!here(m, q)) return null; Ask a = q.ask; Player p = g.player; if (a.kind == Ask.Kind.BRING && !p.bag.take(a.what, a.n)) return null;
        open.remove(q); if (tracked == q) tracked = open.isEmpty() ? null : open.get(0); double[] goal = g.mark; if (goal != null && Math.hypot(goal[0] - (q.place ? q.tx : q.hx), goal[1] - (q.place ? q.tz : q.hz)) < 5) g.mark = null; String say = q.fill(a.thanks);
        put(new Stack(Items.PESO, q.pay)); g.done.add("quest " + q.who + " " + a.name()); g.done.add("asked " + q.who + " " + (g.day + (int) Math.floorMod(q.who, 3L)) / 3); offers.remove(q.who); past.add(new Past(a.title, q.giver, q.home, say, g.day)); later.put(q.who, q.fill(a.later));
        for (Mob o : g.mobs) if (o.life != null && (o.npcKey() == q.who || o == m)) o.trust(Math.min(20, o.trust() + 4)); Town.Site home = g.world.gen().site(Math.floorDiv(q.hx, g.world.main.spacing()), Math.floorDiv(q.hz, g.world.main.spacing())); if (home != null) g.renown(home, 2); if (a.kind == Ask.Kind.CARRY && m.town() != null) g.renown(m.town().site, 2);
        gift(m, a.kind == Ask.Kind.CARRY ? a.job : m.job(), new Random(q.seed)); p.growth.gain(30 + Math.min(120, q.pay * .3)); g.sound.ui("goal", .6, 1); g.hud.goal(a.title + " is done"); m.act(m.job() == Job.CHILD ? engine.anim.Gesture.GIGGLE : engine.anim.Gesture.CLAP); m.say(2.5); p.a.feel(engine.anim.Face.Feel.JOY, 3); g.goal("kept"); return say;
    }
    private void put(Stack s) { Actor a = g.player.a; Stack k = s.copy(s.n); g.hud.got(s); k.n = g.player.bag.add(k); if (k.n > 0) g.drop(k, a.m.x(), a.m.y() + 1, a.m.z(), 0, 2, 0); }
    /** What somebody gives who has more than money: knowledge from the learned, good work from the craftsmen. */
    private void gift(Mob m, Job job, Random r) {
        Lore l = g.player.lore; double luck = g.luck() + 2; switch (job) {
            case HERBALIST, INNKEEPER, BEEKEEPER -> { ArrayList<Brew> no = new ArrayList<>(); for (Brew b : Brew.ALL) if (!l.knows(b)) no.add(b); if (!no.isEmpty()) l.learn(no.get(r.nextInt(no.size()))); else put(new Stack(Brew.ALL[r.nextInt(Brew.ALL.length)].item(), 2)); }
            case ENCHANTER, STARGAZER -> { ArrayList<Object> no = new ArrayList<>(); for (Power p : Power.values()) if (p != Power.NONE && !l.knows(p)) no.add(p); for (Wear.Boon b : Wear.Boon.values()) if (b != Wear.Boon.NONE && !l.knows(b)) no.add(b); if (no.isEmpty()) put(new Stack(Items.LUMINITE_GEM, 3)); else { Object o = no.get(r.nextInt(no.size())); if (o instanceof Power p) l.learn(p); else l.learn((Wear.Boon) o); } }
            case SMITH, GUARD, ELDER -> put(new Stack(Loot.weapon(r, new Items.Type[]{Items.Type.SWORD, Items.Type.MACE, Items.Type.SPEAR, Items.Type.GREATSWORD, Items.Type.AXE}[r.nextInt(5)], Rarity.roll(r, luck), 2))); case MINER, MASON, CARPENTER -> put(new Stack(Loot.weapon(r, r.nextBoolean() ? Items.Type.PICK : Items.Type.AXE, Rarity.roll(r, luck), 2))); case GUNSMITH -> put(new Stack(Loot.weapon(r, Items.Type.PISTOL, Rarity.roll(r, luck), 2)));
            case TAILOR, HUNTER -> put(new Stack(Loot.wear(r, Rarity.roll(r, luck), 1.6))); case SCRIBE, BARD -> { for (int i = 0; i < 40; i++) { Book b = Book.ALL[r.nextInt(Book.ALL.length)]; if (!l.books.contains(b)) { g.later(1.2, () -> l.read(b)); return; } } } case CHILD -> { } default -> { if (r.nextInt(3) > 0) put(new Stack(Items.TONIC, 2)); }
        }
    }
    /** Something this person still says about what the hero did, or null. */ String memory(Mob m) { return later.get(m.npcKey()); }

    void clear() { open.clear(); past.clear(); later.clear(); offers.clear(); tracked = null; offersFor = -1; }
    void write(DataOutput o) throws IOException {
        o.writeInt(open.size()); for (Quest q : open) { o.writeUTF(q.ask.name()); o.writeLong(q.who); o.writeLong(q.town); for (String s : new String[]{q.giver, q.home, q.other, q.lair, q.way, q.name}) o.writeUTF(s); for (int v : new int[]{q.hx, q.hz, q.tx, q.tz, q.place ? 1 : 0, q.have, q.day, q.pay}) o.writeInt(v); o.writeLong(q.seed); } o.writeInt(open.indexOf(tracked));
        o.writeInt(past.size()); for (Past q : past) { o.writeUTF(q.title); o.writeUTF(q.giver); o.writeUTF(q.home); o.writeUTF(q.thanks); o.writeInt(q.day); } o.writeInt(later.size()); for (var e : later.entrySet()) { o.writeLong(e.getKey()); o.writeUTF(e.getValue()); }
    }
    void read(DataInput i) throws IOException {
        clear(); int n = i.readInt(); for (int k = 0; k < n; k++) { Quest q = new Quest(); String a = i.readUTF(); q.who = i.readLong(); q.town = i.readLong(); q.giver = i.readUTF(); q.home = i.readUTF(); q.other = i.readUTF(); q.lair = i.readUTF(); q.way = i.readUTF(); q.name = i.readUTF(); q.hx = i.readInt(); q.hz = i.readInt(); q.tx = i.readInt(); q.tz = i.readInt(); q.place = i.readInt() != 0; q.have = i.readInt(); q.day = i.readInt(); q.pay = i.readInt(); q.seed = i.readLong(); for (Ask x : Ask.ALL) if (x.name().equals(a)) q.ask = x; if (q.ask != null) open.add(q); }
        int t = i.readInt(); tracked = t < 0 || t >= open.size() ? null : open.get(t); n = i.readInt(); for (int k = 0; k < n; k++) past.add(new Past(i.readUTF(), i.readUTF(), i.readUTF(), i.readUTF(), i.readInt())); n = i.readInt(); for (int k = 0; k < n; k++) later.put(i.readLong(), i.readUTF());
    }
}
