package engine.anim;

import static engine.anim.Motion.*;

/** A quiet idle and a balanced ground stride for a directly controlled biped.
 * The walk and run are the Meshy clips converted by tools/moves.py. */
final class GroundStride {
    private GroundStride() {}

    /** Metres per pair of steps. Grow the stride before increasing cadence. */
    static double length(double speed) {
        return 1.04 + .52 * ss(.3, 1.9, speed) + 1.45 * ss(1.6, 4.9, speed)
            + .74 * ss(4.4, 7.1, speed) + Math.max(0, speed - 7.1) * .45;
    }

    private static final class Samples {
        final double[] left = new double[N], right = new double[N], temp = new double[N];
        // The converter pads each 48-frame loop by two frames. Align the planted foot
        // with the footstep event, not the earlier instant of maximum reach.
        void sample(double phase, double run, double[] out) {
            if (run < 1) Moves.of("walk").at(((phase + 2.0 / 48) % 1) + 2.0 / 48, out);
            if (run > 0) {
                Moves.of("run").at(((phase + 5.0 / 48) % 1) + 2.0 / 48, run == 1 ? out : temp);
                if (run < 1) mix(out, temp, run, null);
            }
        }
    }
    private static final ThreadLocal<Samples> SAMPLES = ThreadLocal.withInitial(Samples::new);

    static void pose(Travel s, double[] c) {
        Samples samples = SAMPLES.get();
        double v = Math.hypot(s.forward, s.left), move = ss(.08, 1.55, v);
        double free = 1 - s.ready, idle = (1 - move) * free;
        double time = s.time + s.seed, breath = Math.sin(time * 1.52);
        if (idle > 0) {
            double[] a = samples.left;
            Clip clip = Moves.of("stand1");
            clip.at((time * .76) % clip.length, a);
            // Keep the subtle shift of weight. Feet stay put and gaze belongs to the player.
            c[HX] += a[HX] * .34 * idle;
            c[HY] += (-.012 + .0025 * breath) * idle;
            c[HYAW] += a[HYAW] * .44 * idle;
            c[HROL] += a[HROL] * .38 * idle;
            c[CYAW] += a[CYAW] * .36 * idle;
            c[CPIT] += (.012 + .009 * breath) * idle;
            c[CROL] -= a[HROL] * .32 * idle;
            c[FLW] += .11 * idle; c[FRW] -= .11 * idle;
            c[FLZ] += .035 * idle; c[FRZ] -= .035 * idle;
            for (int arm = RX; arm <= LX; arm += LX - RX) {
                double sign = arm == LX ? 1 : -1;
                c[arm] += (.245 * sign + .22 * (a[arm] - sign * .31) - c[arm]) * idle;
                c[arm + 1] += (.881 + .004 * breath + .18 * (a[arm + 1] - .86) - c[arm + 1]) * idle;
                c[arm + 2] += (.062 + .24 * (a[arm + 2] - .14) - c[arm + 2]) * idle;
                c[arm == LX ? EL : ER] -= .29 * idle;
            }
        }
        c[HY] -= s.crouch * .30 + s.landing * .20;
        c[HPIT] += s.crouch * .20;
        c[CPIT] += s.crouch * .45 + s.landing * .30;
        if (move == 0) { sink(s, c); return; }

        double run = ss(1.7, 4.9, v), sprint = ss(4, 7, v);
        double dx = s.left / v, dz = s.forward / v;
        double[] a = samples.left, b = samples.right;
        samples.sample(s.phase, run, a);
        samples.sample(s.phase + .5, run, b);
        // Pair opposite half-strides so the character doesn't list to one side.
        double bob = (a[HY] + b[HY]) * .5;
        c[HY] += (bob * (.78 + .14 * sprint) - .018) * move;
        c[HX] += (a[HX] - b[HX]) * .30 * move;
        c[HYAW] += ((a[HYAW] - b[HYAW]) * .39 * dz + dx * .15) * move;
        c[CYAW] += ((a[CYAW] - b[CYAW]) * .40 * dz - dx * .13) * move;
        c[HROL] += ((a[HROL] - b[HROL]) * .24 - s.turn * .043 * run) * move;
        c[CROL] += ((a[CROL] - b[CROL]) * .22 - s.turn * .053 * run) * move;
        double lean = (.055 + .105 * run + .105 * sprint) * Math.max(-.28, dz) * move;
        c[HPIT] += lean * .39;
        c[CPIT] += lean * .61 + ((a[CPIT] + b[CPIT]) * .5 - .39 - .18 * run) * .29 * move;
        c[NYAW] += s.turn * .055 * move;
        c[NPIT] -= lean * .15;

        double stride = length(v), turn = Math.atan2(dx, Math.max(.35, Math.abs(dz))) * .32;
        for (int i = 0; i < 2; i++) {
            double[] q = i == 0 ? a : b, r = i == 0 ? b : a;
            int foot = i == 0 ? FLX : FRX, pitch = i == 0 ? FLP : FRP;
            double side = i == 0 ? 1 : -1;
            double along = ((q[FLZ] + r[FRZ]) * .5 - .055 * (1 - run) - .038 * run) * stride;
            // Limit reach in a strafe so the shins don't cross.
            double lateral = dx * along;
            if (side * lateral < 0) lateral = side * Math.max(-.062, side * lateral);
            c[foot] += (lateral - side * .019 * run * dz * dz - c[foot] * .7) * move;
            c[foot + 1] += (Math.max(0, (q[FLY] + r[FRY]) * .5) * (.84 + .13 * sprint) - c[foot + 1]) * move;
            c[foot + 2] += (along * dz + side * .09 * Math.abs(dx) - c[foot + 2] * .72) * move;
            c[foot + 3] += (turn * Math.max(-1, Math.min(1, dz * 4)) - c[foot + 3] * .7) * move;
            c[pitch] += ((q[FLP] + r[FRP]) * .5 * (.86 + .1 * sprint) * Math.max(-.4, dz) - c[pitch]) * move;

            // The source run reaches forward from a deeply bent torso. Recenter
            // the wrist arc around the upright shoulders and drive the elbows back.
            int arm = i == 0 ? LX : RX, elbow = i == 0 ? EL : ER;
            double swing = (q[LZ] + r[RZ]) * .5 - (.091 + .344 * run);
            double weight = free * move;
            double lift = (q[LY] + r[RY]) * .5 - (.865 + .125 * run);
            c[arm] += (side * (.25 - swing * .17) - c[arm]) * weight;
            c[arm + 1] += (.865 + run * .142 + sprint * .035 + lift * (1 + .2 * run) - c[arm + 1]) * weight;
            c[arm + 2] += (.065 + run * .112 + swing * (1.06 + .21 * sprint) * dz - c[arm + 2]) * weight;
            c[elbow] += (-.24 + .13 * run - c[elbow]) * weight;
            c[arm + 1] += bob * .24 * s.ready * move;
            c[arm + 2] += swing * dz * .12 * s.ready * move;
        }
        c[BY] += (-.25 + .28 * run + .16 * Math.cos(2 * Math.PI * s.phase) - c[BY]) * free * move;
        c[BX] += (-.15 - c[BX]) * free * move;
        for (int h = HR; h <= HL; h += HL - HR) for (int i = 0; i < Fingers.N; i++)
            c[h + i] += (Fingers.LOOSE[i] - c[h + i]) * run * free * move;
        sink(s, c);
    }
}

