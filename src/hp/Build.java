package hp;

import static hp.Blocks.*;
import static org.lwjgl.glfw.GLFW.*;

import engine.core.Window;
import engine.gfx.*;
import java.util.*;

/**
 * Quick building. Two clicks span a floor, a wall, a whole room or a roof; blueprints stand up with one click. Everything is shown as a
 * see-through preview first, foundations reach down to the ground by themselves, and every step can be undone.
 */
public final class Build {
    public static final String[] MODES = {"Block", "Line", "Floor", "Wall", "Room", "Roof", "Blueprint", "Remove"};
    public static final String[] SHAPES = Shapes.NAMES;
    public static final int BLOCK = 0, LINE = 1, FLOOR = 2, WALL = 3, ROOM = 4, ROOF = 5, PLAN = 6, REMOVE = 7;
    private final Game g;
    public boolean on; public int mode = ROOM, shape, height = 4, turn, plan, mat = P_OAK; public String info = ""; public boolean enough = true;
    private int[] start, cursor; private Space.Ray hit; private int dir = 3; private boolean wide;
    private ArrayList<int[]> cells = new ArrayList<>(); private final ArrayList<double[][]> faces = new ArrayList<>(); private String shown = "";
    private final ArrayDeque<int[]> queue = new ArrayDeque<>(); private int batch; private double tick; private Undo current; private int total;
    private static final class Undo { final ArrayList<int[]> old = new ArrayList<>(); final ArrayList<int[]> paid = new ArrayList<>(); }
    private final ArrayDeque<Undo> undo = new ArrayDeque<>();
    Build(Game g) { this.g = g; }

    /** The voxel for a material in a shape. dir is where the builder looks: 0 +x, 1 -x, 2 +z, 3 -z. top puts slabs and stairs upside down. */
    public static int voxel(int id, int shape, int dir, boolean top) { return voxel(id, shape, dir, new double[]{1.6, -1.6, 3.1, .1}[dir], top, null, null); }
    /** The same with the exact place of a click, see Shapes.form. */
    static int voxel(int id, int shape, int dir, double yaw, boolean top, double[] p, double[] n) {
        if (id >= LIB0) return form(id, shape == 1 || shape == 2 || shape == 5 ? Shapes.form(shape, dir, yaw, false, p, n) : S_CUBE); int k = KIND[id]; if (Props.is(id)) return Props.at(id, dir); if (k == K_PLANT || k == K_FIX || id == BENCH || id == FURNACE || id == CHEST || id == BED) return id; if (shape == 7 && id < 30) return id; return id | Shapes.form(shape, dir, yaw, top, p, n) << 8 | (id < 30 ? PLACED : 0);
    }
    /** What a click makes of the chosen shape in cell x, y, z. */
    static int clicked(int id, int shape, double yaw, Space.Ray r, int x, int y, int z) { int dir = Math.abs(Math.sin(yaw)) > Math.abs(Math.cos(yaw)) ? (Math.sin(yaw) > 0 ? 0 : 1) : Math.cos(yaw) > 0 ? 3 : 2; double[] p = {r.px - x, r.py - y, r.pz - z}; for (int i = 0; i < 3; i++) p[i] = Math.max(0, Math.min(1, p[i])); boolean flat = r.smooth || KIND[r.v & 255] == K_PLANT; return voxel(id, shape, dir, yaw, !flat && (r.ny < 0 || r.ny == 0 && r.py - Math.floor(r.py) > .5), p, flat ? new double[]{0, 1, 0} : new double[]{r.nx, r.ny, r.nz}); }
    static boolean building(int id) { return id > 0 && block(id) && Items.DEF[id] != null && (KIND[id] == K_CUBE || KIND[id] == K_SMOOTH) && id != BENCH && id != FURNACE && id != CHEST && id != BED; }
    /** Building materials the player has (all of them in creative mode). */
    public List<Integer> materials() { ArrayList<Integer> l = new ArrayList<>(); if (g.creative) { for (int i = P_OAK; i <= COBBLE; i++) if (building(i)) l.add(i); for (int i = 1; i < 30; i++) if (building(i)) l.add(i); for (int i = LIB0; i < IDS; i++) if (building(i)) l.add(i); } else for (Items.Stack s : g.player.bag.s) if (s != null && s.tool == null && building(s.id) && !l.contains(s.id)) l.add(s.id); return l; }

