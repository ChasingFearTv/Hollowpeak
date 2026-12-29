package hp;

import static engine.anim.Sculpt.*;
import static hp.Blocks.*;

import engine.anim.Shape;
import engine.gfx.Fx;

/** A small sailing boat: rowed near the shore, fast under sail on the open sea. */
public final class Boat {
    public double x, y, z, yaw, speed, sail, lean, bob; private double wake;
    Boat(double x, double z, double yaw) { this.x = x; this.z = z; this.yaw = yaw; }
    /** The hull with bench, mast and rudder. The origin lies on the waterline, the bow points to +z. */
    static void hull(Shape s) {
        int n = 14; double[][] p = new double[n + 1][]; for (int i = 0; i <= n; i++) { double t = i / (double) n, z = -1.75 + 3.75 * t, w = .74 * Math.pow(Math.sin(Math.PI * Math.min(1, .16 + t * .84)), .62), up = .44 + .55 * Math.pow(Math.max(0, t - .45) / .55, 2.2) + .16 * Math.pow(Math.max(0, .3 - t) / .3, 2), keel = -.34 + .5 * Math.pow(Math.max(0, t - .7) / .3, 2.4); if (i == n) w = .03; p[i] = new double[]{z, w, up, keel}; }
        for (int i = 0; i < n; i++) for (int side = -1; side <= 1; side += 2) { double[] a = p[i], b = p[i + 1]; double[] wd = {.0, .55, .90, 1}, ht = {0, .20, .58, 1}; for (int k = 0; k < 3; k++) { s.paint(WOOD, k == 2 ? 0x2f7484 : i % 2 == 0 ? 0x9a6d42 : 0x8c6139); double[] u = at(a, side, wd[k], ht[k]), v = at(b, side, wd[k], ht[k]), c = at(b, side, wd[k + 1], ht[k + 1]), d = at(a, side, wd[k + 1], ht[k + 1]); s.face(u, v, c, d); s.paint(WOOD, 0x7c5633); s.face(d, c, v, u); }
            double[] u = at(a, side, 1, 1), v = at(b, side, 1, 1); s.paint(WOOD, 0xd8b070).bar(5, u[0], u[1], u[2], .035, v[0], v[1], v[2], .035); }
        double[] st = p[0]; s.paint(WOOD, 0x8c6139); double[] a = at(st, -1, 1, 1), b = at(st, 1, 1, 1), c = at(st, 1, .55, .2), d = at(st, -1, .55, .2); s.face(a, b, c, d); s.face(d, c, b, a);
        s.paint(WOOD, 0xa47a4c).box(0, -.06, .05, .52, .03, 1.35).paint(WOOD, 0xb98a56).box(0, .24, -.85, .60, .03, .16).box(0, .24, .85, .52, .03, .14).paint(WOOD, 0x6e4c2e).bar(8, 0, -.05, .45, .055, 0, 3.35, .40, .030).paint(WOOD, 0x8a6240).bar(6, 0, .80, .40, .030, 0, .86, -1.45, .022).box(0, .1, -1.86, .02, .42, .12).bar(5, 0, .52, -1.86, .02, 0, .62, -1.25, .016).paint(METAL, 0xe0b04a).box(0, 3.38, .40, .04, .04, .04);
        s.paint(LEATHER, 0xc8b48a).bar(4, 0, 3.25, .40, .008, 0, .95, 1.9, .008).bar(4, 0, 3.25, .40, .008, .62, .46, -.2, .008).bar(4, 0, 3.25, .40, .008, -.62, .46, -.2, .008);
    }
    private static double[] at(double[] p, int side, double w, double h) { return new double[]{side * p[1] * w, p[3] + (p[2] - p[3]) * h, p[0]}; }
    /** The sail: a wide cloth between mast and boom, blown out to one side. */
    static void sail(Shape s) {
        int n = 7, m = 8; double[][][] g = new double[n + 1][m + 1][]; for (int i = 0; i <= n; i++) for (int j = 0; j <= m; j++) { double u = i / (double) n, v = j / (double) m, belly = .42 * Math.sin(Math.PI * Math.min(1, u * 1.05)) * Math.sin(Math.PI * (.12 + .84 * v)), len = 1.78 * (1 - Math.pow(v, 1.25)) + .10; g[i][j] = new double[]{belly, .92 + 2.30 * v, .36 - len * u}; }
        for (int i = 0; i < n; i++) for (int j = 0; j < m; j++) { double u = (i + .5) / n, v = (j + .5) / m, r = Math.hypot((u - .42) * 1.5, (v - .30) * 2.0); int c = r < .24 ? 0xf2c14e : r < .33 ? 0x2f7484 : j % 4 == 3 ? 0xd8ccb0 : 0xf4ead2; s.paint(CLOTH, c); double[] a = g[i][j], b = g[i + 1][j], d = g[i + 1][j + 1], e = g[i][j + 1]; s.face(a, b, d, e); s.face(e, d, b, a); }
    }
    /** Height of the water at a place, or 0 when there is none that carries a boat. */
    public static double water(Game g, double x, double z) { int X = (int) Math.floor(x), Z = (int) Math.floor(z); double l = g.world.level(X, Z); return l > 0 && g.world.id(X, (int) Math.floor(l - .3), Z) == WATER ? l : 0; }
    void update(Game g, double dt, double turn, double thrust, boolean full, boolean manned) {
        double lv = water(g, x, z), fx = Math.sin(yaw), fz = Math.cos(yaw); if (lv <= 0) { speed *= Math.exp(-dt * 6); lv = g.world.floor(x, y + 1.2, z) + .30; } sail += ((manned && full && thrust > 0 ? 1 : 0) - sail) * Math.min(1, dt * 1.6);
        double want = thrust > 0 ? (4.6 + sail * 11.5) * (manned ? 1 + g.player.perks.of(Perk.Bonus.BOAT_SPEED) : 1) : thrust < 0 ? -2.4 : 0; speed += (want - speed) * Math.min(1, dt * (thrust == 0 ? .55 : speed < want ? .75 : 1.3)); yaw = Actor.wrap(yaw + turn * dt * (1.35 - .6 * sail) * Math.min(1, .3 + Math.abs(speed) / 3)); lean += (turn * Math.min(1, speed / 9) * .20 + sail * .07 - lean) * Math.min(1, dt * 2.5);
        double nx = x + fx * speed * dt, nz = z + fz * speed * dt, dir = speed < 0 ? -1 : 1; double ahead = water(g, nx + fx * 1.7 * dir, nz + fz * 1.7 * dir); boolean hit = ahead <= 0 || Math.abs(ahead - lv) > .7 || g.world.solidAt(nx + fx * 1.8 * dir, lv + .35, nz + fz * 1.8 * dir); if (hit) { if (Math.abs(speed) > 5) g.sound.at("break", x, y, z, .6, .6); speed = -speed * .12; } else { x = nx; z = nz; }
        bob += dt; double wave = .05 * Math.sin(bob * 1.7) + .03 * Math.sin(bob * 2.9 + 1); y += (lv + wave - y) * Math.min(1, dt * 6); wake -= dt * Math.abs(speed); if (wake < 0 && Math.abs(speed) > 1.5) { wake = .55; for (int s = -1; s <= 1; s += 2) g.fx.add(g.fx.or("Foam", Fx.PUFF), x + fx * 1.4 + fz * s * .4, lv + .06, z + fz * 1.4 - fx * s * .4, fz * s * 1.1 + fx * speed * .3, .5, -fx * s * 1.1 + fz * speed * .3, .16 + Math.abs(speed) * .016, .9, 0xb0f0faff, 0, 2, .8); }
    }
    double pitch() { return .03 * Math.sin(bob * 1.3 + .7) - Math.min(.06, speed * .004); }
}
