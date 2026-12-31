package hp;

import static hp.Hud.*;
import static org.lwjgl.glfw.GLFW.*;

import engine.anim.Gesture;
import engine.ui.Ui;
import java.util.*;

/** Makes a new hero (looks, name and skills) and shows the choices of every level-up. Both use the same rows of skills. */
final class Maker {
    private static final String[] TABS = {"Body", "Limbs", "Head", "Cheeks", "Eyes", "Nose", "Make-up", "Hair", "Body art", "Identity", "Skills"};
    private static final String[] GAUGES = {"Health", "Stamina", "Magic power"};
    private static final String[] USES = {"Add half a heart to your maximum health.", "For running, climbing, gliding, dodging and every swing.", "What spells are cast with."};
    private static final int[] TINTS = {0xfff4606e, 0xff8ee04e, 0xff5aa8ff};

    private final Menu m; private final Random rnd = new Random();
    /** The hero being made. */ Person who; final int[] skills = new int[Skill.ALL.length];
    private static final int BODY = 0, LIMBS = 1, HEAD = 2, JAW = 3, SIGHT = 4, FACE = 5, EYES = 6, HAIR = 7, MARKS = 8, IDENTITY = 9, POINTS = 10;
    private int tab; /** Shows the travelling clothes while shaping the body. */ private boolean outfit; Wear[] clothes; private Person before;
    /** The hero of a running game only changes looks. */ private boolean editing; private Person old; /** Level-up: the page (0 what grows, 1 which card) and what was picked. */ private int page, gauge = -1, card = -1; private double turned;

    // ------------------------------------------------------------ colours: a row to pick from at once, and a page with many more and one to mix
    private static final int[][] MORE = {{0xfbe8dc, 0xf9dfcc, 0xf6d3b8, 0xf0c4a2, 0xe8b592, 0xe0a87e, 0xd89c72, 0xcc8e64, 0xc08058, 0xae714c, 0x9c6240, 0x8a5638, 0x7a4a30, 0x68402a, 0x573424, 0x46291c, 0x362016, 0x281812, 0xf4eeee, 0xe9dfe2, 0xdcd4dc, 0xcfcad4, 0xb9b4c2, 0x9c98a8, 0xb8c0a0, 0x9fb084, 0x7f9a72, 0x9ab0c8, 0x7f9cc4, 0x8f88c4, 0xb09ad0, 0xd8a0b0, 0xc07078, 0x9a4650, 0x5a5a68, 0x34343e}, {0x0e0c12, 0x1a1620, 0x2c2430, 0x1c2436, 0x2a1626, 0x301418, 0x33241c, 0x4a3224, 0x5e3c28, 0x7a5230, 0x966838, 0xa8502c, 0xc4622c, 0xd87a34, 0xc89a4a, 0xdcb464, 0xe8d8a8, 0xf2ead0, 0xe8e6ec, 0xc4c8d2, 0x8a8f9c, 0x5c6070, 0x3c404c, 0xf8f6fa, 0x5c0f1a, 0x8a1626, 0xb8343c, 0xdc4a48, 0x8c1c4c, 0xb82c74, 0xe07a9c, 0xf2b0c4, 0x3a1450, 0x5a2480, 0x7a4aa0, 0xa884d0, 0x141c58, 0x24409c, 0x3a6aa8, 0x5aa0d8, 0x9cd0ec, 0x0c4a52, 0x14806f, 0x3a8a6a, 0x0e3a24, 0x5a9a3a, 0xa4c848, 0xe0d040}, {0x2fa7b8, 0x4a7ac0, 0x7ab4e8, 0xa8d4f0, 0x24489c, 0x1c8a84, 0x6a8a3a, 0x3aa060, 0x8cc84a, 0x5a6a3c, 0x8a5a34, 0x5c3a22, 0xb87a2c, 0xe0a020, 0xf4cc3c, 0xe87820, 0xb83a44, 0xe01c28, 0x7a0c18, 0xd84a8c, 0xf49cc0, 0x7a5ab0, 0xa060e0, 0x4a2090, 0x9aa8b8, 0xd4dce4, 0xf6f8fc, 0x5c6470, 0x2c2c34, 0x08080c}, {0, 0xe8a090, 0xe07a78, 0xd05a60, 0xc4454f, 0xb02030, 0x9c2436, 0x7a1020, 0x560c18, 0x36080e, 0x1a080c, 0x0c0a10, 0xc8684a, 0xa04428, 0x6c2c1c, 0xe890a8, 0xd84a80, 0xa81c5c, 0x7a2440, 0x5a3458, 0x4a1a5c, 0x2c1040, 0x202c5c, 0x1c4c50}, {0xd4525a, 0x8f4a86, 0xd89a3c, 0x3f8c98, 0x3c2c38, 0xe08aa0, 0x0e0c10, 0x24202c, 0x4a4a58, 0x8c8c98, 0xe4e4ec, 0x4a0c14, 0x8a1420, 0xc42030, 0x5c1440, 0xa02c70, 0x38145c, 0x6a34a4, 0xa880dc, 0x142c6c, 0x2c60b8, 0x70b0e0, 0x0c4a40, 0x2c8a50, 0x8cb844, 0xf0d060, 0xc06820, 0x7a4424}, {0x1c2a4a, 0x2a2024, 0x8a1c24, 0x1c6a5a, 0xc8f0ff, 0xc88a28, 0x08080c, 0x3a3a44, 0x5a0c14, 0xc42030, 0x401458, 0x7a34b0, 0x14408c, 0x2c8ac8, 0x0e4a30, 0x4a9a40, 0xd8629a, 0xf4f0ec}, {0xf0c050, 0xd8dee8, 0xc8784a, 0x3a3640, 0x14121a, 0xf4d4c0, 0x8c94a4, 0x5a1c28, 0x4a2c6c, 0x2c5a74}, {0xe8e0cc, 0x4a5a70, 0x8a3038, 0x2f7a6a, 0x3a3440, 0xc89a48, 0x7a5a8a, 0xd88a8a, 0x121016, 0x3c0c16, 0x2c1444, 0xf4f2f0, 0x6c7078, 0x1c3c6c, 0x4c6c34, 0xc05028}};
    private static final int SKIN = 0, STRANDS = 1, IRIS = 2, LIP = 3, SHADOW = 4, INK = 5, METAL = 6, CLOTH = 7;
    private String mix; private int mixKind, mixed; private final float[] hsv = new float[3]; private java.util.function.IntConsumer mixTo;
    private void color(String label, int kind, int[] first, int now, java.util.function.IntConsumer to, float x, float y, float w) {
        int n = Math.min(10, first.length); int[] row = Arrays.copyOf(first, n); boolean there = false; for (int c : row) there |= c == now; if (!there) row[n - 1] = now; int v = m.swatches(label, row, now, x, y, w - 104); if (v != now) to.accept(v);
        boolean o = m.over(x + w - 88, y, 88, 34); u().panel(x + w - 88, y, 88, 34, 9, o ? 0xd0263238 : 0xc0182026, o ? GOLD : 0x80d9b468, 1.3f); u().text("More", x + w - 44, y + 23, 16, o ? GOLD : CREAM, .5f, 0); if (m.pressed(label + " more", x + w - 88, y, 88, 34)) { mix = label; mixKind = kind; mixTo = to; mixed = now; split(now); }
    }
    private void split(int c) { float r = (c >> 16 & 255) / 255f, g = (c >> 8 & 255) / 255f, b = (c & 255) / 255f, hi = Math.max(r, Math.max(g, b)), lo = Math.min(r, Math.min(g, b)), d = hi - lo; hsv[2] = hi; hsv[1] = hi == 0 ? 0 : d / hi; if (d > 0) hsv[0] = ((hi == r ? (g - b) / d + 6 : hi == g ? (b - r) / d + 2 : (r - g) / d + 4) % 6) / 6; }
    private static int join(float h, float s, float v) { int c = 0; for (int k = 0; k < 3; k++) { float t = Math.max(0, Math.min(1, Math.abs((h * 6 + new float[]{0, 4, 2}[k]) % 6 - 3) - 1)); c = c << 8 | Math.round(v * (1 - s + s * t) * 255); } return c; }
    private void mixer(float x, float y, float w) {
        Ui u = u(); int[] all = MORE[mixKind]; int per = 12; float d = w / per, r = d - 12; u.text(mix, x, y + 22, 26, GOLD, 0, 1); y += 48;
        for (int i = 0; i < all.length; i++) { float q = x + i % per * d, p = y + i / per * (d - 4); boolean on = all[i] == mixed, h = m.over(q, p, d, d - 4); u.panel(q + 4, p, r, r, r / 2, all[i] == 0 ? 0xff182026 : 0xff000000 | all[i], on ? TEAL : h ? CREAM : 0x60f4ead2, on ? 3.5f : 1.5f); if (all[i] == 0) u.rect(q + 14, p + r / 2 - 1.5f, r - 20, 3, 1.5f, DIM); if (m.pressed(mix + " shade " + i, q, p, d, d - 4)) { mixed = all[i]; split(mixed); mixTo.accept(mixed); } }
        y += (all.length + per - 1) / per * (d - 4) + 22; u.text("Mix your own", x, y + 20, 21, GOLD, 0, 0); y += 38; float[] was = hsv.clone(); float bx = x + w * .36f, bw = w * .50f; String[] name = {"Hue", "Strength", "Brightness"};
        for (int k = 0; k < 3; k++) { hsv[k] = m.slider(name[k], hsv[k], 0, 1, "", x, y, w); for (int i = 0; i < 48; i++) { float t = (i + .5f) / 48; u.rect(bx + bw * i / 48, y + 32, bw / 48 + 1, 9, 0, 0xff000000 | (k == 0 ? join(t, .85f, .95f) : k == 1 ? join(hsv[0], t, Math.max(.3f, hsv[2])) : join(hsv[0], hsv[1], t))); } y += 56; }
        if (!Arrays.equals(was, hsv)) { mixed = Math.max(1, join(hsv[0], hsv[1], hsv[2])); mixTo.accept(mixed); }
        u.panel(x + w - 84, y - 168 + 18, 76, 118, 12, mixed == 0 ? 0xff182026 : 0xff000000 | mixed, GOLD, 1.5f); if (m.button("Done with colours", x, y + 10, 230, 48, true)) mix = null;
    }

