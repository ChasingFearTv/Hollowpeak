import static org.lwjgl.glfw.GLFW.*;

import engine.anim.*;
import engine.audio.*;
import engine.combat.*;
import engine.core.*;
import engine.gfx.*;
import engine.phys.Mover;
import engine.ui.Ui;
import java.nio.file.Path;
import java.util.*;

/**
 * A complete small game made with the engine alone: rolling hills with grass, a hero to walk and fight with, and a sparring partner who goes limp when
 * beaten. Copy this file to begin something new. ./starter.sh plays it, ./starter.sh test lets a script play it and checks the outcome.
 *
 * W A S D walk, Shift run, Space jump, left and right mouse button attack, C dodge, Q next fighting style, Escape quits.
 */
public final class Starter {
    // ------------------------------------------------------------ the land
    static final int TILE = 32, REACH = 7;

    static double height(double x, double z) {
        return 20 + 3.5 * Math.sin(x * .045) * Math.cos(z * .038) + 1.2 * Math.sin(x * .13 + z * .09) + Math.max(0, Math.hypot(x, z) - 90) * .35;
    }
    static double[] normal(double x, double z) {
        double e = .25, dx = (height(x + e, z) - height(x - e, z)) / (2 * e), dz = (height(x, z + e) - height(x, z - e)) / (2 * e), l = Math.sqrt(dx * dx + dz * dz + 1);
        return new double[]{-dx / l, 1 / l, -dz / l};
    }

    /** Turns one tile of the land into geometry. Real games do this on worker threads, see Jobs. */
    static final class Land extends MeshWriter {
        MeshData tile(int tx, int tz) {
            begin(1024); Random r = new Random(tx * 31L + tz * 977L); int x0 = tx * TILE, z0 = tz * TILE, n = TILE + 1;
            for (int z = 0; z < n; z++) for (int x = 0; x < n; x++) {
                double[] k = normal(x0 + x, z0 + z); double rock = Math.max(0, Math.min(1, (.90 - k[1]) * 8));
                int colour = mix(hex(0x50702c), hex(0x7a776e), rock), weights = u8(1 - rock) | u8(rock) << 8;
                V(x, height(x0 + x, z0 + z), z, k[0], k[1], k[2], F_GROUND, colour, 0, 0, weights, 1, 0, 0, 1, 0, 0);
            }
            for (int z = 0; z < TILE; z++) for (int x = 0; x < TILE; x++) { int a = z * n + x; quad(a, a + n, a + n + 1, a + 1); }
            for (int i = 0; i < 9000; i++) {
                double x = r.nextDouble() * TILE, z = r.nextDouble() * TILE; double[] k = normal(x0 + x, z0 + z);
                if (k[1] > .90) tuft(x, height(x0 + x, z0 + z), z, k[0], k[2], r.nextDouble(), hex(0x587a30));
            }
            return finish();
        }
    }

    /** What bodies bump into. Boxes would be added here for houses and crates. */
    static final class Ground implements Mover.Space, Ragdoll.Ground {
        public int boxes(double x0, double y0, double z0, double x1, double y1, double z1, double[] out) { return 0; }
        public double density(double x, double y, double z) { return height(x, z) - y; }
        public double[] normal(double x, double y, double z) { return Starter.normal(x, z); }
        public int medium(double x, double y, double z) { return 0; }
        public boolean ready(double x, double z) { return true; }
        public boolean water(double x, double y, double z) { return false; }
        public double push(double x, double y, double z, double r, double[] n) {
            double[] k = Starter.normal(x, z); System.arraycopy(k, 0, n, 0, 3);
            return Math.max(0, (height(x, z) - y) * k[1] + r);
        }
    }

