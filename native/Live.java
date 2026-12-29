package hp;

import engine.gfx.MeshData;
import java.io.*;
import java.nio.*;
import java.util.*;
import static hp.Blocks.*;

/** Transitional generator worker. stdout is exclusively the HPL3 binary stream. */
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
    void resolve(MeshData m,Chunk[] area){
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
            m.v[j+1]=(word&0xffffff)|(mapping[layer]<<24);
        }
        for(int j=2;j<m.l.length;j+=5)m.l[j]=(m.l[j]&0xffffff)|(mapping[m.l[j]>>>24]<<24);
        if(m.deep!=null)resolve(m.deep,area);
    }
    void furniture() throws IOException {
        try {
            var any=Furniture.class.getDeclaredField("any");
            any.setAccessible(true);
            any.setBoolean(null,true);
        } catch(ReflectiveOperationException e){throw new IOException(e);}
        for(int id:Furnish.IDS){Furniture.OWN[id]=true;Blocks.open(id);}
    }
    int[] instances(Chunk[] area,short[] light){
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
    void run(boolean reference) throws IOException {
        furniture();
        materials();
        double[] sp=reference ? Export.forest(gen) : gen.findSpawn();
        out.writeBytes("HPL3");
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
            resolve(m,area);
            byte[] data=area[4].pack();
            out.writeInt(data.length);out.write(data);
            write(m.v);write(m.i);write(m.g);write(m.l);
            out.writeBoolean(m.deep!=null);
            if(m.deep!=null){write(m.deep.v);write(m.deep.i);}
            write(instances(area,m.light));
            out.flush();
        }
    }
    public static void main(String[] args) throws IOException {
        new Live(Integer.parseInt(args[0])).run(Boolean.parseBoolean(args[1]));
    }
}
