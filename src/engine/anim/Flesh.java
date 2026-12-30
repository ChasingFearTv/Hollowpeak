package engine.anim;

/**
 * Lets the soft parts of a body move with their own weight. Every flesh bone (see Rig.flesh) carries a little mass on a damped spring:
 * it lags behind when the body starts, swings past when it stops, sinks towards the ground when the body lies down and shakes when it is
 * struck. Muscles also swell when the joint they pull is bent. Call after the pose is solved, for living and limp bodies alike.
 */
public final class Flesh {
    private final int[] ids; private final double[][] off, vel, last, speed; private final double[] bend; private boolean fresh = true;
    /** Per flesh bone, in the order of ids(): how heavy (1 as usual) and how firmly held by clothing (0 free, 1 not moving at all). */
    public final double[] heft, held;
    /** From 0 (all soft) to 1 (hard as wood): muscle is firmer than fat. */ public double firm = .4;

    public Flesh(Rig r) {
        int n = 0; for (Rig.Bone b : r.bones) if (b.flesh) n++;
        ids = new int[n]; off = new double[n][3]; vel = new double[n][3]; last = new double[n][3]; speed = new double[n][3]; bend = new double[n]; heft = new double[n]; held = new double[n];
        n = 0; for (Rig.Bone b : r.bones) if (b.flesh) { heft[n] = 1; ids[n++] = b.id; }
    }
    public boolean any() { return ids.length > 0; }
    public int[] ids() { return ids; }
    public void reset() { fresh = again = true; }
    private Object core; private Solver coreOf; private Rig rig; private boolean again; private double farthest = -1; private final double[] blow = new double[3]; private double[] weight, out;
    private boolean moved(Pose p, double s, double dt) {
        Solver o = Solver.core; Object r = o == null ? null : o.of(p.rig); if (r == null) { farthest = -1; return false; } int n = ids.length; if (coreOf != o || rig != p.rig) { rig = p.rig; core = o.flesh(r); coreOf = o; weight = new double[n * 2]; out = new double[n * 4]; } if (core == null) return false;
        for (int i = 0; i < n; i++) { weight[i * 2] = heft[i]; weight[i * 2 + 1] = held[i]; out[i * 4 + 3] = p.swell[ids[i]]; } double d = o.flesh(core, r, new double[]{s, dt, firm, again ? 1 : 0, blow[0], blow[1], blow[2]}, p.worldTurns(), p.worldPlaces(), p.widths(), p.shapes(), weight, out); if (d < 0) return false;
        farthest = d; again = false; blow[0] = blow[1] = blow[2] = 0; for (int i = 0; i < n; i++) { System.arraycopy(out, i * 4, p.sway[ids[i]], 0, 3); p.swell[ids[i]] = out[i * 4 + 3]; } return true;
    }
    /** How far the parts have moved from where they rest, for tests: the largest distance in metres. */
    public double most() { if (farthest >= 0) return farthest; double m = 0; for (double[] o : off) m = Math.max(m, Math.sqrt(o[0] * o[0] + o[1] * o[1] + o[2] * o[2])); return m; }

    /** A blow or a hard landing: everything soft is thrown that way. */
    public void knock(double x, double y, double z) { if (farthest >= 0) { blow[0] += x; blow[1] += y; blow[2] += z; return; } for (int i = 0; i < ids.length; i++) { double k = .6 + .4 * (i * 7 % 5) / 4; vel[i][0] += x * k; vel[i][1] += y * k; vel[i][2] += z * k; } }

    public void update(Pose p, double s, double dt) {
        if (ids.length == 0) return; dt = Math.min(dt, .05); if (dt < 1e-5) return; if (p.sway == null) { p.sway = new double[p.rig.size()][]; p.swell = new double[p.rig.size()]; java.util.Arrays.fill(p.swell, 1); for (int i : ids) p.sway[i] = new double[3]; }
        if (moved(p, s, dt)) return;
        double[] a = new double[3], f = new double[3];
        for (int i = 0; i < ids.length; i++) {
            Rig.Bone b = p.rig.get(ids[i]); p.anchor(b.id, s, a); double[] q = p.wq[b.parent], l = last[i], sp = speed[i], o = off[i], v = vel[i];
            double far = Math.abs(a[0] - l[0]) + Math.abs(a[1] - l[1]) + Math.abs(a[2] - l[2]);
            if (fresh || !(far < 1.2 * s + 20 * dt) || o[0] != o[0]) { for (int k = 0; k < 3; k++) { l[k] = a[k]; sp[k] = o[k] = v[k] = 0; } }
            /* what the body does to it: sudden changes of speed push the other way */
            for (int k = 0; k < 3; k++) { double now = (a[k] - l[k]) / dt, was = sp[k]; sp[k] += (now - was) * Math.min(1, dt * 38); f[k] = -(sp[k] - was) / dt * .32; l[k] = a[k]; } double push = Math.sqrt(f[0] * f[0] + f[1] * f[1] + f[2] * f[2]), soft = 1 / (1 + push / 26); for (int k = 0; k < 3; k++) f[k] *= soft; /* the harder the push, the less of it is passed on */
            double[] down = Q.rot(q, 0, -9.8, 0); double w = 2 * Math.PI * b.pitch * (1 + .45 * firm) / Math.sqrt(heft[i]), damp = (.20 + .22 * firm) * 2 * w, most = b.most * s * (.7 + .3 * heft[i]) * (1.15 - .55 * firm);
            double g = .55; f[0] += -down[0] * g; f[1] += (-9.8 - down[1]) * g; f[2] += -down[2] * g;
            int n = Math.max(1, (int) Math.ceil(dt * 140)); double h = dt / n;
            for (int t = 0; t < n; t++) { double len = Math.sqrt(o[0] * o[0] + o[1] * o[1] + o[2] * o[2]), hard = 1 + Math.max(0, len / most - .6) * 5; for (int k = 0; k < 3; k++) { /* solved backwards in time, so no stiffness can make it explode */ v[k] = (v[k] + (f[k] - w * w * hard * o[k]) * h) / (1 + damp * hard * h + w * w * hard * h * h); o[k] += v[k] * h; } }
            double len = Math.sqrt(o[0] * o[0] + o[1] * o[1] + o[2] * o[2]); if (len > most) for (int k = 0; k < 3; k++) { o[k] *= most / len; v[k] *= .5; }
            double k = 1 - held[i]; double[] out = p.sway[b.id]; out[0] = o[0] * k; out[1] = o[1] * k; out[2] = o[2] * k;
            if (b.flex >= 0) { double[] x = p.wq[p.rig.get(b.flex).parent], y = p.wq[b.flex]; double c = Math.abs(x[0] * y[0] + x[1] * y[1] + x[2] * y[2] + x[3] * y[3]), ang = 2 * Math.acos(Math.min(1, c)); bend[i] += (Math.min(1, ang / 2.2) - bend[i]) * Math.min(1, dt * 14); p.swell[b.id] = 1 + b.tense * bend[i] * (.5 + firm); }
        }
        fresh = false;
    }
}
