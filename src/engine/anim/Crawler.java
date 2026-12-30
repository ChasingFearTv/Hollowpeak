package engine.anim;

import static engine.anim.Motion.ss;

/** Spiders and insects of any proportion: skeleton, a gait for any number of legs, threats, bites and flinches. */
public final class Crawler {
    /** Pairs of legs; height of the back, length of the middle body, where the legs begin, how far the feet stand to the side, height of the knees above the back. */
    public int pairs = 4;
    public double high = .42, len = .40, width = .13, reach = .80, knee = .34, fan = .62, head = .22, belly = .52, bellyUp = .10, neck = 0;

    /** The skeleton for a model that brings its own measures, or the usual one. */
    public Rig rig(String name) { var m = Models.size(name); if (m == null || !m.containsKey("high")) return rig(); high = engine.core.Json.num(m.get("high"), high); len = engine.core.Json.num(m.get("len"), len); width = engine.core.Json.num(m.get("width"), width); reach = engine.core.Json.num(m.get("reach"), reach); fan = engine.core.Json.num(m.get("fan"), fan); return rig().place(Models.joints(name)); }
    public Rig rig() {
        double b = high, f = len / 2; Rig r = new Rig();
        r.bone("hips", null, 0, b, -f, 0, b, f, belly * .30).trunk("hips");
        r.bone("belly", "hips", 0, b, -f, 0, b + bellyUp, -f - belly, belly * .34).cut(belly * .16);
        r.bone("head", "hips", 0, b + neck * .4, f, 0, b + neck, f + head, head * .4).cut(head * .32);
        r.bone("jawL", "head", head * .18, b + neck, f + head * .8, head * .14, b + neck - head * .5, f + head * 1.1, .03).bone("jawR", "head", -head * .18, b + neck, f + head * .8, -head * .14, b + neck - head * .5, f + head * 1.1, .03);
        for (int i = 0; i < pairs; i++) for (int s = 1; s >= -1; s -= 2) {
            String n = i + (s > 0 ? "L" : "R"); double[] h = hip(i), k = kneeAt(i), e = foot(i);
            r.bone("leg" + n, "hips", s * h[0], h[1], h[2], s * k[0], k[1], k[2], .03).cut(.05);
            r.bone("low" + n, "leg" + n, s * k[0], k[1], k[2], s * e[0], e[1], e[2], .02);
            r.bone("tip" + n, "low" + n, s * e[0], e[1], e[2], s * (e[0] + .02), .0, e[2], .02);
        }
        return r;
    }
    /** From front to back: 1 to -1. */
    private double row(int i) { return pairs == 1 ? 0 : 1 - 2.0 * i / (pairs - 1); }
    public double[] hip(int i) { return new double[]{width, high, row(i) * len * .42}; }
    public double[] foot(int i) { double a = row(i); return new double[]{reach * (1 - .22 * Math.abs(a)), .03, a * fan + len * .1}; }
    public double[] kneeAt(int i) { double[] h = hip(i), f = foot(i); return new double[]{h[0] + (f[0] - h[0]) * .46, high + knee, h[2] + (f[2] - h[2]) * .46}; }

    /** What one creature is doing. attack counts seconds into a bite or spit, or is -1; rear 0 to 1 lifts the front as a threat. */
    public static final class State { public double speed, turn, phase, time, seed, look, rear, attack = -1, hurt = -1, fold; public int kind; public final double[] lift = new double[12]; }

    private static double key(double t, double... k) { if (t <= k[0]) return k[1]; for (int i = 2; i < k.length; i += 2) if (t <= k[i]) { double u = (t - k[i - 2]) / (k[i] - k[i - 2]); return k[i - 1] + (k[i + 1] - k[i - 1]) * u * u * (3 - 2 * u); } return k[k.length - 1]; }

