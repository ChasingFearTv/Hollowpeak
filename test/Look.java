package hp;

/** Small helpers for test scenes that need to know things inside the game's own package. */
public class Look {
    /** A place in the rising wind of a floating isle near a point: x, ground, z. */
    public static double[] wind(Game g, double x, double z) { double[] best = null; double bd = 1e9; for (int i = -6; i <= 6; i++) for (int k = -6; k <= 6; k++) for (Isles.Isle s : g.world.main.isles.near(x + i * 500, z + k * 500, 260)) if (s.ug > 0) { double d = Math.hypot(s.ux - x, s.uz - z); if (d < bd) { bd = d; best = new double[]{s.ux, s.ug, s.uz, s.y}; } } return best; }
    /** Paints a thing turned some way (yaw and tip, or lying across the slot when yaw is over 90) as a picture of its own. */ public static int turned(Game g, Items.Stack s, double yaw, double tip) { return g.gear.picture("turn " + s.name() + yaw + " " + tip, () -> g.gear.of(s) != null, () -> g.gear.paint(s, g.gear.of(s), yaw > 90 ? engine.anim.Q.mul(Gear.tilt(), engine.anim.Q.axis(0, 0, 1, yaw - 100)) : Gear.front(yaw, tip))); }
    /** The animal finds nothing for a long while. */
    public static void idle(Pet p) { p.job = 1e6; }
    /** Has lost courage and runs. */
    public static boolean routed(Mob m) { return m.routed(); }
    public static int guard(String name) { for (int i = 0; i < Materials.GUARDS.length; i++) if (Materials.GUARDS[i].name().equals(name)) return i; return -1; }
}
