package hp;

import engine.gfx.MeshData;
import java.io.*;
import java.nio.*;
import java.util.*;
import static hp.Blocks.*;

/** Transitional generator worker. stdout is exclusively the HPL8 binary stream. */
public final class Live {
    static final boolean VERIFY=Boolean.getBoolean("hp.verify");
    static final boolean NATIVE_LAND=Boolean.getBoolean("hp.nativeLand");
    // Diagnostic fallback: compare compact per-column output with the full batch.
    static final boolean GROUND_BATCH=!Boolean.getBoolean("hp.columnGround");
    static final boolean COLUMN_BATCH=!Boolean.getBoolean("hp.scalarColumns");
    static final boolean NATIVE_DRAINAGE=COLUMN_BATCH&&!Boolean.getBoolean("hp.scalarDrainage");
    final Gen gen;
    final Mesher mesher;
    final Map<Long,Chunk> cache=new LinkedHashMap<>(128,.75f,true) {
        protected boolean removeEldestEntry(Map.Entry<Long,Chunk> e){return size()>100;}
    };
    final DataInputStream in=new DataInputStream(new BufferedInputStream(System.in));
    final DataOutputStream out=new DataOutputStream(new BufferedOutputStream(System.out,262144));
    final byte[] scratch=new byte[262144];
    final IntBuffer words=ByteBuffer.wrap(scratch).order(ByteOrder.LITTLE_ENDIAN).asIntBuffer();

    Live(int seed) {

        System.setOut(System.err);
        gen=new Gen(new Gen.Shared(seed));
        mesher=new Mesher(gen);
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
    void run(boolean reference) throws IOException {
        furniture();
        Kernels.refreshBlockTables();
        materials();
        output=new Kernels.Output();
        double[] sp=reference ? Export.forest(gen) : gen.findSpawn();
        out.writeBytes("HPL8");
        out.writeFloat((float)sp[0]); out.writeFloat((float)sp[1]);
        for(boolean solid:SOLID)out.writeBoolean(solid);
        // Preserve the native controller's conservative natural terrain collision
        // until the original density-aware Mover is fully ported and qualified.
        CollisionTables.write(out,v->smooth(v)&&SOLID[v&255]?FULL:boxes(v));
        // Ray metadata is independent of the conservative movement boxes.
        // Preserve original Space.ray plant and fixture selection policy.
        out.writeBoolean(CUBIC);
        out.write(KIND);
        for(int id=0;id<256;id++){
            int k=KIND[id];
            int fallback=k==K_LEAF||id==LADDER?1:k==K_PLANT?
                (id==TALLGRASS||id==BERRY||id>=Props.WHEAT&&id<=Props.CROPS?2:3):
                id==TORCH||id==LANTERN||Props.is(id)?4:0;
            out.writeByte(fallback);
        }
        out.flush();
        Chunk[] area=new Chunk[9];
        while(true){
            int cx;
            try{cx=in.readInt();}catch(EOFException end){return;}
            int cz=in.readInt();
            // Drain the entire request before generation can request a lattice.
            edits.read(in, VOX);
            try {
                for(int k=0;k<9;k++){
                    int x=cx+k%3-1,z=cz+k/3-1;
                    area[k]=cache.computeIfAbsent(Chunk.key(x,z),key->{
                        Chunk v=new Chunk(x,z); gen.generate(v); return v;
                    });
                }
                // Apply only after all nine pristine chunks have been generated.
                // A complete request is authoritative; omitted edits must not
                // leak from a prior cached response.
                for(int k=0;k<9;k++) edits.apply(k,area[k].t(),area[k].d());
                MeshData m=mesher.mesh(area);
                resolve(m,area);
                writeChunk(area[4]);out.write(area[4].bio);out.writeBoolean(gen.townAt(cx*32+16,cz*32+16,34)!=null);
                write(m.v);write(m.i);out.writeInt(m.nWater);write(m.g);write(m.l);
                out.writeBoolean(m.deep!=null);
                if(m.deep!=null){write(m.deep.v);write(m.deep.i);}
                write(instances(area,m.light));
                out.flush();
            } finally {
                for(int k=0;k<9;k++) if(area[k]!=null) edits.restore(k,area[k].t(),area[k].d());
                edits.releaseLarge();
                Arrays.fill(area,null);
            }
        }
    }
    public static void main(String[] args) throws IOException {
        new Live(Integer.parseInt(args[0])).run(Boolean.parseBoolean(args[1]));
    }
}