    // ------------------------------------------------------------ character presets
    private static final String[] CLOTHES = {"Traveller", "Midnight", "Blood", "Violet", "Ash", "Neon", "Royal", "Forest"};
    private static final int[][] DYES = {
        {0x2f8a94, 0x5e4c3e, 0xa83a32}, {0x1a1820, 0x121016, 0x0e0c12}, {0x5a0e18, 0x16121a, 0x1a0c10}, {0x34184e, 0x18141e, 0x4a1a5c},
        {0x6a6a74, 0x2c2c34, 0x3c3a44}, {0x123447, 0x121629, 0x15cfce}, {0x324779, 0x573c2e, 0x922638}, {0x385537, 0x493125, 0x637044}
    };
    private int cloth;

    /** Only the styling changes. The hero keeps their build, facial features, voice and skills. */
    private record Styling(int hair, int paint, int lips) {}
    private record Preset(String name, Styling woman, Styling man, int skin, int hairColor, int eyes,
                          int lashes, int shade, int dots, int faceInk, int bodyInk, int ink,
                          int pierced, int metal, int mien, int outfit) {
        void apply(Person p) {
            Styling style = p.female ? woman : man;
            p.hair = style.hair; p.paint = style.paint; p.lips = style.lips;
            p.skin = skin; p.hairColor = hairColor; p.eyes = eyes; p.lashes = lashes; p.shade = shade;
            p.dots = dots; p.age = 0; p.faceInk = faceInk; p.bodyInk = bodyInk; p.ink = ink;
            p.pierced = pierced; p.metal = metal; p.mien = mien;
            if (p.female) { p.beard = 0; p.under = 1; }
            p.underColor = 0x121016;
        }
        boolean matches(Person p) {
            Styling style = p.female ? woman : man;
            return p.hair == style.hair && p.paint == style.paint && p.lips == style.lips
                && p.skin == skin && p.hairColor == hairColor && p.eyes == eyes && p.lashes == lashes && p.shade == shade
                && p.dots == dots && p.age == 0 && p.faceInk == faceInk && p.bodyInk == bodyInk && p.ink == ink
                && p.pierced == pierced && p.metal == metal && p.mien == mien;
        }
    }
    private static final Preset[] PRESETS = {
        new Preset("Raven", new Styling(15, 13, 0x1a080c), new Styling(7, 7, 0), 0xe9dfe2, 0x0e0c12, 0x9aa8b8,
            4, 0x0e0c10, 0, 7, 7, 0x08080c, 0b000100001, 0x8c94a4, 3, 1),
        new Preset("Vampire", new Styling(2, 13, 0x7a1020), new Styling(2, 7, 0x7a1020), 0xf4eeee, 0x301418, 0xe01c28,
            3, 0x4a0c14, 0, 0, 10, 0x5a0c14, 0b000000100, 0xf0c050, 5, 2),
        new Preset("Witch", new Styling(9, 13, 0x2c1040), new Styling(15, 7, 0), 0xcfcad4, 0x3a1450, 0xa060e0,
            3, 0x38145c, 0, 8, 9, 0x401458, 0b001100001, 0x8c94a4, 7, 3),
        new Preset("Punk", new Styling(16, 13, 0x0c0a10), new Styling(10, 7, 0), 0xf0c4a2, 0xb82c74, 0x8cc84a,
            4, 0x24202c, 0, 10, 8, 0x08080c, 0b110101010, 0xd8dee8, 4, 1),
        new Preset("Cyberpunk", new Styling(16, 14, 0x8c1c4c), new Styling(5, 11, 0), 0x7a4a30, 0x1be1e2, 0xf642bc,
            4, 0xa02c70, 0, 2, 5, 0x33faff, 0b1100001001, 0xd8dee8, 4, 5),
        new Preset("Medieval", new Styling(3, 3, 0xa04428), new Styling(19, 0, 0), 0xe0a87e, 0x966838, 0x4a7ac0,
            1, 0x7a4424, 4, 0, 0, 0x5a0c14, 0b000000100, 0xf0c050, 3, 6),
        new Preset("Modern", new Styling(6, 5, 0xe07a78), new Styling(1, 0, 0), 0x9c6240, 0x2c2430, 0x8a5a34,
            2, 0x5a3458, 0, 0, 0, 0x1c2a4a, 0b000000001, 0xd8dee8, 1, 4),
        new Preset("Ranger", new Styling(0, 2, 0), new Styling(18, 1, 0), 0xcc8e64, 0xa8502c, 0x6a8a3a,
            0, 0x4c6c34, 10, 1, 4, 0x0e4a30, 0b000000010, 0xc8784a, 6, 7)
    };
    private static final String[] PRESET_NAMES = Arrays.stream(PRESETS).map(Preset::name).toArray(String[]::new);
    private void presets(float x, float y, float w) {
        int active = -1;
        for (int i = 0; i < PRESETS.length; i++) {
            Preset p = PRESETS[i];
            if ((editing || cloth == p.outfit) && p.matches(who)) { active = i; break; }
        }
        int choice = m.grid("Character presets", PRESET_NAMES, active, false, 4, x, y, w);
        if (choice == active) return;
        Preset preset = PRESETS[choice];
        preset.apply(who);
        if (!editing) { cloth = preset.outfit; dye(clothes); }
        g().player.a.feel(who.rest(), 1.6);
    }
    /** Colours the travelling clothes of a hero that starts out. */
    private void dye(Wear[] w) { if (editing || w == null) return; Wear.Slot[] s = {Wear.Slot.CHEST, Wear.Slot.LEGS, Wear.Slot.CLOAK}; for (int i = 0; i < 3; i++) { int k = s[i].ordinal(); if (w[k] == null) continue; w[k] = w[k].copy(); w[k].dye = DYES[cloth][i]; } }

