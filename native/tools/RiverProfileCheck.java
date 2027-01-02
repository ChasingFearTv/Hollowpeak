package hp;
import java.nio.file.*;
import java.util.*;
final class RiverProfileCheck {
    static double[] read(String[] a,int offset,int n){double[] out=new double[n];for(int i=0;i<n;i++)out[i]=Double.longBitsToDouble(Long.parseUnsignedLong(a[offset+i],16));return out;}
    public static void main(String[] args)throws Exception{
        int cases=0;
        for(String line:Files.readAllLines(Path.of("native/tools/river_profile_fixtures.txt"))){
            String[] a=line.split(" ");int seed=Integer.parseInt(a[0]),n=Integer.parseInt(a[1]);long[] ids=new long[n];
            for(int i=0;i<n;i++)ids[i]=Long.parseLong(a[2+i]);
            double[] len=read(a,2+n,n),level=read(a,2+2*n,n),great=new double[n],wide=new double[n],along=new double[n];
            Kernels.riverProfile(seed,ids,len,level,great,wide,along);
            double[][] actual={level,great,wide,along};for(int i=0;i<4;i++)if(!Arrays.equals(actual[i],read(a,2+(3+i)*n,n)))throw new AssertionError("profile "+cases+" field "+i);
            cases++;
        }
        if(cases!=192)throw new AssertionError("fixture count");
        System.out.println("PASS "+cases+" original waterfall profiles through real FFM");
    }
}
