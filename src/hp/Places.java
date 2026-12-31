package hp;

import static hp.Blocks.*;

import engine.anim.*;
import engine.gfx.Fx;
import java.util.*;

/** Life in the buildings that stand alone: who holds them, what their people ask for, and what the hero may use there. */
public final class Places {
    private final Game g; private double t, lookT; private volatile List<Place> close = List.of(); private volatile boolean busy; /** The place the hero is in, or null. */ public Place here; /** Ruined towns close by, and the one the hero is in. */ private volatile List<Ruin> fallen = List.of(); private volatile List<Trail.Post> posts = List.of(); public Ruin ruin;
    Places(Game g) { this.g = g; }
    void clear() { posts = List.of(); fallen = List.of(); ruin = null; close = List.of(); lairs = List.of(); here = null; anger.clear(); }

    private static String tag(Place p, String what) { return what + ":" + p.site.x + ":" + p.site.z; }
    /** What is settled about a place: free (its foes are gone), friend (its lord is content), tea (day). */ public boolean is(Place p, String what) { return g.done.contains(tag(p, what)); }
    private void mark(Place p, String what) { g.done.add(tag(p, what)); }
    /** x, z, type, name of every place the hero has been to. */
    List<Object[]> known() { ArrayList<Object[]> l = new ArrayList<>(); for (String d : g.done) if (d.startsWith("place:")) { String[] p = d.split(":"); l.add(new Object[]{Integer.parseInt(p[1]), Integer.parseInt(p[2]), Place.Type.values()[Integer.parseInt(p[3])], p[4], g.done.contains("free:" + p[1] + ":" + p[2])}); } return l; }
    void learn(Place p) { g.done.add("place:" + p.site.x + ":" + p.site.z + ":" + p.site.type.ordinal() + ":" + p.site.name); }
    /** Is it on the hero's map already? */ boolean knows(Place p) { String t = "place:" + p.site.x + ":" + p.site.z + ":"; for (String d : g.done) if (d.startsWith(t)) return true; return false; }
    private boolean held(Place p) { return !p.foes.isEmpty() && !is(p, "free"); }

    void update(double dt) {
        t -= dt; lookT -= dt; if (t > 0) return; t = .5; Actor a = g.player.a; World w = g.world; double x = a.m.x(), z = a.m.z();
        if (lookT <= 0 && !busy) { lookT = 2; busy = true; w.jobs.submit(30, () -> { try { List<Place> l = new ArrayList<>(w.gen().standing(x, z, 150)); l.addAll(w.gen().wellsNear(x, z, 60)); List<Ruin> u = w.gen().ruinsNear(x, z, 190); List<Trail.Post> s = w.gen().postsNear(x, z, 60); if (g.world == w) { close = l; fallen = u; posts = s; } } finally { busy = false; } }); }
        ruin = null; for (Ruin u : fallen) if (u.holds(x, z) && a.m.y() > u.y - 16) { ruin = u; if (g.done.add(u.tag("fallen"))) { g.done.add(u.tag("ruin") + ":" + u.event + ":" + u.name); g.hud.banner(u.name, Ruin.ABOUT[u.event]); g.sound.ui("goal", .35, .7); g.player.growth.find(Growth.PLACE); } }
        g.weather.deep = null; here = null; for (Place p : close) {
            if (p.site.type == Place.Type.DEEPWELL) { if (p.deep(x, a.m.y(), z) && Math.hypot(p.site.x - x, p.site.z - z) < 34) { here = p; int[] d = Deepwell.way(p.site.turns); g.weather.deep = new float[]{(float) p.fall[0], (float) p.fall[2], d[0], d[1], 2.5f, (float) p.fall[1] + 9, (float) p.fall[1] - .2f, 0}; if (!is(p, "met")) { mark(p, "met"); learn(p); g.hud.banner(p.site.name, "Village of the lizard folk. Black stone, blue light and running water"); g.sound.ui("goal", .35, .8); g.player.growth.find(Growth.PLACE); } } continue; }
            double d = Math.max(Math.abs(p.site.x - x), Math.abs(p.site.z - z)); int r = p.site.type.reach; if (d < r + 4 && a.m.y() > p.top - 6) here = p;
            if (d < r + 10 && a.m.y() > p.top - 6 && !is(p, "met")) { mark(p, "met"); learn(p); g.hud.banner(p.site.name, about(p)); g.sound.ui("goal", .35, .8); g.player.growth.find(Growth.PLACE); if (p.site.type.castle()) g.goal("castle"); }
            if (d < r + 52 && held(p) && g.world.ready(p.site.x, p.site.z)) garrison(p);
        }
    }
    private String about(Place p) { if (p.site.type.lord != null) return held(p) ? p.site.type.about : p.site.type.label + ". Nobody is home any more"; return held(p) ? switch (p.site.type) { case FALLEN -> "Fallen castle. Somebody is still on watch"; case SHRINE -> "Stepped shrine. Its keepers do not sleep"; case FORSAKEN -> "Forsaken village. Gruks sleep in the empty beds"; default -> "Taken by gruks"; } : p.site.type.label + (p.site.state == null ? "" : " in " + p.site.state.name); }