    // ------------------------------------------------------------ people
    /** A simple figure: volumes that melt together, each tied to a bone of the standard two-legged skeleton. */
    static Bodies.Mesh figure(Biped b, Rig rig) {
        int skin = 0xf0c8a4, shirt = 0x3f8f86, trousers = 0x5a4632, hair = 0x6a3a22; double hip = b.leg + .02, top = b.leg + b.torso, chin = top + b.neck;
        Sculpt s = new Sculpt(rig);
        s.group(.02, Sculpt.SKIN).ball("head", 0, chin + .11, .01, .095, .12, .105, skin, .02).cone("chest", 0, top - .02, 0, 0, chin + .02, 0, .045, .042, skin, .02);
        Rig.Bone hand = rig.get(rig.id("handL")); s.ball("handL", hand.tx, hand.ty, hand.tz, .038, .045, .04, skin, .01).mirror();
        s.group(.02, Sculpt.HAIR).ball("head", 0, chin + .155, -.02, .11, .105, .115, hair, .02);
        s.group(.022, Sculpt.CLOTH).cone("hips", 0, hip, 0, 0, hip + .14, 0, .125, .115, shirt, .04).cone("chest", 0, hip + .16, 0, 0, top - .07, 0, .115, .145, shirt, .05);
        limb(s, rig, "armL", .055, .045, shirt); limb(s, rig, "foreL", .046, .036, shirt);
        s.group(.022, Sculpt.CLOTH); limb(s, rig, "legL", .085, .06, trousers); limb(s, rig, "shinL", .06, .045, trousers);
        s.group(.02, Sculpt.LEATHER); limb(s, rig, "footL", .05, .042, 0x3a2a20);
        return s.build();
    }
    static void limb(Sculpt s, Rig rig, String bone, double r0, double r1, int colour) {
        Rig.Bone b = rig.get(rig.id(bone)); s.cone(bone, b.x, b.y, b.z, b.tx, b.ty, b.tz, r0, r1, colour, .02).mirror();
    }

    static final class Person {
        final Pose pose; final Mover body; final Fighter fighter; final Bodies.Mesh mesh, blade; final float[] hold = new float[12];
        double yaw, health = 100, hurt; int struck = -1; Ragdoll limp; double[] a0, b0, a1, b1;

        Person(Rig rig, Bodies.Mesh mesh, Bodies.Mesh blade, Ground ground, double x, double z) {
            pose = new Pose(rig); this.mesh = mesh; this.blade = blade; body = new Mover(ground); body.x = x; body.z = z; body.y = height(x, z) + .1;
            fighter = new Fighter(new Weapon("Training sword", Weapon.Kind.SWORD, 22));
        }
        /** Moves with the wished speed along x and z, then poses the skeleton. */
        void update(double dt, double wx, double wz, boolean running, Ground ground) {
            hurt = Math.max(0, hurt - dt * 4); if (limp != null) { limp.update(dt, ground); limp.apply(pose); return; }
            double drive = fighter.drive(); if (drive > 0) { wx = Math.sin(yaw) * drive; wz = Math.cos(yaw) * drive; }
            double k = Math.min(1, dt * (body.ground ? 10 : 2)); body.vx += (wx - body.vx) * k; body.vz += (wz - body.vz) * k; body.move(dt, 21, 40);
            double s = Math.sin(yaw), c = Math.cos(yaw); Motion.Travel t = fighter.travel;
            t.forward = body.vx * s + body.vz * c; t.left = body.vx * c - body.vz * s; t.vy = body.vy; t.ground = body.ground;
            double[] channels = fighter.update(dt, running, !body.ground); pose.clear();
            Motion.solve(pose, channels, fighter.weapon.kind.grip, null, fighter.attack != null ? fighter.edge : null);
            pose.solve(body.x, body.y, body.z, Q.axis(0, 1, 0, yaw), 1);
            a0 = a1; b0 = b1; a1 = point(fighter.weapon.kind.from); b1 = point(fighter.weapon.kind.to); if (a0 == null) { a0 = a1; b0 = b1; }
            fighter.trackEdge(Q.rot(Q.inv(Q.axis(0, 1, 0, yaw)), b1[0] - body.x, b1[1] - body.y, b1[2] - body.z), dt);
        }
        double[] hand() { int h = pose.rig.id("handR"); Rig.Bone b = pose.rig.get(h); return pose.point(h, b.x - .012, b.y - .055, b.z, 1); }
        /** A place along the weapon, in metres from the hand. */
        double[] point(double along) { double[] p = hand(), d = Q.rot(pose.wq[pose.rig.id("handR")], 0, 0, along); return new double[]{p[0] + d[0], p[1] + d[1], p[2] + d[2]}; }

