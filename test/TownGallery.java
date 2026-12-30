import engine.core.*;
import engine.gfx.*;
import hp.*;
import java.nio.file.*;

/** Pictures of a town from above, from its square, a street, the wall and the way in, by day and by night, with frame times.
 * Arguments: seed, x and z near its middle. -Dstyle picks the kind of world, -Dpreset the quality (0 to 3), -Dtag the names. */
public class TownGallery extends BiomeGallery {
    public static void main(String[] a) throws Exception {
        Path dir=Files.createTempDirectory("hp-town-");
        System.setProperty("hp.script","true"); System.setProperty("cubic","true"); System.setProperty("tag",System.getProperty("tag","town_"));
        w=new Window("Town review",Integer.getInteger("w",1280),Integer.getInteger("h",720),false,true,false); w.vsync(false);
        Quality q=new Quality(); q.preset(Integer.getInteger("preset",1)); q.rt(1); q.dynamic=false; q.renderScale=100; g=new Game(w,q,dir,false);
        try {
            open(Integer.parseInt(a[0]),Integer.getInteger("style",0)); double x=Double.parseDouble(a[1]),z=Double.parseDouble(a[2]);
            var c=new Gen.Col(); g.world.main.column(x,z,c); double y=c.h;
            long limit=System.nanoTime()+70_000_000_000L; g.blind=true; stand(x,y+60,z);
            for(int i=0;System.nanoTime()<limit;i++) { g.world.update(x,z,32<<20); g.R.scene.endFrame(); engine.gfx.Gl.glFlush(); if(i>16 && g.world.ready(x,z) && g.world.settled()) break; w.poll(); java.util.concurrent.locks.LockSupport.parkNanos(3_000_000); }
            g.blind=false; g.time=.4; step(60); System.out.println("settled "+g.world.settled()+", meshed "+g.world.meshed);
            view(x-150,y+95,z+150,x,y,z,"above"); view(x,y+190,z+2,x,y,z,"plan"); pace("above");
            view(x+9,y+2.4,z+9,x-40,y+4,z-30,"square"); pace("square");
            for(int k=0;k<3;k++) { double t=k*2.1+.6,r=k==2?100:56; g.world.main.column(x+Math.cos(t)*r,z+Math.sin(t)*r,c); view(x+Math.cos(t)*r,c.h+2.6,z+Math.sin(t)*r,x+Math.cos(t+.5)*r,c.h+3,z+Math.sin(t+.5)*r,"street"+k); }
            g.world.main.column(x-185,z,c); view(x-185,c.h+9,z,x,y+4,z,"gate"); g.time=.93; step(60); view(x+60,y+30,z+60,x,y,z,"night"); view(x+9,y+2.4,z+9,x-40,y+4,z-30,"night_square"); pace("night square");
            System.out.println("people "+g.mobs.size()+", errors "+Log.errors);
        } finally {
            g.close(); g.sound.close(); g.jobs.close(); w.destroy();
            try(var files=Files.walk(dir)) { for(Path p:files.sorted(java.util.Comparator.reverseOrder()).toList()) Files.deleteIfExists(p); }
        }
        System.exit(Log.errors);
    }
    /** Time per frame while standing still: the middle one and the slowest in a hundred. */
    private static void pace(String at) {
        double[] t=new double[240]; for(int i=0;i<t.length;i++) { long s=System.nanoTime(); step(1); t[i]=(System.nanoTime()-s)/1e6; } java.util.Arrays.sort(t);
        System.out.printf("%s: %.1f ms a frame, slowest in a hundred %.1f ms, graphics card %.1f ms%n",at,t[120],t[237],g.R.gpuMs);
    }
}
