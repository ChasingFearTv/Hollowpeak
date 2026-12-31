package hp;
import engine.anim.*; import engine.combat.*; import engine.gfx.Fx; import engine.phys.Body; import java.util.*;

/** Computer-controlled creatures: villagers with a daily routine, animals, and enemies that circle, attack and block. */
public class Mob extends Actor {
    Horse horse;
    private Actor targetIs; public final Actor target() { long r = Body.whole(rec, 50); if (r == 0) return targetIs = null; if (targetIs == null || targetIs.rec != r) { /* Rust chose somebody else */ targetIs = g.minds.who(r); if (targetIs == null) Body.whole(rec, 50, 0); } return targetIs; } public final Actor target(Actor v) { Body.whole(rec, 50, v == null ? 0 : v.rec); return targetIs = v; }
    public final double hx() { return Body.number(rec, 51); } public final double hx(double v) { return Body.number(rec, 51, v); }
    public final double hy() { return Body.number(rec, 52); } public final double hy(double v) { return Body.number(rec, 52, v); }
    public final double hz() { return Body.number(rec, 53); } public final double hz(double v) { return Body.number(rec, 53, v); }
    /** Seconds a marksman's mark still shows, see Perk.MARKED. */ final double marked() { return Body.number(rec, 54); } final double marked(double v) { return Body.number(rec, 54, v); }
    final double pause() { return Body.number(rec, 55); } final double pause(double v) { return Body.number(rec, 55, v); }
    final double goal() { return Body.number(rec, 56); } final double goal(double v) { return Body.number(rec, 56, v); }
    final double tx() { return Body.number(rec, 57); } final double tx(double v) { return Body.number(rec, 57, v); }
    final double tz() { return Body.number(rec, 58); } final double tz(double v) { return Body.number(rec, 58, v); }
    final double cool() { return Body.number(rec, 59); } final double cool(double v) { return Body.number(rec, 59, v); }
    { goal(Double.NaN); }
    private double think() { return Body.number(rec, 60); } private double think(double v) { return Body.number(rec, 60, v); }
    private double calmed() { return Body.number(rec, 61); } private double calmed(double v) { return Body.number(rec, 61, v); }
    private double lastX() { return Body.number(rec, 62); } private double lastX(double v) { return Body.number(rec, 62, v); }
    private double lastZ() { return Body.number(rec, 63); } private double lastZ(double v) { return Body.number(rec, 63, v); }
    private double sound() { return Body.number(rec, 64); } private double sound(double v) { return Body.number(rec, 64, v); }
    private double strafe;
    final double stuck() { return Body.number(rec, 65); } final double stuck(double v) { return Body.number(rec, 65, v); }
    final int side() { return (int) Body.whole(rec, 66); } final int side(int v) { Body.whole(rec, 66, v); return v; }
    { side(1); }
    /** Seconds of plain fear: somebody blew a horn. */ final double scared() { return Body.number(rec, 67); } final double scared(double v) { return Body.number(rec, 67, v); }
    /** Job, home and daily round of a villager. */ public Folk life; private Shop shop; public String name; public final boolean thrower() { return Body.is(rec, 68); } public final boolean thrower(boolean v) { return Body.is(rec, 68, v); }
    public boolean home;
    /** Where a raider is heading, x and z, or null. */ double[] march; /** Who hurt them last. */ private Actor lastIs; final Actor last() { long r = Body.whole(rec, 69); if (r == 0) return lastIs = null; if (lastIs == null || lastIs.rec != r) { /* Rust chose somebody else */ lastIs = g.minds.who(r); if (lastIs == null) Body.whole(rec, 69, 0); } return lastIs; } final Actor last(Actor v) { Body.whole(rec, 69, v == null ? 0 : v.rec); return lastIs = v; }
    /** Has lost heart and only wants to get away. */ final boolean routed() { return Body.is(rec, 70); } final boolean routed(boolean v) { return Body.is(rec, 70, v); }
    int lost; private double hopT() { return Body.number(rec, 71); } private double hopT(double v) { return Body.number(rec, 71, v); }
    public final double flee() { return Body.number(rec, 72); } public final double flee(double v) { return Body.number(rec, 72, v); }
    private Mob mateIs; public final Mob mate() { return mateIs; } public final Mob mate(Mob v) { Body.whole(rec, 73, v == null ? 0 : v.rec); return mateIs = v; }
    final double chat() { return Body.number(rec, 74); } final double chat(double v) { return Body.number(rec, 74, v); }
    public final double trust() { return Body.number(rec, 75); } public final double trust(double v) { return Body.number(rec, 75, v); }
    public final long npcKey() { return Body.whole(rec, 76); } public final long npcKey(long v) { return Body.whole(rec, 76, v); }
    { npcKey(-1); }
    private double jumpCd() { return Body.number(rec, 77); } private double jumpCd(double v) { return Body.number(rec, 77, v); }
    static final String[] NAMES = {"Pim", "Oswin", "Tansy", "Bram", "Ferra", "Mosley", "Juniper", "Holt", "Wenna", "Corbin", "Sorrel", "Alder", "Mirrin", "Tobin", "Hazel", "Quill", "Nettie", "Rufus", "Posy", "Garrick", "Ansel", "Bettany", "Cole", "Dorrie", "Edric", "Fennel", "Greer", "Hollis", "Ida", "Jory", "Kestrel", "Linnet", "Marlo", "Nell", "Orrin", "Perrin", "Quince", "Rosalind", "Silas", "Thea", "Ulric", "Vesper", "Wilmot", "Yara", "Zeb", "Isolde", "Barnaby", "Clover", "Dunstan", "Elspeth", "Finch", "Gwenna", "Hob", "Ivo", "Jessamy", "Lorcan", "Maud", "Odette", "Piers", "Rue"};
    /** The dungeon this one lives in, which of its people it is, and what it is there. */ public Dungeon den; public final int role() { return (int) Body.whole(rec, 78); } public final int role(int v) { Body.whole(rec, 78, v); return v; }
    public int spot;
    public Dungeon.Breed breed = Dungeon.Breed.PLAIN; Spell[] book = {}; private double castT() { return Body.number(rec, 79); } private double castT(double v) { return Body.number(rec, 79, v); }
    { castT(2); }
    private boolean furious() { return Body.is(rec, 80); } private boolean furious(boolean v) { return Body.is(rec, 80, v); }
    /** Whom this one knows by that record, see Minds.who. */ Actor known(long r) { return targetIs != null && targetIs.rec == r ? targetIs : lastIs != null && lastIs.rec == r ? lastIs : null; }
    /** Any creature: the great monsters have minds of their own. */
    public static Mob of(Game g, Kind k, double x, double y, double z) { return Fiend.is(k) ? new Fiend(g, k, x, y, z) : new Mob(g, k, x, y, z); }
    /** Takes the place of one of a dungeon's people. */
    void settle(Dungeon d, Dungeon.Dweller w) {
        den = d; spot = w.id; role(w.role); breed = w.breed; might(w.might); name = w.name; boolean boss = role() == Dungeon.BOSS, warden = role() == Dungeon.WARDEN; double big = boss ? kind == Kind.GLOB ? 2.4 : kind == Kind.WOLF ? 1.7 : kind == Kind.GOLEM ? 1.22 : 1.40 : warden ? 1.15 : 1; double gr = Kin.great(g.cast, kind); if (gr > 1.3) big = 1 + (big - 1) * .4; if (kind == Kind.GLOB && boss) scale(1);
        scale(scale() * big); size(size() * big); m.w(Kin.fits(kind.w, kind.w * scale(), .85)); m.h(Kin.fits(kind.h, kind.h * scale(), 2.75)); max(hp(kind.hp * (kind == Kind.GLOB ? scale() : 1) * (1 + might() * .9) * (kind == Kind.GOLEM ? boss ? 1.5 : warden ? .7 : 1 : boss ? 4.4 : warden ? 2 : 1))); if (breed != Dungeon.Breed.PLAIN) { tintA = breed.color; if (kind != Kind.GLOB) tintB = breed.color; }
        if (kind == Kind.GRUK || kind == Kind.BONELING) { Arrays.fill(worn, null); arms(kind == Kind.GRUK ? 4 : 3, boss ? .9 : warden ? .6 : .2); }
        if (role() == Dungeon.SORCERER || boss && kind == Kind.BONELING && (breed == Dungeon.Breed.TIDE || breed == Dungeon.Breed.STAR)) { thrower(false); hold(boss ? Loot.weapon(rnd, Items.Type.STAFF, Rarity.at(2 + (might() > 1.4 ? 1 : 0)), 1 + might() * 2) : new Items.Tool(Items.Type.STAFF, 1 + rnd.nextInt(3), 1, 0)); }
        else if (boss && f != null && kind != Kind.GOLEM) { thrower(false); hold(Loot.weapon(rnd, kind == Kind.GRUK ? rnd.nextBoolean() ? Items.Type.GREATAXE : Items.Type.MACE : rnd.nextBoolean() ? Items.Type.GREATSWORD : Items.Type.SCYTHE, Rarity.at(2 + (might() > 1.4 ? 1 : 0)), 1 + might() * 2)); }
        if (role() == Dungeon.SORCERER || boss) book = switch (breed) { case GRAVE -> boss ? new Spell[]{Spell.CHAIN, Spell.BOLT} : new Spell[]{Spell.BOLT}; case EMBER -> new Spell[]{Spell.FIREBALL}; case FROST -> new Spell[]{Spell.BOLT, Spell.FROSTRING}; case TIDE -> boss ? new Spell[]{Spell.FROSTRING, Spell.BOLT, Spell.CHAIN} : new Spell[]{Spell.BOLT, Spell.FROSTRING}; case STAR -> boss ? new Spell[]{Spell.STARFALL, Spell.BOLT, Spell.CHAIN} : new Spell[]{Spell.BOLT, Spell.BLINK}; case CRYSTAL -> new Spell[]{Spell.CHAIN}; default -> role() == Dungeon.SORCERER ? new Spell[]{Spell.BOLT} : new Spell[0]; };
        if (f != null) { f.weapon.damage = kind.dmg * (1 + might() * .45) * (boss ? 1.35 : 1); f.tempo *= boss ? .9 : 1; f.maxStamina = f.stamina = 1000; } if (name == null && breed != Dungeon.Breed.PLAIN) name = breed.title + " " + (role() == Dungeon.SORCERER ? "Sorcerer" : Character.toUpperCase(kind.name().charAt(0)) + kind.name().substring(1).toLowerCase()); hx(m.x()); hy(m.y()); hz(m.z());
    }
    /** How a blow of fire or frost suits this breed. */ double weak(Blow b) { int e = b.gem; return e == 2 ? breed == Dungeon.Breed.EMBER ? .2 : breed == Dungeon.Breed.FROST || breed == Dungeon.Breed.MOSS ? 1.5 : 1 : e == 3 ? breed == Dungeon.Breed.FROST ? .2 : breed == Dungeon.Breed.EMBER ? 1.6 : breed == Dungeon.Breed.TIDE ? 1.3 : 1 : 1; }
    /** Spells of sorcerers and keepers. True while casting. */
    private boolean conjure(Actor o, double d, double dt) {
        castT(castT() - dt); if (book.length == 0 || castT() > 0 || stun() > 0 || f != null && f.attack != null || d > 22 || !sees(o, 24)) return false; Spell s = null; for (int i = 0; i < 6 && s == null; i++) { Spell q = book[rnd.nextInt(book.length)]; if (q == Spell.FROSTRING && d > 5.5 || q == Spell.BLINK && d > 4 || q == Spell.STARFALL && d < 5) continue; s = q; } if (s == null) { castT(.5); return false; }
        boolean up = s == Spell.STARFALL || s == Spell.FROSTRING; castT((role() == Dungeon.BOSS ? 3.4 : 2.6) + rnd.nextDouble() * 1.8 + (s == Spell.STARFALL ? 3 : 0)); if (furious()) castT(castT() * .65); if (f != null && kind != Kind.GOLEM) f.play("cast", up ? Style.CASTUP : Style.CAST, Motion.ALL, 1); int c = 0xff000000 | s.color; for (int i = 0; i < 14; i++) g.fx.add(Fx.STAR, m.x() + rnd.nextGaussian() * .5, m.y() + m.h() * (.4 + rnd.nextDouble() * .6), m.z() + rnd.nextGaussian() * .5, 0, .8, 0, .16, .5, c, 6, 0, 0); g.sound.at("spell_soft", m.x(), m.y() + 1, m.z(), .6, 1.4);
        Spell q = s; double power = (.32 + might() * .22) * g.foeDamage(); g.later(.55, () -> { if (dead() || stun() > 0) return; double[] at = q == Spell.BLINK ? new double[]{m.x() * 2 - o.m.x(), m.y() + 1, m.z() * 2 - o.m.z()} : o.mid(); if (q == Spell.BLINK) { double l = Math.hypot(at[0] - m.x(), at[2] - m.z()) + .1; at[0] = m.x() + (at[0] - m.x()) / l * 8; at[2] = m.z() + (at[2] - m.z()) / l * 8; } g.magic.cast(q, this, at, power); }); return true;
    }
    /** The summit this one belongs to, or null. */ public Summit peak; /** What somebody on the road is up to, or null. */ public Road.Walk road; /** A thief who has shown it: fair game for everybody. */ public final boolean outlaw() { return Body.is(rec, 81); } public final boolean outlaw(boolean v) { return Body.is(rec, 81, v); }
    /** Walked out of sight and is taken away. */ final boolean left() { return Body.is(rec, 82); } final boolean left(boolean v) { return Body.is(rec, 82, v); }
    @Override public boolean foe() { return tame == null && (outlaw() || kind.foe()); } @Override public boolean civil() { return kind == Kind.FOLK && !outlaw(); }
    /** Stays where it stands. */ final boolean rooted() { return Body.is(rec, 83); } final boolean rooted(boolean v) { return Body.is(rec, 83, v); }
    /** The building it holds against everybody, and its post there. */ public Place place; int post = -1;
    public Job job() { return life != null ? life.job : road != null ? road.job : trade != null ? trade : Job.VILLAGER; } /** What they did at home, and the number their looks come from. */ Job trade; int seed; /** The village they belong to, or null. */ public Town town() { return life == null ? null : life.town; }
    /** Goods and money of this villager; new goods arrive every other day. */
    public Shop shop() { if (shop == null || shop.period != Shop.period(g.day)) { shop = new Shop(job(), npcKey(), g.day, g.luck()); shop.restore(g.shops.get(npcKey())); g.shops.put(npcKey(), shop.state()); } return shop; }
    @Override public int purse() { return kind == Kind.FOLK ? shop().purse : super.purse(); }
    /** Which smaller relative this is, or null. */ public Kin.One kin; /** Belongs to the hero, or null. */ public Tame tame; /** Seconds of sleep from drowse bread, loaves eaten and meals had while asleep. */ public final double slumber() { return Body.number(rec, 84); } public final double slumber(double v) { return Body.number(rec, 84, v); }
    final int fedBy() { return (int) Body.whole(rec, 85); } final int fedBy(int v) { Body.whole(rec, 85, v); return v; }
    int drowsy;
    private double nap() { return Body.number(rec, 86); } private double nap(double v) { return Body.number(rec, 86, v); }
    /** Becomes one of the smaller relatives: another body, less strength, a name of its own. */
    // A fleshed variant of the roaming undead. Share Boneling combat and quest credit.
    boolean zombie;
    void risen(){
        zombie=true;
        hold(null); Arrays.fill(worn,null);
        model(g.cast.get("hero"));
        Person p=new Person(); p.female=rnd.nextBoolean();
        p.skin=0x84946a; p.hairColor=0x3c382d; p.eyes=0xffb851; p.shade=0x544130;
        p.height=rnd.nextDouble()*1.6-.8;p.build=-.5;p.age=8;
        looks(p); name="Rotwalker"; tintA=0x705243; tintB=0x393b36;
        m.w(.32*scale()); m.h(1.64*scale()); f.tempo=.72;
        hp(max(29));
    }
    public Mob kin(Kin.One o) {
        kin = o; model(g.cast.get(o.key())); double full = g.cast.get(kind.model).height, k = o.pal() ? 1 : o.tall() / full, grown = Kin.grown(g.cast, o); scale(grown * (.94 + rnd.nextDouble() * .12)); size(Math.max(.3, model.height * grown / 1.75)); m.w(wide() * scale()); m.h(high() * scale()); if (!o.pal()) max(Math.max(8, kind.hp * (.24 + .07 * o.tier()))); else max(20); hp(max()); tintA = tintB = 0xffffff; if (f != null) { f.weapon.damage = kind.dmg * (.4 + .06 * o.tier()); f.tempo *= 1.12; }
        c = model.crawl == null ? null : new Crawler.State(); if (model.quad == null) q = null; else if (q == null) q = new Quad.State(); return this;
    }
    public int fedByNow() { return fedBy(); }
    double wide() { return kin == null ? kind.w : kin.pal() ? .22 * kin.tall() / .5 : Math.max(.16, kind.w * kin.tall() / g.cast.get(kind.model).height); } double high() { return kin == null ? kind.h : kin.pal() ? kin.tall() * .9 : kind.h * kin.tall() / g.cast.get(kind.model).height; }
    /** What to call this one. */ public String title() { return name != null ? name : "The " + Tame.kind(this).toLowerCase(); }
    /** Wakes from its own sleep, for those who have one. */ void asleepNow(boolean on) { }
    @Override double force() { return tame != null ? 1.25 : super.force(); }
    /** A friendly hand between the ears. */
    public void pat() {
        hp(Math.min(max(), hp() + max() * .1)); g.sound.at(voice(false), m.x(), m.y() + m.h(), m.z(), .7, 1.2); if (m.ground() && m.h() < 1.4) { m.vy(3); m.ground(false); } for (int i = 0; i < 9; i++) g.fx.add(g.fx.or("Heart", Fx.STAR), m.x() + rnd.nextGaussian() * .22, m.y() + m.h() + .1, m.z() + rnd.nextGaussian() * .22, 0, .8, 0, .15, .9, 0xffff8ab0, 4, -.4, 1);
        g.player.a.act(Gesture.NOD); g.player.a.feel(Face.Feel.FOND, 2);
    }
    /** Lies down and sleeps, or gets up again. */
    private void doze(double dt) {
        if (slumber() > 0) { slumber(slumber() - dt); if (slumber() <= 0) { fedBy(0); if (!foe()) flee(3); else target(null); g.sound.at(voice(false), m.x(), m.y() + m.h() * .8, m.z(), .7, 1); } if (rnd.nextDouble() < dt * 1.3) g.fx.add(Fx.STAR, m.x() + StrictMath.sin(yaw()) * m.w(), m.y() + m.h() * .6, m.z() + StrictMath.cos(yaw()) * m.w(), .15, .5, .1, .14, 1.6, 0xffb8c8ff, 1, -.1, .5); }
        nap(nap() + ((slumber() > 0 ? 1 : 0) - nap()) * Math.min(1, dt * 2.2)); if (nap() < .004) { if (nap() > 0) { nap(0); if (f != null && seat == null) f.travel.seat = 0; } return; }
        if (f != null && seat == null) { f.travel.seat = nap(); f.travel.seatY = .10; f.travel.doze = true; } else if (q != null) q.rest = Math.max(q.rest, nap()); if (face != null) face.mood(Face.Feel.ASLEEP);
    }
    /** How far a body without a way of its own to lie sinks down. */ double sunk() { return nap(); }
    public Mob(Game g, Kind k, double x, double y, double z) { super(g, k, x, y, z); hx(x); hy(y); hz(z); yaw(rnd.nextDouble() * 6.28); sound(4 + rnd.nextDouble() * 12); cool(.6); switch (k) { case SHEEP, HEN, DEER, BOAR, WOLF, COW, PIG, RABBIT, GATOR, DONKEY, HORSE, CAMEL, BEAR, CAT -> { scale((k == Kind.RABBIT ? 1.1 : .9) + rnd.nextDouble() * .22); int[] c = Wilds.coat(k, g.world.biome(x, z), rnd); if (c != null) { tintA = c[0]; tintB = c[1]; } } case GLOB -> { int[] c = {0x62c060, 0x5a9ad8, 0xc87ad0, 0xe0a040}; tintA = c[rnd.nextInt(4)]; scale(.8 + rnd.nextDouble() * .7); max(hp(kind.hp * scale())); } case GRUK -> { size(1); int r = rnd.nextInt(10); thrower(r > 7); hold(thrower() ? null : new Items.Tool(r < 3 ? Items.Type.AXE : r < 5 ? Items.Type.MACE : r < 7 ? Items.Type.SPEAR : Items.Type.DAGGERS, rnd.nextInt(3), rnd.nextInt(2), 0)); arms(4, .24); } case BONELING -> { int r = rnd.nextInt(6); hold(new Items.Tool(r < 3 ? Items.Type.SWORD : r < 4 ? Items.Type.RAPIER : r < 5 ? Items.Type.SCYTHE : Items.Type.GREATSWORD, 1 + rnd.nextInt(3), 1, 0)); arms(3, .38); } case GOLEM -> { size(1.55); f.tempo = .62; f.weapon.thickness = .28; } case FOLK -> folk(Job.VILLAGER, rnd.nextInt(1000)); default -> { } } if (f != null && k != Kind.FOLK) { f.weapon.damage = k.dmg; f.tempo *= k == Kind.GRUK ? .82 : k == Kind.BONELING ? .86 : 1; f.maxStamina = f.stamina = 1000; } if (!Fiend.is(k)) { scale(scale() * Kin.great(g.cast, k)); m.w(k.w * scale()); m.h(k.h * scale()); }
        if(k.foe() && !Fiend.is(k) && k!=Kind.GLOB) { double v=.81+rnd.nextDouble()*.39; scale(scale() * v); m.w(m.w() * v); m.h(m.h() * v); size(size() * v); }
        if (k == Kind.HORSE) horse = new Horse(this);
    }
    /** Some foes wear pieces of armor, better ones the mightier they are. */
    /** For pictures: shows somebody without their own clothes. */ public void undress() { bared = 7; }
    /** Has everything been taken from this body? */ public boolean stripped() { return Fallen.best(this) < 0; }
    void arms(int cut, double chance) { fit(cut); for (Wear.Slot s : Wear.Slot.values()) { if (s == Wear.Slot.CLOAK || s == Wear.Slot.SHIELD && (tool == null || !tool.weapon.kind.oneHand()) || rnd.nextDouble() > (chance + might() * .2) * (s == Wear.Slot.HEAD || s == Wear.Slot.CHEST ? 1.2 : .7)) continue; worn[s.ordinal()] = Loot.wear(rnd, s, Rarity.roll(rnd, might() * 1.6), .7 + might()); } }
    /** Which kind of lizard folk this is, 0 to 4, or -1 for everybody else. */ public final int lizard() { return (int) Body.whole(rec, 87); } public final int lizard(int v) { Body.whole(rec, 87, v); return v; }
    { lizard(-1); }
    final double bow() { return Body.number(rec, 88); } final double bow(double v) { return Body.number(rec, 88, v); }
    /** One of the lizard folk: always the same for the same seed, as humans are. */
    private void lizard(Job j, int kind, int seed) {
        Random r = new Random(seed * 7919L); r.nextInt(); lizard(kind); person = null; flesh = null; cut = bared = 0; wear = new String[0]; Arrays.fill(worn, null); model(g.cast.get(Lizard.key(kind))); years = j == Job.ECHO ? 90 + r.nextInt(60) : 20 + r.nextInt(60); size(1.2); scale((1 + (r.nextDouble() - .5) * .03)); m.w(.36); m.h(1.92); tintA = tintB = 0xffffff; name = Lizard.name(seed, 0, true, null);
        max(hp(58)); pitch = .66 + r.nextDouble() * .16; nature = NATURES[r.nextInt(NATURES.length)]; hold(null); f.weapon.damage = 7; f.maxStamina = f.stamina = 1000;
    }
    /** What they take up when somebody raises a hand against one of them. */ void rise(Actor by) { if (dead() || slumber() > 0) return; if (tool == null) { hold(new Items.Tool(new Items.Type[]{Items.Type.HAMMER, Items.Type.DAGGERS, Items.Type.SPEAR, Items.Type.AXE, Items.Type.STAFF}[Math.max(0, lizard())], 2, 1, 0)); f.weapon.damage = 6; } stand(); target(by); flee(-1); trust(Math.min(trust(), -1)); feel(Face.Feel.ANGRY, 6); }
    /** Is the ruler with this seed a woman? Known before anybody meets them. */ static boolean lady(Job j, int seed) { Random r = new Random((seed & 0xfffff) * 7919L); r.nextInt(); int y = 36 + r.nextInt(32); r.nextBoolean(); return Person.folk(r, y).female; }
    public void folk(Job j, int seed) {
        trade = j; this.seed = seed;
        int scaly = j.scaly() >= 0 ? j.scaly() : (seed >> 20 & 7) - 1; if (scaly >= 0) { lizard(j, Math.min(4, scaly), seed & 0xfffff); return; } seed &= 0xfffff; lizard(-1);
        Random r = new Random(seed * 7919L); r.nextInt(); years = j == Job.CHILD ? 8 + r.nextInt(6) : j == Job.ELDER ? 62 + r.nextInt(20) : j == Job.GUARD ? 20 + r.nextInt(22) : j == Job.RULER ? 36 + r.nextInt(32) : r.nextInt(5) == 0 ? 60 + r.nextInt(18) : 18 + r.nextInt(42); boolean apron = j == Job.BAKER || j == Job.SMITH || j == Job.INNKEEPER || j == Job.CARPENTER || j == Job.POTTER || j == Job.GUNSMITH || j == Job.CANDLEMAKER || j == Job.MASON; int build = j == Job.CHILD || j == Job.GUARD ? 1 : apron || r.nextBoolean() ? 0 : 1; person = Person.folk(r, years); person.looks(looks); boolean kid = j == Job.CHILD; if (kid) { cut = 2 - build; model(g.cast.get("folk" + (build + r.nextInt(3) * 2 + (person.female ? 0 : 6)))); person.into(pose); fit(-1); } else { /* the same bodies as the hero, dressed for the trade */ cut = 0; person.ears = r.nextInt(3); model(g.cast.get("hero")); looks(person); m.h(1.62); } Planet.State st = town() == null ? null : town().site.state; int[] cl = j.cloth(r, st == null ? 0x2f5fa8 : st.a, st == null ? 0xf0d070 : st.b); tintA = cl[0]; tintB = cl[1]; name = NAMES[r.nextInt(NAMES.length)];
        ArrayList<String> w = new ArrayList<>(); if (!j.hat.isEmpty()) w.add(j.hat); else if (j != Job.CHILD && r.nextInt(4) == 0) w.add(new String[]{"straw", "cap", "hood"}[r.nextInt(3)]); if (r.nextInt(4) == 0) w.add("scarf"); Arrays.fill(worn, null); if (j == Job.GUARD) { for (Wear.Slot s : new Wear.Slot[]{Wear.Slot.HEAD, Wear.Slot.CHEST, Wear.Slot.LEGS, Wear.Slot.FEET}) { Wear a = new Wear(s, 5, r.nextInt(3) == 0 ? Rarity.RARE : Rarity.UNCOMMON, Wear.Boon.NONE); worn[s.ordinal()] = a; } max(hp(46)); int arm = r.nextInt(4); hold(new Items.Tool(arm == 0 ? Items.Type.SWORD : arm == 1 ? Items.Type.HALBERD : arm == 2 ? Items.Type.MACE : Items.Type.SPEAR, 3, 1, 0)); if (f.weapon.kind.oneHand()) worn[Wear.Slot.SHIELD.ordinal()] = new Wear(Wear.Slot.SHIELD, 5, Rarity.UNCOMMON, Wear.Boon.NONE); } if (!kid && j != Job.GUARD) dressed(j, r, person); wear = w.toArray(new String[0]); if (!kid) { scale(person.scale() * (years < 20 ? .955 : years > 62 ? .965 : 1)); size(1); } else scale((years < 15 ? .64 + (years - 8) * .025 : years < 20 ? .90 : .95) + r.nextDouble() * (years < 15 ? .04 : .11)); if (kid) size(.82); pitch = .78 + r.nextDouble() * .5 + (years < 15 ? .45 : years < 20 ? .12 : 0) - (person.beard > 0 ? .10 : 0); nature = j == Job.CHILD ? Face.Feel.JOY : NATURES[r.nextInt(NATURES.length)]; if (j != Job.GUARD) f.weapon.damage = 2; else f.maxStamina = f.stamina = 1000;
    }
    /** Clothes that fit somebody's trade and purse. They are real: whoever falls leaves them behind. */
    private void dressed(Job j, Random r, Person p) {
        boolean rough = j == Job.SMITH || j == Job.GUNSMITH || j == Job.MINER || j == Job.HUNTER || j == Job.MASON, rich = j == Job.ELDER || j == Job.RULER || j == Job.MERCHANT || j == Job.JEWELLER || j == Job.ENCHANTER, fine = rich || j == Job.SCRIBE || j == Job.BARD || j == Job.STARGAZER || j == Job.TAILOR || r.nextInt(4) == 0;
        int cloth = r.nextBoolean() ? 1 : 0; Wear a = new Wear(Wear.Slot.CHEST, rough && r.nextInt(3) > 0 ? 2 : cloth, j == Job.RULER ? Rarity.VERY_RARE : rich ? Rarity.RARE : fine ? Rarity.UNCOMMON : Rarity.COMMON, Wear.Boon.NONE), b = new Wear(Wear.Slot.LEGS, cloth, fine ? Rarity.UNCOMMON : Rarity.COMMON, Wear.Boon.NONE), c = new Wear(Wear.Slot.FEET, 2, fine ? Rarity.UNCOMMON : Rarity.COMMON, Wear.Boon.NONE); a.dye = tintA; b.dye = new int[]{0x7a6248, 0x5a4a3c, 0x4a4f5a, 0x6a5a48, 0x545a44, 0x8a7a62}[r.nextInt(6)]; worn[Wear.Slot.CHEST.ordinal()] = a; worn[Wear.Slot.LEGS.ordinal()] = b; worn[Wear.Slot.FEET.ordinal()] = c;
        if (j == Job.ELDER || j == Job.RULER || j == Job.STARGAZER || road != null && r.nextInt(3) > 0) { Wear k = new Wear(Wear.Slot.CLOAK, cloth, rich ? Rarity.UNCOMMON : Rarity.COMMON, Wear.Boon.NONE); k.dye = tintB; worn[Wear.Slot.CLOAK.ordinal()] = k; }
    }
    private static final Face.Feel[] NATURES = {Face.Feel.CALM, Face.Feel.CALM, Face.Feel.GLAD, Face.Feel.GLAD, Face.Feel.CURIOUS, Face.Feel.PROUD, Face.Feel.FOND, Face.Feel.THINK, Face.Feel.WORRY}; /** How this person usually feels. */ Face.Feel nature = Face.Feel.CALM; public int years = 30; private double pitch = 1; double amazed; Actor mourned; private int topic; /** Lines said in this conversation. */ int step; boolean teller; final double turnT() { return Body.number(rec, 89); } final double turnT(double v) { return Body.number(rec, 89, v); }
    /** How high this person speaks. */ double tone() { return pitch; }
    /** Makes a sound with this person's own voice. */ void cry(String s, double loud) { String k = switch (s) { case "hello", "day" -> "hello"; case "morning", "evening", "grumble", "bye", "thanks" -> s; case "shout" -> job() == Job.GUARD ? "fear" : null; case "sob" -> "sorrow"; default -> null; }; if (k != null && kind == Kind.FOLK && g.voices.person(this, k, loud)) return; if (dist(g.player.a) < 26) g.sound.at(person == null && lizard() < 0 ? s : s + sex(), m.x(), m.y() + 1.2, m.z(), loud, pitch); }
    /** Says something in words if this person's voice has them, and makes the old sound otherwise (which may be null). */ void tell(String words, String old, double loud) { if (!g.voices.person(this, words, loud) && old != null) cry(old, loud); }
    /** Keep an answer stable until the next conversation. */ int visits, written; String response;
    /** A word of welcome that fits the hour. */ void greet(double loud) { if (g.voices.of(this) != null) { boolean early = g.time > .2 && g.time < .42, late = g.time > .72 || g.time < .2; int r = rnd.nextInt(5); cry(early && r < 2 ? "morning" : late && r < 2 ? "evening" : "hello", loud); if (r == 4 && (late || g.player.a.hp() < g.player.a.max() * .5)) tell("warn", null, loud); return; } boolean timed = person != null && person.female && rnd.nextInt(5) < 2; cry(!timed ? "hello" : g.time < .23 || g.time > .72 ? "evening" : g.time < .5 ? "morning" : "day", loud); } boolean chatting() { return chat() > 0; }