    public void toggle() { on = !on; start = null; if (on) { Items.Stack h = g.player.held(); if (h != null && building(h.id)) mat = h.id; else { List<Integer> l = materials(); if (!l.isEmpty() && !l.contains(mat)) mat = l.get(0); } g.goal("build"); } g.sound.ui("open", .5, on ? 1 : .8); shown = ""; }
    void next(int d) { List<Integer> l = materials(); if (l.isEmpty()) return; mat = l.get(Math.floorMod(l.indexOf(mat) + d, l.size())); shown = ""; }

    void control(double dt, boolean active) {
        place(dt); if (!on) return; Window w = g.win; Player p = g.player;
        if (active) {
            for (int i = 0; i < MODES.length; i++) if (Key.slot(i).hit(w)) { mode = i; start = null; g.sound.ui("click", .4, 1); } int wh = (int) Math.signum(Key.turn(w));
            if (wh != 0) { if (Key.EXTRA.held(w)) next(-wh); else if (mode == PLAN) plan = Math.floorMod(plan - wh, Blueprint.ALL.length); else if (mode == WALL || mode == ROOM) height = Math.max(1, Math.min(24, height + wh)); else next(-wh); g.sound.ui("click", .25, 1.2); }
            if (Key.SHAPE.hit(w)) { if (mode == PLAN || mode == ROOF) { turn = (turn + 1) & 3; wide = !wide; g.sound.ui("click", .4, 1.1); } else if (mode < ROOM) { g.menu.chooser.open(); return; } } if (Key.UNDO.hit(w)) undo();
            if ((Key.LOCK.hit(w) || Key.PICK.hit(w)) && hit != null) { int id = what(hit.v); if (building(id)) mat = id; }
        }
        aim(); plan(); if (!active) return;
        if (Key.USE.hit(w)) { if (start != null) start = null; else if (hit != null) { int id = hit.v & 255; if (KIND[id] == K_CUBE || (hit.v & PLACED) != 0 || KIND[id] == K_FIX) take(List.of(new int[]{hit.x, hit.y, hit.z})); } }
        if (Key.ATTACK.hit(w) && cursor != null) { boolean two = mode != BLOCK && mode != PLAN; if (two && start == null) { start = cursor.clone(); g.sound.ui("click", .5, .9); } else commit(); } else if (mode == BLOCK && Key.ATTACK.held(w) && cursor != null && (hold += dt) > .16) { hold = 0; commit(); } if (!Key.ATTACK.held(w)) hold = -.15;
    }
    private double hold;

