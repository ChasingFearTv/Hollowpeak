package hp;
import engine.combat.*; import engine.gfx.Fx; import engine.phys.Body; import java.lang.foreign.*; import java.util.concurrent.atomic.AtomicLong;
import static java.lang.foreign.ValueLayout.*;

/** Lets Rust move creatures, think for them and fight for them, and does what is to be seen and heard of it. life.rs and mind.rs do the work; what they replace stays in Mob and Swim for playing without Rust.
 * One scene is filled in before each call. Its slots have the order of Scene in life.rs: change both. */
final class Minds {
    /** -Dhp.minds=off: Java thinks, whatever else Rust does. */ private static final boolean OFF = "off".equals(System.getProperty("hp.minds"));
    private static final int HERO = 0, MOBS = 1, COUNT = 2, DROPS = 3, DROPPED = 4, EVENTS = 5, HAPPENED = 6, DT = 7, GO = 8, RUN = 11, DRIVE = 12, JUMP = 13, YAW = 14, CROUCH = 15, HIDDEN = 16, PEACEFUL = 17, QUIET = 18, QUAD = 19, TIME = 26, CANCEL = 27, REACH = 28, BUSY = 29, STRUCK_AT = 30, AGAIN = 31;
    static final int SIZE = 32, ROOM = 64, BLOW = 23;
    // slots of a creature that only this class fills in, and what the facts mean, see life.rs
    private static final int FACTS = 116, DEN = 117, PLACE = 118, MARCHX = 119, MARCHZ = 120;
    private static final long FOE = 1, OWN = 2, STILL = 4, SWIMS = 8, PREY = 16, MARCH = 32, GUIDED = 64, PEACE = 128, LEAVING = 256, RAID = 512, HOME = 1024, ANGRY = 2048, GUARD = 4096, HUNTED = 8192, FOUR = 1 << 14, STRIKES = 1 << 15;
    // events, see life.rs
    private static final int E_SWIMS = 1, E_SPLASH = 2, E_RIPPLE = 3, E_BUBBLE = 4, E_DROWN = 5, E_FELL = 6, E_HOP = 7, E_NOTICED = 8, E_WARNS = 9, E_SHOUT = 10, E_UNARM = 11, E_RISE = 12, E_FRIGHT = 13, E_TRUFFLE = 14, E_EATS = 15, E_BUMP = 16, E_STRUCK = 17, E_SNAPS = 18, E_PRESS = 19, E_THROW = 20, E_ROCK = 21, E_GUARD = 22, E_VOICE = 23;
    // slots of a thing on the ground, see items.rs
    private static final int LIFT = 8, REST = 9, SHOW = 10, ID = 11, N = 12, MAX = 13, PLAIN = 14, SMELLS = 15, GONE = 16;
    private static final AtomicLong NUMBERS = new AtomicLong(); /** A number that nothing else has, for dungeons and places. */ static long number() { return NUMBERS.incrementAndGet(); }

    private final Game g; private final long s, events, blow; private MemorySegment mobs = many(64), drops = many(64); private final MemorySegment room; private final double[] mine = new double[8 * ROOM];
    Minds(Game g) { this.g = g; room = many(SIZE + 8 * ROOM + BLOW); s = room.address(); events = s + 8 * SIZE; blow = events + 64 * ROOM; Body.whole(s, EVENTS, events); }
    private static MemorySegment many(long n) { return Arena.ofAuto().allocate(n * 8, 64); }
    private Core.Stream rust() { World w = g.world; return OFF || w == null || g.player == null || !Core.thinks() ? null : w.S; }
    /** Whose record this is, or null when nobody has it any more. */
    Actor who(long rec) {
        if (rec == g.player.a.rec) return g.player.a; for (Mob m : g.mobs) if (m.rec == rec) return m; for (Mob m : g.mobs) { Actor a = m.known(rec); if (a != null) return a; } return null;
    }