    public void provoked(Actor by) { if (by == null) return; if (horse != null) { target(null); slumber(0); if (!horse.busy) bolt(by.x(),by.z(),false); return; } if (tame != null) { last(by); if (by instanceof Mob o && o.fair()) target(by); return; } if (slumber() > 0) { slumber(0); fedBy(0); } calmed(0); last(by); if (life != null && life.place != null) { g.places.wrath(this, by); return; } if (road != null) g.road.hurt(this, by); if (road != null && road.part.crook()) return; if (kind == Kind.FOLK) { g.watch.violence(by); if (by == g.player.a && town() != null) g.renown(town().site, -1); } if (kind.proud() || foe()) { target(by); warned(0); for (Mob o : g.mobs) if (o != this && o.kind == kind && foe() && o.foe() && o.target() == null && o.dist(this) < 14) o.target(by); } else { bolt(by.m.x(), by.m.z(), prey()); flee(6); if (kind == Kind.FOLK) { act(dist(by) < 4 ? Gesture.RECOIL : Gesture.GASP); if (job() != Job.GUARD) tell(hp() < max() * .5 && rnd.nextBoolean() ? "help" : "fear", null, 1); feel(Face.Feel.FEAR, 4); trust(trust() - 1); for (Mob o : g.mobs) if (o.life != null && o.job() == Job.GUARD && !o.dead() && o.dist(this) < 24) { o.target(by); o.trust(Math.min(o.trust(), -1)); } if (job() == Job.GUARD) { target(by); flee(0); } } } }
    boolean sees(Actor o, double r) { int k = g.minds.sees(this, o, r); if (k >= 0) return k == 1; double d = dist(o); if (d > r || o.dead()) return false; if (d < 4) return true; double[] a = {m.x(), m.y() + m.h() * .85, m.z()}, b = o.mid(); double dx = b[0] - a[0], dy = b[1] - a[1], dz = b[2] - a[2], l = Math.sqrt(dx * dx + dy * dy + dz * dz); for (double t = .6; t < l - .4; t += .6) if (g.world.solidAt(a[0] + dx / l * t, a[1] + dy / l * t, a[2] + dz / l * t)) return false; return true; }

