package hp;

import static hp.Blocks.*;

import engine.core.Log; import engine.gfx.*; import engine.gfx.Pictures.Img; import java.nio.file.Path; import java.util.*; import java.util.concurrent.*;

/**
 * The pictures in the folder art, and what in the game they belong to. Whatever has no picture keeps the look the game paints itself. Names are those shown in the game: blocks/oak planks.png,
 * blocks/oak log top.png, ground/stone.png, items/iron sword.png, gui/button.png.
 */
final class Art {
    static final int N = 1024; /** Pictures by texture layer; layers from Blocks.LAYERS on were added for blocks that shared one before. */ static final byte[][] px = new byte[128][]; private static final int[] from = new int[128]; static int layers = LAYERS;
    /** Close-up pictures of natural ground, and the colour of each. */ static final byte[][] land = new byte[Grounds.COUNT][]; private static final int[] tone = new int[Grounds.COUNT];
    private static Map<String, Path> items = Map.of(), charms = Map.of(); private static final Map<String, CompletableFuture<byte[]>> open = new ConcurrentHashMap<>(); /** Files nothing in the game is called after. */ static final ArrayList<String> strange = new ArrayList<>(); static int used;
    private Art() { }
    private static final Map<Integer, String[]> ALSO = new HashMap<>(); private static void also(int id, String... n) { ALSO.put(id, n); }
    static {
        also(GRASS, "grass", "grass block"); also(DIRT, "dirt"); also(REDROCK, "red stone"); also(MOSS, "moss", "mossy stone"); also(PATH, "path", "road", "dirt path"); also(TILTH, "farmland", "tilled soil"); also(COMB, "honeycomb", "wax comb"); also(HOARD, "coins", "gold coins", "treasure"); also(COAL, "coal ore"); also(COPPER, "copper ore"); also(IRON, "iron ore"); also(GOLD, "gold ore"); also(RUBY, "ruby ore"); also(SAPPHIRE, "sapphire ore"); also(DIAMOND, "diamond ore"); also(LUMINITE, "luminite ore"); also(AMBER, "amber ore"); also(NIGHTGLASS, "nightglass ore", "nightglass"); also(EMBERITE, "emberite ore"); also(FROSTSTEEL, "froststeel ore"); also(MOONSILVER, "moonsilver ore"); also(SKYSILVER, "skysilver ore"); also(STARMETAL, "starmetal ore"); also(PESO_ORE, "peso gem ore", "pesogems ore", "pesogem ore"); also(BEDROCK, "bedrock"); also(SHELF, "book shelf"); also(BENCH, "crafting table", "work bench"); also(CLAYBRICK(), "bricks", "red bricks"); also(COBBLE, "cobble stone"); also(ROOF_RED, "red roof", "roof"); also(ROOF_BLUE, "blue roof"); also(ROOF_TEAL, "teal roof", "green roof"); also(LAMP, "crystal lamp"); also(WOOL, "white wool"); also(WOOL_GOLD, "gold wool", "yellow wool");
    }
    private static int CLAYBRICK() { for (int i = 1; i < 256; i++) if (Items.DEF[i] != null && "Clay Bricks".equals(new Items.Stack(i, 1).name())) return i; return 0; }
    /** Things that are cut out: their layer, whether they stand on the ground (1 one plant, 2 a bunch of small ones), and names. */ private static final Object[][] CUT = {{X_LEAFB, 0, "oak leaves", "leaves"}, {X_NEEDLEB, 0, "pine leaves", "pine needles", "needles"}, {X_BLOSSOMB, 0, "cherry leaves", "cherry blossom", "blossom", "blossoms"}, {X_GLASS, 0, "glass"}, {X_LADDER, 0, "ladder"}, {X_TALLGRASS, 1, "tall grass", "grass blades"}, {X_FL_RED, 2, "poppy", "red flower"}, {X_FL_YELLOW, 2, "sunbloom", "yellow flower"}, {X_FL_BLUE, 2, "skybell", "blue flower"}, {X_FL_WHITE, 2, "daisy", "white flower"}, {X_REED, 1, "reeds", "reed"}, {X_FERN, 1, "fern"}, {X_DEADBUSH, 1, "dead bush"}, {X_SAPLING, 1, "sapling"}, {X_LILY, 0, "lily pad"}, {X_MOONBLOOM, 2, "moonbloom"}, {X_HEATHER, 1, "heather"}};
    /** Layers that are painted grey and take the colour of the block or the land. */ private static final Set<Integer> GREY = Set.of(X_LEAFB, X_NEEDLEB, X_BLOSSOMB, X_TALLGRASS, X_FERN);

