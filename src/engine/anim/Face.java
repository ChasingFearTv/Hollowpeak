package engine.anim;
import java.util.*;

/**
 * A living face. Sixteen numbers describe an expression (see res/shaders/face.glsl); feelings, talking, blinking and glances are layered on top of
 * each other and every number follows its goal like a small muscle, so one expression always melts into the next.
 * It also says how the head should turn and nod, which Motion then does together with the body.
 */
public final class Face {
    public static final int GX = 0, GY = 1, LIDL = 2, LIDR = 3, LOW = 4, BROWL = 5, BROWR = 6, TILT = 7, SMILE = 8, OPEN = 9, WIDE = 10, TEETH = 11, CHEEK = 12, BLUSH = 13, WET = 14, PUPIL = 15, N = 16;
    /** Only used inside feelings: how the head nods (down is positive), turns, leans, and how strongly and fast the body shakes with it. */
    private static final int NOD = 16, TURN = 17, LEAN = 18, SHAKE = 19, RATE = 20, ALL = 21;
    private static final Map<String, int[]> NAMES = new HashMap<>(); static { Object[] a = {"gx", GX, "gy", GY, "lidl", LIDL, "lidr", LIDR, "low", LOW, "browl", BROWL, "browr", BROWR, "tilt", TILT, "smile", SMILE, "open", OPEN, "wide", WIDE, "teeth", TEETH, "cheek", CHEEK, "blush", BLUSH, "wet", WET, "pupil", PUPIL, "nod", NOD, "turn", TURN, "lean", LEAN, "shake", SHAKE, "rate", RATE}; for (int i = 0; i < a.length; i += 2) NAMES.put((String) a[i], new int[]{(int) a[i + 1]}); NAMES.put("lid", new int[]{LIDL, LIDR}); NAMES.put("brow", new int[]{BROWL, BROWR}); }
    /** Every feeling a face can show. Numbers left out are taken from CALM. */
    public enum Feel {
        CALM("smile=.24 lid=-.10"), /* other faces at rest, see rest() */ BRIGHT("smile=.46 lid=.16 brow=.24 cheek=.18"), SWEET("smile=.44 lid=-.04 brow=.16 tilt=-.24 cheek=.30 blush=.30 low=.12"), SERENE("smile=.06 lid=-.18"), COOL("smile=-.02 lid=-.47 low=.10 brow=-.10 tilt=.06 blush=-.10"), SLY("smile=.34 lid=-.34 low=.24 browl=.34 browr=-.10 tilt=.16"), STERN("smile=-.22 lid=-.18 brow=-.24 tilt=.42"), DREAMY("smile=.16 lid=-.38 brow=.22 tilt=-.18 pupil=.4"), GLAD("smile=.70 cheek=.45 low=.28 brow=.18 blush=.18"), JOY("smile=1 open=.52 wide=.30 cheek=.85 low=1 lid=-1 brow=.45 blush=.35 teeth=.15 nod=-.07"), LAUGH("smile=1 open=.72 wide=.40 cheek=1 low=1 lid=-1 brow=.50 blush=.45 teeth=.15 nod=-.16 shake=1 rate=5.2"), GIGGLE("smile=.85 open=.16 wide=-.10 cheek=.8 low=1 lid=-.95 brow=.35 blush=.6 nod=.12 lean=.08 shake=.6 rate=6.4"),
        FOND("smile=.50 blush=1 low=.35 lid=-.25 brow=.30 tilt=-.35 gx=.45 gy=-.55 lean=.12 nod=.12 wide=-.15"), SMIRK("smile=.48 browl=.65 browr=-.25 lidr=-.25 low=.25 tilt=.25 lean=-.06 cheek=.2"), WINK("smile=.75 lidl=-1 low=.55 browr=.5 browl=-.2 cheek=.6 lean=.10"), PROUD("smile=.62 lid=-.36 low=.30 brow=.35 nod=-.12 cheek=.35"),
        FIERCE("tilt=.80 brow=-.45 lid=-.20 low=.28 smile=-.22 pupil=-.3"), EFFORT("tilt=1 brow=-.55 lid=-.34 low=.45 open=.36 wide=.50 teeth=1 smile=-.10 cheek=.30 pupil=-.3"), SHOUT("tilt=.85 brow=-.20 lid=.15 open=.88 wide=.30 teeth=.25 smile=-.10 pupil=-.4"), ANGRY("tilt=1 brow=-.50 lid=.10 smile=-.62 blush=.45 nod=.05"), DISGUST("tilt=.50 brow=-.30 low=.60 smile=-.62 wide=.30 cheek=.40 lid=-.25 turn=.18 nod=-.05"),
        HURT("tilt=.50 brow=-.35 lidl=-.55 lidr=-1 low=.75 open=.34 wide=.52 teeth=1 smile=-.42 cheek=.55 nod=.08 lean=.10"), PAIN("tilt=-.60 brow=.05 lid=-.32 open=.20 smile=-.35 low=.2 wet=-.7 blush=.2 nod=.08"), TIRED("tilt=-.35 brow=.20 lid=-.30 open=.38 wide=-.12 blush=.55 wet=-.8 nod=.05 shake=.35 rate=2.1"),
        STARTLED("lid=1 brow=1 open=.46 wide=-.50 pupil=-.9 nod=-.13 smile=-.05"), AWE("lid=.75 brow=.75 open=.34 wide=-.25 smile=.35 pupil=.9 blush=.30 nod=-.04"), FEAR("tilt=-1 brow=.65 lid=.85 open=.32 wide=.40 teeth=.9 smile=-.45 pupil=-1 wet=-.7 blush=-.5 nod=-.06 shake=.3 rate=11"), WORRY("tilt=-.90 brow=.25 smile=-.40 lid=.10 wide=-.20"),
        SAD("tilt=-1 brow=.10 lid=-.42 smile=-.70 low=.15 gy=-.55 nod=.20 wide=-.15"), CRY("tilt=-1 brow=.15 lid=-.82 low=.55 smile=-.95 open=.40 wide=.25 wet=1 blush=.55 nod=.16 shake=.7 rate=2.8"),
        SLEEPY("lid=-.62 brow=-.10 smile=.08 nod=.10"), ASLEEP("lid=-1 smile=.18 open=.05 nod=.26 lean=.10"), YAWN("lid=-.94 low=.30 open=1 wide=-.45 smile=0 brow=.65 tilt=-.35 wet=.20 nod=-.18"), THINK("browl=.60 browr=-.25 tilt=.20 gx=.65 gy=.65 smile=-.06 wide=-.35 lean=.10 nod=-.03"), CURIOUS("browl=.70 browr=.25 lid=.25 smile=.15 pupil=.5 lean=.14 wide=-.15"),
        CHEW("cheek=-.55 smile=.35 low=.35 lid=-.22 brow=.15"), HOLD("cheek=-1 wide=-.55 lid=.20 brow=.20"), COLD("tilt=-.55 brow=.05 low=.45 lid=-.15 open=.20 wide=.45 teeth=1 blush=.60 shake=.35 rate=12"), ASHEN("lid=-.94 brow=.10 tilt=-.30 smile=-.15 open=.16 blush=-1 nod=0");
        final double[] v = new double[ALL]; final boolean[] own = new boolean[ALL];
        Feel(String s) { for (String t : s.split(" ")) { int e = t.indexOf('='); int[] at = NAMES_().get(t.substring(0, e)); if (at == null) throw new IllegalArgumentException(t); for (int i : at) { v[i] = Double.parseDouble(t.substring(e + 1)); own[i] = true; } } }
        private static Map<String, int[]> NAMES_() { return Face.NAMES; }
    }
    private static final class Act { Feel f; double w, left, in, power; boolean ground; }
    /** How quickly each number moves (seconds to get half way): lids are fast, a blush takes its time. */
    private static final double[] HALF = {.022, .022, .030, .030, .055, .060, .068, .065, .070, .042, .050, .050, .080, .70, .45, .20, .10, .11, .12, .10, .10};
    private final double[] now = new double[ALL], vel = new double[ALL], goal = new double[ALL]; private final ArrayList<Act> acts = new ArrayList<>(); private final Random rnd; private double blink = 1.5, lid = 1, talk, beat, sound = 0, shape, age, dart, dartX, dartY, eyeX, eyeY, toYaw, toPitch, headYaw, headPitch, chew; private boolean seen, twice; private Feel mood = Feel.CALM, rest = Feel.CALM;
    /** What the head should do on top of the body's movement, in radians: turn (left is positive), nod (down is positive) and lean. */ public double turn, nod, lean; /** Quick shaking of the chest while laughing, sobbing or shivering. */ public double shake;
    public Face(long seed) { rnd = new Random(seed); age = rnd.nextDouble() * 60; blink = rnd.nextDouble() * 4; System.arraycopy(Feel.CALM.v, 0, now, 0, ALL); }