    private boolean posed(Pose p, State s, double dt) {
        Solver o = Solver.core; Object r = o == null ? null : o.of(p.rig); int n = 5 + 6 * pairs; if (r == null || p.rig.coreIds.length != n) return false; double[] t = p.scratch; if (t == null || t.length != n * 4 + 4) t = p.scratch = new double[n * 4 + 4];
        double[] v = new double[23]; v[0] = s.phase; v[1] = s.time; v[2] = s.seed; v[3] = s.speed; v[4] = s.turn; v[5] = s.look; v[6] = s.rear; v[7] = s.attack; v[8] = s.hurt; v[9] = s.fold; v[10] = s.kind; System.arraycopy(s.lift, 0, v, 11, 12);
        if (!o.crawl(r, new double[]{high, len, reach, fan}, v, dt, t)) return false; s.phase = v[0]; s.time = v[1]; Solver.give(p, n, t); System.arraycopy(t, n * 4, p.root, 0, 3); return true;
    }
    public void pose(Pose p, State s, double dt) {
        if (posed(p, s, dt)) return;
        Rig r = p.rig; s.time += dt; double t = s.time + s.seed, on = ss(.05, .5, s.speed / high), cyc = reach * .95, D = .62; s.phase = (s.phase + (s.speed + Math.abs(s.turn) * reach * .4) / cyc * dt) % 1;
        double y = Math.sin(t * 2.1) * .012 * high + Math.abs(Math.sin(s.phase * 4 * Math.PI)) * .03 * high * on, z = 0, pit = -s.rear * .42, roll = Math.sin(s.phase * 2 * Math.PI) * .03 * on, jaw = Math.sin(t * 1.3) * .12, hd = 0, bl = Math.sin(t * 1.7) * .05;
        y += s.rear * high * .16;
        if (s.attack >= 0) {
            double a = s.attack;
            if (s.kind == 0) { z = key(a, 0, 0, .20, -.22, .32, .50, .50, .20, .8, 0) * reach; pit += key(a, 0, 0, .20, -.42, .32, .22, .8, 0); jaw += key(a, 0, 0, .20, -.8, .33, .5, .6, 0); hd = key(a, 0, 0, .20, -.3, .32, .3, .6, 0); }
            else { pit += key(a, 0, 0, .30, .35, .45, -.15, .8, 0); bl += key(a, 0, 0, .30, 1.25, .5, 1.1, .85, 0); } /* the belly comes forward to throw silk */
        }
        if (s.hurt >= 0) { roll += key(s.hurt, 0, 0, .06, .25, .3, 0); y -= key(s.hurt, 0, 0, .06, .12, .3, 0) * high; }
        double fl = 0, bk = 0, lf = 0, rt = 0; for (int i = 0; i < pairs; i++) for (int k = 0; k < 2; k++) { double v = s.lift[i * 2 + k], a = row(i); if (a > .2) fl += v; else if (a < -.2) bk += v; if (k == 0) lf += v; else rt += v; }
        double n = Math.max(1, pairs), slope = Math.max(-.6, Math.min(.6, Math.atan2((fl - bk) / Math.max(1, n - n % 2), fan * 1.4))), bank = Math.max(-.5, Math.min(.5, Math.atan2((lf - rt) / n, reach * 1.6)));
        y += Math.max(-.5, Math.min(.5, (lf + rt) / (2 * n))) - s.fold * high * .55;
        int hips = r.id("hips"); Rig.Bone hb = r.get(hips); double[] W = Q.euler(pit - slope, 0, roll + bank), o = Q.rot(W, 0, 0, -len / 2);
        p.root[0] = o[0]; p.root[1] = y + o[1]; p.root[2] = z + o[2] + len / 2; p.q[hips] = W;
        p.set("belly", -bl, 0, 0); p.set("head", hd - pit * .5, s.look * .7, 0); p.set("jawL", 0, 0, -jaw); p.set("jawR", 0, 0, jaw);
        double[] hp = {hb.x + p.root[0], hb.y + p.root[1], hb.z + p.root[2]};
        for (int i = 0; i < pairs; i++) for (int k = 0; k < 2; k++) {
            String nm = i + (k == 0 ? "L" : "R"); int a = r.id("leg" + nm), b = r.id("low" + nm), e = r.id("tip" + nm), sg = k == 0 ? 1 : -1;
            double u = ((s.phase + (i + k) % 2 * .5 + i * .07) % 1 + 1) % 1, zz, up; if (u < D) { zz = .5 - u / D; up = 0; } else { double q = (u - D) / (1 - D); zz = q * q * (3 - 2 * q) - .5; up = Math.sin(Math.PI * q); }
            Rig.Bone j = r.get(a), g = r.get(e); double[] q0 = Q.rot(W, j.x - hb.x, j.y - hb.y, j.z - hb.z), jp = {hp[0] + q0[0], hp[1] + q0[1], hp[2] + q0[2]};
            double amp = cyc * D * on, th = i == 0 ? s.rear : 0; if (i == 0 && s.attack >= 0 && s.kind == 0) th = Math.max(th, key(s.attack, 0, 0, .18, 1, .32, .2, .5, 0));
            double[] tg = {g.x * (1 - s.fold * .45) - sg * th * reach * .30, g.y + up * on * high * .38 + s.lift[i * 2 + k] + th * high * (1.5 + .2 * Math.sin(t * 9 + k)), g.z + zz * amp + th * fan * .55 + z * .35 - sg * zz * s.turn * reach * .5};
            double[][] q = Motion.limb(r, jp, a, b, e, tg, new double[]{sg * .25, 1, 0});
            p.q[a] = Q.mul(Q.inv(W), q[0]); p.q[b] = Q.mul(Q.inv(q[0]), q[1]); p.q[e] = Q.id();
        }
    }
}