    // ------------------------------------------------------------ the peace of the lizard folk
    /** Until when a village is angry with the hero, by its key. */ private final HashMap<Long, Double> anger = new HashMap<>();
    boolean angry(Place p) { Double t = anger.get(p.site.key); if (t == null) return false; if (g.clock < t) return true; anger.remove(p.site.key); for (Mob m : g.mobs) if (m.life != null && m.life.place == p) m.trust(Math.max(0, m.trust())); return false; }
    /** Somebody has raised a hand against one of them: that is a matter for everybody. */
    void wrath(Mob m, Actor by) { Place p = m.life.place; if (by instanceof Mob o && o.life != null && o.life.place == p) return; if (by == g.player.a) { if (!angry(p)) g.toast("You have broken the peace of " + p.site.name + ". Leave, or wait until they have calmed down"); anger.put(p.site.key, g.clock + 100); } for (Mob o : g.mobs) if (o.life != null && o.life.place == p && !o.dead() && o.dist(m) < 34 && (o == m || o.target() == null || by == g.player.a)) o.rise(by); m.cry("shout", 1); }

    // ------------------------------------------------------------ those who hold a place against everybody
    /** For tests. */ void held(Place p, boolean now) { garrison(p); }
    static void recall(Mob m) {
        if(m.target()==null && (Math.hypot(m.m.x()-m.hx(),m.m.z()-m.hz())>9 || Math.abs(m.m.y()-m.hy())>5)
                && m.m.free(m.hx(),m.hy()+.05,m.hz())) {
            m.m.x(m.hx()); m.m.y(m.hy()+.05); m.m.z(m.hz());
            m.m.vx(m.m.vy(m.m.vz(0)));
        }
    }
    private void garrison(Place p) {
        if (g.peaceful) return; boolean[] present=new boolean[p.foes.size()]; for (Mob m : g.mobs) if (m.place!=null && m.place.site.key==p.site.key && !m.dead() && m.post>=0 && m.post<present.length) {present[m.post]=true; if(m.lord()) recall(m); } int[] gone = lost.computeIfAbsent(p.site.key, k -> new int[p.foes.size()]);  boolean any = false; for (int v : gone) any |= v == 0; if (!any) { free(p); return; }
        for (int i = 0; i < p.foes.size(); i++) {
            if (gone[i] != 0 || present[i]) continue; double[] q = p.foes.get(i); if(!g.world.ready(q[0],q[2])) continue; boolean chief = i == p.foes.size() - 1; Place.Type type = p.site.type; double y = g.world.floor(q[0], q[1] + 1.4, q[2]); if (y < 0) y = q[1]; Mob m;
            if (type.lord != null) {
                if (!chief) { Actor.Kind small = type==Place.Type.MOUND ? Actor.Kind.BARROW : switch (type.lord) { case OGRE -> Actor.Kind.GUTTER; case TROLL -> Actor.Kind.TOAD; case BULL -> Actor.Kind.BARROW; default -> type.lord; }; Kin.One o = Kin.pick(small, g.rnd); if (o == null) { gone[i] = 1; continue; } m = Mob.of(g, small, q[0], y + .05, q[2]).kin(o); m.might(.5); }
                else { m = Mob.of(g, type.lord, q[0], y + .05, q[2]); m.lord(true); m.might(1); { double gr = Kin.great(g.cast, type.lord), up = Math.max(1.12, 1.45 / gr); m.scale(m.scale() * up); m.size(m.size() * Math.max(1.1, 1.3 / gr)); m.m.w(m.kind.w * Math.min(m.scale(), 1.45 * Math.max(1, gr * .75))); m.m.h(m.kind.h * m.scale()); } m.max(m.hp(m.kind.hp * 2.2)); if (m.f != null) m.f.weapon.damage *= 1.2; m.name = type.lords[Math.floorMod(p.site.seed, type.lords.length)];
                    if(type==Place.Type.MOUND) {
                        if(p.site.name.startsWith("Barrow of ")) m.name=p.site.name.substring(10);
                        else if(p.site.name.endsWith("'s Barrow")) m.name="King "+p.site.name.substring(0,p.site.name.length()-9);
                        m.max(m.hp(155));
                        m.hold(Loot.weapon(new Random(p.site.seed),Items.Type.GREATSWORD,Rarity.RARE,3));
                        m.f.weapon.damage=7.5;
                    } }
            }
            else if (type == Place.Type.FALLEN && chief) { Fiend f = new Fiend(g, Actor.Kind.WRAITH, q[0], y + .05, q[2]); f.shadow = true; f.might(.8); f.max(f.hp(f.kind.hp * 2.6)); f.scale(1.2); f.name = "The Last Castellan"; f.hold(Loot.weapon(f.rnd, Items.Type.GREATSWORD, Rarity.RARE, 3)); f.f.weapon.damage = f.kind.dmg * 1.25; m = f; }
            else { Actor.Kind k = type == Place.Type.FALLEN || type == Place.Type.SHRINE ? Actor.Kind.BONELING : Actor.Kind.GRUK;
                if(!g.canRise(k)){g.nightWatch(p.site.key,Math.hypot(q[0]-g.player.a.m.x(),q[2]-g.player.a.m.z()));continue;}
                m = new Mob(g, k, q[0], y + .05, q[2]); if(k==Actor.Kind.BONELING)m.emerging(1); m.might(type == Place.Type.FALLEN ? .7 : .45); m.arms(3, chief ? .8 : .35); if (chief) { m.might(1); m.scale(m.scale() * 1.15); m.max(m.hp(m.kind.hp * 2.2)); m.name = type == Place.Type.SHRINE ? "Keeper of the Steps" : "Gruk Lookout"; m.hold(Loot.weapon(m.rnd, k == Actor.Kind.GRUK ? Items.Type.MACE : Items.Type.SCYTHE, Rarity.UNCOMMON, 2)); } }
            m.yaw(q[3]); m.place = p; m.post = i; m.hx(q[0]); m.hy(y); m.hz(q[2]); g.mobs.add(m);
        }
    }
    /** Who has fallen already, by place. Forgotten when the game ends: whoever leaves half done finds the watch refilled. */ private final HashMap<Long, int[]> lost = new HashMap<>();
    void fallen(Mob m) { Place p = m.place; int[] n = lost.get(p.site.key); if (n != null && m.post >= 0 && m.post < n.length) n[m.post] = 1; if (p.site.type.lord != null) { if (m.lord()) { master = m.name; free(p); } return; } boolean left = false; if (n != null) for (int v : n) left |= v == 0; if (!left) free(p); }
    private String master = "";
    /** The lair closest to a point whose master is still at home: x, z, or null. */ double[] nearest(double x, double z) { double[] b = null; double bd = 1e18; for (Place p : lairs) if (!is(p, "free")) { double d = Math.hypot(p.site.x - x, p.site.z - z); if (d < bd) { bd = d; b = new double[]{p.site.x + .5, p.site.z + .5}; } } if (!seeking && g.clock - sought > 7) { seeking = true; sought = g.clock; World w = g.world; w.jobs.submit(40, () -> { try { List<Place> l = w.gen().lairsNear(x, z, 1000); if (g.world == w) lairs = l; } finally { seeking = false; } }); } return b; }
    private volatile List<Place> lairs = List.of(); private volatile boolean seeking; private double sought = -99;
    private void free(Place p) {
        if (is(p, "free")) return; mark(p, "free"); g.sound.ui("goal", .7, .8); g.player.growth.gain(p.site.type == Place.Type.FALLEN ? 180 : 70); learn(p);
        switch (p.site.type) {
            case FALLEN -> { g.hud.banner(p.site.name + " is yours", "The watch is over. Nobody will take these walls from you"); g.player.spawnX = p.seat[0]; g.player.spawnY = p.seat[1] + .1; g.player.spawnZ = p.seat[2]; g.goal("ruler"); g.delve.note(p.site.name, "The castellan has been relieved. The castle belongs to nobody now, so it belongs to whoever sweeps the hall. If I fall, I will wake up here."); for (int i = 0; i < 60; i++) g.fx.add(Fx.STAR, g.player.a.m.x() + g.rnd.nextGaussian() * 3, g.player.a.m.y() + g.rnd.nextDouble() * 4, g.player.a.m.z() + g.rnd.nextGaussian() * 3, 0, .8, 0, .14, 2.5, 0xffb8d0ff, 4, -.1, .5); }
            case HEARTH, STONE, MAZE, STRONG, HOLLOW, MIRE, MOUND, GROVE, TOLL, TOMB, CLOISTER, CRAG, BELFRY, BRIAR, WRECK, RIME, MOONRING, ACRE, RAGS, CHAPEL -> { g.hud.banner(p.site.name + " has no master", (master.isEmpty() ? "Its keeper" : master) + " is gone. What was gathered here is yours"); g.player.growth.gain(80); g.goal("lair"); }
            case SHRINE -> g.hud.banner("The steps are quiet", "The way up is open to everybody again"); case FORSAKEN -> g.hud.banner(p.site.name + " is quiet again", "Only the wind goes from house to house now"); default -> { g.hud.banner(p.site.name + " is free", "Look through the telescope: the land is yours to see"); }
        }
    }