    /** The face this one falls back to when it is calm: everybody has their own. */ public void rest(Feel f) { rest = f; }
    /** The feeling underneath everything else, until it is changed. */ public void mood(Feel f) { mood = f; } public Feel mood() { return mood; }
    /** Shows a feeling for some seconds. Asking again for the one that is already showing makes it last longer. */
    public void feel(Feel f, double seconds) { feel(f, seconds, 1, .10); }
    public void feel(Feel f, double seconds, double power, double in) { Act a = null; for (Act x : acts) if (x.f == f) a = x; if (a == null) { a = new Act(); a.f = f; if (acts.size() > 5) acts.remove(0); } else acts.remove(a); acts.add(a); a.left = Math.max(a.left, seconds); a.in = in; a.power = power; }
    public boolean feels(Feel f) { for (Act a : acts) if (a.f == f && a.left > 0) return true; return false; } public Feel shows() { for (int i = acts.size() - 1; i >= 0; i--) if (acts.get(i).left > 0) return acts.get(i).f; return mood; } public void calm() { for (Act a : acts) a.left = Math.min(a.left, .05); }
    /** Moves the lips as if speaking for some seconds. */ public void say(double seconds) { talk = Math.max(talk, seconds); } public boolean talking() { return talk > 0; } public void chew(double seconds) { chew = seconds; feel(Feel.CHEW, seconds); }
    /** Looks at a point given as angles from straight ahead of the body: left and down are positive. The eyes jump there first and the head follows. */
    /** How much of the way the head turns towards what the eyes look at; the eyes do the rest. */ public double follow = .82; /** Looks calmly straight ahead: only blinks. */ public boolean still;
    public void look(double yaw, double pitch) { toYaw = yaw; toPitch = pitch; seen = true; } /** Lets the eyes wander. */ public void wander() { seen = false; }

