package hp;

import static hp.Blocks.*;

import engine.anim.*;
import engine.gfx.Fx;
import java.util.*;

/**
 * The life of one villager: sleeps at home, walks to work in the morning, has lunch and gossip on the square, works on,
 * and goes home at dusk. Guards patrol and fight. People open and close doors behind them.
 */
public final class Folk {
    public static final int BED = 0, WORK = 1, SQUARE = 2, PATROL = 3, ALARM = 4, SING = 5; /** Where to stand while singing with others: x, y, z, the way to look. */ double[] slot;
    public final Job job; public final Town town; /** The village of lizard folk they live in, or null. */ public final Place place; private final Mob m; private final Game g; private final double[] bed, post; private final double side, shift; private double[] goal; private int[] chair; private int duty = -1, fails; private Route route; private double wait, beat, greet, slow, doorT; private int[] door; private boolean busy;
    private int[] bunk;
    private double nightCheck;
    boolean reclining() { return bunk != null && asleep() && !m.dead() && m.target() == null && g.talking != m && m.flee() <= 0; }
    private boolean mattress(int x,int y,int z) {
        int v=g.world.get(x,y,z), id=v&255;
        return Den.is(id) ? Den.of(v)==Den.BED : Home.as(id)==Blocks.BED;
    }
    private void settleIn() {
        int bx=(int)Math.floor(bed[0]), by=(int)bed[1], bz=(int)Math.floor(bed[2]);
        if(bunk!=null && !mattress(bunk[0],bunk[1],bunk[2])) bunk=null;
        double best=bunk==null ? 27 : 0;
        for(int x=bx-6;x<=bx+6;x++) for(int z=bz-6;z<=bz+6;z++) for(int y=by-1;y<=by+1;y++) {
            int v=g.world.get(x,y,z);
            if((v&255)==DOOR && (v>>8&12)==4) {
                if(Math.hypot(g.player.a.m.x()-x-.5,g.player.a.m.z()-z-.5)<1.25) continue;
                boolean clear=true;
                for(Mob o:g.mobs) if(!o.dead() && Math.hypot(o.m.x()-x-.5,o.m.z()-z-.5)<.95) {clear=false;break;}
                if(clear) g.harvest.door(x,y,z);
            }
            double d=(x-bx)*(x-bx)+(z-bz)*(z-bz)+9*(y-by)*(y-by);
            if(d>=best || !mattress(x,y,z)) continue;
            int[] spot={x,y,z};
            boolean free=true;
            for(Mob o:g.mobs) if(o!=m && o.life!=null && o.life.reclining() && Arrays.equals(o.life.bunk,spot)) {free=false;break;}
            if(free) {bunk=spot;best=d;}
        }
    }
    void lie(double sc,double dt) {
        int x=bunk[0],y=bunk[1],z=bunk[2],v=g.world.get(x,y,z);
        int s=(v&255)==Blocks.BED ? Furniture.side(g,x,y,z) : v>>8&3;
        double turn=new double[]{-Math.PI/2,Math.PI/2,Math.PI,0}[s];
        double dx=Math.sin(turn),dz=Math.cos(turn);
        int next=g.world.get(x+(int)Math.round(dx),y,z+(int)Math.round(dz))&255;
        boolean extend=(v&255)==Blocks.BED && (next==AIR || next==Props.RUG);
        double foot=.86*sc+(extend?.42:0);
        m.pose.ease(dt).solve(x+.5+dx*foot,y+((v&255)==Blocks.BED && !extend?.47:.71),z+.5+dz*foot,
            Q.mul(Q.axis(0,1,0,turn),Q.axis(1,0,0,-Math.PI/2)),sc);
    }