        /** Does the blade touch the other one in this step? Every swing counts once. */
        Hits.Hit strikes(Person o) {
            if (limp != null || o.limp != null || !fighter.live() || o.struck == fighter.hitId()) return null;
            Hits.Hit h = Hits.sweep(o.pose, 1, -1, a0, b0, a1, b1, .11); if (h != null) o.struck = fighter.hitId(); return h;
        }
        void suffer(Person by, Hits.Hit at) {
            health -= by.fighter.weapon.damage; hurt = 1; double x = Math.sin(by.yaw), z = Math.cos(by.yaw); by.fighter.hitStop(.06);
            if (health > 0) { fighter.flinch(false); body.vx += x * 3; body.vz += z * 3; return; }
            limp = new Ragdoll(pose, 1, -1, new double[]{body.vx, body.vy, body.vz}, null); limp.hit(at.x, at.y, at.z, x * 5, 2.5, z * 5, .5);
        }
        void draw(Renderer r) {
            Camera c = r.cam; r.bodies.draw(mesh, pose.matrices(c.x, c.y, c.z, 1), -1, 0, 0, 0xffffff, 0xffffff, (float) hurt, 0, 0, 1); if (limp != null) return;
            double[] p = hand(); Pose.put(hold, 0, pose.wq[pose.rig.id("handR")], p[0] - c.x, p[1] - c.y, p[2] - c.z, 0, 0, 0, 1, 1, 1);
            r.bodies.draw(blade, hold, -1, 0, 0, 0xffffff, 0xffffff, 0, 0, 0, 1);
        }
    }

