package engine.gfx;

/** Sun, moon, sky light, haze, mist and clouds for a time of day (0 midnight, .25 sunrise, .5 noon, .75 sunset). A game may overwrite any field after set(). */
public final class Sky {
    public double time = .4, clock; public final float[] sun = {0, 1, 0}, sunReal = {0, 1, 0}, sunCol = new float[3], amb = new float[3], gnd = new float[3], /** Night sky above and at the horizon. */ zen = new float[3], hor = new float[3], /** Sunlight outside the air. */ glow = new float[3]; public float day, stars;
    public float cave, shaft = 1, cloudCover = .5f, cloudBase = 430, cloudTop = 930, cirrus = .5f, seaLevel, wind = 1; public double windDir = .7; public boolean underwater;
    /** Haze per metre at sea level, valley mist per metre, how high mist stands, and thin haze near the ground that makes sun rays visible. */ public float haze = 3.4e-5f, mist = .003f, mistHeight = 7, rays = 4e-4f;
    /** Up to 8 clouds of spray: position, radius; and their density. */ public final float[] spray = new float[32], sprayDensity = new float[8]; public int sprays;
    private static final double STRENGTH = 8.4; private static final float[] MOON = {.42f, .60f, 1.02f}, NZ = {.011f, .024f, .080f}, NH = {.046f, .086f, .185f}, NA = {.115f, .170f, .325f}; private double last = -9;
    private final double[] sc = new double[3], sk = new double[3];
    /** Eyes adapt: dusk and dawn are shown brighter than a camera with fixed settings would. */
    private static double adapt(double e) { double q = (e + .02) / .13; return 1 + 1.9 * Math.exp(-q * q); }
    public void set(double t) {
        time = t - Math.floor(t); double a = (time - .25) * Math.PI * 2, el = Math.sin(a), c = Math.cos(a), x = c * .88, y = el, z = .47 * (Math.abs(el) * .55 + .45), L = Math.sqrt(x * x + y * y + z * z), e = y / L; sunReal[0] = (float) (x / L); sunReal[1] = (float) e; sunReal[2] = (float) (z / L);
        double k = STRENGTH * adapt(e); if (Math.abs(e - last) > 2e-4) { last = e; double[] tr = Air.through(.2, Math.max(e, .004), 24), s = Air.sky(Math.max(-.3, e)); for (int i = 0; i < 3; i++) { sc[i] = tr[i]; sk[i] = s[i]; } }
        double night = Math.max(0, Math.min(1, (.06 - e) / .22)); night = night * night * (3 - 2 * night); boolean moon = e < -.05; double fade = moon ? Math.min(1, (-.05 - e) / .10) : Math.min(1, Math.max(0, (e + .05) / .07));
        double g = (sc[0] + sc[1] + sc[2]) / 3, sg = sk[0] * .3 + sk[1] * .5 + sk[2] * .2;
        for (int i = 0; i < 3; i++) { glow[i] = (float) k; double s = (sc[i] * .90 + g * .10) * k / Math.PI; sunCol[i] = (float) ((moon ? MOON[i] : s) * fade); sun[i] = moon ? -sunReal[i] : sunReal[i]; zen[i] = (float) (NZ[i] * night); hor[i] = (float) (NH[i] * night); amb[i] = (float) ((sk[i] * .72 + sg * .28) * k * 1.42 + NA[i] * night + .012); }
        for (int i = 0; i < 3; i++) gnd[i] = (float) (amb[i] * .30 + sunCol[i] * Math.max(0, sun[1]) * new double[]{.15, .145, .10}[i]);
        double my = Math.max(sun[1], .07), m = Math.sqrt(sun[0] * sun[0] + my * my + sun[2] * sun[2]); sun[0] /= m; sun[1] = (float) (my / m); sun[2] /= m; day = (float) Math.max(0, Math.min(1, (e + .12) / .4)); stars = (float) Math.max(0, Math.min(1, (-e + .02) / .16));
    }
}
