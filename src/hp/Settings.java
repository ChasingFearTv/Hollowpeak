package hp;

import static hp.Hud.*;

import engine.gfx.Quality;
import engine.ui.Ui;
import java.util.Locale;

/** The options: graphics, game, controls, credits. Everything that changes the picture is on one long page, which can stand at the side, so that the land behind it shows every change at once. */
final class Settings {
    static final int GRAPHICS = 0, GAME = 1, CONTROLS = 2, CREDITS = 3; private static final String[] TABS = {"Graphics", "Game", "Controls", "Credits"};
    /** Ready-made airs: haze, mist, rays, cloud amount, cloud height, sunlight, light in the shade, glow, brightness, colour. */
    private static final String[] AIRS = {"Natural", "Clear", "Dreamy", "Vivid", "Brooding"};
    private static final float[][] AIR = {{1, 1, 1, 1, 1, 1, 1, 1, 1, 1.1f}, {.35f, .3f, .7f, .6f, 1.2f, 1.08f, 1.05f, .8f, 1.03f, 1.12f}, {1.7f, 2.2f, 1.8f, 1.1f, .9f, 1.05f, 1.25f, 2, 1.05f, 1.02f}, {.7f, .8f, 1.3f, .85f, 1, 1.12f, 1.2f, 1.2f, 1.06f, 1.38f}, {1.9f, 2, 1.2f, 1.9f, .7f, .8f, .85f, .9f, .92f, .82f}};

    private final Menu m; int tab; /** The page of graphics stands at the side. */ private boolean aside; private float down, length;
    boolean aside() { return aside && tab == GRAPHICS; }
    Settings(Menu m) { this.m = m; }
    private Quality q() { return m.game().R.q; }

    /** Draws the page; true when it wants to be closed. */
    boolean draw(float W, float H) {
        boolean side = aside(); float w = side ? 640 : 1240, h = 800, x = side ? 40 : W / 2 - w / 2, y = H / 2 - h / 2; Ui u = m.ui(); m.lists(true); m.frame(x, y, w, h, "Options"); float tx = x + 40, ty = y + 76, gap = 8, tw = (w - 80 - 4 * gap) / 5;
        for (int i = 0; i < TABS.length; i++) { boolean on = tab == i, o = m.over(tx, ty, tw, 42); u.trim(tx, ty, tw, 42, on ? 0xff214446 : o ? 0xff233945 : 0xf0101e27, on ? TEAL : o ? GOLD : 0x505f7a80, 6); if (on) u.rect(tx + 12, ty + 40, tw - 24, 2, 1, TEAL);
            u.text(TABS[i], tx + tw / 2, ty + 28, side ? 16 : 19, on ? TEAL : CREAM, .5f, 0); if (m.pressed(TABS[i], tx, ty, tw, 42)) { tab = i; m.unroll(); } tx += tw + gap; }
        if (m.button("Guide", tx, ty, tw, 42, true)) { m.unroll(); m.guide(null); return false; }
        if (tab == GAME) u.rect(x + w / 2, y + 144, 1, h - 247, 0, 0x506b898b); u.rect(x + 42, y + h - 85, w - 84, 1, 0, 0x7087a7a4);
        switch (tab) { case GRAPHICS -> page(x + 50, y + 132, w - 100, h - 222); case GAME -> game(x + 50, y + 148, w - 100); case CREDITS -> credits(x + 50, y + 148, w - 100); default -> controls(x + 50, y + 150, w - 100); }
        Game g = m.game(); if (tab < CONTROLS) u.text(side ? String.format(Locale.ROOT, "%.0f FPS", g.hud.fps()) : String.format(Locale.ROOT, "%d x %d      /      %.0f FPS      /      GPU %.1f ms      /      Render scale %.0f%%", g.R.width(), g.R.height(), g.hud.fps(), g.R.gpuMs, g.R.scaleNow * 100), x + 50, y + h - 40, 18, DIM, 0, 0);
        if (tab == GRAPHICS && m.button(side ? "Whole page" : "See the land", x + w - (side ? 420 : 470), y + h - 70, side ? 180 : 210, 48, true)) { aside = !aside; down = 0; m.unroll(); }
        boolean done = m.button("Done", x + w - (side ? 230 : 250), y + h - 70, side ? 180 : 210, 48, true); if (done) m.unroll(); m.lists(false); return done;
    }