    /** Finds the cell under the crosshair. Once the first corner is set, the second one stays on the same level. */
    private void aim() {
        Camera c = g.cam; double fx = c.fx(), fy = c.fy(), fz = c.fz(), s = g.player.first ? 0 : 3; double yaw = g.player.yaw; dir = Math.abs(Math.sin(yaw)) > Math.abs(Math.cos(yaw)) ? (Math.sin(yaw) > 0 ? 0 : 1) : Math.cos(yaw) > 0 ? 3 : 2; hit = g.space.ray(c.x + fx * s, c.y + fy * s, c.z + fz * s, fx, fy, fz, 60, true); cursor = null;
        if (start != null && mode != BLOCK && mode != PLAN) { double py = start[1] + (mode == REMOVE ? .5 : .1), t = Math.abs(fy) < 1e-4 ? -1 : (py - c.y) / fy; if (t > 0 && t < 90) { cursor = new int[]{(int) Math.floor(c.x + fx * t), start[1], (int) Math.floor(c.z + fz * t)}; } else if (hit != null) cursor = new int[]{hit.x + hit.nx, start[1], hit.z + hit.nz}; if (mode == REMOVE && hit != null) cursor = new int[]{hit.x, hit.y, hit.z}; if (cursor != null) { int m = 40; cursor[0] = Math.max(start[0] - m, Math.min(start[0] + m, cursor[0])); cursor[2] = Math.max(start[2] - m, Math.min(start[2] + m, cursor[2])); } return; }
        if (hit == null) { double t = 7; cursor = mode == REMOVE ? null : new int[]{(int) Math.floor(c.x + fx * (s + t)), (int) Math.floor(c.y + fy * (s + t)), (int) Math.floor(c.z + fz * (s + t))}; if (mode == PLAN) cursor = null; return; }
        if (mode == REMOVE) { cursor = new int[]{hit.x, hit.y, hit.z}; return; } int x = hit.x + hit.nx, y = hit.y + hit.ny, z = hit.z + hit.nz; if (KIND[hit.v & 255] == K_PLANT) { x = hit.x; y = hit.y; z = hit.z; } else if (hit.smooth) { int a = (int) Math.floor(hit.px + hit.n[0] * .5), b = (int) Math.floor(hit.py + hit.n[1] * .5), d = (int) Math.floor(hit.pz + hit.n[2] * .5); if (!smooth(g.world.get(a, b, d))) { x = a; y = b; z = d; } } cursor = new int[]{x, y, z};
    }

