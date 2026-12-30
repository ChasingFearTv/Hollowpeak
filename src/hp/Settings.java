package hp;

import static hp.Hud.*;

import engine.gfx.Quality;
import engine.ui.Ui;
import java.util.Locale;

/** The options: graphics, sky and light, game, controls, credits. The sky page stands at the side, so the land behind it shows every change at once. */
final class Settings {
    static final int GRAPHICS = 0, SKY = 1, GAME = 2, CONTROLS = 3, CREDITS = 4; private static final String[] TABS = {"Graphics", "Sky and light", "Game", "Controls", "Credits"};
    /** Ready-made airs: haze, mist, rays, cloud amount, cloud height, sunlight, light in the shade, glow, brightness, colour. */
    private static final String[] AIRS = {"Natural", "Clear", "Dreamy", "Vivid", "Brooding"};
    private static final float[][] AIR = {{1, 1, 1, 1, 1, 1, 1, 1, 1, 1.1f}, {.35f, .3f, .7f, .6f, 1.2f, 1.08f, 1.05f, .8f, 1.03f, 1.12f}, {1.7f, 2.2f, 1.8f, 1.1f, .9f, 1.05f, 1.25f, 2, 1.05f, 1.02f}, {.7f, .8f, 1.3f, .85f, 1, 1.12f, 1.2f, 1.2f, 1.06f, 1.38f}, {1.9f, 2, 1.2f, 1.9f, .7f, .8f, .85f, .9f, .92f, .82f}};

    private final Menu m; int tab;
    Settings(Menu m) { this.m = m; }
    private Quality q() { return m.game().R.q; }

    /** Draws the page; true when it wants to be closed. */
    boolean draw(float W, float H) {
        boolean side = tab == SKY; float w = side ? 640 : 1240, h = 800, x = side ? 40 : W / 2 - w / 2, y = H / 2 - h / 2; Ui u = m.ui(); m.frame(x, y, w, h, side ? null : "Options");
        if (side) u.label("Sky and light", x + w / 2, y + 50, 32, CREAM, .5f, 1); float tx = x + 40, ty = y + 76, tw = (w - 80 - (side ? 4 : 5) * 8) / (side ? 5 : 6), gap = 8;
        for (int i = 0; i < TABS.length; i++) { boolean on = tab == i, o = m.over(tx, ty, tw, 42); u.trim(tx,ty,tw,42,on ? 0xff214446 : o ? 0xff233945 : 0xf0101e27,on ? TEAL : o ? GOLD : 0x505f7a80,6);
            if(on)u.rect(tx+12,ty+40,tw-24,2,1,TEAL);
             u.text(TABS[i], tx + tw / 2, ty + 28, side ? 15 : 19, on ? TEAL : CREAM, .5f, 0); if (m.pressed(TABS[i], tx, ty, tw, 42)) tab = i; tx += tw + gap; }
        if (!side && m.button("Guide", x + w - 40 - tw, ty, tw, 42, true)) { m.guide(null); return false; }
        if (!side) {
            if (tab < CONTROLS) u.rect(x+w/2,y+144,1,h-247,0,0x506b898b);
            u.rect(x+42,y+h-85,w-84,1,0,0x7087a7a4);
        }
        switch (tab) { case GRAPHICS -> graphics(x + 50, y + 148, w - 100); case SKY -> sky(x + 40, y + 140, w - 80); case GAME -> game(x + 50, y + 148, w - 100); case CREDITS -> credits(x + 50, y + 148, w - 100); default -> controls(x + 50, y + 150, w - 100); }
        Game g = m.game(); if (!side && tab < CONTROLS) u.text(String.format(Locale.ROOT, "%d x %d      /      %.0f FPS      /      GPU %.1f ms      /      Render scale %.0f%%", g.R.width(), g.R.height(), g.hud.fps(), g.R.gpuMs, g.R.scaleNow * 100), x + 50, y + h - 40, 18, DIM, 0, 0);
        return m.button("Done", x + w - 250, y + h - 70, 210, 48, true);
    }