    Maker(Menu m) { this.m = m; }
    private Game g() { return m.game(); }
    private Ui u() { return m.ui(); }

    // ------------------------------------------------------------ a new hero
    void begin() {
        if (who == null) { cloth = 0; who = Person.random(rnd); speak(); Arrays.fill(skills, Skill.LOW); tab = 0; }
        Actor a = g().player.a; clothes = a.worn.clone(); dye(clothes); mix = null; outfit = false; kept[0] = kept[1] = null; m.near(false);
    }
    /** New looks for the hero of this world: everything but the skills. */
    void change() { old = g().player.a.person; who = old.copy(); before = null; tab = 0; editing = true; begin(); m.screen = Menu.HERO; }
    /** Back to the character page, with or without the changes. */
    void keep(boolean yes) { if (!editing) return; dress(); if (yes && who.name.isBlank()) who.name = old.name; if (yes) who.name = who.name.trim(); g().player.a.looks(yes ? who : old); g().player.limits(); who = null; old = null; editing = false; m.near(false); m.screen = Menu.SHEET; }
    int left() { int n = Skill.POINTS; for (int v : skills) n -= v - Skill.LOW; return n; }
    /** What the picture shows while a part is being changed: metres of the body in view and the height of its middle. Never so close that the rest is lost from sight. */
    private static final Map<String, double[]> VIEWS = new HashMap<>(); private static void view(double tall, double mid, String... l) { for (String s : l) VIEWS.put(s, new double[]{tall, mid}); }
    static {
        view(1.30, 1.22, "Shoulders", "Back", "Chest", "Abs", "Waist", "Belly", "Rib cage"); view(1.15, 1.18, "Arms", "Biceps", "Triceps", "Forearms", "Hands"); view(.95, 1.46, "Neck"); view(1.45, .84, "Hips", "Butt"); view(1.35, .56, "Thighs", "Calves", "Leg length"); view(1.05, .36, "Feet");
        view(.46, 1.60, "Brow ridge", "Brow height", "Brow slope", "Brow spacing", "Brow thickness", "Brow arch", "Eye size", "Eye slant", "Eye spacing", "Eye height", "Eye depth", "Eye width", "Eye opening", "Eyelids", "Inner corners", "Outer corners", "Under the eyes", "Brow bone", "Eye paint", "Bridge width", "Nose bridge");
        view(.46, 1.565, "Nose size", "Nose length", "Nose height", "Nose tip", "Nose curve", "Nostrils", "Nostril height", "Tip width", "Tip depth", "Freckles", "Cheeks", "Cheekbones", "Cheek height", "Cheek hollows"); view(.46, 1.535, "Mouth height", "Mouth width", "Lips", "Upper lip", "Lower lip", "Mouth corners", "Mouth depth", "Cupid's bow", "Smile lines", "Jaw width", "Jaw edge", "Jaw height", "Chin size", "Chin tip", "Chin height", "Chin depth", "Chin cleft", "Under the chin");
    }
    /** The picture goes to where something was changed. */ private void see(String label) { double[] v = VIEWS.get(label); if (v != null) m.aim(v[0], v[1]); }

