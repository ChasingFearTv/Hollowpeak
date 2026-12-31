package hp;

import static hp.Blocks.*;
import static org.lwjgl.glfw.GLFW.*;

import engine.anim.*;
import engine.combat.*;
import engine.core.Window;
import engine.gfx.*;
import java.util.*;

/** The person at the keyboard: movement, camera, harvesting, building by hand, and fighting. */
public final class Player {
    public final Game g; public final Actor a; final Riding riding; final Radial radial=new Radial(this); public final Bag bag = new Bag(36,true);
    public int slot; public double yaw, pitch = -.12, spawnX, spawnY, spawnZ;
    public double rush;
    public boolean first, sprinting, crouch, climbing, gliding; public Actor lock;
    /** What the crosshair rests on, and how far breaking it has come (0 to 1). */ public Space.Ray look; public double progress; public Mob facing;
    /** What the hero looks at: a kind of creature, a voxel as a number, or null. */ public Object seen() { return facing != null ? facing.kind : g.decor.facing != null ? g.decor.facing : look != null ? (Object) (look.v & 0xffff) : null; }
    /** Shape used when placing blocks by hand, see Build.SHAPES. */ public int shape;
    public double breath = 20, regen, eating = -1, combat; public String prompt;
    private double dist = 4, pivotY = Double.NaN, shoulder = .4, fovKick, coyote, jumpHeld, wallPush, holdL, placeT, stepUp, swingT, mantle, wx, wz, digT, lastFx, glideLock, sideStep, camX, camY, camZ; private int mx, my, mz = Integer.MIN_VALUE; private boolean heavyDone; private int swingId; private float kick; private double shakeAmt, bob;

    Player(Game g, double x, double y, double z) { this.g = g; riding = new Riding(this); a = new Actor(g, Actor.Kind.HERO, x, y, z); hands = new Hands(this); first = g.opt != null && g.opt.first; growth = new Growth(g); lore = new Lore(g); perks = new Perks(g); perks.lore = lore; a.yaw(Math.PI); a.looks(new Person()); starter(); spawnX = x; spawnY = y; spawnZ = z; }
    /** Plain travelling clothes to begin with. */ private void starter() { int[] made = {-1, 0, 1, 2, 1, -1}, dye = {0, 0x2f8a94, 0x5e4c3e, -1, 0xa83a32, -1}; for (Wear.Slot k : Wear.Slot.values()) { int i = k.ordinal(); if (made[i] < 0) continue; Wear w = new Wear(k, made[i], k == Wear.Slot.CLOAK ? Rarity.UNCOMMON : Rarity.COMMON, Wear.Boon.NONE); w.dye = dye[i]; a.worn[i] = w; } }
    public Items.Stack held() { return bag.s[slot]; }
    public Items.Tool tool() { Items.Stack s = held(); return s == null ? null : s.tool; }
    void shake(double v) { if (g.opt.shake) shakeAmt = Math.min(1, shakeAmt + v); }

    /** One frame of control. active is false while a menu is open; the body keeps moving and animating. */
    public final Morph morph=new Morph(this);
    int arrow=Items.ARROW;
    double drawTime;
    private void bow(double dt) {
        if(Key.USE.hit(g.win)) arrow=arrow==Items.VENOM_ARROW?Items.ARROW:arrow+1;
        for(int i=0;i<4 && !g.creative && bag.count(arrow)==0;i++)
            arrow=arrow==Items.VENOM_ARROW?Items.ARROW:arrow+1;
        prompt=Items.DEF[arrow].name()+"  "+(g.creative?"":bag.count(arrow))+"    "+
            (drawTime>0?"Draw "+(int)(100*drawTime)+"%":"Hold Attack to draw   Use to change tip");
        if(Key.ATTACK.held(g.win)) drawTime=Math.min(1,drawTime+dt*1.25);
        else if(drawTime>0) {
            if(g.creative || bag.take(arrow,1)) {
                g.arrow(a,aimPoint(90),arrow,drawTime);
                a.f.play("loose",Style.CASTUP,Motion.UPPER,2.5);
            } else g.toast("Out of arrows");
            drawTime=0;
        }
    }
    void update(double dt, boolean active) {
        if(g.creative) replenish();
        morph.tick(dt);
        if(!active || held()==null || held().id!=Items.BOW || a.dead() || a.stun()>0 || g.build.on || climbing) drawTime=0;
        Window w = g.win; Fighter f = a.f; Mover3 in = new Mover3(); prompt = null; a.stun(Math.max(0,a.stun()-dt)); riding.companions(dt); if (a.dead()) { radial.update(dt,false); a.animate(dt); return; }
        if (a.dead()) pullT = -1; else { int wind = charm(Charm.RENEWAL), owl = charm(Charm.OWL), ward = charm(Charm.FIREWARD); if (wind > 0 && a.hp() < a.max() / 3) a.hp(Math.min(a.max() / 3, a.hp() + dt * wind * .6)); if (ward > 0 && a.burning() > 0) a.burning(a.burning() - dt * Math.min(2, ward * .3)); if (owl > 0 && g.darkAt(a)) g.light(a.m.x(), a.m.y() + 1.9, a.m.z(), .26 * owl, .32 * owl, .24 * owl, 9 + 4 * owl); growth.walked(a.m, dt); }
        mend += dt; if (mend > 5) { mend = 0; clothes(); for (Items.Stack q : bag.s) if (q != null && q.tool != null && q.tool.used > 0) { if (Materials.mends(q.tool)) q.tool.used--; if (a.burning() > 0 && q.tool == tool() && Materials.burns(q.tool)) wear(q.tool, 8); } }
        Items.Stack h = held(); Items.Tool t = tool(); if (a.tool != t) { a.hold(t); eating = -1; g.sound.ui("click", .25, .8); } pair(t); Gun gun = t == null ? null : t.weapon.gun;
        boolean building = g.build.on, wantAim = !morph.active() && active && gun != null && Key.USE.held(w) && !building; boolean melee = t != null && gun == null; combat = Math.max(0, combat - dt);
        boolean wheel=radial.update(dt, active && !building);
        if(wheel) active=false;
        if (active) look(w, wantAim && !riding.mounted(), dt); magic(dt, active); trinkets.update(dt);
        if (riding.mounted()) {
            if (active) views(w);
            riding.update(dt, active);
            a.animate(dt); body(dt); camera(dt, false, false);
            return;
        }
        double ix = 0, iz = 0; if (active) { ix = (Key.RIGHT.held(w) ? 1 : 0) - (Key.LEFT.held(w) ? 1 : 0); iz = (Key.FORWARD.held(w) ? 1 : 0) - (Key.BACK.held(w) ? 1 : 0); } if (g.ease.onward(active)) iz = 1; double il = Math.hypot(ix, iz); if (il > 1) { ix /= il; iz /= il; }
        double fx = Math.sin(yaw), fz = -Math.cos(yaw), rx = Math.cos(yaw), rz = Math.sin(yaw); in.x = fx * iz + rx * ix; in.z = fz * iz + rz * ix; in.on = il > 0;
        if (active && !morph.active()) views(w); if (active && Key.DECOR.hit(w) && boat == null && !building) g.decor.toggle();
        if (active && Key.STYLE.hit(w) && t != null && gun == null && !building) { if(Key.CROUCH.held(w) && light(t)) {
            paired=!paired; pair(t);
            g.toast(!paired?"Single weapon":a.second==null?"Dual wield on. Put a light weapon in the next slot and remove your shield":"Dual wielding "+a.second.name);
        } else if(a.second!=null) g.toast("Sneak and change style to stop dual wielding");
        else {t.weapon.nextStyle(); f.flow.change(); g.style(t.weapon.style());} } else if (active && Key.STYLE.hit(w) && gun == null && !building) { f.weapon.nextStyle(); f.flow.change(); g.style(f.weapon.style()); }
        if (active && Key.LOCK.hit(w) && !building) lockOn(); g.ease.update(dt, active); if (active && Key.PICK.hit(w) && !building && look != null) pick(what(look.v)); held(dt);
        crouch = active && Key.CROUCH.held(w) && !a.f.travel.swim; f.travel.crouch += ((crouch ? 1 : 0) - f.travel.crouch) * Math.min(1, dt * 12);
        boolean can = f.stamina > 1 && f.tired <= 0; sprinting = active && Key.SPRINT.held(w) && in.on && can && !wantAim && !crouch && f.attack == null && !f.guard; if (sprinting && !g.creative) f.stamina -= dt * (26 * f.recover + 6 * perks.less(Perk.Bonus.SPRINT)); // the fighter wins back 26 a second and more, so running costs 6
        travel(in, active, dt, wantAim, building);
        target(); if(morph.active()) { f.guard=f.aiming=false; progress=0; if(active) morph.control(); } else if (boat != null) { progress = 0; f.guard = f.aiming = false; } else if (active) { if (building) { progress = 0; f.guard = false; f.aiming = false; } else if (g.decor.control(true)) { progress = 0; f.guard = f.aiming = false; if (f.playing("dig")) f.stopPlay(); if (eating >= 0) { eating = -1; f.stopPlay(); } } else if(h!=null && h.id==Items.BOW && !riding.mounted() && !climbing && a.stun()<=0) bow(dt); else hands(h, t, gun, melee, wantAim, dt); } else { progress = 0; f.guard = f.aiming = false; }
        if (gun != null) { int ammo = t.type == Items.Type.SCATTER ? Items.SHELLS : Items.SHOT; int spare = g.creative ? 999 : bag.count(ammo), used = gun.reloadStep(dt * (1 + perks.of(Perk.Bonus.RELOAD)), spare); if (used > 0 && !g.creative) bag.take(ammo, used); }
        if (riding.mounted()) { a.animate(dt); body(dt); camera(dt, false, false); return; }
        face(in, wantAim, building, dt); if(!morph.active()) { a.strikes(g.mobs); reap(); } a.animate(dt); steps(dt); body(dt); camera(dt, wantAim, building);
    }
    private static final class Mover3 { double x, z; boolean on; }

    private void look(Window w, boolean aim, double dt) {
        double s = g.opt.sensitivity * .0021 * (aim ? .55 : 1); yaw += w.dx * s * (lock != null ? .3 : 1); flick = flick * Math.exp(-dt * 7) + w.dx; pitch -= w.dy * s * (g.opt.invertY ? -1 : 1); pitch = Math.max(-1.5, Math.min(1.5, pitch)); yaw = Actor.wrap(yaw);
        if (lock != null) { double dx = lock.m.x() - a.m.x(), dz = lock.m.z() - a.m.z(), hd = Math.hypot(dx, dz), dy = lock.m.y() + lock.m.h() * .5 - a.m.y() - 1.6, want = Math.atan2(dx, -dz), p = Math.atan2(dy, Math.max(.6, hd)) - (first ? 0 : .10), k = (1 - Math.exp(-dt * 9)) * Math.max(0, Math.min(1, (hd - .3) / .8)); yaw = Actor.wrap(yaw + Actor.wrap(want - yaw) * k); pitch += (Math.max(-1.1, Math.min(1.1, p)) - pitch) * k; }
        if (g.build.on) return; double wh = Key.turn(w); if(morph.active()) { if(wh!=0) morph.change((int)Math.signum(wh)); return; } if (wh != 0 && !g.decor.on && !Key.ZOOM.held(w)) { slot = Math.floorMod(slot - (int) Math.signum(wh), 9); progress = 0; } for (int i = 0; i < 9; i++) if (Key.slot(i).hit(w)) { slot = i; progress = 0; }
        if (Key.DROP.hit(w) && held() != null) { Items.Stack h = held(), d = h.copy(Key.WHOLE.held(w) ? h.n : 1); h.n -= d.n; if (h.tool != null) d.tool = h.tool; if (h.n <= 0) bag.s[slot] = null; double cx = Math.sin(yaw) * Math.cos(pitch), cz = -Math.cos(yaw) * Math.cos(pitch); Game.Drop o = g.drop(d, a.m.x() + cx * .4, a.m.y() + 1.2, a.m.z() + cz * .4, cx * 5, 2 + Math.sin(pitch) * 3, cz * 5); o.age(-1.2); }
    }
    // ------------------------------------------------------------ holding on to somebody
    /** How far the mouse was just thrown to one side: with somebody locked it moves on to the next one there. */ private double flick, flickRest;
    boolean lockedFoe() { return lock instanceof Mob m && m.fair() && !m.civil() && !(Tame.own(m)) && (m.foe() || m.target() == a); }
    /** Foes gold, people green, companions pink, animals white. */ int lockTint() { return lockedFoe() ? 0xffffd860 : Tame.own(lock) ? 0xffff9ec4 : lock instanceof Mob m && m.civil() ? 0xff8ff0b0 : 0xfff4f0e0; }
    private void lockOn() { if (lock != null) { lock = null; return; } lock = facing != null ? facing : choose(0); if (lock != null) g.sound.ui("lock", .5, 1); else g.toast("Nobody near to lock on to"); }
    /** Whoever the hero most likely means: close to the middle of the view, and near; those who attack come first. side: 0 anybody, -1 or 1 only those left or right of the one who is locked. */
    private Mob choose(int side) { Mob best = null; double bq = 1e9; for (Mob m : g.mobs) { if (m.dead() || m == lock) continue; double d = m.dist(a); if (d > 22) continue; double off = Actor.wrap(Math.atan2(m.m.x() - a.m.x(), -(m.m.z() - a.m.z())) - yaw); boolean angry = m.target() == a && m.fair(); if (side != 0 ? off * side < .04 || Math.abs(off) > 1.5 : Math.abs(off) > .9 && !angry) continue; double q = d * .5 + Math.abs(off) * 14 - (angry ? 7 : m.foe() ? 3 : 0); if (q < bq && open(m)) { bq = q; best = m; } } return best; }
    /** Nothing solid stands between the hero and somebody. */ private boolean open(Actor m) { double hx = a.m.x(), hy = a.m.y() + 1.5, hz = a.m.z(), dx = m.m.x() - hx, dy = m.m.y() + m.m.h() * .7 - hy, dz = m.m.z() - hz, l = Math.sqrt(dx * dx + dy * dy + dz * dz); if (l < .3) return true; Space.Ray r = g.space.ray(hx, hy, hz, dx / l, dy / l, dz / l, l, false); return r == null || r.t > l - m.m.w() - .3; }
    private void held(double dt) { flickRest -= dt; if (lock == null) return; if (lock.dead() || lock instanceof Mob m && !g.mobs.contains(m) || lock.dist(a) > 26) { boolean fight = lock.dead() && a.hurtBy() < 8; lock = null; if (fight) for (Mob m : g.mobs) if (!m.dead() && m.target() == a && m.fair() && m.dist(a) < 12 && (lock == null || m.dist(a) < lock.dist(a))) lock = m; return; } if (Math.abs(flick) > 260 && flickRest <= 0) { Mob n = choose(flick > 0 ? 1 : -1); flick = 0; flickRest = .35; if (n != null) { lock = n; g.sound.ui("lock", .4, 1.15); } } }
    private void pick(int id) { if (id >= T_OAK && id <= T_CHERRY) id += LOG_OAK - T_OAK; if (!Items.placeable(id)) return; for (int i = 0; i < 36; i++) if (bag.s[i] != null && bag.s[i].id == id) { if (i < 9) slot = i; else { Items.Stack q = bag.s[slot]; bag.s[slot] = bag.s[i]; bag.s[i] = q; } return; } if (g.creative) bag.s[slot] = new Items.Stack(id, 99); }

