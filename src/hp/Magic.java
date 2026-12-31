package hp;

import static hp.Blocks.*;

import engine.combat.*;
import engine.gfx.Fx;
import java.util.*;

/** Spells in flight and at work. Anyone may cast them: the player, sorcerers in dungeons, enchanted weapons. */
public final class Magic {
    private static final class Fly { Spell s; Actor by; double x, y, z, vx, vy, vz, life, power, size; Actor aim; boolean wind; final HashSet<Actor> cut = new HashSet<>(); }
    private static final class Star { double x, y, z, wait, power; Actor by; }
    private final Game g; private final ArrayList<Fly> flying = new ArrayList<>(); private final ArrayList<Star> stars = new ArrayList<>(); private final ArrayList<Object[]> arcs = new ArrayList<>(); /** Time left of the light, the healing, the stone skin and the stillness. */ public double wisp, mend, skin, still; private double mendRate; private double wx, wy, wz;
    Magic(Game g) { this.g = g; }
    void clear() { flakes.clear(); flying.clear(); stars.clear(); arcs.clear(); wisp = mend = skin = still = 0; }

    /** Casts a spell from the caster's hand towards a point. power 1 is a plain cast. */
    public boolean cast(Spell s, Actor by, double[] at, double power) {
        double[] h = by.hand(1, by.model.scale * by.scale()); double ox = h[0], oy = h[1] + .1, oz = h[2]; if (g.world.solidAt(ox, oy, oz)) { ox = by.m.x(); oy = by.m.y() + by.m.h() * .8; oz = by.m.z(); } double dx = at[0] - ox, dy = at[1] - oy, dz = at[2] - oz, l = Math.max(.01, Math.sqrt(dx * dx + dy * dy + dz * dz)); dx /= l; dy /= l; dz /= l; int c = 0xff000000 | s.color;
        switch (s) {
            case ICE_LANCE -> {
                shoot(s,by,ox,oy,oz,dx*32,dy*32,dz*32,2,1.35*power,.19);
                sound("spell_frost",ox,oy,oz,.8,1.25);
            }
            case PURIFY -> {
                by.poison(by.bleeding(by.burning(by.webbed(0))));
                ring(by,c,2); sound("spell_soft",ox,oy,oz,.9,1.3);
            }
            case TEMPEST -> {
                for(Actor o:all()) if(!o.dead() && g.hostile(by,o) && by.dist(o)<8) {
                    bolt(o.m.x(),o.m.y()+7,o.m.z(),o.m.x(),o.m.y()+.5,o.m.z(),c);
                    shock(o); harm(by,o,9*power,0,0,0,0,0,false);
                }
                sound("spell_thunder",ox,oy,oz,.8,.95);
            }
            case BOLT -> { shoot(s, by, ox, oy, oz, dx * 36, dy * 36, dz * 36, 1.6, power, .16).aim = target(by, ox, oy, oz, dx, dy, dz, 34); sound("spell_bolt", ox, oy, oz, .7, 1); }
            case FIREBALL -> { shoot(s, by, ox, oy, oz, dx * 24, dy * 24 + .8, dz * 24, 3, power, .34); sound("spell_fire", ox, oy, oz, .8, 1); }
            case WISP -> { wisp = 120; wx = ox; wy = oy; wz = oz; sound("spell_soft", ox, oy, oz, .7, 1.2); }
            case MEND -> { mend = 4; mendRate = 2 * power; ring(by, c, 1.6); sound("spell_soft", ox, oy, oz, .8, 1); }
            case STONESKIN -> { skin = 14 * (.8 + .2 * power); g.fx.burst(Fx.CHUNK, 22, by.m.x(), by.m.y() + 1, by.m.z(), .5, 1.6, .07, .8, c, 0, 4); ring(by, c, 1.3); sound("spell_earth", ox, oy, oz, .9, 1); }
            case FROSTRING -> { snow(by.m.x(),by.m.y(),by.m.z(),6,36); for (int i = 0; i < 46; i++) { double a = i * .1366, r = 1 + g.rnd.nextDouble() * 5; g.fx.add(Fx.STAR, by.m.x() + Math.sin(a) * r, by.m.y() + .2 + g.rnd.nextDouble(), by.m.z() + Math.cos(a) * r, Math.sin(a) * 3, 1.5, Math.cos(a) * 3, .16, .9, c, 5, 1, 2); } around(by, by.m.x(), by.m.y() + .8, by.m.z(), 6.2, 6 * power, 5, s); sound("spell_frost", ox, oy, oz, .9, 1); }
            case GALE -> { by.m.vy(19); by.m.ground(false); ring(by, c, 4); g.fx.burst(Fx.PUFF, 18, by.m.x(), by.m.y() + .2, by.m.z(), .8, 4, .5, .7, 0x90e8fff4, 0, -1); around(by, by.m.x(), by.m.y() + .6, by.m.z(), 5, 2 * power, 11, s); sound("spell_wind", ox, oy, oz, 1, 1); }
            case CHAIN -> { Actor t = target(by, ox, oy, oz, dx, dy, dz, 26); if (t == null) { bolt(ox, oy, oz, ox + dx * 14, oy + dy * 14, oz + dz * 14, c); sound("spell_thunder", ox, oy, oz, .6, 1.3); return true; } chain(by, t, new double[]{ox, oy, oz}, 5, 11 * power, new HashSet<>()); }
            case BLINK -> { double best = 0; for (double q = 1; q <= 15; q += .5) { double x = by.m.x() + dx * q, y = by.m.y() + dy * q, z = by.m.z() + dz * q; if (y < 2 || !g.world.ready(x, z)) break; if (by.m.free(x, y, z)) best = q; else if (by.m.free(x, y + 1.05, z)) { best = q; } else if (q > best + 1.5) break; } if (best < 1.5) return false; g.fx.burst(Fx.STAR, 26, by.m.x(), by.m.y() + 1, by.m.z(), .5, 2, .2, .6, c, 5, 0); double y = by.m.y() + dy * best; if (!by.m.free(by.m.x() + dx * best, y, by.m.z() + dz * best)) y += 1.05; by.m.x(by.m.x() + dx * best); by.m.y(y); by.m.z(by.m.z() + dz * best); by.m.vy(0); by.m.fell(0); g.fx.burst(Fx.STAR, 26, by.m.x(), by.m.y() + 1, by.m.z(), .5, 2, .2, .6, c, 5, 0); sound("spell_blink", by.m.x(), by.m.y(), by.m.z(), .9, 1); }
            case STARFALL -> { double[] t = ground(at, ox, oy, oz, dx, dy, dz); for (int i = 0; i < 9; i++) { Star q = new Star(); double a = g.rnd.nextDouble() * 6.283, r = i == 0 ? 0 : 1.5 + g.rnd.nextDouble() * 5.5; q.x = t[0] + Math.sin(a) * r; q.z = t[2] + Math.cos(a) * r; double f = g.world.floor(q.x, t[1] + 6, q.z); q.y = f < 0 ? t[1] : f; q.wait = .7 + i * .24; q.power = power; q.by = by; stars.add(q); } sound("spell_soft", ox, oy, oz, 1, .6); }
            case STILLNESS -> { still = 6; ring(by, c, 14); sound("slowtime", ox, oy, oz, 1, .8); }
        }
        return true;
    }
    /** A blade of wind thrown by a heavy blow. */
    void wind(Actor by, double damage) { double a = by.yaw(); Fly f = shoot(Spell.GALE, by, by.m.x() + Math.sin(a) * .8, by.m.y() + by.m.h() * .6, by.m.z() + Math.cos(a) * .8, Math.sin(a) * 21, 0, Math.cos(a) * 21, .75, damage, .6); f.wind = true; sound("bigswing", f.x, f.y, f.z, .7, 1.4); }
    private Fly shoot(Spell s, Actor by, double x, double y, double z, double vx, double vy, double vz, double life, double power, double size) { Fly f = new Fly(); f.s = s; f.by = by; f.x = x; f.y = y; f.z = z; f.vx = vx; f.vy = vy; f.vz = vz; f.life = life; f.power = power; f.size = size; flying.add(f); return f; }
    private void sound(String n, double x, double y, double z, double v, double p) { g.sound.at(n, x, y, z, v, p * (.95 + g.rnd.nextDouble() * .1)); }
    private void ring(Actor by, int c, double r) { g.fx.floor("Magic Circle", by.m.x(), by.m.y() + .06, by.m.z(), r * .7, by.yaw(), .9, c, 3); g.fx.add(Fx.RING, by.m.x(), by.m.y() + .12, by.m.z(), 0, 0, 0, r * .8, .55, c, 3, 0, 0); g.fx.add(Fx.RING, by.m.x(), by.m.y() + .2, by.m.z(), 0, .4, 0, r * .55, .75, c, 3, 0, 0); }
    private double[] ground(double[] at, double ox, double oy, double oz, double dx, double dy, double dz) { double l = Math.min(34, Math.sqrt(Actor.sq(at[0] - ox) + Actor.sq(at[1] - oy) + Actor.sq(at[2] - oz))); double x = ox + dx * l, y = oy + dy * l, z = oz + dz * l, f = g.world.floor(x, y + .5, z); return new double[]{x, f < 0 ? y : f, z}; }
    /** The enemy closest to a line of sight. */
    private Actor target(Actor by, double x, double y, double z, double dx, double dy, double dz, double far) { Actor best = null; double b = .16; for (Actor o : all()) { if (o.dead() || !g.hostile(by, o)) continue; double ex = o.m.x() - x, ey = o.m.y() + o.m.h() * .55 - y, ez = o.m.z() - z, d = Math.sqrt(ex * ex + ey * ey + ez * ez); if (d > far) continue; double off = 1 - (ex * dx + ey * dy + ez * dz) / d, s = off * (.6 + d / far); if (s < b && g.space.ray(x, y, z, ex / d, ey / d, ez / d, d - o.m.w(), false) == null) { b = s; best = o; } } return best; }
    private List<Actor> all() { ArrayList<Actor> l = new ArrayList<>(g.mobs); l.add(g.player.a); return l; }
    private void harm(Actor by, Actor o, double damage, double dx, double dz, double push, double lift, int gem, boolean heavy) { Actor.Blow b = new Actor.Blow(); b.by = by; b.damage = damage; b.dx = dx; b.dz = dz; b.dy = .2; b.push = push; b.lift = lift; b.gem = gem; b.heavy = heavy; b.magic = true; b.sever = heavy ? .8 : .2; o.take(b); if (by == g.player.a) { g.hud.target = o; g.hud.targetT = 5; g.hud.hit(false); } }
    /** Hurts every enemy around a point. */
    void around(Actor by, double x, double y, double z, double r, double damage, double push, Spell s) { for (Actor o : all()) { if (o.dead() || !g.hostile(by, o)) continue; double dx = o.m.x() - x, dy = o.m.y() + o.m.h() * .5 - y, dz = o.m.z() - z, d = Math.sqrt(dx * dx + dy * dy + dz * dz) - o.m.w(); if (d > r) continue; double k = 1 - .6 * Math.max(0, d) / r, h = Math.hypot(dx, dz) + 1e-6; harm(by, o, damage * k, dx / h, dz / h, push * k, push * .35 * k, s == Spell.FIREBALL || s == Spell.STARFALL ? 2 : 0, s == Spell.STARFALL || s == Spell.FIREBALL); if (s == Spell.FROSTRING) { o.frozen(Math.max(o.frozen(), 6)); o.stun(Math.max(o.stun(), 1.6)); } } }
    /** Lightning that leaps on to more enemies. */
    void chain(Actor by, Actor first, double[] from, int jumps, double damage, Set<Actor> hit) {
        Actor t = first; double[] p = from; for (int i = 0; i < jumps && t != null; i++) { hit.add(t); double[] q = {t.m.x(), t.m.y() + t.m.h() * .55, t.m.z()}; g.fx.between("Lightning", p, q, .28, .22, 0xffd8c8ff, 7); bolt(p[0], p[1], p[2], q[0], q[1], q[2], 0xffb8a0ff); double h = Math.hypot(q[0] - p[0], q[2] - p[2]) + 1e-6; harm(by, t, damage * Math.pow(.82, i), (q[0] - p[0]) / h, (q[2] - p[2]) / h, 1.5, .5, 0, false); shock(t); g.fx.burst(Fx.SPARK, 10, q[0], q[1], q[2], .2, 4, .05, .3, 0xffd8c8ff, 6, 2); p = q; Actor n = null; double b = 8; for (Actor o : all()) if (!o.dead() && !hit.contains(o) && g.hostile(by, o)) { double d = o.dist(t); if (d < b) { b = d; n = o; } } t = n; }
        sound("spell_thunder", from[0], from[1], from[2], .9, 1);
    }
    /** Lightning out of the sky. */ void strike(double x, double y, double z) { bolt(x + g.rnd.nextGaussian() * 2, y + 16, z + g.rnd.nextGaussian() * 2, x, y, z, 0xffb8a0ff); flashes.add(new double[]{x, y + .6, z, .25}); }
    private void bolt(double x0, double y0, double z0, double x1, double y1, double z1, int col) { arcs.add(new Object[]{new double[]{x0, y0, z0, x1, y1, z1}, col, .22, g.rnd.nextInt(999)}); }

