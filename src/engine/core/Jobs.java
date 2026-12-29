package engine.core;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicLong;

/** Worker pool with priorities (lower runs first). Uses most cores but leaves room for the main thread, driver and audio. */
public final class Jobs {
    private record Task(int prio, long seq, Runnable r, Object owner) implements Comparable<Task> { public int compareTo(Task o) { return prio != o.prio ? Integer.compare(prio, o.prio) : Long.compare(seq, o.seq); } }
    private final PriorityBlockingQueue<Task> q = new PriorityBlockingQueue<>(1024); private final AtomicLong seq = new AtomicLong(); private final Thread[] th; private volatile boolean stop; public final int threads;
    public Jobs() { this(Integer.getInteger("hp.threads", Math.max(2, Math.min(28, Runtime.getRuntime().availableProcessors() - 4)))); }
    public Jobs(int n) { threads = n; th = new Thread[n]; for (int i = 0; i < n; i++) { th[i] = new Thread(this::run, "worker-" + i); th[i].setDaemon(true); th[i].setPriority(Thread.NORM_PRIORITY - 2); th[i].start(); } }
    private void run() { while (!stop) try { q.take().r.run(); } catch (InterruptedException e) { return; } catch (Throwable t) { if (stop) return; /* interrupted because the game closes */ Log.error("worker task failed", t); } }
    public void submit(int prio, Runnable r) { submit(prio, r, null); }
    /** Work that belongs to something which may be closed before it is done, see drop. */ public void submit(int prio, Runnable r, Object owner) { q.add(new Task(prio, seq.getAndIncrement(), r, owner)); }
    /** Forgets all waiting work of an owner. What is running already finishes. */ public void drop(Object owner) { q.removeIf(t -> t.owner == owner); }
    /** Has every worker run something once, before anything else, for example to drop what it keeps for itself. Does not wait. */
    public void each(Runnable r) { CyclicBarrier all = new CyclicBarrier(threads); for (int i = 0; i < threads; i++) submit(Integer.MIN_VALUE, () -> { try { r.run(); all.await(3, TimeUnit.SECONDS); } catch (InterruptedException | BrokenBarrierException | TimeoutException ignored) { /* a busy worker comes later */ } }); }
    public int pending() { return q.size(); }
    public void close() { stop = true; for (Thread t : th) t.interrupt(); for (Thread t : th) try { t.join(500); } catch (InterruptedException ignored) { } }
}