    // ------------------------------------------------------------ getting around
    private void travel(Mover3 in, boolean active, double dt, boolean aim, boolean building) {
        engine.phys.Mover m = a.m; Fighter f = a.f; Motion.Travel t = f.travel; Window w = g.win; boolean jump = active && Key.JUMP.hit(w), hold = active && Key.JUMP.held(w); coyote = m.ground() ? .12 : coyote - dt; stepUp -= dt; mantle -= dt; glideLock -= dt; double fx = Math.sin(a.yaw()), fz = Math.cos(a.yaw()), size = 1;
        if (g.fly) { double s = sprinting ? 22 : 10; a.steer(in.x * s, in.z * s, 9, dt); m.vy(m.vy() + ((hold ? s * .7 : crouch ? -s * .7 : 0) - m.vy()) * Math.min(1, dt * 9)); t.swim = t.climb = t.glide = climbing = gliding = false; a.physics(dt, 0); return; }
        if (a.seat != null) { // sitting
            t.swim = t.climb = t.glide = climbing = gliding = sprinting = false; if (a.sitting()) { prompt = "[Jump]: get up   [Sprint]: let time pass"; if (active && (Key.JUMP.hit(w) || Key.CROUCH.hit(w) || Key.FORWARD.hit(w) || Key.BACK.hit(w)) || f.attack != null || a.hurtBy() < .2) a.stand(); else { a.hp(Math.min(a.max(), a.hp() + dt * .4)); boolean calm = true; for (Mob o : g.mobs) if (!o.dead() && o.foe() && o.dist(a) < 16) { calm = false; break; } if (active && Key.SPRINT.held(w)) { if (calm) g.hurry = Math.min(1, g.hurry + dt); else prompt = "Not while enemies are near"; } } } a.physics(dt, 0); return;
        }
        // water
        if (boat != null) { // at the tiller
            boolean up = active && Key.FORWARD.held(w), down = active && Key.BACK.held(w); double turn = active ? (Key.LEFT.held(w) ? 1 : 0) - (Key.RIGHT.held(w) ? 1 : 0) : 0; boat.update(g, dt, turn, up ? 1 : down ? -1 : 0, active && Key.SPRINT.held(w), true);
            double bs = Math.sin(boat.yaw), bc = Math.cos(boat.yaw); m.x(boat.x - bs * .72); m.z(boat.z - bc * .72); m.y(boat.y + .02); m.vx(bs * boat.speed); m.vz(bc * boat.speed); m.vy(0); m.ground(true); m.wet(0); a.yaw(boat.yaw); t.swim = t.climb = t.glide = climbing = gliding = false; sprinting = false; f.travel.crouch = 1; breath = 20; yaw = Actor.wrap(yaw - Actor.wrap(boat.yaw - boatYaw) * .0); if (Math.abs(boat.speed) > 3) goalBoat(); boatYaw = boat.yaw;
            prompt = g.hints > 0 && boat.sail < .3 ? "[Forward]/[Back]: row   [Left]/[Right]: steer   [Sprint]: set the sail   [Jump]: leave" : null; if (active && Key.JUMP.hit(w)) leave(); return;
        }
        boolean swim = t.swim ? m.wet() > .35 : m.wet() > .55; if (swim != t.swim) { if (swim) { g.sound.at("splash", m.x(), m.y() + 1, m.z(), Math.min(1, .25 + Math.abs(m.vy()) / 14), 1); g.fx.upright("Splash", m.x(), m.y() + 1.5, m.z(), 1.1, .75, 0xe0e4f4fa, .6); g.fx.burst(Fx.SPARK, 24, m.x(), m.y() + 1.2, m.z(), .4, 3, .12, .6, 0xffcfeef8, .7, 9); } t.swim = swim; f.flow.change(); climbing = gliding = false; }
        boolean headUnder = g.space.medium(m.x(), m.y() + m.h() * .9, m.z()) == 1; breath = headUnder ? Math.max(-1, breath - dt / (1 + 2 * perks.of(Perk.Bonus.SWIM) + Charm.GILLS.part(charm(Charm.GILLS)))) : Math.min(20, breath + dt * 8); if (breath < 0) { breath = 1; Actor.Blow b = new Actor.Blow(); b.why = "DROWN"; b.damage = 2; b.push = 0; a.take(b); }
        if (swim) { t.climb = t.glide = false; double s = (f.dodge >= 0 ? 6.5 : sprinting ? 4.8 : 3.1) * (1 + perks.of(Perk.Bonus.SWIM)); a.steer(in.x * s, in.z * s, 4, dt); double up = hold ? 2.7 : crouch || active && Key.CROUCH.held(w) ? -2.8 : m.wet() > .95 ? 1.0 : m.wet() > .6 ? .35 : -.5; m.vy(m.vy() + (up - m.vy()) * Math.min(1, dt * 5)); if (hold && m.wall() && m.wet() < .95) m.vy(7.2); a.physics(dt, 0); return; }
        // pulling oneself up over an edge
        if (pullT >= 0) { pullT += dt; double s = Math.min(1, pullT / pullFor), up = Motion.ss(0, .64, s), on = Motion.ss(.46, .96, s); m.x(pull[0] + (pull[3] - pull[0]) * on); m.z(pull[2] + (pull[5] - pull[2]) * on); m.y(pull[1] + (pull[4] - pull[1]) * up); m.vx(m.vy(m.vz(0))); m.fell(0); t.climb = s < .3; t.glide = false; if (s >= 1) { pullT = -1; m.vx(wx * 1.2); m.vz(wz * 1.2); m.ground(true); coyote = .12; wallPush = 0; f.flow.change(); g.sound.at(Harvest.stepSound(under(), false), m.x(), m.y(), m.z(), .6, .9); } return; }
        // climbing cliffs and ladders
        boolean pushing = in.on && m.wall() && in.x * m.wallX() + in.z * m.wallZ() > .5, near = !pushing && in.on && !climbing && g.world.solidAt(m.x() + in.x * .55, m.y() + .9, m.z() + in.z * .55); if (near) { int v = g.world.get((int) Math.floor(m.x() + in.x * .55), (int) Math.floor(m.y() + .9), (int) Math.floor(m.z() + in.z * .55)); wx = in.x; wz = in.z; if (CUBIC) { if (Math.abs(in.x) > Math.abs(in.z) == g.world.solidAt(m.x() + Math.signum(in.x) * .5, m.y() + .9, m.z()) || !g.world.solidAt(m.x(), m.y() + .9, m.z() + Math.signum(in.z) * .5)) wz = 0; else wx = 0; } else if (smooth(v)) { double[] n = g.space.normal(m.x() + in.x * .45, m.y() + .9, m.z() + in.z * .45); if (n[0] * in.x + n[2] * in.z < -.1) { wx = -n[0]; wz = -n[2]; } } norm(); wallPush = Math.min(1, wallPush + dt); } else if (pushing) { wallPush = Math.min(1, wallPush + dt); wx = m.wallX(); wz = m.wallZ(); } else wallPush = in.on ? Math.max(0, wallPush - dt * .6) : 0; /* rough cliffs touch only now and then */ if (!climbing && active && f.attack == null && f.dodge < 0 && !crouch) { boolean cliff = wallPush > 0 && (!m.ground() && wallPush > .06 || wallPush > .24 && !blockWall()) && f.stamina > 12 && f.tired <= 0 && in.x * wx + in.z * wz > .4 && solidW(.9, 1.0) && solidW(1.3, 1.5) && !walkable(); if (cliff || m.ladder() && in.on && (pushing || !m.ground())) { climbing = true; gliding = false; if (m.ladder()) { wx = pushing ? m.wallX() : fx; wz = pushing ? m.wallZ() : fz; } norm(); f.flow.change(); } }
        if (climbing) {
            double iz = active ? (Key.FORWARD.held(w) ? 1 : 0) - (Key.BACK.held(w) ? 1 : 0) : 0, ix = active ? (Key.RIGHT.held(w) ? 1 : 0) - (Key.LEFT.held(w) ? 1 : 0) : 0; if (m.wall()) { wx += (m.wallX() - wx) * Math.min(1, dt * 10); wz += (m.wallZ() - wz) * Math.min(1, dt * 10); norm(); } a.turnTo(Math.atan2(wx, wz), dt * 12); double boost = mantle > 0 ? 2.6 : 1; m.vx(wx * 1.6 + -wz * ix * 1.7); m.vz(wz * 1.6 + wx * ix * 1.7); m.vy(iz * 2.0 * boost); boolean top = !solidW(.8, 1.15), low = solidW(.6, .25) || solidW(.7, .6); if (!g.creative && !m.ladder()) f.stamina -= dt * (26 + (il(ix, iz) ? 6.5 * perks.less(Perk.Bonus.CLIMB) : 0));
            if ((iz > 0 || jump && iz == 0) && edge(m.ladder() ? 1.3 : 1.95)) return;
            if (jump && f.stamina > 15) { if (iz < 0) { climbing = false; m.vx(-wx * 5); m.vz(-wz * 5); m.vy(5); } else { mantle = .32; if (!g.creative) f.stamina -= 13 * perks.less(Perk.Bonus.CLIMB); g.sound.at("step_stone", m.x(), m.y(), m.z(), .6, .8); } }
            if (top && low && iz >= 0 && !m.ladder()) { climbing = false; m.vy(5.6); m.vx(wx * 2.8); m.vz(wz * 2.8); mantle = 0; } else if (!m.ladder() && !low && top) climbing = false; else if (crouch && !m.ladder() || f.stamina <= 0 && !m.ladder() && !g.creative) { climbing = false; if (f.stamina <= 0) f.tired = 1.2; } else if (m.ground() && iz < 0 || m.ground() && walkable() && !m.ladder()) climbing = false; else if (m.ladder() && top && !low && iz > 0) { m.vy(5); climbing = false; }
            t.climb = climbing; if (!climbing) f.flow.change(); a.physics(dt, 0); return;
        } t.climb = false;
        // gliding
        if (m.ground()) airStep = false; else if (jump && !gliding && !airStep && coyote <= 0 && m.vy() < 6 && perks.has(Perk.AIR_STEP) && f.dodge < 0) { airStep = true; jump = false; m.vy(7.6); g.sound.at("bigswing", m.x(), m.y(), m.z(), .35, 1.8); g.fx.add(Fx.RING, m.x(), m.y(), m.z(), 0, -.4, 0, .7, .35, 0xffcfe8ff, 2, 0, 0); g.fx.burst(Fx.PUFF, 8, m.x(), m.y(), m.z(), .2, 1.4, .3, .4, 0x80ffffff, 1, 0); }
        if (gliding && (m.ground() || crouch || f.stamina <= 0 && !g.creative)) { gliding = false; glideLock = .3; f.flow.change(); } if (jump && !m.ground() && coyote <= 0 && m.vy() < 4) { if (gliding) { gliding = false; f.flow.change(); } else if (glideLock <= 0 && (g.creative || bag.count(Items.GLIDER) > 0)) { gliding = true; f.flow.change(); g.goal("glide"); g.sound.at("bigswing", m.x(), m.y() + 2, m.z(), .6, .7); jump = false; } }
        t.glide = gliding; if (gliding) { double s = 8.6; double lift = g.world.main.isles.lift(m.x(), m.y(), m.z()), idle = lift > .5 ? 0 : 3; double tx = in.on ? in.x * s : fx * idle, tz = in.on ? in.z * s : fz * idle; a.steer(tx, tz, 1.5, dt); m.vy(m.vy() + ((lift > .5 ? lift : -1.75) - m.vy()) * Math.min(1, dt * (lift > .5 ? 2.2 : 4.5))); if (!g.creative && lift <= .5) f.stamina -= dt * (26 + 3.5 * perks.less(Perk.Bonus.GLIDE)); a.physics(dt, 0); return; }
        // on foot
        double s = f.guard || aim ? 2.3 : crouch ? 2.0 : sprinting ? a.kind.run * 1.12 : a.kind.walk; if (eating >= 0) s *= .55; if (f.dodge >= 0) a.webbed(0); if (a.webbed() > 0) s *= .35; s *= Skill.feet(stats) * perks.feet() * (wears(Wear.Boon.SWIFT) ? 1.08 : 1) * (1 - Math.min(.3, load * .8)); if (f.dodge >= 0) { double d = f.drive(); m.vx(dodgeX * d); m.vz(dodgeZ * d); } else if (f.attack != null && m.ground()) { double d = f.drive(); if (d > 0) { double k = lock != null && lock.dist(a) < 1.1 + lock.m.w() ? .15 : 1; a.steer(fx * d * k, fz * d * k, 16, dt); } else a.steer(in.x * s * (f.attack.heavy ? .1 : .38), in.z * s * (f.attack.heavy ? .1 : .38), 10, dt); } else if (m.ground()) a.steer(in.x * s, in.z * s, in.on ? 13 : 15, dt); else a.steer(in.x * Math.max(s, 3.6), in.z * Math.max(s, 3.6), in.on ? 2.6 : .5, dt);
        if (active && Key.DODGE.hit(w) && m.ground()) { boolean side = lock != null && in.on && Math.abs(in.x * Math.sin(yaw) - in.z * Math.cos(yaw)) < .5; if (f.dodge(!side)) { double l = Math.hypot(in.x, in.z); dodgeX = l > 0 ? in.x / l : -fx; dodgeZ = l > 0 ? in.z / l : -fz; eating = -1; if (!side) a.yaw(Math.atan2(dodgeX, dodgeZ)); g.sound.at("swing", m.x(), m.y() + .6, m.z(), .4, .7); } }
        if (jump && (m.ground() || coyote > 0) && f.dodge < 0) { m.vy(8 * Math.sqrt(1 + perks.of(Perk.Bonus.JUMP) + Charm.LEAP.part(charm(Charm.LEAP)))); m.ground(false); coyote = 0; g.sound.at(Harvest.stepSound(under(), m.wet() > .02), m.x(), m.y(), m.z(), .5, .8); if (g.rnd.nextInt(3) == 0 && a.person.voiceSet == 0) g.sound.at("jump" + a.sex(), m.x(), m.y() + 1.5, m.z(), .5, a.pitch()); g.jumped = true; } else if (g.opt.autoJump && pushing && m.ground() && wallPush > .09 && stepUp < 0 && blockWall() && step(1.05)) { m.vy(7.2); m.ground(false); stepUp = .35; }
        a.physics(dt, m.vy() > 0 && !hold && !m.ground() && stepUp < 0 ? 30 : 22);
    }
    /** The boat the player is in, or null. */ public Boat boat; private double boatYaw; private void goalBoat() { g.goal("sail"); }
    /** Steps out of the boat, onto the shore when there is one within reach. */
    public void leave() { Boat b = boat; boat = null; engine.phys.Mover m = a.m; for (double r = 1.4; r < 4; r += .6) for (int i = 0; i < 12; i++) { double q = b.yaw + i * .5236, x = b.x + Math.sin(q) * r, z = b.z + Math.cos(q) * r, y = g.world.floor(x, b.y + 2.4, z); if (y > b.y - .1 && y < b.y + 2.2 && Boat.water(g, x, z) <= y && m.free(x, y + .05, z)) { m.x(x); m.y(y + .05); m.z(z); m.vx(m.vz(0)); return; } } m.y(b.y + .5); m.vy(5); m.vx(Math.cos(b.yaw) * 2.5); m.vz(-Math.sin(b.yaw) * 2.5); m.ground(false); }
    /** The boat in front of the player. */ private Boat boatNear() { double fx = Math.sin(yaw), fz = -Math.cos(yaw); for (Boat b : g.boats) { double dx = b.x - a.m.x(), dz = b.z - a.m.z(), d = Math.hypot(dx, dz); if (d < 5.2 && Math.abs(b.y - a.m.y()) < 2.6 && (d < 1.6 || (dx * fx + dz * fz) / d > .3)) return b; } return null; }
    /** Launches a boat on the water the player looks at. */
    private boolean launch() { double cx = Math.sin(yaw) * Math.cos(pitch), cy = Math.sin(pitch), cz = -Math.cos(yaw) * Math.cos(pitch); for (double t = 1; t < 9; t += .25) { double x = a.m.x() + cx * t, y = a.m.y() + 1.5 + cy * t, z = a.m.z() + cz * t, l = Boat.water(g, x, z); if (l > 0 && y <= l + .1) { double s = Math.max(Math.min(t, 3.4), 2.2), X = a.m.x() + Math.sin(yaw) * s, Z = a.m.z() - Math.cos(yaw) * s; if (Boat.water(g, X, Z) <= 0) { X = x; Z = z; } Boat b = new Boat(X, Z, Math.atan2(Math.sin(yaw), -Math.cos(yaw))); b.y = l; g.boats.add(b); g.sound.at("splash", X, l, Z, .7, .8); return true; } } return false; }
    /** The second jump of this flight is used up. */ private boolean airStep; private double dodgeX, dodgeZ = 1; private static boolean il(double x, double z) { return x != 0 || z != 0; } private void norm() { double l = Math.hypot(wx, wz); if (l > 1e-6) { wx /= l; wz /= l; } else { wx = Math.sin(a.yaw()); wz = Math.cos(a.yaw()); } }
    private double pullT = -1, pullFor; private double[] pull;
    /** Looks for an edge within reach of the hands with room to stand on it, and begins to pull the hero up over it. The last bit takes no strength that is not there. */
    private boolean edge(double reach) {
        engine.phys.Mover m = a.m; for (double d = .55; d < 1.2; d += .15) { double x = m.x() + wx * d, z = m.z() + wz * d; if (g.world.solidAt(x, m.y() + reach + .35, z)) continue; double y = g.world.floor(x, m.y() + reach + .3, z), h = y - m.y(); if (h < .15 || h > reach || !m.free(x, y + .06, z) || !m.free(m.x(), y + .06, m.z())) continue;
            pull = new double[]{m.x(), m.y(), m.z(), x, y + .03, z}; pullT = 0; pullFor = .40 + .17 * h; climbing = false; mantle = 0; Fighter f = a.f; f.play("pull", Style.PULL, Motion.ALL, .72 / pullFor); f.travel.climb = true; a.yaw(Math.atan2(wx, wz)); g.sound.at("cloth", m.x(), m.y() + 1, m.z(), .5, 1); return true; } return false;
    }
    /** Smooth ground ahead that can simply be walked up is not a cliff. */ private boolean walkable() { if (CUBIC) return !solidW(.6, 1.4); int v = g.world.get((int) Math.floor(a.m.x() + wx * .6), (int) Math.floor(a.m.y() + .9), (int) Math.floor(a.m.z() + wz * .6)); if (!smooth(v)) return false; double[] n = g.space.normal(a.m.x() + wx * .5, a.m.y() + .9, a.m.z() + wz * .5); return n[1] > .54; }
    private boolean solidW(double ahead, double up) { return g.world.solidAt(a.m.x() + wx * ahead, a.m.y() + up, a.m.z() + wz * ahead); }
    /** Is the wall in front made of building blocks rather than rock? */ private boolean blockWall() { int v = g.world.get((int) Math.floor(a.m.x() + a.m.wallX() * .5), (int) Math.floor(a.m.y() + .7), (int) Math.floor(a.m.z() + a.m.wallZ() * .5)); return (v & 255) != 0 && !smooth(v); } private boolean step(double h) { double x = a.m.x() + a.m.wallX() * .25, z = a.m.z() + a.m.wallZ() * .25; return a.m.free(x, a.m.y() + h, z) && a.m.free(a.m.x(), a.m.y() + h, a.m.z()); }