    private record Task(int layer, int ground, Path file, int how) { }
    /** Finds the pictures and gives blocks their new layers. Call before the textures are built. means: the mean colour of every layer as the game paints it. */
    static void load(int[][] means) {
        Map<String, Path> all = Pictures.list("blocks", "ground"); items = Pictures.list("items"); charms = Pictures.list("enchantments"); if (all.isEmpty()) return; HashSet<String> left = new HashSet<>(all.keySet()); ArrayList<Task> todo = new ArrayList<>(); HashMap<String, Integer> given = new HashMap<>(); int[] k = Textures.looks(false); int[] owner = new int[128];
        // Freestanding light sources already have 3D geometry. Use the transparent
        // artwork for their item view and keep the existing emissive geometry.
        Map<String,Path> icons = new HashMap<>(items);
        for (int id : new int[]{TORCH,LANTERN,GLOWCAP,GLOWFRUIT}) {
            if (Items.DEF[id] == null) continue;
            String key = Pictures.key(new Items.Stack(id,1).name());
            if (all.containsKey(key)) { icons.putIfAbsent(key, all.get(key)); left.remove(key); }
        }
        items = icons;
        for (int id = 1; id < 128; id++) if (FACE[id] != null && names(id).length > 0) for (int f = 0; f < 3; f++) if (owner[FACE[id][f]] == 0) owner[FACE[id][f]] = id;
        for (int id = 1; id < 256; id++) { int[] F = FACE[id]; if (F == null) continue; int[] was = F.clone(); Path[] p = new Path[4]; String[] part = {"top", "side", "bottom", ""}; for (String n : names(id)) for (int f = 0; f < 4; f++) { String q = Pictures.key(n + part[f]); if (p[f] == null && all.containsKey(q)) { p[f] = all.get(q); left.remove(q); } }
            int g = id == BEDROCK ? -1 : (k[was[0]] >>> 24) - 1; if (g >= 0) { Path q = p[0] != null ? p[0] : p[3]; if (q != null) todo.add(new Task(-1, g, q, 0)); if (p[1] != null) Log.info("picture not needed, the game lets the top hang over the side: " + p[1].getFileName()); continue; }
            for (int f = 0; f < 3; f++) { Path q = p[f] != null ? p[f] : was[f] == was[1] ? p[3] : null; if (q == null) continue; int src = was[f]; boolean own = was[3] == 0xffffff && owner[src] == id && src != X_ORE && src != X_LOGTOP; Integer l = given.get(q + "/" + src); if (l == null) { l = own ? src : layers < 128 ? layers++ : -1; if (l < 0) { Log.info("no room left for picture " + q.getFileName()); continue; } from[l] = src; Mesher.TURNS[l] = Mesher.TURNS[src]; given.put(q + "/" + src, l); todo.add(new Task(l, -1, q, 0)); } F[f] = l; }
            if (F[0] != was[0] && F[1] != was[1] || from[was[1]] == was[1] && F[1] == was[1] && was[1] != 0) F[3] = was[3] == 0xffffff || F[1] != was[1] ? 0xffffff : was[3]; }
        for (Object[] c : CUT) for (int i = 2; i < c.length; i++) { String q = Pictures.key((String) c[i]); if (all.containsKey(q)) { left.remove(q); from[(int) c[0]] = (int) c[0]; todo.add(new Task((int) c[0], -1, all.get(q), 1 + Math.min(1,(int)c[1]))); break; } }
        if (all.containsKey("door")) { left.remove("door"); from[X_DOOR_HI] = X_DOOR_HI; from[X_DOOR_LO] = X_DOOR_LO; todo.add(new Task(X_DOOR_HI, -1, all.get("door"), 4)); todo.add(new Task(X_DOOR_LO, -1, all.get("door"), 5)); }
        todo.parallelStream().forEach(t -> { Img a = Pictures.load(t.file); if (a == null) return; if (t.ground >= 0) ground(t.ground, a); else px[t.layer] = t.how == 0 ? whole(Pictures.square(a), means[from[t.layer]], !FACES.contains(from[t.layer])) : t.how > 3 ? half(a, t.how == 5) : cut(a, t.how - 1, GREY.contains(t.layer) ? means[t.layer] : null); });
        for (int id = 1; id < 256; id++) if (FACE[id] != null) { int g = (k[FACE[id][0]] >>> 24) - 1; if (g > 0 && land[g] != null && FACE[id][0] != X_BEDROCK) MAT[id] = new int[]{tone[g] >> 16 & 255, tone[g] >> 8 & 255, tone[g] & 255}; else if (FACE[id][0] < 128 && px[FACE[id][0]] != null && id < 128) { byte[] d = px[FACE[id][0]]; long[] m = new long[3]; int n = 0; for (int i = 0; i < d.length; i += 4 * 61) { n++; for (int c = 0; c < 3; c++) m[c] += d[i + c] & 255; } if (FACE[id][3] == 0xffffff) MAT[id] = new int[]{(int) (m[0] / n), (int) (m[1] / n), (int) (m[2] / n)}; } }
        used = all.size() - left.size(); strange.addAll(left); Log.info(used + " pictures for blocks and ground in use"); for (String s : left) Log.info("no block is called like this picture: " + all.get(s).getFileName());
    }
    /** Pictures of one whole thing, which do not run on into their neighbours. */ private static final Set<Integer> FACES = Set.of(X_BENCH_TOP, X_BENCH_SIDE, X_FURN_FRONT, X_CHEST_SIDE, X_CHEST_TOP, X_BED_TOP, X_BED_SIDE, X_LAMP, X_SHELF, X_LOGTOP, X_TIMBER, X_RUNE, X_METAL);
    private static String[] names(int id) { ArrayList<String> l = new ArrayList<>(); if (Items.DEF[id] != null) l.add(new Items.Stack(id, 1).name()); if (ALSO.containsKey(id)) l.addAll(List.of(ALSO.get(id))); return l.toArray(new String[0]); }
    private static byte[] bytes(Img a, byte[] h) { byte[] d = new byte[a.p.length * 4]; for (int i = 0; i < a.p.length; i++) { int c = a.p[i]; d[i * 4] = (byte) (c >> 16); d[i * 4 + 1] = (byte) (c >> 8); d[i * 4 + 2] = (byte) c; d[i * 4 + 3] = h == null ? (byte) (c >>> 24) : h[i]; } return d; }
    private static byte[] whole(Img a, int[] mean, boolean runs) { if (runs) a = Pictures.even(Pictures.seamless(a), .55); a = Pictures.scale(a, N, N); return bytes(a, Pictures.height(a)); }
    private static byte[] half(Img a, boolean low) { a = Pictures.scale(Pictures.trim(Pictures.clear(a)), N, N * 2); a = Pictures.cut(a, 0, low ? N : 0, N, N); for (int i = 0; i < a.p.length; i++) a.p[i] |= 0xff000000; return bytes(a, Pictures.height(a)); }
    /** Factors around one half: the picture divided by its own mean colour, so that it keeps every change of colour within it. */
    private static void ground(int g, Img a) { a = Pictures.scale(Pictures.even(Pictures.seamless(Pictures.square(a)), .85), N, N); double[] m = Pictures.mean(a); byte[] h = Pictures.height(a), d = new byte[N * N * 4]; for (int i = 0; i < N * N; i++) { for (int c = 0; c < 3; c++) d[i * 4 + c] = (byte) Math.min(255, (a.p[i] >> 16 - c * 8 & 255) / Math.max(8, m[c]) * 127.5); d[i * 4 + 3] = h[i]; } tone[g] = (int) m[0] << 16 | (int) m[1] << 8 | (int) m[2]; land[g] = d; }
    /** how: 0 fills the block, 1 stands on the ground, 2 becomes a bunch of small ones, because one flower as large as a block looks wrong. */
    private static byte[] cut(Img a, int how, int[] mean) {
        a = Pictures.clear(a); if (how == 0) a = Pictures.scale(Pictures.square(a), N, N); else { a = Pictures.trim(a); Img o = new Img(N, N); double[][] at = how == 1 ? new double[][]{{.5, .98}} : new double[][]{{.30, .50}, {.70, .46}, {.48, .58}, {.20, .36}, {.80, .34}, {.52, .40}}; for (double[] q : at) { double s = Math.min(N * q[1] / a.h, N * (how == 1 ? .98 : .36) / a.w); Img b = Pictures.scale(a, Math.max(1, (int) (a.w * s)), Math.max(1, (int) (a.h * s))); Pictures.put(o, b, (int) (N * q[0]) - b.w / 2, N - b.h); } a = o; }
        if (mean != null) { double[] m = Pictures.mean(a); for (int i = 0; i < a.p.length; i++) { int c = a.p[i], r = c & 0xff000000; for (int j = 0; j < 3; j++) r |= (int) Math.min(255, (c >> 16 - j * 8 & 255) / Math.max(8, m[j]) * mean[j]) << 16 - j * 8; a.p[i] = r; } } return bytes(a, null);
    }
    /** How the new layers behave: like the ones they stand for, but nothing is painted over them. */
    static void looks(int[] k) { for (int l = 0; l < 128; l++) if (px[l] != null) k[l] = k[from[l]] & 0xffff & ~(Renderer.EDGE_TINT | Renderer.FULL_TINT); for (int l = 0; l < 128; l++) { int g = (k[l] >>> 24) - 1; if (g > 0 && land[g] != null && l != X_BEDROCK) k[128 + l] = tone[g]; } }
    /** Whether a layer has holes. */ static boolean holes(int l) { int s = l >= LAYERS ? from[l] : l; return s >= X_GLASS && s != X_DOOR_LO && s != X_DOOR_HI && s < X_PATH; }