    /** The page of graphics: two columns, or one at the side, and longer than its window. */
    private void page(float x, float y, float w, float h) {
        Ui u = m.ui(); float most = Math.max(0, length - h); if (m.over(x - 20, y, w + 40, h) && m.game().win.wheel != 0) { down -= (float) m.game().win.wheel * 70; m.unroll(); } down = Math.max(0, Math.min(most, down));
        u.clip(x - 12, y, w + 40, h); m.within(y, y + h); float top = y + 18 - down, r = top;
        if (aside) { r = performance(x, r, w) + 34; r = display(x, r, w) + 34; r = land(x, r, w) + 34; r = light(x, r, w) + 34; r = air(x, r, w); r = sky(x, r, w); r = sun(x, r, w); }
        else { float cw = (w - 50) / 2, b = x + cw + 50; r = Math.max(performance(x, r, cw), display(b, r, cw)) + 34; r = Math.max(land(x, r, cw), light(b, r, cw)) + 34; r = air(x, r, w); r = Math.max(sky(x, r, cw), sun(b, r, cw)); u.rect(x + w / 2, y, 1, h, 0, 0x306b898b); }
        length = r - top + 26; u.noClip(); m.within(-1e9f, 1e9f); if (most > 0) { float bar = Math.max(40, h * h / length); u.rect(x + w + 22, y, 5, h, 2, 0xff1b2a33); u.rect(x + w + 22, y + (h - bar) * down / most, 5, bar, 2, TEAL); }
    }
    private static final float ROW = 45;
    private float title(String s, float x, float y) { m.ui().text(s, x, y, 20, GOLD, 0, 1); return y + 14; }

    private float performance(float a, float r, float cw) {
        Game g = m.game(); Quality q = q(); r = title("Performance", a, r);
        int p = m.choice("Quality", Quality.PRESETS, q.preset, a, r, cw); if (p != q.preset) { int v = q.viewChunks, z = q.horizon; q.preset(p); if (q.viewChunks != v || q.horizon != z) rebuild(); } r += ROW;
        int t = m.choice("Ray tracing", Quality.RT, q.rtPreset, a, r, cw); if (t != q.rtPreset) { q.rt(t); g.R.cut(); } r += ROW;
        int z = m.choice("View distance", new String[]{"4 km", "8 km", "12 km", "16 km"}, Math.max(0, Math.min(3, q.horizon - 1)), a, r, cw); if (z != q.horizon - 1) { q.horizon = z + 1; rebuild(); } r += ROW;
        /* the land beyond is drawn as well, up to the view distance, only simpler */ int c = pick("Render distance", CHUNKS, "", q.viewChunks, a, r, cw); if (c != q.viewChunks) { q.viewChunks = c; rebuild(); } r += ROW;
        int cap = q.vsync ? 1 : 0; for (int i = 2; i < PACE.length && cap == 0; i++) if (q.frameCap == PACE[i]) cap = i; int n = m.list("Frame pacing", PACES, cap, "At most " + q.frameCap, a, r, cw); if (n != cap) { q.frameCap = PACE[n]; if (q.vsync != (n == 1)) { q.vsync = n == 1; g.win.vsync(q.vsync); } } r += ROW;
        q.targetFps = pick("Hold frame rate", new int[]{60, 90, 120, 165}, "", q.targetFps, a, r, cw); r += ROW; q.dynamic = m.toggle("Adapt resolution", q.dynamic, a, r, cw); r += ROW; q.renderScale = pick("Render scale", new int[]{58, 67, 77, 87, 100}, "%", q.renderScale, a, r, cw); r += ROW;
        g.opt.showFps = m.toggle("Show frame rate", g.opt.showFps, a, r, cw); return r + ROW;
    }
    private float display(float b, float r, float cw) {
        Game g = m.game(); Quality q = q(); r = title("Display", b, r); boolean fs = m.toggle("Full screen", q.fullscreen, b, r, cw); if (fs != q.fullscreen) { q.fullscreen = fs; g.win.fullscreen(fs); } r += ROW;
        int size = -1; for (int i = 0; i < SIZES.length; i++) if (!q.fullscreen && g.win.w == SIZES[i][0] && g.win.h == SIZES[i][1]) size = i; int s = m.list("Window resolution", SIZE, size, q.fullscreen ? "Full screen" : g.win.w + " x " + g.win.h, b, r, cw); if (s != size) { /* choosing a size means a window */ q.windowWidth = SIZES[s][0]; q.windowHeight = SIZES[s][1]; g.win.size(q.windowWidth, q.windowHeight); if (q.fullscreen) { q.fullscreen = false; g.win.fullscreen(false); } } r += ROW;
        int by = m.list("Renderer", Backend.NAMES, q.renderer, "", b, r, cw); if (by != q.renderer) { q.renderer = by; Backend.forget(g.home); } r += ROW;
        String hint = Backend.hint(q.renderer); if (hint != null) { m.ui().text(hint, b, r + 2, 16, GOLD, 0, 0); r += 32; }
        q.fov = m.slider("Field of view", q.fov, 50, 110, "%.0f", b, r, cw); r += ROW; q.brightness = m.slider("Brightness", q.brightness, .7f, 1.5f, "%.2f", b, r, cw); r += ROW; q.saturation = m.slider("Colour", q.saturation, .4f, 1.6f, "%.2f", b, r, cw); r += ROW; q.sharpen = m.slider("Sharpness", q.sharpen, 0, 1, "%.2f", b, r, cw); r += ROW;
        q.outlines = m.toggle("Drawn outlines", q.outlines, b, r, cw); r += ROW; g.opt.shake = m.toggle("Camera shake", g.opt.shake, b, r, cw); r += ROW; m.interfaceSize("Interface size", b, r, cw); return r + ROW;
    }
    private static final int[] CHUNKS = {5, 7, 10, 12, 16}, /** Frames in a second; the second one waits for the screen. */ PACE = {0, 0, 30, 60, 90, 120, 144, 165, 240}; private static final String[] PACES = {"Uncapped", "V-Sync", "At most 30", "At most 60", "At most 90", "At most 120", "At most 144", "At most 165", "At most 240"}, SIZE = {"1280 x 720", "1600 x 900", "1920 x 1080", "2560 x 1440", "3840 x 2160"};
    private static final int[][] SIZES = {{1280, 720}, {1600, 900}, {1920, 1080}, {2560, 1440}, {3840, 2160}};
    /** One of some numbers; none of them is marked when it is another. */
    private int pick(String label, int[] of, String unit, int now, float x, float y, float w) { String[] s = new String[of.length]; int k = -1; for (int i = 0; i < of.length; i++) { s[i] = of[i] + unit; if (of[i] == now) k = i; } k = m.choice(label, s, k, x, y, w); return k < 0 ? now : of[k]; }