    private void face(Mover3 in, boolean aim, boolean building, double dt) {
        Fighter f = a.f; double cam = Math.atan2(Math.sin(yaw), -Math.cos(yaw)); if (climbing) return; boolean hold = aim || f.guard || first || progress > 0 || building && !in.on || shooting > 0 || eating >= 0; shooting -= dt;
        if (f.dodge >= 0) { if (f.rolling()) a.turnTo(Math.atan2(dodgeX, dodgeZ), dt * 20); else a.turnTo(cam, dt * 14); } else if (f.attack != null) { if (f.time < f.attack.to) a.turnTo(aimFor(in, cam), dt * (f.time < f.attack.from ? 16 : 3)); } else if (hold || lock != null) { Mob b = f.guard && lock == null && !first ? near(cam, 4.5, 2.2) : null; a.turnTo(lock != null ? a.yawTo(lock.m.x(), lock.m.z()) : b != null && b.foe() ? a.yawTo(b.m.x(), b.m.z()) : cam, dt * (first ? 40 : 15)); } else if (in.on) { double want = Math.atan2(in.x, in.z), d = Actor.wrap(want - a.yaw()); f.travel.turn += (Math.max(-1, Math.min(1, d * 1.6)) - f.travel.turn) * Math.min(1, dt * 9); a.turnTo(want, dt * (a.m.ground() ? 11 : gliding ? 2.6 : 5)); return; } f.travel.turn *= Math.exp(-dt * 8);
    }
    /** Attacks lean towards the enemy the player most likely means. */
    private double aimFor(Mover3 in, double cam) { if (lock != null) return a.yawTo(lock.m.x(), lock.m.z()); double base = in.on ? Math.atan2(in.x, in.z) : cam; Mob b = near(base, 4.2, 1.1); return b == null ? base : a.yawTo(b.m.x(), b.m.z()); }
    /** An animal or foe close to where the crosshair points: a click beside something small is meant for it, not for the ground below. */
    private Mob game() { double cx = Math.sin(yaw) * Math.cos(pitch), cy = Math.sin(pitch), cz = -Math.cos(yaw) * Math.cos(pitch), hy = a.m.y() + 1.5, s = first ? 0 : Math.max(0, (a.m.x() - g.cam.x) * cx + (hy - g.cam.y) * cy + (a.m.z() - g.cam.z) * cz - .2), ox = g.cam.x + cx * s, oy = g.cam.y + cy * s, oz = g.cam.z + cz * s; Mob best = null; double bq = 1e9; for (Mob m : g.mobs) { if (m.dead() || m.civil() || Tame.own(m)) continue; if (Math.hypot(m.m.x() - a.m.x(), m.m.z() - a.m.z()) - m.m.w() > 2.6 || Math.abs(m.m.y() - a.m.y()) > 2.4) continue; double dx = m.m.x() - ox, dy = m.m.y() + m.m.h() * .5 - oy, dz = m.m.z() - oz, d = Math.sqrt(dx * dx + dy * dy + dz * dz); double t = dx * cx + dy * cy + dz * cz; if (t < 0) continue; double off = Math.sqrt(Math.max(0, d * d - t * t)) - Math.max(m.m.w(), m.m.h() * .5); if (off < .45 && off + d * .2 < bq) { bq = off + d * .2; best = m; } } return best; }
    private Mob near(double dir, double r, double cone) { Mob best = null; double bq = 1e9; for (Mob m : g.mobs) { if (m.dead() || m.civil() || Tame.own(m)) continue; double d = m.dist(a) - m.m.w(); if (d > r) continue; double off = Math.abs(Actor.wrap(a.yawTo(m.m.x(), m.m.z()) - dir)); if (off > cone && d > 1) continue; double q = d + off * 2; if (q < bq) { bq = q; best = m; } } return best; }