    public void update(double dt) {
        if (dt <= 0) return; age += dt; double[] g = goal; System.arraycopy(rest.v, 0, g, 0, ALL); if (mood != Feel.CALM) for (int i = 0; i < ALL; i++) if (mood.own[i] || rest == Feel.CALM) g[i] = mood.v[i];
        for (int i = acts.size() - 1; i >= 0; i--) { Act a = acts.get(i); a.left -= dt; a.w += ((a.left > 0 ? a.power : 0) - a.w) * (1 - Math.exp(-dt / (a.left > 0 ? Math.max(.02, a.in) : .22))); if (a.left <= 0 && a.w < .02) acts.remove(i); } for (Act a : acts) for (int i = 0; i < ALL; i++) g[i] += ((a.f.own[i] ? a.f.v[i] : i == SMILE ? 0 : rest.v[i]) - g[i]) * a.w;
        // speaking: a new mouth shape about nine times a second, now and then closed for a consonant, with brows and nods on the stressed words
        if (talk > 0) { talk -= dt; beat -= dt; if (beat <= 0) { beat = .075 + rnd.nextDouble() * .085; int k = rnd.nextInt(10); sound = k < 2 ? .02 : k < 5 ? .22 + rnd.nextDouble() * .15 : .40 + rnd.nextDouble() * .28; shape = k < 2 ? 0 : k % 3 == 0 ? -.75 : k % 3 == 1 ? .55 : .05; } double e = Math.min(1, talk * 5), st = Math.sin(age * 3.1) * Math.sin(age * 1.7 + 1); g[OPEN] = g[OPEN] * (1 - .8 * e) + sound * e; g[WIDE] = g[WIDE] * (1 - .6 * e) + shape * .6 * e; g[TEETH] *= 1 - e * .7; g[BROWL] += Math.max(0, st) * .45 * e; g[BROWR] += Math.max(0, st) * .38 * e; g[NOD] += st * .07 * e; g[TURN] += Math.sin(age * 1.3) * .05 * e; g[LEAN] += Math.sin(age * .9 + 2) * .045 * e; }
        if (chew > 0) { chew -= dt; double c = Math.sin(age * 11); g[OPEN] = Math.max(0, c) * .10; g[CHEEK] = -.45 - .35 * Math.sin(age * 5.5); g[WIDE] = -.1 + c * .12; }
        double sh = g[SHAKE], ph = age * g[RATE] * 6.283; if (sh > .01) { double s = Math.sin(ph); g[OPEN] += s * .14 * sh * (g[OPEN] > .1 ? 1 : 0); g[NOD] += s * .030 * sh; shake = s * sh; } else shake = 0;
        // glances: the eyes jump, then the head follows when the thing is far to the side; small darts keep them alive
        dart -= dt; if (dart < 0) { dart = .35 + rnd.nextDouble() * (seen ? 1.6 : 2.8); double r = seen ? .10 : .75; dartX = rnd.nextGaussian() * r * .6; dartY = rnd.nextGaussian() * r * .30; if (!seen && rnd.nextInt(3) == 0) dartX = dartY = 0; if (Math.abs(dartX - eyeX) > .7 && blink > .2 && rnd.nextInt(2) == 0) blink = 0; }
        double ty = seen ? toYaw : 0, tp = seen ? toPitch : 0, far = Math.max(0, Math.min(1, (2.2 - Math.abs(ty)) / .5)); ty = Math.max(-1.05, Math.min(1.05, ty)) * far; tp = Math.max(-.55, Math.min(.50, tp)) * far; double ease = 1 - Math.exp(-dt * 6.5); headYaw += (ty * follow - headYaw) * ease; headPitch += (tp * follow * .95 - headPitch) * ease; if (still) { headYaw = headPitch = ty = tp = 0; dartX = dartY = 0; } double ex = (ty - headYaw) / .42 + dartX, ey = -(tp - headPitch) / .36 + dartY; eyeX = Math.max(-1, Math.min(1, ex)); eyeY = Math.max(-1, Math.min(1, ey)); double shy = Math.abs(g[GX]) + Math.abs(g[GY]) > .2 ? .75 : 0; g[GX] = g[GX] * 1.0 + eyeX * (1 - shy); g[GY] = g[GY] * 1.0 + eyeY * (1 - shy); /* lids follow the eyes up and down */ g[LIDL] += g[GY] * .16; g[LIDR] += g[GY] * .16;
        blink -= dt; if (blink < -.17) { blink = twice || rnd.nextInt(6) > 0 ? 1.4 + rnd.nextDouble() * 4.2 : .10; twice = blink < 1; } lid = blink > 0 ? 1 : blink > -.06 ? 1 + blink / .06 : Math.min(1, (-blink - .07) / .10); lid = Math.max(0, lid);
        for (int i = 0; i < ALL; i++) { double y = 1.3862944 / HALF[i], j0 = now[i] - g[i], j1 = vel[i] + j0 * y, e = Math.exp(-y * dt); now[i] = g[i] + (j0 + j1 * dt) * e; vel[i] = e * (vel[i] - j1 * y * dt); }
        turn = headYaw + now[TURN]; nod = headPitch + now[NOD]; lean = now[LEAN];
    }
    /** Jumps straight to a feeling, for pictures. */ public Face set(Feel f) { acts.clear(); mood = f; System.arraycopy(f.v, 0, now, 0, ALL); Arrays.fill(vel, 0); lid = 1; nod = now[NOD]; turn = now[TURN]; lean = now[LEAN]; return this; } public double get(int i) { return now[i]; }
    /** Writes the expression into the first four of the eight numbers a body is drawn with. */
    public void pack(int[] o) { for (int i = 0; i < 4; i++) { int w = 0; for (int k = 0; k < 4; k++) { int n = i * 4 + k; double v = now[n]; if (n == LIDL || n == LIDR) v = (1 + v) * lid - 1; w |= ((int) Math.round(Math.max(-1, Math.min(1, v)) * 127) & 255) << k * 8; } o[i] = w; } }
    /**
     * Writes an appearance into the last four: colours of eyes, brows, lips and painted lids, and from 0 to 15 the size and slant of the eyes, thickness and arch of the brows,
     * kind of lashes (0 none, 1 line, 2 full), strength of the lid paint, wrinkles and freckles.
     */
    public static void look(int[] o, int iris, int size, int slant, int brow, int thick, int arch, int lip, int lash, int paint, int shade, int age, int dots) { o[4] = iris & 0xffffff | (size & 15 | (slant & 15) << 4) << 24; o[5] = brow & 0xffffff | (thick & 15 | (arch & 15) << 4) << 24; o[6] = lip & 0xffffff | (lash & 15 | (paint & 15) << 4) << 24; o[7] = shade & 0xffffff | (age & 15 | (dots & 15) << 4) << 24; }
}
