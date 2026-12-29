package hp;
import static hp.Blocks.*; import static engine.anim.Sculpt.*;
import engine.anim.*; import engine.gfx.*; import java.util.*;

/** Looks of everything held, dropped or shown as an icon. Weapons lie along +z with the grip at the origin and the edge towards -y. */
public final class Gear {
    public static final class Look { public double dx, dy, dz; public Bodies.Mesh mesh; /** Simpler, for the distance; only models of somebody else have it. */ Bodies.Mesh far; public float cx, cy, cz, size; /** Second hand's copy for paired weapons. */ public boolean pair; public double muzzleY, muzzleZ; /** It is a model from art/models. */ boolean own; /** Where the chain of a flail hangs. */ double ringZ; /** Colours of clothing. */ int a = 0xffffff, b = 0xffffff, c; /** Light of its rarity, see Bodies.aura. */ int aura; private static final java.util.Map<Bodies.Mesh, Double> THICK = java.util.Collections.synchronizedMap(new java.util.WeakHashMap<>());
        /** Half as wide as the handle where a hand closes around it: the mesh cut open at z = 0. Worked out before the mesh leaves for the graphics card. */
        public double thick() { Double known = THICK.get(mesh); if (known != null) return known; if (mesh.v == null) return .0105; double x0 = 9, x1 = -9, y0 = 9, y1 = -9; int[] v = mesh.v, t = mesh.i; for (int i = 0; i < t.length; i += 3) for (int e = 0; e < 3; e++) { int a = t[i + e] * Bodies.VERT, b = t[i + (e + 1) % 3] * Bodies.VERT; double p = Float.intBitsToFloat(v[a + 2]), q = Float.intBitsToFloat(v[b + 2]); if (p > 0 == q > 0) continue; double k = p / (p - q), x = Float.intBitsToFloat(v[a]) * (1 - k) + Float.intBitsToFloat(v[b]) * k, y = Float.intBitsToFloat(v[a + 1]) * (1 - k) + Float.intBitsToFloat(v[b + 1]) * k; if (x * x + y * y > .13 * .13) continue; x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y); y1 = Math.max(y1, y); } double r = x1 < x0 ? .0105 : Math.max(.007, Math.min(.085, (x1 - x0 + y1 - y0) / 4)); THICK.put(mesh, r); return r; }
    }
    private final HashMap<String, Look> made = new HashMap<>(); private final Renderer R; private final HashMap<String, Integer> icons = new HashMap<>(); public Gear(Renderer r) { R = r; prepare(r); Den.prepare(this); Furniture.prepare(this); }
    private static Renderer done; /** Loads the painted parts and everybody's models; has to come before the first creature is shaped. */ public static void prepare(Renderer r) { if (done == r) return; done = r; Relief.load(Gpu.res.resolve("gear")); Relief.upload(r); }
    /** The same, wider or narrower and in the colour of a dye. */ void stand(Look l, double x, double y, double z, double[] q, double wide, double s, boolean near, int dye) { Pose.put(m, 0, q, x, y, z, 0, 0, 0, wide, s, s); R.bodies.draw(near ? l.mesh : l.far, m, -1, 0, 0, null, dye, 0xffffff, 0, 0, 0, 0, -1, 0, 0); }
    /** Draws a piece of furniture at the place its own origin has. */ void stand(Look l, double x, double y, double z, double[] q, double s, boolean near) { Pose.put(m, 0, q, x, y, z, 0, 0, 0, s, s, s); R.bodies.draw(near ? l.mesh : l.far, m, -1, 0, 0, null, l.a, l.b, 0, 0, 0, 0, -1, 0, 0); }
    private static int dark(int c, double k) { return Math.min(255, (int) ((c >> 16 & 255) * k)) << 16 | Math.min(255, (int) ((c >> 8 & 255) * k)) << 8 | Math.min(255, (int) ((c & 255) * k)); }
    /** The headstone that stands where the hero fell. */ Look grave() { return made.computeIfAbsent("grave", k -> { Shape s = new Shape(); Marks.stone(s); return own(finish(s), Models.How.UPRIGHT, "Tombstone"); }); }
    private static Look finish(Shape s) { Look l = new Look(); double[] b = s.bounds(); l.cx = (float) (b[0] + b[3]) / 2; l.cy = (float) (b[1] + b[4]) / 2; l.cz = (float) (b[2] + b[5]) / 2; l.dx = b[3] - b[0]; l.dy = b[4] - b[1]; l.dz = b[5] - b[2]; l.size = (float) Math.max(b[5] - b[2], Math.max(b[4] - b[1], b[3] - b[0])); l.mesh = s.build(); return l; }
    /** Models from art/models that were already laid onto the game's shape. */ private final HashMap<String, Models.Made> own = new HashMap<>();
    /** Puts the first of these models that exists in place of a look's own shape. */
    /** A piece of the lizard folk's furniture in its true size: middle of the floor, or of the wall's foot, at the middle of its block. */
    Look den(Den q) { if (!Models.has(q.name)) return null; Shape s = new Shape(); double[] b = Models.box(q.name); double w = q.w > 0 ? q.w : b[3] - b[0], d = q.d > 0 ? q.d : b[5] - b[2], z = q.how == 1 ? -.5 + d / 2 : 0; s.paint(CLOTH, 0x808080).box(0, q.h / 2, z, w / 2, q.h / 2, d / 2); return own(finish(s), Models.How.FACING, q.name); }
    /** A model that is laid nowhere: it keeps the size and the origin of its file. What its picture marks as cloth takes a dye. */
    Look kit(String name) { Shape s = new Shape(); double[] b = Models.box(name); s.paint(CLOTH, 0x808080).box((b[0] + b[3]) / 2, (b[1] + b[4]) / 2, (b[2] + b[5]) / 2, (b[3] - b[0]) / 2, (b[4] - b[1]) / 2, (b[5] - b[2]) / 2); Look l = finish(s); Models.Made m = Models.fit(name, l.mesh, Models.How.FACING, 900); if (m == null || m.far() == null) return null; for (Bodies.Mesh q : m.near() == m.far() ? new Bodies.Mesh[]{m.near()} : new Bodies.Mesh[]{m.near(), m.far()}) for (int i = 7; i < q.v.length; i += Bodies.VERT) q.v[i] |= 1 << 10; l.own = true; l.mesh = m.near(); l.far = m.far(); l.a = l.b = 0xffffff; return l; }
    private Look own(Look l, Models.How how, String... names) { if (l == null) return null; for (String n : names) if (Models.has(n)) { Models.Made m = own.computeIfAbsent(n, k -> Models.fit(k, l.mesh, how)); if (m == null) return l; l.own = true; float[] b = m.box(); l.mesh = m.near(); l.far = m.far(); l.a = l.b = 0xffffff; l.cx = (b[0] + b[3]) / 2; l.cy = (b[1] + b[4]) / 2; l.cz = (b[2] + b[5]) / 2; l.dx = b[3] - b[0]; l.dy = b[4] - b[1]; l.dz = b[5] - b[2]; l.size = (float) Math.max(l.dx, Math.max(l.dy, l.dz)); return l; } return l; }
    /** What a weapon's model may be called. */ private static String[] called(Items.Tool t) { String h = Items.HEADS[t.head].name(); return t.type == Items.Type.FLAIL ? new String[0] : Arms.special(t.head) ? new String[]{t.name, h + t.type.label} : t.type == Items.Type.SWORD && h.equals("Nightglass") ? new String[]{t.name, h + t.type.label, "Dusk Falchion", t.type.label} : new String[]{t.name, h + t.type.label, t.type.label}; }
    // Models fitted to different metals may share both meshes. Shape each handle
    // exactly once, before upload, then let the fingers measure the finished grip.
    private final Set<Bodies.Mesh> fittedHandles=Collections.newSetFromMap(new WeakHashMap<>());
    private void handle(Look l,Items.Type type) {
        if(type.gun() || !fittedHandles.add(l.mesh)) return;
        double r=l.thick(), scale=Math.min(1,.0135/r);
        if(scale>=1) return;
        double span=switch(type) {
            case RAPIER,SWORD,DAGGERS -> .055;
            case HALBERD,SCYTHE,SPEAR,STAFF -> .31;
            case GREATSWORD -> .115;
            case PICK, AXE, SHOVEL -> .165;
            default -> .115;
        };
        narrow(l.mesh,scale,span);
        if(l.far!=null && fittedHandles.add(l.far))narrow(l.far,scale,span);
        Look.THICK.remove(l.mesh);
    }
    private static void narrow(Bodies.Mesh mesh,double scale,double span) {
        int[] v=mesh.v;
        if(v==null)return;
        for(int i=0;i<v.length;i+=Bodies.VERT) {
            double x=Float.intBitsToFloat(v[i]),y=Float.intBitsToFloat(v[i+1]),z=Math.abs(Float.intBitsToFloat(v[i+2]));
            double t=Math.min(1,Math.max(0,(z-span)/(.047+span*1.14)));
            double k=scale+(1-scale)*t*t*(3-2*t);
            v[i]=Float.floatToIntBits((float)(x*k));v[i+1]=Float.floatToIntBits((float)(y*k));
        }
    }
    public Look tool(Items.Tool t) { return made.computeIfAbsent(t.key(), k -> { Look l = weapon(t); Bodies.Mesh before = l.mesh; l = own(l, t.type == Items.Type.PISTOL || t.type == Items.Type.RIFLE || t.type == Items.Type.SCATTER ? Models.How.GUN : Models.How.HELD, called(t)); /* its metal takes the colour of what it was forged from */ if (l.mesh != before) l.a = Arms.metal(t.head); l.aura = t.rarity.aura(); handle(l,t.type); l.thick(); return l; }); } public Look of(Items.Stack s) { return s.id == Items.PESO ? peso(Peso.step(s.n)) : s.tool != null ? tool(s.tool) : s.wear != null ? wear(s.wear) : item(s.id); }
    /** Clothing and armor as a thing on its own, in the pose it was sculpted in; null while it is still being made. */
    private Look wear(Wear w) { if (w.slot == Wear.Slot.SHIELD) return shield(w); Look l = made.get(w.key()); if (l != null) return l; Cast.Model m = cast.wearable(0, w); if (m == null) return null; l = new Look(); l.mesh = m.near; float[] b = m.bounds(); l.cx = (b[0] + b[3]) / 2; l.cy = (b[1] + b[4]) / 2; l.cz = (b[2] + b[5]) / 2; l.dx = b[3] - b[0]; l.dy = b[4] - b[1]; l.dz = b[5] - b[2]; l.size = (float) Math.max(l.dx, Math.max(l.dy, l.dz)); l.a = w.color(); l.b = w.trim(); l.c = w.glow(); l.aura = w.rarity.aura(); made.put(w.key(), l); return l; } /** Where clothing models come from. */ public Cast cast;
    /** A pesoGem of one of the five colours. */ private Look peso(int step) { return made.computeIfAbsent("peso" + step, k -> { Shape s = new Shape(); money(s, step); Look l = finish(s); l.aura = Rarity.at(step).aura(); return l; }); }
    private static final int[] PESO_COLOR = {0xe6ecf2, 0x4fd066, 0x3f92ff, 0xa95cff, 0xffa824};
    /** An eight-sided cut stone with a rim of metal; richer ones are bigger, and the golden one wears a little crown of sparks. */
    private static void money(Shape s, int step) { int c = PESO_COLOR[step]; double k = .84 + step * .05; s.paint(GLOSS, c).glow(.22 + step * .10).lathe(8, 1.28, 1, -.125 * k, 0, -.125 * k, .135 * k, -.035 * k, .255 * k, .035 * k, .255 * k, .125 * k, .135 * k, .125 * k, 0); s.paint(METAL, step == 4 ? 0xffe9b0 : step == 0 ? 0x9aa2ac : 0xf2cf72).glow(0).lathe(8, 1.28, 1, -.040 * k, .250 * k, -.032 * k, .285 * k, .032 * k, .285 * k, .040 * k, .250 * k); s.paint(Sculpt.GLOW, mixed(c, 0xffffff, .55)).glow(.5 + step * .1); for (int f = -1; f <= 1; f += 2) s.at(0, 0, f * .128 * k).gem(0, 0, 0, .052 * k); s.at(0, 0, 0); if (step == 4) for (int i = 0; i < 6; i++) { double a = i * 1.0472; s.gem(Math.cos(a) * .32, Math.sin(a) * .40, 0, .022); } }
    private static int mixed(int a, int b, double t) { int r = 0; for (int q = 0; q < 24; q += 8) r |= (int) ((a >> q & 255) * (1 - t) + (b >> q & 255) * t) << q; return r; }
    public Look item(int id) { return made.computeIfAbsent("i" + id, k -> { Look l = own(id < 256 ? block(id) : thing(id), id < 256 && Furniture.TRUE[id] || Home.is(id) || Set.of("Enchanter", "Furnace", "Workbench", "Bed", "Chest", "Chair", "Lectern", "Lamp Post", "Lantern").contains(new Items.Stack(id, 1).name()) ? Models.How.FACING : Models.How.UPRIGHT, id < 256 && Furniture.TRUE[id] ? Furniture.file(id) : new Items.Stack(id, 1).name(), new Items.Stack(id, 1).name().replace("'", "")); l.aura = Rarity.of(id).aura(); return l; }); }

    // ---- forged weapons
    public static Look weapon(Items.Tool t) { return weapon(t, false); }
    /** For pictures: very long shafts become a little shorter and thin parts a little thicker, or they would be scratches in a slot; blades keep their true shape. Per type: where the head begins, length left of the shaft, thickness of shaft and head, length of the head. */
    private static final double[][] STOCKY = new double[Items.Type.values().length][]; static { s(Items.Type.PICK, 0.50, 0.85, 1.25, 1.05, 1.00); s(Items.Type.AXE, 0.44, 0.85, 1.25, 1.08, 1.00); s(Items.Type.SHOVEL, 0.60, 0.75, 1.35, 1.20, 1.05); s(Items.Type.HAMMER, 0.72, 0.65, 1.30, 1.10, 1.10); s(Items.Type.SWORD, 0.10, 1.00, 1.15, 1.15, 0.95); s(Items.Type.RAPIER, 0.11, 1.00, 1.25, 1.45, 0.85); s(Items.Type.GREATSWORD, 0.10, 0.85, 1.30, 1.20, 0.85); s(Items.Type.DAGGERS, 0.07, 1.00, 1.10, 1.10, 1.00); s(Items.Type.GREATAXE, 0.66, 0.65, 1.35, 1.02, 1.02); s(Items.Type.MACE, 0.50, 0.80, 1.30, 1.15, 1.15); s(Items.Type.SPEAR, 1.12, 0.45, 1.55, 1.60, 1.15); s(Items.Type.STAFF, 0.74, 0.55, 1.45, 1.35, 1.20); s(Items.Type.SCYTHE, 0.60, 0.70, 1.35, 1.12, 1.00); s(Items.Type.RIFLE, 0.16, 1.00, 1.10, 1.15, 0.85); s(Items.Type.SCATTER, 0.12, 1.00, 1.10, 1.15, 0.88); s(Items.Type.HALBERD, 0.80, 0.60, 1.45, 1.20, 1.10); }
    private static void s(Items.Type t, double... v) { STOCKY[t.ordinal()] = v; }
    private static Relief.Warp stocky(Items.Type t) { double[] f = STOCKY[t.ordinal()]; return f == null ? null : p -> { double z = p[2] - f[0], e = Noise.ss(-.10, .06, z), r = Math.hypot(p[0], p[1]), in = Math.min(r, .035), k = r < 1e-6 ? 1 : (in * (f[2] + (f[3] - f[2]) * e) + (r - in) * (1 + (f[3] - 1) * e)) / r; p[0] *= k; p[1] *= k; p[2] = f[0] + z * (z < 0 ? f[1] : f[4]); }; }
    private static Look weapon(Items.Tool t, boolean picture) {
        Look painted = Arms.look(t, picture ? stocky(t.type) : null); if (painted != null) { painted.pair = t.type == Items.Type.DAGGERS; return painted; }
        Materials.Head h = Items.HEADS[t.head]; Materials.Handle d = Items.HANDLES[t.handle]; Items.Gem g = Items.GEMS[t.gem]; int hc = h.color(), hm = h.mat(), dc = d.color(), dm = d.mat(), rar = t.rarity.ordinal(), wrap = WRAP[rar], trim = TRIM[rar]; Shape s = new Shape(); double big = 1; double mz = 0, my = 0;
        switch (t.type) {
            case SWORD -> { grip(s, -.10, .10, .014, dm, dc, wrap, trim); s.paint(METAL, trim).plate(.022, .35, .10, -.115, .135, -.105, .125, 0, .135, .105, .10, .115, .085, 0); s.paint(hm, hc).blade(.115, -.040, .040, .010, .20, -.034, .034, .010, .55, -.030, .030, .009, .78, -.034, .034, .008, .93, -.020, .020, .006, 1.0, -.002, .002, .001).paint(hm, dark(hc, .62)).blade(.12, -.010, .010, .0118, .62, -.007, .007, .0108, .70, -.001, .001, .003); gem(s, g, 0, 0, .112, .019); }
            case RAPIER -> { grip(s, -.10, .09, .012, dm, dc, wrap, trim); s.paint(METAL, trim).lathe(14, 1, 1, .075, .012, .085, .052, .100, .064, .118, .060, .108, .020).bar(6, 0, -.055, .098, .006, 0, -.075, .03, .006, 0, -.055, -.05, .006, 0, -.012, -.095, .006); s.paint(hm, hc).blade(.108, -.015, .015, .007, .60, -.011, .011, .006, 1.05, -.006, .006, .004, 1.12, -.001, .001, .001); gem(s, g, 0, 0, -.115, .017); }
            case GREATSWORD -> { grip(s, -.36, .10, .018, dm, dc, wrap, trim); s.paint(METAL, trim).plate(.032, .3, .09, -.165, .15, -.150, .135, 0, .15, .150, .09, .165, .075, 0); s.paint(hm, hc).blade(.12, -.055, .055, .015, .30, -.062, .062, .015, .95, -.056, .056, .013, 1.28, -.070, .070, .011, 1.50, -.030, .030, .007, 1.58, -.002, .002, .001).paint(hm, dark(hc, .6)).blade(.14, -.020, .020, .0175, .92, -.014, .014, .0155, 1.05, -.002, .002, .004); gem(s, g, 0, 0, .112, .028); }
            case DAGGERS -> { grip(s, -.075, .07, .013, dm, dc, wrap, trim); s.paint(METAL, trim).plate(.018, .35, .068, -.060, .092, -.050, .085, 0, .092, .042, .068, .050, .058, 0); s.paint(hm, hc).blade(.08, -.030, .026, .009, .20, -.036, .022, .008, .38, -.022, .024, .006, .52, .012, .016, .001); gem(s, g, 0, 0, -.085, .014); }
            case AXE -> { haft(s, -.12, .72, .016, dm, dc, wrap); s.paint(hm, hc).plate(.030, .55, .52, .030, .70, .030, .735, -.115, .690, -.225, .600, -.250, .500, -.215, .465, -.105).paint(hm, dark(hc, .7)).box(0, .040, .61, .020, .022, .055); s.paint(METAL, trim).lathe(8, 1, 1, .70, .022, .74, .018, .745, .0); gem(s, g, 0, -.06, .61, .020); }
            case PICK -> { haft(s, -.12, .68, .016, dm, dc, wrap); s.paint(hm, hc).plate(.030, .42, .60, .0, .66, -.02, .645, -.14, .575, -.30, .555, -.295, .580, -.14).plate(.030, .42, .60, .0, .575, .13, .545, .27, .565, .280, .640, .14, .66, .02).paint(hm, dark(hc, .75)).box(0, 0, .625, .028, .045, .045); gem(s, g, 0, 0, .672, .018); }
            case SHOVEL -> { haft(s, -.34, .66, .015, dm, dc, wrap); s.paint(dm, dc).bar(8, -.07, 0, -.34, .014, .07, 0, -.34, .014); s.paint(hm, dark(hc, .75)).lathe(8, 1, 1, .60, .020, .70, .026, .72, .016); s.paint(hm, hc).box(0, .004, .70, .085, .006, .03).face(new double[]{-.085, .0, .72}, new double[]{.085, .0, .72}, new double[]{.075, -.012, .92}, new double[]{-.075, -.012, .92}).face(new double[]{.085, .008, .72}, new double[]{-.085, .008, .72}, new double[]{-.075, -.004, .92}, new double[]{.075, -.004, .92}).face(new double[]{-.075, -.012, .92}, new double[]{.075, -.012, .92}, new double[]{0, -.010, 1.02}, new double[]{0, -.010, 1.02}).face(new double[]{.075, -.004, .92}, new double[]{-.075, -.004, .92}, new double[]{0, -.008, 1.02}, new double[]{0, -.008, 1.02}); gem(s, g, 0, .014, .67, .017); }
            case HAMMER -> { haft(s, -.40, .98, .021, dm, dc, wrap); s.paint(hm, hc).box(0, 0, .90, .085, .175, .092).paint(hm, dark(hc, .72)).box(0, -.185, .90, .098, .028, .105).box(0, .185, .90, .098, .028, .105); s.paint(METAL, trim).box(0, 0, .90, .092, .034, .099).lathe(8, 1, 1, .99, .032, 1.03, .026, 1.05, 0); gem(s, g, .094, 0, .90, .034); if (t.gem > 0) gem(s, g, -.094, 0, .90, .034); }
            case GREATAXE -> { haft(s, -.42, 1.10, .020, dm, dc, wrap); for (int k = -1; k <= 1; k += 2) s.paint(hm, hc).plate(.036, .55, .84, k * .03, 1.06, k * .03, 1.18, k * .17, 1.13, k * .30, .98, k * .345, .82, k * .30, .77, k * .17); s.paint(hm, dark(hc, .65)).box(0, 0, .96, .034, .050, .10); s.paint(METAL, trim).lathe(8, 1, 1, 1.08, .026, 1.12, .030, 1.24, 0); gem(s, g, 0, 0, .96, .040); }
            case MACE -> { haft(s, -.12, .62, .017, dm, dc, wrap); s.paint(hm, dark(hc, .8)).lathe(10, 1, 1, .56, .024, .60, .058, .70, .066, .78, .050, .84, .0); for (int k = 0; k < 6; k++) { double a = k * Math.PI / 3, x = Math.cos(a), y = Math.sin(a); s.paint(hm, hc).bar(5, x * .05, y * .05, .69, .026, x * .125, y * .125, .70, .002).bar(5, x * .045, y * .045, .76, .018, x * .085, y * .085, .80, .002); } gem(s, g, 0, 0, .85, .020); }
            case SPEAR -> { haft(s, -.62, 1.28, .015, dm, dc, wrap); s.paint(METAL, trim).lathe(8, 1, 1, 1.22, .024, 1.30, .026, 1.33, .014); s.paint(hm, hc).blade(1.31, -.022, .022, .010, 1.40, -.062, .062, .011, 1.52, -.040, .040, .009, 1.70, -.001, .001, .001); s.paint(CLOTH, t.gem > 0 ? g.color() : 0xa8402c).bar(5, 0, -.02, 1.24, .014, 0, -.09, 1.17, .010, .01, -.16, 1.13, .002); gem(s, g, 0, 0, 1.26, .024); }
            case STAFF -> { haft(s, -.80, .86, .018, dm, dc, wrap); s.paint(hm, hc).lathe(10, 1, 1, .84, .020, .88, .034, .96, .034, 1.0, .022, 1.02, 0).lathe(10, 1, 1, -.92, 0, -.90, .024, -.84, .032, -.78, .032, -.76, .018); s.paint(METAL, trim).bar(6, 0, .03, .98, .010, 0, .10, 1.06, .009, 0, .07, 1.18, .004).bar(6, 0, -.03, .98, .010, 0, -.10, 1.06, .009, 0, -.07, 1.18, .004); if (t.gem > 0) gem(s, g, 0, 0, 1.10, .042); }
            case SCYTHE -> { haft(s, -.62, 1.12, .017, dm, dc, wrap); s.paint(dm, dc).bar(6, 0, 0, .28, .011, 0, -.10, .30, .012); s.paint(hm, dark(hc, .7)).box(0, 0, 1.10, .024, .036, .045); double[][] c = {{1.12, .02, 1.05, .02}, {1.17, -.18, 1.075, -.16}, {1.17, -.40, 1.05, -.36}, {1.08, -.62, .97, -.55}, {.90, -.80, .83, -.72}, {.74, -.88, .74, -.88}}; s.paint(hm, hc); for (int k = 0; k < c.length - 1; k++) { double[] a = c[k], b = c[k + 1]; double w = .011; double[] o0 = {w, a[1], a[0]}, o1 = {w, b[1], b[0]}, e0 = {0, a[3], a[2]}, e1 = {0, b[3], b[2]}, n0 = {-w, a[1], a[0]}, n1 = {-w, b[1], b[0]}; s.face(e0, e1, o1, o0).face(e1, e0, n0, n1).face(o0, o1, n1, n0); s.face(o0, o1, e1, e0).face(n1, n0, e0, e1); } gem(s, g, 0, .01, 1.16, .022); }
            case PISTOL -> { my = .062; mz = .33; s.paint(dm, dc).plate(.022, .30, .045, .045, -.045, .050, -.075, -.060, -.045, -.085, .0, -.075, .022, .005); s.paint(METAL, trim).box(0, .058, .02, .020, .020, .075); s.at(0, .062, 0).paint(hm, hc).lathe(10, 1, 1, .08, .0, .08, .022, .10, .019, .27, .017, .28, .023, .32, .024, .32, .010, .30, .009).paint(hm, dark(hc, .6)).lathe(8, 1, 1, .02, .020, .08, .020).at(0, 0, 0).bar(6, 0, .078, -.045, .006, 0, .112, -.062, .007, 0, .120, -.045, .003); s.paint(METAL, trim).bar(6, 0, .035, .055, .005, 0, -.004, .062, .005, 0, -.008, .020, .005, 0, .020, .008, .004); gem(s, g, .020, .058, .02, .015); if (t.gem > 0) gem(s, g, -.020, .058, .02, .015); }
            case RIFLE -> { my = .058; mz = .95; s.paint(dm, dc).plate(.026, .22, .10, .060, -.14, .055, -.38, .010, -.40, -.100, -.36, -.110, -.16, -.020, .02, .005, .56, .020, .58, .050); s.paint(hm, hc).at(0, .058, 0).lathe(10, 1, 1, .05, 0, .05, .024, .18, .024, .20, .018, .84, .015, .86, .022, .94, .023, .94, .010, .92, .009).at(0, 0, 0).paint(METAL, trim).box(0, .058, .11, .027, .026, .075).box(0, .040, .54, .024, .026, .012).box(0, .040, .72, .021, .022, .010).lathe(8, 1, 1, .0, .001, .001, .001).bar(6, 0, .005, .06, .005, 0, -.045, .055, .005, 0, -.048, .0, .005, 0, -.005, -.03, .005); s.paint(hm, dark(hc, .55)).at(0, .108, 0).lathe(10, 1, 1, -.02, .0, -.02, .022, .02, .017, .14, .017, .18, .024, .18, 0).at(0, 0, 0); s.paint(Sculpt.GLOW, t.gem > 0 ? g.color() : 0x6ae0ff).glow(.8).at(0, .108, 0).lathe(10, 1, 1, .182, .019, .183, 0).at(0, 0, 0); gem(s, g, .028, .058, .11, .017); if (t.gem > 0) gem(s, g, -.028, .058, .11, .017); if (h.tier() >= 4) s.paint(hm, dark(hc, .5)).plate(.016, .2, .16, .010, .09, .010, .07, -.12, .12, -.135, .18, -.115); }
            default -> { my = .058; mz = .78; s.paint(dm, dc).plate(.028, .22, .10, .055, -.12, .055, -.34, .010, -.36, -.095, -.32, -.105, -.14, -.020, .02, .0); s.paint(hm, hc).at(.019, .060, 0).lathe(10, 1, 1, .06, 0, .06, .023, .72, .019, .74, .024, .78, .024, .78, .014, .70, .013).at(-.019, .060, 0).lathe(10, 1, 1, .06, 0, .06, .023, .72, .019, .74, .024, .78, .024, .78, .014, .70, .013).at(0, 0, 0); s.paint(dm, dc).box(0, .022, .36, .034, .024, .085); s.paint(METAL, trim).box(0, .050, .07, .040, .034, .055).box(0, .060, .60, .044, .010, .012).bar(6, 0, .005, .04, .005, 0, -.045, .035, .005, 0, -.048, -.015, .005, 0, -.005, -.04, .005); gem(s, g, .041, .050, .07, .020); if (t.gem > 0) gem(s, g, -.041, .050, .07, .020); } }
        adorn(s, t, rar, trim, wrap, picture); Relief.Warp f = picture ? stocky(t.type) : null; if (f != null) s.warp(f::at); Look l = finish(s); l.pair = t.type == Items.Type.DAGGERS; l.muzzleY = my; l.muzzleZ = mz; return l;
    }
    /** Fittings and leather by rarity: dull iron, brass, silver, gold, white gold. */
    static final int[] TRIM = {0x827b70, 0xc89a48, 0xccd8e8, 0xf2c24e, 0xfff2cc}, WRAP = {0x5a3626, 0x6e3c24, 0x2a4a86, 0x5c2c86, 0xa42a22};
    /** Colour of the light inside a precious weapon: its gem, else the nature of its metal, else its rarity. */
    static int shine(Items.Tool t) { if (t.gem > 0) return Items.GEMS[t.gem].color(); return switch (Items.HEADS[t.head].trait()) { case EMBER -> 0xff7a2a; case FROST -> 0x9ae0ff; case MOON -> 0xc8a8ff; case LIGHT -> 0xa8ffdc; case HEAVY -> 0x8a6aff; case MENDS -> 0x9ae060; case SHATTERS -> 0xb060ff; case SHADE -> 0x8a6aff; case WINTER -> 0x9ae8ff; case CINDER -> 0xff8a30; default -> t.rarity.color; }; }
    /** What rarity adds to a weapon: nothing for common ones, then bands, a line of light, runes and wings, and for legendary ones glowing edges, crowns and halos. */
    private static void adorn(Shape s, Items.Tool t, int rar, int trim, int wrap, boolean picture) {
        if (rar == 0) return; int g = shine(t), pale = 0xffffff & (g | 0x404040); double z0, z1, w, th, pom;
        switch (t.type) { case SWORD -> { z0 = .115; z1 = 1; w = .040; th = .0125; pom = -.145; } case RAPIER -> { z0 = .12; z1 = 1.12; w = .015; th = .0075; pom = -.135; } case GREATSWORD -> { z0 = .12; z1 = 1.58; w = .060; th = .018; pom = -.40; } case DAGGERS -> { z0 = .08; z1 = .48; w = .028; th = .0095; pom = -.115; } case SPEAR -> { z0 = 1.31; z1 = 1.69; w = .055; th = .012; pom = -.62; } default -> { z0 = z1 = w = th = pom = 0; } }
        if (w > 0) { double L = z1 - z0; s.paint(METAL, trim).lathe(10, 1, 1, z0 - .035, 0, z0 - .034, .024, z0 - .010, .026, z0 - .004, .012);
            if (rar >= 2) { s.paint(Sculpt.GLOW, g).glow(.55).blade(z0 + L * .03, -w * .13, w * .13, th * 1.12, z0 + L * .55, -w * .10, w * .10, th * 1.02, z0 + L * .72, -.001, .001, th * .5); s.paint(Sculpt.GLOW, g).glow(.5).gem(0, 0, pom, .013 + w * .12); }
            if (rar >= 3) { for (int k = 0; k < 4; k++) for (int e = -1; e <= 1; e += 2) s.paint(Sculpt.GLOW, pale).glow(.8).gem(e * th * .95, 0, z0 + L * (.12 + k * .13), w * .21); for (int e = -1; e <= 1; e += 2) { double b = t.type == Items.Type.SPEAR ? .02 : w + .035; s.paint(METAL, trim).bar(6, 0, e * b, z0 - .03, .013, 0, e * (b + .055), z0 + .015, .010, 0, e * (b + .085), z0 + .10, .002).bar(6, 0, e * b * .9, z0 - .03, .010, 0, e * (b + .035), z0 - .06, .008, 0, e * (b + .075), z0 - .11, .002); } }
            if (rar >= 4) { for (int e = -1; e <= 1; e += 2) { double b = w + .02; s.paint(METAL, 0xf2c24e).bar(6, 0, e * b, z0 - .01, .014, 0, e * (b + .075), z0 + .06, .011, 0, e * (b + .10), z0 + .20, .002).bar(6, 0, e * b, z0, .011, 0, e * (b + .045), z0 + .09, .008, 0, e * (b + .05), z0 + .27, .001); s.paint(Sculpt.GLOW, g).glow(1).bar(4, 0, e * w * 1.04, z0 + .03, .0045, 0, e * w * .98, z0 + L * .55, .0045, 0, e * w * .52, z0 + L * .90, .003, 0, 0, z1 + .015, .001); } s.paint(Sculpt.GLOW, pale).glow(1).gem(0, 0, z0 - .02, .030 + w * .15).gem(0, 0, z1 + .055, .012); s.paint(CLOTH, wrap).bar(5, 0, -.01, pom + .01, .010, .01, -.06, pom - .06, .009, .03, -.13, pom - .10, .002); }
            return; }
        if (t.type.gun()) { double end = t.type == Items.Type.PISTOL ? .30 : t.type == Items.Type.RIFLE ? .90 : .74, mid = end * .55, y = .060, rr = t.type == Items.Type.SCATTER ? .046 : .025; s.at(0, y, 0).paint(METAL, trim).lathe(10, 1, t.type == Items.Type.SCATTER ? .62 : 1, mid - .012, 0, mid - .012, rr, mid + .012, rr, mid + .012, 0).at(0, 0, 0);
            if (rar >= 2) s.paint(Sculpt.GLOW, g).glow(.7).bar(4, 0, y + rr * .92, .10, .0045, 0, y + rr * .85, end - .03, .0035); if (rar >= 3) for (int e = -1; e <= 1; e += 2) { s.paint(METAL, trim).bar(5, e * .026, y - .015, .05, .006, e * .034, y - .005, .15, .007, e * .026, y + .012, .27 * Math.min(1, end), .002); s.paint(Sculpt.GLOW, pale).glow(.8).gem(e * .031, y - .008, .10, .011); s.paint(METAL, trim).bar(5, 0, y + rr, end - .05, .008, e * .02, y + rr + .035, end - .08, .002); }
            if (rar >= 4) { for (int k = 0; k < 3; k++) { double z = end + .012 + k * .035, q = rr * (1.35 - k * .16); halo(s, 0, y, z, q, .0035, g, 10); } s.paint(Sculpt.GLOW, pale).glow(1).gem(0, y + rr + .022, .02, .016); s.paint(CLOTH, wrap).bar(5, 0, -.05, -.04, .010, .02, -.12, -.09, .009, .03, -.20, -.10, .002); } return; }
        double hz, hr, tip; boolean sideways = false; switch (t.type) { case AXE -> { hz = .60; hr = .15; tip = .76; } case PICK -> { hz = .62; hr = .11; tip = .70; } case SHOVEL -> { hz = .66; hr = .10; tip = .66; } case HAMMER -> { hz = .90; hr = .24; tip = 1.06; } case GREATAXE -> { hz = .96; hr = .20; tip = 1.25; } case MACE -> { hz = .69; hr = .17; tip = .87; } case STAFF -> { hz = 1.10; hr = .15; tip = 1.16; } default -> { hz = 1.10; hr = .15; tip = 1.18; } }
        double nk = hz - (t.type == Items.Type.HAMMER ? .13 : t.type == Items.Type.GREATAXE ? .24 : t.type == Items.Type.STAFF ? .28 : .16); for (int k = 0; k < Math.min(3, rar); k++) s.paint(METAL, trim).lathe(10, 1, 1, nk - k * .05 - .012, 0, nk - k * .05 - .012, .026, nk - k * .05 + .012, .026, nk - k * .05 + .012, 0);
        if (rar >= 2) { s.paint(Sculpt.GLOW, g).glow(.7).lathe(10, 1, 1, nk - .034, 0, nk - .034, .0235, nk - .016, .0235, nk - .016, 0); s.paint(Sculpt.GLOW, g).glow(.6).gem(0, 0, -.14 - (hz > .85 ? .30 : 0), .020); }
        if (rar >= 3) { for (int e = -1; e <= 1; e += 2) { s.paint(METAL, trim).bar(6, 0, e * .02, nk + .02, .012, 0, e * .075, nk + .05, .009, 0, e * .10, nk + .13, .002).bar(6, e * .02, 0, nk + .02, .010, e * .055, 0, nk + .05, .007, e * .065, 0, nk + .12, .002); for (int k = 0; k < 3; k++) s.paint(Sculpt.GLOW, pale).glow(.8).gem(e * .019, 0, nk - .19 - k * .07, .010); } s.paint(CLOTH, wrap).bar(5, 0, .02, nk - .12, .012, .02, .08, nk - .20, .011, .01, .17, nk - .25, .003); }
        if (rar >= 4) { /* in a picture the halo stands behind the head, where it can be seen */ if (picture) { double R = hr + .05; s.paint(Sculpt.GLOW, g).glow(1); for (int k = 0; k < 24; k++) { double a = k * .2618, b = a + .2618; if (t.type == Items.Type.SHOVEL) s.bar(4, Math.cos(a) * R, -.05, hz + Math.sin(a) * R, .008, Math.cos(b) * R, -.05, hz + Math.sin(b) * R, .008); else s.bar(4, -.05, Math.cos(a) * R, hz + Math.sin(a) * R, .008, -.05, Math.cos(b) * R, hz + Math.sin(b) * R, .008); } } else { halo(s, 0, 0, hz, hr + .075, .0055, g, 22); for (int k = 0; k < 4; k++) { double a = k * Math.PI / 2 + .785, x = Math.cos(a) * (hr + .075), y = Math.sin(a) * (hr + .075); s.paint(Sculpt.GLOW, pale).glow(1).gem(x, y, hz, .020); } } s.paint(METAL, 0xf2c24e).lathe(8, 1, 1, tip - .02, .030, tip + .01, .022, tip + .09, .001); s.paint(Sculpt.GLOW, pale).glow(1).gem(0, 0, tip + .12, .015); s.paint(CLOTH, wrap).bar(5, 0, -.02, nk - .12, .012, -.02, -.09, nk - .21, .011, -.01, -.20, nk - .28, .003); }
    }
    private static void halo(Shape s, double x, double y, double z, double r, double w, int c, int n) { s.paint(Sculpt.GLOW, c).glow(1); for (int k = 0; k < n; k++) { double a = k * 6.2832 / n, b = (k + 1) * 6.2832 / n; s.bar(4, x + Math.cos(a) * r, y + Math.sin(a) * r, z, w, x + Math.cos(b) * r, y + Math.sin(b) * r, z, w); } }
    /** A spell book: cloth and a plain clasp for common spells, up to gold corners, a glowing seal and floating runes. */
    private static void book(Shape s, Spell q) {
        int rar = q.rarity.ordinal(), trim = TRIM[rar], c = new int[]{0x7a5a3e, 0x3f7a52, 0x2c4f9c, 0x6a35a0, 0x9c2a22}[rar]; s.paint(LEATHER, c).box(0, .055, 0, .20, .012, .27).box(0, -.055, 0, .20, .012, .27).box(-.20, 0, 0, .014, .066, .27).paint(CLOTH, 0xf0e4c4).box(.006, 0, 0, .185, .044, .255);
        s.paint(LEATHER, dark(c, .7)); for (int k = -1; k <= 1; k++) s.box(-.21, 0, k * .16, .010, .058, .022); if (rar >= 1) s.paint(METAL, trim).box(.19, 0, 0, .022, .062, .035);
        for (int f = -1; f <= 1; f += 2) { double y = f * .068, r = .058 + rar * .008; s.paint(METAL, trim); if (rar > 0) for (int k = 0; k < 12; k++) { double a = k * .5236, b = a + .5236; s.bar(4, Math.cos(a) * r, y, Math.sin(a) * r, .008, Math.cos(b) * r, y, Math.sin(b) * r, .008); } s.paint(Sculpt.GLOW, q.color).glow(.3 + rar * .17); for (int k = 0; k < 3 + rar; k++) { double n = 3 + rar, a = k * 6.2832 / n + 1.571, b = a + 6.2832 / n * (rar == 0 ? 1 : 2); s.bar(4, Math.cos(a) * r * .92, y, Math.sin(a) * r * .92, .009, Math.cos(b) * r * .92, y, Math.sin(b) * r * .92, .009); } s.gem(0, y, 0, .020 + rar * .004);
            if (rar >= 2) for (int a = -1; a <= 1; a += 2) for (int b = -1; b <= 1; b += 2) s.paint(METAL, trim).box(a * .165, f * .060, b * .235, .038, .012, .038); if (rar >= 3) for (int k = 0; k < 8; k++) { double a = k * .7854; s.paint(METAL, trim).bar(4, Math.cos(a) * .10, y, Math.sin(a) * .10, .006, Math.cos(a) * .135, y, Math.sin(a) * .16, .002); s.paint(Sculpt.GLOW, q.color).glow(.8).gem(Math.cos(a) * .15, y, Math.sin(a) * .185, .010); } if (rar >= 4) { s.paint(Sculpt.GLOW, q.color).glow(1).gem(0, f * .15, 0, .042); for (int k = 0; k < 6; k++) { double a = k * 1.0472; s.gem(Math.cos(a) * .25, f * .09, Math.sin(a) * .25, .015); } } }
        s.zUp();
    }
    private static void grip(Shape s, double a, double b, double r, int dm, int dc, int wrap, int trim) { s.paint(dm, dc).lathe(8, .85, 1, a, 0, a, r, b, r * 1.05, b, 0).paint(LEATHER, wrap); for (double z = a + .02; z < b - .015; z += .026) s.lathe(8, .85, 1, z, r * 1.02, z + .010, r * 1.22, z + .020, r * 1.02); s.paint(METAL, trim).lathe(8, 1, 1, a - .035, 0, a - .030, r * 1.2, a - .012, r * 1.65, a + .004, r * 1.15); }
    private static void haft(Shape s, double a, double b, double r, int dm, int dc, int wrap) { s.paint(dm, dc).lathe(8, .85, 1, a, 0, a, r * 1.15, a + .03, r, (a + b) / 2, r * 1.08, b, r, b, 0).paint(LEATHER, wrap); for (double z = -.07; z < .07; z += .028) s.lathe(8, .85, 1, z, r * 1.06, z + .012, r * 1.24, z + .024, r * 1.06); if (b > .9) for (double z = .28; z < .42; z += .028) s.lathe(8, .85, 1, z, r * 1.06, z + .012, r * 1.24, z + .024, r * 1.06); }
    static void gem(Shape s, Items.Gem g, double x, double y, double z, double r) { if (g.item() == 0) return; s.paint(Sculpt.GLOW, g.color()).glow(.55).gem(x, y, z, r); }

    // ---- blocks and materials
    /** A block the way the hero has chosen to shape it, for the hand. */ Look form(int id, int shape) { return made.computeIfAbsent("form" + id + "/" + shape, k -> { Look l = shaped(Build.voxel(id, shape, 0, .9, false, new double[]{.8, .3, .2}, null)); l.size = 1; return l; }); }
    /** A block in one of the shapes of Shapes, for pictures. */
    Look shaped(int v) { int id = v & 255, s = v >> 8 & 127; int[] f = Blocks.FACE[id]; Shape o = new Shape(); int top = id == GRASS ? X_TURF_TOP : f[0], side = id == GRASS ? X_TURF_SIDE : f[1]; int[] lay = {top, side, f[2]}; if (s >= S_SLOPE_TOP && s < S_END) for (Shapes.Face a : Shapes.FACES[s]) { o.texture(lay[a.lay()], f[3]).glow(Blocks.GLOW[id]); if (id == GLASS) o.cut(); double[][] p = a.p(); double[][] q = new double[4][]; for (int i = 0; i < 4; i++) { double[] c = p[Math.min(i, p.length - 1)]; q[i] = new double[]{c[0] - .5, c[1] - .5, c[2] - .5}; } o.piece(q, a.t()); } else { float[][] b = s >= S_SLOPE && s < S_SLOPE + 4 || s >= S_CORNER && s < S_COUNT ? null : boxes(v); if (b == null) roof(o, s, lay, f[3]); else for (float[] c : b) for (int k = 0; k < 6; k++) { double[][] q = new double[4][], t = new double[4][]; for (int i = 0; i < 4; i++) { double u = i == 1 || i == 2 ? 1 : 0, w = i > 1 ? 1 : 0; double[] e = k == 0 ? new double[]{1, w, 1 - u} : k == 1 ? new double[]{0, w, u} : k == 2 ? new double[]{u, 1, 1 - w} : k == 3 ? new double[]{u, 0, w} : k == 4 ? new double[]{u, w, 1} : new double[]{1 - u, w, 0}; for (int j = 0; j < 3; j++) e[j] = c[j] + (c[j + 3] - c[j]) * e[j]; t[i] = k < 2 ? new double[]{k == 0 ? 1 - e[2] : e[2], 1 - e[1]} : k < 4 ? new double[]{e[0], k == 2 ? e[2] : 1 - e[2]} : new double[]{k == 4 ? e[0] : 1 - e[0], 1 - e[1]}; q[i] = new double[]{e[0] - .5, e[1] - .5, e[2] - .5}; } o.texture(lay[k == 2 ? 0 : k == 3 ? 2 : 1], f[3]).glow(Blocks.GLOW[id]); if (id == GLASS) o.cut(); o.piece(q, t); } } return finish(o); }
    /** Slopes, hips and valleys as one skin over their corners. */ private static void roof(Shape o, int s, int[] lay, int tint) { double[][] h = new double[2][2]; for (int x = 0; x < 2; x++) for (int z = 0; z < 2; z++) { int d = s < S_CORNER ? s - S_SLOPE : (s - S_CORNER) & 3; boolean px = d == 0 || d == 3, pz = d < 2; h[x][z] = s < S_CORNER ? d == 0 ? x : d == 1 ? 1 - x : d == 2 ? z : 1 - z : s < S_VALLEY ? (x == 1) == px && (z == 1) == pz ? 1 : 0 : (x == 1) != px && (z == 1) != pz ? 0 : 1; } double[][] c = {{0, h[0][1], 1}, {1, h[1][1], 1}, {1, h[1][0], 0}, {0, h[0][0], 0}}; boolean odd = s >= S_CORNER && ((s - S_CORNER) & 1) == 0; /* the fold runs through the special corner */ int[][] t = s < S_CORNER ? new int[][]{{0, 1, 2, 3}} : odd ? new int[][]{{1, 2, 3, 3}, {3, 0, 1, 1}} : new int[][]{{0, 1, 2, 2}, {2, 3, 0, 0}}; o.texture(lay[0], tint); for (int[] q : t) skin(o, c[q[0]], c[q[1]], c[q[2]], c[q[3]]); o.texture(lay[1], tint); for (int i = 0; i < 4; i++) { double[] a = c[i], b = c[(i + 1) % 4]; if (a[1] + b[1] < .01) continue; double[] A = {a[0], 0, a[2]}, B = {b[0], 0, b[2]}; if (a[1] < .01) skin(o, A, B, b, b); else if (b[1] < .01) skin(o, A, B, a, a); else skin(o, A, B, b, a); } }
    private static void skin(Shape o, double[]... p) { double[][] q = new double[4][], t = new double[4][]; boolean flat = p[0][0] != p[2][0] && p[0][2] != p[2][2] && Math.abs(p[0][0] - p[1][0]) + Math.abs(p[0][2] - p[1][2]) > 0 && !(p[0][1] == 0 && p[1][1] == 0 && p[2][0] == p[1][0] && p[2][2] == p[1][2]); for (int i = 0; i < 4; i++) { q[i] = new double[]{p[i][0] - .5, p[i][1] - .5, p[i][2] - .5}; t[i] = flat ? new double[]{p[i][0], p[i][2]} : new double[]{p[0][0] == p[1][0] ? p[i][2] : p[i][0], 1 - p[i][1]}; } o.piece(q, t); }
    static Look block(int id) {
        Shape s = new Shape(); int k = KIND[id]; if (id == TORCH) { s.paint(WOOD, 0x7a5638).box(0, 0, 0, .04, .24, .04).paint(Sculpt.GLOW, 0xffb048).glow(1).box(0, .29, 0, .055, .06, .055); return finish(s); } if (id == LANTERN) { s.paint(METAL, 0x4a4650).box(0, .19, 0, .15, .025, .15).box(0, -.19, 0, .15, .025, .15).box(.13, 0, .13, .018, .18, .018).box(-.13, 0, .13, .018, .18, .018).box(.13, 0, -.13, .018, .18, .018).box(-.13, 0, -.13, .018, .18, .018).paint(Sculpt.GLOW, 0xffc860).glow(1).box(0, 0, 0, .10, .16, .10); return finish(s); }
        if (id == DOOR || id == LADDER) { int[] x = id == DOOR ? new int[]{X_DOOR_LO, X_DOOR_HI} : new int[]{X_LADDER}; for (int i = 0; i < x.length; i++) { double y = id == DOOR ? i * .8 - .8 : -.4, w = .4; s.texture(x[i], 0xffffff); if (id == LADDER) s.cut(); s.face(new double[]{-w, y, .03}, new double[]{w, y, .03}, new double[]{w, y + .8, .03}, new double[]{-w, y + .8, .03}); s.face(new double[]{w, y, -.03}, new double[]{-w, y, -.03}, new double[]{-w, y + .8, -.03}, new double[]{w, y + .8, -.03}); } return finish(s); }
        if (k == K_PLANT || k == K_LEAF) { int x = switch (id) { case FL_RED -> X_FL_RED; case FL_YELLOW -> X_FL_YELLOW; case FL_BLUE -> X_FL_BLUE; case FL_WHITE -> X_FL_WHITE; case REED -> X_REED; case FERN -> X_FERN; case SAPLING -> X_SAPLING; case LILY -> X_LILY; case MOONBLOOM -> X_MOONBLOOM; case HEATHER -> X_HEATHER; default -> 0; }; if (Props.crop(id)) { crop(s, id); return finish(s); } if (id == GLOWCAP) { s.paint(SKIN, 0xd8e8e0).lathe(8, 1, 1, 0, .05, .22, .04).paint(Sculpt.GLOW, 0x7ae8ff).glow(.7).lathe(12, 1, 1, .18, .0, .18, .18, .24, .17, .32, .10, .35, 0); return finish(turnUp(s)); } if (id == GLOWFRUIT) { s.paint(Sculpt.GLOW, 0xffc050).glow(.8).lathe(12, 1, 1, -.2, 0, -.16, .13, 0, .19, .14, .12, .2, 0); return finish(turnUp(s)); } cutout(s, x, id == FERN ? 0x6f9c3e : 0xffffff); return finish(s); }
        if (id == BENCH || Props.is(id)) { furnishing(s, id); return finish(s); }
        int[] f = Blocks.FACE[id]; int side = f[1], top = f[0], bot = f[2], tint = f[3]; if (id == GRASS) { top = X_TURF_TOP; side = X_TURF_SIDE; } double h = id == BED ? .28 : id == CHEST ? .44 : .5, w = id == CHEST ? .46 : .5; double a = -w, b = w, c = -.5, e = c + h * 2, z0 = -w, z1 = w; double gl = Blocks.GLOW[id]; s.texture(side, tint).glow(gl); if (id == GLASS) { cube(s, a, c, z0, b, e, z1); s.texture(X_GLASS, 0xffffff); return cutCube(); }
        s.face(new double[]{b, c, z1}, new double[]{b, c, z0}, new double[]{b, e, z0}, new double[]{b, e, z1}).face(new double[]{a, c, z0}, new double[]{a, c, z1}, new double[]{a, e, z1}, new double[]{a, e, z0}).face(new double[]{a, c, z1}, new double[]{b, c, z1}, new double[]{b, e, z1}, new double[]{a, e, z1}).face(new double[]{b, c, z0}, new double[]{a, c, z0}, new double[]{a, e, z0}, new double[]{b, e, z0}); s.texture(top, tint).glow(gl).face(new double[]{a, e, z1}, new double[]{b, e, z1}, new double[]{b, e, z0}, new double[]{a, e, z0}); s.texture(bot, tint).glow(gl).face(new double[]{a, c, z0}, new double[]{b, c, z0}, new double[]{b, c, z1}, new double[]{a, c, z1}); return finish(s);
    }
    /** How much smaller a piece of furniture is as an item. */ static double shrink(int v) { double lo = 0, hi = 1; for (Props.Part a : Props.of(v).parts) if (a.kind() == Props.BOX) { hi = Math.max(hi, a.p()[4]); lo = Math.min(lo, Math.min(a.p()[0], a.p()[2])); } return 1 / Math.max(hi, 1 - 2 * lo); }
    private static void furnishing(Shape s, int v) { double k = shrink(v); for (Props.Part a : Props.of(v).parts) { double[] p = a.p(); if (a.tex() > 0) s.texture(a.tex(), Props.color(a, v)); else s.paint(a.glow() > .3 ? Sculpt.GLOW : CLOTH, Props.color(a, v)).glow(a.glow()); double X = (p[0] - .5) * k, Y = p[1] * k - .5, Z = (p[2] - .5) * k;
        switch (a.kind()) { case Props.BOX -> s.box((X + (p[3] - .5) * k) / 2, (Y + p[4] * k - .5) / 2, (Z + (p[5] - .5) * k) / 2, (p[3] - p[0]) * k / 2, (p[4] - p[1]) * k / 2, (p[5] - p[2]) * k / 2); case Props.ROD -> {
            double width = v == Props.WEB ? k * 2 : k;
            s.bar(Math.max(5, a.n()), X, Y, Z, p[6]*width, (p[3]-.5)*k, p[4]*k-.5, (p[5]-.5)*k, p[7]*width);
        } case Props.BALL -> s.gem(X, Y + p[4] * k * .4, Z, (p[3] + p[4]) * .5 * k); default -> { double l = Math.sqrt(p[3] * p[3] + p[4] * p[4] + p[5] * p[5]) / p[6]; s.bar(5, X, Y, Z, p[7] * k, X + p[3] / l * k * .7, Y + p[4] / l * k * .7, Z + p[5] / l * k * .7, p[7] * k, X + p[3] / l * k, Y + p[4] / l * k, Z + p[5] / l * k, .002); } } } }
    static Look web() {
        Shape s=new Shape();
        for(int sign:new int[]{-1,1}) {
            s.paint(CLOTH,0xdadcd6);
            double[] x={-.50,-.08,.50,.50,.50,.09,-.50,-.50,-.50};
            double[] y={.50,.50,.50,.04,-.50,-.50,-.50,.04,.50};
            for(int i=0;i<8;i++){
                s.bar(4,0,.5,0,.009,x[i],.5+y[i],sign*x[i],.007);
                for(int n=1;n<6;n++){
                    double k=n*.157;
                    double a=x[i]*k,b=y[i]*k,c=x[i+1]*k,d=y[i+1]*k,e=(a+c)*.45;
                    s.bar(4,a,.5+b,sign*a,.006,e,.5+(b+d)*.45,sign*e,.004,c,.5+d,sign*c,.006);
                }
            }
        }
        Look web=finish(s); web.far=web.mesh; return web;
    }
    static Look window() {
        Shape s=new Shape();
        // Leave the lights empty so no depth-only triangle can obscure the view.
        s.paint(WOOD,0x67452e);
        for(double a:new double[]{-.469,0,.469}) {
            double r=a==0?.024:.031;
            s.box(a,.50,0,r,.50,.044);
            s.box(0,.50+a,0,.50,r,.039);
        }
        s.paint(WOOD,0xb38a4c);
        for(double y:new double[]{.17,.83}) s.box(-.47,y,0,.032,.048,.052);
        s.box(.46,.5,0,.041,.022,.067);
        Look w=finish(s); w.far=w.mesh; return w;
    }
    void carpet(Look l,double x,double y,double z,double[] q,double w,double d,int dye) {
        Pose.put(m,0,q,x,y,z,0,0,0,w,1,d);
        R.bodies.draw(l.mesh,m,-1,0,0,dye,0xffffff,0,0,0,-1);
    }
    private static Look cutCube() { Shape s = new Shape(); s.texture(X_GLASS, 0xffffff); s.cut(); cube(s, -.5, -.5, -.5, .5, .5, .5); return finish(s); } private static void cube(Shape s, double a, double c, double z0, double b, double e, double z1) { s.box((a + b) / 2, (c + e) / 2, (z0 + z1) / 2, (b - a) / 2, (e - c) / 2, (z1 - z0) / 2); }
    private static void crop(Shape s, int id) { switch (id) {
        case Props.WHEAT -> { for (int i = 0; i < 7; i++) { double a = (i - 3) * .06; s.paint(HAIR, 0xd0ac50).bar(4, a * .4, -.45, 0, .010, a, .15, (i % 2) * .05, .010).paint(HAIR, 0xf0c45c).bar(5, a, .12, (i % 2) * .05, .035, a * 1.3, .42, (i % 2) * .05, .008); } s.paint(LEATHER, 0xa03a30).box(0, -.16, 0, .09, .03, .06); }
        case Props.CABBAGE -> { s.paint(SKIN, 0xa0ce6c).gem(0, 0, 0, .30); for (int i = 0; i < 6; i++) { double a = i * 1.047; s.paint(SKIN, i % 2 == 0 ? 0x76b054 : 0x88c060).gem(Math.cos(a) * .20, -.06, Math.sin(a) * .20, .20); } }
        case Props.PUMPKIN -> { for (int i = 0; i < 8; i++) { double a = i * .7854; s.paint(SKIN, i % 2 == 0 ? 0xf0922c : 0xe07f22).gem(Math.cos(a) * .17, -.04, Math.sin(a) * .17, .22); } s.paint(WOOD, 0x60803e).bar(6, 0, .10, 0, .04, .05, .30, .02, .025); }
        case Props.CARROT -> s.paint(SKIN, 0xf0822a).bar(9, 0, .10, 0, .11, 0, -.12, 0, .075, .02, -.44, 0, .004).paint(HAIR, 0x5aa040).bar(4, 0, .10, 0, .03, -.13, .42, 0, .006).bar(4, 0, .10, 0, .03, .02, .46, .06, .006).bar(4, 0, .10, 0, .03, .14, .40, -.04, .006);
        default -> { for (int i = 0; i < 10; i++) { int r = i < 4 ? 0 : i < 7 ? 1 : i < 9 ? 2 : 3; int k = i < 4 ? i : i < 7 ? i - 4 : i < 9 ? i - 7 : 0; s.paint(GLOSS, i % 2 == 0 ? 0x8a4aa8 : 0x7a3c98).gem((k - (3 - r) / 2.0) * .15, .14 - r * .14, (i % 2) * .06, .085); } s.paint(WOOD, 0x7a5a38).bar(5, 0, .16, 0, .02, .04, .38, 0, .016).paint(SKIN, 0x629c3e).gem(.14, .28, 0, .10); } } }
    private static Shape turnUp(Shape s) { return s.zUp(); } private static void cutout(Shape s, int x, int tint) { s.texture(x, tint); s.cut(); for (int k = 0; k < 2; k++) { double c = Math.cos(k * Math.PI / 2 + .7) * .5, d = Math.sin(k * Math.PI / 2 + .7) * .5; s.face(new double[]{-c, -.5, -d}, new double[]{c, -.5, d}, new double[]{c, .5, d}, new double[]{-c, .5, -d}); } }
    /** A bottle of potion: three shapes of glass, the brew glowing inside, a cork and a string. */
    private static void bottle(Shape s, Brew b) {
        int k = b.ordinal() % 3; double[][] glass = {{-.30, 0, -.29, .15, -.12, .23, .04, .15, .10, .07, .24, .07}, {-.30, 0, -.30, .17, .02, .17, .08, .07, .24, .07}, {-.30, 0, -.30, .22, -.20, .20, .02, .08, .12, .06, .24, .065}};
        s.paint(GLOSS, b.color).glow(.45).lathe(k == 1 ? 6 : 14, 1, 1, glass[k]).paint(GLOSS, 0xe8f4f8).lathe(12, 1, 1, .20, .09, .25, .09).paint(WOOD, 0x9a7048).lathe(10, 1, 1, .24, .06, .34, .07, .345, 0).paint(LEATHER, 0x6a4830).lathe(10, 1, 1, .13, .085, .16, .085).zUp();
    }
    /** A piece of meat: each cut has its own shape, roasted ones are darker with a browned rim. */
    private static void meat(Shape s, Meat.Cut k, int c, boolean raw) {
        int m = raw ? SKIN : LEATHER, bone = 0xf0e4cc, fat = raw ? 0xf6e2cc : 0xe0b070, rind = dark(c, .72);
        switch (k) {
            case HAUNCH -> s.paint(m, c).lathe(14, .8, 1, -.34, 0, -.30, .15, -.16, .25, .02, .24, .16, .14, .24, .06).paint(m, rind).lathe(14, .82, 1.02, -.02, .240, .02, .243, .06, .222).paint(BONE, bone).bar(8, 0, 0, .20, .045, 0, 0, .38, .042).gem(0, .05, .40, .068).gem(0, -.05, .40, .068);
            case LEG -> s.paint(m, c).lathe(12, .85, 1, -.30, 0, -.26, .11, -.12, .19, .04, .15, .16, .06, .20, .04).paint(BONE, bone).bar(8, 0, 0, .18, .032, 0, 0, .34, .030).gem(0, .034, .355, .044).gem(0, -.034, .355, .044);
            case LONG_LEG -> s.paint(m, c).bar(10, 0, -.12, -.36, .02, 0, -.10, -.30, .10, 0, -.04, -.12, .135, 0, .06, .06, .065).bar(9, 0, .06, .06, .066, 0, .02, .18, .058, 0, -.06, .30, .030).paint(BONE, bone).bar(7, 0, -.05, .28, .022, 0, -.10, .38, .020).gem(0, -.115, .40, .032);
            case STEAK -> s.paint(SKIN, fat).plate(.055, .10, -.38, -.02, -.32, -.22, -.12, -.30, .10, -.26, .30, -.22, .38, -.06, .34, .14, .18, .26, -.04, .24, -.24, .20).paint(m, c).plate(.075, .10, -.32, -.02, -.27, -.18, -.10, -.24, .08, -.21, .25, -.17, .31, -.05, .28, .10, .14, .20, -.04, .18, -.20, .15).paint(BONE, bone).bar(6, .058, -.18, .02, .020, .062, .02, .00, .020, .058, .16, .04, .018).bar(6, .060, .02, .00, .018, .058, .06, .20, .014).bar(6, -.058, -.18, .02, .020, -.062, .02, .00, .020, -.058, .16, .04, .018);
            case CHOP -> s.paint(SKIN, fat).plate(.055, .12, -.34, .02, -.30, -.18, -.12, -.27, .08, -.20, .14, -.02, .06, .16, -.12, .24, -.28, .18).paint(m, c).plate(.075, .12, -.28, .02, -.25, -.13, -.11, -.20, .04, -.15, .08, -.01, .02, .12, -.12, .18, -.24, .13).paint(BONE, bone).bar(7, 0, -.10, .06, .036, 0, -.02, .22, .030, 0, .12, .38, .028).gem(0, .135, .40, .040);
            case ROLL -> { s.paint(m, c).lathe(14, 1, 1, -.32, 0, -.31, .14, -.22, .19, .22, .19, .31, .14, .32, 0).paint(SKIN, fat).lathe(14, 1, 1, -.328, 0, -.326, .06, -.322, .10); for (int i = -2; i <= 2; i++) s.paint(CLOTH, 0xefe2c4).lathe(14, 1, 1, i * .10 - .012, .190, i * .10, .203, i * .10 + .012, .190); s.paint(HAIR, 0x5a8a3e).bar(4, 0, .20, -.26, .010, .02, .215, 0, .012, 0, .20, .24, .008); }
            case TAIL -> { s.paint(LEATHER, raw ? 0x5c7042 : 0x54482c).lathe(12, 1, .8, -.32, .215, .10, .15, .36, .05, .40, 0).paint(SKIN, c).lathe(12, 1, .8, -.335, 0, -.33, .19, -.31, .20).paint(BONE, bone).lathe(8, 1, 1, -.350, 0, -.345, .045, -.33, .05); for (int i = 0; i < 6; i++) s.paint(LEATHER, raw ? 0x42522e : 0x3c321e).bar(5, 0, .17 - i * .020, -.24 + i * .095, .040 - i * .004, 0, .235 - i * .024, -.26 + i * .095, .004); }
        }
    }
    Look bow(int frame) {
        if(frame==0)return item(Items.BOW);
        return made.computeIfAbsent("draw "+frame,k->{
            Shape s=new Shape(); Bow.make(s,frame/(double)Bow.FRAMES);return finish(s);
        });
    }
    private static Look thing(int id) {
        Shape s = new Shape(); Random r = new Random(id); Spell sp = Spell.of(id); if (sp != null) { book(s, sp); return finish(s); } Brew brew = Brew.of(id); if (brew != null) { bottle(s, brew); return finish(s); } if (Meat.of(id) != null) { meat(s, Meat.of(id).cut, Meat.raw(id) ? Meat.of(id).rawColor : Meat.of(id).roastColor, Meat.raw(id)); return finish(s); } switch (id) {
            case Items.BOW -> Bow.make(s,0);
            case Items.ARROW, Items.FIRE_ARROW, Items.ICE_ARROW, Items.VENOM_ARROW -> Bow.arrow(s,id);
            case Items.STICK -> s.paint(WOOD, 0x8a6240).bar(6, -.03, 0, -.4, .035, .02, .02, 0, .032, -.01, -.01, .4, .026).bar(5, .02, .02, .05, .018, .10, .05, .18, .008);
            case Items.COALS -> { for (int i = 0; i < 4; i++) s.paint(Sculpt.STONE, 0x2c2a34).gem(r.nextDouble() * .2 - .1, r.nextDouble() * .2 - .1, r.nextDouble() * .24 - .12, .15 + r.nextDouble() * .06); } case Items.NIGHTSHARD -> { for (int i = 0; i < 4; i++) s.paint(GLOSS, i % 2 == 0 ? 0x3a2468 : 0x5a3c98).glow(.12).blade(-.30 + i * .05, -.09 + i * .012, .05, .05, -.05, -.10, .08, .045, .34 - i * .07, -.01, .01, .004); } case Items.RAW_COPPER, Items.RAW_IRON, Items.RAW_GOLD, Items.RAW_EMBER, Items.RAW_FROST, Items.RAW_MOON, Items.RAW_SKY, Items.RAW_STAR -> { int c = Materials.color(id); for (int i = 0; i < 5; i++) s.paint(i % 2 == 0 ? Sculpt.STONE : METAL, i % 2 == 0 ? 0x86827e : c).glow(i % 2 == 1 && id >= Items.RAW_EMBER ? .4 : 0).gem(r.nextDouble() * .24 - .12, r.nextDouble() * .2 - .1, r.nextDouble() * .24 - .12, .13 + r.nextDouble() * .07); }
            case Items.COPPER_BAR, Items.IRON_BAR, Items.GOLD_BAR, Items.EMBER_BAR, Items.FROST_BAR, Items.MOON_BAR, Items.SKY_BAR, Items.STAR_BAR -> ingot(s, Materials.color(id));
            case Items.RUBY_GEM, Items.SAPPHIRE_GEM, Items.DIAMOND_GEM, Items.LUMINITE_GEM, Items.AMBER_GEM -> { int c = id == Items.RUBY_GEM ? 0xff3448 : id == Items.SAPPHIRE_GEM ? 0x4284ff : id == Items.DIAMOND_GEM ? 0xb0f4ff : id == Items.LUMINITE_GEM ? 0x50ffd6 : 0xffa628; jewel(s, c, id == Items.LUMINITE_GEM); }
            case Items.BONES -> s.paint(BONE, 0xe8dcc0).bar(8, 0, 0, -.28, .045, 0, 0, .28, .045).gem(0, .06, .32, .085).gem(0, -.06, .32, .085).gem(0, .06, -.32, .085).gem(0, -.06, -.32, .085); case Items.HIDE -> s.paint(LEATHER, 0x9a6a44).plate(.03, .1, -.36, -.22, -.10, -.30, .16, -.26, .38, -.30, .32, 0, .38, .28, .10, .24, -.14, .30, -.36, .24, -.30, 0); case Items.FEATHER -> s.paint(FEATHER, 0xf0e8dc).blade(-.38, -.01, .01, .004, -.22, -.08, .06, .006, .10, -.11, .08, .006, .34, -.05, .05, .005, .42, 0, .002, .001).paint(BONE, 0xd8c8a8).bar(5, 0, 0, -.46, .010, 0, 0, .30, .006);
            case Items.MEAT, Items.ROAST -> { int c = id == Items.MEAT ? 0xc84a4a : 0x8a4a28; s.paint(id == Items.MEAT ? SKIN : LEATHER, c).lathe(12, .8, 1, -.30, 0, -.24, .16, -.08, .25, .10, .20, .20, .08, .22, .05).paint(BONE, 0xf0e4cc).bar(8, 0, 0, .18, .04, 0, 0, .38, .04).gem(0, .045, .40, .065).gem(0, -.045, .40, .065); } case Items.EGG -> s.paint(BONE, 0xf4e6cc).lathe(14, 1, 1, -.24, 0, -.21, .11, -.08, .19, .06, .18, .18, .11, .27, 0).zUp(); case Items.FRIED_EGG -> s.paint(SKIN, 0xfaf6ee).lathe(14, 1, .86, -.03, 0, -.03, .32, .0, .33, .03, .26, .035, 0).paint(GLOSS, 0xf8b030).lathe(12, 1, 1, .03, .15, .08, .12, .11, 0).zUp();
            case Items.JELLY -> {
                s.paint(GLOSS,0x348926).lathe(26,1,1,-.17,0,-.17,.225,-.13,.272,-.04,.242,.07,.22,.14,.186,.18,.137,.20,.08,.21,0).zUp();
                for(int i=0;i<8;i++){
                    double a=i*.7854;
                    s.paint(GLOSS,i%2==0?0x4eba27:0x81db39).gem(.206*Math.sin(a),-.117,.206*Math.cos(a),.073);
                    s.paint(GLOSS,0xd4ff94).glow(.22).gem(.185*Math.sin(a),.116,.185*Math.cos(a),i%3==0?.035:.017);
                }
            } case Items.FANG -> s.paint(BONE, 0xf0e6d0).bar(8, 0, -.05, -.30, .09, 0, .03, -.05, .075, 0, .06, .16, .045, 0, .02, .36, .002); case Items.ANTLER -> s.paint(BONE, 0xd8c09a).bar(7, 0, -.10, -.36, .045, 0, .0, -.12, .04, 0, -.02, .16, .032, 0, .12, .38, .004).bar(6, 0, 0, -.12, .03, 0, .18, .02, .004).bar(6, 0, -.02, .12, .026, 0, -.18, .26, .004); case Items.PESO -> money(s, 1);
            case Items.BERRIES -> berries(s);
            case Items.BUTTER -> s.paint(SKIN, 0xf6dc7a).box(0, 0, 0, .16, .09, .26).paint(CLOTH, 0xf0ead8).box(0, -.10, 0, .24, .02, .34); case Items.APPLE -> s.paint(GLOSS, 0xd8342c).lathe(14, 1, 1, -.22, 0, -.20, .13, -.06, .24, .08, .24, .17, .14, .13, 0).paint(WOOD, 0x6a4a2c).bar(5, 0, 0, .13, .018, .02, 0, .27, .012).zUp();
            case Items.GRAVEBELL -> s.paint(METAL, 0xb89038).lathe(16, 1, 1, -.34, .30, -.30, .26, -.10, .20, .06, .14, .10, 0).paint(WOOD, 0x3a2c30).bar(8, 0, 0, .10, .04, 0, 0, .40, .05).zUp(); case Items.QUILTS -> {
                for(int i=-1;i<=1;i++) {
                    s.paint(CLOTH,i<0?0x46636a:i==0?0xdaa354:0xb15264).box(0,.115*i,0,.29,.052,.22);
                    for(int j=-3;j<=3;j++) s.paint(CLOTH,0xf6d99b).bar(6,j*.08,.115*i,.22,.007,j*.08,.115*i-.038,.23,.005);
                }
                for(int j:new int[]{-1,1})s.paint(LEATHER,0x654433).box(.158*j,0,0,.023,.181,.232);
            }
            case Items.MENDING -> {
                for(int i=-1;i<=1;i++){
                    s.at(i*.196,0,0).paint(WOOD,0xc3935d).lathe(18,1,1,-.16,0,-.16,.098,-.13,.098,-.13,.043,.13,.043,.13,.098,.16,.098,.16,0);
                    for(int j=-6;j<=6;j++) s.paint(CLOTH,i<0?0x9f3640:i==0?0x48777f:0xffcc64).bar(16,0,0,j*.019-.009,.085,0,0,j*.019+.008,.084);
                }
                s.at(0,0,0).paint(METAL,0xfafade).bar(6,-.24,-.1,-.16,.009,.21,-.1,.24,.002).zUp();
            }
            case Items.TEACUPS -> {
                for(int j:new int[]{-1,1}) s.at(j*.18,0,0).paint(GLOSS,0xffebc5).lathe(24,1,1,-.11,0,-.11,.08,-.06,.125,.10,.145,.11,.132,-.04,.107,-.08,0)
                    .bar(9,j*.12,0,.08,.014,j*.20,0,.07,.016,j*.207,0,-.005,.016,j*.12,0,-.05,.014)
                    .paint(METAL,0xcf9347).lathe(24,1,1,.08,.144,.097,.148);
                s.at(0,0,0).zUp();
            } case Items.DROWSE -> { s.paint(SKIN, 0xc8a0c0).lathe(12, 1.15, .8, -.34, 0, -.30, .13, -.14, .21, .14, .21, .30, .13, .34, 0); for (int i = -2; i <= 2; i++) s.paint(Sculpt.GLOW, 0xb8a0ff).glow(.4).bar(4, -.14, .13, i * .12 - .03, .012, 0, .165, i * .12, .020, .14, .13, i * .12 + .03, .012); }
            case Items.SHROOM -> s.paint(SKIN, 0xf0e2cc).lathe(10, 1, 1, -.26, 0, -.26, .09, 0, .07).paint(SKIN, 0xc8483a).lathe(14, 1, 1, -.02, .0, -.03, .26, .06, .25, .18, .15, .23, 0).zUp(); case Items.STEW, Items.PIE -> { int c = id == Items.STEW ? 0xb87848 : 0xb0344a; s.paint(id == Items.STEW ? WOOD : SKIN, id == Items.STEW ? 0x8a5c38 : 0xd8a860).lathe(16, 1, 1, -.18, 0, -.18, .16, .0, .30, .08, .33, .08, .29, .04, .28).paint(SKIN, c).lathe(16, 1, 1, .05, .285, .06, 0).zUp(); for (int i = 0; i < 4; i++) s.paint(SKIN, id == Items.STEW ? 0xe8d0a8 : 0xe0b068).gem(Math.cos(i * 1.7) * .14, .08, Math.sin(i * 1.7) * .14, .055); }
            case Items.BREAD -> { s.paint(SKIN, 0xd8954a).lathe(12, 1.15, .8, -.38, 0, -.34, .12, -.18, .20, .18, .20, .34, .12, .38, 0); for (int i = -2; i <= 2; i++) s.paint(SKIN, 0xf4cf8a).bar(4, -.14, .13, i * .12 - .03, .012, 0, .165, i * .12, .020, .14, .13, i * .12 + .03, .012); }
            case Items.HONEY -> s.paint(GLOSS, 0xf0a828).glow(.12).lathe(12, 1, 1, -.30, 0, -.30, .19, -.24, .24, .06, .24, .14, .17).paint(CLOTH, 0xe8d8b0).lathe(12, 1, 1, .14, .21, .16, .22, .24, .19, .27, 0).paint(LEATHER, 0x9a5a34).lathe(12, 1, 1, .125, .18, .15, .185).zUp(); case Items.FISH, Items.GRILLED_FISH -> { int c = id == Items.FISH ? 0x7fb0c8 : 0xc07a3c; s.paint(id == Items.FISH ? GLOSS : SKIN, c).lathe(12, .45, 1, -.40, 0, -.34, .08, -.16, .17, .08, .15, .26, .05).plate(.012, .4, .24, 0, .44, .17, .38, 0, .44, -.17).plate(.012, .4, -.10, .13, .04, .26, .12, .12).paint(GLOSS, 0x1a1c22).gem(.05, .04, -.28, .024).gem(-.05, .04, -.28, .024); if (id == Items.GRILLED_FISH) for (int i = 0; i < 3; i++) s.paint(LEATHER, 0x5a3218).bar(4, .062, -.08, -.18 + i * .12, .010, .070, .09, -.14 + i * .12, .010); }
            case Items.FIBER -> { for (int i = 0; i < 7; i++) s.paint(HAIR, i % 2 == 0 ? 0xa8b85a : 0x8a9a48).bar(4, -.1 + i * .033, 0, -.38, .012, -.05 + i * .016, .03, 0, .014, -.12 + i * .04, 0, .38, .006); s.paint(HAIR, 0x7a6a3a).lathe(8, 1, .5, -.05, .085, .05, .085); } case Items.SHOT -> { for (int i = 0; i < 5; i++) s.paint(METAL, 0xd89a4a).at((i % 3) * .16 - .16, i / 3 * .16 - .08, 0).lathe(8, 1, 1, -.20, 0, -.20, .06, .06, .06).paint(METAL, 0x8a8f9c).lathe(8, 1, 1, .06, .055, .16, .04, .22, 0); s.at(0, 0, 0); } case Items.SHELLS -> { for (int i = 0; i < 4; i++) s.paint(METAL, 0xe0b04a).at((i % 2) * .22 - .11, i / 2 * .22 - .11, 0).lathe(10, 1, 1, -.24, 0, -.24, .10, -.12, .10).paint(LEATHER, 0xb0392e).lathe(10, 1, 1, -.12, .092, .20, .092, .22, 0); s.at(0, 0, 0); }
            case Items.POWDER -> s.paint(CLOTH, 0x9a7a54).lathe(12, 1, 1, -.24, 0, -.22, .18, -.05, .24, .10, .15, .14, .07, .22, .13, .22, 0).zUp().paint(METAL, 0xe05030).box(0, .13, 0, .09, .012, .09); case Items.RELIC -> s.paint(METAL, 0xe8b84a).lathe(14, 1, 1, -.20, .24, -.17, .21, -.02, .17, .10, .11, .15, 0).zUp().paint(METAL, 0xb8863a).box(0, .20, 0, .05, .06, .03).paint(Sculpt.GLOW, 0x9fe8ff).glow(.8).box(0, -.20, 0, .05, .05, .05); case Items.CORE -> { s.paint(Sculpt.STONE, 0x7a7670).lathe(8, 1, 1, -.12, 0, -.12, .28, .12, .28, .12, .20, .05, .19).paint(Sculpt.GLOW, 0x58f0dc).glow(1).lathe(10, 1, 1, .04, .19, .12, .12, .15, 0); } case Items.GLIDER -> glider(s); case Items.BOAT -> Boat.hull(s); case Items.SAIL -> Boat.sail(s); case Items.TONIC -> s.paint(GLOSS, 0x5ad0a0).lathe(12, 1, 1, -.30, 0, -.28, .16, -.10, .22, .04, .15, .10, .07, .22, .07).paint(WOOD, 0x9a7048).lathe(10, 1, 1, .20, .06, .32, .07, .32, 0).zUp(); case Items.OGREBONE -> s.paint(BONE, 0xe0d2b0).bar(9, 0, 0, -.30, .085, 0, .01, .30, .075).gem(0, .10, .34, .13).gem(0, -.10, .34, .13).gem(0, .11, -.34, .14).gem(0, -.11, -.34, .14).paint(BONE, 0xb8a47c).bar(5, .06, .02, -.12, .012, .075, .04, .10, .010);
            case Items.SINEW -> { for (int i = 0; i < 6; i++) { double y = -.10 + i * .04; s.paint(LEATHER, i % 2 == 0 ? 0x7c8c6c : 0x9aa888).bar(6, y, .03 * Math.sin(i), -.38, .02, -y * .4, .05 * Math.cos(i * 2), 0, .034, y * .9, 0, .38, .016); } s.paint(LEATHER, 0x5c6a50).lathe(9, 1, .8, -.04, .13, .04, .13); }
            case Items.MIMICWOOD -> { s.paint(WOOD, 0x8c5a34).box(0, 0, 0, .30, .07, .13).paint(WOOD, 0x6a4024).box(0, .02, .02, .31, .02, .135); for (int i = -3; i <= 3; i++) s.paint(BONE, 0xf4ead0).bar(5, i * .075, .07, .10, .026, i * .075, .17, .11, .002); s.paint(Sculpt.GLOW, 0xffd040).glow(.9).gem(-.14, 0, .14, .035).gem(.14, 0, .14, .035); }
            case Items.SILK -> { s.paint(CLOTH, 0xeceef8).lathe(14, 1, 1, -.22, 0, -.20, .13, -.08, .22, .08, .22, .20, .13, .22, 0); for (int i = 0; i < 5; i++) { double t = i * .63; s.paint(CLOTH, 0xffffff).bar(4, Math.cos(t) * .23, Math.sin(t) * .23, -.12, .012, 0, .235, .02 * i, .012, -Math.cos(t) * .23, Math.sin(t) * .2, .14, .012); } }
            case Items.VENOMFANG -> s.paint(BONE, 0xe8e0c0).bar(8, 0, -.07, -.32, .10, 0, .03, -.06, .08, 0, .05, .16, .045, 0, -.01, .36, .002).paint(LEATHER, 0x4a3c38).lathe(9, 1, 1, -.38, 0, -.38, .13, -.26, .12).paint(Sculpt.GLOW, 0x9ce04a).glow(.8).gem(0, -.03, .40, .05).gem(0, .06, .12, .035);
            case Items.CHITIN -> { for (int i = 0; i < 4; i++) s.paint(METAL, i % 2 == 0 ? 0xb4702c : 0xd89040).at(0, -.02 + i * .035, -.24 + i * .15).lathe(14, 1.3, .5, -.10, 0, -.08, .16, .02, .21, .10, .18, .11, 0); s.at(0, 0, 0); }
            case Items.ROYALJELLY -> s.paint(GLOSS, 0xf8dc7a).glow(.5).lathe(8, 1, 1, -.24, 0, -.22, .20, .04, .24, .16, .18, .22, .02).zUp().paint(METAL, 0xf2c24e).lathe(8, 1, 1, .16, .20, .20, .22, .28, .20).zUp().paint(Sculpt.GLOW, 0xfff4b0).glow(1).gem(0, .30, 0, .06);
            case Items.WRAITHCLOTH -> s.paint(CLOTH, 0x4a5270).plate(.02, 0, -.36, -.26, -.18, -.30, .10, -.22, .34, -.08, .24, .02, .38, .12, .22, .26, .32, .28, -.04, .22, -.30).paint(Sculpt.GLOW, 0x9adcff).glow(.7).bar(4, .025, -.18, -.12, .008, .025, .0, .06, .010, .025, .16, -.06, .008);
            case Items.DRAGONSCALE -> { for (int i = 0; i < 3; i++) s.paint(METAL, i == 1 ? 0xc8503a : 0xa03828).at((i - 1) * .16, i % 2 * .06, i == 1 ? .10 : -.06).plate(.03, 0, -.28, -.15, -.10, -.16, .10, 0, .30, .16, .10, .15, -.10); s.at(0, 0, 0); }
            case Items.DRAGONTOOTH -> s.paint(BONE, 0xf4ead2).bar(9, 0, -.10, -.36, .13, 0, .04, -.10, .11, 0, .08, .14, .065, 0, .0, .42, .002).paint(METAL, 0xb0463a).lathe(10, 1, 1, -.42, 0, -.42, .15, -.32, .145);
            case Items.DRAGONHEART -> s.paint(GLOSS, 0xd8302c).glow(.55).gem(-.09, .06, 0, .19).gem(.09, .06, 0, .19).lathe(10, 1, .8, -.32, 0, -.10, .20, .06, .26, .10, 0).zUp().paint(Sculpt.GLOW, 0xffb050).glow(1).gem(0, .02, .16, .06).paint(METAL, 0x8a2420).bar(7, 0, .18, 0, .06, .05, .34, 0, .045);
            case Items.MINOHORN -> s.paint(BONE, 0xe8dcc0).bar(10, -.30, .16, 0, .012, -.20, -.02, 0, .05, 0, -.12, 0, .085, .20, -.04, 0, .11, .30, .14, 0, .13).paint(METAL, 0xd8a83c).bar(10, .27, .09, 0, .135, .31, .16, 0, .142).bar(10, -.05, -.11, 0, .085, .01, -.125, 0, .098);
            case Items.SHADEHEART -> heart(s, 0x2a2440, 0x6a4ad8, 0x7af0e0); case Items.WINTERHEART -> heart(s, 0x4a90c0, 0xa8e4ff, 0xe8fbff); case Items.CINDERHEART -> heart(s, 0x2c1c18, 0xff6a20, 0xffd060);
            case Items.LIVINGSTONE -> { for (int i = 0; i < 4; i++) s.paint(Sculpt.STONE, i % 2 == 0 ? 0x9a9c98 : 0x84888a).gem(r.nextDouble() * .16 - .08, r.nextDouble() * .16 - .08, r.nextDouble() * .2 - .1, .20 + r.nextDouble() * .06); s.paint(Sculpt.GLOW, 0x8cf0a0).glow(.8).gem(.06, .10, .16, .06).gem(-.10, -.02, .17, .045).gem(.03, .19, -.02, .05); }
            default -> keepsake(s,Trinket.of(id)); }
        if(id<Items.BOW)Handcraft.finish(s,id);
        return finish(s);
    }
    /** The hang glider: a cloth wing on a light frame; the grips are at the origin. */
    private static void keepsake(Shape s,Trinket which) {
        if(which==null) {s.paint(LEATHER,0x7d4732).box(0,0,0,.23,.16,.18);return;}
        int brass=0xdba648;
        switch(which) {
            case VOW_RING,HOLLOW_CROWN -> {
                s.paint(METAL,brass).lathe(32,1,1,-.06,.18,-.06,.23,.06,.23,.06,.18,-.06,.18);
                if(which==Trinket.VOW_RING)s.paint(GLOSS,0xc93265).gem(0,-.24,0,.092);
                else for(int i=0;i<10;i++){
                    double a=i*Math.PI*.2,x=.201*Math.sin(a),y=.201*Math.cos(a);
                    s.paint(METAL,brass).bar(6,x,y,.052,.062,x*1.13,y*1.13,i%2==0?.23:.14,.01);
                    s.paint(GLOSS,0x763ca5).gem(x*1.16,y*1.16,0,.035);
                }
                s.zUp();
            }
            case COMPASS -> {
                s.paint(METAL,brass).lathe(32,1,1,-.07,0,-.07,.2,0,.25,.055,.245,.055,.22,0,.20);
                s.paint(CLOTH,0xe1d6a0).lathe(32,1,1,.02,.225,.02,0);
                for(int j:new int[]{-1,1}) s.paint(METAL,j==1?0xc43732:0x2a536b).bar(5,0,0,.039,.032,.11*j,.145*j,.04,.004);
                s.paint(METAL,brass).gem(0,0,.05,.02);
            }
            case CHALICE -> s.paint(METAL,brass).lathe(24,1,1,-.30,0,-.3,.16,-.26,.15,-.22,.038,-.04,.038,0,.125,.09,.19,.27,.209,.27,.18,.11,.17,.02,0).paint(GLOSS,0xf85027).gem(0,-.18,.12,.042).zUp();
            case GRIMOIRE -> {
                book(s,Spell.TEMPEST);
                // Lay the covers flat to attach the moth clasp before turning upright.
                s.warp(v->{for(int i:new int[]{1,4}){double t=v[i];v[i]=-v[i+1];v[i+1]=t;}});
            }
            case SATCHEL -> {
                s.paint(LEATHER,0x76442c).box(0,0,0,.27,.22,.14).paint(LEATHER,0xac7041).box(0,.1,.148,.275,.12,.02);
                for(int i:new int[]{-1,1})s.paint(LEATHER,0x41281f).box(i*.14,0,.17,.026,.206,.019).paint(METAL,brass).box(i*.14,0,.196,.04,.038,.013);
            }
            case KEY -> s.paint(METAL,brass).at(0,.2,0).lathe(16,1,1,-.03,.095,-.03,.145,.03,.145,.03,.095,-.03,.095).at(0,0,0).bar(10,0,.09,0,.03,0,-.34,0,.03).box(.06,-.30,0,.069,.045,.026).box(.05,-.19,0,.054,.02,.023);
            case ROPE -> {
                for(int i=0;i<116;i++){
                    double a=i*.32,b=a+.32;
                    s.paint(CLOTH,i%2==0?0xa56c41:0xdbac7d).bar(7,.23*Math.cos(a),.23*Math.sin(a),.007*a,.032,.23*Math.cos(b),.23*Math.sin(b),.007*b,.032);
                }
            }
            case DRAUGHT -> s.paint(GLOSS,0x5abcb8).lathe(24,1,1,-.26,0,-.23,.15,-.14,.21,.02,.20,.13,.065,.2,.065).paint(METAL,brass).lathe(16,1,1,.18,.083,.22,.083).paint(WOOD,0xa05436).bar(8,0,0,.2,.05,0,0,.29,.056).zUp();
        }
    }
    static void glider(Shape s) { int n = 8; for (int side = -1; side <= 1; side += 2) for (int i = 0; i < n; i++) { double a = i / (double) n, b = (i + 1) / (double) n; double xa = side * a * 1.25, xb = side * b * 1.25, ya = .55 - a * a * .34, yb = .55 - b * b * .34, fa = .55 - a * .30, fb = .55 - b * .30, ba = -.50 + a * .18, bb = -.50 + b * .18; int c = i % 4 == 1 ? 0xe0b04a : i % 4 == 3 ? 0xd8ccb0 : 0x2c6a7c; s.paint(CLOTH, c); double[] p = {xa, ya, fa}, q = {xb, yb, fb}, u = {xb, yb - .05, bb}, v = {xa, ya - .05, ba}; if (side > 0) { s.face(p, q, u, v); s.face(q, p, v, u); } else { s.face(q, p, v, u); s.face(p, q, u, v); } }
        for (int side = -1; side <= 1; side += 2) s.paint(WOOD, 0x8a6240).bar(6, 0, .56, .56, .018, side * .62, .47, .40, .016, side * 1.26, .22, .24, .010).bar(6, side * .27, 0, 0, .016, side * .30, .50, .10, .014); s.bar(6, -.30, 0, 0, .017, .30, 0, 0, .017).bar(6, 0, .56, .56, .016, 0, .50, -.52, .012); }

    /** A heart of stone, ice or embers: splinters around something that shines through the gaps. */
    /** Bevel rings catch the light on the same mesh in hand, in the bag and on the ground. */
    private static void ingot(Shape s, int color) {
        double[][][] rings=new double[4][8][];
        double[] widths={.18,.20,.147,.13}, lengths={.36,.38,.33,.31}, y={-.09,-.067,.074,.09};
        for(int j=0;j<4;j++) {
            double w=widths[j], l=lengths[j], b=.025;
            rings[j]=new double[][]{{-w+b,y[j],-l},{w-b,y[j],-l},{w,y[j],-l+b},{w,y[j],l-b},
                {w-b,y[j],l},{-w+b,y[j],l},{-w,y[j],l-b},{-w,y[j],-l+b}};
        }
        for(int i=0;i<8;i++) {
            int n=(i+1)%8;
            for (int j=0;j<3;j++) {
                int c = j==2 ? mixed(color,0xfff5cf,.46) : j==0 ? dark(color,.64) :
                    (i&1)==1 ? mixed(color,0xffe4bb,.22) : color;
                s.paint(METAL,c).face(rings[j][i],rings[j+1][i],rings[j+1][n],rings[j][n]);
            }
            double[] top={0,.09,0}, bottom={0,-.09,0};
            s.paint(METAL,mixed(color,0xffffff,.14)).face(top,rings[3][n],rings[3][i],top);
            s.paint(METAL,dark(color,.65)).face(bottom,rings[0][i],rings[0][n],bottom);
        }
        for (int sign : new int[]{-1,1}) for (int end : new int[]{-1,1})
            s.paint(METAL,dark(color,.46)).bar(5,0,.092,.107*sign,.009,.072*end,.092,0,.009);
    }

    private static void jewel(Shape s,int c,boolean luminous) {
        int n=16;
        double[][][] ring=new double[3][n][3];
        for (int j=0;j<3;j++) for(int i=0;i<n;i++) {
            double angle=2*Math.PI*(i+(j==2?.5:0))/n, r=j==2?.146:.266;
            ring[j][i]=new double[]{Math.cos(angle)*r,Math.sin(angle)*r,j==2?.158:.025+j*.027};
        }
        double[] tip={0,0,-.30}, table={0,0,.158};
        for(int i=0;i<n;i++) {
            int next=(i+1)%n;
            int a=mixed(c,0x241441,(i%3)*.21+.12),b=mixed(c,0xfaffff,i%3==0?.63:.22);
            double glow=luminous?.48:.095;
            s.paint(GLOSS,a).glow(glow).face(tip,ring[0][next],ring[0][i],tip);
            s.paint(GLOSS,b).glow(glow).face(ring[0][i],ring[0][next],ring[1][next],ring[1][i]);
            s.paint(GLOSS,i%2==0?c:b).glow(glow).face(ring[1][i],ring[1][next],ring[2][i],ring[2][i]);
            s.paint(GLOSS,i%2==0?b:a).glow(glow).face(ring[1][next],ring[2][next],ring[2][i],ring[2][i]);
            s.paint(GLOSS,mixed(c,0xffffff,.23)).glow(glow).face(table,ring[2][i],ring[2][next],table);
        }
        s.zUp();
    }

    private static void berries(Shape s) {
        int[] red={0xa41e43,0xc42a39,0x8f1843,0xe13c47,0xbd1640,0xaa2448};
        for(int i=0;i<6;i++) {
            double a=i*1.257, q=i==5?0:.145, x=Math.cos(a)*q, y=i==5?-.143:-.04+.045*Math.sin(3*a), z=Math.sin(a)*q;
            s.paint(WOOD,0x56592a).bar(5,.01,.20,0,.013,x,y+.06,z,.008);
            s.paint(GLOSS,red[i]).at(x,y,z).lathe(14,1,1,-.11,0,-.095,.055,-.063,.091,0,.113,.067,.09,.098,.05,.09,0);
            s.paint(WOOD,0x52182c).gem(0,0,.101,.018).at(0,0,0);
        }
        s.paint(WOOD,0x68532a).bar(6,0,.14,0,.016,.06,.28,.01,.011);
        for (int d:new int[]{-1,1}) {
            double[] a={0,.20,0}, b={d*.13,.245,-.02}, c={d*.25,.17,0};
            s.paint(SKIN,0x619533).face(a,b,c,new double[]{d*.135,.19,.091});
            s.paint(SKIN,0x407336).face(a,new double[]{d*.14,.19,-.098},c,b);
        }
    }

    private static void heart(Shape s, int shell, int light, int core) { Random r = new Random(shell); s.paint(Sculpt.GLOW, light).glow(.9).gem(-.08, .05, 0, .17).gem(.08, .05, 0, .17).paint(Sculpt.GLOW, light).glow(.9).gem(0, -.10, 0, .16).paint(Sculpt.GLOW, core).glow(1).gem(0, .02, .13, .055); for (int i = 0; i < 15; i++) { double a = i * 2.4, t = i / 14.0, w = .22 * Math.sin(Math.PI * Math.min(1, .25 + t * .75)), x = Math.cos(a) * w * 1.1, z = Math.sin(a) * w * .85, y = -.26 + t * .46 + (Math.abs(x) > .10 && t > .7 ? .05 : 0); s.paint(GLOSS, i % 3 == 0 ? light(shell, 1.35) : shell).gem(x, y, z, .062 + r.nextDouble() * .03); } }
    private static int light(int c, double k) { int o = 0; for (int i = 0; i < 24; i += 8) o |= (int) Math.min(255, (c >> i & 255) * k) << i; return o; }
    private Look link; /** One link of a chain. */ Look link() { if (link == null) { Shape s = new Shape(); double[] q = new double[9 * 4]; for (int i = 0; i < 9; i++) { double a = i * Math.PI / 4; q[i * 4] = Math.cos(a) * .013; q[i * 4 + 1] = 0; q[i * 4 + 2] = Math.sin(a) * .024; q[i * 4 + 3] = .0052; } s.paint(METAL, 0x8c8f98).bar(5, q); link = finish(s); } return link; }
    /** The ball of a flail, its middle at the origin, the ring for the chain towards +z. */ Look ball(Items.Tool t) { return made.computeIfAbsent("ball " + t.key(), k -> { Look l = Arms.part(t, "flailball", null); if (l != null) l.aura = t.rarity.aura(); return l; }); }
    /** A shield, its front towards +x and its top towards +z. */ Look shield(Wear w) { return made.computeIfAbsent(w.key(), k -> { Look l = own(Arms.shield(w), Models.How.HELD, w.name, w.guard().name() + "shield", Arms.proud(w) ? "Wardens Buckler" : ""); l.aura = w.rarity.aura(); return l; }); }
    // ---- drawing helpers
    private final float[] m = new float[12 * 128]; /** Draws an item around its middle at a world position (camera-relative), turned by q and scaled so its longest side is size. */
    public void draw(Look l, double x, double y, double z, double[] q, double size, float hurt, float light) { draw(l, x, y, z, q, size, hurt, light, 0); }
    /** glow lets the thing shine by itself a little. */ public void draw(Look l, double x, double y, double z, double[] q, double size, float hurt, float light, float glow) { if (l == null) return; double s = size / l.size; for (int i = 0; i < l.mesh.bones; i++) Pose.put(m, i * 12, q, x, y, z, l.cx, l.cy, l.cz, s, s, s); R.bodies.draw(l.mesh, m, -1, 0, 0, null, l.a, l.b, l.c, hurt, 0, glow, light, 0, l.aura); }
    /** Draws a held weapon with its grip at the given point. */
    public void hold(Look l, double x, double y, double z, double[] q, double s, float hurt) { hold(l, x, y, z, q, s, hurt, 0, 0); }
    /** gone and glow as for Bodies.draw, so that ghosts carry ghostly things. */ void hold(Look l, double x, double y, double z, double[] q, double s, float hurt, float gone, float glow) { Pose.put(m, 0, q, x, y, z, 0, 0, 0, s, s, s); R.bodies.draw(l.mesh, m, -1, 0, 0, null, l.a, l.b, 0, hurt, gone, glow, -1, 0, glow >= 2 ? 0 : l.aura); }
    /** Icon cell of an item, rendering it the first time it is needed (outside a frame: call ready() first). */
    /** A picture that somebody else paints around the origin at a size of about 1.3; ready says when everything for it exists. */
    public int picture(String key, java.util.function.BooleanSupplier ready, Runnable draw) { Integer c = icons.get(key); return c != null ? seen(c) : take(key, new Job(ready, draw, null)); }
    public int icon(Items.Stack s) { return icon(s.id == Items.PESO ? "peso" + Peso.step(s.n) : s.tool != null ? s.tool.key() : s.wear != null ? s.wear.key() : "i" + s.id, s); } public int icon(int id) { return icon("i" + id, new Items.Stack(id, 1)); }
    /** The picture of an enchantment: a cell of the sheet (0 while it is being read), or -1 when art/enchantments has none. */
    public int icon(Charm c) { var a = Art.charm(c); if (a == null) return -1; Integer i = icons.get("charm " + c); return i != null ? seen(i) : take("charm " + c, new Job(a::isDone, null, null, a)); }
    private int icon(String k, Items.Stack s) { Integer c = icons.get(k); if (c != null) return seen(c); var art = Art.item(s); return art != null ? take(k, new Job(art::isDone, null, s, art)) : take(k, new Job(() -> of(s) != null, () -> paint(s, s.tool != null && Arrays.stream(called(s.tool)).anyMatch(Models::has) ? tool(s.tool) : s.tool != null ? made.computeIfAbsent("picture " + s.tool.key(), q -> weapon(s.tool, true)) : s.id == Items.BOAT ? made.computeIfAbsent("picture boat", q -> { Shape o = new Shape(); Boat.hull(o); Boat.sail(o); return finish(o.warp(p -> { if (p[1] > .7) p[1] = .7 + (p[1] - .7) * .72; p[0] *= 1.25; })); }) : of(s)), s)); }

    /* The sheet of pictures has 1024 cells. Cell 0 stays empty and stands for a picture that is still to be painted; when all others are in use, the one nobody has looked at for the longest time makes room. */
    private record Job(java.util.function.BooleanSupplier ready, Runnable draw, Items.Stack what, java.util.concurrent.CompletableFuture<byte[]> art) { Job(java.util.function.BooleanSupplier r, Runnable d, Items.Stack w) { this(r, d, w, null); } }
    private static final int CELLS = 1024; private final String[] owner = new String[CELLS]; private final long[] used = new long[CELLS]; private final boolean[] painted = new boolean[CELLS]; private final Job[] jobs = new Job[CELLS]; private final ArrayDeque<Integer> queue = new ArrayDeque<>(); private int next = 1; private long turn;
    private int seen(int c) { used[c] = turn; return painted[c] ? c : 0; }
    private int take(String key, Job j) { int c = next < CELLS ? next++ : 1; if (next >= CELLS && owner[c] != null) { for (int i = 2; i < CELLS; i++) if (used[i] < used[c]) c = i; icons.remove(owner[c]); queue.remove((Integer) c); } owner[c] = key; painted[c] = false; jobs[c] = j; used[c] = turn; icons.put(key, c); queue.add(c); return 0; }
    /** Is every picture asked for painted? */ public boolean idle() { return queue.isEmpty(); }
    /** What is still to be painted, for tests. */ public String waiting() { StringBuilder s = new StringBuilder(); for (int c : queue) s.append(owner[c]).append("  "); return s.toString(); }
    /** Paints pictures that were asked for, for at most so many thousandths of a second (one at least); call once per frame before drawing. Things whose shape is still being made wait without holding up the others. */
    public void ready(double ms) { turn++; boolean any = false; long end = System.nanoTime() + (long) (ms * 1e6); for (int n = queue.size(); n > 0 && (!any || System.nanoTime() < end); n--) { int c = queue.poll(); Job j = jobs[c]; if (!j.ready.getAsBoolean()) { if (turn - used[c] > 600) { icons.remove(owner[c]); owner[c] = null; used[c] = -1; } else queue.add(c); continue; } if (j.art != null) R.icon(c, j.art.join()); else R.icon(c, j.draw); painted[c] = true; jobs[c] = null; any = true; } if (any) R.iconsDone(); }
    private void paint(Items.Stack s, Look l) { paint(s, l, pose(s, l)); }
    /** How a thing is turned in its picture, so that its broad side faces the viewer. */
    private static final double[] SHIELD = Q.mul(Q.axis(0, 1, 0, -Math.PI / 2 + .32), Q.axis(1, 0, 0, -Math.PI / 2));
    private static double[] pose(Items.Stack s, Look l) {
        if (s.wear != null) return switch (s.wear.slot) { case CLOAK -> front(3.75, 0); case CHEST -> front(.42, 0); case LEGS -> front(.85, 0); case HEAD -> front(.35, 0); case SHIELD -> SHIELD; default -> front(-.35, 0); };
        if (s.tool != null) return s.tool.type == Items.Type.SHOVEL ? Q.mul(tilt(), Q.axis(0, 0, 1, Math.PI / 2)) : tilt(); int id = s.id; if (id < 256 && KIND[id] != K_PLANT && l.size > .8 && !Props.is(id)) return id == DOOR ? front(.30, 0) : Q.id(); Meat m = Meat.of(id);
        if (id == Items.MEAT || id == Items.ROAST || m != null && m.cut == Meat.Cut.HAUNCH) return front(3.14, 0); if (m != null && (m.cut == Meat.Cut.STEAK || m.cut == Meat.Cut.CHOP)) return SLICE;
        return switch (id) { case Items.BOW -> front(1.65,.1); case Items.COPPER_BAR, Items.IRON_BAR, Items.GOLD_BAR, Items.EMBER_BAR, Items.FROST_BAR, Items.MOON_BAR, Items.SKY_BAR, Items.STAR_BAR, Items.WRAITHCLOTH -> front(0, 0); case Items.HIDE, Items.DRAGONSCALE -> front(4.71, 0); case Items.STEW, Items.PIE -> front(1.57, 0); case Items.GLIDER -> front(1.57, .25); case Items.FRIED_EGG -> front(0, .45); case Items.BOAT -> front(1.75, .05); case LADDER, Props.BANNER -> front(.25, 0); case Props.WEB -> front(.36, 0); case HEATHER, REED -> front(.15, .18); case Props.SIGN -> front(1.95, 0);
            default -> l.dz > 1.7 * Math.max(l.dx, l.dy) ? tilt() : id >= 256 && l.dy < .45 * Math.min(l.dx, l.dz) ? front(.3, .40) : id >= 256 ? THING : Q.axis(0, 1, 0, -.6); }; }
    void paint(Items.Stack s, Look l, double[] q) { draw(l, 0, 0, 0, q, fit(l, q, 1.3), 0, 1); }
    /** Turned towards the viewer of a picture: first about the upright axis (0 shows the front, +z), then the top comes forward. */ static double[] front(double yaw, double tip) { return Q.mul(Q.axis(Math.cos(-.62), 0, Math.sin(-.62), tip), Q.axis(0, 1, 0, yaw)); }
    private static final double[] THING = Q.euler(-.5, .35, .2), /* flat cuts show their broad side */ SLICE = Q.euler(-.35, -1.05, .25);
    /** Size that makes a look fill the same share of its icon, whatever its shape. */
    private static double fit(Look l, double[] q, double want) { double cy = Math.cos(-.62), sy = Math.sin(-.62), sp = Math.sin(-.52), cp = Math.cos(-.52), rx = 0, ry = 0; for (int i = 0; i < 4; i++) { double[] p = Q.rot(q, l.dx / 2 * ((i & 1) == 0 ? 1 : -1), l.dy / 2 * ((i & 2) == 0 ? 1 : -1), l.dz / 2); rx = Math.max(rx, Math.abs(p[0] * cy + p[2] * sy)); ry = Math.max(ry, Math.abs(-p[0] * sy * sp + p[1] * cp + p[2] * cy * sp)); } return want / 2 / Math.max(rx, ry) * l.size; }
    static double[] tilt() { double cy = Math.cos(-.62), sy = Math.sin(-.62); double[] rt = {cy, 0, sy}, cp = {-sy * Math.sin(-.52), Math.cos(-.52), cy * Math.sin(-.52)}; double[] dir = {rt[0] * .7 + cp[0] * .72, rt[1] * .7 + cp[1] * .72, rt[2] * .7 + cp[2] * .72}; double[] q = Q.between(0, 0, 1, dir[0], dir[1], dir[2]); double[] e = Q.rot(q, 0, -1, 0), w = {rt[0] * .7 - cp[0] * .7, -cp[1] * .7, rt[2] * .7 - cp[2] * .7}; return Q.mul(Q.between(e[0], e[1], e[2], w[0], w[1], w[2]), q); }
}