    /** Is fighting the hero, a companion or the people of a town right now. */ boolean engaged() { return fair() && !civil() && (target() == g.player.a || foe() && (target() != null && !(target() instanceof Mob o && o.foe()) || last() == g.player.a)); }
    /** Fair game for the hero's helpers: whoever attacks the hero, and every foe that has not made peace. */
    boolean fair() { return !dead() && slumber() <= 0 && tame == null && (target() == g.player.a || foe() && !routed() && (last() != null || target() != null || !(den != null && g.delve.peaceful(den) || fed() > 0 || lured() > 0))); }

    // ------------------------------------------------------------ hunger, fear and company
    /** Seconds until a wolf is hungry again. A fed wolf leaves everybody alone who leaves it alone. */ public final double fed() { return Body.number(rec, 90); } public final double fed(double v) { return Body.number(rec, 90, v); }
    /** Smells food right now. */ private double lured() { return Body.number(rec, 91); } private double lured(double v) { return Body.number(rec, 91, v); }
    boolean prey() { return kind.prey(); }
    /** Seconds a bear has been telling somebody to leave; 0 when it has not. */ private double warned() { return Body.number(rec, 92); } private double warned(double v) { return Body.number(rec, 92, v); }
    /** The hero looks this way. */ private boolean watched() { return Body.is(rec, 93); } private boolean watched(boolean v) { return Body.is(rec, 93, v); }
    /** Runs from a place and takes the herd along. */
    void bolt(double x, double z, boolean lead) { flee(4 + rnd.nextDouble() * 2); tx(m.x() * 2 - x + rnd.nextGaussian()); tz(m.z() * 2 - z + rnd.nextGaussian()); if (lead) for (Mob o : g.mobs) if (o != this && o.kind == kind && !o.dead() && o.flee() < 0 && o.dist(this) < 14) o.bolt(x, z, false); }
    /** What animals think of a few times a second. */
    private void nature(Actor p) { if (prey()) graze(p); else hunt(p); }
    /** Animals that eat grass look out for hunters and for people in a hurry. */
    private void graze(Actor p) {
        if (flee() > 0 || target() != null) return;
        for (Mob o : g.mobs) {
            if (!o.kind.hunter() || o.dead() || !(o.target() == this && dist(o) < 15 || dist(o) < 7 && o.fed() <= 0)) continue;
            if (kind == Kind.DONKEY && o.kind == Kind.WOLF) { target(o); return; } /* a donkey keeps wolves off the flock */
            bolt(o.m.x(), o.m.z(), true); return;
        }
        if (!g.player.crouch && dist(p) < Wilds.wary(kind, Math.hypot(p.m.vx(), p.m.vz()))) { bolt(p.m.x(), p.m.z(), true); return; }
        if (kind == Kind.PIG && q.graze > .5 && dist(p) < 26 && rnd.nextInt(420) == 0) truffle();
    }
    void truffle() { g.drop(new Items.Stack(Items.SHROOM, 1), m.x() + Math.sin(yaw()) * .7, m.y() + .2, m.z() + Math.cos(yaw()) * .7, 0, 2, 0); g.sound.at("pig", m.x(), m.y() + .5, m.z(), .8, 1.15); }
    /** Does it eat this? Bears take almost everything. */
    private boolean tasty(int id) { return (smells(id) & (kind == Kind.BEAR ? 3 : 1)) != 0; } /** 1 for all hunters, 2 for bears. */ static int smells(int id) { return Meat.raw(id) || Meat.roasted(id) ? 1 : id == Items.FISH || id == Items.GRILLED_FISH || id == Items.HONEY || id == Items.BERRIES ? 2 : 0; }
    /** Predators look for food that lies around first, then for prey of their size. */
    private void hunt(Actor p) {
        if (routed() || march != null) return;
        if (fed() > 0) { if (last() == null) target(null); return; }
        if (cat()) { double dx = m.x() - p.m.x(), dz = m.z() - p.m.z(), d = Math.hypot(dx, dz) + 1e-6; watched((dx * StrictMath.sin(g.player.yaw) - dz * StrictMath.cos(g.player.yaw)) / d > .72); if (hp() < max() * .3 && last() != null) { target(null); last(null); fed(60); bolt(p.m.x(), p.m.z(), false); flee(8); return; } }
        if (last() != null) return;
        Game.Drop meal = null; double best = 14;
        for (Game.Drop d : g.drops) if (tasty(d.s.id)) { double q = Math.hypot(d.x() - m.x(), d.z() - m.z()) + Math.abs(d.y() - m.y()) * 2; if (q < best) { best = q; meal = d; } }
        if (meal != null) { goal(best); pause(0); tx(meal.x()); tz(meal.z()); if (best < 1.2 + m.w()) { if (--meal.s.n <= 0) g.drops.remove(meal); eat(); } else lured(.7); target(null); warned(0); return; }
        if (target() != null) return;
        Mob o = null; best = kind == Kind.GATOR ? 7 : kind == Kind.BEAR ? 9 : 26;
        for (Mob q : g.mobs) if (q.prey() && !q.dead() && (kind != Kind.WOLF || !q.kind.large()) && dist(q) < best && sees(q, 26)) { best = dist(q); o = q; }
        if (o != null) target(o);
    }
    /** Eats, and is content for some minutes. */ void eat() { fed(260); target(null); last(null); if (dist(g.player.a) < 24) g.sound.at("eat", m.x(), m.y() + .5, m.z(), .8, .7); }
    /** Herds stay together. */
    private void company() { double x = 0, z = 0; int n = 0; for (Mob o : g.mobs) if (o != this && o.kind == kind && !o.dead() && o.dist(this) < 26) { x += o.m.x(); z += o.m.z(); n++; } if (n == 0) return; x /= n; z /= n; double d = Math.hypot(x - m.x(), z - m.z()); if (d > 5.5) { tx(x + rnd.nextGaussian() * 2); tz(z + rnd.nextGaussian() * 2); goal(d); } }

