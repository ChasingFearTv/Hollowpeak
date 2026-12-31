package hp;

import static engine.anim.Motion.*;
import static hp.Key.*;
import static hp.Key.RIGHT;
import engine.anim.Q;
import engine.gfx.Fx;
import engine.phys.Mover;
import java.util.ArrayList;

/** The rider drives the mount's mover. Only one controller may steer a given horse. */
final class Riding {
    private final Player p;
    private final Game g;
    private Mob mount, left, right;
    private double cue, pause, pairTime, together, heading, lastStride;
    private int wins;
    private Key balance;

    Riding(Player player) { p = player; g = p.g; }
    Mob current() { return mount; }
    boolean mounted() { return mount != null; }

    private boolean food(Mob m, int id) {
        for (int f : Tame.love(m).food()) if (id == f) return true;
        return false;
    }

    String offer(Mob m, int id) {
        if (m.horse == null || m.slumber() > 0 || m.dead() || m instanceof Pet || id == Items.DROWSE) return null;
        if (m.horse.busy) return "Give the horses a moment";
        if (m.tame == null) return Tame.can(m) ? "[Use] Ride and balance through three bucks" : null;
        if (food(m, id) && m.hp() < m.max()) return "[Use] Feed " + m.name;
        if (p.crouch) return "[Use] Pat " + m.name;
        if (m.horse.young()) return "[Use] Pat " + m.name + "   (foal)";
        if (p.lock == m) return "[Use] Horse options" + (mate(m) == null ? "" : "   /   Breed");
        if (food(m, id)) return m.name + " is full    [Lock] Horse options";
        return "[Use] Ride " + m.name + "    [Lock] Horse options    [Crouch] + [Use] Pat";
    }

    void use(Mob m, int id) {
        if (m.horse.busy) return;
        if (m.tame == null) { ride(m); return; }
        if (p.crouch || m.horse.young() || food(m, id) && m.hp() < m.max()) {
            Tame.act(m, id);
            g.goal("pet");
        } else if (p.lock == m) options(m);
        else if (food(m, id)) g.toast(m.name + " is already healthy");
        else ride(m);
    }

    private Mob mate(Mob m) {
        if (left != null || !m.horse.ready(m)) return null;
        double best = 4.5;
        Mob near = null;
        for (Mob n : g.mobs) if (n != m && n.horse != null && n.horse.ready(n) &&
                Math.abs(m.y() - n.y()) < 1 && m.dist(n) < best) {
            near = n;
            best = m.dist(n);
        }
        return near;
    }

    private void options(Mob m) {
        Mob n = mate(m);
        var answers = new ArrayList<Choice.Answer>();
        answers.add(new Choice.Answer("Ride", "Take the reins and head out together.", null, Hud.TEAL, () -> ride(m)));
        if (n != null) answers.add(new Choice.Answer("Breed with " + n.name,
            "The foal will inherit traits from both horses.", null, Hud.GOLD, () -> pair(m, n)));
        answers.add(new Choice.Answer("Pat " + m.name, "Give your horse a little affection.", null, Hud.TEAL, m::pat));
        answers.add(new Choice.Answer("Leave", "Let the horses graze.", null, Hud.CREAM, null));
        String info = m.horse.rest > 0 ? "Resting after a foal. Ready again in " + (int)Math.ceil(m.horse.rest) + " seconds."
            : n == null ? "Bring another rested, tame adult close on level ground to breed."
            : n.name + " is nearby. Both horses are ready to breed.";
        g.menu.choice.ask(m, m.name, info, answers);
    }

    private void takeReins(Mob m) {
        m.horse.busy = true;
        m.target(null);
        m.m.vx(m.m.vz(0));
        m.q.act = 0;
        m.q.graze = m.q.rest = m.q.look = m.q.turn = 0;
        m.asleepNow(false);
    }

    private void release(Mob m) {
        m.horse.busy = false;
        m.q.buck = m.q.lean = m.q.bound = m.q.look = m.q.turn = 0;
        if (m.tame != null && m.tame.stay) {
            m.hx(m.x()); m.hy(m.y()); m.hz(m.z());
        }
    }