    void hero(float W, float H) {
        Ui u = u(); float w = 1500, h = 940, x = W / 2 - w / 2, y = H / 2 - h / 2; m.frame(x, y, w, h, editing ? "New looks" : "Who are you?");
        if (who == null) begin();
        Actor a = g().player.a; boolean bare = (tab == MARKS || tab <= LIMBS) && !outfit;
        for (int i = 0; i < a.worn.length; i++) a.worn[i] = bare ? null : clothes[i];
        a.looks(who); m.figure(x + 50, y + 96, 470, 650);
        who.name = m.edit("Your name", who.name, 2, x + 50, y + 792, 300, 16);
        if (m.button("Surprise me", x + 364, y + 792, 156, 48, true)) { Person previous=who; String n = who.name; who = Person.random(rnd); who.pronouns=previous.pronouns; who.identity=previous.identity; speak(); if (!n.isBlank() && before != null) who.name = n; before = who; }
        int tabs = editing ? POINTS : TABS.length; float rx = x + 570, rw = w - 620, tw = (rw - (tabs - 1) * 8) / tabs;
        for (int i = 0; i < tabs; i++) {
            float q = rx + i * (tw + 8); boolean on = tab == i, o = m.over(q, y + 96, tw, 44);
            u.panel(q, y + 96, tw, 44, 11, on ? 0xf0305058 : o ? 0xd0263238 : 0xc0182026, on ? TEAL : 0x50d9b468, on ? 2.2f : 1);
            u.text(TABS[i], q + tw / 2, y + 124, Math.min(18, 18 * (tw - 10) / u.width(TABS[i], 18, 0)), on ? TEAL : CREAM, .5f, 0);
            if (m.pressed("Tab " + TABS[i], q, y + 96, tw, 44)) { tab = i; mix = null; m.near(i >= HEAD && i <= HAIR); if (i == HAIR) m.aim(.80, 1.58); else if (i == LIMBS) m.aim(1.9, .95); }
        }
        float cy = y + 176;
        if (mix != null) mixer(rx, cy, rw); else switch (tab) { case BODY -> body(rx, cy, rw); case LIMBS -> limbs(rx, cy, rw); case HEAD -> head(rx, cy, rw); case JAW -> part(Person.JAW, rx, cy, rw); case SIGHT -> sight(rx, cy, rw); case FACE -> part(Person.FEATURES, rx, cy, rw); case EYES -> face(rx, cy, rw); case HAIR -> hair(rx, cy, rw); case MARKS -> marks(rx, cy, rw); case IDENTITY -> identity(rx,cy,rw); default -> points(rx, cy, rw); }
        if (editing) { if (m.button("Leave it", rx, y + h - 90, 200, 56, true)) keep(false); else if (m.button("Done", x + w - 330, y + h - 90, 280, 56, !who.name.isBlank())) keep(true); return; }
        int left = left(); boolean named = !who.name.isBlank();
        String hint = !named ? "Your hero needs a name." : left > 0 ? tab == POINTS ? "Spend every point to begin." : left + (left == 1 ? " skill point is" : " skill points are") + " still waiting on the last page." : "Ready. Your looks and skills belong to this world alone.";
        u.text(hint, rx, y + h - 112, 18, named && left == 0 ? TEAL : DIM, 0, 0);
        if (m.button("Back", rx, y + h - 90, 200, 56, true)) { dress(); m.screen = Menu.NEW; return; }
        if (left > 0 && named) { if (m.button("Choose skills", x + w - 330, y + h - 90, 280, 56, tab != POINTS)) { tab = POINTS; m.near(false); } }
        else if (m.button("Begin", x + w - 330, y + h - 90, 280, 56, named)) { dress(); who.name = who.name.trim(); m.create(); born(); }
    }
    private void dress() { Actor a = g().player.a; if (clothes != null) System.arraycopy(clothes, 0, a.worn, 0, clothes.length); }
    /** Gives the hero of the world that was just opened these looks and skills. */
    private void born() { Player p = g().player; p.a.looks(who); dye(p.a.worn); System.arraycopy(skills, 0, p.born, 0, skills.length); p.limits(); p.a.hp(p.a.max()); p.mana = p.maxMana(); who = null; before = null; }

    private double part(String label, double v, String low, String high, float x, float y, float w) {
        float track = w < 500 ? w - 36 : w; // Leave room for the value beside half-width sliders.
        float r = m.slider(label, (float) v, -1, 1, "", x, y, track); if (Math.abs(r - v) > 1e-4) see(label); u().text(r < -.33 ? low : r > .33 ? high : "middling", x + w, y + 24, 17, GOLD, 1, 0); return r;
    }
    private int step(String label, int v, float x, float y, float w) { int r = Math.round(m.slider(label, v, 0, 15, "%.0f", x, y, w)); if (r != v) see(label); return r; }