    /** One moment of life: a decision a few times a second, then where to go, then the step itself. */
    public void update(double dt) {
        if (dead()) return;
        double run = tick(dt); doze(dt);
        if (horse != null) {
            target(null);
            if (horse.busy) return;
            if (slumber() <= 0 && think() < 0) {
                for (Mob o : g.mobs) if (o != this && !o.dead() && o.horse == null &&
                    (o.target() == this || o.foe() && !Tame.own(o) || o.f != null && o.f.attack != null) && dist(o) < 7) {
                    bolt(o.x(),o.z(),false); break;
                }
            }
            if (tame != null && slumber() <= 0) {
                think(think() < 0 ? .32 : think());
                tame.stay = true;
                if (hurtBy() > 5) { hp(Math.min(max(), hp() + max() * .006 * dt)); last(null); }
                if (flee() > 0) {
                    double[] v = intent(dt,run);
                    go(dt,v[0],v[1],v[2]);
                } else {
                    double r = Math.hypot(hx()-x(),hz()-z()), k = r > .55 ? Math.min(2,kind.walk/r) : 0;
                    pause(1);
                    go(dt,(hx()-x())*k,(hz()-z())*k,Double.NaN);
                }
                return;
            }
        }
        if (think() < 0) { think(.25 + rnd.nextDouble() * .2); if (slumber() > 0) target(null); else if (tame != null) tame.mind(); else if (!Tame.tempted(this)) mind(); }
        double[] v = slumber() > 0 ? new double[]{0, 0, Double.NaN} : tame != null && stun() <= 0 ? tame.intent(dt, run) : stun() <= 0 ? intent(dt, run) : new double[]{0, 0, Double.NaN};
        go(dt, v[0], v[1], v[2]); treads();
    }
    /** Lets time pass for everything that waits, and gives a sound now and then. Returns how fast they can run. */
    private double tick(double dt) {
        fed(fed() - dt); lured(lured() - dt); scared(scared() - dt); think(think() - dt); pause(pause() - dt); cool(cool() - dt); flee(flee() - dt); stun(stun() - dt); power(power() - dt); feat(feat() - dt); haste(haste() - dt); jumpCd(jumpCd() - dt); marked(marked() - dt); calmed(calmed() + dt); if (f != null) f.guard = false;
        sound(sound() - dt); if (sound() < 0) { sound(7 + rnd.nextDouble() * 16); if (dist(g.player.a) < 40 && kind != Kind.FOLK) g.sound.at(voice(false), m.x(), m.y() + m.h() * .8, m.z(), .6, .9 + rnd.nextDouble() * .25); }
        return (horse == null ? kind.run : horse.speed) * (haste() > 0 ? 1.22 : 1) * (frozen() > 0 ? .5 : 1) * (webbed() > 0 ? .4 : 1);
    }
    /** Those who fight side by side, whatever else happens. */
    static int side(Kind k) { return switch (k) { case GRUK, OGRE, GUTTER -> 1; case BONELING, WRAITH, HOUND, TOLLKEEPER, LICH, BARROW, SEXTON, WAX, SALT -> 2; case GOLEM, GARGOYLE -> 3; case SKITTER, QUEEN -> 4; default -> 10 + k.ordinal(); }; }
    /** Monsters of different peoples cannot stand each other: raiders and undead, golems and hives. Those who hold the same dungeon, building or raid keep the peace, and nobody picks a fight with a dragon. */
    boolean rivals(Mob o) { return o != this && foe() && o.foe() && !(Tame.own(this)) && !(Tame.own(o)) && side(kind) != side(o.kind) && (den == null || den != o.den) && (place == null || place != o.place) && !(march != null && o.march != null) && !g.watch.together(this, o); }
    private Mob rival(double r) { if (rooted() || march != null || kind == Kind.MIMIC || kind.hunter() && (kind == Kind.GATOR || fed() > 0)) return null; Mob best = null; for (Mob o : g.mobs) { if (o.dead() || o.kind == Kind.DRAGON || o.kind == Kind.MIMIC || !rivals(o) || o instanceof Fiend z && (z.stone || z.asleep)) continue; double d = dist(o); if (d < r && sees(o, r)) { r = d; best = o; } } return best; }
    /** Whom to attack and whom to run from. */
    void mind() {
        if (g.minds.mind(this)) return; /* mind.rs does the same: change both */ Actor p = g.player.a; if (kind.beast()) nature(p);
        /* whoever holds a place does not leave it for a quarrel with the wildlife */ if (place != null && target() instanceof Mob && target() != last() && Math.hypot(m.x() - hx(), m.z() - hz()) > 20) target(null);
        if (routed() || scared() > 0 || kind == Kind.GUTTER && flee() > 0 || den != null && last() == null && g.delve.peaceful(den) || (fed() > 0 || lured() > 0) && last() == null) target(null);
        else if (road != null && road.leaving) target(null);
        else if (foe() && !g.peaceful) {
            if (target() != null) { if (target().dead() || dist(target()) > Wilds.chase(kind)) { target(null); if (kind == Kind.GATOR || kind == Kind.BEAR) last(null); } }
            else if (kind == Kind.BEAR && last() == null) warn(p);
            else {
                double r = Wilds.reach(kind); if (g.player.crouch) r *= .5; r *= g.player.perks.less(Perk.Bonus.QUIET) * g.player.hush();
                if (!g.player.perks.hidden() && sees(p, r)) { target(p); g.noticed(this); }
                else for (Mob o : g.mobs) if (o.civil() && !o.dead() && dist(o) < 14 && sees(o, 14)) { target(o); break; }
                Mob enemy = place != null && Math.hypot(m.x() - hx(), m.z() - hz()) > 16 ? null : rival(target() == null ? place != null ? 11 : 17 : dist(target()) * .6); if (enemy != null) target(enemy);
                if (target() != null) for (Mob o : g.mobs) if (o != this && o.kind == kind && o.foe() && o.target() == null && dist(o) < 10) o.target(target());
            }
        }
        if (life != null && life.place != null && target() != null) { if (target().dead() || dist(target()) > 44 || target() == p && !g.places.angry(life.place)) { target(null); hold(null); } }
        else if (kind == Kind.FOLK && job() == Job.GUARD) {
            if (target() == null && !p.dead() && town() != null && g.renown(town().site) <= Game.OUTLAW && sees(p, 14)) { target(p); cry("shout", 1); }
            if (target() == null) { for (Mob o : g.mobs) if (!o.dead() && o.foe() && o.dist(this) < 20 && sees(o, 20)) { target(o); cry("shout", 1); break; } } else if (target().dead() || dist(target()) > 26) target(null);
        } else if (lizard() >= 0 && civil() && target() != null) { if (target().dead() || dist(target()) > 44) { target(null); hold(null); }
        } else if (civil() && flee() < 0) {
            for (Mob o : g.mobs) if (!o.dead() && o.foe() && o.dist(this) < 11) { /* the lizard folk do not run from monsters */ if (lizard() >= 0) { rises(o); break; } flee(3); tx(m.x() * 2 - o.m.x()); tz(m.z() * 2 - o.m.z()); frightened(); break; }
        }
        if (kind == Kind.DEER && flee() < 0 && !g.player.crouch && dist(p) < 9 && Math.hypot(p.m.vx(), p.m.vz()) > 2) { flee(4); tx(m.x() * 2 - p.m.x()); tz(m.z() * 2 - p.m.z()); }
        if (kind.proud() && target() != null && (target().dead() || dist(target()) > 24)) target(null);
        if (g.peaceful && foe()) target(null);
    }
    /** Takes up arms against a monster, which changes nothing between this one and the hero. */ void rises(Actor o) { var t = trust(); rise(o); trust(t); cry("shout", 1); }
    void frightened() { if (!face.feels(Face.Feel.FEAR)) { act(Gesture.RECOIL); tell(hp() < max() * .5 && rnd.nextBoolean() ? "help" : "fear", "gasp", .9); } feel(Face.Feel.FEAR, 3); }
    /** A bear does not start a fight. It stands up and roars at whoever comes close, and only then loses its temper. */
    private void warn(Actor p) {
        double d = dist(p); boolean near = !g.peaceful && !p.dead() && !g.player.perks.hidden() && d < (g.player.crouch ? 6 : 12) && sees(p, 12);
        if (!near) { warned(Math.max(0, warned() - .1)); return; }
        if (warned() == 0) { q.kind = 2; q.attack = 0; bit(true); warns(); }
        warned(warned() + .35); pause(Math.max(pause(), 1)); q.look = Math.max(-1, Math.min(1, wrap(yawTo(p.m.x(), p.m.z()) - yaw())));
        if (d < 4.5 || warned() > 5) { target(p); warned(0); g.noticed(this); }
    }
    void warns() { g.sound.at("bear", m.x(), m.y() + 1.2, m.z(), 1, .85); g.shake(.12); if (g.done.add("bear")) g.toast("The bear is warning you. Walk away, or drop it something to eat"); }
    /** Where to go now: a speed along x and z, and where to look (NaN for straight ahead). */
    double[] intent(double dt, double run) {
        if (horse != null) target(null);
        if (target() != null) return fight(dt, run);
        if (flee() > 0) return roam(dt, run);
        return life != null ? life.step(dt) : kind == Kind.FOLK && (chatting() || g.talking == this) ? visit(dt) : road != null ? g.road.step(this, dt, run) : roam(dt, run);
    }
    /** Runs away, marches or wanders about. */
    private double[] roam(double dt, double run) {
        double[] r = g.minds.roam(this, dt, run); if (r != null) return r; // mind.rs does the same: change both
        if (flee() > 0) {
            if (Math.hypot(tx() - m.x(), tz() - m.z()) < 1.5) { tx(m.x() + StrictMath.sin(yaw()) * 9); tz(m.z() + StrictMath.cos(yaw()) * 9); } double a = Math.atan2(tx() - m.x(), tz() - m.z()) + (kind == Kind.RABBIT ? StrictMath.sin(age() * 5 + hx()) * .95 : StrictMath.sin(age() * 1.3 + hx()) * .5); if (stuck() > .5) { tx(m.x() + rnd.nextGaussian() * 9); tz(m.z() + rnd.nextGaussian() * 9); stuck(0); }
            return new double[]{StrictMath.sin(a) * run, StrictMath.cos(a) * run, Double.NaN};
        }
        return march != null ? march() : wander(dt);
    }
    /** How far to turn from the wanted way to get past something in it, and for how long that still holds. */
    private double bend() { return Body.number(rec, 94); } private double bend(double v) { return Body.number(rec, 94, v); }
    private double bendT() { return Body.number(rec, 95); } private double bendT(double v) { return Body.number(rec, 95, v); }
    /** Do they already know their way, along a route they looked up? */
    boolean guided() { return life != null && target() == null && flee() <= 0; }
    /** Is there a wall that way, too high to hop over? */
    private boolean shut(double dx, double dz) {
        for (double far = m.w() + .5; far < m.w() + 1.4; far += .7) for (int s = -1; s <= 1; s++) {
            double x = m.x() + dx * far - dz * s * m.w() * .7, z = m.z() + dz * far + dx * s * m.w() * .7;
            if (g.world.solidAt(x, m.y() + 1.3, z) || s == 0 && swim.feared(x, z)) return true;
        }
        return false;
    }
    /** Turns away from walls: the smallest turn that leads somewhere, to the same side as before when it can. */
    private double detour(double dt, double wx, double wz, double sp) {
        bendT(bendT() - dt); if (bendT() > 0) return bend();
        if (target() != null && dist(target()) < 1.6 || !shut(wx / sp, wz / sp)) { bendT(bend() == 0 ? .12 : .35); bend(0); return 0; }
        for (int i = 1; i < 6; i++) for (int k = 0; k < 2; k++) {
            double a = i * .5 * side() * (k == 0 ? 1 : -1), c = StrictMath.cos(a), s = StrictMath.sin(a), dx = (wx * c - wz * s) / sp, dz = (wx * s + wz * c) / sp;
            if (shut(dx, dz)) continue;
            if (k == 1) side(-side());
            bendT(.5); bend(a); return a;
        }
        bendT(.3); bend(0); return 0;
    }
    public boolean running() { return flee() > 0; } /** In the water, see Swim. */ final Swim swim = new Swim(this); /** Is on the way to the far shore. */ final boolean crossing() { return Body.is(rec, 96); } final boolean crossing(boolean v) { return Body.is(rec, 96, v); }
    /** Walks, hops or climbs that way, keeping out of trouble: walls, water, long drops, each other. */
    void go(double dt, double wx, double wz, double face) {
        if (g.minds.go(this, dt, wx, wz, face)) return; // life.rs does the same: change both
        if (swim.step(dt, wx, wz, face)) { stuck(0); return; }
        double sp = Math.hypot(wx, wz); if (sp > .1 && m.ground() && !guided()) { double a = detour(dt, wx, wz, sp); if (a != 0) { double c = StrictMath.cos(a), s = StrictMath.sin(a), x = wx * c - wz * s; wz = wx * s + wz * c; wx = x; } } if (sp > .1 && m.ground()) { double ax = m.x() + wx / sp * (.7 + m.w()), az = m.z() + wz / sp * (.7 + m.w()); int md = g.space.medium(ax, m.y() - .3, az); boolean drop = !g.world.solidAt(ax, m.y() + .35, az) && !g.world.solidAt(ax, m.y() - .1, az) && !g.world.solidAt(ax, m.y() - .6, az) && !g.world.solidAt(ax, m.y() - 1.6, az) && !g.world.solidAt(ax, m.y() - 2.6, az) && !g.world.solidAt(ax, m.y() - 3.4, az); boolean pool = md == 1 || drop && swim.depth(ax, az) > 0, brave = target() != null || flee() >= 0 || crossing() || kind == Kind.GATOR || Tame.own(this); if (md == 2 || pool && (swim.feared(ax, az) || !brave && m.wet() < .2) || !pool && drop && (target() == null || rnd.nextInt(3) > 0)) { goal(Double.NaN); crossing(false); wx = wz = 0; pause(.6); } } for (Mob o : g.mobs) if (o != this && !o.dead()) { double dx = m.x() - o.m.x(), dz = m.z() - o.m.z(), r = m.w() + o.m.w() + .12, d = dx * dx + dz * dz; if (d < r * r && d > 1e-6 && Math.abs(m.y() - o.m.y()) < 1.4) { d = Math.sqrt(d); m.vx(m.vx() + dx / d * (r - d) * 9 * dt * 8); m.vz(m.vz() + dz / d * (r - d) * 9 * dt * 8); } }
        if (kind == Kind.GLOB || kind == Kind.MIMIC) { hopping(dt, wx, wz, sp); } else { double drive = f == null ? 0 : f.drive() * size() * .8; if (drive > 0) { wx = StrictMath.sin(yaw()) * drive; wz = StrictMath.cos(yaw()) * drive; } else if (f != null && f.attack != null) { wx *= .25; wz *= .25; } if (stun() > 0) { wx = wz = 0; } steer(wx, wz, m.ground() ? 8 : 1.2, dt); if (sp > .15 || !Double.isNaN(face)) turnTo(Double.isNaN(face) ? Math.atan2(wx, wz) : face, dt * (f != null && f.attack != null ? 2.2 : kind == Kind.GOLEM || kind == Kind.DRAGON ? 2.4 : kind == Kind.OGRE || kind == Kind.QUEEN ? 3.4 : 7)); }
        if (sp > .5 && kind != Kind.GLOB && kind != Kind.MIMIC) { double mv = Math.hypot(m.x() - lastX(), m.z() - lastZ()); stuck(mv < sp * dt * .3 ? stuck() + dt : Math.max(0, stuck() - dt * 2)); if (m.wall() && m.ground() && jumpCd() < 0 && stuck() > .12 && kind != Kind.GOLEM && kind != Kind.DRAGON) { m.vy(horse == null ? 7.6 : horse.jump); /* over one block, also when frames are long */ m.ground(false); jumpCd(.8); } if (stuck() > 1.6) { goal(Double.NaN); stuck(0); side(-side()); } } lastX(m.x()); lastZ(m.z()); if (q != null) { q.turn = 0; q.alert += ((target() != null ? 1 : 0) - q.alert) * Math.min(1, dt * 4); q.graze += ((pause() > .4 && target() == null && flee() < 0 && prey() && StrictMath.sin(age() * .37 + hz()) > -.2 ? 1 : 0) - q.graze) * Math.min(1, dt * 2.4); if (target() != null) { double a = wrap(yawTo(target().m.x(), target().m.z()) - yaw()); q.look += (Math.max(-1, Math.min(1, a)) - q.look) * Math.min(1, dt * 6); } else q.look *= 1 - Math.min(1, dt * 2); }
        physics(dt, 22);
    }
    /** Somebody without a home or a trade still talks and looks at people. */ private double[] visit(double dt) { double[] still = {0, 0, Double.NaN}; if (g.talking == this) { still[2] = yawTo(g.player.a.m.x(), g.player.a.m.z()); return still; } return chatter(dt, still); }
    private double[] march() { double dx = march[0] - m.x(), dz = march[1] - m.z(), d = Math.hypot(dx, dz); if (d < 1.4) return new double[]{0, 0, Double.NaN}; double s = routed() ? kind.run : d > 9 ? kind.run * .72 : kind.walk * 1.5; return new double[]{dx / d * s, dz / d * s, Double.NaN}; }
    private double[] wander(double dt) { if (rooted() || pause() > 0) return new double[]{0, 0, Double.NaN}; if (Double.isNaN(goal())) { double a = rnd.nextDouble() * 6.283, r = 3 + rnd.nextDouble() * 9; tx(m.x() + StrictMath.sin(a) * r); tz(m.z() + StrictMath.cos(a) * r); if (Math.hypot(tx() - hx(), tz() - hz()) > (den != null ? 5 : place != null ? 11 : kind == Kind.GATOR ? 9 : 40)) { tx(hx()); tz(hz()); } goal(r); crossing(false); if (den == null && kind != Kind.GATOR && kind != Kind.WRAITH && rnd.nextInt(4) == 0 && swim.able()) { double[] far = swim.across(StrictMath.sin(a), StrictMath.cos(a), 30); if (far != null) { tx(far[0]); tz(far[1]); crossing(true); } } if (!crossing() && (prey() || kind == Kind.WOLF && den == null)) company(); } double d = Math.hypot(tx() - m.x(), tz() - m.z()); if (d < .8) { goal(Double.NaN); crossing(false); pause((2 + rnd.nextDouble() * 7) * (kind == Kind.GATOR ? 3 : 1)); return new double[]{0, 0, Double.NaN}; } double s = kind.walk; return new double[]{(tx() - m.x()) / d * s, (tz() - m.z()) / d * s, Double.NaN}; }
    /** A conversation with the mate: taking turns, laughing, parting. */
    double[] chatter(double dt, double[] still) {
        if (mate() == null || mate().dead()) { chat(0); mate(null); return still; } chat(chat() - dt); still[2] = yawTo(mate().m.x(), mate().m.z()); turnT(turnT() - dt); if (f.act() == null && turnT() < 0) { boolean end = chat() < 2.6; turnT(end ? 9 : .5 + rnd.nextDouble() * 1.1); boolean says = teller; if (!Moods.chat(this, says, topic, end) && rnd.nextInt(3) == 0) teller = !teller; } if (chat() <= 0) mate(null); return still;
    }
    /** Starts a conversation about one of Moods.KINDS topics. */ public void meet(Mob o, int about) { mate(o); chat(6 + rnd.nextDouble() * 8); o.mate(this); o.chat(chat()); topic = o.topic = about; teller = true; o.teller = false; step = o.step = 0; turnT(0); o.turnT(.5); }
    /** Greets the hero in this person's own way. */
    void hello() { act(trust() < 0 ? Gesture.SHAKE : nature == Face.Feel.FOND ? Gesture.SHY : nature == Face.Feel.PROUD ? Gesture.NOD : new Gesture[]{Gesture.WAVE, Gesture.GREET, Gesture.BOW}[rnd.nextInt(3)]); if (trust() < 0) feel(Face.Feel.ANGRY, 2.5); else greet(.7); }
    /** Approach, circle at the edge of reach, strike, step back. */
    double[] fight(double dt, double run) {
        Actor o = target(); if (o == null) return new double[]{0, 0, Double.NaN}; double dx = o.m.x() - m.x(), dz = o.m.z() - m.z(), d = Math.hypot(dx, dz) + 1e-6, ux = dx / d, uz = dz / d, face = Math.atan2(dx, dz); double[] r = {0, 0, face}; double gap = d - o.m.w() - m.w(); if (role() == Dungeon.BOSS && !furious() && hp() < max() * .45) { furious(true); if (f != null) f.tempo *= 1.22; g.hud.word(name + " is furious"); g.sound.at(voice(false), m.x(), m.y() + m.h(), m.z(), 1, .6); for (int i = 0; i < 24; i++) g.fx.add(Fx.SPARK, m.x() + rnd.nextGaussian() * .5, m.y() + rnd.nextDouble() * m.h(), m.z() + rnd.nextGaussian() * .5, 0, 2, 0, .12, .8, 0xffff5040, 5, -1, 1); } if (conjure(o, d, dt)) return r; if (role() == Dungeon.SORCERER) { double sp = d < 6 ? -run * .7 : d > 13 ? run * .8 : 0, st = d < 15 ? kind.walk * .8 * side() : 0; if (rnd.nextDouble() < dt * .4) side(-side()); r[0] = ux * sp + uz * st; r[1] = uz * sp - ux * st; if (d > 2.6) return r; } if (f != null && q == null && kind != Kind.GLOB) { f.ready = 2; f.stamina = 1000; } double[] w = g.minds.duel(this, dt, run); return w != null ? w : duel(r, o, dt, run, d, ux, uz, face, gap);
    }
    /** How far the weapon reaches. */ double reach() { return (f.weapon.kind == Weapon.Kind.FISTS ? .75 : f.weapon.kind.to * .92 + .35) * size(); }
    /** In the middle of a blow of its own. */ boolean busy() { return f.act() != null && (f.playing("rake") || f.playing("butt") || f.playing("lunge") || f.playing("stamp") || f.playing("buffet") || f.playing("whip") || f.playing("roar")); }
    void throwing() { f.play("throw", THROW, Motion.UPPER, 1); }
    void throwsAt(Actor o, double d, double ux, double uz) { double[] h = hand(0, model.scale * scale()); double vy = (o.m.y() + 1 - h[1]) / (d / 15) + 9.8 * d / 30; g.rock(this, h[0], h[1], h[2], ux * 15 + rnd.nextGaussian() * .5, vy, uz * 15 + rnd.nextGaussian() * .5); }
    /** What everybody does in a fight. mind.rs does the same: change both. */
    private double[] duel(double[] r, Actor o, double dt, double run, double d, double ux, double uz, double face, double gap) {
        if (kind == Kind.GLOB) { r[0] = ux * run; r[1] = uz * run; if (gap < .35 && Math.abs(o.m.y() - m.y()) < 1.2 && cool() < 0) { cool(1.1); bump(o, ux, uz, 5); } return r; }
        if (q != null) return maul(r, o, run, ux, uz, face, gap);
        double reach = reach(); if (thrower()) { if (d < 5) { r[0] = -ux * run * .7; r[1] = -uz * run * .7; } else if (d > 14) { r[0] = ux * run; r[1] = uz * run; } else if (cool() < 0 && sees(o, 20)) { cool(2.4 + rnd.nextDouble()); throwing(); throwT(.30); } if (throwT() > 0) { throwT(throwT() - dt); if (throwT() <= 0) throwsAt(o, d, ux, uz); } return r; }
        if (f.attack != null) { if (f.time > f.attack.cancel && combo() > 0 && gap < reach * 1.25) { combo(combo() - 1); f.press(1); } return r; } if (busy()) { r[0] = r[1] = 0; return r; } if (cool() < .3 && Wild.feat(this, o, gap, ux, uz)) return r; if (cool() < 0 && gap < reach) { combo(rnd.nextInt(kind == Kind.GOLEM ? 2 : 3)); f.press(rnd.nextInt(5) == 0 ? 2 : 1); cool((kind == Kind.GOLEM ? 1.5 : 1.0) + rnd.nextDouble() * 1.5 + combo() * .5); g.sound.at(voice(false), m.x(), m.y() + m.h() * .8, m.z(), .8, 1.05); return r; }
        if (o.f != null && o.f.attack != null && d < 3.4 && kind == Kind.BONELING && StrictMath.sin(age() * 1.7 + hx()) > .1 && (mask() >> 5 & 1) != 0) { f.guard = true; return r; } double want = cool() < .25 ? reach * .7 : reach + 1.6, sp = gap > want + (cool() < .25 ? .12 : .5) ? (gap > 5 ? run : run * .62) : gap < want - .8 ? -kind.walk * 1.3 : 0; if (rnd.nextDouble() < dt * .5) side(-side()); double st = gap < want + 1.6 ? kind.walk * .9 * side() : 0; if (kind == Kind.GOLEM) st *= .3; r[0] = ux * sp + uz * st; r[1] = uz * sp - ux * st; return r;
    }
    /** How an animal fights: boars ram, donkeys and camels kick, bears strike with both paws, the others bite. */
    private double[] maul(double[] r, Actor o, double run, double ux, double uz, double face, double gap) {
        boolean ram = kind == Kind.BOAR || kind == Kind.BARROW, kick = kind == Kind.DONKEY || kind == Kind.CAMEL || kind == Kind.BEAR; double reach = ram ? 1.1 : cat() ? 1.4 : 1.3, at = Wild.lands(q.kind); boolean tail = q.kind == Wild.TAIL; if (tail) reach += .7;
        if (q.attack >= 0) {
            if (q.kind == Wild.SHAKE && hits() < 3) { int n = q.attack < .43 ? 0 : q.attack < .59 ? 1 : 2; if (n > hits()) { hits(n); bit(false); } at += .16 * n; }
            if (q.attack > at && q.attack < at + .12 && !bit() && gap < reach && (tail || StrictMath.cos(wrap(face - yaw())) > .5)) { bit(true); double part = q.kind == Wild.SHAKE ? .5 : q.kind == Wild.CLAW ? .85 : 1; strikes(o, ux, uz, q.kind == Wild.SHAKE ? 1 : tail ? 8 : kind == Kind.BARROW ? 9 : ram ? 8 : kick ? 7 : leap() ? 6.5 : 4, part); }
            double k = q.attack > .16 && q.attack < .42 ? run * (leap() ? 1.5 : 1.15) : 0; r[0] = StrictMath.sin(yaw()) * k; r[1] = StrictMath.cos(yaw()) * k; if (q.attack > .5) leap(false); return r;
        }
        if (Wild.power(this, o, gap, ux, uz)) return r; if (kind.proud() && gap > 3) { r[0] = ux * run; r[1] = uz * run; if (g.dist(o) > 24) target(null); return r; }
        if (cat() && o == g.player.a && last() == null && gap > 4.6) { /* creeps closer while nobody looks, and waits when somebody does */
            q.alert = 0; if (watched() && gap < 13) return r;
            double sp = gap > 14 ? run * .55 : kind.walk * 1.5; r[0] = ux * sp; r[1] = uz * sp; return r;
        }
        if (cat() && gap > 2.4 && gap < 5.2 && cool() < 0 && m.ground()) { leap(true); bit(false); hits(0); q.kind = rnd.nextBoolean() ? Wild.CLAW : Wild.BITE; q.attack = .10; cool(2 + rnd.nextDouble() * 1.6); m.vy(4.2); m.vx(ux * run * 1.15); m.vz(uz * run * 1.15); m.ground(false); g.sound.at(voice(false), m.x(), m.y() + .7, m.z(), 1, 1); return r; }
        if (cool() < 0 && gap < reach + .5) { q.attack = 0; bit(false); hits(0); q.kind = Wild.blow(this, gap); q.paw = rnd.nextBoolean() ? 1 : -1; cool((kind == Kind.BEAR ? 1.1 : 1.5) + rnd.nextDouble() * 1.4); g.sound.at(voice(false), m.x(), m.y() + .7, m.z(), .9, 1.1); return r; }
        double want = cool() < .3 ? 0 : kind == Kind.BEAR ? 1.6 : 3.2, sp = gap > want + 1 ? run : gap < want - .6 ? -kind.walk * 1.6 : 0, st = cool() > .3 && gap < 6 && kind != Kind.GATOR ? kind.walk * 1.9 * side() : 0;
        r[0] = ux * sp + uz * st; r[1] = uz * sp - ux * st; if (Math.abs(st) > .1 && sp <= 0) r[2] = Double.NaN; return r;
    }
    /** The blow of an animal lands. */ void strikes(Actor o, double ux, double uz, double push, double part) { bump(o, ux, uz, push, part); Wild.struck(this, o, q.kind, ux, uz); if (kind == Kind.LYNX && (o.f == null || o.f.safe <= 0)) o.frozen(Math.max(o.frozen(), 1.4)); }
    /** Those who stalk and leap. */ private boolean cat() { return kind == Kind.CAT || kind == Kind.LYNX; }
    /** Called out of the ground by somebody: carries nothing. */ public final boolean called() { return Body.is(rec, 97); } public final boolean called(boolean v) { return Body.is(rec, 97, v); }
    /** The master of a lair. */ public final boolean lord() { return Body.is(rec, 98); } public final boolean lord(boolean v) { return Body.is(rec, 98, v); }
    /** In the middle of a leap at somebody. */ private boolean leap() { return Body.is(rec, 99); } private boolean leap(boolean v) { return Body.is(rec, 99, v); }
    /** Until its own power, and its own blows, are ready again; seconds of running faster. */ final double power() { return Body.number(rec, 100); } final double power(double v) { return Body.number(rec, 100, v); }
    final double feat() { return Body.number(rec, 101); } final double feat(double v) { return Body.number(rec, 101, v); }
    final double haste() { return Body.number(rec, 102); } final double haste(double v) { return Body.number(rec, 102, v); }
    { power(2); feat(1.5); }
    private int hits() { return (int) Body.whole(rec, 103); } private int hits(int v) { Body.whole(rec, 103, v); return v; }
    /** The blow that has just begun hurts nobody by touch. */ void spent() { bit(true); hits(9); cool(1.2 + rnd.nextDouble() * 1.2); }
    private boolean bit() { return Body.is(rec, 104); } private boolean bit(boolean v) { return Body.is(rec, 104, v); }
    private int combo() { return (int) Body.whole(rec, 105); } private int combo(int v) { Body.whole(rec, 105, v); return v; }
    private double throwT() { return Body.number(rec, 106); } private double throwT(double v) { return Body.number(rec, 106, v); }
    private static final Motion.Clip THROW = new Motion.Clip(Motion.rest(), "0:", ".20: cyaw=-.7 r=-.42,1.55,-.18 l=.2,1.3,.4 hyaw=-.3", ".32: cyaw=.5 cpit=.25 r=-.05,1.45,.65 l=.35,1.0,-.1 hyaw=.2", ".6: end");
    void bump(Actor o, double ux, double uz, double push) { bump(o, ux, uz, push, 1); }
    void bump(Actor o, double ux, double uz, double push, double part) { if(!o.reachableFrom(this)) return; if (o.f != null && o.f.safe > 0) { g.dodged(o, this); return; } Blow b = new Blow(); b.by = this; b.dx = ux; b.dz = uz; b.dy = .2; b.push = push; b.lift = push > 6 ? 3 : 0; b.damage = kind.dmg * force() * part; o.take(b); if (o.kind == Kind.HERO) g.shake(.35); }
    /** Moves by leaps. Whether it is stuck shows from one leap to the next, since it rests in between. */
    private void hopping(double dt, double wx, double wz, double sp) {
        if (!m.ground()) return; m.vx(m.vx() * StrictMath.exp(-dt * 9)); m.vz(m.vz() * StrictMath.exp(-dt * 9)); if (sp <= .1 || stun() > 0) { hopT(0); wantHop(0); leapX(Double.NaN); return; }
        boolean fast = target() != null || Tame.own(this); turnTo(Math.atan2(wx, wz), dt * 6); hopT(hopT() + dt * (fast ? 2.1 : 1.1)); wantHop(Math.max(0, hopT() - .45) / .55); if (hopT() <= 1) return;
        if (!Double.isNaN(leapX())) { stuck(Math.hypot(m.x() - leapX(), m.z() - leapZ()) < .3 ? stuck() + .3 : 0); if (stuck() > 1.6) { goal(Double.NaN); stuck(0); side(-side()); } } leapX(m.x()); leapZ(m.z());
        hopT(0); wantHop(0); m.vy(fast || stuck() > 0 ? 6.4 : 4.6); m.ground(false); double k = fast ? 1.45 : 1.1; m.vx(wx * k); m.vz(wz * k); hopped();
    }
    void hopped() { if (dist(g.player.a) < 24) g.sound.at("hop", m.x(), m.y(), m.z(), .5, 1.3 - scale() * .3); }
    /** Where the last leap began. */ private double leapX() { return Body.number(rec, 107); } private double leapX(double v) { return Body.number(rec, 107, v); }
    private double leapZ() { return Body.number(rec, 108); } private double leapZ(double v) { return Body.number(rec, 108, v); }
    { leapX(Double.NaN); }
    /** What they say when spoken to. */ public String line() { int k = (int) (npcKey() % 5) + g.day + (int) (g.clock / 14); String thanks = g.quests.memory(this); if (thanks != null && Math.floorMod(k, 2) == 0) return thanks; if (town() != null && job() != Job.CHILD && Math.floorMod(k, 5) < 2) return town().tale(k / 5 * 2 + Math.floorMod(k, 5)); if (town() != null && job() != Job.CHILD && Math.floorMod(k, 5) == 2) { String s = g.delve.rumor(town(), k / 5); if (s != null) return s; } if (town() != null && job() != Job.CHILD && Math.floorMod(k, 5) == 4) { String s = g.gossip.told(this, k / 5); if (s != null) return s; } boolean night = g.time < .23 || g.time > .80; if (trust() >= 2 && Math.floorMod(k, 5) == 3) { String h = g.player.a.person.name; String[] f = {h + "! Good to see you again.", "I told my family about you, " + h + ".", "Sit down a moment, " + h + ". You look tired.", h + ", for you I keep the good things under the counter.", "They speak well of you here, " + h + ".", "Careful out there, " + h + ". Come back in one piece."}; return f[Math.floorMod(k / 5 + (int) (npcKey() % 6), 6)]; } return job().line((int) (npcKey() % 7) + g.day * 3 + (int) (g.clock / 12), night, town() != null ? town().site.name : life != null && life.place != null ? life.place.site.name : "this place"); }
}
