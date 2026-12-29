package hp;

import engine.core.*;
import engine.gfx.Quality;
import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.zip.GZIPInputStream;

/** Pass a worlds directory. The game only opens temporary copies, never the originals. */
public final class WorldUpgradeCheck {
    private static void enter(Game game, Window win) throws Exception {
        long limit=System.nanoTime()+90_000_000_000L;
        while(game.state==Game.LOADING && System.nanoTime()<limit) {
            game.frame(1.0/60);
            win.swap();
            win.poll();
        }
        if(game.state!=Game.PLAY || Log.errors!=0) throw new AssertionError("Could not enter world");

        for(int i=0;i<5;i++) {
            game.frame(1.0/60);
            win.swap();
            win.poll();
        }
    }

    private static byte[] inventory(Game g) throws IOException {
        var bytes=new ByteArrayOutputStream();
        try (var out=new DataOutputStream(bytes)) {
            g.player.bag.write(out);
            for (long key:new TreeSet<>(g.chests.keySet())) {
                out.writeLong(key);
                g.chests.get(key).write(out);
            }
        }
        return bytes.toByteArray();
    }

    private static void roundTrip(Game g, Window w,Path folder) throws Exception {
        int seed;
        try(var in=new DataInputStream(new GZIPInputStream(Files.newInputStream(folder.resolve("player.dat"))))) {
            int version=in.readInt();
            seed=in.readInt();
            System.out.println("Reading save format "+Integer.toHexString(version));
        }
        String name=folder.getFileName().toString();
        g.open(name,~seed,false,false);
        if(g.seed!=seed || Log.errors!=0) throw new AssertionError("Save did not load");
        enter(g,w);
        System.out.println("World entered");
        var edits=new HashMap<Long,HashMap<Integer,Integer>>();
        g.world.edits.forEach((key,value)->edits.put(key,new HashMap<>(value)));
        var done=Set.copyOf(g.done);
        var items=inventory(g);
        var lands=g.lands;
        boolean creative=g.creative, frontier=g.world.shared.frontier;
        int level=g.player.growth.level, day=g.day;
        double x=g.player.a.m.x, y=g.player.a.m.y, z=g.player.a.m.z;
        g.save();
        g.open(name,~seed,!creative,false);
        if (Log.errors!=0 || g.seed!=seed || g.lands!=lands || g.creative!=creative ||
                g.world.shared.frontier!=frontier || g.day!=day || g.player.growth.level!=level ||
                x!=g.player.a.m.x || y!=g.player.a.m.y || z!=g.player.a.m.z ||
                !g.done.equals(done) || !g.world.edits.equals(edits) || !Arrays.equals(items,inventory(g)))
            throw new AssertionError("World or character changed on reload");
        enter(g,w);
        if (Log.errors!=0) throw new AssertionError("Errors after reload");
        System.out.println("Round trip passed, frontier="+frontier+", edited chunks="+edits.size());
    }

    public static void main(String[] args) throws Exception {
        if(args.length!=1) throw new IllegalArgumentException("Pass a worlds directory");
        Path source=Path.of(args[0]).toRealPath();
        Path home=Files.createTempDirectory("hollowpeak-compat-");
        int total=0;
        try {
            var worlds=Files.createDirectory(home.resolve("worlds"));
            try(var dirs=Files.list(source)) {
                for(Path old:dirs.sorted().toList()) {
                    if(!Files.isRegularFile(old.resolve("player.dat"))) continue;
                    var copy=Files.createDirectory(worlds.resolve("test-"+(++total)));
                    try(var files=Files.list(old)) {
                        for(Path f:files.toList()) if(Files.isRegularFile(f,LinkOption.NOFOLLOW_LINKS))
                            Files.copy(f,copy.resolve(f.getFileName()));
                    }
                }
            }
            if(total==0)throw new AssertionError("No saves found");
            System.setProperty("hp.script","true");
            Window win=new Window("World compatibility",960,540,false,true,false);
            win.vsync(false);
            Quality q=new Quality();
            q.preset(0);
            q.rt(0);
            var g=new Game(win,q,home,false);
            try {
                for(int i=1;i<=total;i++) roundTrip(g,win,worlds.resolve("test-"+i));
                System.out.println(total+" worlds saved and reopened");
            } finally {
                g.close();
                g.sound.close();
                g.jobs.close();
                win.destroy();
            }
        } finally {
            try(var files=Files.walk(home)) {
                for(Path f:files.sorted(Comparator.reverseOrder()).toList()) Files.deleteIfExists(f);
            }
        }
    }
}