    /** Woman or man. Each remembers its beard, lashes, paint, lips and brows, so trying the other one out loses nothing. */
    private final int[][] kept = new int[2][];
    private void sex(boolean female) {
        if (who.female == female) return; kept[who.female ? 0 : 1] = new int[]{who.beard, who.lashes, who.paint, who.lips, who.brows}; int[] k = kept[female ? 0 : 1]; if (k == null) k = female ? new int[]{0, 1, 3, 0, 6} : new int[]{0, 0, 0, 0, 10};
        who.female = female; who.beard = k[0]; who.lashes = k[1]; who.paint = k[2]; who.lips = k[3]; who.brows = k[4]; if (who.voiceSet == (female ? 3 : 1)) who.voiceSet = female ? 1 : 3;
    }
    /** Whole bodies to start from: build, muscle, shoulders, back, chest, belly muscles, hips, butt, breasts, arms, biceps, triceps, forearms, thighs, calves. */
    private static final String[] SHAPES = {"Slender", "Athletic", "Powerful", "Soft", "Heavy"};
    private static final double[][] SHAPE = {{-.8, -.4, -.3, -.4, -.3, 0, -.3, -.4, -.5, -.6, -.4, -.4, -.4, -.5, -.3}, {-.2, .5, .3, .3, .3, .6, 0, .2, -.1, .1, .4, .3, .2, .2, .3}, {.5, 1, .9, .9, .9, .7, .1, .4, .1, .8, .9, .9, .8, .7, .7}, {.35, -.7, -.2, -.2, 0, -.8, .5, .6, .6, .1, -.5, -.3, -.3, .5, .1}, {1, -.4, .5, .4, .5, -1, .7, .7, .8, .7, -.1, 0, .2, .8, .5}};
    private void shape(int i) {
        double[] s = SHAPE[i], p = who.part; who.build = s[0]; p[Person.MUSCLE] = s[1]; who.shoulders = s[2]; p[Person.BACK] = s[3]; p[Person.CHEST] = who.female ? s[8] : s[4]; p[Person.ABS] = s[5]; who.hips = s[6]; p[Person.BUTT] = s[7]; p[Person.ARMS] = s[9]; p[Person.BICEPS] = s[10]; p[Person.TRICEPS] = s[11]; p[Person.FOREARMS] = s[12]; p[Person.THIGHS] = s[13]; p[Person.CALVES] = s[14];
    }
    private float slide(int i, String label, String low, String high, float x, float y, float w) { who.part[i] = part(label, who.part[i], low, high, x, y, w); return y + 43; }
    private static final String[] PRONOUNS={"She/her","He/him","They/them","She/they","He/they","Any pronouns"};
    private static final String[] IDENTITIES={"Lesbian","Gay","Bisexual","Transgender","Queer","Questioning","Intersex","Asexual","Pansexual","Nonbinary","Aromantic","Straight"};
    private void identity(float x,float y,float w) {
        u().text("How would you like to be known?",x,y+24,28,CREAM,0,1);
        u().text("Both answers are optional. Pick a suggestion or write your own.",x,y+58,18,DIM,0,0);
        int i=m.grid("Pronouns",PRONOUNS,Arrays.asList(PRONOUNS).indexOf(who.pronouns),false,3,x,y+92,w);
        if (i>=0) who.pronouns=PRONOUNS[i];
        who.pronouns=m.edit("Your pronouns",who.pronouns,901,x,y+212,w-165,30);
        if(m.button("Clear",x+w-148,y+212,148,48,true)) who.pronouns="";
        int j=m.grid("LGBTQ+ identity",IDENTITIES,Arrays.asList(IDENTITIES).indexOf(who.identity),false,3,x,y+296,w);
        if(j>=0) who.identity=IDENTITIES[j];
        who.identity=m.edit("Your identity",who.identity,902,x,y+496,w-165,40);
        if(m.button("Clear",x+w-148,y+496,148,48,true)) who.identity="";
        u().text("Leave either field blank to skip it. You can change these later.",x,y+592,17,GOLD,0,0);
    }