    private double seat(Mob m) {
        double pelvis = p.a.model.rig.get(p.a.model.rig.id("hips")).y;
        return 1.32 * m.model.scale * m.scale() - (pelvis - .15) * p.a.model.scale * p.a.scale();
    }

    private void ride(Mob m) {
        if (mount != null || m.dead() || !g.mobs.contains(m) || m.horse.busy || m.horse.young() ||
            m.dist(p.a) > 4.2 || p.a.dead() || m.slumber() > 0 || m.tame == null && !Tame.can(m)) return;
        if (left != null || (!p.a.m.ground() && Math.abs(p.a.m.vy()) > .3) || m.stun() > 0 || p.a.f.attack != null || p.a.f.dodge >= 0 || !m.m.ground() ||
            m.m.water() || m.m.lava() || g.fly || p.climbing || p.gliding || p.a.sitting()) {
            g.toast("Wait until you and the horse are settled on land");
            return;
        }
        if (!p.a.m.free(m.x(), m.y() + seat(m), m.z())) { g.toast("Too little headroom to ride here"); return; }
        takeReins(m);
        mount = m;
        lastStride = m.q.phase;
        p.lock = p.facing = p.remains = null;
        p.look = null;
        p.progress = 0;
        p.eating = -1;
        p.a.f.stopPlay();
        p.a.f.guard = p.a.f.aiming = p.a.f.travel.swim = p.a.f.travel.glide = p.a.f.travel.climb = false;
        p.sprinting = p.crouch = false;
        p.yaw = Actor.wrap(Math.PI - m.yaw());
        p.pitch = -.21;
        wins = 0;
        pause = .4;
        balance = null;
        g.sound.at("horse", m.x(), m.y() + 1, m.z(), .65, 1);
        sit();
    }

    private void sit() {
        Mover h = mount.m, a = p.a.m;
        a.x(h.x()); a.y(h.y() + seat(mount)); a.z(h.z());
        a.vx(h.vx()); a.vy(h.vy()); a.vz(h.vz());
        a.ground(h.ground()); a.fell(0);
        a.water(a.wall(a.lava(a.ladder(false)))); a.wet(0);
        p.a.yaw(mount.yaw());
    }

    private void dismount(boolean beside) {
        Mob h = mount;
        release(h);
        mount = null;
        p.progress = 0;
        p.prompt = null;
        p.sprinting = false;
        if (beside && !p.a.dead() && (h.m.ground() || Math.abs(h.m.vy()) < .1)) {
            place(p.a, h, h.yaw() + Math.PI / 2, h.m.w() + p.a.m.w() + .45);
            p.a.m.vx(p.a.m.vz(0));
        }
    }

    /** Search around the parent or mount for dry, unoccupied ground. */
    private boolean place(Actor a, Mob h, double start, double radius) {
        for (int i = 0; i < 16; i++) {
            double angle = start + i * Math.PI * .875;
            double x = h.x() + Math.sin(angle) * radius, z = h.z() + Math.cos(angle) * radius;
            double y = g.world.floor(x, h.y() + 1.1, z) + .04;
            if (Math.abs(y - h.y()) > 1.1 || !a.m.free(x, y, z) || g.space.medium(x, y + .12, z) != 0) continue;
            if (a != p.a && Math.hypot(x - p.a.x(), z - p.a.z()) < a.m.w() + p.a.m.w() + .2) continue;
            boolean blocked = false;
            for (Mob o : g.mobs) if (!o.dead() && Math.hypot(x - o.x(), z - o.z()) < a.m.w() + o.m.w() + .2) {
                blocked = true; break;
            }
            if (blocked) continue;
            a.m.x(x); a.m.y(y); a.m.z(z);
            a.m.ground(false);
            return true;
        }
        return false;
    }

