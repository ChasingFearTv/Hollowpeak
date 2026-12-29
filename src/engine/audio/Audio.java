package engine.audio;

import static org.lwjgl.openal.AL11.*;
import static org.lwjgl.openal.EXTEfx.*;

import engine.core.Log;
import java.util.*;
import java.util.concurrent.*;
import org.lwjgl.openal.*;

/** Positional sound, interface sound, looping ambience and music. Sounds are plain sample arrays, defined by the game from any thread. */
public class Audio {
    public static final int RATE = 44100;
    public float master = .8f, effects = 1, music = .55f;
    private long device, context;
    private final boolean on;
    private boolean efx;
    private int slot, reverb;
    private final int[] source = new int[40];
    private final Map<String, int[]> buffers = new HashMap<>(); private final Map<String, Integer> lastOne = new HashMap<>(); private final Map<String, java.nio.file.Path[]> streams = new java.util.concurrent.ConcurrentHashMap<>(); private final Random rnd = new Random();
    private final ConcurrentLinkedQueue<Object[]> incoming = new ConcurrentLinkedQueue<>();
    private final Map<String, Loop> loops = new HashMap<>();
    private final Map<String, Long> lastPlayed = new HashMap<>();
    private double lx, ly, lz;
    private float room, roomNow = -1;

    private static final class Loop { int src; String name; float want, now; boolean music; Stream stream; double rest; int one = -1; /** A track is played once from its start to its end (see track): how loud at most, how fast it fades, how long it has played and how long it is. */ boolean track; float peak = 1; double speed = .8, time, length; }
    /** A long recording that is unpacked while it plays, by a thread of its own; it starts again at its end, unless it is to be heard once. */
    private static final class Stream { volatile Qoa file; int at; volatile boolean dead, once, over; final java.nio.file.Path path; final ArrayBlockingQueue<short[]> ready = new ArrayBlockingQueue<>(3); final ArrayDeque<Integer> free = new ArrayDeque<>(); final int[] all = new int[5]; Stream(java.nio.file.Path p) { path = p; }
        /** Unpacks the next half second if there is room for it. */ boolean fill() { if (dead || over || ready.remainingCapacity() == 0) return false; try { if (file == null) file = Qoa.open(java.nio.file.Files.readAllBytes(path)); short[] s = new short[Qoa.FRAME * 5 * file.channels]; int n = 0; boolean end = false; for (int i = 0; i < 5; i++) { n += file.frame(at, s, n * file.channels); if (++at >= file.frames()) { at = 0; end = true; break; } } if (n > 0) ready.offer(n * file.channels == s.length ? s : Arrays.copyOf(s, n * file.channels)); if (end && once) over = true; return true; } catch (Exception e) { dead = true; Log.info("cannot play " + path + ": " + e); return false; } } }
    private final CopyOnWriteArrayList<Stream> live = new CopyOnWriteArrayList<>(); private Thread reader;
    private void read() { while (reader != null) { boolean busy = false; for (Stream s : live) busy |= s.fill(); if (!busy) try { Thread.sleep(20); } catch (InterruptedException e) { return; } } }

    /** Pass false for a silent instance, used by tests. */
    public Audio(boolean wanted) {
        boolean good = false;
        if (wanted) try {
            device = ALC11.alcOpenDevice((java.nio.ByteBuffer) null);
            if (device != 0) {
                context = ALC11.alcCreateContext(device, (int[]) null);
                ALC11.alcMakeContextCurrent(context);
                ALCCapabilities c = ALC.createCapabilities(device);
                AL.createCapabilities(c);
                for (int i = 0; i < source.length; i++) source[i] = alGenSources();
                alDistanceModel(AL_INVERSE_DISTANCE_CLAMPED);
                good = alGetError() == AL_NO_ERROR;
                if (c.ALC_EXT_EFX) {
                    slot = alGenAuxiliaryEffectSlots(); reverb = alGenEffects();
                    alEffecti(reverb, AL_EFFECT_TYPE, AL_EFFECT_REVERB);
                    alEffectf(reverb, AL_REVERB_DECAY_TIME, 2.8f); alEffectf(reverb, AL_REVERB_GAIN, .5f); alEffectf(reverb, AL_REVERB_LATE_REVERB_GAIN, 1.6f);
                    alAuxiliaryEffectSloti(slot, AL_EFFECTSLOT_EFFECT, reverb); alAuxiliaryEffectSlotf(slot, AL_EFFECTSLOT_GAIN, 0);
                    efx = alGetError() == AL_NO_ERROR;
                    if (efx) for (int s : source) alSource3i(s, AL_AUXILIARY_SEND_FILTER, slot, 0, AL_FILTER_NULL);
                }
            }
        } catch (Throwable t) { Log.info("no sound: " + t); }
        on = good;
    }

