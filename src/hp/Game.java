package hp;

import static hp.Blocks.*;
import static org.lwjgl.glfw.GLFW.*;

import engine.anim.*;
import engine.audio.Audio;
import engine.combat.*;
import engine.core.*;
import engine.gfx.*;
import engine.phys.Body;
import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.zip.*;

/** The running game: one world with its player, creatures, dropped items and shots, plus day and night, goals and saving. */
public final class Game {
    public static final int TITLE = 0, LOADING = 1, PLAY = 2;
    private final Air air = new Air(this); public final Window win; public final Renderer R; public final Jobs jobs; public final Cast cast; public final Gear gear; public final Audio sound; public final Fx fx; public final Camera cam; public final Sky sky; public final Options opt = new Options(); public final Path home;
    public World world; public Space space; public Player player; final Openings openings = new Openings(); public final ArrayList<Mob> mobs = new ArrayList<>(); /** Lets Rust think for them. */ final Minds minds = new Minds(this); public final Harvest harvest; public final Build build; public final Decor decor = new Decor(this); /** Furniture that does something. */ public final Home rooms = new Home(this); public final Menu menu; public final Hud hud; public final Random rnd = new Random();
    public int state = TITLE, day = 1, hints = 1, seed; public boolean creative, peaceful, fly, jumped; public double time = .32, clock, playTime; public Mob talking; public String name = "World"; public double loadShare;
    /** Contents of chests and furnaces by position. */ public final HashMap<Long, Bag> chests = new HashMap<>(); public final HashMap<Long, Furnace> furnaces = new HashMap<>();
    public final HashSet<String> done = new HashSet<>(); public final HashSet<Integer> visited = new HashSet<>(); final HashMap<Long, Integer> lostFolk = new HashMap<>(); /** What is left in the shops visited: see Shop.state. */ final HashMap<Long, int[]> shops = new HashMap<>(); /** Ways being searched for, some cells each frame. */ final ArrayDeque<Route> routes = new ArrayDeque<>(); public final int[] kills = new int[Actor.Kind.values().length];
    private double slowF = 1, slowT, spawnT, flash, fadeT = -1, saveT, echo, caveNow; /** Seconds the fight around the hero still counts. */ public double battle; private Runnable atFade; public float fade; private final double[] flashAt = new double[3]; private boolean first = true;
    public static final class Furnace { public final Bag slots = new Bag(3); public double burn, burnMax, work; }
    /** Something that lies on the ground. Its numbers lie in a record, which Rust reads and writes as well, see items.rs. */
    public static final class Drop {
        public Items.Stack s; private final Body body = new Body(Body.things); final long rec = body.at;
        public double x() { return Body.number(rec, 0); } public double x(double v) { return Body.number(rec, 0, v); }
        public double y() { return Body.number(rec, 1); } public double y(double v) { return Body.number(rec, 1, v); }
        public double z() { return Body.number(rec, 2); } public double z(double v) { return Body.number(rec, 2, v); }
        public double vx() { return Body.number(rec, 3); } public double vx(double v) { return Body.number(rec, 3, v); }
        public double vy() { return Body.number(rec, 4); } public double vy(double v) { return Body.number(rec, 4, v); }
        public double vz() { return Body.number(rec, 5); } public double vz(double v) { return Body.number(rec, 5, v); }
        public double age() { return Body.number(rec, 6); } public double age(double v) { return Body.number(rec, 6, v); }
        public double spin() { return Body.number(rec, 7); } public double spin(double v) { return Body.number(rec, 7, v); }
        boolean rest() { return Body.is(rec, 9); } boolean rest(boolean v) { return Body.is(rec, 9, v); }
        /** Only to be looked at. */ boolean show() { return Body.is(rec, 10); } boolean show(boolean v) { return Body.is(rec, 10, v); }
        /** 0 lying, 1 hovering above the ground. */ public double lift() { return Body.number(rec, 8); } public double lift(double v) { return Body.number(rec, 8, v); }
    }
    private static final class Shot { boolean barbed; int tip; Actor by; double x, y, z, vx, vy, vz, dmg, life, grav; int gem; Items.Tool tool; boolean rock, heavy, web; }
    public final ArrayList<Drop> drops = new ArrayList<>(); private final ArrayList<Shot> shots = new ArrayList<>(); public final ArrayList<double[]> numbers = new ArrayList<>();
    /** The place behind such a key. */ static int[] at(long k) { return new int[]{(int) (k >> 34) << 6 >> 6, (int) (k & 255), (int) (k >> 8 & 0x3ffffff) << 6 >> 6}; }
    /** Small kindnesses, see Ease. */ final Ease ease = new Ease(this);
    public static long key(int x, int y, int z) { return (x & 0x3ffffffL) << 34 | (z & 0x3ffffffL) << 8 | y & 255; }

    boolean temporarySettings;
    public Game(Window w, Quality q, Path home, boolean audio) {
        this(w,q,home,audio,(n,s)->{});
    }
    Game(Window w, Quality q, Path home, boolean audio, java.util.function.BiConsumer<Integer,String> progress) {
        progress.accept(14,"Preparing the renderer");
        win = w; this.home = home; Store.in(Path.of(System.getProperty("hp.made", home.resolve("made").toString()))); jobs = new Jobs(); R = new Renderer(q); R.resize(w.w, w.h); fx = R.fx; cam = R.cam; sky = R.sky; opt.load(home.resolve("options.txt")); Key.read(opt.keys); R.ui.words = Key::words; 
        progress.accept(32,"Starting sound");
        sound = new Audio(audio); sound.musicPreferences(home.resolve("hidden-tracks.txt")); if (audio) Sounds.load(jobs, sound); if (System.getProperty("cubic") == null) Blocks.look(opt.blocks);
        progress.accept(40,"Loading terrain and materials");
        Textures.install(R);
        progress.accept(52,"Preparing the interface");
        Art.gui(R.ui);
        progress.accept(60,"Loading models and textures");
        Gear.prepare(R);
        progress.accept(75,"Preparing characters and equipment");
        cast = new Cast(jobs);
        progress.accept(81,"Furnishing settlements"); System.arraycopy(cast.faceRects, 0, R.faceRects, 0, 64); gear = new Gear(R); gear.cast = cast; harvest = new Harvest(this); build = new Build(this); hud = new Hud(this); atlas = new Atlas(); R.ui.picture2 = atlas.tex; caverns = new Caverns(this); R.ui.picture3 = caverns.tex; menu = new Menu(this); sky.seaLevel = SEA - .12f; fx.solid = (x, y, z) -> world != null && world.solidAt(x, y, z);
    }

