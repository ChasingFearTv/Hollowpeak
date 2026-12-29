package hp;
import engine.anim.*;

/** The ball of a flail on its chain: it hangs, lags behind, whirls round and swings out, wherever the hand goes. */
final class Flail {
    /** Length of chain and distance from the ring of the ball to its middle, in metres. */ static final double CHAIN = .34, BALL = .145;
    private final double[] p = new double[3], v = new double[3], a = new double[3]; private boolean on;
    /** at: end of the grip; k: how large everything is; down: which way things fall. */
    void step(double[] at, double k, double dt, double[] down) {
        double L = (CHAIN + BALL) * k; if (!on || d(at, a) > 3 * k) { on = true; for (int i = 0; i < 3; i++) { p[i] = at[i] + down[i] * L; v[i] = 0; } } System.arraycopy(at, 0, a, 0, 3); if (dt <= 0) return; int n = Math.max(1, (int) Math.ceil(dt / .006)); double h = dt / n, drag = Math.exp(-h * 1.5);
        for (int s = 0; s < n; s++) { double[] q = p.clone(); for (int i = 0; i < 3; i++) { v[i] = v[i] * drag + down[i] * 13 * k * h; p[i] += v[i] * h; } double l = d(p, at); if (l > L) for (int i = 0; i < 3; i++) p[i] = at[i] + (p[i] - at[i]) * L / l; else if (l < L * .45 && l > 1e-6) for (int i = 0; i < 3; i++) p[i] = at[i] + (p[i] - at[i]) * L * .45 / l; for (int i = 0; i < 3; i++) v[i] = Math.max(-26 * k, Math.min(26 * k, (p[i] - q[i]) / h)); }
    }
    private static double d(double[] a, double[] b) { return Math.sqrt((a[0] - b[0]) * (a[0] - b[0]) + (a[1] - b[1]) * (a[1] - b[1]) + (a[2] - b[2]) * (a[2] - b[2])); }
    double[] ball() { return p; }
    /** Draws ball and chain; o is taken off every place. */
    void draw(Gear g, Gear.Look ball, Gear.Look link, double[] o, double k, float hurt, float gone, float glow) {
        if (!on) return; double[] e = new double[3], u = new double[3]; double l = d(p, a); if (l < 1e-6) return; for (int i = 0; i < 3; i++) { u[i] = (a[i] - p[i]) / l; e[i] = p[i] + u[i] * BALL * k; } double[] q = Q.between(0, 0, 1, u[0], u[1], u[2]); g.hold(ball, p[0] - o[0], p[1] - o[1], p[2] - o[2], q, k, hurt, gone, glow);
        int n = 9; double c = d(e, a), slack = Math.max(0, CHAIN * k - c) * .5; for (int i = 0; i < n; i++) { double t = (i + .5) / n, s = Math.sin(Math.PI * t) * slack; g.hold(link, e[0] + (a[0] - e[0]) * t - o[0], e[1] + (a[1] - e[1]) * t - s - o[1], e[2] + (a[2] - e[2]) * t - o[2], Q.mul(q, Q.axis(0, 0, 1, i % 2 * Math.PI / 2)), k, hurt, gone, glow); }
    }
}