    public void update(double dt) {
        Actor p = g.player.a; if (mend > 0) { mend -= dt; p.hp(Math.min(p.max(), p.hp() + mendRate * dt)); if (g.rnd.nextDouble() < dt * 26) g.fx.add(g.fx.or("Heal", Fx.STAR), p.m.x() + g.rnd.nextGaussian() * .35, p.m.y() + g.rnd.nextDouble() * 1.4, p.m.z() + g.rnd.nextGaussian() * .35, 0, 1.2, 0, .12, .8, 0xff8af89a, 4, -.5, 1); }
        if (skin > 0) { skin -= dt; if (g.rnd.nextDouble() < dt * 5) g.fx.add(Fx.CHUNK, p.m.x() + g.rnd.nextGaussian() * .35, p.m.y() + 1.2, p.m.z() + g.rnd.nextGaussian() * .35, 0, .3, 0, .05, .6, 0xffc8b89a, 0, 5, .5); } if (still > 0) still -= dt;
        if (wisp > 0) { wisp -= dt; double t = g.clock * 1.4, tx = p.m.x() + Math.sin(t) * .5 - Math.sin(p.yaw()) * .4 + Math.cos(p.yaw()) * .6, ty = p.m.y() + 2.05 + Math.sin(t * 1.7) * .12, tz = p.m.z() + Math.cos(t) * .5 - Math.cos(p.yaw()) * .4 - Math.sin(p.yaw()) * .6, k = 1 - Math.exp(-dt * 4); wx += (tx - wx) * k; wy += (ty - wy) * k; wz += (tz - wz) * k; g.fx.add(Fx.STAR, wx, wy, wz, 0, 0, 0, .34, .06, 0xffffe8a0, 7, 0, 0); if (g.rnd.nextDouble() < dt * 14) g.fx.add(Fx.STAR, wx, wy, wz, g.rnd.nextGaussian() * .2, -.2, g.rnd.nextGaussian() * .2, .08, .8, 0xffffe08a, 4, .3, 1); g.light(wx, wy, wz, 3.4, 2.5, 1.2, 17); }
        for (int i = flying.size() - 1; i >= 0; i--) { Fly f = flying.get(i); f.life -= dt; if (f.life <= 0) { if (f.s == Spell.FIREBALL) burst(f); flying.remove(i); continue; } if (f.aim != null && !f.aim.dead()) { double sp = Math.sqrt(f.vx * f.vx + f.vy * f.vy + f.vz * f.vz), ex = f.aim.m.x() - f.x, ey = f.aim.m.y() + f.aim.m.h() * .55 - f.y, ez = f.aim.m.z() - f.z, l = Math.sqrt(ex * ex + ey * ey + ez * ez) + 1e-6, k = Math.min(1, dt * 6); f.vx += (ex / l * sp - f.vx) * k; f.vy += (ey / l * sp - f.vy) * k; f.vz += (ez / l * sp - f.vz) * k; } if (f.s == Spell.FIREBALL) f.vy -= 4 * dt; step(f, dt, i); }
        for (int i = stars.size() - 1; i >= 0; i--) { Star s = stars.get(i); s.wait -= dt; double h = Math.max(0, s.wait) * 60; if (s.wait < .7) { double x = s.x + h * .35, y = s.y + h, z = s.z + h * .2; g.fx.add(Fx.STAR, x, y, z, 0, 0, 0, 1.5, .10, 0xffffe0a0, 8, 0, 0); for (int k = 0; k < 3; k++) g.fx.add(Fx.SPARK, x + g.rnd.nextGaussian() * .3, y + g.rnd.nextDouble() * 2, z + g.rnd.nextGaussian() * .3, 0, 2, 0, .3, .5, 0xffff9a40, 5, 0, 1); g.light(x, y + .5, z, 4, 2.4, .9, 18); } if (s.wait <= 0) { stars.remove(i); g.fx.burst(Fx.SPARK, 40, s.x, s.y + .4, s.z, .4, 8, .12, .7, 0xffffb050, 6, 9); g.fx.burst(Fx.PUFF, 12, s.x, s.y + .4, s.z, .8, 3, .9, 1, 0xa0604838, 0, -.6); g.fx.add(Fx.RING, s.x, s.y + .15, s.z, 0, 0, 0, 3, .5, 0xffffc060, 4, 0, 0); around(s.by, s.x, s.y + .5, s.z, 3.4, 15 * s.power, 7, Spell.STARFALL); sound("spell_boom", s.x, s.y, s.z, 1, 1); g.shake(.35 * Math.max(0, 1 - Math.hypot(s.x - p.m.x(), s.z - p.m.z()) / 40)); } }
    }
    private void step(Fly f, double dt, int i) {
        double nx = f.x + f.vx * dt, ny = f.y + f.vy * dt, nz = f.z + f.vz * dt, len = Math.sqrt(f.vx * f.vx + f.vy * f.vy + f.vz * f.vz) * dt; Space.Ray r = g.space.ray(f.x, f.y, f.z, f.vx * dt / len, f.vy * dt / len, f.vz * dt / len, len, false); Actor who = null; for (Actor o : all()) { if (o == f.by || o.dead() || f.cut.contains(o) || !g.hostile(f.by, o)) continue; double ey = Math.max(o.m.y(), Math.min(o.m.y() + o.m.h(), ny)), d = Math.sqrt(Actor.sq(o.m.x() - nx) + Actor.sq(ey - ny) + Actor.sq(o.m.z() - nz)); if (d < o.m.w() + f.size + .12) { if (o.f != null && o.f.safe > 0) { g.dodged(o, f.by); continue; } who = o; break; } }
        if (f.wind && who != null) { f.cut.add(who); double h = Math.hypot(f.vx, f.vz) + 1e-6; harm(f.by, who, f.power, f.vx / h, f.vz / h, 5, 2, 0, true); sound("slice", who.m.x(), who.m.y() + 1, who.m.z(), .7, 1.4); who = null; } /* the wind cuts through everyone in its way */
        if (who != null || r != null) { if (who != null) { f.x = nx; f.y = ny; f.z = nz; } else { f.x = r.px; f.y = r.py; f.z = r.pz; } if (f.s == Spell.FIREBALL) burst(f); else {
                if(f.s==Spell.ICE_LANCE) {
                    snow(f.x,f.y,f.z,.8,9);
                    if(who!=null) who.frozen(Math.max(who.frozen(),3));
                }
                if(f.s==Spell.BOLT && who!=null) shock(who); if (who != null) { double h = Math.hypot(f.vx, f.vz) + 1e-6; harm(f.by, who, f.wind ? f.power : 6 * f.power, f.vx / h, f.vz / h, f.wind ? 5 : 1.6, f.wind ? 2 : .4, 0, f.wind); } g.fx.burst(Fx.STAR, 12, f.x, f.y, f.z, .1, 3, .14, .35, 0xff000000 | f.s.color, 6, 0); sound("hit", f.x, f.y, f.z, .7, 1.5); } flying.remove(i); return; }
        f.x = nx; f.y = ny; f.z = nz; int c = 0xff000000 | f.s.color; if (f.wind) { double a = Math.atan2(f.vx, f.vz), k = f.life / .75; double[] rt = {Math.cos(a), 0, -Math.sin(a)}; for (int q = -5; q <= 5; q++) { double u = q / 5.0; g.fx.add(Fx.STAR, f.x + rt[0] * u * 1.1 - f.vx * .012 * u * u * 3, f.y + u * u * .10, f.z + rt[2] * u * 1.1 - f.vz * .012 * u * u * 3, 0, 0, 0, .26 * (1.1 - u * u * .7), .12 * k + .04, c, 3, 0, 0); } return; }
        if(f.s==Spell.FIREBALL) {
            g.fx.add(g.fx.or("Fire",Fx.SPARK),f.x,f.y,f.z,0,.8,0,.68,.28,0xffff8d38,6,-.9,1);
        } else if(f.s==Spell.ICE_LANCE) {
            if(g.rnd.nextDouble()<dt*24) snow(f.x,f.y,f.z,.1,1);
        } else {
        g.fx.add(Fx.STAR, f.x, f.y, f.z, 0, 0, 0, f.size * 3.2, .07, c, 8, 0, 0); for (int q = 0; q < (f.s == Spell.FIREBALL ? 3 : 1); q++) g.fx.add(f.s == Spell.FIREBALL ? Fx.SPARK : g.fx.or("Magic Glow", Fx.STAR), f.x + g.rnd.nextGaussian() * f.size * .4, f.y + g.rnd.nextGaussian() * f.size * .4, f.z + g.rnd.nextGaussian() * f.size * .4, f.vx * .06, f.vy * .06 + .4, f.vz * .06, f.size * .7, .4, f.s == Spell.FIREBALL ? 0xffff9040 : c, 5, -.8, 1.5);
        }
        g.light(f.x, f.y, f.z, (f.s.color >> 16 & 255) / 75.0, (f.s.color >> 8 & 255) / 75.0, (f.s.color & 255) / 75.0, f.s == Spell.FIREBALL ? 15 : 9);
    }
    private void burst(Fly f) { g.fx.burst(g.fx.or("Fire",Fx.SPARK),28,f.x,f.y+.4,f.z,.75,3,.65,.75,0xffff7733,5,-1); g.fx.burst(Fx.SPARK, 46, f.x, f.y + .1, f.z, .3, 7, .15, .7, 0xffff8a38, 6, 6); g.fx.burst(Fx.PUFF, 14, f.x, f.y + .2, f.z, .6, 2.6, .8, .9, 0x90503828, 0, -.8); g.fx.add(Fx.STAR, f.x, f.y + .2, f.z, 0, 0, 0, 4.4, .16, 0xffffb060, 8, 0, 0); around(f.by, f.x, f.y, f.z, 3.6, 13 * f.power, 7, Spell.FIREBALL); sound("spell_boom", f.x, f.y, f.z, .8, 1.25); g.shake(.22 * Math.max(0, 1 - f.by.dist(g.player.a) / 40)); flashes.add(new double[]{f.x, f.y + .3, f.z, .25}); }
    private final ArrayList<double[]> flashes = new ArrayList<>();
    /** Lightning is redrawn every frame so that it flickers. */
    private final ArrayList<double[]> flakes=new ArrayList<>();
    void snow(double x,double y,double z,double radius,int count) {
        for(int i=0;i<count && flakes.size()<120;i++){
            double a=g.rnd.nextDouble()*6.28,d=radius*Math.sqrt(g.rnd.nextDouble());
            double px=x+Math.cos(a)*d,pz=z+Math.sin(a)*d;
            flakes.add(new double[]{px,y+.3+g.rnd.nextDouble()*1.3,pz,.85,a});
            g.fx.add(Fx.PUFF,px,y+.15,pz,0,.45,0,.56,1,0x86ceefff,.65,0,1);
        }
    }
    void shock(Actor o) {
        o.stun(Math.max(o.stun(),.65));
        for(int n=0;n<4;n++) g.later(.09*n,()->{
            if(o.dead()) return;
            double x=o.m.x(),y=o.m.y(),z=o.m.z(),w=o.m.w();
            bolt(x-w,y+.2,z,x+w,y+o.m.h(),z,0xff75baff);
            bolt(x,y+o.m.h()*.8,z-w,x,y+.25,z+w,0xffc4aaff);
        });
    }
    public void draw(double dt) {
        for(int i=flakes.size()-1;i>=0;i--) {
            double[] f=flakes.get(i);
            if((f[3]-=dt)<=0) {flakes.remove(i);continue;}
            double y=f[1]+f[3]*.7, r=Math.min(.12,f[3]*.5);
            for(int j=0;j<6;j++) {
                double a=f[4]+j*Math.PI/3+f[3],v=r*Math.cos(a);
                g.beam(f[0],y,f[2],f[0]+v*Math.cos(g.cam.yaw),y+r*Math.sin(a),f[2]+v*Math.sin(g.cam.yaw),.014,0xffddfaff,2);
            }
        }
        for (int i = flashes.size() - 1; i >= 0; i--) { double[] q = flashes.get(i); q[3] -= dt; if (q[3] <= 0) { flashes.remove(i); continue; } double k = q[3] / .25; g.light(q[0], q[1], q[2], 5 * k, 2.6 * k, .9 * k, 20); }
        for (int i = arcs.size() - 1; i >= 0; i--) { Object[] o = arcs.get(i); double t = (double) o[2] - dt; o[2] = t; if (t <= 0) { arcs.remove(i); continue; } double[] a = (double[]) o[0]; Random r = new Random((int) o[3] + (int) (t * 30)); double px = a[0], py = a[1], pz = a[2], l = Math.sqrt(Actor.sq(a[3] - a[0]) + Actor.sq(a[4] - a[1]) + Actor.sq(a[5] - a[2])); int n = Math.max(3, (int) (l * 1.6)); for (int k = 1; k <= n; k++) { double q = k / (double) n, j = k == n ? 0 : .22; double x = a[0] + (a[3] - a[0]) * q + r.nextGaussian() * j, y = a[1] + (a[4] - a[1]) * q + r.nextGaussian() * j, z = a[2] + (a[5] - a[2]) * q + r.nextGaussian() * j; g.beam(px, py, pz, x, y, z, .07, (int) o[1], 7); g.beam(px, py, pz, x, y, z, .025, 0xffffffff, 8); px = x; py = y; pz = z; } g.light(a[3], a[4], a[5], 2.4, 2, 4, 12); }
    }
}