    // ------------------------------------------------------------ opening, saving and closing worlds
    public Path saves() { return home.resolve("worlds"); }
    /** Starts a world that exists on disk, or a new one when there is no save under that name. */
    public void open(String name, int seed, boolean creative, boolean titleOnly) { open(name, seed, Lands.WILD, creative, titleOnly); }
    /** The kind of world this is. */ public Lands lands = Lands.WILD; public final ArrayList<Boat> boats = new ArrayList<>(); /** Explored squares of the map. */ public final HashSet<Long> known = new HashSet<>(); public Atlas atlas; /** Goal set on the map, or null. */ public double[] mark; public Planet.State here; public String region = "";
    public void open(String name, int seed, Lands lands, boolean creative, boolean titleOnly) {
        close(); this.name = name; this.seed = seed; this.lands = lands; this.creative = creative; Path f = saves().resolve(name); DataInputStream in = null;
        // The generator travels with the seed in the atomically replaced player header.
        // v2-v4 worlds retain their original marker semantics even on subsequent saves.
        Gen.Generation generation=Gen.Generation.newest();
        if(!titleOnly && !Files.exists(f.resolve("player.dat")) &&
                (Files.exists(f.resolve("world.dat")) || Files.exists(f.resolve("player.tmp")) || Files.exists(f.resolve("frontier.v1"))))
            throw new IllegalStateException("Incomplete save. Restore player.dat before opening this world.");
        try { if (!titleOnly && Files.exists(f.resolve("player.dat"))) { in = new DataInputStream(new BufferedInputStream(new GZIPInputStream(Files.newInputStream(f.resolve("player.dat"))))); int kind = in.readInt(); if (kind == LIBRARY) kind = in.readInt(); wornPlaces = kind == 0x48505032 ? 5 : 6; counted = kind >= 0x48505034; if (kind < 0x48505032 || kind > 0x48505036 && kind != REALMS) throw new IOException("unknown save format"); this.seed = in.readInt(); this.lands = Lands.of(in.readInt()); this.creative = in.readBoolean();
            if(kind<0x48505035) generation=Files.exists(f.resolve("frontier.v1")) ? Gen.Generation.FRONTIER : Gen.Generation.CLASSIC;
            else if(kind==0x48505035) generation=Gen.Generation.ECOLOGY;
            else generation=kind==REALMS ? Gen.Generation.REALMS : Gen.Generation.WILDS;
            if(generation==Gen.Generation.REALMS && !Core.on) throw new IOException("this world needs hpcore.dll, which is missing or cannot be used; the world itself is unharmed");
        } } catch (IOException e) {
            if(in!=null) try { in.close(); } catch(IOException close) { e.addSuppressed(close); }
            throw new UncheckedIOException("Could not safely identify the world generator for "+name,e);
        }
        world = new World(this.seed, this.lands, R, jobs, generation);
        if(in!=null) try { before(f); } catch(UncheckedIOException e) {
            try { in.close(); } catch(IOException close) { e.addSuppressed(close); }
            close();
            throw e;
        }
        boats.clear(); known.clear(); mark = null; here = null; region = ""; space = new Space(world); time = .33; day = 1; double[] sp = world.main.findSpawn(); player = new Player(this, sp[0], 200, sp[1]); fly = false; player.a.m.y(Math.max(world.main.column(sp[0], sp[1], new Gen.Col()).h, SEA) + 3); player.spawnY = -1;
        if (in != null) try { load(in); decor.load(f); rooms.load(f); pets.load(f); } catch (IOException e) { close(); throw new UncheckedIOException("Could not safely load " + name,e); } else if (!titleOnly) kit();
        cam.x = player.a.m.x(); cam.y = player.a.m.y() + 2; cam.z = player.a.m.z(); cam.yaw = player.yaw; state = titleOnly ? TITLE : LOADING; loadShare = 0; first = in == null; R.cut(); hud.clear();
    }
    private void kit() { if (creative) { int[] ids = {P_OAK, BR_STONE, ROOF_RED, PLASTER, GLASS, LANTERN}; player.bag.add(new Items.Stack(new Items.Tool(Items.Type.SWORD, 5, 3, 2))); player.bag.add(new Items.Stack(new Items.Tool(Items.Type.RIFLE, 5, 3, 1))); player.bag.add(new Items.Stack(new Items.Tool(Items.Type.PICK, 5, 3, 1))); for (int i : ids) player.bag.add(new Items.Stack(i, 99)); player.bag.add(new Items.Stack(Items.GLIDER, 1)); } else { player.bag.add(new Items.Stack(Items.BERRIES, 5)); player.bag.add(new Items.Stack(TORCH, 6)); } }
    public void close() { choir.clear(); gossip.clear(); later.clear(); if (world != null) { List<Chunk> were = List.copyOf(world.all()); world.close(); R.newScene(); for (Chunk c : were) { R.vox.forget(c.cx, c.cz); R.vox.dropLights(c.cx, c.cz); } Arrays.fill(R.mask, (byte) 0); R.maskDirty = true; } world = null; space = null; weather = null; weatherOf = null; todo.clear(); openings.clear(); quietSpawn=50; mobs.clear(); drops.clear(); shots.clear(); numbers.clear(); chests.clear(); furnaces.clear(); decor.clear(); rooms.clear(); pets.clear(); done.clear(); visited.clear(); lostFolk.clear(); shops.clear(); routes.clear(); Arrays.fill(ways, null); voices.clear(); town = null; watch.clear(); delve.clear(); heights.clear(); places.clear(); road.clear(); marks.clear(); caverns.clear(); quests.clear(); leaves.clear(); renown.clear(); harvest.saplings.clear(); build.on = false; talking = null; Arrays.fill(kills, 0); playTime = 0; slowT = 0; fadeT = -1; fade = 0; R.hurt = 0; R.grey = 0; }
    public void save() {
        if (world == null || state != PLAY) return; Path f = saves().resolve(name);
        try { Files.createDirectories(f); if(world.shared.generation==Gen.Generation.FRONTIER) Files.writeString(f.resolve("frontier.v1"),"1"); Bag.library = false; world.save(f.resolve("world.dat")); decor.save(f); rooms.save(f); pets.save(f); Path t = f.resolve("player.tmp"); try (DataOutputStream o = new DataOutputStream(new BufferedOutputStream(new GZIPOutputStream(Files.newOutputStream(t))))) { store(o); } Files.move(t, f.resolve("player.dat"), StandardCopyOption.REPLACE_EXISTING, StandardCopyOption.ATOMIC_MOVE); for (String s : BEFORE) if (!Files.exists(f.resolve(s))) Files.write(f.resolve(s), List.of()); Files.write(f.resolve("about.txt"), List.of("day=" + day, "mode=" + (creative ? "Creative" : "Survival"), "minutes=" + (int) (playTime / 60), "seed=" + seed, "style=" + lands.ordinal())); } catch (IOException e) { Log.error("could not save", e); hud.toast("Saving failed: " + e.getMessage()); }
    }
    /** Reads what was built. The first time a world from before there were lairs is opened, notes where, so that none lands on it. */
    private void before(Path f) {
        try {
            if (Files.exists(f.resolve("world.dat"))) world.load(f.resolve("world.dat")); List<Set<Long>> past = new ArrayList<>(); for (int i = 0; i < BEFORE.length; i++) { past.add(built(f.resolve(BEFORE[i]))); } world.shared.past(past.get(0), past.get(1));
        } catch (IOException e) { throw new UncheckedIOException("Could not load terrain for "+name,e); }
    }
    /** What had been built before there were lairs, and before there were villages of lizard folk. */ private static final String[] BEFORE = {"before.txt", "before2.txt"};
    private Set<Long> built(Path q) throws IOException { HashSet<Long> l = new HashSet<>(); if (Files.exists(q)) { for (String s : Files.readAllLines(q)) if (!s.isBlank()) l.add(Long.parseLong(s.trim())); return l; } l.addAll(world.edited()); List<String> t = new ArrayList<>(); for (long k : l) t.add(Long.toString(k)); Files.write(q, t); return l; }
    /** Stands before the number of the world when an older world holds blocks of the material library, so that versions which do not know them refuse it instead of misreading it. */ private static final int LIBRARY = 0x48505037; /** Worlds with the settlements, ruins and deep places of core/src/realm. */ static final int REALMS = 0x48505038;
    private void store(DataOutputStream file) throws IOException {
        ByteArrayOutputStream all = new ByteArrayOutputStream(); DataOutputStream o = new DataOutputStream(all); content(o); o.flush(); if (!world.shared.wilds && (world.library || Bag.library)) file.writeInt(LIBRARY); all.writeTo(file);
    }
    private void content(DataOutputStream o) throws IOException {
        Actor a = player.a; o.writeInt(world.shared.realms ? REALMS : world.shared.wilds ? 0x48505036 : world.shared.ecology ? 0x48505035 : 0x48505034); o.writeInt(seed); o.writeInt(lands.ordinal()); o.writeBoolean(creative); o.writeDouble(a.m.x()); o.writeDouble(a.m.y()); o.writeDouble(a.m.z()); o.writeDouble(player.yaw); o.writeDouble(player.pitch); o.writeDouble(Math.max(1, a.hp())); o.writeDouble(player.spawnX); o.writeDouble(player.spawnY); o.writeDouble(player.spawnZ); o.writeInt(player.slot); o.writeDouble(time); o.writeInt(day); o.writeDouble(playTime); player.bag.write(o);
        o.writeInt(chests.size()); for (var e : chests.entrySet()) { o.writeLong(e.getKey()); e.getValue().write(o); } o.writeInt(furnaces.size()); for (var e : furnaces.entrySet()) { o.writeLong(e.getKey()); e.getValue().slots.write(o); o.writeDouble(e.getValue().burn); o.writeDouble(e.getValue().burnMax); o.writeDouble(e.getValue().work); }
        o.writeInt(done.size()); for (String s : done) o.writeUTF(s); o.writeInt(visited.size()); for (int v : visited) o.writeInt(v); o.writeInt(lostFolk.size()); for (var e : lostFolk.entrySet()) { o.writeLong(e.getKey()); o.writeInt(e.getValue()); } o.writeInt(kills.length); for (int k : kills) o.writeInt(k); o.writeInt(harvest.saplings.size()); for (double[] s : harvest.saplings) for (double v : s) o.writeDouble(v); o.writeInt(player.a.f.weapon.style); o.writeInt(boats.size()); for (Boat b : boats) { o.writeDouble(b.x); o.writeDouble(b.y); o.writeDouble(b.z); o.writeDouble(b.yaw); } o.writeInt(known.size()); for (long k : known) o.writeLong(k); o.writeBoolean(mark != null); if (mark != null) { o.writeDouble(mark[0]); o.writeDouble(mark[1]); } o.writeInt(shops.size()); for (var e : shops.entrySet()) { o.writeLong(e.getKey()); o.writeInt(e.getValue().length); for (int v : e.getValue()) o.writeInt(v); } o.writeInt(renown.size()); for (var e : renown.entrySet()) { o.writeLong(e.getKey()); o.writeInt(e.getValue()); } delve.write(o); marks.write(o); caverns.write(o); quests.write(o); leaves.write(o); player.write(o); o.writeDouble(player.growth.ep); player.trinkets.write(o);
    }
    /** How many places for worn things the save being read knows: shields came later. */ private int wornPlaces = 6; /** Whether it says how many kinds of creatures it counts: older ones stop at the dragon. */ private boolean counted = true;
    private void load(DataInputStream i) throws IOException {
        try (i) { Actor a = player.a; a.m.x(i.readDouble()); a.m.y(i.readDouble()); a.m.z(i.readDouble()); player.yaw = i.readDouble(); player.pitch = i.readDouble(); a.hp(i.readDouble()); player.spawnX = i.readDouble(); player.spawnY = i.readDouble(); player.spawnZ = i.readDouble(); player.slot = i.readInt(); time = i.readDouble(); day = i.readInt(); playTime = i.readDouble(); player.bag.readInto(i);
        int n = i.readInt(); for (int k = 0; k < n; k++) { long q = i.readLong(); Bag b = new Bag(27); b.readInto(i); chests.put(q, b); } n = i.readInt(); for (int k = 0; k < n; k++) { long q = i.readLong(); Furnace f = new Furnace(); f.slots.readInto(i); f.burn = i.readDouble(); f.burnMax = i.readDouble(); f.work = i.readDouble(); furnaces.put(q, f); } n = i.readInt(); for (int k = 0; k < n; k++) done.add(i.readUTF()); n = i.readInt(); for (int k = 0; k < n; k++) visited.add(i.readInt()); n = i.readInt(); for (int k = 0; k < n; k++) { long q = i.readLong(); lostFolk.put(q, i.readInt()); } n = counted ? i.readInt() : Actor.Kind.DRAGON.ordinal() + 1; for (int k = 0; k < n; k++) { int v = i.readInt(); if (k < kills.length) kills[k] = v; } n = i.readInt(); for (int k = 0; k < n; k++) harvest.saplings.add(new double[]{i.readDouble(), i.readDouble(), i.readDouble(), i.readDouble()}); i.readInt(); n = i.readInt(); for (int k = 0; k < n; k++) { Boat b = new Boat(i.readDouble(), 0, 0); b.y = i.readDouble(); b.z = i.readDouble(); b.yaw = i.readDouble(); boats.add(b); } n = i.readInt(); for (int k = 0; k < n; k++) known.add(i.readLong()); if (i.readBoolean()) mark = new double[]{i.readDouble(), i.readDouble()}; n = i.readInt(); for (int k = 0; k < n; k++) { long q = i.readLong(); int[] v = new int[i.readInt()]; for (int e = 0; e < v.length; e++) v[e] = i.readInt(); shops.put(q, v); } n = i.readInt(); for (int k = 0; k < n; k++) { long q = i.readLong(); renown.put(q, i.readInt()); } delve.read(i); marks.read(i); caverns.read(i); quests.read(i); leaves.read(i); player.read(i, wornPlaces); try { player.growth.ep = i.readDouble(); try { player.trinkets.read(i); } catch (EOFException e) { /* a world from before there were trinkets */ } } catch (EOFException e) { /* a world from before there were Enchantment Points: past lessons count */ player.growth.ep = 40 * (player.growth.level - 1); } }
    }