    private void plan() {
        if (cursor == null) { cells = new ArrayList<>(); faces.clear(); info = ""; shown = ""; return; } if (start == null) sunk = hit != null && (smooth(hit.v) || KIND[hit.v & 255] == K_PLANT); int one = mode == BLOCK && hit != null ? clicked(mat, shape, g.player.yaw, hit, cursor[0], cursor[1], cursor[2]) : 0; String key = one + "/" + sunk + "/" + mode + "/" + shape + "/" + height + "/" + turn + "/" + plan + "/" + mat + "/" + dir + "/" + Arrays.toString(start) + Arrays.toString(cursor) + wide + g.player.bag.changes + "/" + total; if (key.equals(shown)) return; shown = key;
        LinkedHashMap<Long, int[]> m = new LinkedHashMap<>(); foot.clear(); base = -1; int[] a = start == null ? cursor : start, b = cursor; int x0 = Math.min(a[0], b[0]), x1 = Math.max(a[0], b[0]), z0 = Math.min(a[2], b[2]), z1 = Math.max(a[2], b[2]), y = a[1]; int v = voxel(mat, shape, dir, false); World w = g.world;
        switch (mode) {
            case BLOCK -> { int f = one != 0 ? one : v; put(m, b[0], b[1], b[2], f); if (sunk) { stand(b[0], b[1], b[2]); settle(m, b[1], v, Settle.Reach.BLOCK); } }
            case LINE -> { boolean ax = x1 - x0 >= z1 - z0; for (int i = 0; i <= (ax ? x1 - x0 : z1 - z0); i++) { int x = ax ? x0 + i : a[0], z = ax ? a[2] : z0 + i; stand(x, y, z); put(m, x, y, z, v); } settle(m, y, mat | (mat < 30 ? PLACED : 0), Settle.Reach.WALL); }
            case FLOOR -> { if (sunk && shape == 0) y--; for (int z = z0; z <= z1; z++) for (int x = x0; x <= x1; x++) { stand(x, y + 1, z); put(m, x, y, z, v); if (sunk) for (int k = 1; k < 5; k++) if (smooth(w.get(x, y + k, z)) || KIND[w.id(x, y + k, z)] == K_PLANT) put(m, x, y + k, z, AIR); } if (sunk) settle(m, shape == 0 ? y + 1 : y, mat | (mat < 30 ? PLACED : 0), Settle.Reach.HOUSE); }
            case WALL -> { boolean ax = x1 - x0 >= z1 - z0; int n = ax ? x1 - x0 : z1 - z0, sv = shape == 5 || shape >= 23 && shape <= 25 ? voxel(mat, shape, ax ? 2 : 0, false) : v; for (int i = 0; i <= n; i++) { int x = ax ? x0 + i : a[0], z = ax ? a[2] : z0 + i; stand(x, y, z); for (int k = 0; k < height; k++) put(m, x, y + k, z, sv); } settle(m, y, mat | (mat < 30 ? PLACED : 0), Settle.Reach.WALL); }
            case ROOM -> { int full = mat | (mat < 30 ? PLACED : 0), dx = dir < 2 ? (dir == 0 ? x0 : x1) : (x0 + x1) / 2, dz = dir < 2 ? (z0 + z1) / 2 : (dir == 2 ? z0 : z1); boolean big = x1 - x0 >= 2 && z1 - z0 >= 2; for (int z = z0; z <= z1; z++) for (int x = x0; x <= x1; x++) { boolean edge = x == x0 || x == x1 || z == z0 || z == z1; stand(x, y, z); if (edge) { for (int k = 0; k < height; k++) if (!(big && x == dx && z == dz && k < 2 && height > 2)) put(m, x, y + k, z, full); } else { for (int k = 0; k < height; k++) if (smooth(w.get(x, y + k, z)) || KIND[w.id(x, y + k, z)] == K_PLANT) put(m, x, y + k, z, AIR); put(m, x, y - 1, z, full); } } settle(m, y, full, Settle.Reach.HOUSE); }
            case ROOF -> roof(m, x0, x1, z0, z1, y);
            case PLAN -> { int base = dir == 3 ? 0 : dir == 0 ? 1 : dir == 2 ? 2 : 3; Blueprint bp = Blueprint.ALL[plan].rotated(base + turn); for (int[] c : bp.cells) put(m, b[0] + c[0], b[1] + c[1], b[2] + c[2], c[3]); if (!bp.name.equals("Bridge")) { for (int[] c : bp.cells) if (c[1] <= 0 && c[3] != AIR) stand(b[0] + c[0], b[1], b[2] + c[2]); settle(m, b[1], COBBLE, Settle.Reach.HOUSE); } }
            default -> { int ya = Math.min(a[1], b[1]), yb = Math.max(a[1], b[1]); for (int yy = ya; yy <= yb; yy++) for (int z = z0; z <= z1; z++) for (int x = x0; x <= x1; x++) { int o = w.get(x, yy, z), id = o & 255; if (id == AIR || id == WATER || id == BEDROCK || !g.creative && !(KIND[id] == K_CUBE || KIND[id] == K_FIX || KIND[id] == K_LEAF || KIND[id] == K_PLANT || (o & PLACED) != 0)) continue; m.put(Game.key(x, yy, z), new int[]{x, yy, z, AIR}); } }
        }
        cells = new ArrayList<>(m.values()); describe(x1 - x0 + 1, z1 - z0 + 1); shell(m);
    }
    /** Adds a cell unless something already built is in the way. */
    private void put(Map<Long, int[]> m, int x, int y, int z, int v) { if (y < 1 || y >= H - 1) return; int o = g.world.get(x, y, z), id = o & 255; if (id == BEDROCK || o == v) return; if (v == AIR && id == AIR) return; int k = kind(o); if (mode != PLAN && k != K_AIR && k != K_PLANT && k != K_FLUID && k != K_LEAF && k != K_SMOOTH) return; m.put(Game.key(x, y, z), new int[]{x, y, z, v}); }
    private final Set<Long> foot = new HashSet<>(); private int base; private boolean sunk;
    /** Notes that the building touches the ground in this column, unless it stands on something already built. */
    private void stand(int x, int y, int z) { int k = kind(g.world.get(x, y - 1, z)); if (mode == PLAN || k != K_CUBE && k != K_FIX) foot.add(Settle.key(x, z)); }
    /** Makes the building meet the landscape: soil is shaped up to the base, foundations fill what is left. */
    private void settle(Map<Long, int[]> m, int y, int v, Settle.Reach reach) {
        if (foot.isEmpty() || foot.size() > 3000) return; World w = g.world; base = y; Map<Long, Double> around = Settle.heights(w, foot, y, reach); boolean upper = start != null && !sunk && mode != PLAN; int limit = reach == Settle.Reach.BLOCK ? 0 : upper ? 2 : 12;
        for (long k : foot) { int x = (int) (k >> 32), z = (int) k, n = Settle.depth(w, foot, around, x, z, y, limit); for (int q = 1; q <= n; q++) if (!m.containsKey(Game.key(x, y - q, z))) put(m, x, y - q, z, v); }
        if (CUBIC && reach != Settle.Reach.HOUSE) return; ArrayList<int[]> soil = new ArrayList<>(); if (reach == Settle.Reach.BLOCK) for (long k : foot) { int x = (int) (k >> 32), z = (int) k; if (!smooth(w.get(x, y - 1, z)) && Settle.surface(w, x, y, z) > y - 1.25) Settle.column(w, x, z, y, y + Settle.LAP, soil); } for (var e : around.entrySet()) Settle.column(w, (int) (e.getKey() >> 32), e.getKey().intValue(), y, e.getValue(), soil); for (int[] c : soil) m.putIfAbsent(Game.key(c[0], c[1], c[2]), c);
    }
    private void roof(Map<Long, int[]> m, int x0, int x1, int z0, int z1, int y) {
        boolean ax = (x1 - x0 >= z1 - z0) != wide; int a0 = ax ? x0 : z0, a1 = ax ? x1 : z1, b0 = (ax ? z0 : x0) - 1, b1 = (ax ? z1 : x1) + 1, p = mat < 30 ? PLACED : 0, lo = ax ? S_SLOPE + 2 : S_SLOPE, hi = ax ? S_SLOPE + 3 : S_SLOPE + 1;
        for (int k = 0; b0 + k <= b1 - k; k++) for (int a = a0 - 1; a <= a1 + 1; a++) { int l = b0 + k, r = b1 - k, yy = y + k - 1; if (l == r) at(m, ax, a, yy, l, mat | S_SLAB << 8 | p); else { at(m, ax, a, yy, l, mat | lo << 8 | p); at(m, ax, a, yy, r, mat | hi << 8 | p); if ((a == a0 || a == a1) && k > 0) for (int q = l + 1; q < r; q++) at(m, ax, a, yy, q, mat | p); } }
    }
    private void at(Map<Long, int[]> m, boolean ax, int a, int y, int b, int v) { put(m, ax ? a : b, y, ax ? b : a, v); }

