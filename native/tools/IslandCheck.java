package hp;

import java.util.Arrays;
import java.util.Random;
import static hp.Blocks.*;

/** Exercise the island branch even on seeds whose spawn has no sky land. */
public final class IslandCheck {
    public static void main(String[] args) {
        int seed=-123;
        // The material kernel implements the older rules. Ecology isles run the original Java.
        Gen gen=new Gen(new Gen.Shared(seed,Lands.WILD,Gen.Generation.FRONTIER));
        Gen ecology=new Gen(new Gen.Shared(seed));
        Gen.Col col=new Gen.Col();
        col.r=50;col.g=123;col.b=225;
        Kernels k=new Kernels();
        Chunk chunk=new Chunk(0,0);
        Isles.Isle[] of=new Isles.Isle[512];
        boolean[] ext=new boolean[514], sky=new boolean[514];
        double[] raw=new double[514], up=new double[512], deep=new double[512];
        int[] walls=new int[512];
        Random random=new Random(1337);
        int[] climates={1,4,5,7,17};
        int columns=0;
        for(Gen world:new Gen[]{gen,ecology})for(Isles.Isle island:world.isles.near(0,0,2800)){
            int r=(int)Math.ceil(island.reach);
            for(int dx=-r;dx<=r;dx+=3)for(int dz=-r;dz<=r;dz+=3){
                k.island.check(seed,world.isles,island,Math.floor(island.x)+dx+.5,Math.floor(island.z)+dz+.5,
                    Math.max(3,island.lo),Math.min(506,island.hi));
                if(k.island.out[0]>0)columns++;
            }
        }
        System.out.println(columns+" nonempty procedural island columns");
        if(columns==0)throw new AssertionError("No procedural islands sampled");
        int count=0;
        for(int i=0;i<4096;i++){
            int x=random.nextInt(16000)-8000,z=random.nextInt(16000)-8000;
            int top=190+random.nextInt(200);
            Isles.Isle s=new Isles.Isle();
            s.seed=random.nextInt(9000);s.kind=i%4;s.bio=climates[i%5];s.y=top-8;
            s.brook=i%3==0;gen.isles.wet=random.nextDouble()*2;
            Arrays.fill(chunk.T,0,512,(short)0);Arrays.fill(chunk.D,0,512,(byte)0);
            Arrays.fill(raw,-1);Arrays.fill(ext,true);Arrays.fill(sky,false);
            for(int y=top-21;y<=top;y++){
                of[y]=s; sky[y]=true;ext[y]=false;raw[y]=random.nextDouble()*1.4+.01;
                up[y]=top-y+random.nextDouble();deep[y]=random.nextDouble()*1.2;
            }
            k.classify(seed,x,z,0,115,top,col,false,raw,ext,sky,chunk,of,up,deep,gen.isles.wet);
            for(int y=0;y<=top;y++){
                chunk.T[y]=(short)(y<SEA?WATER:AIR);
                chunk.D[y]=-127;
                if(sky[y]){
                    double ny=Math.clamp((raw[y-1]-raw[y+1])*.5,0.,1.);
                    chunk.T[y]=(short)gen.isles.rock(s,x,y,z,top-y,ny,up[y],deep[y]);
                    chunk.D[y]=(byte)Math.max(1,Math.round(Math.min(raw[y],1)*127));
                    count++;
                }
            }
            chunk.map[0]=57;chunk.map[1]=(byte)141;chunk.map[2]=(byte)255;
            k.applyMaterial(chunk,0,walls,0,true,0);
        }
        System.out.println(count+" island cells matched Java, including density and column map");
    }
}