    private float land(float a, float r, float cw) {
        Game g = m.game(); Quality q = q(); r = title("Land and pictures", a, r); look(g, a, r, cw); r += ROW;
        int px = m.choice("Terrain textures", new String[]{"Auto (" + (q.preset == 0 ? 512 : 1024) + ")", "256", "512", "1024"}, Math.clamp(q.blockTextures, 0, 3), a, r, cw); if (px != q.blockTextures) { q.blockTextures = px; Textures.resize(g.R); } r += ROW;
        int f = q.filtering == 0 ? 0 : 1 + Integer.numberOfTrailingZeros(Math.clamp(q.filtering, 1, 16)), k = m.choice("Anisotropic filtering", new String[]{"Auto", "1", "2", "4", "8", "16"}, f, a, r, cw); if (k != f) q.filtering = k == 0 ? 0 : 1 << k - 1; r += ROW;
        String auto = "Auto (" + (1 << (q.presetMaterialTier() - 1)) + "K)"; q.materialQuality = m.choice("Model materials", new String[]{auto, "1K", "2K", "4K"}, Math.clamp(q.materialQuality, 0, 3), a, r, cw); r += ROW;
        q.grassDistance = m.slider("Grass distance", q.grassDistance, 0, 175, "%.0f m", a, r, cw); r += ROW; q.grassDensity = m.slider("Grass thickness", q.grassDensity, .2f, 1, "%.2f", a, r, cw); return r + ROW;
    }
    private float light(float b, float r, float cw) {
        Game g = m.game(); Quality q = q(); r = title("Shadows, water and glass", b, r); int[] sun = {0, 1024, 2048, 3072, 4096}; int was = q.sunShadows ? q.shadowSize : 0, now = 0; for (int i = 1; i < 5; i++) if (sun[i] == was) now = i; int k = m.choice("Sun shadows", new String[]{"Off", "1024", "2048", "3072", "4096"}, now, b, r, cw); if (k != now) { q.sunShadows = k > 0; if (k > 0) q.shadowSize = sun[k]; g.R.cut(); } r += ROW;
        q.shadowDistance = m.slider("Shadows reach", q.shadowDistance, 80, 520, "%.0f m", b, r, cw); r += ROW; q.ao = m.toggle("Contact shadows", q.ao, b, r, cw); r += ROW; q.water = m.choice("Water quality", new String[]{"Simple", "Detailed", "Reflecting"}, Math.clamp(q.water, 0, 2), b, r, cw); r += ROW;
        q.glassDetail = m.choice("Glass and ice", new String[]{"Auto", "Plain", "Refracting", "Coloured"}, Math.clamp(q.glassDetail, 0, 3), b, r, cw); r += ROW; q.glassMirror = m.choice("Glass reflections", new String[]{"Auto", "Sky", "Screen", "Ray traced"}, Math.clamp(q.glassMirror, 0, 3), b, r, cw); return r + ROW;
    }
    /** Whether the land is made of blocks or smooth. */
    void look(Game g, float x, float y, float w) { Options o = g.opt; int k = m.choice("Look of the land", new String[]{"Blocks", "Smooth"}, o.blocks ? 0 : 1, x, y, w); if ((k == 0) != o.blocks) { o.blocks = k == 0; g.look(); } }
    private void rebuild() { Game g = m.game(); if (g.world != null) { g.R.newScene(); g.world.remeshAll(); } }