    // ------------------------------------------------------------ things that can be used
    private static boolean same(int[] p, int x, int y, int z) { return p != null && p[0] == x && p[1] == y && p[2] == z; }
    /** x, z, event and name of every ruined town the hero has been to. */
    List<Object[]> ruins() { ArrayList<Object[]> l = new ArrayList<>(); for (String d : g.done) if (d.startsWith("ruin:")) { String[] p = d.split(":"); l.add(new Object[]{Integer.parseInt(p[1]), Integer.parseInt(p[2]), Integer.parseInt(p[3]), p[4]}); } return l; }
    /** The ruined town around a place, as far as it is known already. */ Ruin ruin(double x, double z) { for (Ruin u : fallen) if (u.holds(x, z)) return u; return null; }
    private Trail.Post post(int x, int y, int z) { for (Trail.Post p : posts) if (p.is(x, y, z)) return p; return null; }
    String use(int x, int y, int z) { if (post(x, y, z) != null) return "read the signpost"; Ruin u = ruin; if (u != null && same(u.book, x, y, z)) return "read"; Place p = here; return p == null ? null : same(p.scope, x, y, z) ? "look through the telescope" : same(p.book, x, y, z) ? "read" : null; }
    boolean used(int x, int y, int z) {
        if (use(x, y, z) == null) return false; Trail.Post s0 = post(x, y, z); if (s0 != null) { g.menu.read("Signpost", s0.text()); return true; } Ruin u = ruin; if (u != null && same(u.book, x, y, z)) { String s = Ruin.PAGES[u.event]; if (g.done.add(u.tag("ruinread"))) { g.player.growth.find(Growth.PAGES); g.delve.note(u.name, s); } g.menu.read(u.name, s); return true; }
        Place p = here; if (same(p.book, x, y, z)) { if (!is(p, "read")) { mark(p, "read"); g.player.growth.find(Growth.PAGES); g.delve.note(p.site.name, p.page); } g.menu.read(p.site.name, p.page); return true; }
        if (is(p, "seen")) { g.toast("You know this view already. It is still a good one"); return true; } mark(p, "seen"); g.goal("view"); g.heights.survey(p.site.x, p.site.z, p.site.type == Place.Type.LIGHT ? 1800 : 1500); return true;
    }