    /** n and i: the record in Chunk.npcs. */
    private Folk(Game g, Mob m, int[] n, int i, Town t, Place deep) {
        this.g = g; this.m = m; town = t; place = deep; job = Job.of(n[i + 7]); bed = new double[]{n[i] + .5, n[i + 1], n[i + 2] + .5}; post = n[i + 4] < 0 ? null : new double[]{n[i + 3] + .5, n[i + 4], n[i + 5] + .5}; side = new double[]{-Math.PI / 2, Math.PI / 2, Math.PI, 0}[n[i + 6] & 3]; shift = (new Random(n[i + 8]).nextDouble() - .5) * .035;
    }
    /** Brings a villager into the world at the place where they would be at this hour. */
    static Mob appear(Game g, int[] n, int i, Town t, Place deep, long key) {
        Mob m = new Mob(g, Actor.Kind.FOLK, n[i] + .5, n[i + 1], n[i + 2] + .5); Folk f = new Folk(g, m, n, i, t, deep); m.life = f; m.npcKey(key); m.folk(f.job, n[i + 8]); if (t != null) m.name = t.name(n, i); if (t != null) m.trust(g.renown(t.site)); if (deep != null) { m.name = Lizard.name(deep.site.seed, i / Chunk.FOLK + n[i] * 3 + n[i + 2], m.lizard() >= 0, m.name); m.trust(g.places.angry(deep) ? -1 : 0); } f.duty = f.now(); f.goal = f.aim(); double[] p = f.goal; if (!g.world.ready(p[0], p[2])) p = f.bed; double y = g.world.floor(p[0], p[1] + 1.2, p[2]); if (y < 0) return null; if (Math.abs(y - p[1]) > 3) { p = f.bed; y = g.world.floor(p[0], p[1] + 1.2, p[2]); } m.m.x(p[0]); m.m.y(y + .03); m.m.z(p[2]); m.hx(f.bed[0]); m.hy(f.bed[1]); m.hz(f.bed[2]); m.yaw(f.duty == WORK ? f.side : m.rnd.nextDouble() * 6.28); return m;
    }

    private int now() {
        if (slot != null && !g.watch.alarmed(town)) return SING;
        if (place != null) { double t = g.time + shift; return t < .235 || t > .82 ? BED : post != null && (t > .27 && t < .47 || t > .54 && t < .71) ? WORK : SQUARE; } if (town == null) return post == null ? (g.time<.235 || g.time>.82 ? BED : SQUARE) : job == Job.GUARD || !(g.time < .235 || g.time > .86) || job == Job.STARGAZER ? WORK : BED;
        if (g.watch.alarmed(town)) return ALARM; double t = g.time + shift; boolean night = t < .235 || t > .80; if (job == Job.GUARD) return (m.npcKey() & 1) == 0 == night ? post != null ? WORK : PATROL : night || t < .46 ? BED : SQUARE; if (night) return job == Job.STARGAZER && (t > .80 && t < .93) ? WORK : BED;
        return post == null ? SQUARE : t > .27 && t < .47 || t > .54 && t < .71 ? WORK : SQUARE;
    }
    /** Places to stand and talk, those close to home first: nobody crosses a whole great town for a chat. */ private List<double[]> near;
    private double[] close(int i) { if (near == null) { near = new ArrayList<>(town.spots); near.sort(Comparator.comparingDouble(q -> Math.hypot(q[0] - bed[0], q[2] - bed[2]))); if (near.size() > 30) near = new ArrayList<>(near.subList(0, 30)); } return near.get(Math.min(i, near.size() - 1)); }
    private double[] rally; private int step = -1;
    /** The next point on the way along the wall. */ private double[] round() { List<double[]> l = town.ward.ring; if (step < 0) { double b = 1e9; for (int i = 0; i < l.size(); i++) { double d = Math.hypot(l.get(i)[0] - m.m.x(), l.get(i)[2] - m.m.z()); if (d < b) { b = d; step = i; } } } else step = Math.floorMod(step + ((m.npcKey() >> 3 & 1) == 0 ? 1 : -1), l.size()); return l.get(step); }
    private double[] aim() { if (duty == SING) return slot; if (duty == ALARM) { if (job != Job.GUARD) return bed; rally = g.watch.trouble().clone(); return rally; } if (duty == PATROL && town != null && town.ward != null && town.ward.ring.size() > 5) return round(); return duty == BED ? bed : duty == WORK ? post : place != null && !place.spots.isEmpty() ? place.spots.get(m.rnd.nextInt(place.spots.size())) : town == null || town.spots.isEmpty() ? bed : town.site.folk >= 0 && duty != PATROL ? close(m.rnd.nextInt(m.rnd.nextInt(5) == 0 ? 30 : 12)) : town.spots.get(m.rnd.nextInt(duty == PATROL || job == Job.CHILD || m.rnd.nextInt(4) == 0 ? town.spots.size() : Math.min(14, town.spots.size()))); }
    /** For tests: 0 bed, 1 work, 2 square, 3 patrol. */ public int duty() { return duty; } public boolean there() { return busy; } boolean asleep() { return duty == BED && busy; }