    // ------------------------------------------------------------------ pictures of items
    static final int ICON = Renderer.ICO;
    /** The painted picture of an item, or null if there is none: its full name, then what it is made of and its kind. */
    static CompletableFuture<byte[]> item(Items.Stack s) {
        if (items.isEmpty()) return null; String[] n = s.tool != null ? new String[]{s.tool.name, Items.HEADS[s.tool.head].name() + s.tool.type.label} : s.wear != null ? new String[]{s.wear.name, new Wear(s.wear.slot, s.wear.made, Rarity.COMMON, Wear.Boon.NONE).name} : s.id < 256 && ALSO.containsKey(s.id) ? new String[]{s.name(), ALSO.get(s.id)[0]} : new String[]{s.name()};
        for (String q : n) { String key = Pictures.key(q); Path p = items.get(key); if (p != null) return open.computeIfAbsent(key, z -> CompletableFuture.supplyAsync(() -> icon(p))); } return null;
    }
    /** The picture of an enchantment, or null while there is none. */
    static CompletableFuture<byte[]> charm(Charm c) { String key = Pictures.key(c.title); Path p = charms.get(key); return p == null ? null : open.computeIfAbsent("charm " + key, z -> CompletableFuture.supplyAsync(() -> icon(p))); }
    // Lift the midtones of low-key paintings once at icon import. Leave ink
    // black, highlights and the alpha silhouette intact on the dark slot.
    private static void slotContrast(Img a) {
        int[] bins = new int[256];
        int count = 0;
        for (int v : a.p) if ((v >>> 24) >= 128) {
            bins[(30 * (v >> 16 & 255) + 59 * (v >> 8 & 255) + 11 * (v & 255)) / 100]++;
            count++;
        }
        int mid = 0, left = count * 2 / 5;
        while (mid < 64 && (left -= bins[mid]) > 0) mid++;
        if (mid >= 64 || count == 0) return;
        double gamma = Math.max(.55, Math.log(64.0 / 255) / Math.log(Math.max(1,mid) / 255.0));
        int[] lift = new int[256];
        for (int i = 0; i < 256; i++) lift[i] = (int)Math.round(255 * Math.pow(i / 255.0, gamma));
        for (int i = 0; i < a.p.length; i++) {
            int v = a.p[i];
            a.p[i] = (v & 0xff000000) | lift[v >> 16 & 255] << 16 | lift[v >> 8 & 255] << 8 | lift[v & 255];
        }
    }
    private static byte[] icon(Path p) { Img a = Pictures.load(p); if (a == null) return new byte[ICON * ICON * 4]; a = Pictures.trim(Pictures.clear(a)); double s = ICON * .92 / Math.max(a.w, a.h); a = Pictures.scale(a, Math.max(1, (int) (a.w * s)), Math.max(1, (int) (a.h * s))); slotContrast(a); Img o = new Img(ICON, ICON); Pictures.put(o, a, (ICON - a.w) / 2, (ICON - a.h) / 2); /* the sheet of icons has its first row at the bottom */ Img f = new Img(ICON, ICON); for (int y = 0; y < ICON; y++) System.arraycopy(o.p, y * ICON, f.p, (ICON - 1 - y) * ICON, ICON); return bytes(f, null); }

