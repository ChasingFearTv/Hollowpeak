package hp;
import engine.anim.*; import engine.combat.*; import engine.gfx.*;

/**
 * The hero's own arms and whatever they hold, as seen in first person. They are drawn a third as large and a third as far away, which looks the
 * same but never reaches into a wall. hand() and muzzle() tell where they seem to be, so that magic and shots start there.
 */
final class Hands {
    /** How much smaller and nearer everything is: a third at most, less close to a wall. */ private double S = .30, room = 9; /** The farthest any of it can be from the eyes. */ float far() { return (float) (S * 2.2); }
    private final Game g; private final Player p; private Pose pose; private final Fingers fingers = new Fingers(); final FirstPerson f = new FirstPerson(); private double lastYaw, lastPitch, age; private Items.Tool lastTool; private int lastId = -1; private double[] at = new double[3], q = Q.id(); private boolean ready;
    Hands(Player p) { this.p = p; g = p.g; }
    private Actor a() { return p.a; }

    /** Call after the camera has moved. */
    void update(double dt) {
        Actor a = a(); Rig r = a.model.rig; if (pose == null || pose.rig != r) pose = new Pose(r); pose.like(a.pose); Camera c = g.cam; age += dt; Items.Stack h = p.held(); int id = h == null ? 0 : h.id; if(a.tool!=lastTool) ads=0; if (a.tool != lastTool || h != null && h.tool == null && id != lastId || h == null && lastId != 0) { f.draw(); } lastTool = a.tool; lastId = id;
        FirstPerson.Hold k = g.build.on || boat() ? FirstPerson.Hold.EMPTY : a.tool != null ? FirstPerson.Hold.WEAPON : h == null || h.tool != null ? FirstPerson.Hold.EMPTY : Blocks.block(id) && solid(id) ? FirstPerson.Hold.BLOCK : FirstPerson.Hold.ITEM; double[] ch = f.update(dt, a.f, k, Actor.wrap(lastYaw - c.yaw), c.pitch - lastPitch, p.sprinting); lastYaw = c.yaw; lastPitch = c.pitch;
        boolean staff=a.tool!=null && a.tool.type==Items.Type.STAFF;
        if(id==Items.BOW && !g.build.on && !p.climbing) {
            ch=ch.clone();
            double pull=p.drawTime;
            ch[Motion.RX]=-.26+.125*pull; ch[Motion.RY]=1.29+.085*pull; ch[Motion.RZ]=.48+.115*pull;
            ch[Motion.BX]=.02; ch[Motion.BY]=.98; ch[Motion.BZ]=.10;
            ch[Motion.LX]=.30-.33*pull; ch[Motion.LY]=1.04+.29*pull; ch[Motion.LZ]=.22-.22*pull;
            ch[Motion.ER]=.15; ch[Motion.EL]=.2; ch[Motion.LON]=0;
        }
        a.thick(pose);
        if(a.tool!=null) {
            pose.thick[0]*=handScale(a.tool);
            pose.thick[1]*=handScale(a.second==null?a.tool:a.second);
        } else if(id==Items.BOW) pose.thick[0]*=.80;
        Motion.solve(pose, ch, a.support()*handScale(a.tool), null, f.edge); room(dt); q = Q.mul(Q.mul(Q.axis(0, 1, 0, Math.PI - c.yaw + f.yaw), Q.axis(1, 0, 0, -c.pitch - f.pitch)), Q.axis(0, 0, 1, f.roll)); double[] e = Q.rot(q, staff?.12:0, eye(r) + (staff?.155:a.tool != null && !a.tool.type.gun() ? .08 : 0), -FirstPerson.BACK - (staff?.24:a.tool != null && !a.tool.type.gun() ? .13 : 0)); double s = size(); for (int i = 0; i < 3; i++) at[i] = -e[i] * s; for (int i = 0; i < 2; i++) { fingers.held[i] = k == FirstPerson.Hold.EMPTY && p.boat != null ? Fingers.GRIP : a.f.travel.climb || a.f.travel.swim || a.f.travel.glide ? null : a.f.hand(i, k == FirstPerson.Hold.WEAPON, ch[Motion.LON]); if (fingers.held[i] != null && a.tool != null) fingers.held[i] = Fingers.around(fingers.held[i], pose.thick[i]); } if (fingers.held[0] == null && (k == FirstPerson.Hold.ITEM || k == FirstPerson.Hold.BLOCK) && !a.f.playing("place")) fingers.held[0] = id==Items.BOW?Fingers.around(Fingers.GRIP,pose.thick[0]):k == FirstPerson.Hold.ITEM ? Fingers.PINCH : Fingers.HOLD; fingers.update(pose, ch, dt, s); pose.solve(at[0], at[1], at[2], q, s);
        ready = true;
        if (a.tool != null && a.tool.type.gun()) { Gear.Look l = g.gear.tool(a.tool);
            ads=Math.clamp(ads+(a.f.aiming && a.f.dodge<0?1:-1)*dt*7,0,1);
            if(ads>0) {
                double blend=ads*ads*(3-2*ads);
                double[] axis=view(), corrected=Q.mul(Q.mul(axis,Q.inv(pose.held(0))),q);
                double[] rot=Q.lerp(q,corrected,blend);
                pose.solve(at[0],at[1],at[2],rot,s);
                double[] hand=grip(0);
                double[] goal=Q.rot(axis,0,-(l.cy+l.dy*.5+.012)*a.size()*S,Math.max(.46,.20-l.cz+l.dz*.5)*S);
                pose.solve(at[0]+(goal[0]-hand[0])*blend,at[1]+(goal[1]-hand[1])*blend,at[2]+(goal[2]-hand[2])*blend,rot,s);
            }
            double[] m = grip(0), o = Q.rot(pose.held(0), 0, l.muzzleY, l.muzzleZ); a.muzzle[0] = c.x + m[0] / S + o[0]; a.muzzle[1] = c.y + m[1] / S + o[1]; a.muzzle[2] = c.z + m[2] / S + o[2]; }
    }
    /** Finds out how much room there is towards the hands and the tip of what they hold. */
    private void room(double dt) {
        double want = .30; if (ready) { Actor a = a(); Camera c = g.cam; Weapon w = a.f.weapon; double len = a.tool == null ? .25 : a.tool.type.gun() ? .7 : w.kind.to * w.reach; for (int i = 0; i < 2; i++) { double[] o = grip(i), d = Q.rot(turn(i), 0, 0, 1); for (int k = i; k < 2; k++) { double u = k == 0 ? len : .1, x = o[0] / S + d[0] * u, y = o[1] / S + d[1] * u, z = o[2] / S + d[2] * u, l = Math.sqrt(x * x + y * y + z * z); if (l < .1) continue; Space.Ray r = g.space.ray(c.x, c.y, c.z, x / l, y / l, z / l, l + .1, false); if (r != null) want = Math.min(want, Math.max(.075, (r.t - .02) / l)); } } Space.Ray r = g.space.ray(c.x, c.y, c.z, c.fx(), c.fy(), c.fz(), 2, false); if (r != null) want = Math.min(want, Math.max(.075, r.t * .5)); }
        S = want < S ? want : S + (want - S) * Math.min(1, dt * 8);
    }
    private static double handScale(Items.Tool t) {
        if(t==null || t.type.gun() || t.type==Items.Type.FLAIL) return 1;
        return t.type==Items.Type.STAFF?.64:.85;
    }
    private boolean boat() { return p.boat != null; } private static boolean solid(int id) { byte k = Blocks.KIND[id]; return k != Blocks.K_PLANT; }
    private static double eye(Rig r) { double as = (len(r, "armL", "foreL") + len(r, "foreL", "handL")) / .525; return r.get(r.id("armL")).y + (FirstPerson.EYE - 1.385) * as; } private static double len(Rig r, String a, String b) { Rig.Bone p = r.get(r.id(a)), q = r.get(r.id(b)); return Math.sqrt((p.x - q.x) * (p.x - q.x) + (p.y - q.y) * (p.y - q.y) + (p.z - q.z) * (p.z - q.z)); }
    private double size() { return a().model.scale * a().scale() * S; }
    /** Middle of the fist, relative to the camera and as small as it is drawn. */ private double[] grip(int side) { return pose.grip(side, size()); }
    /** Where the hand seems to be in the world. */ double[] hand(int side) { if (!ready) return a().grip(side, a().model.scale * a().scale()); double[] o = grip(side); return new double[]{g.cam.x + o[0] / S, g.cam.y + o[1] / S, g.cam.z + o[2] / S}; }
    double[] turn(int side) { return pose.held(side); }