    /** Speed and facing for this frame, like Mob.wander. */
    double[] step(double dt) {
        Actor p = g.player.a; double[] still = {0, 0, Double.NaN}; double dp = m.dist(p); wait -= dt; beat -= dt; shutDoor(dt);
        if (g.talking == m) { still[2] = m.yawTo(p.m.x(), p.m.z()); return still; } int d = now(); if (d != duty) { duty = d; bunk=null; nightCheck=0; goal = null; route = null; busy = false; fails = 0; m.mate(null); }
        m.m.step(.62); if (m.chatting()) return m.chatter(dt, still);
        if (duty == SING && slot != null && busy && m.seat == null) { still[2] = slot[3]; if (g.voices.speaking(m) && m.f.act() == null && (beat -= 0) < 0) { beat = 3 + m.rnd.nextDouble() * 5; m.act(new Gesture[]{Gesture.TALK, Gesture.CLAP, Gesture.EXPLAIN, Gesture.TALK, Gesture.CHEER}[m.rnd.nextInt(5)]); } return still; }
        double[] kind = duty == ALARM || duty == SING ? null : care(dt, still); if (kind != null) return kind;
        /* a nod to the hero, then on with the day */ if (dp < 3 && !p.dead() && duty != SING && duty != BED && !m.home) { m.home = true; greet = 2.6 + m.rnd.nextDouble(); m.hello(); } if (dp > 9) m.home = false; if ((greet -= dt) > 0 && dp < 4) { still[2] = m.yawTo(p.m.x(), p.m.z()); return still; }
        if (duty == ALARM && job == Job.GUARD && rally != null && wait <= 0 && (route == null || route.done)) { double[] q = g.watch.trouble(); double off = Math.hypot(q[0] - rally[0], q[2] - rally[2]); if (off > 6 && off > Math.hypot(q[0] - m.m.x(), q[2] - m.m.z()) * .4) goal = null; }
        if (m.seat != null) { if (!busy || !m.sitting()) { m.stand(); return still; } return arrive(dt, still); }
        if (goal == null) { grief = null; goal = duty == SQUARE && town != null && m.rnd.nextInt(3) == 0 ? vigil() : null; if (goal != null) { route = null; busy = false; chair = null; return still; } goal = aim(); route = null; busy = false; chair = null; if (duty == SQUARE && town != null && m.rnd.nextInt(5) < 2 && rest()) { } else if (duty == SQUARE && m.rnd.nextInt(3) == 0) for (Mob o : g.mobs) if (o != m && o.life != null && !o.dead() && !o.chatting() && o.life.duty >= SQUARE && o.life.duty != SING && o.dist(m) < 22 && o.flee() < 0) { m.mate(o); goal = new double[]{o.m.x(), o.m.y(), o.m.z()}; break; } }
        if (m.mate() != null && !busy && m.dist(m.mate()) < 1.7) { m.meet(m.mate(), g.time > .46 && g.time < .55 && m.rnd.nextInt(3) == 0 ? 5 : m.rnd.nextInt(Moods.KINDS)); goal = null; return still; }
        double gx = goal[0] - m.m.x(), gz = goal[2] - m.m.z(), gd = Math.hypot(gx, gz); if (gd < (duty==BED ? 1.45 : busy ? 1.3 : .45) && Math.abs(goal[1] - m.m.y()) < 1.8) return arrive(dt, still); busy = false;
        if (route == null) { if (gd < 1.6 && Math.abs(goal[1] - m.m.y()) < .8) return walk(gx, gz, gd); route = new Route(g.world, m.m.x(), m.m.y(), m.m.z(), goal); if (duty == ALARM && job == Job.GUARD) g.routes.addFirst(route); else g.routes.add(route); return still; } if (!route.done) return still;
        if (route.way == null || route.at >= route.way.size()) { boolean lost = route.way == null; route = null; if (gd < 2) { goal = lost ? null : goal; return still; } if (++fails > 1) { if (dp > 18 && g.world.ready(goal[0], goal[2])) { double y = g.world.floor(goal[0], goal[1] + 1.2, goal[2]); if (y > 0) { m.m.x(goal[0]); m.m.z(goal[2]); m.m.y(y + .03); } fails = 0; } else { wait = 4; goal = duty == SQUARE ? null : goal; fails = 0; } } else wait = 1; return still; }
        if (wait > 0) return still; double[] q = route.way.get(route.at); double dx = q[0] - m.m.x(), dz = q[2] - m.m.z(), l = Math.hypot(dx, dz); if (l < .38 || route.at + 1 < route.way.size() && l < 1.2 && ahead(q, route.way.get(route.at + 1))) { route.at++; slow = 0; return walk(dx, dz, l); }
        /* a high step on the way is taken in one stride */ if (q[1] - m.m.y() > .5 && q[1] - m.m.y() < 1.12) m.m.step(1.16); openDoor(route.at); openDoor(route.at + 1); slow += dt; if (slow > 2.6) { slow = 0; route = null; fails++; } return walk(dx, dz, l);
    }
    private boolean dpNear() { return m.dist(g.player.a) < 15; }
    /** Whom this one is on the way to help, and who is on the way to them. */ private Mob ward, helper; private double careT = 2, careFor, nodT = 3; private String grief; private final Map<Mob, Double> nodded = new WeakHashMap<>();
    /** For tests. */ public boolean caring() { return ward != null; } public boolean grieving() { return grief != null; }
    /** The door of somebody who was struck down today: people stop there for a while. */
    private double[] vigil() { List<int[]> l = g.missing(town); if (l.isEmpty()) return null; int[] n = l.get(m.rnd.nextInt(l.size())); double[] d = town.door(n[0], n[2]); if (d == null) return null; grief = town.name(n, 0); return new double[]{d[0] + (m.rnd.nextDouble() - .5) * 1.6, d[1], d[2] + (m.rnd.nextDouble() - .5) * 1.6}; }
    /** Neighbours look after each other: they tend to whoever is hurt, and greet by name whoever they pass. Returns what to do now, or null to go on with the day. */
    private double[] care(double dt, double[] still) {
        if (helper != null) { if (helper.dead() || helper.left() || helper.life.ward != m) helper = null; else if (helper.dist(m) < 7) { m.stand(); still[2] = m.yawTo(helper.m.x(), helper.m.z()); return still; } }
        careT -= dt; if (job == Job.CHILD || m.flee() > 0 || m.target() != null) { drop(); return null; }
        if (ward == null && careT < 0) { careT = 2 + m.rnd.nextDouble(); if (duty != BED || !busy) for (Mob o : g.mobs) if (o != m && o.life != null && o.life.town == town && o.life.place == place && !o.dead() && o.hp() < o.max() * .8 && o.flee() <= 0 && o.target() == null && o.life.helper == null && o.life.ward == null && o.dist(m) < 28) { ward = o; o.life.helper = m; careFor = 0; goal = new double[]{o.m.x(), o.m.y(), o.m.z()}; route = null; busy = false; m.stand(); chair = null; break; } }
        if (ward != null) {
            Mob o = ward; careFor += dt; if (o.dead() || o.left() || o.flee() > 0 || careFor > 40) { drop(); return null; }
            if (m.dist(o) < 1.9) { still[2] = m.yawTo(o.m.x(), o.m.z()); if (beat < 0) { beat = 1.7; if (o.hp() >= o.max() * .98) { o.hp(o.max()); o.act(Gesture.GREET); o.feel(Face.Feel.GLAD, 4); m.feel(Face.Feel.FOND, 4); if (dpNear() && g.voices.of(o) != null) g.voices.write(o, g.gossip.thanks(m), .5); drop(); return still; } if (dpNear() && !g.voices.speaking(m) && g.voices.of(m) != null && o.hp() < o.max() * .8) g.voices.write(m, g.gossip.help(o), .5); m.act(Gesture.KNEAD); m.feel(Face.Feel.WORRY, 2); o.hp(Math.min(o.max(), o.hp() + o.max() * .14)); o.bleeding(o.poison(0)); } return still; }
            if (careT < 0) { careT = 1.6; if (goal == null || Math.hypot(goal[0] - o.m.x(), goal[2] - o.m.z()) > 1.5) { goal = new double[]{o.m.x(), o.m.y(), o.m.z()}; route = null; } } return null;
        }
        nodT -= dt; if (nodT < 0 && duty != BED && m.seat == null) { nodT = .8; for (Mob o : g.mobs) if (o != m && o.life != null && o.life.job != Job.CHILD && (o.life.town != null && o.life.town == town || o.life.place != null && o.life.place == place) && !o.dead() && !o.chatting() && o.life.duty != BED && o.dist(m) < 3 && g.clock > nodded.getOrDefault(o, 0.0)) { nodded.put(o, g.clock + 150); o.life.nodded.put(m, g.clock + 150); if (m.rnd.nextInt(3) == 0) break; boolean high = o.life.job == Job.RULER; m.act(high ? Gesture.BOW : m.rnd.nextBoolean() ? Gesture.WAVE : Gesture.NOD); if (o.f.act() == null) o.act(Gesture.NOD); if (dpNear() && g.voices.of(m) != null && !g.voices.speaking(m)) g.voices.write(m, g.gossip.greet(o), .4); break; } }
        return null;
    }
    private void drop() { if (ward == null) return; if (ward.life.helper == m) ward.life.helper = null; ward = null; goal = null; route = null; }
    /** Looks for a free seat. */ private boolean rest() { ArrayList<int[]> l = town.seats(g.world, g.clock); if (l.isEmpty()) return false; int[] q = l.get(m.rnd.nextInt(l.size())); if (Math.hypot(q[0] - m.m.x(), q[2] - m.m.z()) > 30) return false; double[] by = Actor.beside(g, m.m, q[0], q[1], q[2], q[3]); if (by == null) return false; for (Mob o : g.mobs) if (o != m && o.life != null && o.life.chair != null && o.life.chair[0] == q[0] && o.life.chair[1] == q[1] && o.life.chair[2] == q[2]) return false; chair = q; goal = new double[]{by[0], q[1], by[1]}; return true; }
    /** Already closer to the next point than this one is? */ private boolean ahead(double[] a, double[] b) { return Math.abs(b[1] - m.m.y()) < .8 && Math.hypot(b[0] - m.m.x(), b[2] - m.m.z()) < Math.hypot(b[0] - a[0], b[2] - a[2]); }
    private double[] walk(double dx, double dz, double l) { double s = m.kind.walk * (job == Job.CHILD ? 1.75 : duty == PATROL ? .8 : duty == ALARM ? 3.1 : duty == WORK ? 1.15 : 1) / Math.max(l, .01); return new double[]{dx * s, dz * s, Double.NaN}; }