    // ------------------------------------------------------------ one frame
    /** For tests: the world goes on but nothing is drawn. */ public boolean blind; private boolean noHud; /** For pictures: hides the display. */ public void hud(boolean on) { noHud = !on; }
    public void frame(double real) {
        if(player!=null) player.bag.deposit();
        clock += real; double dt = Math.min(real, .05); frame = 0; if (slowT > 0) { slowT -= real; dt *= slowF; } R.resize(win.w, win.h); boolean paused = state == PLAY && menu.pauses(); peaceful = creative || opt.difficulty == 0;
        if (menu.settings.catching == null && Key.SCREEN.hit(win)) { R.q.fullscreen = !R.q.fullscreen; win.fullscreen(R.q.fullscreen); } if (menu.settings.catching == null && Key.FPS.hit(win)) opt.showFps = !opt.showFps; menu.input();
        if (state == TITLE) { time = .30 + .06 * Math.sin(clock * .02); double r = 42 + 4*Math.sin(clock*.028), a = clock * .016, x = player.a.m.x(), z = player.a.m.z(); cam.x = x + Math.sin(a) * r; cam.z = z - Math.cos(a) * r; double y = world.ready(cam.x, cam.z) ? Math.max(SEA + 1, world.floor(cam.x, H - 6, cam.z)) + 17 : player.a.m.y() + 19; cam.y += (y - cam.y) * Math.min(1, dt * .8); cam.yaw = a + Math.PI + .55; cam.pitch = -.19 + .032*Math.sin(clock*.049); cam.fov = Math.toRadians(60); cam.roll = 0; }
        else if (state == LOADING) load(); else if (!paused) simulate(dt, !menu.isOpen() && fadeT < 0 && !marks.away());
        world.update(cam.x, cam.z, state == PLAY ? 12 << 20 : 64 << 20); air(paused ? 0 : dt); if (fadeT >= 0) { fadeT += real; fade = (float) (fadeT < .7 ? fadeT / .7 : Math.max(0, 1 - (fadeT - 1.0) / .8)); if (fadeT > .8 && atFade != null) { atFade.run(); atFade = null; } if (fadeT > 1.8) { fadeT = -1; fade = 0; } }
        if (blind) return; gear.ready(menu.isOpen() ? 9 : 2); menu.portrait(real); fx.windX = Math.cos(sky.windDir) * sky.wind * 1.25; fx.windZ = Math.sin(sky.windDir) * sky.wind * 1.25; fx.begin(cam, paused ? 0 : dt); if (state == PLAY) scene(dt); R.fade = fade > 0 ? fade : -marks.veil(); R.ui.begin(win.w, win.h, Math.max(.5f, win.h / 1080f * opt.uiScale)); if (!noHud) hud.draw(real); menu.draw(real); R.frame(real); sound.master = opt.master; sound.effects = opt.effects; sound.music = opt.music; sound.listener(cam.x, cam.y, cam.z, cam.yaw, echo); sound.update(real);
    }
    private void load() {
        int r = 4, n = 0, ok = 0, cx = (int) Math.floor(player.a.m.x()) >> 5, cz = (int) Math.floor(player.a.m.z()) >> 5; for (int z = -r; z <= r; z++) for (int x = -r; x <= r; x++) if (x * x + z * z <= r * r + 1) { n++; Chunk c = world.chunk(cx + x, cz + z); if (c != null && c.obj >= 0) ok++; } loadShare = ok / (double) n; cam.x = player.a.m.x(); cam.z = player.a.m.z(); if (ok < n) return;
        if (player.spawnY < 0) { double y = world.floor(player.a.m.x(), H - 6, player.a.m.z()); player.a.m.y(Math.max(y, SEA + .8) + .05); player.spawnX = player.a.m.x(); player.spawnY = player.a.m.y(); player.spawnZ = player.a.m.z(); } state = PLAY; cast.bodies(); menu.close(); win.capture(true); R.cut(); saveT = 0; fadeT = 1.0; if (first) hud.banner("Hollowpeak", creative ? "Build whatever you like" : "The mountains are waiting"); for (int i = 0; i < 40; i++) spawn();
    }
    /** Length of this frame in the world, 0 while it stands still. */ double frame;
    private void simulate(double dt, boolean active) { frame = dt;
        playTime += dt; time += dt / 1200 * (1 + 45 * hurry * hurry); hurry = Math.max(0, hurry - dt * .5); if (time >= 1) { time -= 1; day++; /* old grudges fade */ renown.replaceAll((k, v) -> v < 0 ? v + 1 : v); } saveT += dt; if (saveT > 120) { saveT = 0; save(); } if (active) keys(); player.update(dt, active); for (Boat b : boats) if (b != player.boat && Math.abs(b.x - player.a.m.x()) + Math.abs(b.z - player.a.m.z()) < 160) b.update(this, dt, 0, 0, false, false); if (player.a.dead() && player.a.dieAge() > 2.2 && fadeT < 0 && !menu.isOpen()) menu.open(Menu.DEAD, false); build.control(dt, active && !player.a.dead());
        for (int i = todo.size() - 1; i >= 0; i--) { Object[] o = todo.get(i); double t = (double) o[0] - dt; o[0] = t; if (t <= 0) { todo.remove(i); ((Runnable) o[1]).run(); } } magic.update(dt); fluids.update(this,dt); double theirs = magic.still > 0 ? dt * .06 : dt; Collection<Actor> targets = new ArrayList<>(); targets.add(player.a); for (Mob m : mobs) if (m.civil() || Tame.own(m)) targets.add(m); int foes = 0;
        for (int i = mobs.size() - 1; i >= 0; i--) { Mob m = mobs.get(i); double d = Math.hypot(m.m.x() - player.a.m.x(), m.m.z() - player.a.m.z()); if (m.left() || d > (m.kind == Actor.Kind.FOLK ? 170 : m.march != null ? 210 : m.foe() ? 95 : 130) || m.dead() && m.dieAge() > m.rest() + 2 || !m.dead() && peaceful && m.foe()) { mobs.remove(i); continue; } if (!world.ready(m.m.x(), m.m.z())) continue; double own = Tame.own(m) ? dt : theirs; if(m.emerging()>0) {
                m.emerging(Math.max(0,m.emerging()-own*.75));
                if(rnd.nextDouble()<own*20) fx.burst(Fx.CHUNK,3,m.m.x(),m.m.y()+.1,m.m.z(),.36,1.5,.06,.5,0xff825639,0,7);
                m.animate(own); continue;
            }
            m.update(own); m.animate(own); if ((m.civil() || Tame.own(m)) && m.target() != null) m.strikes(List.of(m.target())); if (m.foe()) { m.strikes(targets); if (m.target() instanceof Mob o && o.foe()) m.strikes(List.of(o)); if (m.target() == player.a && d < 24 && !m.dead()) foes++; } }
        Separation.resolve(this); pets.update(dt); choir.update(dt); Fallen.tidy(this); decor.update(); rooms.update(dt); battle = foes > 0 ? 3 : battle - dt; harvest.update(dt); watch.update(dt); delve.update(dt); heights.update(dt); places.update(dt); road.update(dt); marks.update(dt); quietSpawn=Math.max(0,quietSpawn-dt); shelter = Math.max(0, shelter - dt); caverns.update(dt); voices.update(dt, caveNow); world.main.isles.gusts(this, dt); player.growth.update(dt); player.perks.update(dt); player.lore.update(dt); search(); items(dt); fly(dt, theirs); if(creative)player.replenish(); for (Furnace f : furnaces.values()) smelt(f, dt); spawnT -= dt; if (spawnT < 0) { spawnT = .4; spawn(); folk(); discover(); Fiend.breathe(this); } for (int i = numbers.size() - 1; i >= 0; i--) { double[] q = numbers.get(i); q[4] += dt; q[1] += dt * (1.1 - q[4]); if (q[4] > .9) numbers.remove(i); }
        R.hurt = (float) Math.max(player.a.hurt() * .8, player.a.dead() ? .7 : player.a.hp() < 5 ? .22 + .08 * Math.sin(clock * 5) : 0); R.grey += ((player.a.dead() ? .8f : slowT > 0 ? .35f : 0) - R.grey) * (float) Math.min(1, dt * 6); if (talking != null && (talking.dead() || talking.dist(player.a) > 6)) { talking = null; if (menu.screen == Menu.TRADE) menu.close(); }
    }
    /** Dungeons: who is left, what stands open, what was read. */ public final Delve delve = new Delve(this); /** What the hero promised to people. */ public final Quests quests = new Quests(this); /** The long story. */ public final Leaves leaves = new Leaves(this);
    /** Gates, alarm and raids of the town around the hero. */ public final Watch watch = new Watch(this); /** At this standing a town's guards attack on sight. */ public static final int OUTLAW = -6; /** What each town thinks of the hero, see Settle.key. */ public final HashMap<Long, Integer> renown = new HashMap<>(); public int renown(Town.Site s) { return renown.getOrDefault(Settle.key(s.x, s.z), 0); } public void renown(Town.Site s, int add) { renown.merge(Settle.key(s.x, s.z), add, (a, b) -> Math.max(-15, Math.min(30, a + b))); }
    /** Spells in flight and at work. */ public final Magic magic = new Magic(this);
    private final FluidEffects fluids = new FluidEffects(); private final ArrayList<Object[]> todo = new ArrayList<>(); /** Runs something a moment later, in game time. */ public void later(double t, Runnable r) { todo.add(new Object[]{t, r}); }
    /** Adds a moving light for this frame at a world position. */ public void light(double x, double y, double z, double r, double g, double b, double reach) { R.glow(x - cam.x, y - cam.y, z - cam.z, r, g, b, reach); }
    /** Somebody is after the hero. */ public boolean fighting() { return battle > 0; }
    /** How lucky the player is in finding good things. */ public double luck() { return player.luck(); }
    private double windAt; private double lastSpace = -9; private void keys() { if (player.riding.mounted()) return; if (Key.BUILD.hit(win)) build.toggle(); if (creative && Key.JUMP.hit(win)) { if (clock - lastSpace < .28) { fly = !fly; hud.toast(fly ? "Flying" : "Walking"); player.a.m.vy(0); } lastSpace = clock; } }

    // ------------------------------------------------------------ sky, light and sound of the place
    public Weather weather; private World weatherOf; final Tunes tunes = new Tunes(this); final Voices voices = new Voices(this);
    final Gossip gossip = new Gossip(this); /** Work done elsewhere hands its results over here, and they are picked up between frames. */ final java.util.concurrent.ConcurrentLinkedQueue<Runnable> later = new java.util.concurrent.ConcurrentLinkedQueue<>();
    /** Those of a town who were struck down today and lie at the healer's until morning, as in Chunk.npcs. */ List<int[]> missing(Town t) { List<int[]> l = new ArrayList<>(2); if (!lostFolk.isEmpty()) for (int[] n : t.folk()) { Integer d = lostFolk.get(key(n[0], n[1], n[2])); if (d != null && day <= d && d < Integer.MAX_VALUE) l.add(n); } return l; }
    private void air(double dt) {
        sky.set(time); double[] l = state == PLAY || state == TITLE ? world.light(cam.x, cam.y, cam.z) : new double[]{1, 0, 0}; double cave = state == TITLE ? 0 : 1 - Math.min(1, l[0] * 1.5); caveNow += (cave - caveNow) * Math.min(1, dt * 2.2); sky.cave = (float) caveNow; echo = caveNow * .8; if (weatherOf != world) { weatherOf = world; weather = new Weather(world, R); } weather.update(day + time, dt); boolean under = state != LOADING && space.medium(cam.x, cam.y, cam.z) == 1; sky.underwater = under; float lake = world.level((int) Math.floor(cam.x), (int) Math.floor(cam.z)); sky.seaLevel = under && lake > 0 ? lake : SEA - .12f; sky.wind = (float) (1 + .35 * Math.sin(clock * .07)); if (dt > 0) R.sky.clock += 0;
        Actor a = player.a; R.player[0] = (float) (a.m.x() - cam.x); R.player[1] = (float) (a.m.y() - cam.y); R.player[2] = (float) (a.m.z() - cam.z); float[] h = R.held; h[3] = 0; Items.Stack s = player.held(); flash -= dt; if (state == PLAY && flash > 0) { h[0] = 3.4f; h[1] = 2.3f; h[2] = 1.1f; h[3] = 13; R.heldPos[0] = (float) (flashAt[0] - cam.x); R.heldPos[1] = (float) (flashAt[1] - cam.y); R.heldPos[2] = (float) (flashAt[2] - cam.z); } else if (state == PLAY && s != null && (s.tool != null && s.tool.gem == 4 || Blocks.block(s.id) && Math.max(EMW[s.id], EMC[s.id]) > 7)) { boolean cool = s.tool != null || EMC[s.id] > EMW[s.id]; h[0] = cool ? 1.2f : 3.6f; h[1] = cool ? 2.9f : 2.1f; h[2] = cool ? 2.8f : .95f; h[3] = 16; double[] p = a.hand(0, 1); R.heldPos[0] = (float) (p[0] - cam.x); R.heldPos[1] = (float) (p[1] + .3 - cam.y); R.heldPos[2] = (float) (p[2] - cam.z); }
        R.select[3] = -1; if (state == PLAY && player.look != null && !build.on && !menu.isOpen() && !player.a.dead() && player.look.t < 40 && showSelect()) { R.select[0] = (float) (player.look.x + .5 - cam.x); R.select[1] = (float) (player.look.y + .5 - cam.y); R.select[2] = (float) (player.look.z + .5 - cam.z); R.select[3] = (float) player.progress; }
        if (state == PLAY) air.update(dt, caveNow); tunes.update(dt, caveNow, under, weather.murmur, weather.roar);
    }
    private boolean showSelect() { Items.Stack s = player.held(); return s == null || s.tool == null || s.tool.type.digs(); }