    private void body(float x, float y, float w) {
        sex(m.grid("Body", new String[]{"Woman", "Man"}, who.female ? 0 : 1, false, 2, x, y, w) == 0); y += 44;
        presets(x, y, w); y += 90;
        int s = m.grid("Start from", SHAPES, -1, false, 5, x, y, w); if (s >= 0) shape(s); y += 46;
        color("Skin", SKIN, Person.SKINS, who.skin, c -> who.skin = c, x, y, w); y += 44;
        who.height = part("Size", who.height, "small", "tall", x, y, w); y += 43;
        who.build = part("Weight", who.build, "slim", "heavy", x, y, w); y += 43;
        y = slide(Person.MUSCLE, "Muscle", "soft", "carved", x, y, w);
        float c = (w - 40) / 2, q = x + c + 40;
        who.shoulders = part("Shoulders", who.shoulders, "narrow", "broad", x, y, c);
        y = slide(Person.BACK, "Back", "narrow", "broad", q, y, c);
        slide(Person.CHEST, "Chest", "flat", "deep", x, y, c); y = slide(Person.RIBS, "Rib cage", "slim", "deep", q, y, c);
        slide(Person.WAIST, "Waist", "narrow", "wide", x, y, c); y = slide(Person.BELLY, "Belly", "flat", "round", q, y, c);
        slide(Person.ABS, "Abs", "soft", "carved", x, y, c); who.hips = part("Hips", who.hips, "narrow", "wide", q, y, c); y += 43;
        slide(Person.BUTT, "Butt", "small", "large", x, y, c); who.head[59] = part("Neck", who.head[59], "slim", "strong", q, y, c); y += 43;
        outfit = m.toggle("Travelling clothes", outfit, x, y, w);
    }
    private void limbs(float x, float y, float w) {
        float half = (w - 40) / 2, o = x + half + 40; slide(Person.ARMS, "Arms", "thin", "thick", x, y, half); y = slide(Person.FOREARMS, "Forearms", "thin", "thick", o, y, half); slide(Person.BICEPS, "Biceps", "small", "large", x, y, half); y = slide(Person.TRICEPS, "Triceps", "small", "large", o, y, half);
        slide(Person.HANDS, "Hands", "small", "large", x, y, half); y = slide(Person.FEET, "Feet", "small", "large", o, y, half); slide(Person.THIGHS, "Thighs", "thin", "thick", x, y, half); y = slide(Person.CALVES, "Calves", "thin", "thick", o, y, half) + 6;
        who.ears = m.grid("Ears", Person.EARS, who.ears, false, 3, x, y, w); y += 50;
        int v = m.grid("Voice", Voices.HERO, who.voiceSet, false, 3, x, y, w); y += 86; if (v >= 0 && v != who.voiceSet) { who.voiceSet = v; talk = .02; } double old = who.voice; who.voice = part("Pitch", who.voice, "deep", "bright", x, y, w - 150); if (m.button("Listen", x + w - 130, y - 2, 130, 38, true)) talk = .02; y += 50; if (Math.abs(old - who.voice) > .001) talk = .18;
        if (talk > 0 && (talk -= .016) <= 0) if (who.voiceSet > 0) { if (!g().voices.sample(who.voiceSet, 1 + who.voice * .12)) talk = .05; } else g().sound.ui((g().rnd.nextInt(3) == 0 ? "laugh" : "hello") + (who.female ? "_f" : "_m"), .7, 1 + who.voice * .12);
        who.under = m.grid("Underwear", Bare.UNDERWEAR, who.under, false, 3, x, y, w); y += 86; color("Underwear colour", CLOTH, Bare.COLORS, who.underColor, c -> who.underColor = c, x, y, w); y += 50;
        outfit = m.toggle("Travelling clothes", outfit, x, y, w);
    }
    /** A voice that suits a new hero. */ private void speak() { who.voiceSet = who.female ? 1 + rnd.nextInt(2) : 3 + rnd.nextInt(3); }
    private double talk;
    /** Whole heads to start from, the face at rest, and every part of the head on its own. */
    private void head(float x, float y, float w) {
        int s = m.grid("Start from", Person.HEADS, -1, false, 5, x, y, w), was = who.mien; if (s >= 0) { who.headFrom(s); } y += 2 * 40 + 16;
        who.mien = m.grid("Expression", Person.MIENS, who.mien, false, 4, x, y, w); y += 2 * 40 + 20; if (was != who.mien && g().player.a.face != null) g().player.a.face.calm();
        sliders(Person.WHOLE, x, y, w);
    }
    private float sliders(int[] which, float x, float y, float w) { float c = (w - 40) / 2; for (int i = 0; i < which.length; i++) { int k = which[i]; who.head[k] = part(Person.HEAD[k], who.head[k], Person.ENDS[k][0], Person.ENDS[k][1], x + i % 2 * (c + 40), y + i / 2 * 46, c); } return y + (which.length + 1) / 2 * 46; }
    /** One part of the face with everything that can be moved in it, and a way back to the middle. */
    private void part(int[] l, float x, float y, float w) { y = sliders(l, x, y, w); if (m.button("Even these out", x + w - 200, y + 6, 200, 42, true)) for (int k : l) who.head[k] = 0; }
    private void sight(float x, float y, float w) {
        color("Eyes", IRIS, Person.EYES, who.eyes, c -> who.eyes = c, x, y, w); y += 48; float c = (w - 40) / 2; who.eyeSize = step("Eye size", who.eyeSize, x, y, c); who.slant = step("Eye slant", who.slant, x + c + 40, y, c); y += 46;
        who.brows = step("Brow thickness", who.brows, x, y, c); who.arch = step("Brow arch", who.arch, x + c + 40, y, c); y += 52; part(Person.SIGHT, x, y, w);
    }
    private void face(float x, float y, float w) {
        who.lashes = m.grid("Lashes", Person.LASHES, who.lashes, false, 5, x, y, w); y += 56;
        who.paint = step("Eye paint", who.paint, x, y, w); y += 48;
        color("Eye paint colour", SHADOW, Person.SHADES, who.shade, c -> who.shade = c, x, y, w); y += 56;
        color("Lips", LIP, Person.LIPS, who.lips, c -> who.lips = c, x, y, w); y += 56;
        who.dots = step("Freckles", who.dots, x, y, w); y += 48;
        who.age = step("Lines of age", who.age, x, y, w);
    }
    private void hair(float x, float y, float w) {
        who.hair = m.grid("Hair", Dress.HAIR_NAMES, who.hair, false, 4, x, y, w); y += ((Dress.HAIR_NAMES.length + 3) / 4) * 40 + 16;
        color("Hair colour", STRANDS, Person.HAIRS, who.hairColor, c -> who.hairColor = c, x, y, w); y += 64;
        who.beard = m.grid("Beard", Dress.BEARDS, who.beard, false, 3, x, y, w);
    }
    private void marks(float x, float y, float w) {
        if (!editing) { int c = m.grid("Starting clothes", CLOTHES, cloth, false, 4, x, y, w); if (c != cloth) { cloth = c; dye(clothes); } y += 90; }
        who.faceInk = m.grid("Tattoo on the face", Person.FACE_INK, who.faceInk, false, 4, x, y, w); y += 3 * 40 + 14;
        who.bodyInk = m.grid("Tattoo on the body", Person.BODY_INK, who.bodyInk, false, 4, x, y, w); y += 3 * 40 + 14;
        color("Ink", INK, Person.INKS, who.ink, c -> who.ink = c, x, y, w); y += 54;
        who.pierced = m.grid("Piercings", Dress.PIERCE, who.pierced, true, 4, x, y, w); y += 3 * 40 + 14;
        color("Metal", METAL, Person.METALS, who.metal, c -> who.metal = c, x, y, w); y += 44;
        outfit = m.toggle("Travelling clothes", outfit, x, y, w);
    }

