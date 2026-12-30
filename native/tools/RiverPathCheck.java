package hp;

import java.util.*;

/** Compare optimized discovery with the exact scalar body extracted by bridge.ps1. */
public final class RiverPathCheck {
    private static final RiverPath builder=new RiverPath();
    private static long scalarCoordinates,candidateCoordinates,points,cells,accepted,rejected,reachEnds,seaEnds,lakeEnds;
    private static int cases;
    private static final class Fixture implements RiverPath.Terrain {
        final Noise noise;
        final Map<Long,Rivers.Edge> edges=new HashMap<>();
        final Map<Long,Double> heights=new HashMap<>();
        final ArrayList<Long> visits=new ArrayList<>();
        long coords;
        Fixture(int seed){noise=new Noise(seed);}
        public double px(int i,int j){coords++;return (i+(noise.hash(i,j,801)-.5)*.7)*Rivers.STEP;}
        public double pz(int i,int j){coords++;return (j+(noise.hash(i,j,802)-.5)*.7)*Rivers.STEP;}
        public double height(int i,int j){visits.add(Chunk.key(i,j));return Objects.requireNonNull(heights.get(Chunk.key(i,j)));}
        public Rivers.Edge next(int i,int j){return Objects.requireNonNull(edges.get(Chunk.key(i,j)));}
        public double hash(int i,int j,int salt){return noise.hash(i,j,salt);}
        void reset(){coords=0;visits.clear();}
        void edge(int x,int z,int[] path,int flooded,double height){
            Rivers.Edge e=new Rivers.Edge();e.flooded=flooded;e.cells=path;
            e.end=path.length==0;e.to=e.end?Chunk.key(x,z):Chunk.key(path[path.length-2],path[path.length-1]);
            long k=Chunk.key(x,z);edges.put(k,e);heights.put(k,height);
        }
    }
    private static void check(Fixture f,int x,int z){
        f.reset();RiverPath.Result expected=Rivers.tracePathScalar(f,x,z);long base=f.coords;List<Long> visited=List.copyOf(f.visits);
        f.reset();RiverPath.Result actual=builder.build(f,x,z);RiverPath.verify(expected,actual);
        if(!visited.equals(f.visits))throw new AssertionError("height query order");
        if(f.coords>base)throw new AssertionError("extra coordinate queries");
        scalarCoordinates+=base;candidateCoordinates+=f.coords;cases++;
        if(actual==null){rejected++;return;}
        accepted++;points+=actual.pts().size();cells+=(actual.pts().size()/4-1)/2;
        double[] lastLake=actual.lakes().isEmpty()?null:actual.lakes().get(actual.lakes().size()-1);
        if(lastLake!=null&&lastLake[2]==34)reachEnds++;
        else if(actual.level().get(actual.level().size()-1)==Rivers.SEALEVEL)seaEnds++;
        else if(lastLake!=null)lakeEnds++;
    }
    public static void main(String[] args){
        // Immediate sea, closed spring, short rejected trace, reach cap,
        // varying node counts and multi-cell edges, both coordinate signs.
        Fixture sea=new Fixture(0);sea.heights.put(Chunk.key(0,0),114.0);check(sea,0,0);
        Fixture closed=new Fixture(1);closed.edge(-8,9,new int[0],419,210);check(closed,-8,9);
        Fixture shortPath=new Fixture(2);shortPath.edge(5,-9,new int[]{6,-9},0,180);shortPath.edge(6,-9,new int[0],0,170);check(shortPath,5,-9);
        Random r=new Random(0x48504c3436L);
        for(int trial=0;trial<800;trial++){
            Fixture f=new Fixture(r.nextInt());int sx=r.nextInt(200000)-100000,sz=r.nextInt(200000)-100000,x=sx,z=sz;
            int sign=trial%2==0?1:-1;int n=1+r.nextInt(22);double h=320;
            for(int node=0;node<n;node++){
                int m=1+r.nextInt(trial%13==0?220:12);int[] path=new int[m*2];int a=x,b=z;
                for(int j=0;j<m;j++){a+=sign;b+=r.nextInt(3)-1;path[j*2]=a;path[j*2+1]=b;}
                f.edge(x,z,path,r.nextInt(420),h);x=a;z=b;h-=.05+r.nextDouble()*4;
            }
            // The canonical reach cutoff can request a final height without
            // visiting its edge. Make every potential endpoint available.
            if(trial%3==0)f.heights.put(Chunk.key(x,z),114.0);else f.edge(x,z,new int[0],r.nextInt(420),h);
            check(f,sx,sz);
        }
        // Reuse the same scratch after a large trace and prove no prior result
        // aliases its buffers by comparing a saved result after another call.
        Fixture f=new Fixture(9);f.edge(0,0,new int[]{1,0,2,0,3,0,4,0,5,0,6,0},20,200);f.edge(6,0,new int[0],18,190);
        RiverPath.Result old=builder.build(f,0,0);RiverPath.Result ref=Rivers.tracePathScalar(f,0,0);builder.build(closed,-8,9);RiverPath.verify(ref,old);check(f,0,0);
        if(accepted==0||rejected==0||reachEnds==0||seaEnds==0||lakeEnds==0||candidateCoordinates>=scalarCoordinates)throw new AssertionError("fixture coverage");
        System.out.printf(Locale.ROOT,"PASS %d path cases, %d accepted, %d rejected, %d smoothed points, %d traversed cells; reach=%d sea=%d lake=%d; coordinate evaluations %d -> %d%n",cases,accepted,rejected,points,cells,reachEnds,seaEnds,lakeEnds,scalarCoordinates,candidateCoordinates);
    }
}
