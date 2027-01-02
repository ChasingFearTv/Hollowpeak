package hp;

import java.lang.reflect.Method;
import java.util.Map;

/** Exercises the real candidate wrapper, which checks all results against originalNext. */
public final class DrainageCheck {
    public static void main(String[] args)throws Exception{
        if(!Live.VERIFY||!Live.NATIVE_LAND||!Live.NATIVE_DRAINAGE)throw new AssertionError("verification flags required");
        checkCache();
        Method next=Rivers.class.getDeclaredMethod("next",int.class,int.class);next.setAccessible(true);
        Method springs=Rivers.class.getDeclaredMethod("prepareSprings",int.class,int.class);springs.setAccessible(true);
        int count=0,sources=0;
        for(Lands style:Lands.values())for(boolean frontier:new boolean[]{false,true}){
            Gen.Shared shared=new Gen.Shared(frontier?5:-123,style,frontier?Gen.Generation.FRONTIER:Gen.Generation.CLASSIC);
            Gen g=new Gen(shared);
            for(int[] p:new int[][]{{0,0},{-1,-1},{63,64},{-64,63},{128,-129},{-220,120}}){
                next.invoke(g.rivers,p[0],p[1]);count++;
                springs.invoke(g.rivers,p[0]/8,p[1]/8);sources++;
                // Clear only edge cache to force a second full search against warmed heights.
                shared.rivers.edges.clear();next.invoke(g.rivers,p[0],p[1]);count++;
            }
        }
        System.out.println("PASS "+count+" original/native drainage searches, "+sources+" spring squares and bounded cache");
    }
    static void checkCache(){
        Map<Integer,Integer> cache=DrainageCache.bounded(64);
        for(int i=0;i<64;i++)cache.put(i,i);
        if(cache.get(0)!=0)throw new AssertionError();cache.put(64,64);
        if(cache.containsKey(1)||!cache.containsKey(0)||cache.size()!=64)throw new AssertionError("LRU");
        for(int i=0;i<100000;i++){
            int value=cache.computeIfAbsent(i,k->k);
            if(value!=i||cache.size()>64)throw new AssertionError("cache bounds");
        }
    }
}