    // ------------------------------------------------------------ what Rust has to know
    /** What others have to know about somebody. */
    private void facts(Mob m) {
        Fiend z = m instanceof Fiend f ? f : null; boolean own = Tame.own(m); long k = own ? OWN : (z != null ? m.kind.foe() && z.hostile() : m.outlaw() || m.kind.foe()) ? FOE : 0;
        if (z != null && (z.stone || z.asleep)) k |= STILL; if (m.prey()) k |= PREY; if (m.march != null) { k |= MARCH; Body.number(m.rec, MARCHX, m.march[0]); Body.number(m.rec, MARCHZ, m.march[1]); } if (g.watch.raids(m)) k |= RAID;
        Body.whole(m.rec, DEN, m.den == null ? 0 : m.den.number); Body.whole(m.rec, PLACE, m.place == null ? 0 : m.place.number); Body.whole(m.rec, FACTS, k);
    }
    /** And what it has to know about itself. */
    private void all(Mob m) {
        facts(m); long k = Body.whole(m.rec, FACTS); if (m.swim.able()) k |= SWIMS; if (m.guided()) k |= GUIDED; if (m.q != null) k |= FOUR; if (m.f != null && m.f.attack != null) k |= STRIKES; Body.whole(m.rec, FACTS, k);
    }
    private void scene(Mob m, double dt) {
        int n = g.mobs.size(); if (mobs.byteSize() < n * 8L) mobs = many(n * 2L); long at = mobs.address(); for (int i = 0; i < n; i++) Body.whole(at, i, g.mobs.get(i).rec);
        Body.whole(s, HERO, g.player.a.rec); Body.whole(s, MOBS, at); Body.whole(s, COUNT, n); Body.whole(s, DROPPED, 0); Body.number(s, DT, dt);
        if (m.q != null) { Body.number(s, QUAD, m.q.turn); Body.number(s, QUAD + 1, m.q.alert); Body.number(s, QUAD + 2, m.q.graze); Body.number(s, QUAD + 3, m.q.look); Body.number(s, QUAD + 4, m.q.attack); Body.whole(s, QUAD + 5, m.q.kind); Body.whole(s, QUAD + 6, m.q.paw); }
    }
    private void back(Mob m) { if (m.q == null) return; m.q.turn = Body.number(s, QUAD); m.q.alert = Body.number(s, QUAD + 1); m.q.look = Body.number(s, QUAD + 3); m.q.graze = Body.number(s, QUAD + 2); m.q.attack = Body.number(s, QUAD + 4); m.q.kind = (int) Body.whole(s, QUAD + 5); m.q.paw = (int) Body.whole(s, QUAD + 6); }
    private void things() { int n = g.drops.size(); if (drops.byteSize() < n * 8L) drops = many(n * 2L); long at = drops.address(); for (int i = 0; i < n; i++) Body.whole(at, i, g.drops.get(i).rec); Body.whole(s, DROPS, at); Body.whole(s, DROPPED, n); }