    /** Registers a mono sound (samples from -1 to 1). May be called from a worker thread; it becomes playable shortly after. */
    public void define(String name, float[] mono) { short[] s = new short[mono.length]; for (int i = 0; i < s.length; i++) s[i] = (short) (Math.max(-1, Math.min(1, mono[i])) * 32000); incoming.add(new Object[]{name, s, false}); }
    /** Registers several takes of a mono sound; every time another one is played. */
    public void define(String name, short[][] takes) { incoming.add(new Object[]{name, takes, false}); }
    /** Registers one take with a rate of its own, such as speech. */
    public void define(String name, short[] mono, int rate) { incoming.add(new Object[]{name, mono, false, rate}); }
    /** Registers long recordings (packed files) that are read while they play; one of them is chosen each time the loop starts anew. */
    public void stream(String name, java.nio.file.Path... files) { streams.put(name, files); }
    /** Is there a sound of this name? Those still on their way count too. */ public boolean knows(String name) { return streams.containsKey(name) || takes(name) != null; }
    /** A name ending in _something falls back to the one without it. */
    private int[] takes(String name) { int[] b = buffers.get(name); if (b != null) return b; int i = name.lastIndexOf('_'); return i > 0 ? buffers.get(name.substring(0, i)) : null; }
    /** Registers a stereo sound, left and right interleaved. */
    public void defineStereo(String name, float[] lr) { short[] s = new short[lr.length]; for (int i = 0; i < s.length; i++) s[i] = (short) (Math.max(-1, Math.min(1, lr[i])) * 32000); incoming.add(new Object[]{name, s, true}); }

    /** Plays a sound at a place in the world. */
    public void at(String name, double x, double y, double z, double gain, double pitch, double from) { at(name, x, y, z, gain, pitch); if (from > .02) { int s = playing1(name); if (s >= 0) alSourcef(s, AL_SEC_OFFSET, (float) from); } }
    /** How loud a track is right now: for music that has a place in the world. */ public void level(String channel, double gain) { Loop l = loops.get(channel); if (l != null && l.track && l.want > 0) { l.want = (float) Math.max(.0021, gain); l.peak = Math.max(l.peak, l.want); } }
    public void at(String name, double x, double y, double z, double gain, double pitch) {
        double dx = x - lx, dy = y - ly, dz = z - lz, d2 = dx * dx + dy * dy + dz * dz;
        if (!on || d2 > 70 * 70) return;
        play(name, (float) dx, (float) dy, (float) dz, false, gain, pitch);
    }
    /** Plays a sound without a position: menus, pick-ups, messages. */
    public void ui(String name, double gain, double pitch) { if (on) play(name, 0, 0, 0, true, gain, pitch); }

