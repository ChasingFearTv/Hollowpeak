package hp;

/** Package-private game state checked by the scripted riding scene. */
public final class HorseCheck {
    public static boolean mounted(Player p) { return p.riding.mounted(); }
    public static double speed(Mob m) { return m.horse.speed; }
    public static void sleep(Game g, Mob m) { Tame.dose(g, m); }
    public static boolean legacy(Game g) throws java.io.IOException {
        // Reproduce the original format in the test directory without the horse extension.
        var dir = java.nio.file.Files.createTempDirectory(java.nio.file.Path.of("test-home"), "legacy-");
        g.pets.save(dir);
        try (var file = new java.io.RandomAccessFile(dir.resolve("pets.dat").toFile(), "rw")) {
            file.setLength(file.length() - 4 - 40 * g.pets.list.size());
        }
        Tame.All pets = new Tame.All(g);
        pets.load(dir);
        Mob old = pets.list.get(0);
        double speed = old.horse.speed;
        pets.load(dir);
        return pets.list.size() == 2 && old.name.equals(g.pets.list.get(0).name) &&
            old.tintA == g.pets.list.get(0).tintA && speed == pets.list.get(0).horse.speed &&
            speed >= 9.4 && !old.horse.young();
    }
    public static boolean inherited(Mob a, Mob b, Mob f) {
        return f.scale() <= .4 * Math.min(a.scale(),b.scale()) && f.m.h() == f.scale() * f.kind.h
            && (f.tintA == a.tintA || f.tintA == b.tintA) && (f.tintB == a.tintB || f.tintB == b.tintB)
            && f.horse.speed >= 9.4 && f.horse.speed <= 14.4 && f.horse.jump >= 7.3 && f.horse.jump <= 11.6;
    }
    public static boolean resting(Mob a, Mob b, Mob child) {
        return a.horse.rest > 0 && b.horse.rest > 0 && child.horse.young() && !child.horse.ready(child);
    }
    public static String traits(Game g) {
        StringBuilder s = new StringBuilder();
        for (Mob m : g.pets.list) s.append(m.name + "/" + m.scale() + "/" + m.horse.speed + "/" + m.horse.jump +
            "/" + m.tintA + "/" + m.tintB + "/" + m.horse.young() + "/" + (m.horse.rest > 0));
        return s.toString();
    }
    public static boolean grow(Game g) {
        Mob child = g.pets.list.get(2);
        for (Mob m : g.pets.list) m.horse.tick(m, 1201);
        return child.scale() == child.horse.adultScale && !child.horse.young() && g.pets.list.get(0).horse.rest == 0;
    }
}
