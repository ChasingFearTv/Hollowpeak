package hp;
import java.nio.file.*;
import java.util.*;
public final class RiverSegmentCheck {
    public static void main(String[] args)throws Exception {
        int cases=0,total=0;
        for(String line:Files.readAllLines(Path.of("native/tools/river_segment_fixtures.txt"))){
            String[] w=line.split(" ");int n=Integer.parseInt(w[0]),count=Integer.parseInt(w[1]),p=2;
            double[] in=new double[n*RiverSegments.INPUT];for(int i=0;i<in.length;i++)in[i]=Double.longBitsToDouble(Long.parseUnsignedLong(w[p++],16));
            int[] out=new int[1+count*RiverSegments.OUTPUT];
            if(!Kernels.riverSegments(n,count,in,out)||out[0]!=count)throw new AssertionError("segment count "+cases);
            for(int i=1;i<out.length;i++)if(out[i]!=(int)Long.parseUnsignedLong(w[p++],16))throw new AssertionError("segment case "+cases+" word "+i);
            if(p!=w.length)throw new AssertionError("fixture extent");
            if(count>0&&Kernels.riverSegments(n,count-1,in,out))throw new AssertionError("short output accepted");
            cases++;total+=count;
        }
        if(cases!=96)throw new AssertionError("fixture count");
        System.out.println("PASS "+cases+" native segment profiles, "+total+" exact segments, capacity rejection");
    }
}
