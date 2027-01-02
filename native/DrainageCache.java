package hp;

import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.FutureTask;
import java.util.function.Supplier;

/** Bounded access-order cache, for the isolated hybrid worker only. All methods
 * are synchronized by the wrapper, including computeIfAbsent. Cached values
 * must be deterministic, and may outlive eviction through ordinary references. */
final class DrainageCache {
    private DrainageCache() {}
    static <K,V> Map<K,V> bounded(int entries) {
        if(entries<1)throw new IllegalArgumentException("positive capacity required");
        return Collections.synchronizedMap(new LinkedHashMap<K,V>(16,.75f,true){
            @Override protected boolean removeEldestEntry(Map.Entry<K,V> eldest){return size()>entries;}
        });
    }
    /** The cached value, made by whichever thread asks first. Others wait only
     * for that key: computeIfAbsent would hold the whole cache meanwhile. The
     * maker must not ask for another value of the same cache. */
    static <K,V> V once(Map<K,V> cache,ConcurrentHashMap<K,FutureTask<V>> running,K key,Supplier<V> maker) {
        V known=cache.get(key);
        if(known!=null)return known;
        var mine=new FutureTask<V>(()->{
            // Somebody may have finished between the look above and now.
            V done=cache.get(key);
            if(done==null)cache.put(key,done=maker.get());
            return done;
        });
        var task=running.putIfAbsent(key,mine);
        if(task==null){
            task=mine;
            try{mine.run();}finally{running.remove(key,mine);}
        }
        try{return task.get();}
        catch(ExecutionException e){throw new IllegalStateException(e.getCause());}
        catch(InterruptedException e){Thread.currentThread().interrupt();throw new IllegalStateException(e);}
    }
}
