package hp;

import java.io.*;
import java.util.*;

/** A horse's build and colouring belong to the individual, even after a companion returns. */
final class Horse {
    private static final double DAY = 1200, REST = 300;
    double speed, jump, adultScale, childhood, rest;
    boolean busy;

    Horse(Mob m) {
        adultScale = m.scale();
        roll(m.rnd);
    }

    private void roll(Random r) {
        speed = 9.4 + 5 * Math.pow(r.nextDouble(), 2);
        jump = 7.3 + 4.3 * r.nextDouble();
    }

    boolean young() { return childhood > 0; }
    boolean ready(Mob m) {
        return !busy && !young() && rest <= 0 && m.tame != null && !m.dead() &&
            m.m.ground() && !m.m.water() && !m.m.lava() && m.stun() <= 0 && m.slumber() <= 0;
    }

    private void resize(Mob m, double scale) {
        m.scale(scale);
        m.m.w(m.kind.w * scale);
        m.m.h(m.kind.h * scale);
    }

    void tick(Mob m, double dt) {
        rest = Math.max(0, rest - dt);
        if (!young() || m.dead()) return;
        if (childhood > dt) { childhood -= dt; return; }
        // Wait for space if the foal was left in a low stall.
        double small = m.scale();
        resize(m, adultScale);
        if (!m.m.ground() || !m.m.free(m.x(), m.y() + .02, m.z())) {
            resize(m, small);
            return;
        }
        childhood = 0;
        m.g.toast(m.name + " is grown and ready to ride");
        Tame.hearts(m);
    }

    static Mob foal(Mob a, Mob b) {
        Mob m = new Mob(a.g, Actor.Kind.HORSE, a.x(), a.y(), a.z());
        Horse h = m.horse;
        h.adultScale = (a.scale() + b.scale()) * .5;
        h.resize(m, .39 * Math.min(a.scale(), b.scale()));
        h.childhood = DAY;
        m.tintA = m.rnd.nextBoolean() ? a.tintA : b.tintA;
        m.tintB = m.rnd.nextBoolean() ? a.tintB : b.tintB;
        h.speed = Math.clamp((a.horse.speed + b.horse.speed) * .5 + m.rnd.nextGaussian() * .65, 9.4, 14.4);
        h.jump = Math.clamp((a.horse.jump + b.horse.jump) * .5 + m.rnd.nextGaussian() * .55, 7.3, 11.6);
        return m;
    }

    static void beginRest(Mob a, Mob b) { a.horse.rest = b.horse.rest = REST; }

    // Keep the original companion records readable by older builds.
    private static final int MAGIC = 0x48525331;
    static void save(List<Mob> pets, DataOutputStream out) throws IOException {
        out.writeInt(MAGIC);
        for (Mob m : pets) if (m.horse != null) {
            Horse h = m.horse;
            out.writeDouble(h.speed); out.writeDouble(h.jump); out.writeDouble(h.adultScale);
            out.writeDouble(h.childhood); out.writeDouble(h.rest);
        }
    }

    static void load(List<Mob> pets, DataInputStream in) throws IOException {
        boolean legacy = in.available() == 0;
        if (!legacy && in.readInt() != MAGIC) throw new IOException("Unknown horse data");
        for (Mob m : pets) if (m.horse != null) {
            Horse h = m.horse;
            if (legacy) {
                h.roll(new Random(Objects.hash(m.name, m.tintA, m.tintB, m.scale())));
                h.adultScale = m.scale();
            } else {
                h.speed = in.readDouble(); h.jump = in.readDouble(); h.adultScale = in.readDouble();
                h.childhood = in.readDouble(); h.rest = in.readDouble();
            }
            h.resize(m, m.scale());
        }
    }
}