    // ------------------------------------------------------------ drawing
    private void scene(double dt) {
        world.main.isles.streaks(this); if (!player.hidden()) player.draw(); for (Mob m : mobs) m.draw(false); treads(); marks.draw(); glider(); for (Boat b : boats) { double bx = b.x - cam.x, by = b.y - cam.y, bz = b.z - cam.z; if (bx * bx + bz * bz > 220 * 220) continue; double[] q = Q.mul(Q.axis(0, 1, 0, b.yaw), Q.euler(b.pitch(), 0, b.lean)); gear.hold(gear.item(Items.BOAT), bx, by, bz, q, 1, 0); if (b.sail > .08 && !gear.item(Items.BOAT).own) gear.hold(gear.item(Items.SAIL), bx, by, bz, q, 1, 0); } Look: for (Drop d : drops) { double x = d.x() - cam.x, y = d.y() - cam.y, z = d.z() - cam.z; if (x * x + y * y + z * z > 60 * 60) continue Look; double bob = d.lift() * (.22 + .055 * Math.sin(clock * 1.9 + d.spin())); float shine = (float) (.10 + .04 * Math.sin(clock * 2.2 + d.spin())); Gear.Look l = gear.of(d.s); double sz = d.s.tool != null ? .75 : Blocks.block(d.s.id) ? .34 : .36; double[] q = Q.euler(d.s.tool != null ? -.5 : 0, clock * .75 + d.spin(), 0); gear.draw(l, x, y + .16 + bob, z, q, sz, 0, -1, shine); if (d.s.n > 1) gear.draw(l, x + .09, y + .24 + bob, z + .06, q, sz * .92, 0, -1, shine); int rq = Rarity.of(d.s).ordinal(); if (rq == 0) fx.flash(d.x(), d.y() + .18 + bob, d.z(), (Blocks.block(d.s.id) ? .60 : .40) + .04 * Math.sin(clock * 2.6 + d.spin()), 0x26fff0cc, 1.1); if (rq > 0) { double pu = .85 + .15 * Math.sin(clock * 2.6 + d.spin()); fx.flash(d.x(), d.y() + .16 + bob, d.z(), (.34 + rq * .13) * pu, (24 + rq * 22) << 24 | Rarity.at(rq).color, 1.2 + rq * .8); } if (d.rest() && fx.has("Loot Glow") && rnd.nextDouble() < dt * 2.5) fx.floor("Loot Glow", d.x(), d.y() - .12, d.z(), .38 + rq * .06, rnd.nextDouble() * 6, .9, 0x70000000 | Rarity.at(rq).color & 0xffffff, 1.5); if (rq > 1 && d.rest() && fx.has("Loot Beam") && rnd.nextDouble() < dt * 2.5) fx.between("Loot Beam", new double[]{d.x(), d.y() - .1, d.z()}, new double[]{d.x(), d.y() + 1.4 + rq * .5, d.z()}, .28, .9, 0x80000000 | Rarity.at(rq).color & 0xffffff, 2); if (rq > 1 && d.rest()) { int c = Rarity.at(rq).color; double hi = .9 + rq * .7, pu = .8 + .2 * Math.sin(clock * 3 + d.spin()); for (int k = 0; k < 4; k++) beam(d.x(), d.y() + hi * k / 4, d.z(), d.x(), d.y() + hi * (k + 1) / 4, d.z(), .05 + rq * .012, (int) (110 * pu * (1 - k / 4.0)) << 24 | c, 2 + rq); if (rnd.nextDouble() < dt * (3 + rq * 3)) fx.add(fx.or("Gem Glint", Fx.STAR), d.x() + rnd.nextGaussian() * .2, d.y() + .1, d.z() + rnd.nextGaussian() * .2, 0, .7 + rnd.nextDouble(), 0, .09, 1, 0xff000000 | c, 5, 0, .5); if (rq > 2) light(d.x(), d.y() + .5, d.z(), (c >> 16 & 255) / 160.0, (c >> 8 & 255) / 160.0, (c & 255) / 160.0, 5); } }
        for (Shot s : shots) if(s.tip!=0) {
            double[] dir=Q.mul(Q.axis(0,1,0,Math.atan2(s.vx,s.vz)),Q.axis(1,0,0,-Math.atan2(s.vy,Math.hypot(s.vx,s.vz))));
            gear.draw(gear.item(s.tip),s.x-cam.x,s.y-cam.y,s.z-cam.z,dir,.85,0,-1);
        } else if (s.web) { gear.draw(gear.item(Items.SILK), s.x - cam.x, s.y - cam.y, s.z - cam.z, Q.euler(clock * 5, clock * 7, 0), .34, 0, -1); beam(s.x - s.vx * .05, s.y - s.vy * .05, s.z - s.vz * .05, s.x, s.y, s.z, .03, 0xc0f4f4ff, 2); } else if (s.rock) gear.draw(gear.item(COBBLE), s.x - cam.x, s.y - cam.y, s.z - cam.z, Q.euler(clock * 9, clock * 7, 0), .26, 0, -1); else { double l = Math.sqrt(s.vx * s.vx + s.vy * s.vy + s.vz * s.vz), k = Math.min(2.6, l * .022) / l; beam(s.x - s.vx * k, s.y - s.vy * k, s.z - s.vz * k, s.x, s.y, s.z, .022, s.gem == 2 ? 0xd0ff8a40 : s.gem == 3 ? 0xd080c8ff : 0xd0ffe6a0, 5); }
        if (!player.morph.active() && player.held() != null && player.held().tool == null && !build.on && !player.a.dead() && !player.hidden() && !player.inside() && !player.climbing && !player.gliding) { Items.Stack h = player.held(); double[] p = player.a.hand(0, 1), q = player.a.pose.held(0), o = Q.rot(q, 0, .02, .13); if(h.id==Items.BOW) Bow.held(this,player,p[0]-cam.x,p[1]-cam.y,p[2]-cam.z,Q.mul(Q.axis(0,1,0,Math.PI-player.yaw),Q.axis(1,0,0,-player.pitch)),1,0,0);
        else gear.draw(gear.of(h), p[0] + o[0] - cam.x, p[1] + o[1] - cam.y, p[2] + o[2] - cam.z, q, Blocks.block(h.id) ? .24 : .26, 0, -1); }
        if (player.lock != null) { Actor o = player.lock; double r = o.m.w() + .25; fx.add(Fx.RING, o.m.x(), o.m.y() + .08, o.m.z(), 0, 0, 0, r * .8, .09, 0x90000000 | player.lockTint() & 0xffffff, 2, 0, 0); } build.draw(); if (!menu.isOpen()) player.ghost(); decor.draw(clock); Furniture.draw(this); magic.draw(dt); player.sparkle(dt); player.perks.draw();
    }
    private void glider() { if (!player.gliding) return; Actor a = player.a; double[] l = a.hand(1, 1), r = a.hand(0, 1), q = Q.mul(Q.axis(0, 1, 0, a.yaw()), Q.euler(-.10, 0, -a.f.travel.turn * .3)); gear.hold(gear.item(Items.GLIDER), (l[0] + r[0]) / 2 - cam.x, (l[1] + r[1]) / 2 - cam.y, (l[2] + r[2]) / 2 - cam.z, q, 1.15, 0); }
    void beam(double x0, double y0, double z0, double x1, double y1, double z1, double w, int col, double glow) { double dx = x1 - x0, dy = y1 - y0, dz = z1 - z0, cx = x0 - cam.x, cy = y0 - cam.y, cz = z0 - cam.z, sx = dy * cz - dz * cy, sy = dz * cx - dx * cz, sz = dx * cy - dy * cx, l = Math.sqrt(sx * sx + sy * sy + sz * sz) + 1e-9; w /= l; sx *= w; sy *= w; sz *= w; fx.quad(new double[]{x0 - sx * .3, y0 - sy * .3, z0 - sz * .3}, new double[]{x0 + sx * .3, y0 + sy * .3, z0 + sz * .3}, new double[]{x1 + sx, y1 + sy, z1 + sz}, new double[]{x1 - sx, y1 - sy, z1 - sz}, col, Fx.GHOST, glow); }