    // ------------------------------------------------------------ skills
    private void points(float x, float y, float w) {
        Ui u = u(); int left = left();
        u.text(left == 0 ? "All points are spent" : left + (left == 1 ? " point" : " points") + " to spend", x, y + 22, 26, left == 0 ? TEAL : GOLD, 0, 1);
        u.text("Perk cards can raise them later, and nothing is ever closed to you.", x, y + 48, 17, DIM, 0, 0);
        if (m.button("Spread evenly", x + w - 190, y, 190, 42, true)) Arrays.fill(skills, Skill.LOW + Skill.POINTS / Skill.ALL.length);
        if (m.button("Start over", x + w - 350, y, 150, 42, left < Skill.POINTS)) Arrays.fill(skills, Skill.LOW);
        y += 66;
        for (Skill s : Skill.ALL) {
            int i = s.ordinal(), v = skills[i]; boolean more = left > 0 && v < Skill.HIGH, over = m.over(x, y, w, 96);
            row(s, v, over && more ? v + 1 : v, x, y, w, 96, false, over);
            float bx = x + w - 150;
            if (small("\u2212", s.title + " less", bx, y + 28, v > Skill.LOW)) skills[i]--;
            u.text(String.valueOf(v), bx + 67, y + 60, 32, CREAM, .5f, 1);
            if (small("+", s.title + " more", bx + 94, y + 28, more)) skills[i]++;
            y += 104;
        }
    }
    private boolean small(String s, String name, float x, float y, boolean on) {
        Ui u = u(); boolean o = on && m.over(x, y, 40, 40); u.panel(x, y, 40, 40, 20, o ? 0xf02d444a : 0xd01a252c, on ? o ? TEAL : GOLD : 0x40d9b468, o ? 2.4f : 1.4f);
        u.text(s, x + 20, y + 28, 26, on ? o ? TEAL : CREAM : 0x60a9a492, .5f, 0); return on && m.pressed(name, x, y, 40, 40);
    }
    /** One skill: what it is, what it does now and, when next is higher, what another point would change. */
    private void row(Skill s, int v, int next, float x, float y, float w, float h, boolean on, boolean over) {
        Ui u = u(); u.panel(x, y, w, h, 13, on ? 0xf0243c42 : over ? 0xd0222e35 : 0xb0161e24, on ? TEAL : over ? GOLD : 0x40d9b468, on ? 2.6f : 1.2f);
        u.rect(x + 12, y + 14, 6, h - 28, 3, s.color); u.text(s.title, x + 32, y + 36, 24, s.color, 0, 1); u.wrap(s.about, x + 32, y + 60, 216, 15, DIM, 0);
        String[] now = s.effects(v), then = s.effects(next);
        for (int i = 0; i < 3; i++) {
            String[] a = split(now[i]), b = split(then[i]); float q = x + 266 + i * 154; u.text(a[0], q, y + 40, 15, DIM, 0, 0);
            u.text(a[1], q, y + 64, 19, CREAM, 0, 0); if (!a[1].equals(b[1])) u.text("\u2192 " + b[1], q + u.width(a[1], 19, 0) + 7, y + 64, 19, TEAL, 0, 0);
        }
    }
    private static String[] split(String s) { int i = s.indexOf('+'); if (i < 0) i = s.indexOf('\u2212'); if (i < 0) { i = s.indexOf(" as usual"); return new String[]{s.substring(0, i), "usual"}; } return new String[]{s.substring(0, i - 1), s.substring(i)}; }