    private void buck(double dt) {
        if (balance == null) {
            p.prompt = "Get ready to balance    " + wins + " / 3";
            if ((pause -= dt) > 0) return;
            balance = mount.rnd.nextBoolean() ? LEFT : RIGHT;
            cue = 1.8;
            g.sound.at("horse", mount.x(), mount.y() + 1, mount.z(), .45, 1.12);
        }
        cue -= dt;
        p.progress = Math.clamp(cue / 1.8, 0, 1);
        p.prompt = "Balance    " + (balance == LEFT ? "[Left]  Lean left" : "[Right]  Lean right") + "    " + (wins + 1) + " / 3";
        double t = (1.8 - cue) * Math.PI / .9;
        mount.q.buck = Math.sin(t) * Math.sin(t);
        mount.q.lean = (balance == LEFT ? -1 : 1) * mount.q.buck;
        if (cue <= 0 || (balance == LEFT ? RIGHT : LEFT).hit(g.win)) {
            dismount(true);
            g.toast("Bucked off! Ride again and tap the indicated direction");
        } else if (balance.hit(g.win)) {
            balance = null;
            pause = .45;
            p.progress = mount.q.lean = mount.q.buck = 0;
            g.sound.ui("click", .6, 1.1);
            if (++wins == 3) g.pets.win(mount);
        }
    }

    void update(double dt, boolean active) {
        Mob h = mount;
        if (h.dead() || p.a.dead() || !g.mobs.contains(h) || h.dist(p.a) > 4 || h.m.water() || h.m.lava() || h.stun() > 0) {
            dismount(false); return;
        }
        if (active && CROUCH.hit(g.win) && h.m.ground()) { dismount(true); return; }
        if (h.tame == null) {
            if (active) buck(dt);
            if (mount == null) return;
        } else {
            int id = p.held() == null ? 0 : p.held().id;
            boolean feed = food(h, id) && h.hp() < h.max();
            p.prompt = (feed ? "[Use] Feed    " : "") + "[Sprint] Gallop    [Jump] Jump    [Crouch] Dismount";
            if (active && feed && USE.hit(g.win)) Tame.act(h, id);
            double forward = active ? axis(FORWARD, BACK) : 0, side = active ? axis(RIGHT, LEFT) : 0;
            boolean moving = forward != 0 || side != 0;
            p.sprinting = moving && SPRINT.held(g.win);
            double speed = moving ? h.horse.speed * (p.sprinting ? 1 : .55) : 0;
            if (h.webbed() > 0 || h.frozen() > 0) speed *= .35;
            if (moving) {
                double angle = Math.PI - p.yaw - Math.atan2(side, forward);
                h.turnTo(angle, dt * (h.m.ground() ? 5 : 1.6));
                h.q.turn = Math.clamp(Actor.wrap(angle - h.yaw()), -1, 1);
                speed *= Math.max(0, Math.cos(angle - h.yaw()));
            } else h.q.turn = 0;
            h.steer(Math.sin(h.yaw()) * speed, Math.cos(h.yaw()) * speed, h.m.ground() ? 6 : .85, dt);
            if (active && JUMP.hit(g.win) && h.m.ground()) {
                h.m.vy(h.horse.jump);
                h.m.ground(false);
            }
        }
        double height = h.m.h();
        h.m.h(Math.max(height, seat(h) + p.a.m.h() + .12));
        h.physics(dt, 22);
        h.m.h(height);
        double phase = h.q.phase;
        if (h.m.ground() && h.q.speed > .8 && (phase < lastStride || lastStride < .5 && phase >= .5)) {
            g.sound.at(Harvest.stepSound(h.under(), h.m.wet() > .02), h.x(), h.y(), h.z(),
                p.sprinting ? .55 : .35, phase < .5 ? .78 : .91);
        }
        lastStride = phase;
        h.q.bound = h.m.ground() ? 0 : Math.clamp(h.m.vy() / 10, -1, 1);
        sit();
    }

    private int axis(Key plus, Key minus) { return (plus.held(g.win) ? 1 : 0) - (minus.held(g.win) ? 1 : 0); }