    // ------------------------------------------------------------ hands: hit, dig, place, use
    private void target() {
        double cx = Math.sin(yaw) * Math.cos(pitch), cy = Math.sin(pitch), cz = -Math.cos(yaw) * Math.cos(pitch); double hx = a.m.x(), hy = a.m.y() + 1.5, hz = a.m.z(), s = first ? 0 : Math.max(0, (hx - g.cam.x) * cx + (hy - g.cam.y) * cy + (hz - g.cam.z) * cz - .2); double ox = g.cam.x + cx * s, oy = g.cam.y + cy * s, oz = g.cam.z + cz * s, reach = g.creative ? 8 : 5.2; look = g.space.ray(ox, oy, oz, cx, cy, cz, reach, true); if (look != null) { double d = Math.sqrt(Actor.sq(look.px - hx) + Actor.sq(look.py - hy) + Actor.sq(look.pz - hz)); if (d > reach) look = null; else look.t += s; }
        g.decor.facing = g.decor.on ? null : g.decor.at(ox, oy, oz, cx, cy, cz, look == null ? reach : look.t - s + .06); if (g.decor.facing != null) { Decor.Thing q = g.decor.facing; if (Math.sqrt(Actor.sq(q.cx - hx) + Actor.sq(q.cy - hy) + Actor.sq(q.cz - hz)) > reach + .5) g.decor.facing = null; }
        facing = null; remains = null; double best = look == null ? 6 : look.t - s + .3, near = look == null ? 6 : look.t - s + .55; for (Mob m : g.mobs) if (!m.dead() && m.dist(a) < 6) { Hits.Hit h = Hits.test(m.pose, m.model.scale * m.scale(), m.mask(), new double[]{ox, oy, oz}, new double[]{ox + cx * 6, oy + cy * 6, oz + cz * 6}, .10); if (h != null && h.t * 6 < best) { best = h.t * 6; facing = m; } } if (lock instanceof Mob q && !q.dead() && q.dist(a) < 6) facing = q; else if (!(facing != null && facing.slumber() > 0)) for (Mob m : g.mobs) if (m.slumber() > 0 && !m.dead() && Math.hypot(m.m.x() - a.m.x(), m.m.z() - a.m.z()) - m.m.w() < 3.6 && Math.abs(m.m.y() - a.m.y()) < 4 && Math.abs(Actor.wrap(a.yawTo(m.m.x(), m.m.z()) - Math.atan2(Math.sin(yaw), -Math.cos(yaw)))) < .7) facing = m; /* a sleeper is hard to miss, whatever stands around it */
        if (facing != null) return; for (Mob m : g.mobs) if (m.dead() && m.rest() > 9 && m.dieAge() > .7 && m.dieAge() < m.rest() && !m.limps.isEmpty()) { double[] c = m.limps.get(0).r.centre(); double away = Math.sqrt(Actor.sq(c[0] - a.m.x()) + Actor.sq(c[1] - a.m.y() - .4) + Actor.sq(c[2] - a.m.z())); if (away > 3.6 + m.m.w()) continue; for (Actor.Limp l : m.limps) { Hits.Hit h = Hits.test(l.p, m.model.scale * m.scale(), l.mask, new double[]{ox, oy, oz}, new double[]{ox + cx * 6, oy + cy * 6, oz + cz * 6}, .22); if (h != null && h.t * 6 < near && Fallen.best(m) >= 0) { near = h.t * 6; remains = m; } } }
    }
    /** The fallen body the hero looks at, when there is something to take. */ public Mob remains;
    private double shooting;
    // ------------------------------------------------------------ magic and clothing
    /** Magic power, how well each spell is known (0 not at all, up to 5), and the rest each still needs. */ public double mana = 60; public final int[] knows = new int[Spell.values().length]; public final double[] rests = new double[Spell.values().length]; public Spell spell; private double manaRest;
    /** The five skills in the order of Skill, with everything the cards add; 10 is ordinary. */ public final int[] stats = {10, 10, 10, 10, 10}; /** The skills the hero was born with. After changing them call limits(). */ public final int[] born = {10, 10, 10, 10, 10}; public final Growth growth; /** Recipes, enchantments and books the hero knows, and potions at work. */ public final Lore lore; /** The cards of the hero, see Perk. */ public final Perks perks; /** Small old things worn beside the armor. */ public final Trinket.Set trinkets = new Trinket.Set(this);
    /** Hearts won from dragons, for ever. */ int hearts() { int n = 0; while (g.done.contains("dragonheart" + n)) n++; return n; }
    /** How much of the usual noise reaches foes: wraith cloth swallows steps. */ double hush() { double k = 1; for (Wear q : a.worn) if (q != null && (q.guard().item() == Items.WRAITHCLOTH || q.made == Tree.G_SHADE)) k -= .10; return k; }
    /** Does the hero carry a light in the hand? */ boolean lit() { Items.Stack s = held(); return s != null && (s.tool != null && s.tool.gem == 4 || block(s.id) && Math.max(EMW[s.id], EMC[s.id]) > 7); }
    private double hornT;
    /** Hearts of dragons and horns of the maze are used with the right button. */
    private boolean keepsake(int id) {
        if (id == Items.DRAGONHEART) { g.done.add("dragonheart" + hearts()); limits(); a.hp(a.max()); spend(); g.sound.ui("level", .8, .8); g.hud.banner("The heart of a dragon", "You have one more heart, for ever"); g.fx.burst(Fx.STAR, 40, a.m.x(), a.m.y() + 1.1, a.m.z(), .3, 3.5, .2, 1.2, 0xffff6a5a, 6, 0); a.feel(engine.anim.Face.Feel.JOY, 2); return true; }
        if (id == Items.GRAVEBELL) { int n = 0; for (Mob m : g.mobs) if (m instanceof Pet q && !q.dead()) { q.beside(); n++; } for (Mob m : new ArrayList<>(g.pets.list)) if (!m.dead() && m.horse==null) { m.tame.stay = false; if (!g.mobs.contains(m)) g.mobs.add(m); m.tame.beside(); n++; } g.sound.ui("bell", .7, 1.25); g.fx.burst(Fx.STAR, 20, a.m.x(), a.m.y() + 1.2, a.m.z(), .3, 2.5, .12, .9, 0xffd8c080, 5, 0); g.toast(n == 0 ? "Nobody comes. You have no pets yet" : n == 1 ? "Your pet is here" : "All " + n + " pets are here"); return true; }
        if (id == Items.MENDING) { int n = 0; for (Wear w : a.worn) if (w != null && w.used > 0) { w.used = Math.max(0, w.used - Math.max(1, w.uses() / 3)); n++; } if (n == 0) { g.toast("Nothing you wear needs mending"); return true; } spend(); g.sound.ui("cloth", .7, 1); g.toast("Mended, stitch by stitch"); return true; }
        if (id != Items.MINOHORN) return false; if (g.clock < hornT) { g.toast("The horn needs " + (int) Math.ceil(hornT - g.clock) + " more seconds"); return true; }
        hornT = g.clock + 60; g.sound.at("horn", a.m.x(), a.m.y() + 1.4, a.m.z(), 1, 1); shake(.25); g.fx.add(Fx.RING, a.m.x(), a.m.y() + .3, a.m.z(), 0, 0, 0, 18, .9, 0xffffd890, 3, 0, 0); a.act(engine.anim.Gesture.CHEER); int n = 0;
        for (Mob o : g.mobs) if (!o.dead() && o.foe() && o.kind.hp < 70 && o.role() != Dungeon.BOSS && o.dist(a) < 26) { o.scared(9); o.target(null); o.last(null); o.bolt(a.m.x(), a.m.z(), false); o.flee(8); n++; } if (n > 0) g.toast(n == 1 ? "One foe runs for its life" : n + " foes run for their lives"); return true;
    }
    /** Levels of an enchantment on everything that is worn, added up. */ public int charm(Charm c) { int n = 0; for (Wear q : a.worn) if (q != null) n += q.charms[c.ordinal()]; return n; }
    /** Sturdy things take only some of their wear. */ private boolean spared(byte[] l) { int n = l[Charm.STURDY.ordinal()]; return n > 0 && g.rnd.nextDouble() < Charm.STURDY.part(n) * .8; }
    public boolean wears(Wear.Boon b) { for (Wear q : a.worn) if (q != null && q.boon == b) return true; return false; }
    /** Share of blows the whole outfit keeps out, before the kind of blow is looked at. */ public double armor() { double t = 0; for (Wear q : a.worn) if (q != null) t += q.armor(); return Math.min(.85, t); }
    public double maxMana() { return 60 + grown[2] * 10 + (wears(Wear.Boon.ARCANE) ? 30 : 0) + perks.of(Perk.Bonus.MANA); }
    /** A quiet hour: healed, and well rested as after a night in bed. */ void rest() { a.hp(a.max()); mana = maxMana(); lore.rest(); }
    public double luck() { Items.Tool t = tool(); return Skill.luck(stats) + (t != null && t.has(Power.FORTUNE) ? 1 : 0) + (wears(Wear.Boon.LUCKY) ? .8 : 0) + perks.of(Perk.Bonus.LUCK); }
    /** Share of a blow that gets through to the player. */
    double harm(Actor.Blow b) {
        boolean fire = b.gem == 2 || b.by == null && b.gem == 0 && a.burning() > 0; double k = (1 - Math.min(.8, Charm.FIREWARD.part(fire ? charm(Charm.FIREWARD) : 0))) * (1 - Math.min(.6, Charm.SPELLWARD.part(b.magic ? charm(Charm.SPELLWARD) : 0))) * (b.by == null ? 1 : 1 - Math.min(.5, Charm.GUARD.part(charm(Charm.GUARD)))) * (g.magic.skin > 0 ? .5 : 1) * Skill.hurt(stats) * perks.felt(b) * (fire ? trinkets.fire() : 1); if (b.magic) k *= (wears(Wear.Boon.WARD) ? .6 : 1) * (1 - share(6) * .5); if (b.by == null && b.gem == 0) return k; double stop = a.guards(b); if (b.magic && b.gem == 0) return k;
        for (int i = 0; i < a.worn.length; i++) { Wear w = a.worn[i]; if (w == null) continue; if ((w.boon != Wear.Boon.MENDING || g.rnd.nextInt(3) == 0) && !spared(w.charms)) w.used++; worn(i); }
        if (b.by != null && b.by != a && !b.by.dead() && !b.magic && !b.bullet && b.at != null) { Actor o = b.by; double glow = share(9) + share(Tree.G_CINDER) * 1.6, ice = share(Tree.G_WINTER) * 1.6, dark = share(Tree.G_SHADE); if (glow > 0 && g.rnd.nextDouble() < .3 + glow) o.burning(Math.max(o.burning(), 2)); if (ice > 0 && g.rnd.nextDouble() < .3 + ice) o.frozen(Math.max(o.frozen(), 2)); if (dark > 0) a.hp(Math.min(a.max(), a.hp() + b.damage * .10 * dark)); if (wears(Wear.Boon.THORNS)) { Actor.Blow t = new Actor.Blow(); t.by = a; t.damage = Math.max(1, b.damage * .3); t.dx = -b.dx; t.dz = -b.dz; t.push = 1.5; t.magic = true; g.later(.05, () -> { if (!o.dead()) o.take(t); }); } } return k * (1 - stop);
    }
    /** Something worn takes some wear. */ void dent(int i, int n) { Wear w = a.worn[i]; if (w == null || g.creative || spared(w.charms)) return; w.used += n; worn(i); }
    /** A piece that has been used up falls apart. */ private void worn(int i) { Wear w = a.worn[i]; if (w.used >= w.uses() && !g.creative) { a.worn[i] = null; g.toast(w.name + " fell apart"); g.sound.ui("break", .7, 1); limits(); } }
    /** How much of the outfit is made of a material (index in Materials.GUARDS), 0 to 1. */ double share(int made) { double t = 0; for (Wear q : a.worn) if (q != null && q.made == made) t += q.slot.share; return t; }
    /** Share of a fall's harm that is felt. */ double soft() { return (wears(Wear.Boon.FEATHER) ? .3 : 1) * (1 - share(12) * .7) * perks.less(Perk.Bonus.FALL) * (1 - Math.min(.8, Charm.LEAP.part(charm(Charm.LEAP)))); }
    /** What clothes do by themselves every five seconds: heartwood mends, iron rusts in water, moonsilver heals at night. */
    private void clothes() { for (int i = 0; i < a.worn.length; i++) { Wear w = a.worn[i]; if (w == null) continue; if ((w.made == 7 || w.made == 22 || w.boon == Wear.Boon.MENDING) && w.used > 0) w.used--; if (w.made == 5 && a.m.wet() > .3) { w.used += 2; worn(i); } } if (share(11) > 0 && g.sky.day < .3 && a.hp() < a.max()) a.hp(Math.min(a.max(), a.hp() + .2 + share(11))); }
    /** Puts on a piece from the bag; what was worn there comes back in its place. */
    public void putOn(int i) { if (bag.s[i] != null && bag.s[i].wear != null) a.feel(bag.s[i].wear.rarity.ordinal() > 3 ? engine.anim.Face.Feel.JOY : bag.s[i].wear.rarity.ordinal() > 1 ? engine.anim.Face.Feel.PROUD : engine.anim.Face.Feel.GLAD, 2); Items.Stack s = bag.s[i]; if (s == null || s.wear == null) return; int k = s.wear.slot.ordinal(); Wear old = a.worn[k]; a.worn[k] = s.wear; bag.s[i] = old == null ? null : new Items.Stack(old); bag.changes++; dressed(); }
    /** After changing clothes: sounds, sparkles for precious pieces, new limits. */
    public void dressed() { boolean metal = false; for (Wear q : a.worn) metal |= q != null && q.line() != Wear.Line.CLOTH; g.sound.ui(metal ? "buckle" : "cloth", .5, 1); limits(); g.goal("wear"); }
    /** Steps of one HP or ten stamina/mana that level-ups have added to health, stamina and magic power. */ public final int[] grown = new int[3];
    /** Works out how much health and stamina there is, how heavy the armor feels and how quick the hands are. */
    public void limits() { for (int i = 0; i < 5; i++) stats[i] = born[i] + perks.raised(i); double m = 20 + grown[0] + (wears(Wear.Boon.HEARTY) ? 2 : 0) + perks.of(Perk.Bonus.HEALTH) + hearts() * 2, w = 0; a.max(m); a.hp(Math.min(a.hp(), m)); for (Wear q : a.worn) if (q != null) w += q.guard().weight() * q.slot.share; load = Math.max(0, w) * Skill.weight(stats); a.f.tempo = Skill.hands(stats) * (1 + perks.of(Perk.Bonus.TEMPO)); a.f.dodging = perks.less(Perk.Bonus.DODGE); a.f.recover = Skill.breath(stats); a.f.maxStamina = 100 + grown[1] * 10 + (wears(Wear.Boon.TIRELESS) ? 25 : 0) + perks.of(Perk.Bonus.STAMINA); }
    /** How much the armor slows its wearer, 0 for cloth. */ public double load;
    /** Reads a spell book: learns the spell or knows it better. */
    private boolean read(Spell s) { int i = s.ordinal(); if (knows[i] >= 5) { g.toast("You know " + s.title + " by heart"); return false; } knows[i]++; growth.gain(knows[i] == 1 ? Growth.SPELL : Growth.SPELL / 3); if (spell == null || knows[i] == 1) spell = s; g.sound.ui("spell_soft", .8, 1); int c = 0xff000000 | s.color; double[] p = a.hand(0, 1); g.fx.burst(g.fx.or("Magic Glow", Fx.STAR), 40, p[0], p[1] + .3, p[2], .3, 2, .16, 1, c, 5, -1); g.fx.floor("Magic Circle", a.m.x(), a.m.y() + .06, a.m.z(), 1.5, a.yaw(), 1.4, c, 3); a.f.play("cast", Style.CASTUP, Motion.ALL, 1); g.hud.banner(knows[i] == 1 ? s.title : s.title + " " + ROMAN[knows[i]], knows[i] == 1 ? "New spell. [Cast]: cast   [Spell]: next spell" : "The spell grows stronger"); g.goal("spell"); return true; }
    static final String[] ROMAN = {"", "I", "II", "III", "IV", "V"};
    private void magic(double dt, boolean active) {
        for (int i = 0; i < rests.length; i++) rests[i] = Math.max(0, rests[i] - dt); manaRest -= dt; double top = maxMana(); if (manaRest < 0) mana = Math.min(top, mana + dt * (3 + top * .045) * (1 + share(15) * .6) * Skill.clear(stats) * (1 + perks.of(Perk.Bonus.CLEAR))); mana = Math.min(mana, top); if (g.creative) mana = top; if (!active || boat != null) return; Window w = g.win;
        if(morph.active()) { if(Key.ABILITY.hit(w)) morph.end(); return; }
        if (riding.mounted()) { if (Key.CAST.hit(w)) cast(); return; }
        if (Key.CAST.hit(w)) cast();
        if (Key.ABILITY.hit(w)) { if (Key.EXTRA.held(w)) perks.swap(false); else if (!climbing && !g.build.on) perks.use(); }
    }
    /** Seconds a spell rests after it was cast. */ double resting(Spell s) { return s.rest * Skill.rest(stats) * perks.less(Perk.Bonus.REST); }
    /** Casts the chosen spell towards the crosshair. */
    boolean cast() {
        if (spell == null) { g.toast("You know no spells yet. Read a spell book"); return false; } int i = spell.ordinal(), rank = Math.max(1, knows[i]); if (rests[i] > 0) { g.toast(spell.title+" is recharging"); return false; }
        if (a.stun() > 0 || climbing || gliding) { g.toast(a.stun()>0?"Stunned for a moment":"Land before casting"); return false; } double pays = spell.mana; if (!g.creative && mana < pays && perks.has(Perk.BLOOD_MAGIC)) { double blood = (pays - mana) * .22; if (a.hp() > blood + 1) { a.hp(a.hp() - blood); a.hurt(.5); pays = mana; g.fx.burst(Fx.STAR, 10, a.m.x(), a.m.y() + 1.1, a.m.z(), .3, 1, .12, .6, 0xffff5a6a, 4, 0); } } if (mana < pays && !g.creative) { g.toast("Not enough magic power"); g.sound.ui("empty", .5, .8); return false; }
        boolean up = spell == Spell.STARFALL || spell == Spell.STILLNESS || spell == Spell.FROSTRING || spell == Spell.MEND || spell == Spell.STONESKIN || spell == Spell.WISP; double[] at = aimPoint(60); a.yaw(Math.atan2(Math.sin(yaw), -Math.cos(yaw))); a.f.play("cast", up ? Style.CASTUP : Style.CAST, Motion.ALL, 1.15); Spell s = spell; boolean brim = perks.has(Perk.OVERFLOW) && mana >= maxMana() - .5; double paid = g.creative ? 0 : pays; mana -= paid; rests[i] = resting(s); manaRest = 1.2; combat = 5; double power = (1 + (rank - 1) * .18) * Skill.spell(stats) * (1 + perks.of(Perk.Bonus.SPELL)) * (brim ? 1.5 : 1);
        g.later(up ? .28 : .15, () -> { if (a.dead()) return; if (g.magic.cast(s, a, at, power)) perks.casted(s, at, power); else { mana = Math.min(maxMana(), mana + paid); rests[s.ordinal()] = 0; } }); g.goal("cast"); return true;
    }
    /** Motes around precious weapons, and light from sunlit ones. */
    void sparkle(double dt) {
        Items.Tool t = tool(); if (t == null || a.dead()) return; int q = t.rarity.ordinal(); if (t.has(Power.SUN)) { double[] p = a.hand(0, 1); g.light(p[0], p[1] + .4, p[2], 3.2, 2.7, 1.7, 15); } if (q < 3) return; double[] s = a.a1, e = a.b1; if (t.type.gun()) { s = a.hand(0, 1); e = a.muzzle; } int c = 0xff000000 | Gear.shine(t); if (g.rnd.nextDouble() < dt * (q == 4 ? 26 : 9)) { double k = g.rnd.nextDouble(); g.fx.add(Fx.STAR, s[0] + (e[0] - s[0]) * k + g.rnd.nextGaussian() * .03, s[1] + (e[1] - s[1]) * k + g.rnd.nextGaussian() * .03, s[2] + (e[2] - s[2]) * k + g.rnd.nextGaussian() * .03, a.m.vx() * .4, .25 + g.rnd.nextDouble() * .3, a.m.vz() * .4, .06, .8, c, 5, -.2, 1); } if (q == 4) { double x = (s[0] + e[0]) / 2, y = (s[1] + e[1]) / 2, z = (s[2] + e[2]) / 2; g.light(x, y, z, (c >> 16 & 255) / 210.0, (c >> 8 & 255) / 210.0, (c & 255) / 210.0, 5); }
    }
    void write(java.io.DataOutput o) throws java.io.IOException { o.writeDouble(mana); o.writeInt(knows.length); for (int k : knows) o.writeInt(k); o.writeInt(spell == null ? -1 : spell.ordinal()); for (int s : born) o.writeInt(s); for (int s : grown) o.writeInt(s); growth.write(o); perks.write(o); lore.write(o); for (Wear q : a.worn) { boolean on = q != null && !g.marks.laid(); /* already in the grave */ o.writeBoolean(on); if (on) Bag.wear(o, q); } a.person.write(o); }
    void read(java.io.DataInput i, int places) throws java.io.IOException { mana = i.readDouble(); int n = i.readInt(); for (int k = 0; k < n; k++) { int v = i.readInt(); if (k < knows.length) knows[k] = v; } int s = i.readInt(); spell = s < 0 || s >= Spell.values().length ? null : Spell.values()[s]; for (int k = 0; k < 5; k++) born[k] = i.readInt(); for (int k = 0; k < 3; k++) grown[k] = i.readInt(); growth.read(i); perks.read(i); lore.read(i); for (int k = 0; k < places; k++) a.worn[k] = i.readBoolean() ? Bag.wear(i) : null; a.looks(Person.read(i)); limits(); }
    private void hands(Items.Stack h, Items.Tool t, Gun gun, boolean melee, boolean aim, double dt) {
        Window w = g.win; Fighter f = a.f; boolean L = Key.ATTACK.held(w), R = Key.USE.held(w), cl = Key.ATTACK.hit(w), cr = Key.USE.hit(w); int id = h == null ? 0 : h.id; placeT -= dt; f.aiming = aim;
        if(h!=null && Spell.of(id)!=null && !crouch) { prompt="[Use]: read the spell book"; if(cr){ if(read(Spell.of(id))) spend(); return; } }
        if (facing != null && facing.horse != null && facing.dist(a) - facing.m.w() < 3.6) {
            String offer = riding.offer(facing, id);
            if (offer != null) {
                prompt = offer;
                if (cr) { riding.use(facing, id); return; }
                if (!L && !cl) { f.guard = f.aiming = false; return; }
            }
        }
        // guns
        if (gun != null) { double camYaw = Math.atan2(Math.sin(yaw), -Math.cos(yaw)); double[] at = aimPoint(170); double[] mz = a.muzzle; double sx = a.m.x(), sy = a.m.y() + 1.42, sz = a.m.z(), dx = at[0] - sx, dy = at[1] - sy, dz = at[2] - sz; f.aimYaw = Actor.wrap(Math.atan2(dx, dz) - a.yaw()); f.aimPitch = Math.atan2(dy, Math.hypot(dx, dz)); int ammo = t.type == Items.Type.SCATTER ? Items.SHELLS : Items.SHOT, spare = g.creative ? 999 : bag.count(ammo);
            if ((Key.RELOAD.hit(w) || cl && gun.loaded == 0) && gun.loaded < gun.magazine) { if (gun.startReload(spare)) g.sound.ui("reload", .7, 1); else if (gun.reloading < 0) { g.sound.ui("empty", .7, 1); if (spare == 0) g.toast("Out of " + Items.DEF[ammo].name().toLowerCase()); } }
            if (f.attack == null && f.dodge < 0 && gun.fire(L, dt) > 0) { shooting = .9; g.shoot(a, t, gun, at, aim, Math.hypot(a.m.vx(), a.m.vz()) / 5); f.shot(gun.kick); kick += (float) gun.kick; shake(t.type == Items.Type.PISTOL ? .10 : t.type == Items.Type.SCATTER ? .3 : .12); wear(t, 1); g.goal("gun"); if (!g.creative && g.rnd.nextInt(10) < perks.n(Perk.SAVER)) gun.loaded++; } if (Key.BASH.hit(w)) f.press(1); f.guard = false; return; }
        boolean foe = lock instanceof Mob q0 && !q0.civil() && !(Tame.own(q0)) || near(Math.atan2(Math.sin(yaw), -Math.cos(yaw)), 3.4, .9) != null && (near(Math.atan2(Math.sin(yaw), -Math.cos(yaw)), 3.4, .9).foe() || facing != null && !facing.civil() && !(Tame.own(facing))) || game() != null; boolean digs = t == null || t.type.digs() && a.second==null && !Key.HEAVY.hit(w);
        // right button: people, doors and stations first, then eating, placing or guarding
        if (cr && facing != null && facing.civil() && facing.target() != a && facing.dist(a) < 4) { g.talk(facing); return; } if (facing != null && facing.civil() && facing.dist(a) < 4 && facing.target() != a) prompt = "[Use]: talk to " + facing.name; boolean used = false; if (facing != null && facing.dist(a) - facing.m.w() < 3.6 && !(id == Items.DROWSE && facing.slumber() <= 0)) { String o = Tame.offer(facing, id); if (o != null) { prompt = "[Use]: " + o + (facing.tame != null && !crouch ? "   sneak and [use]: " + (facing.tame.stay ? "come along" : "wait here") : ""); if (cr) { Tame.act(facing, id); g.goal(facing.tame != null ? "pet" : "drowse"); return; } } }
        if (id == Items.DROWSE) { if (prompt == null) prompt = "[Use]: throw the drowse bread"; if (cr) { double cx = Math.sin(yaw) * Math.cos(pitch), cz = -Math.cos(yaw) * Math.cos(pitch); Game.Drop o = g.drop(new Items.Stack(id, 1), a.m.x() + cx * .6, a.m.y() + 1.4, a.m.z() + cz * .6, cx * 11, Math.sin(pitch) * 9 + 3.2, cz * 11); spend(); f.play("throw", Style.CAST, Motion.ARMS, 1.3); g.sound.at("swing", a.m.x(), a.m.y() + 1, a.m.z(), .5, 1.2); placeT = .4; return; } }
        if (facing instanceof Pet q && q.dist(a) < 4) { prompt = "[Use]: pat " + q.name; if (cr) { q.pat(); g.goal("pet"); return; } } if (remains != null && facing == null && f.attack == null) { prompt = "[Use]: search " + (remains.civil() ? remains.name : "the fallen " + Facts.pretty(remains.kind).toLowerCase()); if (cr) { g.menu.fallen.open(remains); return; } } Boat nb = facing == null && remains == null ? boatNear() : null; if (nb != null) { prompt = "[Use]: board the boat   [Attack]: pack it up"; if (cr) { boat = nb; boatYaw = nb.yaw; yaw = Actor.wrap(Math.PI - nb.yaw); g.sound.at("step_wood", nb.x, nb.y, nb.z, .8, .8); return; } if (cl && !foe) { g.boats.remove(nb); g.drop(new Items.Stack(Items.BOAT, 1), a.m.x(), a.m.y() + 1, a.m.z(), 0, 2, 0); g.sound.at("break", nb.x, nb.y, nb.z, .6, .8); return; } }
        if (g.decor.facing != null && facing == null && remains == null && f.attack == null) { prompt = "[Use]: take " + g.decor.facing.s.name(); if (cr) { g.decor.take(g.decor.facing); placeT = .3; return; } } if (h != null && h.wear != null) { if (prompt == null) prompt = "[Use]: put it on"; if (cr) { putOn(slot); return; } } if (Trinket.of(id) != null) { if (prompt == null) prompt = "[Use]: wear it"; if (cr) { trinkets.wear(bag, slot); return; } }  if (id == Items.DRAGONHEART || id == Items.MINOHORN || id == Items.GRAVEBELL || id == Items.MENDING) { if (prompt == null) prompt = id == Items.GRAVEBELL ? "[Use]: ring for your pets" : id == Items.MENDING ? "[Use]: mend what you wear" : id == Items.MINOHORN ? "[Use]: blow the horn" : "[Use]: take it to heart"; if (cr) { keepsake(id); return; } } if (id == Items.BOAT) { if (prompt == null) prompt = "[Use.] on water: launch the boat"; if (cr) { if (launch()) { if (!g.creative) spend(); } else g.toast("Look at water that is wide enough"); return; } } if(look!=null && Openings.secondary(look.v&255) && facing==null) { prompt="[Use]: "+Home.word(look.v&255)+"   Sneak and [Use]: look inside"; if(cr){if(crouch) g.menu.chest(look.x,look.y,look.z); else g.rooms.use(look.v&255,look.x,look.y,look.z); return;} } else if (look != null && !crouch) { String p = g.watch.gate(look.x, look.y, look.z) != null ? "knock at the gate" : g.delve.use(look.x, look.y, look.z); if (p == null) p = g.heights.use(look.x, look.y, look.z); if (p == null) p = g.places.use(look.x, look.y, look.z); if (p == null) p = Openings.storage(look.v) ? "look inside" : Openings.window(look.v) ? "open or close window" : usable(look.v & 255); if (p != null && facing == null) { prompt = "[Use]: " + p; if (cr) { use(look); used = true; placeT = .3; } } }
        Brew brew = h == null ? null : Brew.of(id); if (brew != null && prompt == null) prompt = "[Use]: drink";
        if (!used && R && h != null && (brew != null && (cr || eating >= 0) || Items.FOOD[id] != null && (a.hp() < a.max() || f.stamina < f.maxStamina - 5 || eating >= 0)) && !(cr && look != null && Items.placeable(id))) { if (eating < 0) { eating = 0; if (a.face != null) a.face.chew(1); f.play("eat", Style.EAT, Motion.ARMS, 1); } eating += dt; if (eating > .35 && eating - dt <= .35 || eating > .7 && eating - dt <= .7) { g.sound.ui(brew != null ? "drink" : "eat", .6, 1); if (brew == null) { double[] p = a.pose.tip(a.model.rig.id("head"), 1); g.fx.burst(Fx.CHUNK, 4, a.m.x() + Math.sin(a.yaw()) * .2, a.m.y() + 1.45, a.m.z() + Math.cos(a.yaw()) * .2, .03, 1, .04, .4, 0xffc89058, 0, 9); } } if (eating > .8 && brew != null) { spend(); eating = -1; lore.drink(brew); a.feel(engine.anim.Face.Feel.CURIOUS, 1.8); } else if (eating > 1) { float[] fd = Items.FOOD[id]; a.hp(Math.min(a.max(), a.hp() + fd[0] * Skill.food(stats) * (1 + perks.of(Perk.Bonus.FOODS)))); f.stamina = Math.min(f.maxStamina, f.stamina + fd[1]); f.tired = 0; a.feel(engine.anim.Face.Feel.GLAD, 1.8); spend(); growth.deed(.5); eating = -1; g.goal("eat"); } return; } else if (eating >= 0) { eating = -1; f.stopPlay(); }
        boolean blockItem = h != null && Items.placeable(id); if (blockItem && Key.SHAPE.hit(w) && g.menu.chooser.open()) return; if (!used && blockItem && look != null) { if (prompt == null && g.hints > 0) prompt = Build.building(id) ? "[Use]: place   [Shape]: " + (shape == 0 ? "shape" : Shapes.NAMES[shape].toLowerCase()) + "   [Build]: build walls, floors, roofs" : "[Use]: place   [Build]: build walls, floors, roofs"; if (R && placeT <= 0) { placeT = cr ? .28 : .16; if (placeHeld(id)) { f.play("place", Style.PLACE, Motion.RIGHT, 1.5); if (!g.creative) spend(); growth.deed(.1); g.goal("place"); } } } f.guard = !used && R && melee && placeT <= 0 && f.attack == null && a.m.ground();
        // left button: fight or dig
        if (digs && !foe && f.attack == null && f.dodge < 0) { if (L && look != null) dig(look, t, dt); else { progress = 0; if (f.playing("dig")) f.stopPlay(); if (cl && look == null) f.press(1); } holdL = 0; heavyDone = true; } else {
            progress = 0; if (f.playing("dig")) f.stopPlay(); if (cl) { f.press(1); holdL = 0; heavyDone = false; } if (L) { holdL += dt; if (holdL > .30 && !heavyDone) { heavyDone = true; f.press(2); } } else holdL = 0; if (Key.HEAVY.hit(w)) f.press(2); }
        if (f.attack != null && f.swing != swingId) { swingId = f.swing; combat = 5; if ((f.attack.heavy || g.rnd.nextInt(4) == 0) && !g.voices.yell("attack", f.attack.heavy ? .7 : .45)) g.sound.at("shout" + a.sex(), a.m.x(), a.m.y() + 1.6, a.m.z(), f.attack.heavy ? .6 : .35, a.pitch()); g.sound.at(f.attack.heavy || f.weapon.kind.two ? "bigswing" : "swing", a.m.x(), a.m.y() + 1.2, a.m.z(), .7, f.weapon.kind == Weapon.Kind.DAGGERS ? 1.3 : f.weapon.kind == Weapon.Kind.FISTS ? 1.15 : .95 + g.rnd.nextDouble() * .1); }
    }
    void spend() { Items.Stack h = held(); if (h == null || g.creative) return; if (--h.n <= 0) bag.s[slot] = null; bag.changes++; }
    private boolean paired;
    private static boolean light(Items.Tool t) {
        return t!=null && switch(t.type) {case AXE,SWORD,MACE,RAPIER -> true; default -> false;};
    }
    private void pair(Items.Tool t) {
        Items.Stack next=bag.s[(slot+1)%9];
        Items.Tool off=paired && light(t) && next!=null && light(next.tool) && a.worn[Wear.Slot.SHIELD.ordinal()]==null ? next.tool : null;
        if(off!=a.second) {a.second=off; a.f.hold(a.f.weapon,off==null?null:off.weapon);}
    }
    private double mend; void wear(Items.Tool t, int n) { if (t == null || g.creative || t.has(Power.LASTING)) return; double q = n * perks.less(Perk.Bonus.LASTS) * (1 - Charm.STURDY.part(t.charm(Charm.STURDY)) * .8); n = (int) q + (g.rnd.nextDouble() < q - (int) q ? 1 : 0); t.used += n; if (t.used >= t.uses()) { for (int i = 0; i < bag.s.length; i++) if (bag.s[i] != null && bag.s[i].tool == t) bag.s[i] = null; g.toast(t.name + " broke"); g.sound.ui("break", .8, 1.4); double[] p = a.hand(0, 1); g.fx.burst(Fx.CHUNK, 14, p[0], p[1], p[2], .1, 3, .06, .7, 0xff000000 | Items.HEADS[t.head].color(), 0, 10); a.hold(null); } }