    // ---- cost
    private static int group(int id) { return switch (id) { case GLASS, LANTERN, TORCH, WATER, AIR, LAMP -> 0; case P_OAK, P_BIRCH, P_PINE, P_PALM, P_CHERRY, LOG_OAK, LOG_BIRCH, LOG_PINE, LOG_PALM, LOG_CHERRY, TIMBER, BENCH, CHEST, BED, SHELF, DOOR, LADDER -> 1; default -> 2; }; }
    private static boolean stony(int id) { return id == COBBLE || id == STONE || id == SLATE || id == REDROCK || id == MOSS || id == SKYSTONE || id >= BR_STONE && id <= PLASTER || id >= ROOF_RED && id <= THATCH; }
    private int[] cost() { int w = 0, s = 0, n = 0; for (int[] c : cells) { int id = c[3] & 255; if (id == AIR || c.length > 4) continue; if (mode == PLAN) { int q = group(id); if (q == 1) w++; else if (q == 2) s++; } else n++; } double k = g.player.perks.less(Perk.Bonus.BUILD); return new int[]{(int) Math.ceil(w * k), (int) Math.ceil(s * k), (int) Math.ceil(n * k)}; }
    private int stock(int kind) { int n = 0; for (Items.Stack q : g.player.bag.s) if (q != null && q.tool == null) { if (kind == 1) n += q.id >= P_OAK && q.id <= P_CHERRY ? q.n : q.id >= LOG_OAK && q.id <= LOG_CHERRY ? q.n * 4 : 0; else if (stony(q.id)) n += q.n; } return n; }
    private void describe(int dx, int dz) {
        int[] c = cost(); String size = start != null && mode != REMOVE ? dx + " x " + dz + (mode == WALL || mode == ROOM ? " x " + height : "") + "   " : ""; if (mode == REMOVE) { info = size + (start == null ? "Click two corners" : cells.size() + " blocks"); enough = true; return; }
        if (mode == PLAN) { int w = stock(1), s = stock(2); enough = g.creative || w >= c[0] && s >= c[1]; info = Blueprint.ALL[plan].name + (g.creative ? "" : "   wood " + Math.min(w, 999) + "/" + c[0] + "   stone " + Math.min(s, 999) + "/" + c[1]); return; }
        int have = g.player.bag.count(mat); enough = g.creative || have >= c[2]; info = size + Items.DEF[mat].name() + (g.creative ? "" : "   " + have + "/" + c[2]) + (cells.size() > 6000 ? "   too big" : ""); if (cells.size() > 6000) enough = false;
    }
    private void pay(Undo u) { if (g.creative) return; int[] c = cost(); Bag b = g.player.bag; if (mode != PLAN) { b.take(mat, c[2]); u.paid.add(new int[]{mat, c[2]}); return; } for (int k = 1; k <= 2; k++) { int need = c[k - 1]; for (int pass = 0; pass < 2; pass++) for (int i = 35; i >= 0 && need > 0; i--) { Items.Stack q = b.s[i]; if (q == null || q.tool != null) continue; boolean plank = q.id >= P_OAK && q.id <= P_CHERRY, log = q.id >= LOG_OAK && q.id <= LOG_CHERRY; if (k == 1 ? (pass == 0 ? !plank : !log) : pass > 0 || !stony(q.id)) continue; int per = k == 1 && log ? 4 : 1, n = Math.min(q.n, (need + per - 1) / per); u.paid.add(new int[]{q.id, n}); q.n -= n; need -= n * per; if (q.n == 0) b.s[i] = null; } } b.changes++; }