    private void graphics(float x, float y, float w) {
        Game g = m.game(); Quality q = q(); float cw = (w - 50) / 2, a = x, b = x + cw + 50, st = 47, r = y; Ui u = m.ui(); u.text("Performance", a, r, 20, GOLD, 0, 1); u.text("Display", b, r, 20, GOLD, 0, 1); r += 14; float R = r;
        int p = m.choice("Quality", Quality.PRESETS, q.preset, a, r, cw); if (p != q.preset) { int v = q.viewChunks, z = q.horizon; q.preset(p); if (q.viewChunks != v || q.horizon != z) rebuild(); } r += st;
        int t = m.choice("Ray tracing", Quality.RT, q.rtPreset, a, r, cw); if (t != q.rtPreset) { q.rt(t); g.R.cut(); } r += st;
        int z = m.choice("View distance", new String[]{"4 km", "8 km", "12 km", "16 km"}, Math.max(0, Math.min(3, q.horizon - 1)), a, r, cw); if (z != q.horizon - 1) { q.horizon = z + 1; rebuild(); } r += st;
        int[] f = {60, 90, 120, 165}; int fi = 1; for (int i = 0; i < 4; i++) if (f[i] == q.targetFps) fi = i; q.targetFps = f[m.choice("Hold frame rate", new String[]{"60", "90", "120", "165"}, fi, a, r, cw)]; r += st;
        q.dynamic = m.toggle("Adapt resolution", q.dynamic, a, r, cw); r += st; int[] sc = {58, 67, 77, 87, 100}; int si = 4; for (int i = 0; i < 5; i++) if (sc[i] == q.renderScale) si = i; q.renderScale = sc[m.choice("Render scale", new String[]{"58%", "67%", "77%", "87%", "100%"}, si, a, r, cw)]; r += st;
        q.grassDistance = m.slider("Grass reaches", q.grassDistance, 30, 175, "%.0f m", a, r, cw); r += st; q.grassDensity = m.slider("Grass thickness", q.grassDensity, .2f, 1, "%.2f", a, r, cw); r += st; q.shadowDistance = m.slider("Shadows reach", q.shadowDistance, 80, 520, "%.0f m", a, r, cw); r += st;
        int px = m.choice("Block textures", new String[]{"Auto (" + (q.preset == 0 ? 512 : 1024) + ")", "256", "512", "1024"}, Math.clamp(q.blockTextures, 0, 3), a, r, cw); if (px != q.blockTextures) { q.blockTextures = px; Textures.resize(g.R); } r += st;
        String auto = "Auto (" + (1 << (q.presetMaterialTier() - 1)) + "K)";
        q.materialQuality = m.choice("Model materials", new String[]{auto, "1K", "2K", "4K"},
            Math.clamp(q.materialQuality, 0, 3), a, r, cw);
        r = R; boolean fs = m.toggle("Full screen", q.fullscreen, b, r, cw); if (fs != q.fullscreen) { q.fullscreen = fs; g.win.fullscreen(fs); } r += st; boolean vs = m.toggle("Vertical sync", q.vsync, b, r, cw); if (vs != q.vsync) { q.vsync = vs; g.win.vsync(vs); } r += st;
        q.fov = m.slider("Field of view", q.fov, 50, 95, "%.0f", b, r, cw); r += st; q.sharpen = m.slider("Sharpness", q.sharpen, 0, 1, "%.2f", b, r, cw); r += st; q.outlines = m.toggle("Drawn outlines", q.outlines, b, r, cw); r += st; q.ao = m.toggle("Contact shadows", q.ao, b, r, cw); r += st; q.bloom = m.toggle("Glow", q.bloom, b, r, cw); r += st; q.shafts = m.toggle("Sun rays", q.shafts, b, r, cw); r += st;
        q.brightness = m.slider("Brightness", q.brightness, .7f, 1.5f, "%.2f", b, r, cw); r += st; q.saturation = m.slider("Colour", q.saturation, .4f, 1.6f, "%.2f", b, r, cw); r += st;
        q.glassDetail = m.choice("Glass and ice", new String[]{"Auto", "Plain", "Refracting", "Coloured"}, Math.clamp(q.glassDetail, 0, 3), b, r, cw); r += st; q.glassMirror = m.choice("Glass reflections", new String[]{"Auto", "Sky", "Screen", "Ray traced"}, Math.clamp(q.glassMirror, 0, 3), b, r, cw);
    }
    private void rebuild() { Game g = m.game(); if (g.world != null) { g.R.newScene(); g.world.remeshAll(); } }

