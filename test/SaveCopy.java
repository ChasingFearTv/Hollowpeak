package hp;

import engine.core.*;
import engine.gfx.Quality;
import java.nio.file.*;

/** Opens every world in a home folder and saves it at once, without playing, and reads and writes the options. Two versions of the game must leave the same behind. Pass copies. */
public final class SaveCopy {
    public static void main(String[] args) throws Exception {
        Path home=Path.of(args[0]);
        System.setProperty("hp.script","true");
        Window win=new Window("Saves",960,540,false,true,false);
        win.vsync(false);
        Quality q=new Quality();
        q.load(home.resolve("graphics.txt"));
        q.save(home.resolve("graphics.txt"));
        var g=new Game(win,q,home,false);
        g.opt.save(home.resolve("options.txt"));
        try(var dirs=Files.list(home.resolve("worlds"))) {
            for(Path world:dirs.sorted().toList()) {
                g.open(world.getFileName().toString(),0,false,false);
                g.save();
                System.out.println(world.getFileName()+" seed "+g.seed+" day "+g.day+" level "+g.player.growth.level+" at "+g.player.a.m.x()+" "+g.player.a.m.y()+" "+g.player.a.m.z()+
                    ", "+g.chests.size()+" chests, "+g.world.edits().size()+" changed chunks, "+g.done.size()+" done, errors "+Log.errors);
            }
        }
        g.close();
        g.sound.close();
        g.jobs.close();
        win.destroy();
        System.exit(Log.errors>0 ? 1 : 0);
    }
}