    // ------------------------------------------------------------ a new level
    void level(float W, float H) {
        Growth q = g().player.growth; if (!g().creative && q.open <= 0) { m.close(); return; }
        Ui u = u(); Player p = g().player; float w = 1280, h = 800, x = W / 2 - w / 2, y = H / 2 - h / 2; m.frame(x, y, w, h, g().creative ? "Creative training" : "Level " + (q.level - q.open + 1));
        if (m.age() < .5) m.typed(); /* a click meant for the world must not choose anything */
        m.figure(x + 40, y + 96, 330, 560); float rx = x + 410, rw = w - 450; steps(x + 40, y + 676, 330);
        if (page == 0) {
            u.text("What would you like to improve?", rx, y + 124, 26, GOLD, 0, 1); float cw = (rw - 32) / 3, ch = 420;
            for (int i = 0; i < 3; i++) {
                float cx = rx + i * (cw + 16), cy = y + 156; boolean o = m.over(cx, cy, cw, ch), on = gauge == i;
                u.panel(cx, cy, cw, ch, 16, on ? 0xf0243c42 : o ? 0xe0222e35 : 0xc0161e24, on ? TEAL : o ? TINTS[i] : 0x50d9b468, on || o ? 2.6f : 1.3f);
                u.gradient(cx + 3, cy + 3, cw - 6, 170, 14, 0x00000000 | TINTS[i] & 0xffffff | (o ? 0x50000000 : 0x30000000), 0x00000000 | TINTS[i] & 0xffffff);
                picture(i, cx + cw / 2, cy + 96, o ? 1.08f : 1);
                double now = i == 0 ? p.a.max() : i == 1 ? p.a.f.maxStamina : p.maxMana(); u.text(GAUGES[i], cx + cw / 2, cy + 214, 27, CREAM, .5f, 1);
                String s = String.format(Locale.ROOT, "%.0f \u2192 %.0f", now, now + (i==0?1:10)); u.text(s, cx + cw / 2, cy + 250, 24, TINTS[i], .5f, 0);
                u.wrap(USES[i], cx + 24, cy + 296, cw - 48, 17, DIM, 0); u.text(String.valueOf(i + 1), cx + cw / 2, cy + ch - 18, 16, GOLD, .5f, 0);
                if (m.pressed(GAUGES[i], cx, cy, cw, ch) || g().win.pressed(GLFW_KEY_1 + i)) { if(g().creative){q.choose(i); m.typed(); m.open(Menu.SHEET,false); return;}
                    gauge = i; page = 1; card = -1; turned = 0; m.typed(); g().sound.ui("cloth", .5, 1.2); return; }
            }
            if (m.button("Later", rx, y + h - 90, 200, 56, true)) { m.close(); return; }
        } else cards(q, p, rx, y, rw, h);
    }
    /** Three cards out of the deck, one may be kept. */
    private void cards(Growth q, Player p, float x, float y, float w, float h) {
        Ui u = u(); Perk[] o = p.perks.offer(); int full = p.perks.slots.size(); turned += .02;
        u.text(o.length > 0 ? "Which card do you keep?" : "You hold every card there is", x, y + 124, 26, GOLD, 0, 1); boolean none = full >= p.perks.places(); u.text(full + " of " + p.perks.places() + " places taken" + (none ? ". A new card is put aside" : ""), x + w, y + 122, 17, none ? GOLD : DIM, 1, 0);
        float cw = (w - 32) / 3, ch = 500;
        for (int i = 0; i < o.length; i++) {
            Perk k = o[i]; float cx = x + i * (cw + 16), cy = y + 150, in = (float) Math.max(0, Math.min(1, turned * 3 - i * .35)); if (in <= 0) continue; cy += (1 - in) * (1 - in) * 60; boolean over = m.over(cx, cy, cw, ch), on = card == i; u.alpha = in;
            card(k, p.perks.all(k), cx, cy - (over || on ? 6 : 0), cw, ch, on, over, i + 1);
            u.alpha = 1;
            if (in >= 1 && (m.pressed("Card " + (i + 1), cx, cy, cw, ch) || g().win.pressed(GLFW_KEY_1 + i))) { card = i; g().sound.ui("click", .4, 1.2); }
        }
        if (m.button("Back", x, y + h - 90, 200, 56, true)) { page = 0; return; }
        boolean ok = card >= 0 || o.length == 0; if (m.button("Done", x + w - 260, y + h - 90, 260, 56, ok) || ok && g().win.pressed(GLFW_KEY_ENTER)) {
            Perk k = card < 0 ? null : o[card]; q.choose(gauge); boolean room = k == null || p.perks.has(k) || p.perks.slots.size() < p.perks.places(); if (k != null) p.perks.take(k); g().sound.ui("goal", .6, 1.2); g().toast(GAUGES[gauge] + (gauge==0?" +1 (half a heart)":" +10") + (k == null ? "" : ", " + k.title + (room ? "" : " (put aside)"))); page = 0; gauge = card = -1; m.typed(); if (q.open <= 0) m.close();
        }
    }
    /** One card: picture, name, what it does with one more copy, and how many the hero has. */
    private void card(Perk k, int have, float x, float y, float w, float h, boolean on, boolean over, int key) {
        Ui u = u();
        int foil = CardArt.foil(k);
        float mid = x + w / 2;
        g().hud.paintings.face(u, g().player.perks, k, x, y, w, h, 224, true, true, over, on);
        u.panel(x + 15, y + 15, 32, 34, 6, 0xef0a1018, on ? TEAL : foil, 1.8f);
        u.text(String.valueOf(key), x + 31, y + 39, 21, CREAM, .5f, 1);
        CardArt.heading(u, k.title, mid, y + 254, w - 32, 27, CREAM, 1);
        String meta = (k.rarity.label + "  \u00b7  " + k.way.title).toUpperCase(java.util.Locale.ROOT);
        CardArt.heading(u, meta, mid, y + 284, w - 28, 15, foil, 0);

        String effect = k.says(have + 1).replace(" %", "%").replace(" +", "\u00a0+");
        boolean skill = k.way == Perk.Way.SKILL;
        String bonus = skill ? "" : k.raises(have + 1);
        int rows = bonus.isEmpty() ? 0 : 1;
        if (skill) for (int i = 0; i < 5; i++) if (k.adds(i) > 0) rows++;
        float font = 19, step = 24;
        java.util.List<String> lines = new java.util.ArrayList<>();
        while (true) {
            lines.clear();
            String line = "";
            for (String word : effect.split(" ")) {
                if (!line.isEmpty() && u.width(line + " " + word, font, 0) > w - 38) {
                    lines.add(line);
                    line = "";
                }
                line = line.isEmpty() ? word : line + " " + word;
            }
            lines.add(line);
            if ((lines.size() + rows) * step <= 119 || font <= 15) break;
            font--;
            step -= 1.5f;
        }
        float ty = y + 370 - (lines.size() + rows - 1) * step / 2 + 5;
        for (String line : lines) {
            u.text(line, mid, ty, font, CREAM, .5f, 0);
            ty += step;
        }
        if (!bonus.isEmpty()) u.text(bonus, mid, ty + 4, 17, GOLD, .5f, 0);
        if (skill) for (int i = 0; i < 5; i++) if (k.adds(i) > 0) {
            int v = g().player.stats[i];
            u.text(Skill.ALL[i].title, x + 29, ty, 16, Skill.ALL[i].color, 0, 0);
            u.text(v + "  \u2192  " + (v + k.adds(i)), x + w - 29, ty, 16, CREAM, 1, 0);
            ty += step;
        }
        String status = on ? "Selected" : have == 0 ? "New" : "Owned  " + have;
        u.text(status, k.most == 1 ? mid : x + 24, y + h - 27, 17, on ? TEAL : CREAM, k.most == 1 ? .5f : 0, 0);
        if (k.most > 1) for (int i = 0; i < k.most; i++) {
            float px = x + w - 30 - (k.most - i - 1) * 21;
            u.panel(px - 6, y + h - 39, 12, 12, 6, i < have ? TEAL : i == have ? foil : 0xff182027,
                i < have ? TEAL : i == have ? CREAM : 0xff788188, 1.5f);
        }
    }
    private void steps(float x, float y, float w) {
        Ui u = u(); String[] n = {"Grow", "Keep"}; float d = w / n.length;
        for (int i = 0; i < n.length; i++) { float cx = x + d * (i + .5f); boolean on = i == page, past = i < page; if (i > 0) u.rect(cx - d + 26, y + 17, d - 52, 2, 1, past || on ? TEAL : 0x50d9b468); u.panel(cx - 17, y, 34, 34, 17, on ? 0xf0305058 : 0xd01a252c, on || past ? TEAL : 0x60d9b468, 2); u.text(String.valueOf(i + 1), cx, y + 24, 18, on || past ? TEAL : DIM, .5f, 0); u.text(i == 0 && gauge >= 0 ? GAUGES[gauge] : n[i], cx, y + 58, 17, on ? CREAM : DIM, .5f, 0); }
    }
    private void picture(int i, float cx, float cy, float k) {
        Ui u = u(); if (i == 0) { float s = 104 * k; u.heart(cx - s / 2, cy - s / 2, s, 1, 0xfff4606e, 0xff86203a, .12f, false, 0); return; }
        float r = 46 * k; u.ring(cx, cy, r, 11 * k, 1, 0x60141a20, 0); u.ring(cx, cy, r, 11 * k, i == 1 ? .78f : .62f, TINTS[i], 0x90141a20); u.text(i == 1 ? "S" : "M", cx, cy + 13 * k, 38 * k, TINTS[i], .5f, 1);
    }
}