    private double[] arrive(double dt, double[] still) {
        if (!busy) { busy = true; wait = duty == SQUARE ? 3 + m.rnd.nextDouble() * 9 : 2 + m.rnd.nextDouble() * 5; beat = .4; fails = 0; m.f.travel.doze = false; if (chair != null && duty == SQUARE) { int id = g.world.get(chair[0], chair[1], chair[2]) & 255; if (Props.seat(id) > 0 && m.sit(chair[0], chair[1], chair[2], chair[3], Props.seat(id))) { wait = 18 + m.rnd.nextDouble() * 40; beat = 2; m.f.travel.doze = m.years > 58 && m.rnd.nextInt(2) == 0; } } }
        switch (duty) {
            case ALARM -> { if (job != Job.GUARD) { m.feel(Face.Feel.FEAR, 1); if (beat < 0) { beat = 3 + m.rnd.nextDouble() * 5; m.act(m.rnd.nextBoolean() ? Gesture.GASP : Gesture.RECOIL); } } }
            case SING -> still[2] = slot == null ? Double.NaN : slot[3]; case BED -> { if((nightCheck-=dt)<=0) { settleIn(); nightCheck=2.5; } m.feel(Face.Feel.ASLEEP, 1); if (bunk==null && beat < 0) { beat = 9 + m.rnd.nextDouble() * 9; m.act(Gesture.YAWN); } }
            case WORK -> { still[2] = side; if (beat < 0 && m.f.act() == null) labour(); }
            default -> { if (grief != null) { m.feel(Face.Feel.SAD, 1); if (beat < 0 && m.f.act() == null) { beat = 5 + m.rnd.nextDouble() * 4; m.act(m.rnd.nextInt(3) == 0 ? Gesture.CRY : Gesture.BOW); if (dpNear() && g.voices.of(m) != null && !g.voices.speaking(m)) g.voices.write(m, g.gossip.vigil(grief), .4); } if (wait < 0) goal = null; } else if (m.seat == null && beat < 1 && (m.f.act() == null) && music()) { beat = 5 + m.rnd.nextDouble(); m.act(m.rnd.nextInt(4) > 0 ? Gesture.DANCE : Gesture.CLAP); m.feel(Face.Feel.JOY, 5); } else if (m.seat != null) { if (m.f.travel.doze) m.feel(Face.Feel.ASLEEP, 1); else if (beat < 0 && m.f.act() == null) { beat = 5 + m.rnd.nextDouble() * 9; if (m.rnd.nextBoolean()) m.act(m.rnd.nextInt(3) > 0 ? Gesture.DRINK : Gesture.SCRATCH); } } else if (beat < 0 && m.f.act() == null) { beat = 4 + m.rnd.nextDouble() * 9; Gesture[] k = {Gesture.STRETCH, Gesture.SCRATCH, Gesture.THINK, Gesture.LOOK, Gesture.LOOK, Gesture.POINT, Gesture.PICK}; m.act(job == Job.CHILD ? m.rnd.nextBoolean() ? Gesture.CHEER : Gesture.GIGGLE : job == Job.BARD ? Gesture.PLAY : k[m.rnd.nextInt(k.length)]); } if (wait < 0) { goal = null; m.stand(); } } } return still;
    }
    /** A bard plays close by. */ private boolean music() { if (job == Job.BARD || job == Job.GUARD) return false; if (g.choir.near(m, 11)) return true; for (Mob o : g.mobs) if (o.life != null && o.life.job == Job.BARD && !o.dead() && o.f.playing("PLAY") && o.dist(m) < 9) return true; return false; }
    /** One movement of the trade, with its sound and sparks. */
    private void labour() {
        Gesture k = job.craft; if (m.rnd.nextInt(7) == 0) { m.act(m.rnd.nextBoolean() ? Gesture.THINK : Gesture.STRETCH); beat = 2.2; return; } m.act(k); beat = k.seconds + .15 + m.rnd.nextDouble() * (k == Gesture.HAMMER ? .1 : 1.4); if (m.dist(g.player.a) > 26) return; double x = m.m.x() + Math.sin(side) * .7, z = m.m.z() + Math.cos(side) * .7, y = m.m.y() + .9;
        switch (k) { case HAMMER -> { g.later(.42, () -> { if (!m.dead()) { g.sound.at(job == Job.CARPENTER ? "dig_wood" : "clink", x, y, z, .55, .9 + m.rnd.nextDouble() * .25); if (job == Job.SMITH) g.fx.burst(Fx.CHUNK, 9, x, y, z, 1.6, 2.6, .025, .45, 0xffffb040, 1, 9); } }); } case HOE -> g.later(.5, () -> g.sound.at("dig_soil", x, y - .8, z, .4, 1)); case PLAY -> { for (int i = 0; i < 4; i++) { int n = new int[]{0, 4, 7, 12, 9, 5}[m.rnd.nextInt(6)]; g.later(.15 + i * .42, () -> g.sound.at("pluck", x, y, z, .5, Math.pow(2, n / 12.0))); } } case STIR -> { if (m.rnd.nextInt(3) == 0) g.sound.at("bubble", x, y, z, .35, 1); } default -> { } }
    }

    // ------------------------------------------------------------ doors
    private void openDoor(int i) { if (i >= route.way.size() || door != null) return; double[] q = route.way.get(i); int x = (int) Math.floor(q[0]), y = (int) Math.floor(q[1] + .3), z = (int) Math.floor(q[2]), v = g.world.get(x, y, z); if ((v & 255) != DOOR || (v >> 8 & 4) != 0 || Math.hypot(q[0] - m.m.x(), q[2] - m.m.z()) > 1.5) return; if (!g.harvest.door(x, y, z)) return; door = new int[]{x, y, z}; doorT = 1.6; }
    private void shutDoor(double dt) { if (door == null) return; doorT -= dt; double x = door[0] + .5, z = door[2] + .5; if (doorT > 0 || Math.hypot(x - m.m.x(), z - m.m.z()) < 1.1) return; int v = g.world.get(door[0], door[1], door[2]); if ((v & 255) == DOOR && (v >> 8 & 4) != 0) { for (Mob o : g.mobs) if (Math.hypot(o.m.x() - x, o.m.z() - z) < .95) return; if (Math.hypot(g.player.a.m.x() - x, g.player.a.m.z() - z) < 1.3) return; g.harvest.door(door[0], door[1], door[2]); } door = null; }
}