    /** Seconds a material holds out against bare hands (null) or a tool. The right tool is three times as fast as a fist even when it is only made of wood, better heads are faster still; a wrong one hardly helps, and rock that asks for a better pickaxe holds out longer for every step that is missing. */
    public static double time(Items.Tool t, int id) {
        int need = Items.toolFor(id); boolean fits = t != null && (need == 1 && (t.type == Items.Type.PICK || t.type == Items.Type.HAMMER) || need == 2 && (t.type == Items.Type.AXE || t.type == Items.Type.GREATAXE) || need == 3 && (t.type == Items.Type.SHOVEL || t.type == Items.Type.HAMMER));
        double s = need == 0 ? 1.6 : fits ? 3 * t.digSpeed() / Items.HEADS[0].speed() * (t.type == Items.Type.HAMMER ? .42 : 1) : t != null ? 1.15 : 1; if (fits) s *= 1 + Charm.DIG.part(t.charm(Charm.DIG)); int less = Math.max(0, Items.tier(id) - Math.max(1, fits ? t.tier() : 0)); return Items.hardness(id) * 2.2 * (1 + .6 * less) / s;
    }
    static boolean yields(Items.Tool t, int id) { int tier = Items.tier(id); return tier == 0 || t != null && (t.type == Items.Type.PICK || t.type == Items.Type.HAMMER) && t.tier() >= tier; }
    /** Whoever digs straight down shuffles over the block, so that they go down with the hole instead of standing across its rim. */
    private void centre(Space.Ray r, double dt) { engine.phys.Mover m = a.m; if (pitch > -1.2 || !m.ground() || r.y != (int) Math.floor(m.y() - .1) || Math.hypot(m.vx(), m.vz()) > .6) return; double q = m.w() + .04, x = Math.max(r.x + q, Math.min(r.x + 1 - q, m.x())) - m.x(), z = Math.max(r.z + q, Math.min(r.z + 1 - q, m.z())) - m.z(), l = Math.hypot(x, z); if (l < 1e-3) return; double k = Math.min(1, dt * 1.8 / l); if (m.free(m.x() + x * k, m.y() + .01, m.z() + z * k)) { m.x(m.x() + x * k); m.z(m.z() + z * k); } }
    private void dig(Space.Ray r, Items.Tool t, double dt) {
        centre(r, dt);
        int id = what(r.v); if (r.x != mx || r.y != my || r.z != mz) { mx = r.x; my = r.y; mz = r.z; progress = 0; g.ease.tool(id); } if (id == BEDROCK) return; if (g.delve.fast(r.x, r.y, r.z)) { if (progress == 0) { progress = 1e-6; g.toast("This is set fast into the rock. It can only be used"); } return; } boolean ok = yields(t, id); double time = time(t, id) / Skill.dig(stats) / perks.dig(Items.toolFor(id)); if (g.creative) time = .12; time = Math.max(.05, time); Fighter f = a.f; int kind = Items.toolFor(id); if (!f.playing("dig")) f.play("dig", t != null && t.type == Items.Type.AXE ? Style.CHOP : t != null && t.type == Items.Type.SHOVEL ? Style.DIG : Style.MINE, Motion.UPPER, t == null ? 1.5 : 1.15); progress += dt / time; double at = f.playTime(); boolean lands = at >= .26 && digT < .26; digT = at; /* the moment the head meets the block */
        if (lands) { g.harvest.strike(id, t, r.px, r.py, r.pz); if (kind == 1 && t != null) shake(.035); int c = Harvest.color(id); for (int i = 0; i < 5; i++) g.fx.add(KIND[id] == K_PLANT || KIND[id] == K_LEAF ? Fx.LEAF : Fx.CHUNK, r.px, r.py, r.pz, r.n[0] * 2 + g.rnd.nextGaussian(), r.n[1] * 2 + 1 + g.rnd.nextGaussian() * .7, r.n[2] * 2 + g.rnd.nextGaussian(), .06, .5, c, 0, 11, .5); if (kind == 1 && t != null) g.fx.burst(Fx.SPARK, 3, r.px, r.py, r.pz, .02, 3, .04, .25, 0xffffe0a0, 3, 8); if (!ok && progress > .15 && g.hints > 0) g.toast(t == null || t.type != Items.Type.PICK && t.type != Items.Type.HAMMER ? "Needs a pickaxe" : "Needs a better pickaxe"); }
        if (progress >= 1) { progress = 0; g.harvest.breakAt(r.x, r.y, r.z, t, ok); g.dug(id, ok, (r.v & PLACED) == 0); if (t != null && Items.hardness(id) > .1) wear(t, Materials.wear(t, null, Items.toolFor(id) == 1, false, a.m.wet() > .3)); if (t != null && t.type == Items.Type.HAMMER && !crouch && Items.toolFor(id) != 2) { int sm = r.v & PLACED; g.world.begin(); for (int p = -1; p <= 1; p++) for (int q = -1; q <= 1; q++) { if (p == 0 && q == 0) continue; int X = r.x + (r.nx != 0 ? 0 : p), Y = r.y + (r.ny != 0 ? 0 : r.nx != 0 ? p : q), Z = r.z + (r.nz != 0 ? 0 : q), v = g.world.get(X, Y, Z), i = what(v), k = Blocks.kind(v); if ((k == K_SMOOTH || k == K_CUBE) && i != BEDROCK && (v & PLACED) == sm && Items.hardness(i) <= Items.hardness(id) * 1.6 && i != CHEST && i != FURNACE) g.harvest.breakAt(X, Y, Z, t, yields(t, i)); } g.world.end(); wear(t, 3); } }
    }
    /** Swinging blades mow grass and flowers. */
    private void trimGrass(double px,double pz) {
        int x=(int)Math.floor(px),z=(int)Math.floor(pz);
        for(int y=(int)Math.floor(a.m.y())+1;y>=a.m.y()-2.4;y--) {
            int v=g.world.get(x,y,z);
            if(v==GRASS) {
                g.world.set(x,y,z,MOWN,0);
                g.fx.burst(Fx.CHUNK,8,x+.5,y+1,z+.5,.32,1.4,.045,.45,0xff82ad4e,0,6);
                return;
            }
            if(v==TALLGRASS) g.world.set(x,y,z,AIR,0);
            else if(Blocks.SOLID[v&255]) return;
        }
    }
    private int effectHit=-1;
    private void reap() {
        if(!a.f.live() || a.tool==null) return;
        Items.Tool held=a.f.attack.limb==Attack.Limb.OFFHAND && a.second!=null?a.second:a.tool;
        boolean sharp=switch(held.type) {case SWORD,RAPIER,DAGGERS,GREATSWORD,AXE,GREATAXE,SCYTHE,HALBERD,SPEAR -> true;default -> false;};
        if(effectHit!=a.f.hitId()) {
            effectHit=a.f.hitId();
            double x=a.m.x()+Math.sin(a.yaw())*1.25,z=a.m.z()+Math.cos(a.yaw())*1.25;
            boolean slam=held.type==Items.Type.HAMMER && a.f.attack.heavy;
            int color=switch(held.type) {
                case STAFF -> 0xff77edce; case SCYTHE -> 0xffc8afff; case GREATSWORD,HALBERD -> 0xff9fdfff;
                case AXE,GREATAXE -> 0xffffa461; case DAGGERS,RAPIER -> 0xfff2faff;
                default -> 0xffffd28a;
            };
            if(slam) {
                g.later(.15,()->{
                    double y=g.world.floor(x,a.m.y()+1,z);
                    if(y<0 || Math.abs(y-a.m.y())>1.5) return;
                    g.fx.burst(Fx.CHUNK,24,x,y+.08,z,.42,3,.085,.55,0xffac896b,0,10);
                    g.sound.at("smash",x,y,z,.85,.7); shake(.21);
                });
            } else g.fx.burst(Fx.SPARK,a.f.attack.heavy?11:4,a.b1[0],a.b1[1],a.b1[2],.07,1.3,.05,.22,color,2,1);
        }
        if(!sharp) return;
        g.world.begin();
        try { cutSweep(); } finally { g.world.end(); }
    }
    private void cutSweep() {
        trimGrass(a.m.x(),a.m.z()); for (double k : new double[]{.35, .7, 1}) { int x = (int) Math.floor(a.a1[0] + (a.b1[0] - a.a1[0]) * k), y = (int) Math.floor(a.a1[1] + (a.b1[1] - a.a1[1]) * k), z = (int) Math.floor(a.a1[2] + (a.b1[2] - a.a1[2]) * k); trimGrass(x,z); for (int d = 0; d < 2; d++) { int id = g.world.id(x, y - d, z); if (id == TALLGRASS || id == FERN || id == DEADBUSH || id == REED || id == BERRY || id >= FL_RED && id <= MUSHROOM) { g.harvest.breakAt(x, y - d, z, null, true); break; } } } }

