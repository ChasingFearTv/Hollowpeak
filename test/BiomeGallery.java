import engine.core.*;
import engine.gfx.*;
import hp.*;
import java.nio.file.*;
import java.util.Locale;

/** Hidden native renderer, isolated game home. Optional args: biome ID regex and seed regex.
 * For a comparison, compile this test against both game builds and supply different -Dtag prefixes. */
public class BiomeGallery extends Play {
    // seed, region, x, camera datum, z. 9-13 are special sites, not climate rows.
    static final int[][] SITES={
        {1337,20,341,128,1047},
        {-62819,20,239,135,-310},
        {54321,20,951,148,-978},
        {1337,21,4775,131,82},
        {-62819,21,-2496,130,-3840},
        {54321,21,444,155,2383},
        {1337,22,51,138,-947},
        {1337,23,135,160,1667},
        {1337,24,1572,137,-1050},
        {-62819,24,-1442,124,989},
        {54321,24,-220,126,1953},
        {1337,25,-609,151,-372},
        {1337,26,2032,134,3115},
        {1337,27,-1838,121,2185},
        {-62819,27,-421,132,-1226},
        {54321,27,3255,141,-557},
        {1337,28,931,137,-4239},
        {1337,29,1174,144,-1126},
        {1337,30,1010,139,82},
        {1337,0,395,124,-1375},
        {1337,1,1496,131,-614},
        {1337,2,742,162,-264},
        {1337,3,-767,135,-1797},
        {1337,4,114,139,-1362},
        {1337,5,2565,127,2011},
        {1337,6,-1152,155,765},
        {1337,7,-234,134,307},
        {1337,8,713,118,48},
        {1337,9,-1457,271,-2836},
        {1337,10,-3991,115,1842},
        {1337,11,-2175,49,618},
        {1337,12,-240,78,48},
        {1337,13,-1267,292,1455},
        {1337,14,-1369,119,2708},
        {1337,15,2814,137,-1614},
        {1337,16,-1342,153,-2277},
        {1337,17,-3018,132,-1770},
        {1337,18,4854,136,2815},
        {1337,19,2846,138,750},
    };

    public static void main(String[] args)throws Exception {
        Path dir=Files.createTempDirectory("hp-biomes-");
        String ids=args.length>0 ? args[0] : ".*", seeds=args.length>1 ? args[1] : ".*";
        System.setProperty("hp.script","true");
        System.setProperty("cubic","true");
        System.setProperty("tag",System.getProperty("tag","biomes_"+System.currentTimeMillis()+"_"));
        w=new Window("Biome review",1280,720,false,true,false);
        w.vsync(false);
        Quality q=new Quality();
        q.preset(1); q.rt(1); q.dynamic=false; q.renderScale=100;
        g=new Game(w,q,dir,false);
        try {
            for(int seed:new int[]{1337,-62819,54321}) {
                if(!Integer.toString(seed).matches(seeds)) continue;
                boolean cubic=seed==-62819;
                Blocks.look(cubic);
                q.viewChunks=cubic?9:7;
                open(seed,0);
                for(var s:SITES) if(s[0]==seed && Integer.toString(s[1]).matches(ids))
                    region(s[2],s[3],s[4],s[1],seed);
            }
            if(ids.equals(".*") && seeds.equals(".*")) for(int i=1;i<Lands.values().length;i++) {
                Blocks.look(false);
                open(1337,i);
                var a=g.player.a;
                double x=a.m.x,y=a.m.y,z=a.m.z;
                g.time=.39; step(32);
                view(x,y+50,z,x+60,y,z+74,"style"+i);
            }
        } finally {
            g.close(); g.sound.close(); g.jobs.close(); w.destroy();
            try(var files=Files.walk(dir)) {
                for(Path p:files.sorted(java.util.Comparator.reverseOrder()).toList()) Files.deleteIfExists(p);
            }
        }
        System.exit(Log.errors);
    }

    // Bootstrap the stream without presenting empty frames to a hidden Windows swap chain.
    static void step(int n) {
        for(int i=0;i<n;i++) {
            g.frame(DT);
            if(!g.blind) w.swap();
            else finishUpload();
            w.poll();
        }
    }
    private static void finishUpload() {
        // No draw while blind. Fence the transfer ring just as Renderer does after a draw.
        g.R.scene.endFrame();
        org.lwjgl.opengl.GL11.glFlush();
    }
    static void open(int seed,int style) {
        g.open("s"+seed+"p"+style,seed,Lands.of(style),false,false);
        g.blind=true;
        for(int n=0;n<50000 && g.state!=Game.PLAY;n++){if(n==1200)g.blind=false;step(1);java.util.concurrent.locks.LockSupport.parkNanos(2_000_000);}
        if(g.state!=Game.PLAY) throw new AssertionError("World did not load");
        g.blind=false; g.R.sketch=true; g.road.quiet=true; g.opt.difficulty=0; g.hud(false);
        g.opt.showFps=false; g.opt.levelUps=false; g.player.first=g.opt.first=true;
        g.player.bag.clear(); g.fly=g.creative=true;
    }

    static void view(double x,double y,double z,double u,double v,double l,String label) {
        stand(x,y-1.6,z); step(3); look(u,v,l); stand(x,y-1.6,z); step(1); shot(label);
    }

    static void region(int x,int y,int z,int b,int seed) {
        String k=seed+"_"+String.format(Locale.ROOT,"%02d",b);
        g.blind=true;
        long limit=System.nanoTime()+90_000_000_000L;
        stand(x,y+8,z);
        for(int i=0;System.nanoTime()<limit;i++) {
            // Stream at the destination without simulating days of NPC movement in a tight loop.
            g.world.update(x,z,32<<20);
            finishUpload();
            if(i>16 && g.world.ready(x,z) && g.world.meshed>=100 && (g.world.settled() || i>=650)) break;
            w.poll();
            java.util.concurrent.locks.LockSupport.parkNanos(3_000_000);
        }
        if(!g.world.ready(x,z)) throw new AssertionError("Missing terrain at "+k);
        g.blind=false; g.mobs.clear(); g.time=.4; step(32);
        System.out.println("Capture "+k+" "+x+" "+y+" "+z+" meshed="+g.world.meshed);
        if(b==11 || b==12) {
            view(x,y+4,z,x+10,y,z+7,k+"_floor");
            view(x,y+1,z,x-8,y+7,z-8,k+"_roof");
            if(b==11) view(x,172,z,x,y,z-1,k+"_shaft");
            return;
        }
        view(x,y+32,z,x+60,y+5,z-46,k+"_sky");
        view(x,y+100,z,x,y,z-1,k+"_map");
        if(b==13) { view(x+73,y-20,z,x,y,z,k+"_side"); return; }
        if(b==9) view(x+64,y-35,z+32,x,y-41,z,k+"_fall");
        g.time=seed==54321?.81:.31;
        view(x,y+2.25,z,x-16,y+2,z-20,k+"_eye");
        view(x,y+3.5,z,x+6,y-.1,z+3,k+"_ground");
        if(b==27) view(x-4,y+3,z-4,x-10,y,z-10,k+"_shade");
        if(b==26 || b==18) {
            g.time=.91; step(40);
            view(x,y+10,z,x+20,y,z-12,k+"_night");
        }
    }
}
