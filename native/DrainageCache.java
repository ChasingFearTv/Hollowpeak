package hp;

import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.Map;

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
}
