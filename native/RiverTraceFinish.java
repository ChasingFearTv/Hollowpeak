package hp;

import java.util.*;

/** Lake adjustment, monotonic levels and source marker. Independent of Gen
 * and FFM, with the original numerical operations retained for accepted work. */
final class RiverTraceFinish {
    private RiverTraceFinish() {}

    static long finish(ArrayList<Rivers.Seg> out,List<double[]> lakes,List<Long> ids,List<double[]> pts,List<Double> level,int id){
        long visits=0;
        for(double[] k:lakes){
            for(Rivers.Seg g:out){
                // Original height gate is independent of the distance; reject
                // before evaluating two hypot calls. Includes earlier lakes.
                if(!(g.l1>k[3]&&g.l1<k[3]+4))continue;
                visits+=2;
                double d=Math.min(Math.hypot(g.x0-k[0],g.z0-k[1]),Math.hypot(g.x1-k[0],g.z1-k[1]));
                if(d<k[2]*.96){g.l0=Math.min(g.l0,(float)k[3]);g.l1=(float)k[3];g.up=0;g.slope=.004f;}
            }
            Rivers.Seg g=new Rivers.Seg();g.lake=true;g.x0=g.x1=(float)k[0];g.z0=g.z1=(float)k[1];g.w=(float)k[2];g.l0=g.l1=(float)k[3];g.depth=(float)(2.2+k[2]*.07);g.edge=ids.get((int)k[4])^0x5555555555L;g.size=1e6f;g.river=id;out.add(g);
        }
        float now=1e9f;
        for(Rivers.Seg g:out){
            if(g.lake)continue;
            float t0=Math.min(now,g.up>0?g.up:g.l0);
            if(g.up>0){g.up=t0;g.l0=Math.min(g.l0,t0);if(g.up-g.l0<.9f)g.up=0;}else g.l0=t0;
            g.l1=Math.min(g.l1,g.l0);now=g.l1;
        }
        for(Rivers.Seg k:out){
            if(!k.lake)continue;
            float lo=k.l0,d0=1e9f;
            for(Rivers.Seg g:out){
                if(g.lake)continue;
                // Preserve float subtraction and float narrowing. A candidate
                // outside either axis of the current radius cannot win. The
                // strict > bound retains equality and rounded-distance ties.
                float dx=g.x1-k.x0,dz=g.z1-k.z0;
                float limit=Math.min(d0,k.w);
                if(Math.abs(dx)>limit||Math.abs(dz)>limit)continue;
                visits++;
                float d=(float)Math.hypot(dx,dz);
                if(d<d0){d0=d;lo=g.l1;}
            }
            if(d0<k.w)k.l0=k.l1=Math.min(k.l0,lo);
        }
        Rivers.Seg s=new Rivers.Seg();s.lake=true;s.x0=s.x1=pts.isEmpty()?0:(float)pts.get(0)[0];s.z0=s.z1=(float)pts.get(0)[1];s.w=2.6f;s.l0=s.l1=level.get(0).floatValue();s.depth=1.1f;s.edge=ids.get(0)^0x3333333333L;s.size=1e5f;s.river=id;out.add(s);
        return visits;
    }
    /** Trace segments are unpublished here. Clone the graph for independent
     * verification; the optimized path does not allocate this copy. */
    static ArrayList<Rivers.Seg> copy(List<Rivers.Seg> input){
        ArrayList<Rivers.Seg> out=new ArrayList<>(input.size());
        IdentityHashMap<Rivers.Seg,Rivers.Seg> copies=new IdentityHashMap<>();
        for(Rivers.Seg g:input){
            Rivers.Seg s=new Rivers.Seg();s.x0=g.x0;s.z0=g.z0;s.x1=g.x1;s.z1=g.z1;s.l0=g.l0;s.l1=g.l1;s.w=g.w;s.slope=g.slope;s.up=g.up;s.depth=g.depth;s.edge=g.edge;s.size=g.size;s.lake=g.lake;s.river=g.river;s.dx=g.dx;s.dz=g.dz;s.side=g.side;
            out.add(s);copies.put(g,s);
        }
        for(int i=0;i<input.size();i++){Rivers.Seg g=input.get(i);out.get(i).cliff=copies.getOrDefault(g.cliff,g.cliff);}
        return out;
    }
    static void verify(List<Rivers.Seg> expected,List<Rivers.Seg> actual){
        if(expected.size()!=actual.size())throw new AssertionError("river trace count");
        IdentityHashMap<Rivers.Seg,Integer> e=new IdentityHashMap<>(),a=new IdentityHashMap<>();
        for(int i=0;i<expected.size();i++){e.put(expected.get(i),i);a.put(actual.get(i),i);}
        for(int i=0;i<expected.size();i++){
            Rivers.Seg x=expected.get(i),y=actual.get(i);
            Integer xc=e.get(x.cliff),yc=a.get(y.cliff);
            if(!Objects.equals(xc,yc)||(xc==null&&x.cliff!=y.cliff)||x.edge!=y.edge||x.river!=y.river||x.lake!=y.lake||!Arrays.equals(RiverTileAssembly.words(x),RiverTileAssembly.words(y)))throw new AssertionError("river trace mismatch at "+i);
        }
    }
}
