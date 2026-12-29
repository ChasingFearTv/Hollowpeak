import engine.anim.*;
import static engine.anim.Motion.*;

/** Runs without a window. Checks ground motion independently of terrain and camera. */
public class StrideTest {
    private static void check(boolean pass, String what) {
        if (!pass) throw new AssertionError(what);
        System.out.println("ok  " + what);
    }
    private static void cycle(double speed) {
        Travel s = new Travel(); s.steady = true; s.forward = speed;
        double[] base = rest(), c = rest(), other = rest();
        double lean = 0, slide = 0, peak = 0, height = 0;
        int contacts = 0, last = 0;
        for (int i = 0; i < 1200; i++) {
            int step = s.step(1.0 / 120);
            if (step > 0) {
                if (step == last) throw new AssertionError("same foot landed twice");
                last = step; contacts++;
            }
            travel(s, base, c);
            for (double x : c) if (!Double.isFinite(x)) throw new AssertionError("non-finite pose");
            lean = Math.max(lean, Math.abs(c[HPIT] + c[CPIT]));
            height = Math.max(height, c[FLY]);
            if (i > 0) {
                peak = Math.max(peak, Math.abs(c[RZ] - other[RZ]));
                if (c[FLY] < .007 && other[FLY] < .007 && c[FLP] < .13)
                    slide = Math.max(slide, Math.abs(c[FLZ] - other[FLZ] + speed / 120));
            }
            System.arraycopy(c, 0, other, 0, N);
        }
        System.out.printf("%.1f m/s: %d contacts, %.1f degrees of lean, peak planted slide %.3f m/frame, arm %.3f m/frame%n",
            speed, contacts, Math.toDegrees(lean), slide, peak);
        check(contacts >= 26 && contacts <= 40 && lean < .32, "cadence and torso pitch");
        check(height > .25 && height < .55 && slide < .02 && peak < .05, "foot clearance, contact and arm continuity");
        s.phase = 1 - 1e-7; travel(s, base, c);
        s.phase = 0; travel(s, base, other);
        for (int i = 0; i < N; i++) if (Math.abs(other[i] - c[i]) > .00001) throw new AssertionError("loop seam " + i);
        check(true, "stride loop is continuous");
    }
    public static void main(String[] args) {
        Travel s = new Travel(); s.steady = true;
        double[] base = rest(), c = rest();
        double min = 1, max = -1, reach = 0;
        for (int i = 0; i < 4800; i++) {
            s.step(.05); travel(s, base, c);
            min = Math.min(min, c[CPIT]); max = Math.max(max, c[CPIT]);
            reach = Math.max(reach, Math.max(Math.abs(c[RZ]), Math.abs(c[LZ])));
            if (c[FLY] != 0 || c[FRY] != 0 || Math.abs(c[HX]) > .03 || Math.abs(c[NYAW]) > .04)
                throw new AssertionError("idle drift");
        }
        check(reach < .13 && max - min > .01 && max - min < .04, "four minutes of quiet breathing with planted feet");
        cycle(4.4); cycle(6.9);
        s.ready = 1; base[RY] = 1.33; base[RZ] = .42; base[LON] = 1; travel(s, base, c);
        check(c[RY] == base[RY] && c[RZ] == base[RZ] && c[LON] == 1, "ready stance keeps its grip");
    }
}

