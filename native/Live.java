package hp;

import engine.gfx.MeshData;
import java.io.*;
import java.nio.*;
import java.util.*;
import static hp.Blocks.*;

/** Transitional generator worker. stdout is exclusively the HPL2 binary stream. */
public final class Live {
    static final boolean VERIFY=Boolean.getBoolean("hp.verify");
    private static Live worker;
    static void lattice(int x,int z,int ny,double[][] fields){
        try {
            var out=worker.out;
            out.writeInt(-1);out.writeInt(x);out.writeInt(z);out.writeInt(ny);out.flush();
            int stride=fields[0].length/81;
            for(int c=0;c<81;c++) for(int y=0;y<ny;y++) for(var field:fields){
                double value=worker.in.readDouble();
                int i=c*stride+y;
                if(VERIFY && Double.doubleToLongBits(field[i])!=Double.doubleToLongBits(value))
                    throw new AssertionError("Lattice mismatch at "+x+","+z+" sample "+i+" "+field[i]+" vs "+value);
                field[i]=value;
            }
        }catch(IOException e){throw new UncheckedIOException(e);}
    }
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
        worker=this;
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
        out.writeBytes("HPL2");
        out.writeFloat((float)sp[0]); out.writeFloat((float)sp[1]);
        for(boolean solid:SOLID)out.writeBoolean(solid);
        out.flush();
        while(true){
            int cx;
            try{cx=in.readInt();}catch(EOFException end){return;}
            int cz=in.readInt();
            // Drain the entire request before generation can request a lattice.
            int[][] edits=new int[9][];
            for(int k=0;k<9;k++){
                edits[k]=new int[in.readInt()*2];
                for(int j=0;j<edits[k].length;j+=2){
                    edits[k][j]=in.readInt();edits[k][j+1]=in.readShort();
                }
            }
            Chunk[] area=new Chunk[9];
            for(int k=0;k<9;k++){
                int x=cx+k%3-1,z=cz+k/3-1;
                Chunk c=area[k]=cache.computeIfAbsent(Chunk.key(x,z),key->{
                    Chunk v=new Chunk(x,z); gen.generate(v); return v;
                });
                for(int j=0;j<edits[k].length;j+=2){
                    int i=edits[k][j];
                    c.t()[i]=(short)edits[k][j+1];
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
