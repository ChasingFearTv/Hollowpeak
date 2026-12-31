package engine.gfx;
import java.io.*; import java.lang.reflect.Field; import java.nio.file.*; import java.util.*;

/** Every graphics option. Presets fill it in; single options can still be changed afterwards and are saved to a text file. */
public final class Quality {
    public static final String[] PRESETS = {"Low", "Medium", "High", "Ultra"}, RT = {"Off", "Low", "Medium", "High", "Ultra"};
    public int preset = 2, rtPreset = 2;
    public int viewChunks, shadowSize, cloudSteps, farTiles, /** Radius of the coarsest ring in tiles of 4096 m. */ horizon; public float shadowDistance, grassDistance, foliageDistance, grassDensity; public boolean ao, shafts, bloom, outlines;
    public boolean rtLight, rtShadows, rtReflections; public int rtRays, rtSteps, rtFilter; public float rtRange, rtBounce;
    /** Render size as a share of the window (percent). With dynamic on it is the upper limit and drops to hold targetFps. */
    public int renderScale = 100, targetFps = 90; public boolean dynamic = true, vsync = false, fullscreen = true; public float sharpen = .5f, saturation = 1.1f, brightness = 1f, fov = 68;
    /** Air and light, as multiples of the normal look: distance haze, valley mist, sun rays, cloud amount and height, sun, light in the shade, glow around bright things. */ public float haze = 1, mist = 1, rays = 1, cloudAmount = 1, cloudHeight = 1, sunlight = 1, skylight = 1, glow = 1; public boolean clouds = true, cloudShade = true;
    /** Back to the normal look of air and light. */ public void air() { haze = mist = rays = cloudAmount = cloudHeight = sunlight = skylight = glow = brightness = 1; saturation = 1.1f; clouds = cloudShade = true; }
    /** What draws from the next start on: 0 whatever works best, 1 Vulkan, 2 OpenGL. See hp.Backend. */ public int renderer;
    /** Most frames in a second, 0 for as many as there can be. */ public int frameCap;
    /** Size of the window when it does not fill the screen; 0 for whatever it was dragged to. */ public int windowWidth, windowHeight;
    /** Without: the sun shines through everything, and nothing is drawn for its shadows. */ public boolean sunShadows = true;
    /** How sharp ground and walls stay at a flat angle: 0 as each picture needs it, then 1, 2, 4, 8 and 16 samples. */ public int filtering;
    /** 0 plain, 1 with light on the bed and what is on the screen mirrored, 2 also what is not on the screen. */ public int water = 2;
    public Quality() { preset(2); rt(2); }
    public void preset(int p) {
        preset = p; viewChunks = new int[]{7, 10, 12, 16}[p]; farTiles = new int[]{3, 4, 5, 5}[p]; horizon = new int[]{1, 2, 3, 4}[p]; shadowSize = new int[]{1024, 2048, 2048, 3072}[p]; shadowDistance = new float[]{120, 220, 420, 520}[p]; grassDistance = new float[]{48, 80, 125, 175}[p]; grassDensity = new float[]{.45f, .7f, 1, 1}[p]; foliageDistance = new float[]{.6f, .8f, 1, 1.5f}[p];
        cloudSteps = new int[]{20, 32, 48, 72}[p]; ao = p > 0; shafts = true; bloom = true; outlines = true;
    }
    /** Zero follows the preset, 1..3 select a specific material resolution. */
    public int materialQuality;
    public int presetMaterialTier() { return Math.clamp(preset, 1, 3); }
    public int materialSize() {
        int tier = materialQuality >= 1 && materialQuality <= 3 ? materialQuality : presetMaterialTier();
        return 512 << tier;
    }
    /** Pixels along one block: 0 follows the preset, then 256, 512 and 1024. */
    public int blockTextures;
    public int blockSize() { return blockTextures >= 1 && blockTextures <= 3 ? 128 << blockTextures : preset == 0 ? 512 : 1024; }
    /** Glass, crystal and ice: 0 follows the preset; 1 plain, 2 bends and blurs what is behind, 3 also colours the sunlight that falls through. */ public int glassDetail;
    /** What glass mirrors: 0 follows the preset; 1 the sky, 2 what is on the screen, 3 also what is not, by ray tracing. */ public int glassMirror;
    public int glassLevel() { return glassDetail >= 1 && glassDetail <= 3 ? glassDetail : Math.clamp(preset + 1, 1, 3); }
    public int mirrorLevel() { return glassMirror >= 1 && glassMirror <= 3 ? glassMirror : Math.clamp(preset + 1, 1, 3); }
    public void rt(int p) {
        rtPreset = p; rtLight = p > 0; rtShadows = p > 1; rtReflections = p > 1; rtRays = new int[]{0, 1, 1, 2, 4}[p]; rtSteps = new int[]{0, 40, 56, 72, 110}[p]; rtFilter = new int[]{0, 3, 3, 4, 4}[p]; rtRange = new float[]{0, 60, 85, 105, 120}[p]; rtBounce = 1.1f;
    }
    public void save(Path f) { try { Files.createDirectories(f.toAbsolutePath().getParent()); ArrayList<String> l = new ArrayList<>(); for (Field x : getClass().getFields()) if (!java.lang.reflect.Modifier.isStatic(x.getModifiers())) l.add(x.getName() + "=" + x.get(this)); Files.write(f, l); } catch (Exception e) { engine.core.Log.error("could not save settings", e); } }
    public void load(Path f) { if (!Files.exists(f)) return; try { for (String l : Files.readAllLines(f)) { int e = l.indexOf('='); if (e < 0) continue; try { Field x = getClass().getField(l.substring(0, e)); String v = l.substring(e + 1).trim(); if (x.getType() == int.class) x.setInt(this, Integer.parseInt(v)); else if (x.getType() == float.class) x.setFloat(this, Float.parseFloat(v)); else x.setBoolean(this, Boolean.parseBoolean(v)); } catch (NoSuchFieldException | NumberFormatException ignored) { } } } catch (Exception e) { engine.core.Log.error("could not read settings", e); } }
}