    // ------------------------------------------------------------ what Rust does. False or null: Java has to do it
    /** Mob.go. */
    boolean go(Mob m, double dt, double wx, double wz, double face) {
        Core.Stream r = rust(); if (r == null || m.seat != null) return false; all(m); scene(m, dt); Body.number(s, GO, wx); Body.number(s, GO + 1, wz); Body.number(s, GO + 2, face);
        Body.number(s, DRIVE, m.f == null ? 0 : m.f.drive() * m.size() * .8); Body.number(s, JUMP, m.horse == null ? 7.6 : m.horse.jump);
        int k = r.think(Core.GO, m.rec, s); if (k == 0) return false; double sp = Body.number(s, GO); back(m); play(m, dt);
        if (k == 2 && m.swim.in()) { scene(m, dt); Body.number(s, GO, sp); r.think(Core.SWUM, m.rec, s); play(m, dt); } return true;
    }
    /** Mob.mind. */
    boolean mind(Mob m) {
        Core.Stream r = rust(); if (r == null) return false; for (Mob o : g.mobs) facts(o); all(m); scene(m, 0); Player p = g.player; long k = Body.whole(m.rec, FACTS);
        if (m.den != null && g.delve.peaceful(m.den)) k |= PEACE; if (m.road != null && m.road.leaving) k |= LEAVING; if (m.life != null && m.life.place != null) { k |= HOME; if (g.places.angry(m.life.place)) k |= ANGRY; }
        if (m.kind == Actor.Kind.FOLK && m.job() == Job.GUARD) { k |= GUARD; if (m.town() != null && g.renown(m.town().site) <= Game.OUTLAW) k |= HUNTED; } Body.whole(m.rec, FACTS, k);
        Body.number(s, YAW, p.yaw); Body.is(s, CROUCH, p.crouch); Body.is(s, HIDDEN, p.perks.hidden()); Body.is(s, PEACEFUL, g.peaceful); if (m.foe()) Body.number(s, QUIET, (p.crouch ? .5 : 1) * (p.perks.less(Perk.Bonus.QUIET) * p.hush()));
        if (m.kind.hunter() && !g.drops.isEmpty()) { things(); for (Game.Drop d : g.drops) Body.whole(d.rec, SMELLS, Mob.smells(d.s.id)); }
        if (r.think(Core.MIND, m.rec, s) == 0) return false; back(m); play(m, 0); return true;
    }
    /** Mob.roam. */
    double[] roam(Mob m, double dt, double run) { Core.Stream r = rust(); if (r == null) return null; all(m); scene(m, dt); Body.number(s, RUN, run); return r.think(Core.ROAM, m.rec, s) == 0 ? null : way(); }
    private double[] way() { return new double[]{Body.number(s, GO), Body.number(s, GO + 1), Body.number(s, GO + 2)}; }
    /** Mob.duel. */
    double[] duel(Mob m, double dt, double run) {
        Core.Stream r = rust(); if (r == null) return null; for (int again = 0; ; again++) {
            Actor o = m.target(); all(m); scene(m, dt); Body.number(s, RUN, run); Body.whole(s, AGAIN, again); Fighter f = m.f; boolean strikes = f != null && f.attack != null; Body.is(s, STRUCK_AT, o.f != null && o.f.attack != null);
            if (f != null) { Body.number(s, TIME, strikes ? f.time : 0); Body.number(s, CANCEL, strikes ? f.attack.cancel : 0); Body.number(s, REACH, m.reach()); Body.is(s, BUSY, m.busy()); }
            int k = r.think(Core.DUEL, m.rec, s); if (k == 0) return null; double[] w = way(); back(m); play(m, dt); if (k == 1) return w;
            double dx = o.m.x() - m.m.x(), dz = o.m.z() - m.m.z(), d = Math.hypot(dx, dz) + 1e-6, gap = d - o.m.w() - m.m.w(); if (m.q != null ? Wild.power(m, o, gap, dx / d, dz / d) : Wild.feat(m, o, gap, dx / d, dz / d)) return new double[]{0, 0, w[2]};
        }
    }
    /** 1 when it sees the other one, 0 when not, -1 when Java has to look. */
    int sees(Mob m, Actor o, double r) { Core.Stream c = rust(); return c == null ? -1 : c.sees(m.rec, o.rec, r); }

    // ------------------------------------------------------------ what is to be seen and heard
    private void play(Mob m, double dt) {
        int n = (int) Body.whole(s, HAPPENED); if (n == 0) return; double[] l = n > 4 ? new double[8 * n] : mine.clone(); /* what happens may lead to more, which needs the scene */ for (int i = 0; i < 8 * n; i++) l[i] = Body.number(events, i);
        for (int i = 0; i < n; i++) { int k = i * 8; double a = l[k + 1], b = l[k + 2], c = l[k + 3], d = l[k + 4]; switch ((int) l[k]) {
            case E_SWIMS -> { if (m.f != null) { m.f.travel.swim = a != 0; m.f.flow.change(); } }
            case E_SPLASH -> m.swim.splashes(); case E_RIPPLE -> m.swim.ripples(); case E_BUBBLE -> m.swim.bubbles(a, b); case E_DROWN -> m.swim.chokes();
            case E_FELL -> m.fallen(a != 0, dt); case E_HOP -> m.hopped(); case E_NOTICED -> g.noticed(m); case E_WARNS -> m.warns(); case E_SHOUT -> m.cry("shout", 1); case E_UNARM -> m.hold(null);
            case E_RISE -> m.rises(g.mobs.get((int) a)); case E_FRIGHT -> m.frightened(); case E_TRUFFLE -> m.truffle(); case E_EATS -> { Game.Drop f = g.drops.get((int) a); if (--f.s.n <= 0) g.drops.remove(f); m.eat(); }
            case E_BUMP -> { if (m.target() != null) m.bump(m.target(), a, b, c, d); } case E_STRUCK -> { if (m.target() != null) m.strikes(m.target(), a, b, c, d); }
            case E_SNAPS -> g.sound.at(m.voice(false), m.m.x(), m.m.y() + .7, m.m.z(), a, b); case E_PRESS -> m.f.press((int) a); case E_THROW -> m.throwing(); case E_ROCK -> m.throwsAt(m.target(), a, b, c); case E_GUARD -> m.f.guard = true;
            case E_VOICE -> g.sound.at(m.voice(false), m.m.x(), m.m.y() + m.m.h() * b, m.m.z(), a, c); default -> throw new IllegalStateException("no such event: " + l[k]); } }
    }