    // ------------------------------------------------------------ the game
    public static void main(String[] args) throws Exception {
        boolean test = args.length > 0 && args[0].equals("test"); Quality quality = new Quality(); quality.preset(2); quality.rt(0);
        Window window = new Window("Starter", 1600, 900, false, test, false); window.vsync(!test); window.capture(true);
        Renderer renderer = new Renderer(quality); renderer.resize(window.w, window.h); renderer.sky.set(.40); renderer.sky.seaLevel = -50;
        Audio audio = new Audio(!test); Synth synth = new Synth(5); audio.define("swing", Synth.render(.22, .5, synth.noise(t -> 900 + 1600 * Synth.hump(t, .05, .2), 2, 1)));
        audio.define("hit", Synth.render(.18, .8, synth.noise(420, 1.2, 0)));

        Land land = new Land(); Scene scene = renderer.scene; scene.beginFrame(1L << 30);
        for (int z = -REACH; z < REACH; z++) for (int x = -REACH; x < REACH; x++) scene.add(land.tile(x, z), x * TILE, 0, z * TILE, 1024, 0);
        scene.endFrame();

        Biped build = new Biped(); build.cape = build.tail = false; Rig rig = build.rig(); Bodies.Mesh figure = figure(build, rig); Ground ground = new Ground();
        Bodies.Mesh blade = new Shape().paint(Sculpt.METAL, 0xd8dde6).box(0, 0, .52, .006, .026, .42).paint(Sculpt.METAL, 0xd0a040).box(0, 0, .09, .02, .09, .015)
            .paint(Sculpt.LEATHER, 0x5a3a26).box(0, 0, -.02, .016, .018, .09).build();
        Person hero = new Person(rig, figure, blade, ground, 0, 0), partner = new Person(rig, figure, blade, ground, 1, 6); partner.yaw = Math.PI;

        Camera cam = renderer.cam; double yaw = Math.PI, pitch = -.18, time = 0, moved = 0; int swings = 0, hits = 0, frames = 0; long last = System.nanoTime();
        while (!window.closing() && !(test && time > 9)) {
            window.poll(); long now = System.nanoTime(); double dt = test ? 1 / 60.0 : Math.min(.05, (now - last) / 1e9); last = now; time += dt; frames++;
            if (test) script(window, time, yaw, hero, partner);
            if (window.pressed(GLFW_KEY_ESCAPE)) window.close();
            yaw += window.dx * .0024; pitch = Math.max(-1.2, Math.min(.9, pitch - window.dy * .0024));

            // walking is relative to the camera; the body turns towards where it goes
            double f = (window.key(GLFW_KEY_W) ? 1 : 0) - (window.key(GLFW_KEY_S) ? 1 : 0), r = (window.key(GLFW_KEY_D) ? 1 : 0) - (window.key(GLFW_KEY_A) ? 1 : 0), l = Math.hypot(f, r);
            boolean run = window.key(GLFW_KEY_LEFT_SHIFT); double speed = l == 0 ? 0 : (run ? 6.4 : 3.6) / l, s = Math.sin(yaw), c = Math.cos(yaw);
            double wx = (s * f + c * r) * speed, wz = (-c * f + s * r) * speed; if (l > 0 && !hero.fighter.busy()) hero.yaw += turn(Math.atan2(wx, wz) - hero.yaw) * Math.min(1, dt * 12);
            if (window.pressed(GLFW_KEY_SPACE) && hero.body.ground) hero.body.vy = 7.2;
            if (window.clicked(0)) hero.fighter.press(1); if (window.clicked(1)) hero.fighter.press(2); if (window.pressed(GLFW_KEY_C)) hero.fighter.dodge(l > 0); if (window.pressed(GLFW_KEY_Q)) hero.fighter.weapon.nextStyle();

            double x0 = hero.body.x, z0 = hero.body.z; hero.update(dt, wx, wz, run && l > 0, ground); partner.update(dt, 0, 0, false, ground); moved += Math.hypot(hero.body.x - x0, hero.body.z - z0);
            if (hero.fighter.swing != swings) { swings = hero.fighter.swing; audio.at("swing", hero.body.x, hero.body.y + 1.2, hero.body.z, .7, 1); }
            renderer.fx.begin(cam, dt); Hits.Hit hit = hero.strikes(partner);
            if (hit != null) { hits++; partner.suffer(hero, hit); audio.at("hit", hit.x, hit.y, hit.z, 1, 1); renderer.fx.burst(Fx.SPARK, 14, hit.x, hit.y, hit.z, .1, 4, .05, .5, 0xffffe0a0, 1, 9); }

            double back = 4.2, cp = Math.cos(pitch); cam.yaw = yaw; cam.pitch = pitch; cam.x = hero.body.x - s * cp * back; cam.z = hero.body.z + c * cp * back;
            cam.y = Math.max(hero.body.y + 1.6 - Math.sin(pitch) * back, height(cam.x, cam.z) + .3); audio.listener(cam.x, cam.y, cam.z, yaw, 0); audio.update(dt);
            renderer.player[0] = (float) (hero.body.x - cam.x); renderer.player[1] = (float) (hero.body.y - cam.y); renderer.player[2] = (float) (hero.body.z - cam.z);
            hero.draw(renderer); partner.draw(renderer);

            Ui ui = renderer.ui; ui.begin(window.w, window.h, window.h / 1080f); ui.panel(24, 24, 330, 74, 10, 0xc0141c24, 0x60ffffff, 1);
            ui.text(hero.fighter.style().name, 40, 54, 22, 0xffffffff, 0, 0); ui.rect(40, 68, 298, 10, 5, 0x50ffffff); ui.rect(40, 68, (float) (298 * hero.fighter.stamina / hero.fighter.maxStamina), 10, 5, 0xff7ad05a);
            renderer.frame(dt); if (test && (frames == 90 || frames == 250 || frames == 500)) renderer.screenshot(Path.of("shots", "starter" + frames + ".png")); window.swap();
        }
        audio.close(); window.destroy();
        if (test) {
            System.out.printf("walked %.1f m, %d swings, %d hits, partner %s%n", moved, swings, hits, partner.limp != null ? "went limp" : "still stands with " + partner.health);
            boolean ok = moved > 3 && swings >= 5 && hits >= 5 && partner.limp != null && partner.limp.centre()[1] < height(partner.body.x, partner.body.z) + .8;
            System.out.println(ok ? "starter game ok" : "FAIL starter game"); System.exit(ok ? 0 : 1);
        }
        System.exit(0);
    }
    static double turn(double a) { return a - Math.PI * 2 * Math.round(a / (Math.PI * 2)); }

    /** Plays by itself: walks up to the partner and attacks until they fall. */
    static void script(Window w, double time, double yaw, Person hero, Person partner) {
        double dx = partner.body.x - hero.body.x, dz = partner.body.z - hero.body.z, far = Math.hypot(dx, dz);
        w.fakeMove(turn(Math.atan2(dx, -dz) - yaw) / .0024 * .15, 0); w.fake(GLFW_KEY_W, far > 1.3 && partner.limp == null && time > .5);
        if (partner.limp == null && !hero.fighter.busy()) hero.yaw += turn(Math.atan2(dx, dz) - hero.yaw) * .2;
        w.fakeMouse(0, far < 1.8 && partner.limp == null && (int) (time * 5) % 2 == 0);
    }
}