    private void sky(float x, float y, float w) {
        Quality q = q(); Ui u = m.ui(); float bw = (w - 4 * 8) / 5, st = 43, r = y; for (int i = 0; i < AIRS.length; i++) { float[] v = AIR[i]; boolean on = same(q, v); if (m.button(AIRS[i], x + i * (bw + 8), r, bw, 38, !on)) { q.air(); q.haze = v[0]; q.mist = v[1]; q.rays = v[2]; q.cloudAmount = v[3]; q.cloudHeight = v[4]; q.sunlight = v[5]; q.skylight = v[6]; q.glow = v[7]; q.brightness = v[8]; q.saturation = v[9]; } } r += 52;
        q.haze = m.slider("Distance haze", q.haze, 0, 3, "%.2f", x, r, w); r += st; q.mist = m.slider("Valley mist", q.mist, 0, 3, "%.2f", x, r, w); r += st; q.rays = m.slider("Sun rays", q.rays, 0, 2.5f, "%.2f", x, r, w); r += st; q.clouds = m.toggle("Clouds", q.clouds, x, r, w); r += st; q.cloudAmount = m.slider("Cloud amount", q.cloudAmount, 0, 2, "%.2f", x, r, w); r += st;
        q.cloudHeight = m.slider("Cloud height", q.cloudHeight, .5f, 2, "%.2f", x, r, w); r += st; q.cloudShade = m.toggle("Cloud shadows", q.cloudShade, x, r, w); r += st; q.sunlight = m.slider("Sunlight", q.sunlight, .4f, 1.6f, "%.2f", x, r, w); r += st; q.skylight = m.slider("Light in the shade", q.skylight, .4f, 2.2f, "%.2f", x, r, w); r += st;
        q.glow = m.slider("Glow", q.glow, 0, 2.5f, "%.2f", x, r, w); r += st; q.brightness = m.slider("Brightness", q.brightness, .7f, 1.5f, "%.2f", x, r, w); r += st; q.saturation = m.slider("Colour", q.saturation, .4f, 1.6f, "%.2f", x, r, w); r += st;
        if (m.game().state != Game.PLAY) u.text("Open this page inside a world to see every change at once.", x, y + 612, 15, DIM, 0, 0);
    }
    private static boolean same(Quality q, float[] v) { return near(q.haze, v[0]) && near(q.mist, v[1]) && near(q.rays, v[2]) && near(q.cloudAmount, v[3]) && near(q.cloudHeight, v[4]) && near(q.sunlight, v[5]) && near(q.skylight, v[6]) && near(q.glow, v[7]) && near(q.brightness, v[8]) && near(q.saturation, v[9]) && q.clouds && q.cloudShade; }
    private static boolean near(float a, float b) { return Math.abs(a - b) < .005f; }

    private void game(float x, float y, float w) {
        Game g = m.game(); Options o = g.opt; float cw = (w - 50) / 2, a = x, b = x + cw + 50, st = 47, r = y; Ui u = m.ui(); u.text("Gameplay", a, r, 20, GOLD, 0, 1); u.text("Sound and screen", b, r, 20, GOLD, 0, 1); r += 14; float R = r;
        o.sensitivity = m.slider("Mouse speed", o.sensitivity, .2f, 3, "%.2f", a, r, cw); r += st; o.invertY = m.toggle("Invert mouse", o.invertY, a, r, cw); r += st; o.difficulty = m.choice("Enemies", Options.DIFFICULTY, o.difficulty, a, r, cw); r += st; o.autoJump = m.toggle("Hop up blocks", o.autoJump, a, r, cw); r += st; o.levelUps = m.toggle("Open level-ups", o.levelUps, a, r, cw); r += st;
        o.dismember = m.toggle("Severed limbs", o.dismember, a, r, cw); r += st; int k = m.choice("Look of the land", new String[]{"Blocks", "Smooth"}, o.blocks ? 0 : 1, a, r, cw); if ((k == 0) != o.blocks) { o.blocks = k == 0; g.look(); } r += st; o.refill = m.toggle("Fill the empty hand", o.refill, a, r, cw); r += st; o.rightTool = m.toggle("Pick the right tool", o.rightTool, a, r, cw); r += st; o.words = m.toggle("Write what people say", o.words, a, r, cw); r += st; o.remarks = m.toggle("My hero talks", o.remarks, a, r, cw); r = R; o.master = m.slider("Volume", o.master, 0, 1, "%.2f", b, r, cw); r += st; o.effects = m.slider("Effects", o.effects, 0, 1, "%.2f", b, r, cw); r += st; o.music = m.slider("Music", o.music, 0, 1, "%.2f", b, r, cw); r += st; o.voices = m.slider("Voices", o.voices, 0, 1, "%.2f", b, r, cw); r += st;
        o.names = m.toggle("Name what I see", o.names, b, r, cw); r += st; o.shake = m.toggle("Camera shake", o.shake, b, r, cw); r += st; o.showFps = m.toggle("Show frame rate", o.showFps, b, r, cw); r += st; m.interfaceSize("Interface size", b, r, cw); r += st; o.quiet = m.toggle("Quiet screen in peace", o.quiet, b, r, cw); r += st; o.nearby = m.toggle("Craft from chests nearby", o.nearby, b, r, cw);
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
