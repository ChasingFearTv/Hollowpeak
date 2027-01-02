package hp;

import java.util.*;
import static hp.Noise.*;

/** Bounded bridge for native segment emission. Original Java owns the exact
 * hypot/pow calculations until those numerical contracts are qualified. */
final class RiverSegments {
    static final int INPUT=15, OUTPUT=16, MAX_EDGES=65536, MAX_SEGMENTS=262144;
    private double[] input=new double[0];
    private int[] output=new int[0];
    private long[] keys=new long[0];
    private double[] jitter=new double[0];
    private int[] falls=new int[0];
    static int capacity(double[] input,int edges) {
        if(edges<0||edges>MAX_EDGES||input.length<edges*INPUT)return -1;
        long cap=0;
        for(int i=0;i<edges;i++) {
            int p=i*INPUT;
            double n=input[p+13];
            if(!Double.isFinite(n)||n<0||n>1024||n!=(int)n)return -1;
            for(int j=0;j<INPUT;j++)if(!Double.isFinite(input[p+j]))return -1;
            if(input[p+9]>=1e-6){if(input[p+4]==input[p+5])return -1;cap+=1+(int)n;}
            if(cap>MAX_SEGMENTS)return -1;
        }
        return (int)cap;
    }
    List<Rivers.Seg> emit(Noise noise,int id,List<double[]> pts,List<Long> ids,List<Double> level,double[] len,double[] great,double[] wide) {
        int n=pts.size()-1,nodes=ids.size();
        if(n<0||n>MAX_EDGES||nodes<1||nodes>Kernels.RIVER_PROFILE_MAX)return null;
        if(input.length<n*INPUT)input=new double[n*INPUT];
        if(keys.length<n)keys=new long[n];
        if(jitter.length<nodes){jitter=new double[nodes];falls=new int[nodes];}
        for(int st=0;st<nodes;st++) {
            long ek=ids.get(st);int eh=(int)(ek^ek>>>32)*31+(int)ek;
            double drop=level.get(st)-level.get(Math.min(nodes-1,st+1)),L=Math.max(1,len[st]);
            double most=4.5+13*Math.pow(noise.hash(eh,0,811),1.6);
            jitter[st]=.5*(noise.hash(eh,1,812)-.5);
            falls[st]=great[st]>0?1:drop>2&&drop/L>.16?(int)Math.ceil(drop/most):0;
        }
        for(int k=0;k<n;k++) {
            double[] a=pts.get(k),b=pts.get(k+1);
            int st=Math.min(nodes-1,(int)((a[2]+b[2])/2));
            int p=k*INPUT;keys[k]=ids.get(st);
            input[p]=a[0];input[p+1]=a[1];input[p+2]=b[0];input[p+3]=b[1];
            input[p+4]=a[2]-st;input[p+5]=b[2]-st;input[p+6]=level.get(st);
            input[p+7]=level.get(st)-level.get(Math.min(nodes-1,st+1));input[p+8]=Math.max(1,len[st]);
            input[p+9]=Math.hypot(b[0]-a[0],b[1]-a[1]);input[p+10]=wide[st];input[p+11]=wide[Math.min(nodes-1,st+1)];
            input[p+12]=jitter[st];input[p+13]=falls[st];input[p+14]=great[st]>0?1:0;
        }
        int cap=capacity(input,n);if(cap<0){trim();return null;}
        int words=1+cap*OUTPUT;
        if(output.length<words)output=new int[words];
        try {
            if(!Kernels.riverSegments(n,cap,input,output))throw new AssertionError("native river segment emission rejected eligible input");
            int count=output[0];ArrayList<Rivers.Seg> out=new ArrayList<>(count);
            for(int k=0;k<count;k++) {
                int p=1+k*OUTPUT,edge=output[p+14],cliff=output[p+15];
                if(edge<0||edge>=n||cliff< -1||cliff>k)throw new AssertionError("river segment index");
                Rivers.Seg g=new Rivers.Seg();
                g.x0=f(p);g.z0=f(p+1);g.x1=f(p+2);g.z1=f(p+3);g.l0=f(p+4);g.l1=f(p+5);g.w=f(p+6);g.slope=f(p+7);g.up=f(p+8);g.depth=f(p+9);g.size=f(p+10);g.dx=f(p+11);g.dz=f(p+12);g.side=f(p+13);
                g.edge=keys[edge];g.river=id;g.cliff=cliff<0?null:cliff==k?g:out.get(cliff);out.add(g);
            }
            return out;
        } finally {
            // Avoid retaining rare huge profiles for the lifetime of a worker.
            trim();
        }
    }
    private void trim(){
        if(input.length>INPUT*8192){input=new double[0];keys=new long[0];}
        if(output.length>1+OUTPUT*16384)output=new int[0];
    }
    private float f(int i){return Float.intBitsToFloat(output[i]);}
    static int[] words(Rivers.Seg g){return new int[]{Float.floatToRawIntBits(g.x0),Float.floatToRawIntBits(g.z0),Float.floatToRawIntBits(g.x1),Float.floatToRawIntBits(g.z1),Float.floatToRawIntBits(g.l0),Float.floatToRawIntBits(g.l1),Float.floatToRawIntBits(g.w),Float.floatToRawIntBits(g.slope),Float.floatToRawIntBits(g.up),Float.floatToRawIntBits(g.depth),Float.floatToRawIntBits(g.size),Float.floatToRawIntBits(g.dx),Float.floatToRawIntBits(g.dz),Float.floatToRawIntBits(g.side)};}
    static void verify(List<Rivers.Seg> original,List<Rivers.Seg> candidate) {
        if(original.size()!=candidate.size())throw new AssertionError("river segment count");
        IdentityHashMap<Rivers.Seg,Integer> a=new IdentityHashMap<>(),b=new IdentityHashMap<>();
        for(int i=0;i<original.size();i++){a.put(original.get(i),i);b.put(candidate.get(i),i);}
        for(int i=0;i<original.size();i++){
            Rivers.Seg x=original.get(i),y=candidate.get(i);
            if(x.edge!=y.edge||x.river!=y.river||x.lake!=y.lake||!Objects.equals(a.get(x.cliff),b.get(y.cliff))||!Arrays.equals(words(x),words(y)))throw new AssertionError("river segment mismatch "+i);
        }
    }
}