    // ------------------------------------------------------------ items on the ground
    /** The map of the caves. */ public final Caverns caverns;
    /** Marks on the map, tombstones, and travelling to them. */ public final Marks marks = new Marks(this);
    /** Brings the animals along when the hero has jumped somewhere. */ public final Tame.All pets = new Tame.All(this); /** Songs of the villages. */ public final Choir choir = new Choir(this); void pets(Actor a) { for (Mob m : mobs) if (Tame.own(m) && (m.tame == null || !m.tame.stay)) { m.m.x(a.m.x() + 1.2); m.m.y(a.m.y()); m.m.z(a.m.z() + .8); m.target(null); } }
    /** Travellers and thieves. */ public final Road road = new Road(this);
    /** Castles, towers, inns and other buildings that stand alone. */ public final Places places = new Places(this);
    /** What happens on the highest summits. */ public final Heights heights = new Heights(this);
    /** Lets a thing hover here for this moment, only to be looked at. */ void show(Items.Stack s, double x, double y, double z) { for (Drop d : drops) if (d.show() && d.s == s) { d.age(0); d.y(y); return; } Drop d = drop(s, x, y, z, 0, 0, 0); d.show(true); }
    public Drop drop(Items.Stack s, double x, double y, double z, double vx, double vy, double vz) { Drop d = new Drop(); d.s = s; d.x(x); d.y(y); d.z(z); d.vx(vx); d.vy(vy); d.vz(vz); d.spin(rnd.nextDouble() * 6); drops.add(d); return d; }
    /** Drops an amount of money as gems whose colours show their worth. */
    public void pay(int n, double x, double y, double z) { for (int v : Peso.split(n)) drop(new Items.Stack(Items.PESO, v), x, y, z, rnd.nextGaussian() * 1.5, 3.4 + rnd.nextDouble() * 1.6, rnd.nextGaussian() * 1.5); }
    /** The hero takes what fits. True when some of it is left. */
    boolean got(Drop d) { int was = d.s.n, left = player.bag.add(d.s); if (left < was) { Items.Stack g = d.s.copy(was - left); g.tool = d.s.tool; hud.got(g); found(Rarity.of(g)); sound.ui(d.s.id == Items.PESO ? "coin" : "pickup", .35, .95 + rnd.nextDouble() * .3); picked(d.s.id); } if (left <= 0) return false; d.s.n = left; return true; }
    void burnt(Drop d) { fx.burst(Fx.SPARK, 8, d.x(), d.y(), d.z(), .1, 2, .1, .5, 0xffff9040, 3, 3); }
    private void items(double dt) {
        double reach = 3.6 + player.perks.of(Perk.Bonus.REACH) + Charm.MAGNET.step * player.charm(Charm.MAGNET); if (minds.items(dt, reach)) return; // items.rs does the same: change both
        Actor a = player.a; for (int i = drops.size() - 1; i >= 0; i--) { Drop d = drops.get(i); d.age(d.age() + dt); if (d.show()) { if (d.age() > .3) drops.remove(i); continue; } if (d.age() > 420) { drops.remove(i); continue; } if (!world.ready(d.x(), d.z())) continue; double dx = a.m.x() - d.x(), dy = a.m.y() + .8 - d.y(), dz = a.m.z() - d.z(), r = Math.sqrt(dx * dx + dy * dy + dz * dz); boolean pull = !a.dead() && d.age() > .45 && r < reach && player.bag.room(d.s);
            if (pull) { double k = 11 / Math.max(r, .3); d.vx(d.vx() + (dx * k - d.vx()) * Math.min(1, dt * 12)); d.vy(d.vy() + (dy * k - d.vy()) * Math.min(1, dt * 12)); d.vz(d.vz() + (dz * k - d.vz()) * Math.min(1, dt * 12)); d.rest(false); if (r < .55 && !got(d)) { drops.remove(i); continue; } }
            else { d.vy(d.vy() - 18 * dt); int m = space.medium(d.x(), d.y() + .1, d.z()); if (m == 1) { d.vy(d.vy() + 26 * dt); d.vy(d.vy() * .92); d.vx(d.vx() * .97); d.vz(d.vz() * .97); } else if (m == 2) { burnt(d); drops.remove(i); continue; } } double nx = d.x() + d.vx() * dt, ny = d.y() + d.vy() * dt, nz = d.z() + d.vz() * dt; if (!pull) { if (world.solidAt(nx, d.y() + .12, d.z())) { d.vx(d.vx() * (-.3)); nx = d.x(); } if (world.solidAt(d.x(), d.y() + .12, nz)) { d.vz(d.vz() * (-.3)); nz = d.z(); } if (world.solidAt(nx, ny, nz)) { if (world.solidAt(nx, d.y() + .02, nz)) ny = d.y() + dt * 2; else ny = d.y(); d.vy(d.vy() < -3 ? -d.vy() * .3 : 0); double f = StrictMath.exp(-dt * 9); d.vx(d.vx() * f); d.vz(d.vz() * f); d.rest(true); } else d.rest(false); } d.lift(d.lift() + ((d.rest() && !pull ? 1 : 0) - d.lift()) * Math.min(1, dt * 3.2)); d.x(nx); d.y(ny); d.z(nz); if (d.y() < -10) drops.remove(i); }
        for (int i = 0; i < drops.size(); i++) { Drop d = drops.get(i); if (d.show() || !d.rest() || d.s.tool != null || d.s.id == Items.PESO) continue; for (int j = drops.size() - 1; j > i; j--) { Drop e = drops.get(j); if (e.rest() && e.s.same(d.s) && d.s.n + e.s.n <= d.s.max() && Math.abs(d.x() - e.x()) + Math.abs(d.y() - e.y()) + Math.abs(d.z() - e.z()) < 1.2) { d.s.n += e.s.n; d.age(Math.min(d.age(), e.age())); drops.remove(j); } } }
    }
    /** The hero is delighted about precious finds. */ private void found(Rarity q) { Actor a = player.a; if (q.ordinal() >= 2) voices.remark("loot"); if (q.ordinal() < 2 || battle > 0) return; if (q.ordinal() == 2) a.feel(engine.anim.Face.Feel.GLAD, 2); else { a.act(q == Rarity.LEGENDARY ? engine.anim.Gesture.CHEER : engine.anim.Gesture.ADMIRE); a.feel(engine.anim.Face.Feel.JOY, 2.6); } }
    private void picked(int id) { if (id == Items.DIAMOND_GEM) goal("diamond"); if (id == Items.PESO) goal("coin"); }
    /** What is in a chest; one of the world that nobody opened yet is filled now. */ Bag chest(int x, int y, int z) { return chests.computeIfAbsent(key(x, y, z), k -> { Bag b = new Bag(27); int v=world.get(x,y,z);
        if ((v & PLACED) == 0) {
            if ((v&255)==CHEST) Loot.chest(this,b,x,y,z);
            else if (Openings.storage(v)) {
                Random r=new Random(seed*31L+k);
                int[] loot=switch (v&255) {
                    case Props.BARREL,Props.SACKS -> new int[]{Items.APPLE,Props.WHEAT,Props.CARROT,Items.BERRIES,Props.CABBAGE};
                    case Props.COFFIN -> new int[]{Items.BONES,Items.PESO,Items.COALS};
                    default -> new int[]{Items.BREAD,Items.PESO,Items.COALS,Items.STICK,Items.FEATHER,Items.APPLE};
                };
                for(int j=0,n=r.nextInt(4);j<n;j++) b.add(new Items.Stack(loot[r.nextInt(loot.length)],1+r.nextInt(3)));
            }
        } return b; }); }
    void spill(int x, int y, int z) { Bag b = chest(x, y, z); chests.remove(key(x, y, z)); if (b != null) for (Items.Stack s : b.s) if (s != null) drop(s, x + .5, y + .5, z + .5, rnd.nextGaussian(), 3, rnd.nextGaussian()); } void spillFurnace(int x, int y, int z) { Furnace f = furnaces.remove(key(x, y, z)); if (f != null) for (Items.Stack s : f.slots.s) if (s != null) drop(s, x + .5, y + .5, z + .5, rnd.nextGaussian(), 3, rnd.nextGaussian()); }
    private void smelt(Furnace f, double dt) { Items.Stack in = f.slots.s[0], fu = f.slots.s[1], out = f.slots.s[2]; int to = in == null || in.tool != null ? 0 : Items.smelt(in.id); boolean can = to != 0 && (out == null || out.id == to && out.n < out.max()); if (f.burn > 0) f.burn = Math.max(0, f.burn - dt); if (can && f.burn <= 0 && fu != null && Items.fuel(fu.id) > 0) { f.burn = f.burnMax = Items.fuel(fu.id) * 4; if (--fu.n <= 0) f.slots.s[1] = null; f.slots.changes++; } if (can && f.burn > 0) { f.work += dt / 3.4; if (f.work >= 1) { f.work = 0; int made = rnd.nextDouble() < player.perks.of(Perk.Bonus.OVEN) ? 2 : 1; if (out == null) f.slots.s[2] = new Items.Stack(to, made); else out.n = Math.min(out.max(), out.n + made); if (--in.n <= 0) f.slots.s[0] = null; f.slots.changes++; if (to >= Items.COPPER_BAR && to <= Items.GOLD_BAR) goal("smelt"); } } else f.work = Math.max(0, f.work - dt); }