    static String usable(int id) { if (Openings.storage(id)) return "look inside"; if (Home.is(id)) return Home.word(id); return switch (id) { case DOOR -> "open or close"; case BENCH -> "craft and forge"; case FURNACE -> "smelt and cook"; case CHEST -> "look inside"; case BED -> "sleep"; case Props.CHAIR, Props.THRONE -> "sit down"; case SHELF -> "take out a book"; case Props.LECTERN -> "read what lies here"; case Props.CAULDRON -> "brew potions"; case Props.ALTAR -> "enchant weapons, tools and armor"; case Props.ANVIL -> "upgrade weapons, tools and armor"; default -> null; }; }
    private void use(Space.Ray r) { if ((r.v & 255) == CHEST && Fiend.trap(g, r.x, r.y, r.z)) return; if (g.watch.knock(r.x, r.y, r.z) || g.delve.used(r.x, r.y, r.z) || g.heights.used(r.x, r.y, r.z) || g.places.used(r.x, r.y, r.z)) return; World w = g.world; int id = r.v & 255; if (Openings.window(r.v)) { Openings.window(g,r); return; } if (Openings.storage(r.v)) { g.menu.chest(r.x,r.y,r.z); return; } if (Home.is(id) && g.rooms.use(id, r.x, r.y, r.z)) return; switch (Home.as(id)) { case DOOR -> { if (!g.harvest.door(r.x, r.y, r.z)) g.toast("Door blocked"); } case BENCH -> g.menu.open(Menu.CRAFT, true); case FURNACE -> g.menu.furnace(r.x, r.y, r.z); case CHEST -> g.menu.chest(r.x, r.y, r.z); case BED -> g.sleep(r.x, r.y, r.z); case Props.CHAIR, Props.THRONE -> { if (Math.abs(r.y - a.m.y()) < 1.2) { if (!a.sit(r.x, r.y, r.z, r.v >> 8 & 3, Props.seat(id))) g.toast("Somebody sits here"); else { yaw = Actor.wrap(Math.PI - a.seat[3]); pitch = Math.max(-.35, Math.min(.2, pitch)); a.f.flow.change(); g.sound.at("step_wood", r.x + .5, r.y + .5, r.z + .5, .4, .8); } } } case SHELF, Props.LECTERN -> { if ((r.v & PLACED) != 0) g.menu.journal.show(2); else { lore.read(Book.on(g.seed, r.x, r.y, r.z)); g.goal("book"); } } case Props.CAULDRON -> g.menu.journal.cauldron(r.x, r.y, r.z); case Props.ALTAR -> g.menu.journal.altar(r.x, r.y, r.z); case Props.ANVIL -> { g.menu.open(Menu.CRAFT, true); g.menu.anvil(); } default -> { } } }
    /** How prices look for the hero: 1 is plain, less is cheaper. Friends give a little off. */ double haggle(Mob m) { return Skill.price(stats) - .006 * Math.max(-20, Math.min(25, m.trust())) - perks.of(Perk.Bonus.PRICE); }
    /** Where a block from the hand would go and as which voxel, or null: x, y, z, voxel. */
    private int[] spot(int id) {
        Space.Ray r = look; if (r == null) return null; World w = g.world; int x = r.x + r.nx, y = r.y + r.ny, z = r.z + r.nz, k = KIND[r.v & 255]; if (k == K_PLANT && (r.v & 255) != id) { x = r.x; y = r.y; z = r.z; } else if (r.smooth) { int px = (int) Math.floor(r.px + r.n[0] * .5), py = (int) Math.floor(r.py + r.n[1] * .5), pz = (int) Math.floor(r.pz + r.n[2] * .5); if (!smooth(w.get(px, py, pz))) { x = px; y = py; z = pz; } }
        int dir = Math.abs(Math.sin(yaw)) > Math.abs(Math.cos(yaw)) ? (Math.sin(yaw) > 0 ? 0 : 1) : Math.cos(yaw) > 0 ? 3 : 2, v = Build.building(id) ? Build.clicked(id, shape, yaw, r, x, y, z) : Build.voxel(id, 0, dir, false); if (id == LADDER) { int s = r.nx > 0 ? 0 : r.nx < 0 ? 1 : r.nz > 0 ? 2 : r.nz < 0 ? 3 : dir == 0 ? 1 : dir == 1 ? 0 : dir == 2 ? 3 : 2; v = LADDER | s << 8; } return new int[]{x, y, z, v};
    }
    /** Shows how a shaped block would stand before it is placed. */ void ghost() { Items.Stack h = held(); if (h == null || h.tool != null || h.wear != null || !block(h.id) || shape == 0 || !Build.building(h.id) || g.build.on || g.decor.on || a.dead() || boat != null || facing != null || remains != null || g.decor.facing != null) return; int[] c = spot(h.id); if (c != null) g.build.ghost(c[0], c[1], c[2], c[3], !g.harvest.blocked(c[0], c[1], c[2], c[3])); }
    private boolean placeHeld(int id) {
        int[] c = spot(id); if (c == null) return false; World w = g.world; int x = c[0], y = c[1], z = c[2], v = c[3], dir = Math.abs(Math.sin(yaw)) > Math.abs(Math.cos(yaw)) ? (Math.sin(yaw) > 0 ? 0 : 1) : Math.cos(yaw) > 0 ? 3 : 2; boolean plant = KIND[id] == K_PLANT; if (plant && id != LILY && !solidBelow(x, y, z)) return false;
        if (id == DOOR) { int s = dir; if (!g.harvest.place(x, y, z, DOOR | s << 8, true)) return false; if (!g.harvest.place(x, y + 1, z, DOOR | (s | 8) << 8, true)) { w.set(x, y, z, AIR, 0); return false; } } else if (!g.harvest.place(x, y, z, v, true)) return false; g.sound.at(Harvest.laid(id), x + .5, y + .5, z + .5, .9, .9 + g.rnd.nextDouble() * .2); g.fx.burst(Fx.PUFF, 4, x + .5, y + .1, z + .5, .5, .7, .25, .35, 0x70e0d4c0, 0, 0); return true;
    }
    private boolean solidBelow(int x, int y, int z) { int b = g.world.get(x, y - 1, z); return smooth(b) || fullOpaque(b); }