    private final Flail chain = new Flail(); private double chainAge;
    void draw() {
        if (!ready) return; Actor a = a(); Bodies B = g.R.bodies; float gone = (float) (1 - a.vis()), hurt = (float) (a.hurt() > .35 ? 1 : a.hurt() * 1.5); int arms = 1 << 2 | 1 << 3 | 1 << 4 | 1 << 5; Figure.draw(B, g.cast, a.model, a.fit(), a.person, a.worn, a.wear, pose.matrices(0, 0, 0, size()), arms, 0, a.looks, a.tintA, a.tintB, hurt, gone, a.ghost, -1, true);
        Items.Tool t = a.tool; Items.Stack h = p.held(); Wear sh = a.worn[Wear.Slot.SHIELD.ordinal()]; if (sh != null && a.f.weapon.kind.oneHand() && (h == null || h.tool != null) && !g.build.on && !p.gliding && !p.climbing && !a.f.travel.swim && p.boat == null) { double[][] o = Actor.shield(pose.rig, pose, true, true, size(), a.size() * S, .55 + .45 * a.f.guarding(), false); g.gear.hold(g.gear.shield(sh), o[0][0], o[0][1], o[0][2], o[1], a.size() * S * .86, hurt, gone, 0); }
        if (g.build.on || p.gliding || a.f.travel.swim && t == null || p.climbing) return;
        if (t != null) { Gear.Look l = g.gear.tool(t); if (t.type == Items.Type.FLAIL) { double[] o = grip(0), e = Q.rot(turn(0), 0, 0, l.ringZ * a.size() * S); for (int i = 0; i < 3; i++) o[i] += e[i]; chain.step(o, a.size() * S, Math.max(0, Math.min(.05, age - chainAge)), Actor.FALL); chainAge = age; chain.draw(g.gear, g.gear.ball(t), g.gear.link(), new double[3], a.size() * S, hurt, gone, 0); } for (int i = 0; i < (l.pair || a.second!=null ? 2 : 1); i++) { double[] o = grip(i); g.gear.hold(i==1 && a.second!=null?g.gear.tool(a.second):l, o[0], o[1], o[2], turn(i), a.size() * S * handScale(i==1 && a.second!=null?a.second:t), hurt, gone, 0); } if (!t.type.gun()) gleam(t); trail(t); }
        else if(h!=null && h.id==Items.BOW) {
            double[] o=grip(0),axis=Q.mul(view(),Q.axis(0,0,1,.29-.13*p.drawTime));
            Bow.held(g,p,o[0],o[1],o[2],axis,S*.80,hurt,gone);
        }
        else if (h != null && h.tool == null) { double[] o = grip(0), w = turn(0); boolean block = Blocks.block(h.id) && solid(h.id); double[] up = Q.rot(w, 0, block ? .125 : .082, block ? .03 : Blocks.block(h.id) ? .11 : .075); double z = block ? .19 : Blocks.block(h.id) ? .30 : .165; g.gear.draw(block && p.shape != 0 && Build.building(h.id) ? g.gear.form(h.id, p.shape) : g.gear.of(h), o[0] + up[0] * S, o[1] + up[1] * S, o[2] + up[2] * S, block ? Q.mul(q, Q.euler(-.12, .62, 0)) : h.id==Items.JELLY?Q.mul(view(),Q.euler(.3,0,0)):Q.mul(w, Q.euler(-.35, 0, 0)), z * S, 0, -1); }
    }
    /** Light around precious weapons. */
    private void gleam(Items.Tool t) { int rq = t.rarity.ordinal(); if (rq == 0) return; Weapon.Kind k = a().f.weapon.kind; double[] s = hand(0), d = Q.rot(turn(0), 0, 0, 1); double pu = .85 + .15 * Math.sin(age * 2.6), len = k.to * a().f.weapon.reach; for (int i = 0; i < 5; i++) { double u = (.18 + i * .2) * len; g.fx.flash(s[0] + d[0] * u, s[1] + d[1] * u, s[2] + d[2] * u, (.12 + len * .10 + rq * .025) * pu, (6 + rq * 9) << 24 | t.rarity.color, 1 + rq * .7); } }
    private final java.util.ArrayList<double[]> trail = new java.util.ArrayList<>(); private double trailAge;
    /** The light a swing leaves behind, kept in front of the eyes while the head turns. */
    private void trail(Items.Tool t) {
        double dt = Math.min(.1, age - trailAge); trailAge = age; Fighter x = a().f; for (int i = trail.size() - 1; i >= 0; i--) { trail.get(i)[6] -= dt * 6; if (trail.get(i)[6] <= 0) trail.remove(i); } Attack k = x.attack; double[] back = Q.inv(view());
        if (k != null && (k.limb == Attack.Limb.WEAPON || k.limb == Attack.Limb.OFFHAND) && x.time > k.from - .05 && x.time < k.to + .04) { int side = k.limb == Attack.Limb.WEAPON ? 0 : 1; double[] o = grip(side), d = Q.rot(turn(side), 0, 0, 1); double to = x.weapon.kind.to * x.weapon.reach, from = to * .45; double[] n = Q.rot(back, o[0] / S + d[0] * from, o[1] / S + d[1] * from, o[2] / S + d[2] * from), e = Q.rot(back, o[0] / S + d[0] * to, o[1] / S + d[1] * to, o[2] / S + d[2] * to); trail.add(new double[]{n[0], n[1], n[2], e[0], e[1], e[2], 1}); }
        if (trail.size() < 2) return; double[] v = view(); java.util.ArrayList<double[]> l = new java.util.ArrayList<>(); Camera c = g.cam; for (double[] s : trail) { double[] n = Q.rot(v, s[0], s[1], s[2]), e = Q.rot(v, s[3], s[4], s[5]); l.add(new double[]{c.x + n[0], c.y + n[1], c.z + n[2], c.x + e[0], c.y + e[1], c.z + e[2], s[6]}); } g.fx.ribbon(l, a().streak(), 1.2 + (t.gem > 0 ? 1.2 : 0) + t.rarity.ordinal() * .5);
    }
    private double ads;
    private double[] view() { Camera c = g.cam; return Q.mul(Q.axis(0, 1, 0, Math.PI - c.yaw), Q.axis(1, 0, 0, -c.pitch)); }
}