    private void play(String name, float x, float y, float z, boolean flat, double gain, double pitch) {
        int[] all = takes(name); if (all == null) return; int one = 0; if (all.length > 1) { int before = lastOne.getOrDefault(name, -1); do one = rnd.nextInt(all.length); while (one == before); lastOne.put(name, one); } int b = all[one];
        long now = System.nanoTime(); Long l = lastPlayed.get(name);
        if (l != null && now - l < 25_000_000L) return; // the same sound twice at once only gets louder
        lastPlayed.put(name, now);
        int s = -1;
        for (int q : source) if (alGetSourcei(q, AL_SOURCE_STATE) != AL_PLAYING) { s = q; break; }
        if (s < 0) return;
        alSourcei(s, AL_BUFFER, b); alSourcei(s, AL_SOURCE_RELATIVE, AL_TRUE);
        if (flat) alSource3f(s, AL_POSITION, 0, 0, 0); else alSource3f(s, AL_POSITION, (float) (x * rx + z * rz), y, (float) (x * -fx - z * fz));
        alSourcef(s, AL_REFERENCE_DISTANCE, 4); alSourcef(s, AL_ROLLOFF_FACTOR, flat ? 0 : 1.3f);
        alSourcef(s, AL_GAIN, (float) Math.min(1, gain * effects)); alSourcef(s, AL_PITCH, (float) Math.max(.3, Math.min(3, pitch)));
        alSourcePlay(s);
    }

    /** The source that plays this sound (with only one take), or -1. */ private int playing1(String name) { int[] b = on ? buffers.get(name) : null; if (b != null) for (int s : source) if (alGetSourcei(s, AL_BUFFER) == b[0] && alGetSourcei(s, AL_SOURCE_STATE) == AL_PLAYING) return s; return -1; }
    /** A sound goes on, but its source has moved: somebody who talks while walking. */
    public void move(String name, double x, double y, double z) { int s = playing1(name); if (s < 0) return; double dx = x - lx, dz = z - lz; alSource3f(s, AL_POSITION, (float) (dx * rx + dz * rz), (float) (y - ly), (float) (dx * -fx - dz * fz)); }
    /** Cuts a sound off. */ public void stop(String name) { int s = playing1(name); if (s >= 0) alSourceStop(s); }
    private double fx, fz = -1, rx = 1, rz;
    /** Where the listener stands, which way they look (yaw 0 is -z), and how much the space echoes (0 open air, 1 cave). */
    public void listener(double x, double y, double z, double yaw, double echo) { lx = x; ly = y; lz = z; fx = Math.sin(yaw); fz = -Math.cos(yaw); rx = Math.cos(yaw); rz = Math.sin(yaw); room = (float) echo; }

    /** Keeps a looping sound on a channel at a volume; it fades to the new volume and cross-fades when the sound changes. */
    public void loop(String channel, String name, double gain, boolean isMusic) {
        if (!on) return;
        Loop l = loops.computeIfAbsent(channel, k -> { Loop n = new Loop(); n.src = alGenSources(); n.music = isMusic; alSourcei(n.src, AL_SOURCE_RELATIVE, AL_TRUE); alSourcei(n.src, AL_LOOPING, AL_TRUE); return n; });
        java.nio.file.Path[] files = streams.get(name); /* after a long rest something else is played */ boolean again = name.equals(l.name) && files != null && files.length > 1 && gain > 0 && l.now < .002f && l.rest > 20;
        if (!name.equals(l.name) || again) {
            if (l.now > .01f && l.name != null) { l.want = 0; return; } int[] all = files == null ? takes(name) : null; if (files == null && all == null) return; stop(l); alSourcef(l.src, AL_GAIN, 0); l.name = name; l.rest = 0;
            if (files == null) { alSourcei(l.src, AL_LOOPING, AL_TRUE); alSourcei(l.src, AL_BUFFER, all[0]); alSourcePlay(l.src); }
            else { int one = rnd.nextInt(files.length); if (files.length > 1 && one == l.one) one = (one + 1) % files.length; l.one = one; alSourcei(l.src, AL_LOOPING, AL_FALSE); Stream s = l.stream = new Stream(files[one]); for (int i = 0; i < s.all.length; i++) s.free.add(s.all[i] = alGenBuffers()); live.add(s); if (reader == null) { reader = new Thread(this::read, "sound"); reader.setDaemon(true); reader.start(); } }
        }
        l.want = (float) gain;
    }

