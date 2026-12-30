package hp;

import java.util.*;
import java.util.concurrent.*;
import static hp.Blocks.*;

/** Measures what the generator really grows in every surface region: canopy, species, snow and ground, against the ranges the art direction asks for.
 * Arguments: patches per region (default 8), then seeds. Prints a table; exits 1 when a region leaves its range. */
public final class BiomeSurvey {
    /** Share of the ground under tree crowns, in percent. Regions without a stated range are only reported. */
    static final int[][] CANOPY=new int[31][];
    static {
        int[][] r={{0,5,20},{1,45,75},{2,40,70},{3,25,55},{4,0,5},{5,2,12},{6,65,90},{7,0,12},{8,40,75},{15,0,8},{19,3,15},{27,50,80}};
        for(int[] a:r) CANOPY[a[0]]=new int[]{a[1],a[2]};
    }
    private static final int SIDE=64;
    private record Patch(int bio,double canopy,Map<String,Integer> species,Map<Integer,Integer> ground,double height) {}

    private static Patch measure(Gen g,int bio,int x0,int z0) {
        var species=new TreeMap<String,Integer>(); var ground=new TreeMap<Integer,Integer>(); var trees=new ArrayList<Gen.Tree>(); double tall=0; int n=0;
        for(int i=(x0>>4)-1;i<=(x0+SIDE>>4)+1;i++) for(int j=(z0>>4)-1;j<=(z0+SIDE>>4)+1;j++) for(Gen.Tree t:g.treesFor(i,j)) {
            if(t.slot>=10) continue; trees.add(t);
            if(t.x>=x0 && t.x<x0+SIDE && t.z>=z0 && t.z<z0+SIDE) { species.merge(t.t,1,Integer::sum); tall+=t.height; n++; }
        }
        int under=0,all=0; var c=new Gen.Col(); var d=new Gen.Col();
        for(int x=x0;x<x0+SIDE;x+=2) for(int z=z0;z<z0+SIDE;z+=2) {
            all++; for(Gen.Tree t:trees) { double r=Math.max(1,t.crown); if(Math.hypot(t.x-x,t.z-z)<=r) { under++; break; } }
            if((x-x0&7)==0 && (z-z0&7)==0) { g.column(x,z,c); double s=Math.hypot(g.column(x+2,z,d).h-c.h,g.column(x,z+2,d).h-c.h)/2; ground.merge(Ecology.surface(c,1/Math.sqrt(1+s*s),c.h,g.N.n2(x*.09,z*.09),g.S.wilds),1,Integer::sum); }
        }
        return new Patch(bio,100.*under/all,species,ground,n==0?0:tall/n);
    }

    public static void main(String[] a) throws Exception {
        int want=a.length>0?Integer.parseInt(a[0]):8; int[] seeds=a.length>1?Arrays.stream(a).skip(1).mapToInt(Integer::parseInt).toArray():new int[]{1337,54321,-4242};
        var found=new ArrayList<Future<Patch>>();
        try(var pool=Executors.newFixedThreadPool(Integer.getInteger("hp.threads",6))) {
            for(int seed:seeds) {
                var sh=new Gen.Shared(seed,Lands.WILD); sh.bare=true; var g=new Gen(sh); var r=new Random(seed*31L+7); int[] have=new int[31]; var o=new Gen.Col();
                for(int k=0;k<60000;k++) {
                    int x=r.nextInt(60000)-30000,z=r.nextInt(60000)-30000; boolean ok=true; int bio=-1;
                    // the patch belongs to the region, on land away from peaks. Neighbours reach into each other, so one corner may differ
                    g.land(x+32,z+32,o); bio=o.surfaceBio; if(have[bio]>=want || o.mm>.2 || o.land<.99 || o.h<SEA+1) continue; int same=0;
                    for(int[] q:new int[][]{{0,0},{63,0},{0,63},{63,63}}) { g.land(x+q[0],z+q[1],o); if(o.mm>.2 || o.land<.99) ok=false; if(o.surfaceBio==bio) same++; }
                    if(!ok || same<3) continue;
                    have[bio]++; int b=bio; found.add(pool.submit(()->measure(new Gen(sh),b,x,z)));
                }
            }
        }
        var by=new TreeMap<Integer,List<Patch>>(); for(var f:found) by.computeIfAbsent(f.get().bio,k->new ArrayList<>()).add(f.get());
        int bad=0; System.out.printf("%-24s %7s %15s %7s  %-6s  species, then ground%n","region","patches","canopy % (range)","wanted","height");
        for(int i=0;i<31;i++) {
            if(i>=9 && i<=13) continue; var l=by.get(i); if(l==null) { System.out.println(Gen.BIOMES[i]+": no patch found"); bad++; continue; }
            double mean=l.stream().mapToDouble(Patch::canopy).average().orElse(0),lo=l.stream().mapToDouble(Patch::canopy).min().orElse(0),hi=l.stream().mapToDouble(Patch::canopy).max().orElse(0),tall=l.stream().filter(p->p.height>0).mapToDouble(Patch::height).average().orElse(0);
            var sp=new TreeMap<String,Integer>(); var gr=new TreeMap<Integer,Integer>(); for(var p:l) { p.species.forEach((k,v)->sp.merge(k,v,Integer::sum)); p.ground.forEach((k,v)->gr.merge(k,v,Integer::sum)); }
            int[] w=CANOPY[i]; boolean out=w!=null && (mean<w[0] || mean>w[1]); if(out) bad++;
            System.out.printf("%-24s %7d %5.1f (%2.0f-%3.0f) %9s  %5.1f  %s | %s%s%n",i+" "+Gen.BIOMES[i],l.size(),mean,lo,hi,w==null?"":w[0]+"-"+w[1],tall,share(sp,k->k),share(gr,BiomeSurvey::block),out?"   <-- outside":"");
        }
        System.out.println(bad+" regions outside their range or missing"); System.exit(bad>0?1:0);
    }
    /** The name a block has in the source. */
    private static String block(int id) {
        for(var f:Blocks.class.getFields()) try { if(f.getType()==int.class && java.lang.reflect.Modifier.isStatic(f.getModifiers()) && f.getName().matches("GRASS|DIRT|MOSS|CLAY|SAND|STONE|SLATE|REDROCK|SNOW|ICE") && f.getInt(null)==id) return f.getName(); } catch(IllegalAccessException e) { throw new AssertionError(e); }
        return "#"+id;
    }
    private static <K> String share(Map<K,Integer> m,java.util.function.Function<K,String> name) {
        int all=m.values().stream().mapToInt(v->v).sum(); var b=new StringBuilder(); m.entrySet().stream().sorted((p,q)->q.getValue()-p.getValue()).limit(4).forEach(e->b.append(name.apply(e.getKey())).append(' ').append(100*e.getValue()/all).append("% ")); return b.toString().trim();
    }
}