    /** Ready-made moods of the sky; the options below are what they change. */
    private float air(float x, float r, float w) {
        Quality q = q(); r = title("Sky and light", x, r); float bw = (w - 4 * 8) / 5; for (int i = 0; i < AIRS.length; i++) { float[] v = AIR[i]; if (m.button(AIRS[i], x + i * (bw + 8), r, bw, 38, !same(q, v))) { q.air(); q.haze = v[0]; q.mist = v[1]; q.rays = v[2]; q.cloudAmount = v[3]; q.cloudHeight = v[4]; q.sunlight = v[5]; q.skylight = v[6]; q.glow = v[7]; q.brightness = v[8]; q.saturation = v[9]; } } return r + 52;
    }
    private float sky(float x, float r, float w) {
        Quality q = q(); q.clouds = m.toggle("Volumetric clouds", q.clouds, x, r, w); r += ROW; q.cloudAmount = m.slider("Cloud amount", q.cloudAmount, 0, 2, "%.2f", x, r, w); r += ROW; q.cloudHeight = m.slider("Cloud height", q.cloudHeight, .5f, 2, "%.2f", x, r, w); r += ROW; q.cloudShade = m.toggle("Cloud shadows", q.cloudShade, x, r, w); r += ROW;
        q.haze = m.slider("Distance haze", q.haze, 0, 3, "%.2f", x, r, w); r += ROW; q.mist = m.slider("Valley mist", q.mist, 0, 3, "%.2f", x, r, w); return r + ROW;
    }
    private float sun(float x, float r, float w) {
        Quality q = q(); q.sunlight = m.slider("Sunlight", q.sunlight, .4f, 1.6f, "%.2f", x, r, w); r += ROW; q.skylight = m.slider("Light in the shade", q.skylight, .4f, 2.2f, "%.2f", x, r, w); r += ROW; q.shafts = m.toggle("Sun rays", q.shafts, x, r, w); r += ROW; q.rays = m.slider("Strength of rays", q.rays, 0, 2.5f, "%.2f", x, r, w); r += ROW;
        q.bloom = m.toggle("Glow", q.bloom, x, r, w); r += ROW; q.glow = m.slider("Strength of glow", q.glow, 0, 2.5f, "%.2f", x, r, w); return r + ROW;
    }
    private static boolean same(Quality q, float[] v) { return near(q.haze, v[0]) && near(q.mist, v[1]) && near(q.rays, v[2]) && near(q.cloudAmount, v[3]) && near(q.cloudHeight, v[4]) && near(q.sunlight, v[5]) && near(q.skylight, v[6]) && near(q.glow, v[7]) && near(q.brightness, v[8]) && near(q.saturation, v[9]) && q.clouds && q.cloudShade; }
    private static boolean near(float a, float b) { return Math.abs(a - b) < .005f; }