    double[] pose() {
        double[] c = rest();
        var q = mount.q;
        double stride = Math.min(1, q.speed / 9);
        double sway = Math.sin(q.phase * Math.PI * 2) * stride;
        double[] back = Q.rot(mount.pose.q[mount.model.rig.id("hips")], 0, .24, mount.model.quad.len * .5);
        double lift = mount.pose.root[1] + back[1] - .24;
        c[HY] = -.04 + Math.clamp(lift, -.13, .25) * mount.scale();
        c[HPIT] = .06 + .10 * stride + .16 * q.buck;
        c[CPIT] = .06 + .08 * q.bound;
        c[NPIT] = -.13 - .07 * stride;
        c[HROL] = .025 * sway + .18 * q.lean;
        double spread = Math.clamp(.36 * mount.scale() / (p.a.scale() * p.a.model.scale), .32, .48);
        c[FLX] = spread; c[FRX] = -spread;
        c[FLY] = c[FRY] = .24 + c[HY];
        c[FLZ] = c[FRZ] = .12;
        c[FLW] = .63; c[FRW] = -.63;
        c[FLP] = c[FRP] = .1;
        c[LX] = .17; c[RX] = -.17;
        c[LY] = c[RY] = 1.16 + c[HY];
        c[LZ] = c[RZ] = .39 + stride * .04;
        return c;
    }

    private void pair(Mob a, Mob b) {
        if (mount != null || a.dist(p.a) > 4.2 || !g.mobs.contains(a) || mate(a) != b) return;
        p.lock = null;
        left = a; right = b;
        takeReins(a); takeReins(b);
        pairTime = together = 0;
        heading = Math.atan2(b.z() - a.z(), a.x() - b.x());
        if (Math.abs(Actor.wrap(a.yaw() - heading)) > Math.PI / 2) {
            heading = Actor.wrap(heading + Math.PI);
            left = b; right = a;
        }
    }

    private void approach(Mob m, double x, double z, double side, double dt) {
        m.turnTo(heading, dt * 4.5);
        double offset = side * (.35 - .05 * Math.sin(together * 7)) * m.scale();
        double dx = x + Math.cos(heading) * offset - m.x(), dz = z - Math.sin(heading) * offset - m.z();
        double k = Math.min(4, 1.5 / Math.max(.01, Math.hypot(dx, dz)));
        m.steer(dx * k, dz * k, 12, dt);
        m.physics(dt, 22);
        m.q.lean = side * Math.sin(together * 7) * .58;
        m.q.look = -side * .44 * Math.min(1, together * 2);
    }

    private boolean interrupted(Mob m) {
        return m.dead() || !g.mobs.contains(m) || m.m.water() || m.m.lava() || m.stun() > 0 ||
            m.hurtBy() < pairTime || m.dist(p.a) > 10;
    }

    void companions(double dt) {
        if (p.a.dead() && mounted()) dismount(false);
        if (left == null) return;
        if (p.a.dead() || interrupted(left) || interrupted(right) || pairTime > 6) {
            endPair();
            g.toast("The horses need a quiet, open spot");
            return;
        }
        pairTime += dt;
        double x = (left.x() + right.x()) * .5, z = (left.z() + right.z()) * .5;
        approach(left, x, z, 1, dt);
        approach(right, x, z, -1, dt);
        // Rendering subframes can leave the mover a fraction above its contact plane.
        if (left.dist(right) > 1.04 || Math.abs(left.m.vy()) > .1 || Math.abs(right.m.vy()) > .1 ||
            Math.abs(Actor.wrap(left.yaw() - heading)) > .1 || Math.abs(Actor.wrap(right.yaw() - heading)) > .1) {
            together = 0;
            return;
        }
        if (together == 0) { Tame.hearts(left); Tame.hearts(right); }
        together += dt;
        if (together < 1.85 || !left.m.ground() || !right.m.ground()) return;
        Mob foal = Horse.foal(left, right);
        if (place(foal, left, heading + Math.PI * .5, 1.12)) {
            foal.hx(foal.x()); foal.hy(foal.y()); foal.hz(foal.z());
            foal.yaw(heading);
            Horse.beginRest(left, right);
            g.mobs.add(foal);
            g.pets.win(foal);
            g.goal("foal");
            g.fx.burst(Fx.STAR, 32, foal.x(), foal.y() + .38, foal.z(), .32, 1.7, .14, .85, 0xffffdb99, 4, -.4);
            g.sound.at("spell_soft", foal.x(), foal.y(), foal.z(), .8, 1.3);
        } else g.toast("The foal needs more room. Try an open field");
        endPair();
    }

    private void endPair() {
        release(left); release(right);
        left = right = null;
    }
}
