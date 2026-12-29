package engine.combat;
/** Firearm rules: rate, spread, recoil, magazine and reload. The game asks fire() every frame and gets the number of shots to release. */
public final class Gun {
    public enum Mode { SINGLE, AUTO, BURST, PUMP }
    public final Mode mode; public final double rate, spread, kick, reload, speed, range; public final int magazine, pellets; public double aimZoom = .7, bloom, cool, reloading = -1; public int loaded; private int burst; private boolean held;
    /** rate is shots per second, spread in radians, kick in radians per shot, speed in metres per second (0 hits instantly). */
    public Gun(Mode m, double rate, double spread, double kick, int magazine, double reload, int pellets, double speed, double range) { mode = m; this.rate = rate; this.spread = spread; this.kick = kick; this.magazine = magazine; this.reload = reload; this.pellets = pellets; this.speed = speed; this.range = range; loaded = magazine; }
    public Gun copy() { Gun g = new Gun(mode, rate, spread, kick, magazine, reload, pellets, speed, range); g.aimZoom = aimZoom; return g; }
    /** Returns 1 when a shot leaves the barrel this frame. */
    public int fire(boolean trigger, double dt) { cool = Math.max(0, cool - dt); bloom = Math.max(0, bloom - dt * 2.2); boolean pull = trigger && !held; held = trigger; if (reloading >= 0) return 0; if (mode == Mode.BURST && pull && burst == 0 && loaded > 0) burst = 3; boolean want = mode == Mode.AUTO ? trigger : mode == Mode.BURST ? burst > 0 : pull; if (!want || cool > 0 || loaded <= 0) { if (loaded <= 0) burst = 0; return 0; } loaded--; if (burst > 0) burst--; cool = 1 / rate; bloom = Math.min(1, bloom + .28); return 1; }
    public boolean startReload(int spare) { if (reloading >= 0 || loaded >= magazine || spare <= 0) return false; reloading = 0; burst = 0; return true; }
    /** Returns how many rounds to take from the bag when the reload finishes, otherwise 0. */
    public int reloadStep(double dt, int spare) { if (reloading < 0) return 0; reloading += dt; if (reloading < reload) return 0; int n = Math.min(spare, magazine - loaded); loaded += n; reloading = -1; return n; } public double cone(boolean aiming, double moving) { return spread * (aiming ? .35 : 1) * (1 + bloom * 1.6 + moving * .6); }
}
