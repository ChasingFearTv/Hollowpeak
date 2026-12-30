package hp;

import java.util.*;

/** Paired warmed comparison, same JVM, same scene coordinates. Run without another game instance. */
public final class EcologyBench {
    static final int[][] SCENES={{-260,70},{-2764,-2815},{-1342,-2277},{-1457,-2836},
        {1572,-1050},{-1838,2185},{-1267,1455}};
    static final int WIDTH=6,COUNT=WIDTH*WIDTH;
    private static long chunk(Gen g,int x,int z) {
        long start=System.nanoTime();
        var c=new Chunk(x,z);
        g.generate(c);
        return System.nanoTime()-start;
    }

    static void report(String label,long[] sample) {
        Arrays.sort(sample);
        System.out.printf(Locale.ROOT,"%s n=%d median %.3f p95 %.3f worst %.3f ms %.1f chunks/s%n",label,sample.length,
            sample[sample.length/2]/1e6,sample[(int)Math.ceil(sample.length*.95)-1]/1e6,
            sample[sample.length-1]/1e6,1e9/Arrays.stream(sample).average().orElseThrow());
    }

    public static void main(String[] args) {
        Gen[] gen={new Gen(new Gen.Shared(1337,Lands.WILD,Gen.Generation.FRONTIER)),new Gen(new Gen.Shared(1337))};
        long[][] sample=new long[2][COUNT*SCENES.length];
        for(int j=0;j<SCENES.length;j++) {
            int cx=(SCENES[j][0]>>5)-WIDTH/2,cz=(SCENES[j][1]>>5)-WIDTH/2;
            for(int k=-COUNT;k<COUNT;k++) for(int pass=0;pass<2;pass++) {
                int i=pass^(k&1);
                long time=chunk(gen[i],cx+Math.floorMod(k,WIDTH),cz+Math.floorDiv(k,WIDTH));
                if(k>=0) sample[i][COUNT*j+k]=time;
            }
            for(int i=0;i<2;i++) report(Arrays.toString(SCENES[j])+" "+gen[i].S.generation,
                Arrays.copyOfRange(sample[i],j*COUNT,(j+1)*COUNT));
        }
        for(int i=0;i<2;i++) report(gen[i].S.generation.toString(),sample[i]);
    }
}