    /** Where the crosshair points in the world, up to a distance. */
    double[] aimPoint(double max) { Camera c = g.cam; if (lock != null && lock.dist(a) < max) { double hx = a.m.x(), hy = a.m.y() + 1.5, hz = a.m.z(), ty = lock.m.y() + lock.m.h() * .6, dx = lock.m.x() - hx, dy = ty - hy, dz = lock.m.z() - hz, l = Math.sqrt(dx * dx + dy * dy + dz * dz); Space.Ray r = l < .1 ? null : g.space.ray(hx, hy, hz, dx / l, dy / l, dz / l, l, false); if (r == null || r.t > l - lock.m.w() - .3) return new double[]{lock.m.x(), ty, lock.m.z()}; } double fx = c.fx(), fy = c.fy(), fz = c.fz(), s = first ? 0 : dist * .9; Space.Ray r = g.space.ray(c.x + fx * s, c.y + fy * s, c.z + fz * s, fx, fy, fz, max, false); double d = s + (r == null ? max : r.t); double[] o = {c.x + fx * s, c.y + fy * s, c.z + fz * s}, e = {c.x + fx * d, c.y + fy * d, c.z + fz * d}; for (Mob m : g.mobs) if (!m.dead()) { double q = Math.hypot(m.m.x() - c.x, m.m.z() - c.z); if (q > d + 2) continue; Hits.Hit h = Hits.test(m.pose, m.model.scale * m.scale(), m.mask(), o, e, .02); if (h != null) { e = new double[]{h.x, h.y, h.z}; } } return e; }