    /**
     * Plays a piece of music once: it swells up within so many seconds and ends when it is over. One of the recordings of that name is chosen, never the one heard last. Whatever the
     * channel played before is cut off, so fade it first. Returns false if there is nothing to play.
     */
    private final java.util.Set<String> hiddenSongs=new java.util.HashSet<>();
    private java.nio.file.Path preferences;
    public void musicPreferences(java.nio.file.Path file){
        preferences=file; hiddenSongs.clear();
        try { if(java.nio.file.Files.isRegularFile(file))hiddenSongs.addAll(java.nio.file.Files.readAllLines(file)); }
        catch(java.io.IOException ex){engine.core.Log.info("Cannot read music preferences: "+ex);}
    }
    public String currentSong(){
        Loop l=loops.get("music");
        return l==null || !l.track || l.stream==null || l.want<=0 || left("music")<=0
            ? null : l.stream.path.getFileName().toString();
    }
    public boolean hiddenSongs(){return !hiddenSongs.isEmpty();}
    public boolean hideSong(String name){
        java.util.Set<String> next=new java.util.TreeSet<>(hiddenSongs);
        if(name==null)next.clear();else next.add(name);
        try {
            java.nio.file.Files.createDirectories(preferences.getParent());
            java.nio.file.Files.write(preferences,next);
        }catch(java.io.IOException ex){engine.core.Log.info("Cannot save music preferences: "+ex);return false;}
        hiddenSongs.clear();hiddenSongs.addAll(next);
        if(name!=null && name.equals(currentSong()))fade("music",.35);
        return true;
    }
    java.nio.file.Path[] playable(java.nio.file.Path[] files){
        if(files==null || hiddenSongs.isEmpty())return files;
        return java.util.Arrays.stream(files).filter(f->!hiddenSongs.contains(f.getFileName().toString())).toArray(java.nio.file.Path[]::new);
    }
    public boolean track(String channel, String name, double gain, double in) {
        if (!on) return false; java.nio.file.Path[] files = streams.get(name);
        if(channel.equals("music"))files=playable(files);
        if(files!=null && files.length==0)return false;
        int[] all = files == null ? takes(name) : null; if (files == null && all == null) return false;
        Loop l = loops.computeIfAbsent(channel, k -> { Loop n = new Loop(); n.src = alGenSources(); n.music = true; alSourcei(n.src, AL_SOURCE_RELATIVE, AL_TRUE); return n; }); stop(l); alSourcei(l.src, AL_LOOPING, AL_FALSE); alSourcef(l.src, AL_GAIN, 0); boolean same = name.equals(l.name); l.name = name; l.track = true; l.now = 0; l.want = l.peak = (float) gain; l.speed = gain / Math.max(.05, in); l.time = l.length = l.rest = 0;
        if (files == null) { int b = all[rnd.nextInt(all.length)]; l.length = alGetBufferi(b, AL_SIZE) / (alGetBufferi(b, AL_CHANNELS) * 2.0 * alGetBufferi(b, AL_FREQUENCY)); alSourcei(l.src, AL_BUFFER, b); alSourcePlay(l.src); }
        else { int one = rnd.nextInt(files.length); if (same && files.length > 1 && one == l.one) one = (one + 1 + rnd.nextInt(files.length - 1)) % files.length; l.one = one; Stream s = new Stream(files[one]); s.once = true; l.stream = s; for (int i = 0; i < s.all.length; i++) s.free.add(s.all[i] = alGenBuffers()); live.add(s); if (reader == null) { reader = new Thread(this::read, "sound"); reader.setDaemon(true); reader.start(); } }
        return true;
    }
    /** Lets the track of a channel die away within so many seconds. */ public void fade(String channel, double seconds) { Loop l = loops.get(channel); if (l == null || !l.track || l.want == 0) return; l.want = 0; l.speed = l.peak / Math.max(.05, seconds); }
    /** Seconds until the track of a channel is over: 0 when nothing plays, and a large number while it is not known yet. */ public double left(String channel) { Loop l = loops.get(channel); return l == null || !l.track || l.name == null || l.length < 0 ? 0 : l.length == 0 ? 999 : Math.max(.01, l.length - l.time); }
    private void stop(Loop l) { alSourceStop(l.src); if (l.stream != null) { l.stream.dead = true; live.remove(l.stream); alSourcei(l.src, AL_BUFFER, 0); for (int b : l.stream.all) alDeleteBuffers(b); l.stream = null; } alSourcei(l.src, AL_BUFFER, 0); }
    /** Which recording a channel plays, for tests: its name, or null while it is silent. */ public String playing(String channel) { Loop l = loops.get(channel); return l == null || l.now < .01f ? null : l.stream == null ? l.name : l.stream.path.getFileName().toString(); }
    /** Once per frame: uploads new sounds and moves the fades along. */
    public void update(double dt) {
        if (!on) { incoming.clear(); return; }
        long until = System.nanoTime() + 700_000; while (System.nanoTime() < until) {
            Object[] o = incoming.poll(); if (o == null) break; short[][] all = o[1] instanceof short[][] m ? m : new short[][]{(short[]) o[1]}; int[] b = new int[all.length]; for (int i = 0; i < b.length; i++) { b[i] = alGenBuffers(); alBufferData(b[i], (boolean) o[2] ? AL_FORMAT_STEREO16 : AL_FORMAT_MONO16, all[i], o.length > 3 ? (int) o[3] : RATE); } buffers.put((String) o[0], b);
        }
        alListenerf(AL_GAIN, master);
        for (Loop l : loops.values()) {
            l.now += Math.max(-dt * l.speed, Math.min(dt * l.speed, l.want - l.now)); float g = l.now * (l.music ? music : effects); if (l.track) { float q = l.now / l.peak; g *= q * (2 - q) * .5f + .5f * q; } alSourcef(l.src, AL_GAIN, g);
            l.rest = l.want == 0 && l.now < .002f ? l.rest + dt : 0; Stream s = l.stream; if (s != null) { for (int n = alGetSourcei(l.src, AL_BUFFERS_PROCESSED); n > 0; n--) s.free.add(alSourceUnqueueBuffers(l.src)); while (!s.free.isEmpty()) { short[] d = s.ready.poll(); if (d == null) break; int b = s.free.poll(); alBufferData(b, s.file.channels == 2 ? AL_FORMAT_STEREO16 : AL_FORMAT_MONO16, d, s.file.rate); alSourceQueueBuffers(l.src, b); } } int st = alGetSourcei(l.src, AL_SOURCE_STATE); if (l.now < .002f && l.want == 0) { if (st == AL_PLAYING) alSourcePause(l.src); } else if (st != AL_PLAYING && (s == null ? !l.track : alGetSourcei(l.src, AL_BUFFERS_QUEUED) > 0)) alSourcePlay(l.src);
            if (l.track && l.length >= 0) { if (st == AL_PLAYING) l.time += dt; if (s != null && l.length == 0 && s.file != null) l.length = s.file.samples / (double) s.file.rate; boolean done = s != null ? s.dead || s.over && s.ready.isEmpty() && alGetSourcei(l.src, AL_BUFFERS_QUEUED) == 0 : st == AL_STOPPED; if (done || l.want == 0 && l.now < .002f) { stop(l); l.length = -1; l.now = l.want = 0; } }
        }
        if (efx) { float r = roomNow < 0 ? room : roomNow + (room - roomNow) * (float) Math.min(1, dt * 2); if (Math.abs(r - roomNow) > .004) alAuxiliaryEffectSlotf(slot, AL_EFFECTSLOT_GAIN, Math.max(0, Math.min(1, r))); roomNow = r; }
    }
    public boolean working() { return on && alGetError() == AL_NO_ERROR; }
    public int count() { return buffers.size(); }
    public void close() { Thread r = reader; reader = null; if (r != null) r.interrupt(); if (device != 0) { ALC11.alcMakeContextCurrent(0); if (context != 0) ALC11.alcDestroyContext(context); ALC11.alcCloseDevice(device); } }
}
