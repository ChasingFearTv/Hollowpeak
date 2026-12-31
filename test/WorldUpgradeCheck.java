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
        int seed,version;
        try(var in=new DataInputStream(new GZIPInputStream(Files.newInputStream(folder.resolve("player.dat"))))) {
            version=in.readInt();
            seed=in.readInt();
            System.out.println("Reading save format "+Integer.toHexString(version));
        }
        String name=folder.getFileName().toString();
        g.open(name,~seed,false,false);
        if(g.seed!=seed || Log.errors!=0) throw new AssertionError("Save did not load");
        enter(g,w);
        System.out.println("World entered");
        var edits=g.world.edits();
        var done=Set.copyOf(g.done);
        var items=inventory(g);
        var lands=g.lands;
        var generation=g.world.shared.generation;
        var expected=version==0x48505039 ? Gen.Generation.VAST : version==0x48505038 ? Gen.Generation.REALMS : version==0x48505036 ? Gen.Generation.WILDS : version==0x48505035 ? Gen.Generation.ECOLOGY :
            Files.exists(folder.resolve("frontier.v1")) ? Gen.Generation.FRONTIER : Gen.Generation.CLASSIC;
        if(generation!=expected) throw new AssertionError("Wrong generator "+generation);
        var probe=new Chunk(-7,3);
        g.world.main.generate(probe);
        long original=LegacyTerrainCheck.checksum(probe);
        boolean creative=g.creative, frontier=g.world.shared.frontier;
        int level=g.player.growth.level, day=g.day;
        double x=g.player.a.m.x(), y=g.player.a.m.y(), z=g.player.a.m.z();
        g.save();
        g.open(name,~seed,!creative,false);
        if (Log.errors!=0 || g.seed!=seed || g.lands!=lands || g.creative!=creative ||
                g.world.shared.generation!=generation || g.world.shared.frontier!=frontier || g.day!=day || g.player.growth.level!=level ||
                x!=g.player.a.m.x() || y!=g.player.a.m.y() || z!=g.player.a.m.z() ||
                !g.done.equals(done) || !g.world.edits().equals(edits) || !Arrays.equals(items,inventory(g)))
            throw new AssertionError("World or character changed on reload");
        probe=new Chunk(-7,3);
        g.world.main.generate(probe);
        if(original!=LegacyTerrainCheck.checksum(probe)) throw new AssertionError("Terrain changed after reload");
        enter(g,w);
        if (Log.errors!=0) throw new AssertionError("Errors after reload");
        library(g,w,folder,generation);
        System.out.println("Round trip passed, frontier="+frontier+", edited chunks="+edits.size());
    }

    private static int number(Path folder) throws IOException {
        try(var in=new DataInputStream(new GZIPInputStream(Files.newInputStream(folder.resolve("player.dat"))))) { return in.readInt(); }
    }

    /** An older world with a block of the material library in it, or an item, gets a number that older versions refuse, until the last of them is gone. */
    private static void library(Game g,Window w,Path folder,Gen.Generation generation) throws Exception {
        boolean wilds=generation==Gen.Generation.WILDS;
        boolean vast=generation==Gen.Generation.VAST, realms=vast || generation==Gen.Generation.REALMS;
        int before=number(folder), marked=vast ? 0x48505039 : realms ? 0x48505038 : wilds ? 0x48505036 : 0x48505037;
        if(before!=(vast ? 0x48505039 : realms ? 0x48505038 : wilds ? 0x48505036 : generation==Gen.Generation.ECOLOGY ? 0x48505035 : 0x48505034)) throw new AssertionError("Marked without cause");
        int x=(int)Math.floor(g.player.a.m.x()), y=(int)Math.floor(g.player.a.m.y())+4, z=(int)Math.floor(g.player.a.m.z()), old=g.world.get(x,y,z), v=Blocks.form(Blocks.LIB0+57,Blocks.S_STAIR+3), density=g.world.raw(x,y,z);
        g.world.set(x,y,z,v,0);
        g.save();
        if(number(folder)!=marked) throw new AssertionError("A library block did not mark the save");
        g.open(folder.getFileName().toString(),0,false,false);
        enter(g,w);
        if(Log.errors!=0 || g.world.shared.generation!=generation || g.world.get(x,y,z)!=v) throw new AssertionError("Library block or generator lost");
        g.world.set(x,y,z,old,density);
        g.player.bag.s[30]=new Items.Stack(Blocks.LIB0+99,3);
        g.save();
        if(number(folder)!=marked) throw new AssertionError("A library item did not mark the save");
        g.player.bag.s[30]=null;
        g.save();
        if(number(folder)!=before) throw new AssertionError("The mark stayed without cause");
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
                g.open("wilds",-62819,Lands.CRYSTAL,false,false);
                if(g.world.shared.generation!=Gen.Generation.newest()) throw new AssertionError("New world version");
                enter(g,win);
                g.save();
                roundTrip(g,win,worlds.resolve("wilds"));
                System.out.println(total+" existing worlds and one new world saved and reopened");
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