    // ------------------------------------------------------------ shots
    public void shoot(Actor by, Items.Tool t, Gun gun, double[] at, boolean aim, double moving) {
        double[] m = by.muzzle; double ox = m[0], oy = m[1], oz = m[2]; if (world.solidAt(ox, oy, oz)) { ox = by.m.x(); oy = by.m.y() + 1.4; oz = by.m.z(); } double dx = at[0] - ox, dy = at[1] - oy, dz = at[2] - oz, l = Math.sqrt(dx * dx + dy * dy + dz * dz); if (l < 1.2) { dx = cam.fx(); dy = cam.fy(); dz = cam.fz(); l = 1; } dx /= l; dy /= l; dz /= l; boolean mine = by == player.a; double cone = gun.cone(aim, mine && player.perks.has(Perk.SLINGER) ? 0 : moving); int pellets = gun.pellets + (mine && t.type == Items.Type.SCATTER ? 2 * player.perks.n(Perk.BUCKSHOT) : 0);
        for (int i = 0; i < pellets; i++) { Shot s = new Shot(); double c = cone * Math.sqrt(rnd.nextDouble()), q = rnd.nextDouble() * 6.283, ux = -dz, uz = dx, ul = Math.hypot(ux, uz) + 1e-9; ux /= ul; uz /= ul; double wx = dy * uz, wy = dz * ux - dx * uz, wz = -dy * ux, a = Math.cos(q) * c, b = Math.sin(q) * c; s.by = by; s.x = ox; s.y = oy; s.z = oz; s.vx = (dx + ux * a + wx * b) * gun.speed; s.vy = (dy + wy * b) * gun.speed; s.vz = (dz + uz * a + wz * b) * gun.speed; s.dmg = t.weapon.damage * (by == player.a ? Skill.shot(player.stats) : 1); s.gem = t.gem; s.tool = t; s.life = gun.range / gun.speed; s.heavy = t.type == Items.Type.SCATTER; shots.add(s); }
        fx.add(Fx.STAR, ox + dx * .1, oy + dy * .1, oz + dz * .1, by.m.vx(), by.m.vy(), by.m.vz(), .42, .07, 0xffffe8a0, 6, 0, 0); fx.burst(Fx.PUFF, 3, ox + dx * .2, oy + dy * .2, oz + dz * .2, .05, .7, .16, .5, 0x80d8d4cc, 0, -.4); fx.burst(Fx.SPARK, 5, ox, oy, oz, .02, 4, .035, .16, 0xffffc060, 5, 0); flash = .06; flashAt[0] = ox; flashAt[1] = oy; flashAt[2] = oz; sound.at(t.type == Items.Type.PISTOL ? "shot_pistol" : t.type == Items.Type.SCATTER ? "shot_scatter" : "shot_rifle", ox, oy, oz, 1, .96 + rnd.nextDouble() * .08); for (Mob o : mobs) if (!o.dead() && o.dist(by) < 30 && (o.kind == Actor.Kind.DEER || o.kind == Actor.Kind.SHEEP || o.kind == Actor.Kind.HEN)) o.provoked(by);
    }
    void arrow(Actor a,double[] at,int tip,double power) {
        double x=a.m.x(),y=a.m.y()+a.m.h()*.78,z=a.m.z(),dx=at[0]-x,dy=at[1]-y,dz=at[2]-z;
        double speed=18+power*40, t=Math.max(.01,Math.sqrt(dx*dx+dy*dy+dz*dz)/speed);
        rock(a,x,y,z,dx/t,dy/t+Math.min(.55,t)*4.9,dz/t);
        Shot s=shots.get(shots.size()-1);
        s.rock=false; s.tip=tip; s.dmg=(3+power*12)*Skill.shot(player.stats)*(1+.18*player.perks.n(Perk.FLETCHER));
        sound.at("slice",x,y,z,.75,1.5);
    }
    public void rock(Actor by, double x, double y, double z, double vx, double vy, double vz) { Shot s = new Shot(); s.by = by; s.x = x; s.y = y; s.z = z; s.vx = vx; s.vy = vy; s.vz = vz; s.grav = 9.8; s.life = 4; s.dmg = 2.5 * foeDamage(); s.rock = true; shots.add(s); }
    /** Silk thrown by a spider: it sticks to whoever it hits. */ void web(Actor by, double x, double y, double z, double vx, double vy, double vz) { web(by,x,y,z,vx,vy,vz,false); }
    void web(Actor by,double x,double y,double z,double vx,double vy,double vz,boolean barbed){ rock(by,x,y,z,vx,vy,vz); Shot s=shots.getLast(); s.web=true; s.barbed=barbed; s.dmg=barbed?9:1; }
    private void fly(double mine, double theirs) {
        for (int i = shots.size() - 1; i >= 0; i--) { Shot s = shots.get(i);
            if(s.by instanceof Mob && !s.by.canAttackHero()){shots.remove(i);continue;}
            double dt = s.by == player.a ? mine : theirs; double t = Math.min(dt, s.life); s.life -= dt; s.vy -= s.grav * dt; double[] p = {s.x, s.y, s.z}, q = {s.x + s.vx * t, s.y + s.vy * t, s.z + s.vz * t}; double sp = Math.sqrt(s.vx * s.vx + s.vy * s.vy + s.vz * s.vz), len = sp * t, ux = s.vx / sp, uy = s.vy / sp, uz = s.vz / sp; if (len < 1e-6 || s.life <= 0) { if (s.life <= 0) shots.remove(i); continue; } if (!s.rock && fx.has("Arrow Trail")) fx.streak("Arrow Trail", s.x, s.y, s.z, ux, uy, uz, 1.1, .07, .10, 0x90f0f4ff, .8);
            Space.Ray r = space.ray(p[0], p[1], p[2], ux, uy, uz, len, false); double best = r == null ? 1 : r.t / len; Actor who = null; Hits.Hit hit = null; for (int k = -1; k < mobs.size(); k++) { Actor o = k < 0 ? player.a : mobs.get(k); if (o == s.by || o.dead() || !hostile(s.by, o)) continue; double cx = o.m.x() - p[0], cy = o.m.y() + o.m.h() / 2 - p[1], cz = o.m.z() - p[2], along = Math.max(0, Math.min(len, cx * ux + cy * uy + cz * uz)), ex = cx - ux * along, ey = cy - uy * along, ez = cz - uz * along, rr = o.m.h() + 1; if (ex * ex + ey * ey + ez * ez > rr * rr) continue; Hits.Hit h = Hits.test(o.pose, o.model.scale * o.scale(), o.mask(), p, q, s.rock ? .14 : .035); if (h != null && h.t < best) { best = h.t; hit = h; who = o; } }
            if (who != null) { if (who.f != null && who.f.safe > 0) { dodged(who, s.by); } else { Actor.Blow b = new Actor.Blow(); b.by = s.by; b.at = hit; b.damage = s.dmg; double hl = Math.hypot(ux, uz) + 1e-6; b.dx = ux / hl; b.dz = uz / hl; b.dy = .2; b.push = s.heavy ? 1.6 : s.rock ? 2.5 : 1.1; b.sever = s.heavy ? 1.1 : .55; b.gem = s.gem; b.tool = s.tool; b.bullet = true; b.heavy = false; who.take(b);
                if(s.tip==Items.FIRE_ARROW) who.burning(Math.max(who.burning(),3));
                if(s.tip==Items.ICE_ARROW) who.frozen(Math.max(who.frozen(),2));
                if(s.tip==Items.VENOM_ARROW && who.kind!=Actor.Kind.GOLEM && who.kind!=Actor.Kind.BONELING) who.venom(s.by,5);
                if (s.web) { if(s.barbed)who.bleeding(4); who.webbed(4); fx.burst(Fx.STAR, 14, who.m.x(), who.m.y() + who.m.h() * .5, who.m.z(), .4, 1, .12, .8, 0xffe8ecff, 1, 0); if (who == player.a && done.add("web")) toast("You are caught in a web. Dodge with [dodge] to tear it"); } if (s.by == player.a) { struck(who, b); hud.hit(b.at.part == 1); } sound.at("hit", hit.x, hit.y, hit.z, .8, 1.25); } shots.remove(i); continue; }
            if (r != null) { int id = Blocks.what(r.v); fx.burst(Fx.CHUNK, s.rock ? 9 : 5, r.px, r.py, r.pz, .04, 2.6, .05, .5, Harvest.color(id), 0, 11); fx.burst(Fx.PUFF, 2, r.px, r.py, r.pz, .03, .5, .22, .45, Harvest.color(id) & 0xffffff | 0x80000000, 0, 0); if (!s.rock && Items.toolFor(id) == 1) fx.burst(Fx.SPARK, 3, r.px, r.py, r.pz, .02, 3, .03, .2, 0xffffe0a0, 4, 6); if (id == GLASS) harvest.breakAt(r.x, r.y, r.z, null, false); sound.at(Items.toolFor(id) == 1 ? "ricochet" : Harvest.digSound(id), r.px, r.py, r.pz, .5, .9 + rnd.nextDouble() * .4); shots.remove(i); continue; } if (space.medium(q[0], q[1], q[2]) == 1) { fx.burst(Fx.SPARK, 8, q[0], q[1] + .3, q[2], .05, 2.5, .08, .4, 0xffcfeef8, .7, 9); shots.remove(i); continue; } s.x = q[0]; s.y = q[1]; s.z = q[2]; }
    }