    // ------------------------------------------------------------------ pictures of the interface
    private static final String[][] GUI = {{"window", "panel", "frame", "menu", "menu window", "menu panel", "window frame"}, {"button", "button normal"}, {"button hover", "button lit", "button highlighted"}, {"button off", "button disabled"}, {"button on", "button selected", "button pressed"}, {"slot", "item slot", "inventory slot"}, {"slot on", "slot selected", "item slot selected", "selected slot"}, {"tab"}, {"tab on", "tab selected"}, {"tooltip", "tool tip"}, {"heart", "heart full", "full heart", "health heart"}, {"heart empty", "empty heart"}, {"heart metal", "heart silver", "metal heart", "silver heart"}, {"heart gold", "gold heart", "golden heart"}, {"bar", "bar frame", "bar empty", "empty bar"}, {"stamina bar", "stamina", "stamina fill"}, {"mana bar", "mana", "mana fill"}, {"logo", "title", "title logo", "game logo", "hollowpeak"}, {"title background", "main menu background", "background"}};
    static void gui(engine.ui.Ui u) { Map<String, Path> m = Pictures.list("gui"); if (m.isEmpty()) return; ArrayList<String> n = new ArrayList<>(); ArrayList<Path> f = new ArrayList<>(); HashSet<String> left = new HashSet<>(m.keySet()); for (String[] g : GUI) for (String a : g) if (m.containsKey(Pictures.key(a))) { left.remove(Pictures.key(a)); n.add(g[0]); f.add(m.get(Pictures.key(a))); break; }
        List<Img> p = f.parallelStream().map(q -> { Img a = Pictures.load(q); return a == null ? new Img(1, 1) : Pictures.trim(Pictures.clear(a)); }).toList(); u.skin(n, p); used += n.size(); strange.addAll(left); Log.info(n.size() + " pictures for the interface in use"); for (String s : left) Log.info("nothing in the interface is called like this picture: " + m.get(s).getFileName()); }
}
