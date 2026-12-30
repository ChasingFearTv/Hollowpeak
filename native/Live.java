package hp;

import engine.gfx.MeshData;
import java.io.*;
import java.nio.*;
import java.util.*;
import java.util.concurrent.*;
import static hp.Blocks.*;

/**
 * Transitional generator worker. stdout is exclusively the HPL9 binary stream.
 * One instance is one lane: it owns every scratch buffer and serves one request
 * at a time. Lanes share only the generator's thread-safe caches and pristine,
 * read-only chunks, as the threads of the original World do.
 */
public final class Live {
    static final boolean VERIFY=Boolean.getBoolean("hp.verify");
    static final boolean NATIVE_LAND=Boolean.getBoolean("hp.nativeLand");
    // Diagnostic fallback: compare compact per-column output with the full batch.
    static final boolean GROUND_BATCH=!Boolean.getBoolean("hp.columnGround");
    static final boolean COLUMN_BATCH=!Boolean.getBoolean("hp.scalarColumns");
    static final boolean NATIVE_DRAINAGE=COLUMN_BATCH&&!Boolean.getBoolean("hp.scalarDrainage");
    /** Terrain of new worlds, unless a check asks for an older one. */
    static final Gen.Generation GENERATION=Gen.Generation.valueOf(System.getProperty("hp.generation","ECOLOGY"));
    static Gen.Shared shared(int seed){return new Gen.Shared(seed,Lands.WILD,GENERATION);}
    /** Pristine chunks. Nobody may write to one after its task has finished. */
    static final class Chunks {
        // Radius 5 needs 13 x 13 with the border; the rest helps on the way back.
        private static final int LIMIT=196;
        private final Map<Long,FutureTask<Chunk>> map=new LinkedHashMap<>(256,.75f,true) {
            protected boolean removeEldestEntry(Map.Entry<Long,FutureTask<Chunk>> e){return size()>LIMIT;}
        };
        synchronized FutureTask<Chunk> task(int x,int z,Gen gen){
            return map.computeIfAbsent(Chunk.key(x,z),key->new FutureTask<>(()->{
                Chunk v=new Chunk(x,z); gen.generate(v); return v;
            }));
        }
    }
    /** Whole replies are assembled here, so lanes never interleave on the pipe. */
    static final class Reply extends ByteArrayOutputStream {
        private static final int RETAIN=16<<20;
        Reply(){super(1<<20);}
        synchronized void send(DataOutputStream pipe,int id) throws IOException {
            synchronized(pipe){pipe.writeInt(id);pipe.write(buf,0,count);pipe.flush();}
            if(buf.length>RETAIN)buf=new byte[1<<20];
            reset();
        }
    }
    final Gen gen;
    final Mesher mesher;
    final Chunks chunks;
    final Reply reply=new Reply();
    final DataOutputStream out=new DataOutputStream(reply);
    final byte[] scratch=new byte[262144];
    final IntBuffer words=ByteBuffer.wrap(scratch).order(ByteOrder.LITTLE_ENDIAN).asIntBuffer();