    private void game(float x, float y, float w) {
        Game g = m.game(); Options o = g.opt; float cw = (w - 50) / 2, a = x, b = x + cw + 50, st = 47, r = y; Ui u = m.ui(); u.text("Gameplay", a, r, 20, GOLD, 0, 1); u.text("Sound and help", b, r, 20, GOLD, 0, 1); r += 14; float R = r;
        o.sensitivity = m.slider("Mouse speed", o.sensitivity, .2f, 3, "%.2f", a, r, cw); r += st; o.invertY = m.toggle("Invert mouse", o.invertY, a, r, cw); r += st; o.difficulty = m.choice("Enemies", Options.DIFFICULTY, o.difficulty, a, r, cw); r += st; o.autoJump = m.toggle("Hop up blocks", o.autoJump, a, r, cw); r += st; o.levelUps = m.toggle("Open level-ups", o.levelUps, a, r, cw); r += st;
        o.dismember = m.toggle("Severed limbs", o.dismember, a, r, cw); r += st; o.refill = m.toggle("Fill the empty hand", o.refill, a, r, cw); r += st; o.rightTool = m.toggle("Pick the right tool", o.rightTool, a, r, cw); r += st; o.words = m.toggle("Write what people say", o.words, a, r, cw); r += st; o.remarks = m.toggle("My hero talks", o.remarks, a, r, cw); r = R; o.master = m.slider("Volume", o.master, 0, 1, "%.2f", b, r, cw); r += st; o.effects = m.slider("Effects", o.effects, 0, 1, "%.2f", b, r, cw); r += st; o.music = m.slider("Music", o.music, 0, 1, "%.2f", b, r, cw); r += st; o.voices = m.slider("Voices", o.voices, 0, 1, "%.2f", b, r, cw); r += st;
        o.names = m.toggle("Name what I see", o.names, b, r, cw); r += st; o.quiet = m.toggle("Quiet screen in peace", o.quiet, b, r, cw); r += st; o.nearby = m.toggle("Craft from chests nearby", o.nearby, b, r, cw);
        r+=st;
        String song=g.sound.currentSong();
        float half=(cw-10)/2;
        if(m.button("Hide current song",b,r,half,40,song!=null) && song!=null && !g.sound.hideSong(song))g.toast("Could not save music settings");
        if(m.button("Restore hidden songs",b+half+10,r,half,40,g.sound.hiddenSongs()) && !g.sound.hideSong(null))g.toast("Could not save music settings");
    }
    // ------------------------------------------------------------ thanks
    /** Those whose recordings and music are in the game, read from res/sounds/CREDITS.txt, so that nobody is forgotten when sounds change. */ private static String thanks;
    private static String thanks() {
        if (thanks != null) return thanks; java.util.TreeSet<String> l = new java.util.TreeSet<>(String.CASE_INSENSITIVE_ORDER);
        try { java.util.regex.Matcher q = java.util.regex.Pattern.compile(" by (\\S+)\\s+https://opengameart").matcher(java.nio.file.Files.readString(java.nio.file.Path.of(System.getProperty("engine.res", "res"), "sounds", "CREDITS.txt"))); while (q.find()) { String n = q.group(1).replace("1gmailcom", ""); l.add(n.equals("kenney") ? "Kenney" : n); } } catch (java.io.IOException e) { engine.core.Log.error("credits", e); }
        return thanks = String.join(",  ", l);
    }
    private void credits(float x, float y, float w) {
        Ui u = m.ui(); float cw = (w - 60) / 2, b = x + cw + 60, r = y;
        r = part("3D models and movements", "Models made with Tripo AI (tripo3d.ai), movements of people with Meshy (meshy.ai).", x, r, cw); r = part("Voices and new music", "Spoken by voices made with Suno AI (suno.com), together with many pieces of music, for this game.", x, r, cw); r = part("Pictures", "Textures, cards and menu art made with ChatGPT for this game.", x, r, cw);
        r = part("Sounds that ask for credit", "\"Pig grunt\" by Erdie, Wikimedia Commons. \"Mining Pick\" by spookymodem, OpenGameArt. Both Creative Commons Attribution 3.0 (creativecommons.org/licenses/by/3.0), cut and made as loud as the others.", x, r, cw);
        r = part("Wild voices", "Wolves, elk, owls, streams, wind and the sea were recorded by the U.S. National Park Service. Horse, hens, rabbit and one of the pigs: alys, stilgar, kessir and others on Wikimedia Commons.", x, r, cw); part("Programs", "Java by OpenJDK and Eclipse Adoptium. LWJGL 3, GLFW, OpenAL Soft, jemalloc and stb.", x, r, cw);
        r = part("Sounds and music from OpenGameArt", "Given to everybody for free (CC0). Thank you!", b, y, cw); r = u.wrap(thanks(), b, r, cw, 18, CREAM, 0) + 30; part("Playing and sharing", "Hollowpeak is free: made to play and share, not to sell. Titles and links for every sound are in CREDITS.txt in the game's folder.", b, r, cw);
    }
    private float part(String title, String s, float x, float y, float w) { Ui u = m.ui(); u.text(title, x, y, 20, GOLD, 0, 1); return u.wrap(s, x, y + 28, w, 18, CREAM, 0) + 22; }
    // ------------------------------------------------------------ keys
    /** The key that is being changed. */ Key catching; /** The click of this frame was meant for that key. */ boolean ate; private String said = "";
    /** Waits for the new key; true while it does, so that nothing else reacts. */
    boolean take(engine.core.Window w) {
        if (catching == null) return false; int c = w.any(); if (c < 0) return true; ate = true; Key k = catching; catching = null; if (c == org.lwjgl.glfw.GLFW.GLFW_KEY_ESCAPE) { said = ""; return true; }
        k.now = c; m.game().sound.ui("click", .5, 1.2); java.util.List<Key> l = k.clash(); said = l.isEmpty() ? "" : k.label() + " is also used for: " + String.join("; ", l.stream().map(q -> name(q).toLowerCase(Locale.ROOT)).toList()); return true;
    }
    private static String name(Key k) { return k.ordinal() >= Key.SLOT1.ordinal() && k.ordinal() <= Key.SLOT9.ordinal() ? "Place " + k.title : k.title; }
    private void controls(float x, float y, float w) {
        keys(x, y - 4, w, 566, true); Ui u = m.ui(); u.text(catching != null ? "Press a key, a mouse button or turn the wheel. Esc cancels." : said.isEmpty() ? "Click a key to change it. Esc always opens the menu." : said, x, y + 610, 18, catching != null ? TEAL : said.isEmpty() ? DIM : RED, 0, 0);
        if (m.button("Reset all keys", x + w - 420, y + 580, 200, 48, true)) { Key.usual(); said = ""; }
    }
    /** All keys in three columns, to read or to change. */
    void keys(float x, float y, float w, float h, boolean change) {
        Ui u = m.ui(); float gap = 34, cw = (w - 2 * gap) / 3, st = h / 18, bw = 118, bh = st - 4; for (int c = 0; c < 3; c++) { float a = x + c * (cw + gap), r = y; for (Object o : Key.PAGE[c]) {
            if (o instanceof String s) { u.text(s, a, r + st * .72f, 19, GOLD, 0, 1); r += st; continue; } Key k = (Key) o; int i = k.ordinal() - Key.SLOT1.ordinal();
            if (i >= 0 && i < 9) { float q = (cw - 12) / 3; for (int n = 0; n < 3; n++) { Key e = Key.slot(i + n); u.text(e.title, a + n * (q + 6), r + st * .70f, 16, CREAM, 0, 0); box(e, a + n * (q + 6) + 16, r + 2, q - 16, bh, change); } }
            else { u.text(k.title, a, r + st * .70f, 17, CREAM, 0, 0); box(k, a + cw - bw, r + 2, bw, bh, change); } r += st; } }
    }
    private void box(Key k, float x, float y, float w, float h, boolean change) {
        Ui u = m.ui(); boolean on = change && catching == k, o = change && m.over(x, y, w, h); u.trim(x, y, w, h, on ? 0xff214446 : o ? 0xff233945 : 0xff142a36, on ? TEAL : !k.clash().isEmpty() ? RED : o ? GOLD : 0x91d9b468, 5);
        String s = on ? w < 100 ? "..." : "Press a key" : k.label(); float z = 16; while (z > 10 && u.width(s, z, 0) > w - 8) z -= .5f; u.text(s, x + w / 2, y + h / 2 + 6, z, on ? TEAL : k.now != k.usual ? CREAM : GOLD, .5f, 0); if (change && m.pressed("Key " + name(k), x, y, w, h)) { catching = k; said = ""; }
    }
}