    // ------------------------------------------------------------ blows. The slots of one have the order of Blow in harm.rs: change both
    private void blow(Actor.Blow b, double d) { Body.number(blow, 0, d); Body.number(blow, 1, b.push); Body.number(blow, 2, b.lift); Body.number(blow, 3, b.dx); Body.number(blow, 4, b.dz); Body.whole(blow, 5, b.gem); }
    /** Actor.wound. */
    double[] wound(Actor a, Actor.Blow b, boolean starter, boolean head, boolean guards, double fit, double weak, double kept, double deal, double plate, double cost) {
        Core.Stream r = rust(); if (r == null) return null; blow(b, b.damage); Body.whole(blow, 6, (starter ? 1 : 0) + (!b.magic && !b.fists ? 2 : 0) + (head ? 4 : 0) + (b.bullet ? 8 : 0) + (guards ? 16 : 0)); Body.number(blow, 7, starter ? g.player.growth.level : 0);
        Body.number(blow, 8, fit); Body.number(blow, 9, weak); Body.number(blow, 10, kept); Body.number(blow, 11, deal); Body.number(blow, 12, guards ? a.f.guardTime : 0); Body.number(blow, 13, guards ? a.f.stamina : 0); Body.number(blow, 14, plate); Body.number(blow, 15, cost);
        if (r.think(Core.WOUND, a.rec, blow) == 0) return null; int held = (int) Body.whole(blow, 16); b.push = Body.number(blow, 1); b.lift = Body.number(blow, 2); return new double[]{Body.number(blow, 0), held, Body.number(blow, 13)};
    }
    /** Actor.hit. */ boolean hit(Actor a, Actor.Blow b, double d) { Core.Stream r = rust(); if (r == null) return false; blow(b, d); return r.think(Core.HIT, a.rec, blow) != 0; }
    /** Actor.ails. */
    boolean ails(Actor a, double dt) {
        Core.Stream r = rust(); if (r == null) return false; double fire = g.fx.has("Fire") ? 16 : 30, stars = g.fx.has("Stun") ? 0 : -1;
        for (int step = 0; ; ) { /* a blow in between writes over this one */ Body.number(blow, 7, stars); Body.number(blow, 17, dt); Body.number(blow, 18, fire); Body.whole(blow, 19, step); int k = r.think(Core.AILS, a.rec, blow); step = (int) Body.whole(blow, 19); if (k == 0) return true;
            if (k == 2 || k == 4 || k == 6) { a.ail(k == 2 ? "BLEED" : k == 4 ? "POISON" : "FIRE", Body.number(blow, 0)); if (a.dead()) return true; } else a.shows(k, Body.number(blow, 20), Body.number(blow, 21), Body.number(blow, 22)); }
    }

    // ------------------------------------------------------------ things on the ground
    /** Game.items. */
    boolean items(double dt, double reach) {
        Core.Stream r = rust(); if (r == null) return false; int n = g.drops.size(); if (n == 0) return true; Game.Drop[] all = g.drops.toArray(new Game.Drop[0]);
        for (Game.Drop d : all) { Body.whole(d.rec, ID, d.s.id); Body.whole(d.rec, N, d.s.n); Body.whole(d.rec, MAX, d.s.max()); Body.is(d.rec, PLAIN, d.s.tool == null && d.s.wear == null && d.s.id != Items.PESO); Body.whole(d.rec, GONE, 0); }
        things(); Body.whole(s, HERO, g.player.a.rec); int from = n - 1, phase = 0;
        while (true) {
            Body.number(s, DT, dt); int k = r.items(s, from, phase, reach); if (k == -2) return false; if (k == -1) break; Game.Drop d = all[from = k >> 2]; Body.whole(s, DROPPED, n);
            if ((k & 3) == 1) phase = g.player.bag.room(d.s) ? 1 : 2; else { boolean left = g.got(d); Body.whole(d.rec, N, d.s.n); if (left) phase = 3; else { Body.whole(d.rec, GONE, 1); Body.whole(d.rec, N, 0); from--; phase = 0; if (from < 0) { from = -1; } } }
        }
        boolean any = false; for (Game.Drop d : all) { long gone = Body.whole(d.rec, GONE); any |= gone != 0; if (gone == 2) g.burnt(d); if (gone == 0) d.s.n = (int) Body.whole(d.rec, N); } if (any) g.drops.removeIf(d -> Body.whole(d.rec, GONE) != 0); return true;
    }
}