    // ---- doing it
    private void commit() {
        if (cells.isEmpty()) { start = null; return; } if (!enough) { g.sound.ui("nope", .6, 1); g.toast("Not enough material"); return; } if (mode == REMOVE) { take(cells); start = null; shown = ""; return; } if (!queue.isEmpty()) while (!queue.isEmpty()) step(queue.size());
        for (int[] c : cells) if (c.length < 5 && (c[3] & 255) != AIR && g.harvest.blocked(c[0], c[1], c[2], c[3]) && mode == BLOCK) return; current = new Undo(); pay(current); cells.sort((p, q) -> p[1] != q[1] ? p[1] - q[1] : 0); queue.addAll(cells); total++; batch = Math.max(1, cells.size() / 14); undo.push(current); if (undo.size() > 40) undo.removeLast(); start = null; shown = ""; if (mode == PLAN || mode == ROOM) g.goal("house"); if (mode == BLOCK) step(1);
    }
    private void place(double dt) { if (queue.isEmpty()) return; tick += dt; if (tick < .05) return; tick = 0; step(batch); }
    private void step(int n) { World w = g.world; w.begin(); int[] c = null; for (int i = 0; i < n && !queue.isEmpty(); i++) { c = queue.poll(); int o = w.get(c[0], c[1], c[2]); current.old.add(new int[]{c[0], c[1], c[2], o, w.raw(c[0], c[1], c[2])}); int id = c[3] & 255; if (c.length > 4) { w.set(c[0], c[1], c[2], c[3], c[4]); if (c[4] > 0) lift(c); continue; } if (id == AIR) { w.set(c[0], c[1], c[2], AIR, smooth(o) ? -128 : 0); continue; } int below = w.get(c[0], c[1] - 1, c[2]); if (smooth(below) && !(KIND[id] == K_SMOOTH && (c[3] & PLACED) == 0)) { current.old.add(new int[]{c[0], c[1] - 1, c[2], below, w.raw(c[0], c[1] - 1, c[2])}); w.set(c[0], c[1] - 1, c[2], below, 60); } w.set(c[0], c[1], c[2], c[3], smooth(c[3]) ? 70 : c[1] < base ? 1 : -60); push(c); if (g.rnd.nextInt(6) == 0) g.fx.burst(Fx.PUFF, 2, c[0] + .5, c[1] + .3, c[2] + .5, .5, .6, .3, .4, 0x70e0d4c0, 0, 0); } w.end(); if (c != null) g.sound.at("place", c[0], c[1], c[2], .8, 1.1 + g.rnd.nextDouble() * .3 - queue.size() * .0004); }
    /** Lifts anyone standing where a block appears. */
    private void push(int[] c) { for (int i = -1; i < g.mobs.size(); i++) { Actor a = i < 0 ? g.player.a : g.mobs.get(i); if (a.m.x() + a.m.w() > c[0] && a.m.x() - a.m.w() < c[0] + 1 && a.m.z() + a.m.w() > c[2] && a.m.z() - a.m.w() < c[2] + 1 && a.m.y() < c[1] + 1 && a.m.y() + a.m.h() > c[1] && SOLID[c[3] & 255]) { double top = c[1] + 1.02; if (top - a.m.y() < 1.3) a.m.y(top); } } }
    private void lift(int[] c) { for (int i = -1; i < g.mobs.size(); i++) { Actor a = i < 0 ? g.player.a : g.mobs.get(i); if (Math.floor(a.m.x()) == c[0] && Math.floor(a.m.z()) == c[2] && a.m.y() > c[1] - 3 && a.m.y() < c[1] + 1) a.m.y(c[1] + 1.02); } }
    private void take(List<int[]> l) { World w = g.world; Undo u = new Undo(); w.begin(); for (int[] c : l) { int o = w.get(c[0], c[1], c[2]), id = o & 255; if (id == AIR || id == BEDROCK) continue; u.old.add(new int[]{c[0], c[1], c[2], o, w.raw(c[0], c[1], c[2])}); if (id == CHEST) g.spill(c[0], c[1], c[2]); if (id == FURNACE) g.spillFurnace(c[0], c[1], c[2]); g.harvest.remove(c[0], c[1], c[2], o); if (id == DOOR) { int d = (o >> 8 & 8) != 0 ? -1 : 1, q = w.get(c[0], c[1] + d, c[2]); if ((q & 255) == DOOR) { u.old.add(new int[]{c[0], c[1] + d, c[2], q, 0}); w.set(c[0], c[1] + d, c[2], AIR, 0); } } if (l.size() < 40 || g.rnd.nextInt(8) == 0) g.harvest.chips(c[0], c[1], c[2], id, 5); if (!g.creative && Items.DEF[id] != null) { Items.Stack s = new Items.Stack(id, 1); if (g.player.bag.add(s) > 0) g.drop(s, c[0] + .5, c[1] + .5, c[2] + .5, 0, 1, 0); u.paid.add(new int[]{id, -1}); } } w.end(); g.sound.ui("break", .6, 1); undo.push(u); total++; }
    public void undo() { while (!queue.isEmpty()) step(queue.size()); Undo u = undo.poll(); if (u == null) { g.toast("Nothing to undo"); return; } if (!g.creative) for (int[] p : u.paid) if (p[1] < 0 && g.player.bag.count(p[0]) < 1) { g.toast("Those blocks are gone"); return; } World w = g.world; w.begin(); for (int i = u.old.size() - 1; i >= 0; i--) { int[] c = u.old.get(i); w.set(c[0], c[1], c[2], c[3], c[4] == 0 ? smooth(c[3]) ? 1 : 0 : c[4]); } w.end(); if (!g.creative) for (int[] p : u.paid) { if (p[1] < 0) g.player.bag.take(p[0], -p[1]); else { Items.Stack s = new Items.Stack(p[0], p[1]); s.n = g.player.bag.add(s); if (s.n > 0) g.drop(s, g.player.a.m.x(), g.player.a.m.y() + 1, g.player.a.m.z(), 0, 1, 0); } } g.toast("Undone"); g.sound.ui("break", .5, 1.3); shown = ""; total++; }

