package engine.combat;
import engine.anim.Motion;
/** One move of a fighting style: how it looks, when it can hit and what it does. Times are in seconds at normal speed. */
public final class Attack {
    public enum Limb { WEAPON, OFFHAND, FIST_L, FIST_R, FOOT_L, FOOT_R, BODY }
    public final String name; public final Motion.Clip clip; public final double from, to, cancel; /** Damage and knock-back multipliers, step speed while striking, and how likely a finishing blow cuts a limb off. */ public double damage = 1, push = 1, step = 2, sever = 1, lift = 0, stamina = 5.5, reach = 0; public Limb limb = Limb.WEAPON; public boolean heavy, spin; public double again = -1, againTo;
    /** The move hurts between from and to; the next move may begin at cancel. */
    public Attack(String n, Motion.Clip c, double from, double to, double cancel) { name = n; clip = c; this.from = from; this.to = to; this.cancel = cancel; }
    public Attack damage(double v) { damage = v; return this; } public Attack push(double v) { push = v; return this; } public Attack step(double v) { step = v; return this; } public Attack sever(double v) { sever = v; return this; } public Attack lift(double v) { lift = v; return this; } public Attack stamina(double v) { stamina = v; return this; } public Attack limb(Limb l) { limb = l; return this; } public Attack heavy() { heavy = true; stamina = 15; return this; } public Attack reach(double v) { reach = v; return this; }
    /** A second hit window in the same move. */
    public Attack twice(double a, double b) { again = a; againTo = b; return this; }
    public boolean live(double t) { return t >= from && t <= to || again >= 0 && t >= again && t <= againTo; } public int window(double t) { return again >= 0 && t >= again - .02 ? 2 : 1; }
}