    // ------------------------------------------------------------ what fighters ask the game
    /** The nearest lair of a great creature: x, z, or null. */ public double[] lairNear(double x, double z) { return places.nearest(x, z); }
    public boolean hostile(Actor a, Actor b) {
        if (a == b || b==player.a && a instanceof Mob && !a.canAttackHero()) return false; if (a == player.a) return b instanceof Mob m && m.life != null && m.life.place != null /* the lizard folk defend themselves */ || !b.civil() && !(Tame.own(b)); if (Tame.own(a)) return b instanceof Mob m && m.fair() && !b.civil();
        if (a.foe()) return b == player.a && !creative && !player.trinkets.king(a) || b.civil() || Tame.own(b) || a instanceof Mob m && b instanceof Mob o && (m.rivals(o) || m.target() == o || o.target() == m); return b.foe() || a instanceof Mob m && m.target() == b && !(b instanceof Mob o && o.civil() && m.civil());
    }
    public double foeDamage() { return new double[]{0, .52, .94, 1.35}[opt.difficulty]; } public double dist(Actor o) { return o.dist(player.a); } public void shake(double v) { player.shake(v); } public void slow(double f, double t) { slowF = f; slowT = t; }
    private final EnumSet<Materials.Body> advised = EnumSet.noneOf(Materials.Body.class); /** Once per kind of body: why the blows barely hurt. */ void advise(Materials.Body b) { if (advised.add(b)) toast(Materials.advice(b)); }
    private final Gen.Col climate = new Gen.Col(); private double climateX = 1e9, climateZ; /** Climate at a place: -1 frozen, 0 mild, 1 desert. */ public double warmth(double x, double z) { if (Math.abs(x - climateX) + Math.abs(z - climateZ) > 12) { climateX = x; climateZ = z; world.main.land(x, z, climate); } return climate.T; }
    /** Night, or deep enough that no daylight comes in. */ public boolean darkAt(Actor a) { return sky.day < .3 || world.light(a.m.x(), a.m.y() + 1, a.m.z())[0] < .25; }
    /** Everybody's feet and every body on the ground press the grass aside. */
    private void treads() {
        R.untread(); for (Mob m : mobs) if (!m.dead()) { if (m.m.ground()) R.tread(m.m.x() - cam.x, m.m.y() - cam.y, m.m.z() - cam.z, .35 + m.m.w() * 1.3, false); }
            else for (Actor.Limp l : m.limps) { double[] c = l.r.centre(); double r = .30 + m.m.w() * .75; if (l != m.limps.get(0)) { R.tread(c[0] - cam.x, c[1] - cam.y - .1, c[2] - cam.z, .34, true); continue; } R.tread(c[0] - cam.x, c[1] - cam.y - .1, c[2] - cam.z, r, true); int n = m.model.rig.size(), h = m.model.rig.find("head"), f = m.model.rig.find("footL"); if (h >= 0) { double[] p = l.p.wp[h]; R.tread(p[0] - cam.x, p[1] - cam.y - .1, p[2] - cam.z, r * .9, true); } if (f >= 0) { double[] p = l.p.wp[f]; R.tread(p[0] - cam.x, p[1] - cam.y - .1, p[2] - cam.z, r * .9, true); } }
    }
    /** kind: 0 plain, 1 head hit, 2 the weapon suits the target, 3 it does not. */ public void number(double x, double y, double z, double v, int kind) { numbers.add(new double[]{x + rnd.nextGaussian() * .15, y, z + rnd.nextGaussian() * .15, v, 0, kind}); }
    public void struck(Actor o, Actor.Blow b) { if (b.heavy && !b.bullet && b.tool != null && b.tool.has(Power.WIND) && clock - windAt > .4) { windAt = clock; magic.wind(player.a, b.damage * .7); } hud.target = o; hud.targetT = 5; player.combat = 5; if (b.heavy) shake(.22); else shake(.08); Items.Tool t = b.tool; if (t != null && !b.bullet) player.wear(t, Materials.wear(t, Materials.body(o.kind), false, b.heavy, player.a.m.wet() > .3)); }
    public void dodged(Actor o, Actor by) { if (o == player.a && slowT <= 0) { slow(.28, .9); sound.ui("slowtime", .7, 1); hud.word("Perfect dodge"); player.a.feel(engine.anim.Face.Feel.SMIRK, 1.6); player.a.f.stamina = Math.min(player.a.f.maxStamina, player.a.f.stamina + 25); if (by instanceof Mob m) m.stagger(.7); goal("dodge"); player.perks.dodged(); } }
    public void noticed(Mob m) { sound.at(m.voice(false), m.m.x(), m.m.y() + 1, m.m.z(), .9, 1.15); if (m.dist(player.a) < 40) hud.alert(m); }
    public void killed(Actor a, Actor by) {  if (Tame.own(by)) by = player.a; if (by instanceof Mob w && w.kind.hunter()) w.eat(); if (a instanceof Mob q && q.place != null) places.fallen(q); if (by == player.a && a instanceof Mob m) player.perks.killed(m); if (a instanceof Mob m && m.den != null) delve.fallen(m, by); if (a instanceof Mob q && q.road != null) road.fallen(q, by); if (a.kind == Actor.Kind.FOLK && a instanceof Mob m && m.road == null && m.tame == null) { lostFolk.put(m.npcKey(), day); if (by == player.a && m.town() != null) renown(m.town().site, -5); } if (by == player.a) { if (a instanceof Mob m) quests.killed(m); kills[a.kind.ordinal()]++; if (a instanceof Mob m) player.growth.gain(Growth.foe(m)); if (a.foe()) goal("foe"); if (a.kind == Actor.Kind.GOLEM || a.might() >= 1.5) player.a.act(engine.anim.Gesture.CHEER); else if (a.foe() && battle < 3.1) player.a.feel(engine.anim.Face.Feel.PROUD, 1.4); if (a.kind == Actor.Kind.GOLEM) { goal("golem"); shake(.8); } if (Fiend.is(a.kind) && a.kind != Actor.Kind.SKITTER) goal("fiend"); if (a.kind == Actor.Kind.DRAGON) goal("dragon"); } if (player.lock == a) player.lock = null; }
    void dug(int id, boolean ok, boolean natural) { if (ok && natural) { player.growth.gain(Growth.ore(id)); player.growth.deed(KIND[id] == K_PLANT || KIND[id] == K_LEAF ? .1 : .4); } if (ok && (id == STONE || id == SLATE)) goal("stone"); if (ok && (id == COPPER || id == IRON)) goal("ore"); if (id == DIAMOND && ok) goal("diamond"); }
    public void talk(Mob m) { if (Court.talk(this, m) || heights.talk(m) || places.talk(m) || road.talk(m)) return; trade(m); }
    public void trade(Mob m) { talking = m; menu.greet(m); m.act(m.trust() < 0 ? Gesture.FUME : m.rnd.nextBoolean() ? Gesture.GREET : Gesture.TALK); double after = player.a.person.voiceSet > 0 ? voices.remark("hello") : 0; voices.answer(m,after); player.a.feel(Face.Feel.GLAD, 2.5); menu.open(Menu.TRADE, false); goal("talk"); }
    /** Turns the land into blocks or into smooth ground, as chosen in the options. */ public void look() { if (world != null) { world.look(opt.blocks); R.newScene(); world.remeshAll(); lifted(player.a.m); for (Mob m : mobs) lifted(m.m); } else Blocks.look(opt.blocks); }
    /** Blocks may reach a little higher than the smooth ground did. */ private void lifted(engine.phys.Mover m) {
        double f = world.floor(m.x(), m.y() + 1.2, m.z());
        // On a slope the new block beside the player can intersect one foot.
        // Make room on the original tile before the movement solver lifts the player.
        if (Blocks.CUBIC && m.ground() && m.w()<.49 && Math.abs(f-m.y())<1.05 && !m.free(m.x(),f+.005,m.z())) {
            double bx=Math.floor(m.x()),bz=Math.floor(m.z());
            double x=Math.clamp(m.x(),bx+m.w()+.005,bx+1-m.w()-.005);
            double z=Math.clamp(m.z(),bz+m.w()+.005,bz+1-m.w()-.005);
            if(m.free(x,f+.005,z)) {m.x(x); m.z(z); m.y(f+.005);return;}
        }
        if (f > m.y() && f < m.y() + 1.2) m.y(f);
    }
    public void toast(String s) { hud.toast(s); } public void style(Style s) { hud.style(s); }
    public void sleep(int x, int y, int z) { player.spawnX = x + .5; player.spawnY = y + .7; player.spawnZ = z + .5; goal("bed"); if (time > .23 && time < .72) { toast("You will wake up here. Sleep when it is dark, and you wake up well rested"); return; } for (Mob m : mobs) if (!m.dead() && m.foe() && m.dist(player.a) < 12) { toast("Not while enemies are near"); return; } fadeT = 0; atFade = () -> { if (time > .5) day++; time = .262; player.a.hp(player.a.max()); player.lore.rest(); double cosy = rooms.cosy(x, y, z); player.lore.rested *= cosy; sound.ui("wake", .7, 1); hud.banner("Day " + day, "Well rested for " + Math.round(30 * cosy) + " minutes" + (cosy > 1.55 ? ": a real home" : "")); save(); }; }
    /** Time runs faster while the hero rests on a chair (0 to 1). */ public double hurry;
    /** Seconds left in which nothing can hurt the hero after waking up. */ public double shelter;
    public void respawn() { menu.close(); fadeT = .6; atFade = () -> { Actor a = player.a; a.revive(player.spawnX, player.spawnY + .1, player.spawnZ); marks.woke(); player.perks.clear(); shelter = 9; quietSpawn=35; mobs.removeIf(m -> m.foe() && !m.kind.large() && m.road == null && Math.hypot(m.m.x() - a.m.x(), m.m.z() - a.m.z()) < 30); for (Mob m : mobs) m.target(null); cam.x = a.m.x(); cam.z = a.m.z(); pets(a); if (!marks.graves.isEmpty()) toast("Your things wait at your tombstone. It is marked on the map"); R.cut(); }; }

    // ------------------------------------------------------------ goals: a gentle path for new players
    public static final String[][] GOALS = {{"tree", "Chop down a tree: hold [attack] on its trunk"}, {"bench", "Press [bag] and make planks, then a workbench"}, {"forge", "Place the workbench, [use>] it and forge a tool"}, {"wear", "Put on armor or clothes: [extra]-click them in your bag"}, {"stone", "Mine some stone with a pickaxe"}, {"build", "Press [build] to open quick building"}, {"house", "Raise a room or a blueprint with two clicks"}, {"shapes", "Hold a block and press [shape]: choose its shape"}, {"decor", "Hold something and press [decor]: put it up as decoration"}, {"foe", "Defeat an enemy (at night, or in a cave)"}, {"loot", "Look at a fallen foe and [use.]: take its weapon, armor or clothes"}, {"ore", "Find copper or iron underground"}, {"smelt", "Smelt a bar in a furnace"}, {"village", "Find a village"}, {"talk", "Talk to a villager and trade"}, {"quest", "Promise to help somebody: look for a golden mark"}, {"kept", "Keep a promise"}, {"book", "Take a book from a shelf in a village"}, {"brew", "Brew a potion in a cauldron"}, {"gun", "Forge a pistol or rifle and fire it"}, {"dodge", "Dodge an attack at the last moment ([dodge])"}, {"glide", "Make a glider and leap from a peak"}, {"sail", "Build a boat and set sail"}, {"bed", "Build a bed and set your home"}, {"diamond", "Find a diamond in the deep"}, {"spell", "Find a spell book and learn a spell"}, {"cast", "Cast a spell ([cast])"}, {"enchant", "Make an Enchanter at the workbench and enchant something"}, {"dungeon", "Find an old place: ask the people of a town what they fear"}, {"depths", "Explore a cave and look at its map ([map])"}, {"mark", "Press [mark] to mark a place on your map"}, {"travel", "Travel to a mark: open the map and choose it"}, {"castle", "Find a castle"}, {"road", "Deal with a band of robbers"}, {"view", "Look through the telescope of a watchtower or a lighthouse"}, {"summit", "Climb one of the highest summits: smoke, sparks or a garden show that somebody is there"}, {"read", "Read the old pages in the heart of a dungeon"}, {"keeper", "Defeat the keeper of a dungeon"}, {"peace", "End a town's trouble without a fight"}, {"golem", "Bring down a golem"}, {"lair", "Find the lair of a great creature and face its master"}, {"trinket", "Wear a trinket: great creatures keep them, and so do vaults"}, {"drowse", "Bake drowse bread, and send a creature to sleep with it"}, {"tamed", "Feed a sleeper what it loves, and win a friend"}, {"pet", "Pat an animal that belongs to you"}, {"fiend", "Defeat an ogre, a troll or another great monster"}, {"tribute", "Buy the friendship of a dragon"}, {"dragon", "Defeat a dragon"}};
    public void goal(String id) {
        if(state!=PLAY || !done.add(id))return;
        Achievement a=Achievement.forKey(id);
        if(a!=null){
            boolean pays=!creative && !player.growth.done();
            player.growth.milestone(a.xp());
            hud.earned(a,pays);
            return;
        }
        for(String[] goal:GOALS)if(goal[0].equals(id)){
            player.growth.gain(Growth.GOAL); hud.goal(goal[1]); sound.ui("goal",.4,1);
        }
    }
    public String nextGoal() { for (String[] g : GOALS) if (!done.contains(g[0])) return g[1]; return null; }
    private int lastBiome = -1; private double biomeT;
    private final double[] edge = {0}; private double stateT; private Planet.State entering;
    /** Which state and continent the player is in, and which part of the map is known now. */
    private void whereAmI() {
        double x = player.a.m.x(), z = player.a.m.z(); int r = 3; for (int i = -r; i <= r; i++) for (int j = -r; j <= r; j++) if (i * i + j * j <= r * r + 1) known.add(Atlas.cell(x + i * Atlas.KNOWN, z + j * Atlas.KNOWN)); world.main.land(x, z, climate); climateX = x; climateZ = z; boolean dry = climate.land > .3; region = world.shared.planet.region(x, z, dry ? 1 : -1); Planet.State s = dry ? world.shared.planet.state(x, z, edge) : null;
        if (s != entering) { entering = s; stateT = 0; } else stateT += .4; if (s != null && s != here && stateT > 1.1 && edge[0] > 6) { here = s; hud.banner(s.full(), region); } else if (s == null && stateT > 6 && here != null) { here = null; hud.banner(region, "Open sea"); }
    }
    private void discover() { whereAmI(); int b = world.biome(player.a.m.x(), player.a.m.z()); double[] l = world.light(player.a.m.x(), player.a.m.y() + 1, player.a.m.z()); if (l[0] < .15 && player.a.m.y() < 55) b = 11; if (b == lastBiome) biomeT += .4; else { lastBiome = b; biomeT = 0; } if (b >= 0 && biomeT > 1.6 && visited.add(b)) { hud.banner(Gen.BIOMES[b], "Discovered"); player.growth.find(Growth.LAND); sound.ui("goal", .3, .8); } }