    // ------------------------------------------------------------ lords and tea
    /** What a lord may ask for: item, how many, why. */
    private static final Object[][] WISH = {{Items.SINEW, 2, "Our gate hangs on ropes, and ropes rot. Troll sinew does not"}, {Items.OGREBONE, 3, "The mason wants ogre bone for the new beams. I did not ask him twice"}, {Items.SILK, 4, "My guards sleep on straw. Weaver silk would keep the cold out"}, {Items.CHITIN, 4, "Skitters come up through the well. Bring me their shells, and we both sleep better"}, {Items.WRAITHCLOTH, 2, "Something walks the wall at night. Bring me its cloth, so that I know it is gone"}, {Items.VENOMFANG, 2, "The healer needs venom to make the cure for venom. I find that unfair, but there it is"}, {Items.DRAGONTOOTH, 1, "My grandmother swore she would hang a dragon's tooth over the door. She ran out of time"}};
    static int[] wish(Place p) { Object[] w = WISH[Math.floorMod(p.site.seed, WISH.length)]; return new int[]{(int) w[0], (int) w[1]}; }
    private boolean owns(Mob m) { return m.kind == Actor.Kind.FOLK && m.life != null && m.town() == null && here != null; }
    /** Talks to the people of a place when they have something of their own to say. */
    boolean talk(Mob m) {
        if (!owns(m) || m.trust() < 0) return false; Place p = here; List<Choice.Answer> l = new ArrayList<>(); Player h = g.player; String you = h.a.person.name;
        if (p.site.type == Place.Type.VILLA && m.job() == Job.INNKEEPER) {
            boolean had = is(p, "tea" + g.day); if (had) return false; l.add(new Choice.Answer("Sit down for tea", "Heals you, and leaves you well rested for 30 minutes", new Items.Stack(Items.STEW, 1), Hud.TEAL, () -> { mark(p, "tea" + g.day); h.rest(); m.act(Gesture.BOW); g.toast("Warm hands, quiet head. You are well rested for 30 minutes"); g.sound.ui("wake", .5, 1.2); }));
            l.add(new Choice.Answer("What do you have to eat?", "See what the kitchen sells", null, Hud.GOLD, () -> g.trade(m))); m.act(Gesture.BOW); m.say(1.6); g.menu.choice.ask(m, m.name, "You have walked far, " + you + ", one can hear it in the steps. Sit down. The water has just stopped singing, and that is the right moment.", l); return true;
        }
        if (p.site.type != Place.Type.CASTLE || m.job() != Job.ELDER) return false; Object[] w = WISH[Math.floorMod(p.site.seed, WISH.length)]; int id = (int) w[0], n = (int) w[1]; m.act(Gesture.NOD); m.say(1.8); String name = new Items.Stack(id, 1).name();
        if (is(p, "friend")) { l.add(new Choice.Answer("I need a bed for the night", "Rest, heal, and wake up here if you fall", new Items.Stack(BED, 1), Hud.TEAL, () -> { h.rest(); h.spawnX = p.seat[0]; h.spawnY = p.seat[1] + .1; h.spawnZ = p.seat[2]; g.toast("You are well rested, and " + p.site.name + " is your home now"); })); l.add(new Choice.Answer("I only came to say hello", "", null, Hud.GOLD, () -> m.act(Gesture.WAVE))); g.menu.choice.ask(m, title(m, p), "The gate knows you, " + you + ". So does the kitchen. What can " + p.site.name + " do for you?", l); return true; }
        int have = h.bag.count(id); boolean first = !is(p, "asked"); mark(p, "asked"); if (first) g.delve.note(p.site.name, title(m, p) + " asked for " + n + " " + name + ". " + w[2] + ".");
        if (have >= n) l.add(new Choice.Answer("Here they are: " + n + " " + name, "Hand them over", new Items.Stack(id, n), Hud.TEAL, () -> { h.bag.take(id, n); mark(p, "friend"); Items.Stack gift = Loot.prize(new Random(p.site.seed * 5L + g.seed), g.rnd.nextInt(4) == 0 ? Rarity.LEGENDARY : Rarity.VERY_RARE, 4); if (h.bag.room(gift)) { h.bag.add(gift); g.hud.got(gift); } else g.drop(gift, m.m.x(), m.m.y() + 1, m.m.z(), 0, 2, 0); g.pay(32 + Math.floorMod(p.site.seed, 28), m.m.x(), m.m.y() + 1, m.m.z()); h.growth.gain(120); m.feel(Face.Feel.GLAD, 5); m.act(Gesture.BOW); g.hud.banner("Friend of " + p.site.name, "There is always a bed for you behind these walls"); g.goal("friend"); g.sound.ui("goal", .7, 1); }));
        l.add(new Choice.Answer(have >= n ? "Not yet" : "I will see what I can do", have >= n ? "You need them yourself for now" : "You have " + have + " of " + n + " " + name, null, Hud.GOLD, () -> m.act(Gesture.NOD)));
        g.menu.choice.ask(m, title(m, p), (first ? "Welcome to " + p.site.name + ". You look like somebody who comes back from places. " : "Back again, " + you + ". ") + w[2] + ".\nBring me " + n + " " + name + ", and you will not leave with empty hands.", l); return true;
    }
    private static String title(Mob m, Place p) { return m.name + " of " + p.site.name; }
}
