package hp;

import java.util.*;
import java.util.concurrent.*;
import static hp.Blocks.*;

/** Recreate shared borders in opposite orders and on separate workers, including after cache eviction. */
public final class EcologyCheck {
    private record Snapshot(long terrain,int people,int falls,List<String> trees) {}
    static Snapshot make(Gen g,int x,int z) {
        Chunk c=new Chunk(x,z);
        g.generate(c);
        ArrayList<String> trees=new ArrayList<>();
        for(int i=x*2;i<=x*2+1;i++) for(int j=z*2;j<=z*2+1;j++) {
            for(Gen.Tree t:g.treesFor(i,j)) {
                if(t.reach>16 || t.x>>4!=i || t.z>>4!=j) throw new AssertionError("Tree halo");
                for(int a=i-1;a<=i+1;a++) for(int b=j-1;b<=j+1;b++)
                    for(Gen.Tree q:g.treesFor(a,b))
                        if(Grove.beats(q,t)) throw new AssertionError("Spacing at "+t.x+","+t.z);
                if(Frontier.reserved(g,t.x,t.z,t.reach)) throw new AssertionError("Blocked trail");
                trees.add(t.x+","+t.y+","+t.z+","+t.t+","+t.seed+","+t.height+","+t.snowy+","+t.crown+","+t.lean);
            }
        }
        return new Snapshot(LegacyTerrainCheck.checksum(c),Arrays.hashCode(c.npcs),Arrays.hashCode(c.falls),trees);
    }

    private static void verify(int seed,Lands style) throws Exception {
        var sh=new Gen.Shared(seed,style);
        var g=new Gen(sh);
        var points=new ArrayList<int[]>();
        for(int[] center:new int[][]{{0,0},{-58,68},{-46,-89},{-40,45}})
            for(int x=-1;x<=0;x++) for(int z=-1;z<=0;z++) points.add(new int[]{center[0]+x,center[1]+z});
        for(int i=-1;i<=1;i++) {
            var s=g.site(i,0);
            if(s!=null) points.add(new int[]{s.x>>5,s.z>>5});
        }
        var expected=new HashMap<Long,Snapshot>();
        for(int[] p:points) expected.put(Chunk.key(p[0],p[1]),make(g,p[0],p[1]));
        Collections.reverse(points);
        sh.trees.clear(); sh.candidates.clear();
        for(int[] p:points) if(!make(g,p[0],p[1]).equals(expected.get(Chunk.key(p[0],p[1]))))
            throw new AssertionError("Eviction/order at "+Arrays.toString(p));
        var fresh=new Gen.Shared(seed,style);
        Collections.shuffle(points,new Random(seed));
        try(var pool=Executors.newFixedThreadPool(4)) {
            List<Future<Snapshot>> parallel=new ArrayList<>();
            for(int[] p:points) parallel.add(pool.submit(()->make(new Gen(fresh),p[0],p[1])));
            for(int i=0;i<points.size();i++) {
                int[] p=points.get(i);
                if(!parallel.get(i).get().equals(expected.get(Chunk.key(p[0],p[1]))))
                    throw new AssertionError("Parallel generation at "+Arrays.toString(p));
            }
        }
        System.out.println(seed+" "+style+" cubic="+CUBIC+" matched "+points.size()+" chunks in 3 orders");
    }

    private static void joints() {
        var noise=new Noise(1337);
        for(String species:List.of("oak","cherry","giant","pine","birch","joak","jungle","willow","palm","acacia","autumn"))
            for(int seed=1;seed<=60;seed++) {
                var t=new Gen.Tree(); t.seed=seed; t.x=-seed; t.y=140; t.t=species;
                Grove.size(t,seed%31,seed/60.,noise,1,seed%2==0);
                Set<Integer> wood=new HashSet<>();
                Gen.growTree(t,(x,y,z,v)-> {
                    if(Math.max(Math.abs(x-t.x),Math.abs(z-t.z))>t.reach) throw new AssertionError("reach "+species);
                    if(KIND[v]==K_TRUNK) wood.add(x*65536+z*256+y);
                });
                var todo=new ArrayDeque<Integer>(); todo.add(t.x*65536+t.y+1);
                while(!todo.isEmpty()) {
                    int a=todo.remove();
                    if(wood.remove(a)) for(int d:new int[]{1,-1,256,-256,65536,-65536}) todo.add(a+d);
                }
                if(!wood.isEmpty()) throw new AssertionError("Disconnected "+species);
            }
    }

    public static void main(String[] args) throws Exception {
        for(int i=0;i<Gen.BIOMES.length;i++) if(Ecology.of(i)==null) throw new AssertionError("Missing "+i);
        joints();
        Blocks.look(false);
        verify(1337,Lands.WILD);
        Blocks.look(true);
        verify(-62819,Lands.NORTH);
        Blocks.look(false);
    }
}