    // ------------------------------------------------------------ health, footsteps, camera
    void replenish() {
        a.hp(a.max()); a.f.stamina=a.f.maxStamina; a.f.tired=0;
        mana=maxMana(); manaRest=0;
    }
    private void body(double dt) { if (g.creative) replenish(); if (a.hurtBy() > 7) { regen += dt; if (regen > (wears(Wear.Boon.VITAL) ? 1.6 : 3.2) / (1 + perks.of(Perk.Bonus.REGEN)) && a.hp() < a.max()) { regen = 0; a.hp(Math.min(a.max(), a.hp() + 1)); } } else regen = 0; a.f.stamina = Math.max(0, Math.min(a.f.maxStamina, a.f.stamina)); if (a.f.stamina < .5 && !empty) { empty = true; a.f.tired = Math.max(a.f.tired, 1.1); } else if (a.f.stamina > 12) empty = false; } private boolean empty;
    private Items.Tool drawn; /** A blade that is taken into the hand or put away can be heard. */ private void drawing() { Items.Stack h = held(); Items.Tool t = h == null ? null : h.tool; if (t == drawn) return; boolean was = blade(drawn), is = blade(t); drawn = t; if (is) g.sound.ui("draw", .45, .96 + g.rnd.nextDouble() * .08); else if (was) g.sound.ui("sheathe", .45, 1); }
    private static boolean blade(Items.Tool t) { return t != null && Materials.hit(t.type) == Materials.Hit.CUT; }
    /** The block somebody stands on. */ int under() { return a.under(); }
    private double lastPhase; private void steps(double dt) { drawing(); Motion.Travel t = a.f.travel; double v = Math.hypot(a.m.vx(), a.m.vz()), p = t.phase; boolean land = p < lastPhase && lastPhase - p > .5 || p >= .5 && lastPhase < .5; lastPhase = p; if (!land || v < .8 && !climbing || t.glide || !a.m.ground() && !t.swim && !climbing) return; int id = under(); if (t.swim) { if (g.rnd.nextInt(2) == 0) g.sound.at("splash", a.m.x(), a.m.y() + 1, a.m.z(), .18, 1.4); return; } String s = climbing ? "step_stone" : Harvest.stepSound(id, a.m.wet() > .02); double loud = crouch ? .12 : sprinting ? .55 : .32; g.sound.at(s, a.m.x(), a.m.y(), a.m.z(), loud, .92 + g.rnd.nextDouble() * .16); int plate = 0, hide = 0; for (Wear q : a.worn) if (q != null) { if (q.line() == Wear.Line.PLATE) plate++; else hide++; } if (plate + hide > 0) g.sound.at(plate > 1 ? "gear_metal" : "gear_leather", a.m.x(), a.m.y() + .8, a.m.z(), loud * (plate > 1 ? .8 : .6), .94 + g.rnd.nextDouble() * .12); if (a.m.wet() > 0) g.fx.burst(Fx.SPARK, 6, a.m.x(), a.m.y() + .2, a.m.z(), .1, 1.6, .07, .4, 0xffcfeef8, .7, 9); else if (sprinting) g.fx.burst(Fx.PUFF, 2, a.m.x(), a.m.y() + .05, a.m.z(), .1, .5, .22, .45, Harvest.color(id == 0 ? DIRT : id) & 0xffffff | 0x60000000, 0, 0); }

    static final float CLOSEST = 1.6f, FARTHEST = 10; /** The own arms as seen in first person. */ final Hands hands;
    /** V goes from far to close to first person; the wheel with Alt held, or Page up and Page down, move the camera freely. */
    private void views(Window w) {
        Options o = g.opt; if (Key.CAMERA.hit(w)) { if (first) { first = false; o.view = Math.max(o.view, 5.5f); g.toast("Third person, far"); } else if (o.view > 3) { o.view = 2.3f; g.toast("Third person, close"); } else { first = true; g.toast("First person"); } o.first = first; }
        double k = Key.ZOOM.held(w) ? Key.turn(w) : 0; k += (Key.CLOSER.hit(w) ? 1 : 0) - (Key.AWAY.hit(w) ? 1 : 0); if (k != 0) zoom(k);
    }
    /** Moves the camera closer (more than 0) or away; closer than close is the view through the own eyes. */
    public void zoom(double steps) { Options o = g.opt; if (first) { if (steps < 0) { first = false; o.view = CLOSEST; } } else { double v = o.view * Math.pow(.86, steps); if (steps > 0 && o.view <= CLOSEST + .01) first = true; else o.view = (float) Math.max(CLOSEST, Math.min(FARTHEST, v)); } o.first = first; }
    /** The camera is inside the head: the arms are drawn instead of the body. */ public boolean inside() { return first && dist < .35 && !a.dead(); }
    private double within; /** How solid the body looks: it fades when the camera comes too close. */ private double solid() { return first ? Math.max(0, Math.min(1, (near - .5) / .6)) : Math.max(0, Math.min(1, (near - .42) / .5)); }
    void draw() {
        if(morph.active()) { morph.draw(); return; }
        engine.gfx.Bodies B = g.R.bodies; if (inside()) { B.pass = engine.gfx.Bodies.ONLY_SHADOW; a.draw(a.mask(), 1, false); B.pass = engine.gfx.Bodies.NO_SHADOW; /* only arms and what they hold: a body below the eyes gets in the way */ hands.draw(); B.pass = 0; return; }
        double s = solid(); if (s >= .99) a.draw(false); else { B.pass = engine.gfx.Bodies.ONLY_SHADOW; a.draw(a.mask(), 1, false); B.pass = engine.gfx.Bodies.NO_SHADOW; if (s > .02) a.draw(a.mask(), s, false); B.pass = 0; }
    }

    private void camera(double dt, boolean aim, boolean building) {
        Camera c = g.cam; engine.phys.Mover m = a.m; double eye = a.sitting() ? 1.18 : climbing ? 1.35 : a.f.travel.swim ? 1.25 : crouch ? 1.2 : 1.55; double y = m.y() + a.rise() + eye; if (Double.isNaN(pivotY) || Math.abs(y - pivotY) > 3) pivotY = y; pivotY += (y - pivotY) * (1 - Math.exp(-dt * (m.ground() ? 14 : 30))); kick *= (float) Math.exp(-dt * 7);
        double v = morph.active()?Math.max(morph.dragon()?8.2:5,g.opt.view):g.opt.view, want = first ? 0 : aim ? Math.min(1.7, v) : building ? Math.max(5.4, v) : gliding ? v * 1.54 : boat != null ? Math.max(4.5, v * 1.64) + boat.sail * 1.6 : lock != null ? v * 1.18 : g.fly ? v * 1.4 : v, sh = first ? 0 : morph.dragon()?1.95:aim ? .52 : building ? .7 : (lock != null ? .86 : .42) * Math.max(0, Math.min(1, (pitch + 1.35) / .35)) * (v < 3 ? 1.05 : Math.max(.45, 1.12 - v * .05)); dist += (want - dist) * (1 - Math.exp(-dt * (first ? 11 : aim ? 14 : 6))); within += ((first ? 1 : 0) - within) * (1 - Math.exp(-dt * 11)); shoulder += (sh - shoulder) * (1 - Math.exp(-dt * 8)); double p = pitch + kick * .55; c.yaw = yaw; c.pitch = Math.max(-1.52, Math.min(1.52, p)); double fx = c.fx(), fy = c.fy(), fz = c.fz(), rx = Math.cos(yaw), rz = Math.sin(yaw);
        double px = m.x(), pz = m.z(), py = pivotY + (morph.dragon()?.6:0) + (aim ? .06 : .12 + Math.max(0, v - 3.9) * .05) * (1 - within) + .02 * within; px += Math.sin(a.yaw()) * .10 * within; pz += Math.cos(a.yaw()) * .10 * within; boolean in = inside(); FirstPerson h = hands.f; if (in && g.opt.shake) { double bx = h.headX, by = h.headY; px += rx * bx; pz += rz * bx; py += by; c.pitch = Math.max(-1.52, Math.min(1.52, c.pitch + h.headPitch)); }
        double s = clear(px, py, pz, rx * shoulder, 0, rz * shoulder); px += rx * shoulder * s; pz += rz * shoulder * s; double back = dist * clear(px, py, pz, -fx * dist, -fy * dist, -fz * dist); near = back; px -= fx * back; py -= fy * back; pz -= fz * back;
        shakeAmt = Math.max(0, shakeAmt - dt * 1.9); double q = shakeAmt * shakeAmt * .16, t = g.clock * 38; c.x = px + Math.sin(t) * q; c.y = py + Math.sin(t * 1.27 + 1) * q; c.z = pz + Math.cos(t * .9) * q; c.roll = Math.sin(t * .8) * q * .25 + (in && g.opt.shake ? h.headRoll : 0); double zoom = aim ? a.f.weapon.gun.aimZoom : 1; // Only build speed effects from actual ground motion, including acceleration and braking.
        double pace = sprinting && m.ground() && !g.fly && !climbing && !a.f.travel.swim
                ? Math.clamp((Math.hypot(m.vx(),m.vz()) - a.kind.walk*.9)/Math.max(1,a.kind.run-a.kind.walk),0.,1.) : 0;
        rush += (pace-rush)*(1-Math.exp(-dt*9));
        fovKick += (((gliding ? 1.08 : 1 + rush * .125) * zoom) - fovKick) * (1 - Math.exp(-dt * 9)); if (fovKick < .3) fovKick = 1; c.fov = Math.toRadians(g.R.q.fov) * fovKick;
        /* bowing down to somebody who has fallen, to see what is taken from them */
        Mob low = g.menu.screen == Menu.LOOT ? g.menu.fallen.body : null; bow += ((low != null ? 1 : 0) - bow) * (1 - Math.exp(-dt * 6)); if (low != null && !low.limps.isEmpty()) bowTo = low.limps.get(0).r.centre(); if (bow < .004) bow = low == null ? 0 : bow; else if (bowTo != null) {
            double k = bow * bow * (3 - 2 * bow), dx = m.x() - bowTo[0], dz = m.z() - bowTo[2], l = Math.hypot(dx, dz); if (l < .3) { dx = -Math.sin(yaw); dz = Math.cos(yaw); l = 1; } dx /= l; dz /= l; double hx = m.x(), hy = m.y() + 1.45, hz = m.z(), tx = bowTo[0] + dx * 1.55, ty = Math.max(bowTo[1] + 1.55, m.y() + 1.2), tz = bowTo[2] + dz * 1.55, q2 = clear(hx, hy, hz, tx - hx, ty - hy, tz - hz); tx = hx + (tx - hx) * q2; ty = hy + (ty - hy) * q2; tz = hz + (tz - hz) * q2;
            double ax = bowTo[0] - tx, ay = bowTo[1] + .1 - ty, az = bowTo[2] - tz, toYaw = Math.atan2(ax, -az) + .30, toPitch = Math.atan2(ay, Math.max(.05, Math.hypot(ax, az))); c.x += (tx - c.x) * k; c.y += (ty - c.y) * k; c.z += (tz - c.z) * k; c.yaw += Actor.wrap(toYaw - c.yaw) * k; c.pitch += (toPitch - c.pitch) * k; near = Math.min(near, near + (.3 - near) * Math.min(1, k * 1.6));
        }
        if (in) { hands.update(dt); a.eyes = hands; g.R.arms = hands.far(); } else { a.eyes = null; g.R.arms = 0; }
    }
    private double bow; private double[] bowTo; private double near = 4; /** Nothing of the hero can be seen. */ boolean hidden() { return g.marks.unseen(); }
    /** Share of the way from a point along an offset that stays out of walls. */
    private double clear(double x, double y, double z, double dx, double dy, double dz) { double l = Math.sqrt(dx * dx + dy * dy + dz * dz); if (l < .02) return 1; int n = (int) Math.ceil(l / .1); for (int i = 1; i <= n; i++) { double k = i / (double) n, px = x + dx * k, py = y + dy * k, pz = z + dz * k; if (bad(px, py, pz)) return Math.max(0, (i - 1.6) / n); } return 1; }
    private boolean bad(double x, double y, double z) { double r = .17; World w = g.world; return w.solidAt(x, y, z) || w.solidAt(x + r, y, z) || w.solidAt(x - r, y, z) || w.solidAt(x, y, z + r) || w.solidAt(x, y, z - r) || w.solidAt(x, y + r, z) || w.solidAt(x, y - r, z); }
}