    // ---- preview
    private void shell(Map<Long, int[]> m) { faces.clear(); if (cells.size() > 9000) return; for (int[] c : cells) { if (c.length > 4 || (c[3] & 255) == AIR && mode != REMOVE) continue; for (float[] b : cells.size() < 500 && (c[3] & 255) != AIR && !smooth(c[3]) && boxes(c[3]).length > 0 ? boxes(c[3]) : CUBE) { boolean full = b[0] == 0 && b[1] == 0 && b[2] == 0 && b[3] == 1 && b[4] == 1 && b[5] == 1; for (int f = 0; f < 6; f++) { int nx = f == 0 ? -1 : f == 1 ? 1 : 0, ny = f == 2 ? -1 : f == 3 ? 1 : 0, nz = f == 4 ? -1 : f == 5 ? 1 : 0; if (full) { int[] o = m.get(Game.key(c[0] + nx, c[1] + ny, c[2] + nz)); if (o != null && o.length < 5 && ((o[3] & 255) != AIR || mode == REMOVE) && shape(o[3]) == 0) continue; } if (faces.size() > 9000) return; double e = mode == REMOVE ? .012 : -.004, x0 = c[0] + b[0] - e, y0 = c[1] + b[1] - e, z0 = c[2] + b[2] - e, x1 = c[0] + b[3] + e, y1 = c[1] + b[4] + e, z1 = c[2] + b[5] + e; faces.add(switch (f) { case 0 -> q(x0, y0, z0, x0, y0, z1, x0, y1, z1, x0, y1, z0); case 1 -> q(x1, y0, z0, x1, y0, z1, x1, y1, z1, x1, y1, z0); case 2 -> q(x0, y0, z0, x1, y0, z0, x1, y0, z1, x0, y0, z1); case 3 -> q(x0, y1, z0, x1, y1, z0, x1, y1, z1, x0, y1, z1); case 4 -> q(x0, y0, z0, x1, y0, z0, x1, y1, z0, x0, y1, z0); default -> q(x0, y0, z1, x1, y0, z1, x1, y1, z1, x0, y1, z1); }); } } } }
    /** Shows a single block before it is placed. */
    void ghost(int x, int y, int z, int v, boolean fits) { int s = shape(v), c = fits ? 0x6060d8ff : 0x70ff6050; double e = .004; if (s >= S_SLOPE_TOP && s < S_END) { for (Shapes.Face f : Shapes.FACES[s]) { double[][] q = new double[4][]; for (int i = 0; i < 4; i++) { int k = Math.min(i, f.p().length - 1); double[] p = f.p()[k], n = f.n()[k]; q[i] = new double[]{x + p[0] + n[0] * e, y + p[1] + n[1] * e, z + p[2] + n[2] * e}; } g.fx.quad(q[0], q[1], q[2], q[3], c, Fx.GHOST, 1.1); } return; } for (float[] b : boxes(v)) g.fx.box(x + b[0] - e, y + b[1] - e, z + b[2] - e, x + b[3] + e, y + b[4] + e, z + b[5] + e, c, 1.1); }
    private static final float[][] CUBE = {{0, 0, 0, 1, 1, 1}}; private static double[][] q(double... v) { return new double[][]{{v[0], v[1], v[2]}, {v[3], v[4], v[5]}, {v[6], v[7], v[8]}, {v[9], v[10], v[11]}}; }
    void draw() { if (!on) return; int col = mode == REMOVE ? 0x70ff7050 : enough ? 0x6060d8ff : 0x70ff6050; for (double[][] f : faces) g.fx.quad(f[0], f[1], f[2], f[3], col, Fx.GHOST, 1.1); if (start == null && cursor != null && mode != BLOCK && mode != PLAN) { double[] c = {cursor[0], cursor[1], cursor[2]}; g.fx.box(c[0] + .1, c[1] + .02, c[2] + .1, c[0] + .9, c[1] + .1, c[2] + .9, 0xb0ffffff, 1.2); } }
    /** Builds straight away between two corners, as two clicks on open ground would. */
    public void testBuild(int m, int[] a, int[] b) { mode = m; shape = 0; start = a; cursor = b; sunk = true; hit = null; shown = ""; plan(); commit(); }
    public boolean busy() { return !queue.isEmpty(); }
}
