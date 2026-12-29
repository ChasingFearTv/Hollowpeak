package hp;

import engine.audio.*;
import engine.core.*;
import engine.gfx.Pictures;
import java.nio.*;
import java.nio.file.*;
import java.util.*;
import org.lwjgl.stb.STBVorbis;
import org.lwjgl.system.*;

/**
 * The player's own music: files in art/music, OGG (Vorbis) or WAV, named after where they belong ("Forest" is a land, "Boss 2" a second piece for bosses). They are packed once, in the background,
 * and take the place of the piece that came with the game. See MUSIC LIST.txt in that folder.
 */
final class Music {
    private Music() { }
    /** What a file may be called, and the moment it is for. */
    private static final Map<String, String> MOMENT = new HashMap<>(); private static final Set<String> OWN = java.util.concurrent.ConcurrentHashMap.newKeySet();
    static { String[][] m = {{"tune_title", "title", "menu", "mainmenu", "maintheme", "theme"}, {"tune_day", "day", "explore", "exploring", "world", "overworld"}, {"tune_night", "night"}, {"tune_town", "town", "village", "city"}, {"tune_inn", "townnight", "villagenight", "inn", "tavern"}, {"tune_cave", "cave", "caves", "mine", "underground"}, {"tune_dungeon", "dungeon", "crypt", "lair"}, {"tune_battle", "battle", "fight", "combat"}, {"tune_boss", "boss", "bossfight", "bossbattle"}, {"tune_deepwell", "deepwell", "lizardvillage", "lizards"}, {"tune_snow", "snow"}, {"tune_desert", "desert"}, {"tune_forest", "forest"}}; for (String[] a : m) for (int i = 1; i < a.length; i++) MOMENT.put(a[i], a[0]);
        for (int i = 0; i < Gen.BIOMES.length; i++) { String k = key(Gen.BIOMES[i]); MOMENT.put(k, "tune_" + k); MOMENT.put(k + "night", "tune_" + k + "night"); } for (Actor.Kind k : Actor.Kind.values()) MOMENT.putIfAbsent(key(k.model), "tune_" + key(k.model)); }
    static String key(String s) { return s.toLowerCase(Locale.ROOT).replaceAll("[^a-z]", ""); }
    static boolean has(String tune) { return OWN.contains(tune); }
    /** For which moment a file is, or null: numbers and brackets at the end only tell pieces apart. */ static String moment(String file) { return MOMENT.get(key(file.replaceAll("\\.[^.]*$", ""))); }
    static void load(Jobs j, Audio a, Map<String, List<Path>> m) {
        Path dir = Path.of(System.getProperty("engine.music", Pictures.dir.resolve("music").toString())); if (!Files.isDirectory(dir)) return; TreeMap<String, List<Path>> got = new TreeMap<>();
        try (var f = Files.walk(dir, 2)) { for (Path p : f.sorted().toList()) { String n = p.getFileName().toString(), e = n.toLowerCase(Locale.ROOT); if (!Files.isRegularFile(p) || e.endsWith(".txt")) continue; if (!e.endsWith(".ogg") && !e.endsWith(".wav")) { Log.info("music: " + n + " is not OGG or WAV, please save it as one of them"); continue; } String t = moment(n); if (t == null) { Log.info("music: nobody knows when to play " + n + ", see MUSIC LIST.txt"); continue; } got.computeIfAbsent(t, k -> new ArrayList<>()).add(p); } } catch (java.io.IOException e) { Log.info("cannot read the music: " + e); }
        for (var e : got.entrySet()) j.submit(20, () -> { List<Path> l = new ArrayList<>(); for (Path p : e.getValue()) try { l.add(packed(p)); } catch (Exception x) { Log.info("music: cannot read " + p.getFileName() + ": " + x.getMessage()); } if (l.isEmpty()) return; a.stream(e.getKey(), l.toArray(new Path[0])); OWN.add(e.getKey()); Log.info("music of your own: " + e.getKey().substring(5) + " (" + l.size() + ")"); });
    }
    /** The packed copy of a piece, made once and again when the file changes. */
    static Path packed(Path p) throws java.io.IOException {
        Path home = Store.dir(); if (home == null) home = Path.of(System.getProperty("java.io.tmpdir")); Path to = home.resolve("music_" + key(p.getFileName().toString()) + "_" + Long.toHexString(Files.size(p) * 31 + Files.getLastModifiedTime(p).toMillis()) + ".qoa"); if (Files.exists(to)) return to; byte[] b = p.toString().toLowerCase(Locale.ROOT).endsWith(".ogg") ? ogg(p) : wav(Files.readAllBytes(p));
        Files.createDirectories(to.getParent()); Path part = Files.createTempFile(to.getParent(), "music", ".part"); Files.write(part, b); Files.move(part, to, StandardCopyOption.REPLACE_EXISTING); return to;
    }
    private static byte[] ogg(Path p) throws java.io.IOException {
        byte[] a = Files.readAllBytes(p); ByteBuffer in = MemoryUtil.memAlloc(a.length); in.put(a).flip(); try (MemoryStack s = MemoryStack.stackPush()) { IntBuffer c = s.mallocInt(1), r = s.mallocInt(1); ShortBuffer o = STBVorbis.stb_vorbis_decode_memory(in, c, r); if (o == null) throw new java.io.IOException("it is not OGG Vorbis (Opus inside an OGG is not known)"); try { int ch = c.get(0), n = o.remaining() / ch; short[] v = new short[n * Math.min(2, ch)]; int q = Math.min(2, ch); for (int i = 0; i < n; i++) for (int k = 0; k < q; k++) v[i * q + k] = o.get(i * ch + k); return Qoa.pack(v, q, r.get(0)); } finally { org.lwjgl.system.libc.LibCStdlib.free(o); } } finally { MemoryUtil.memFree(in); }
    }
    /** Plain samples of 8, 16, 24 or 32 bits, whole numbers or fractions. */
    static byte[] wav(byte[] a) throws java.io.IOException {
        ByteBuffer b = ByteBuffer.wrap(a).order(ByteOrder.LITTLE_ENDIAN); if (a.length < 44 || b.getInt(0) != 0x46464952 || b.getInt(8) != 0x45564157) throw new java.io.IOException("it is not a WAV file"); int o = 12, form = 0, ch = 0, rate = 0, bits = 0;
        while (o + 8 <= a.length) { int id = b.getInt(o), l = b.getInt(o + 4); o += 8; if (id == 0x20746d66) { form = b.getShort(o) & 0xffff; ch = b.getShort(o + 2); rate = b.getInt(o + 4); bits = b.getShort(o + 14); if (form == 0xfffe && l >= 26) form = b.getShort(o + 24) & 0xffff; }
            else if (id == 0x61746164) { if (ch < 1 || rate < 1 || !(form == 1 && (bits == 8 || bits == 16 || bits == 24 || bits == 32) || form == 3 && bits == 32)) throw new java.io.IOException("this kind of WAV is not known (" + form + ", " + bits + " bits)"); if (l < 0 || l > a.length - o) l = a.length - o; int w = bits / 8, n = l / (w * ch), q = Math.min(2, ch); short[] v = new short[n * q]; for (int i = 0; i < n; i++) for (int k = 0; k < q; k++) { int p = o + (i * ch + k) * w; v[i * q + k] = (short) (form == 3 ? Math.max(-32768, Math.min(32767, Math.round(b.getFloat(p) * 32767))) : w == 1 ? (a[p] & 255) - 128 << 8 : w == 2 ? b.getShort(p) : w == 3 ? b.getShort(p + 1) : b.getShort(p + 2)); } return Qoa.pack(v, q, rate); }
            o += Math.max(0, l) + (l & 1); }
        throw new java.io.IOException("there is no sound in it");
    }
}
