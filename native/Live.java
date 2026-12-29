package hp;

import engine.gfx.MeshData;
import java.io.*;
import java.nio.*;
import java.util.*;
import static hp.Blocks.*;

/** Transitional generator worker. stdout is exclusively the HPL1 binary stream. */
public final class Live {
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
    void run(boolean reference) throws IOException {
        double[] sp=reference ? Export.forest(gen) : gen.findSpawn();
        out.writeBytes("HPL1");
        out.writeFloat((float)sp[0]); out.writeFloat((float)sp[1]);
        for(boolean solid:SOLID)out.writeBoolean(solid);
        out.flush();
        while(true){
            int cx;
            try{cx=in.readInt();}catch(EOFException end){return;}
            int cz=in.readInt();
            Chunk[] area=new Chunk[9];
            for(int k=0;k<9;k++){
                int x=cx+k%3-1,z=cz+k/3-1;
                Chunk c=area[k]=cache.computeIfAbsent(Chunk.key(x,z),key->{
                    Chunk v=new Chunk(x,z); gen.generate(v); return v;
                });
                for(int n=in.readInt();n>0;n--){
                    int i=in.readInt();
                    c.t()[i]=in.readShort();
                    c.d()[i]=-128;
                }
            }
            MeshData m=mesher.mesh(area);
            byte[] data=area[4].pack();
            out.writeInt(data.length);out.write(data);
            write(m.v);write(m.i);write(m.g);write(m.l);
            out.writeBoolean(m.deep!=null);
            if(m.deep!=null){write(m.deep.v);write(m.deep.i);}
            out.flush();
        }
    }
    public static void main(String[] args) throws IOException {
        new Live(Integer.parseInt(args[0])).run(Boolean.parseBoolean(args[1]));
    }
}
