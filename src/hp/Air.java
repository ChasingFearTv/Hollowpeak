package hp;

import engine.gfx.*;
import java.util.*;

/** What drifts through the air around the hero: seeds and butterflies by day, petals under blossom trees, fireflies at night, snow in the cold and showers under a heavy sky. Only with the painted effects that are there. */
final class Air {
    private final Game g; private final Random r = new Random(11); private double due, ring; private int bio; Air(Game g) { this.g = g; }
    /** How hard it rains, 0 to 1. */ double rain;
    void update(double dt, double cave) {
        Camera c = g.cam; Fx f = g.fx; if (g.R.sky.underwater) { rain = 0; if (f.has("Bubbles")) many(dt * 5, () -> { double[] p = at(6, .5); if (g.space.medium(p[0], p[1], p[2]) == 1) f.add(f.or("Bubbles", Fx.STAR), p[0], p[1], p[2], r.nextGaussian() * .1, .7, r.nextGaussian() * .1, .05, 1.6, 0xb0e0f4ff, .6, 0, 0); }); return; } if (cave > .4) { rain = 0; return; } double t = g.time - Math.floor(g.time); boolean night = t < .23 || t > .79; if ((due -= dt) <= 0) { due = 1; bio = g.world.biome(c.x, c.z); }
        boolean cold = bio == 7 || bio == 9 || c.y > 330, dry = bio == 4 || bio == 5 || bio == 17; double heavy = Math.max(0, Math.min(1, (g.R.sky.cloudCover - .70) / .12)); rain = cold || dry ? 0 : heavy;
        if (cold) { if (f.has("Snowflake")) many(dt * (20 + 70 * heavy), () -> drop("Snowflake", 13, 9, -1.1, .05 + r.nextDouble() * .05, 6, 0xd8ffffff, .3)); return; }
        if (rain > .02 && f.has("Raindrop")) { many(dt * 260 * rain, () -> { double[] p = at(11, 8); if (open(p)) { f.upright("Raindrop", p[0], p[1], p[2], .30, .55, 0x90c8dcec, .3); f.push(g.R.sky.wind * .8, -15, .4); } }); }
        if (rain > .02 && f.has("Rain Ring")) many(dt * 40 * rain, () -> { double[] p = at(8, 0); int x = (int) Math.floor(p[0]), z = (int) Math.floor(p[2]); float l = g.world.level(x, z); if (l > 0 && Math.abs(l - c.y) < 14) f.floor("Rain Ring", p[0], l + .03, p[2], .22, r.nextDouble() * 6, .5, 0x90ffffff, .3); });
        if (rain > .3) return;
        if (night) { if (!dry && f.has("Firefly")) many(dt * 5, () -> drop("Firefly", 14, 1.4, .05, .05, 4.5, 0xffd8f070, 6)); return; }
        if (bio == 3 || bio == 19) { if (f.has("Petals")) many(dt * 9, () -> drop("Petals", 13, 5, -.55, .07, 7, 0xffffffff, .2)); }
        if ((bio == 1 || bio == 2 || bio == 6 || bio == 8 || bio == 16) && f.has("Sun Ray")) many(dt * .5, () -> { double[] p = at(16, 0); if (g.space.medium(p[0], p[1] + 1, p[2]) == 0) f.between("Sun Ray", new double[]{p[0] + 1.2, p[1] - .5, p[2]}, new double[]{p[0] - 1.2, p[1] + 7, p[2] + .6}, .32, 6, 0x30fff0c8, 1); });
        if (!dry && f.has("Pollen")) many(dt * 3, () -> drop("Pollen", 13, 3, .03, .05, 7, 0xc0ffffff, .5));
        if (!dry && f.has("Butterfly")) many(dt * .5, () -> { double[] p = at(12, 1.2); if (open(p)) { f.add(f.or("Butterfly", Fx.LEAF), p[0], p[1], p[2], r.nextGaussian() * .7, .12, r.nextGaussian() * .7, .11, 7, 0xffffffff, .2, 0, 0); f.flutter(); } });
    }
    private void many(double n, Runnable a) { int k = (int) n + (r.nextDouble() < n - Math.floor(n) ? 1 : 0); for (int i = 0; i < k; i++) a.run(); }
    private double[] at(double wide, double high) { double a = r.nextDouble() * 6.283, d = 1.5 + Math.sqrt(r.nextDouble()) * wide; Camera c = g.cam; return new double[]{c.x + Math.sin(a) * d, c.y - 1 + r.nextDouble() * high, c.z + Math.cos(a) * d}; }
    /** Nothing falls through a roof: the way straight up has to be free. */
    private boolean open(double[] p) { for (int i = 0; i < 9; i++) if (g.space.medium(p[0], p[1] + i * 1.5, p[2]) != 0) return false; return true; }
    private void drop(String name, double wide, double high, double fall, double size, double life, int c, double glow) { double[] p = at(wide, high); if (open(p)) g.fx.add(g.fx.or(name, Fx.STAR), p[0], p[1], p[2], g.fx.windX * .4 + r.nextGaussian() * .3, fall, g.fx.windZ * .4 + r.nextGaussian() * .3, size, life, c, glow, 0, 0); }
}