    // ------------------------------------------------------------ who lives where
    /** The village the hero is in, or null. */ public Town town;
    /** Ways are searched beside the game, a few at a time; without pictures everything runs in step. */
    private final Route[] ways = new Route[3]; private static final java.util.concurrent.ExecutorService SCOUTS = java.util.concurrent.Executors.newFixedThreadPool(3, r -> { Thread t = new Thread(r, "scout"); t.setDaemon(true); t.setPriority(Thread.MIN_PRIORITY + 1); return t; });
    private void search() { if (blind) { for (int n = 0; n < 6 && !routes.isEmpty(); n++) routes.poll().run(); return; } for (int i = 0; i < ways.length; i++) if ((ways[i] == null || ways[i].done) && !routes.isEmpty()) { ways[i] = routes.poll(); if (!ways[i].done) SCOUTS.execute(ways[i]); } }
    private void folk() {
        for (Runnable q; (q = later.poll()) != null; ) q.run();
        int pc = (int) Math.floor(player.a.m.x()) >> 5, qc = (int) Math.floor(player.a.m.z()) >> 5; for (int dz = -4; dz <= 4; dz++) for (int dx = -4; dx <= 4; dx++) { Chunk c = world.chunk(pc + dx, qc + dz); if (c == null || c.state != Chunk.READY || c.npcs.length == 0) continue; Town t = null; next: for (int i = 0; i < c.npcs.length; i += Chunk.FOLK) { long k = key(c.npcs[i], c.npcs[i + 1], c.npcs[i + 2]); Integer lost = lostFolk.get(k); if (lost != null) { if (day <= lost) continue; lostFolk.remove(k); } for (Mob m : mobs) if (m.npcKey() == k) continue next; double x = c.npcs[i] + .5, z = c.npcs[i + 2] + .5; if (!world.ready(x, z)) continue; if (t == null) t = world.gen().townAt(x, z, 40); Place deep = t == null ? world.gen().wellAt(x, c.npcs[i + 1], z) : null; /* nobody lives their day down there while no one is near */ if (deep != null && Math.hypot(player.a.m.x() - x, player.a.m.z() - z) > 78) continue; Mob m = Folk.appear(this, c.npcs, i, t, deep, k); if (m != null) mobs.add(m); } }
        Town t = world.gen().townAt(player.a.m.x(), player.a.m.z(), 0); if (t != town) { town = t; if (t != null) { if (done.add("town " + Settle.key(t.site.x, t.site.z))) player.growth.find(Growth.TOWN); goal("village"); hud.banner(t.site.name, renown(t.site) <= OUTLAW ? "You are not welcome here" : t.site.about()); } }
    }
    boolean canRise(Actor.Kind k){return k!=Actor.Kind.BONELING || sky.day<.3;}
    void nightWatch(long site,double distance){
        if(distance<25 && done.add("nightWatch"+site))toast("These dead rise after dark. Return at night to face them.");
    }
    double quietSpawn;
    private void spawn() {
        int herd = 0, foes = 0; for (Mob m : mobs) if (!m.dead() && !(Tame.own(m))) { if (m.foe()) foes++; else if (m.kind != Actor.Kind.FOLK) herd++; } double a = rnd.nextDouble() * 6.283, r = 26 + rnd.nextDouble() * 44, x = player.a.m.x() + Math.sin(a) * r, z = player.a.m.z() + Math.cos(a) * r; if (!world.ready(x, z) || !world.ready(x + 4, z + 4) || !world.ready(x - 4, z - 4)) return; double top = world.floor(x, H - 6, z); boolean night = sky.day < .3 && state == PLAY; int bio = world.biome(x, z);
        boolean soil = top > SEA + .5 && world.id((int) Math.floor(x), (int) Math.floor(top - .3), (int) Math.floor(z)) <= REDROCK, farm = world.main.townAt(x, z, 34) != null;
        if (herd < 14 && !night && rnd.nextInt(3) > 0) { if (soil && rnd.nextInt(farm ? 4 : 7) == 0 && few(true) < 3) { Kin.One o = Kin.of(Wilds.companion(bio, farm, shore(x, top, z), rnd)); if (o != null && o.here()) family(o.of(), o, o.name().equals("Pond Duck") || o.name().equals("Woolly Lamb") ? 2 + rnd.nextInt(2) : 1, x, top, z); } else if (soil) { Actor.Kind k = Wilds.grazer(bio, farm, rnd); group(k, Wilds.herd(k, rnd), x, top, z); } return; }
        if(quietSpawn>0 || peaceful || foes>=1+opt.difficulty*2 || r<36 || rnd.nextInt(4)!=0) return;
        if (soil && !farm && !peaceful && r > 40 && prowling() < Math.max(1,opt.difficulty-1) && rnd.nextInt(night ? 5 : 7) == 0 && !safe(x, z)) { Actor.Kind k = Wilds.hunter(bio, rnd); 
            for (int i = 0; k == Actor.Kind.GATOR && i < 30 && !shore(x, top, z); i++) { /* alligators look for a place at the water */ a = rnd.nextDouble() * 6.283; r = 40 + rnd.nextDouble() * 32; x = player.a.m.x() + Math.sin(a) * r; z = player.a.m.z() + Math.cos(a) * r; top = world.ready(x, z) ? world.floor(x, H - 6, z) : 0; if (!Wilds.swamp(world.biome(x, z)) || top < SEA) top = 0; }
            if (k != null && (k != Actor.Kind.GATOR || top > 0 && shore(x, top, z))) { group(k, Wilds.herd(k, rnd), x, top, z); return; }
        }
        if (peaceful || foes >= 6 + opt.difficulty * 3) return; double y = player.a.m.y() - 14 + rnd.nextDouble() * 26, f = world.floor(x, Math.min(y, top - 6), z); if (f > 3 && f < top - 6 && !delve.holds(x, f + .5, z)) { double[] l = world.light(x, f + .6, z); if (l[0] < .2 && l[1] < .3 && l[2] < .45 && player.a.m.y() < top + 30 && !world.solidAt(x, f + 1.6, z) && space.medium(x, f + .3, z) == 0) { int q = rnd.nextInt(100); if (few(false) < 6 && rnd.nextInt(4) == 0 && family(Wilds.smallBelow(rnd), null, 1 + rnd.nextInt(3), x, f, z) != null) return; Actor.Kind big = seasoned(x, z) && rnd.nextInt(5) == 0 ? Wilds.lurker(f, rnd) : null, k = big != null ? big : f < 34 && q < 8 ? Actor.Kind.GOLEM : night && q < 45 ? Actor.Kind.BONELING : q < 75 ? Actor.Kind.GLOB : Actor.Kind.GRUK; if (k == Actor.Kind.GOLEM || big != null) { if (world.solidAt(x, f + 2.8, z)) return; for (Mob m : mobs) if (m.kind == k) return; } group(k, k == Actor.Kind.GRUK ? 2 : Wilds.pack(k, rnd), x, f, z); return; } }
        if (top <= SEA + .3 || safe(x, z) || world.light(x, top + .6, z)[1] > .3) return;
        if (seasoned(x, z) && r > 38 && rnd.nextInt(night ? 7 : 34) == 0) { Actor.Kind k = Wilds.fiend(bio, night, rnd); if (k != null) { for (Mob m : mobs) if (m.kind == k && !m.dead()) return; if (group(k, Wilds.pack(k, rnd), x, top, z) != null && few(false) < 6) family(k, null, 1 + rnd.nextInt(3), x + 2, top, z + 2); return; } } if (few(false) < 6 && rnd.nextInt(night ? 5 : 12) == 0 && family(Wilds.small(bio, night, shore(x, top, z), rnd), null, 1 + rnd.nextInt(3), x, top, z) != null) return; boolean camp = !night && rnd.nextInt(26) == 0 && r > 45; if (!night && !camp) return; if (night && rnd.nextInt(3) > 0) return; int q = rnd.nextInt(100); Actor.Kind k = camp ? Actor.Kind.GRUK : q < 40 ? Actor.Kind.BONELING : q < 68 ? Actor.Kind.GLOB : Actor.Kind.GRUK; group(k, camp ? 2 : 1, x, top, z);
    }
    /** Villages keep their lamps lit, so monsters stay out. */ private boolean safe(double x, double z) { for (Mob m : mobs) if (m.kind == Actor.Kind.FOLK && Math.hypot(m.m.x() - x, m.m.z() - z) < 34) return true; return Math.hypot(player.spawnX - x, player.spawnZ - z) < 16 || world.main.townAt(x, z, 16) != null; }
    /** For tests: lets animals and monsters appear many times over. */ public void populate(int tries) { for (int i = 0; i < tries; i++) spawn(); }
    /** The great monsters keep away from the place where a journey begins. */ private boolean seasoned(double x, double z) { return player.growth.level >= 4 || Math.hypot(x - home0[0], z - home0[1]) > 420; } private final double[] home0 = {0, 0};
    /** Predators around the hero. */ private int prowling() { int n = 0; for (Mob m : mobs) if (!m.dead() && m.kind.hunter() && !(Tame.own(m)) && m.den == null) n++; return n; }
    /** Is there water within a few steps? */ private boolean shore(double x, double y, double z) { for (int i = 0; i < 16; i++) { double a = i * .3927, r = i % 2 == 0 ? 3 : 7; for (int k = -3; k <= 0; k++) if (world.id((int) Math.floor(x + Math.sin(a) * r), (int) Math.floor(y) + k, (int) Math.floor(z + Math.cos(a) * r)) == WATER) return true; } return false; }
    /** Smaller relatives of the great monsters, or wild companions, around the hero. */ private int few(boolean pals) { int n = 0; for (Mob m : mobs) if (m.kin != null && !m.dead() && m.tame == null && m.den == null && m.kin.pal() == pals) n++; return n; }
    /** Smaller relatives of a great monster: o, or some that have a body. Null when nobody came. */
    public Mob family(Actor.Kind k, Kin.One o, int n, double x, double y, double z) { Mob last = null; for (int i = 0; i < n; i++) { Kin.One q = o != null ? o : Kin.pick(k, rnd); if (q == null) return last; double a = i * 2.4 + rnd.nextDouble(), px = x + Math.sin(a) * i * 1.2, pz = z + Math.cos(a) * i * 1.2; if (!world.ready(px, pz)) continue; double f = world.floor(px, y + 3, pz); if (f < 0 || Math.abs(f - y) > 4) continue; Mob m = Mob.of(this, k, px, f + .05, pz).kin(q); if (!m.m.free(px, f + .3, pz)) continue; mobs.add(m); last = m; } return last; }
    public Mob group(Actor.Kind k, int n, double x, double y, double z) {
        if(!canRise(k))return null;
        Mob m = null; for (int i = 0; i < n; i++) { double px = x + rnd.nextGaussian() * i, pz = z + rnd.nextGaussian() * i; if (!world.ready(px, pz)) continue; double f = world.floor(px, y + 3, pz); if (f < 0 || Math.abs(f - y) > 4) continue; m = Mob.of(this, k, px, f + .05, pz); if (!m.m.free(px, f + .3, pz)) continue; if(k==Actor.Kind.BONELING) {m.emerging(1); if(rnd.nextInt(3)==0)m.risen();} mobs.add(m); } return m; }
}