    Live(int seed) { this(shared(seed),new Chunks()); }
    Live(Gen.Shared shared,Chunks chunks) {
        gen=new Gen(shared);
        mesher=new Mesher(gen);
        this.chunks=chunks;
    }
    void write(int[] a) throws IOException {
        out.writeInt(a.length);
        for(int i=0;i<a.length;i+=words.capacity()){
            int n=Math.min(words.capacity(),a.length-i);
            words.clear().put(a,i,n);
            out.write(scratch,0,n*4);
        }
    }
    // Reuse output storage across requests, avoiding Chunk.pack's allocation/growth/copy.
    final byte[] packed=new byte[Kernels.PACK_CAPACITY];
    final int[] packedLength=new int[1];
    void writeChunk(Chunk c) throws IOException {
        if(c.light()!=null){byte[] original=c.pack();out.writeInt(original.length);out.write(original);return;}
        int n=Kernels.pack(c.t(),c.d(),packed,packedLength);
        if(VERIFY){byte[] original=c.pack();if(!Arrays.equals(original,0,original.length,packed,0,n))throw new AssertionError("chunk pack mismatch");}
        out.writeInt(n);out.write(packed,0,n);
    }
    final byte[] mapping=new byte[144];
    void materials() throws IOException {
        try(var input=new DataInputStream(new BufferedInputStream(new FileInputStream("native/target/materials.hp3")))){
            if(input.readInt()!=0x48504d33)throw new IOException("Expected HPM3");
            input.skipNBytes(8);
            input.readFully(mapping);
            for(int[] face:FACE)for(int j=0;j<4;j++){
                int value=input.readInt();
                if(face!=null)face[j]=value;
            }
            for(int j=0;j<Mesher.TURNS.length;j++)Mesher.TURNS[j]=input.readBoolean();
        }
    }
    // Resolve logical layers once per upload. Ground vertices carry their nearest solid material.
    void resolveOriginal(MeshData m,Chunk[] area){
        for(int j=0;j<m.v.length;j+=7){
            int word=m.v[j+1],layer=word>>>24;
            if((word>>16&127)==0){
                int x=((m.v[j]&65535)>>10)-4,z=((word&65535)>>10)-4;
                int y=(m.v[j]>>>16)/120;
                Chunk c=area[4+(x>>5)+3*(z>>5)];
                int i=Chunk.idx(x&31,y,z&31);
                int id=c.t()[i]&255;
                if((id==AIR||id==WATER)&&y>0)id=c.t()[i-1]&255;
                layer=128+Grounds.of(id);
            }
            if((word>>16&127)==7){
                int x=((m.v[j]&65535)>>10)-4,z=((word&65535)>>10)-4;
                int y=Math.min(H-1,(m.v[j]>>>16)/120),depth=0;
                short[] cells=area[4+(x>>5)+3*(z>>5)].t();
                for(int h=y;h>=0 && depth<48;h--){
                    int id=cells[Chunk.idx(x&31,h,z&31)]&255;
                    if(id!=WATER && id!=AIR)break;
                    depth++;
                }
                m.v[j+3]=depth;
            }
            m.v[j+1]=(word&0xffffff)|(mapping[layer]<<24);
        }
        for(int j=2;j<m.l.length;j+=5)m.l[j]=(m.l[j]&0xffffff)|(mapping[m.l[j]>>>24]<<24);

    }
    void furniture() throws IOException {
        try {
            var any=Furniture.class.getDeclaredField("any");
            any.setAccessible(true);
            any.setBoolean(null,true);
        } catch(ReflectiveOperationException e){throw new IOException(e);}
        for(int id:Furnish.IDS){Furniture.OWN[id]=true;Blocks.open(id);}
    }
    int[] instancesOriginal(Chunk[] area,short[] light){
        int[] fixed=Furniture.find(area);
        if(fixed==null)return new int[0];
        int[] instances=new int[fixed.length/4*6];
        for(int i=0,j=0;i<fixed.length;i+=4){
            int x=fixed[i],y=fixed[i+1],z=fixed[i+2],v=fixed[i+3],id=v&255;
            int side=Props.is(id)?Props.side(v):v>>>16&3;
            int at=Chunk.idx(x&31,y,z&31);
            double top=y==0?0:Props.top(area[4].t()[at-1]&255);
            float lift=top>0&&id!=Props.TABLE&&(Props.is(id)||id==LANTERN)?(float)top-1:0;
            instances[j++]=id;
            instances[j++]=Float.floatToIntBits(x+.5f);
            instances[j++]=Float.floatToIntBits(y+lift);
            instances[j++]=Float.floatToIntBits(z+.5f);
            instances[j++]=Props.turns(side);
            instances[j++]=light[at]&65535;
        }
        return instances;
    }
    private Kernels.Output output;
    void resolve(MeshData m,Chunk[] area){
        if(VERIFY){
            int[] v=m.v.clone(),l=m.l.clone();
            output.resolve(area,v,l,mapping);
            resolveOriginal(m,area);
            if(!Arrays.equals(v,m.v)||!Arrays.equals(l,m.l))throw new AssertionError("mesh output resolution mismatch");
        }else output.resolve(area,m.v,m.l,mapping);
        if(m.deep!=null)resolve(m.deep,area);
    }
    int[] instances(Chunk[] area,short[] light){
        int[] result=output.instances(area,light);
        if(VERIFY){
            int[] original=instancesOriginal(area,light);
            if(!Arrays.equals(result,original))throw new AssertionError("furniture instance output mismatch");
            return original;
        }
        return result;
    }
    final EditRequest edits = new EditRequest();
    /** A private copy to put edits on. Other lanes may be reading the original. */
    static Chunk copy(Chunk from){
        Chunk c=new Chunk(from.cx,from.cz);
        System.arraycopy(from.t(),0,c.T,0,VOX);System.arraycopy(from.d(),0,c.D,0,VOX);
        System.arraycopy(from.tint,0,c.tint,0,c.tint.length);System.arraycopy(from.bio,0,c.bio,0,c.bio.length);
        System.arraycopy(from.map,0,c.map,0,c.map.length);System.arraycopy(from.level,0,c.level,0,c.level.length);
        System.arraycopy(from.flowX,0,c.flowX,0,c.flowX.length);System.arraycopy(from.flowZ,0,c.flowZ,0,c.flowZ.length);
        System.arraycopy(from.foam,0,c.foam,0,c.foam.length);
        c.state=from.state;c.npcs=from.npcs;c.lights=from.lights;c.falls=from.falls;
        return c;
    }
    private void hello(DataOutputStream pipe,boolean reference) throws IOException {
        double[] sp=reference ? Export.forest(gen) : gen.findSpawn();
        pipe.writeBytes("HPL9");
        pipe.writeFloat((float)sp[0]); pipe.writeFloat((float)sp[1]);
        for(boolean solid:SOLID)pipe.writeBoolean(solid);
        // Preserve the native controller's conservative natural terrain collision
        // until the original density-aware Mover is fully ported and qualified.
        CollisionTables.write(pipe,v->smooth(v)&&SOLID[v&255]?FULL:boxes(v));
        // Ray metadata is independent of the conservative movement boxes.
        // Preserve original Space.ray plant and fixture selection policy.
        pipe.writeBoolean(CUBIC);
        pipe.write(KIND);
        for(int id=0;id<256;id++){
            int k=KIND[id];
            int fallback=k==K_LEAF||id==LADDER?1:k==K_PLANT?
                (id==TALLGRASS||id==BERRY||id>=Props.WHEAT&&id<=Props.CROPS?2:3):
                id==TORCH||id==LANTERN||Props.is(id)?4:0;
            pipe.writeByte(fallback);
        }
        pipe.flush();
    }
    private final Chunk[] area=new Chunk[9];
    /** Builds the reply to the request held in edits. */
    void build(int cx,int cz) throws Exception {
        var tasks=new ArrayList<FutureTask<Chunk>>(9);
        try {
            // Generate whatever nobody has started yet before waiting for others.
            for(int k=0;k<9;k++){
                var task=chunks.task(cx+k%3-1,cz+k/3-1,gen);
                tasks.add(task);
                task.run();
            }
            // A complete request is authoritative; omitted edits must not leak
            // from a prior reply, and edits must not reach the shared chunks.
            for(int k=0;k<9;k++){
                Chunk pristine=tasks.get(k).get();
                area[k]=edits.length(k)==0?pristine:copy(pristine);
                if(edits.length(k)!=0)edits.apply(k,area[k].t(),area[k].d());
            }
            MeshData m=mesher.mesh(area);
            resolve(m,area);
            writeChunk(area[4]);out.write(area[4].bio);out.writeBoolean(gen.townAt(cx*32+16,cz*32+16,34)!=null);
            write(m.v);write(m.i);out.writeInt(m.nWater);write(m.g);write(m.l);
            out.writeBoolean(m.deep!=null);
            if(m.deep!=null){write(m.deep.v);write(m.deep.i);}
            write(instances(area,m.light));
            out.flush();
        } finally {
            for(int k=0;k<9;k++) if(area[k]!=null && edits.length(k)!=0) edits.restore(k,area[k].t(),area[k].d());
            edits.releaseLarge();
            Arrays.fill(area,null);
        }
    }
    /** Serves requests until the pipe closes. Replies carry the request's number and may arrive in any order. */
    static void run(int seed,boolean reference,int count) throws Exception {
        var in=new DataInputStream(new BufferedInputStream(System.in));
        var pipe=new DataOutputStream(new BufferedOutputStream(System.out,262144));
        System.setOut(System.err);
        var shared=shared(seed);
        var chunks=new Chunks();
        var lanes=new ArrayList<Live>();
        for(int i=0;i<count;i++)lanes.add(new Live(shared,chunks));
        var first=lanes.getFirst();
        first.furniture();
        Kernels.refreshBlockTables();
        first.materials();
        for(Live lane:lanes){System.arraycopy(first.mapping,0,lane.mapping,0,lane.mapping.length);lane.output=new Kernels.Output();}
        first.hello(pipe,reference);
        var idle=new ArrayBlockingQueue<Live>(count,true,lanes);
        var pool=Executors.newFixedThreadPool(count,task->{
            Thread t=new Thread(task,"chunk-lane");t.setDaemon(true);return t;
        });
        while(true){
            int id;
            try{id=in.readInt();}catch(EOFException end){break;}
            int cx=in.readInt(),cz=in.readInt();
            Live lane=idle.take();
            lane.edits.read(in,VOX);
            pool.execute(()->{
                try{lane.build(cx,cz);lane.reply.send(pipe,id);idle.add(lane);}
                catch(Throwable t){
                    // The client treats a closed pipe as fatal. Never hide a lane.
                    t.printStackTrace();
                    Runtime.getRuntime().halt(1);
                }
            });
        }
        for(int i=0;i<count;i++)idle.take();
    }
    public static void main(String[] args) throws Exception {
        int count=Integer.getInteger("hp.lanes",1);
        if(count<1||count>16)throw new IllegalArgumentException("hp.lanes must be 1 to 16");
        run(Integer.parseInt(args[0]),Boolean.parseBoolean(args[1]),count);
    }
}
