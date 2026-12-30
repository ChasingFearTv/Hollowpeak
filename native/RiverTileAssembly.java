package hp;

import java.util.*;

/** Deterministic tile finalization for the transitional worker. The original
 * trace discovery, lake geometry, float narrowing and ordering are unchanged.
 * This boundary is intentionally independent of Gen and the FFM bridge. */
final class RiverTileAssembly {
    static final boolean SCALAR=Boolean.getBoolean("hp.scalarRiverFinish");
    private static final int CELL=16, MIN_SEGMENTS=128, MIN_ENDS=4, MAX_INDEX=262144;
    private RiverTileAssembly() {}

    /** In-place finalization; returns exact distance evaluations for tests. */
    static long finish(ArrayList<Rivers.Seg> all) {
        HashMap<Long,Rivers.Seg> best=new HashMap<>();
        for(Rivers.Seg s:all){
            Rivers.Seg b=best.get(s.edge);
            if(b==null||s.size>b.size||s.size==b.size&&s.river>b.river)best.put(s.edge,s);
        }
        // The winner is a river, not a single segment: retain every piece of its edge.
        all.removeIf(s->best.get(s.edge).river!=s.river);
        all.sort((a,b)->a.edge!=b.edge?Long.compare(a.edge,b.edge):a.size!=b.size?Float.compare(a.size,b.size):Float.compare(a.x0,b.x0));
        return joins(all);
    }

    private static int cell(float x){return (int)Math.floor((double)x/CELL);}
    private static long key(int x,int z){return ((long)x<<32)|(z&0xffffffffL);}
    // Keep neighbor arithmetic away from overflow; unusual coordinates use the
    // exact scalar path instead. Nonfinite values also retain scalar semantics.
    private static boolean indexable(float x){return Float.isFinite(x)&&Math.abs((double)x)<(double)Integer.MAX_VALUE*CELL-2*CELL;}
    private static final class Grid {
        final Map<Long,ArrayList<Integer>> buckets=new HashMap<>();
        static Grid build(ArrayList<Rivers.Seg> all){
            Grid g=new Grid();
            for(int i=0;i<all.size();i++){
                Rivers.Seg s=all.get(i);
                if(s.lake)continue;
                if(!indexable(s.x0)||!indexable(s.z0))return null;
                g.buckets.computeIfAbsent(key(cell(s.x0),cell(s.z0)),k->new ArrayList<>()).add(i);
            }
            return g;
        }
    }
    private static final class Nearest {
        int index=-1;
        double distance=12;
        long visits;
        void consider(ArrayList<Rivers.Seg> all,Rivers.Seg from,int i){
            Rivers.Seg to=all.get(i);
            if(to.lake||to.river==from.river)return;
            visits++;
            // Both subtractions must remain float operations before widening.
            double d=Math.hypot(to.x0-from.x1,to.z0-from.z1);
            // Grid iteration is unordered: reproduce the scalar first-wins tie.
            if(d<distance||(index>=0&&d==distance&&i<index)){distance=d;index=i;}
        }
    }
    private static long joins(ArrayList<Rivers.Seg> all){
        ArrayList<Rivers.Seg> more=new ArrayList<>();
        HashMap<Integer,Rivers.Seg> end=new HashMap<>();
        for(Rivers.Seg s:all){
            if(s.lake)continue;
            Rivers.Seg e=end.get(s.river);
            if(e==null||s.size>e.size)end.put(s.river,s);
        }
        // Retain the original HashMap iteration order for appended falls. Do
        // not sort by river ID: downstream shape ties depend on segment order.
        Grid grid=all.size()>=MIN_SEGMENTS&&all.size()<=MAX_INDEX&&end.size()>=MIN_ENDS?Grid.build(all):null;
        long visits=0;
        for(Rivers.Seg s:end.values()){
            Nearest n=new Nearest();
            if(grid==null||!indexable(s.x1)||!indexable(s.z1)){
                for(int i=0;i<all.size();i++)n.consider(all,s,i);
            }else{
                int cx=cell(s.x1),cz=cell(s.z1);
                // An accepted distance is strictly <12, even after float
                // subtraction rounding; a 16-unit cell plus its 8 neighbors
                // conservatively includes every such start point.
                for(int dz=-1;dz<=1;dz++)for(int dx=-1;dx<=1;dx++){
                    ArrayList<Integer> bucket=grid.buckets.get(key(cx+dx,cz+dz));
                    if(bucket!=null)for(int i:bucket)n.consider(all,s,i);
                }
            }
            visits+=n.visits;
            if(n.index<0)continue;
            Rivers.Seg to=all.get(n.index);
            if(s.l1-to.l0<.85||s.l1-to.l0>90)continue;
            Rivers.Seg g=new Rivers.Seg();
            g.x0=s.x1;g.z0=s.z1;g.dx=s.dx;g.dz=s.dz;
            double l=Math.max(3,n.distance);
            g.x1=(float)(g.x0+s.dx*l);g.z1=(float)(g.z0+s.dz*l);
            g.w=s.w;g.up=s.l1;g.l0=g.l1=to.l0;g.depth=s.depth+1;
            g.edge=s.edge^0x77;g.size=s.size+1;g.river=s.river;g.slope=.02f;g.side=to.side;
            if(g.up-g.l0>13)g.cliff=g;
            more.add(g);
        }
        all.addAll(more);
        return visits;
    }
    /** Exact ordered parity, including external and self cliff references. */
    static void verify(List<Rivers.Seg> input,List<Rivers.Seg> expected,List<Rivers.Seg> actual){
        if(expected.size()!=actual.size())throw new AssertionError("river tile count");
        Set<Rivers.Seg> originals=Collections.newSetFromMap(new IdentityHashMap<>());
        originals.addAll(input);
        for(int i=0;i<expected.size();i++){
            Rivers.Seg a=expected.get(i),b=actual.get(i);
            boolean cliff=a.cliff==a?b.cliff==b:a.cliff==b.cliff;
            if(((originals.contains(a)||originals.contains(b))&&a!=b)||!cliff||a.edge!=b.edge||a.river!=b.river||a.lake!=b.lake||!Arrays.equals(words(a),words(b)))
                throw new AssertionError("river tile mismatch at "+i);
        }
    }
    static int[] words(Rivers.Seg s){
        float[] values={s.x0,s.z0,s.x1,s.z1,s.l0,s.l1,s.w,s.slope,s.up,s.depth,s.size,s.dx,s.dz,s.side};
        int[] bits=new int[values.length];for(int i=0;i<bits.length;i++)bits[i]=Float.floatToRawIntBits(values[i]);return bits;
    }
}
