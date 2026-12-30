package hp;
import java.lang.foreign.*;
import java.lang.invoke.MethodHandle;
import java.nio.file.Path;
import java.util.Arrays;
import static java.lang.foreign.ValueLayout.*;

final class Kernels {
    static final SymbolLookup lib=SymbolLookup.libraryLookup(Path.of("native/target/bridge/kernels.dll").toAbsolutePath(),Arena.global());
    static MethodHandle bind(String name,MemoryLayout... args){
        return Linker.nativeLinker().downcallHandle(lib.find(name).orElseThrow(),FunctionDescriptor.ofVoid(args),Linker.Option.critical(true));
    }
    static final MethodHandle columns=bind("columns",JAVA_INT,JAVA_INT,JAVA_INT,JAVA_INT,ADDRESS);
    static final MethodHandle lighting=bind("illuminate",ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS);
    static final byte[] opaque=new byte[65536+768];
    static {for(int i=0;i<65536;i++)opaque[i]=(byte)(Blocks.LOP[i]?1:0);}
    private double[] data=new double[0];
    void generate(int seed,int x,int z,int h){
        if(h<1||h>130)throw new AssertionError();
        if(data.length<4096*h)data=new double[4096*h];
        try{columns.invokeExact(seed,x,z,h,MemorySegment.ofArray(data));}
        catch(Throwable t){throw new IllegalStateException(t);}
    }
    // Fixed column layout shared with column_prep.rs. Reuse per-generator scratch.
    static final MethodHandle prepare=bind("prepare_columns",JAVA_INT,ADDRESS,ADDRESS,ADDRESS);
    private static final int COLS=34*34, STRIDE=12;
    private double[] prepared;
    private int[] waterHold;
    private final double[] maximum=new double[1];
    private static void packColumn(Gen.Col o,double[] a,int i){
        a[i]=o.h; a[i+1]=o.wl; a[i+2]=o.fall; a[i+3]=o.edge;
        a[i+4]=o.fx; a[i+5]=o.fz; a[i+6]=o.foam; a[i+7]=o.mm;
        a[i+8]=o.sx; a[i+9]=o.sz; a[i+10]=o.s; a[i+11]=o.A;
    }
    void prepareColumns(Gen.Col[] cols,boolean cubic){
        if(cols.length!=COLS)throw new AssertionError("column preparation extent");
        if(prepared==null){prepared=new double[COLS*STRIDE];waterHold=new int[32*32];}
        for(int k=0;k<COLS;k++)packColumn(cols[k],prepared,k*STRIDE);
        try{prepare.invokeExact(cubic?1:0,MemorySegment.ofArray(prepared),MemorySegment.ofArray(waterHold),MemorySegment.ofArray(maximum));}
        catch(Throwable t){throw new IllegalStateException(t);}
    }
    int[] applyColumns(Gen.Col[] cols,boolean cubic){
        for(int k=0;k<COLS;k++){
            Gen.Col o=cols[k]; int i=k*STRIDE;
            o.h=prepared[i]; o.wl=prepared[i+1]; o.fall=prepared[i+2]; o.edge=prepared[i+3];
            o.fx=prepared[i+4]; o.fz=prepared[i+5]; o.foam=prepared[i+6]; o.mm=prepared[i+7];
            o.sx=prepared[i+8]; o.sz=prepared[i+9]; o.s=prepared[i+10]; o.A=prepared[i+11];
        }
        return cubic?waterHold:null;
    }
    double maxHeight(){return maximum[0];}
    void verifyColumns(Gen.Col[] cols,int[] hold,double mh){
        double[] actual=new double[STRIDE];
        for(int k=0;k<COLS;k++){
            packColumn(cols[k],actual,0);
            for(int i=0;i<STRIDE;i++)if(Double.doubleToLongBits(actual[i])!=Double.doubleToLongBits(prepared[k*STRIDE+i]))
                throw new AssertionError("column preparation "+k+" field "+i+" Java "+actual[i]+" Rust "+prepared[k*STRIDE+i]);
        }
        if(hold!=null&&!Arrays.equals(hold,waterHold))throw new AssertionError("water containment mismatch");
        if(Double.doubleToLongBits(mh)!=Double.doubleToLongBits(maximum[0]))throw new AssertionError("max column height mismatch");
    }
    static final MethodHandle oreStage=bind("ore_stage",ADDRESS,ADDRESS,JAVA_INT,JAVA_INT,JAVA_INT);
    static final MethodHandle sealStage=bind("seal_stage",ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS);
    static final MethodHandle packStage=bind("pack_stage",ADDRESS,ADDRESS,ADDRESS,ADDRESS);
    static final int PACK_CAPACITY=1+5*Blocks.VOX;
    private double[] bankWater;
    static void ores(short[] t,int[] walls,int count,int seed,int flags){
        if(t.length!=Blocks.VOX||count<0||count>walls.length)throw new AssertionError("ore extent");
        // Valid wall indices originate in Gen.generate. Check before entering native code.
        for(int i=0;i<count;i++)if(walls[i]<0||walls[i]>=t.length)throw new AssertionError("ore wall index");
        try{oreStage.invokeExact(MemorySegment.ofArray(t),MemorySegment.ofArray(walls),count,seed,flags);}
        catch(Throwable e){throw new IllegalStateException(e);}
    }
    boolean sealBanks(short[] t,byte[] d,short[] level,Gen.Col[] cols){
        if(t.length!=Blocks.VOX||d.length!=Blocks.VOX||level.length!=1024||cols.length!=COLS||Blocks.KIND.length!=256)
            throw new AssertionError("bank extent");
        if(bankWater==null)bankWater=new double[COLS*2];
        for(int i=0;i<COLS;i++){
            Gen.Col c=cols[i];
            // If an unusual generator emits an invalid level, leave handling to the original Java path.
            if(!Double.isFinite(c.wl)||(c.wl>=Blocks.SEA&&c.fall==0&&Math.ceil(c.wl)>Blocks.H))return false;
            bankWater[i*2]=c.wl;bankWater[i*2+1]=c.fall;
        }
        try{sealStage.invokeExact(MemorySegment.ofArray(t),MemorySegment.ofArray(d),MemorySegment.ofArray(level),
            MemorySegment.ofArray(bankWater),MemorySegment.ofArray(Blocks.KIND));}
        catch(Throwable e){throw new IllegalStateException(e);}
        return true;
    }
    static int pack(short[] t,byte[] d,byte[] output,int[] length){
        if(t.length!=Blocks.VOX||d.length!=Blocks.VOX||output.length!=PACK_CAPACITY||length.length!=1)
            throw new AssertionError("pack extent");
        try{packStage.invokeExact(MemorySegment.ofArray(t),MemorySegment.ofArray(d),MemorySegment.ofArray(output),MemorySegment.ofArray(length));}
        catch(Throwable e){throw new IllegalStateException(e);}
        if(length[0]<1||length[0]>output.length)throw new AssertionError("pack length");
        return length[0];
    }
    static final MethodHandle classifyStage=bind("classify_stage",JAVA_INT,JAVA_INT,JAVA_INT,JAVA_INT,JAVA_INT,
        ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS);
    private static final int[] materialColors=new int[768];
    static {for(int i=0;i<256;i++)if(Blocks.MAT[i]!=null)System.arraycopy(Blocks.MAT[i],0,materialColors,i*3,3);}
    private final double[] materialParams=new double[20],islandLayers=new double[512*7];
    private final byte[] materialExt=new byte[514],materialD=new byte[512],materialMap=new byte[3];
    private final short[] materialT=new short[512];
    private final int[] materialWalls=new int[512],materialCount=new int[1];
    boolean classify(int seed,int x,int z,int ci,int yg,int ytop,Gen.Col o,boolean inH,double[] raw,boolean[] ext,boolean[] sky,Chunk ck,Isles.Isle[] of,double[] up,double[] deep,double wet){
        if(ci<0||ci>=1024||yg<0||ytop<yg||ytop>510||raw.length!=514||ext.length!=514||sky.length!=514)throw new AssertionError("material extent");

        double[] p=materialParams;
        p[0]=o.h;p[1]=o.A;p[2]=o.T;p[3]=o.edge;p[4]=o.foam;p[5]=o.mm;p[6]=o.land;p[7]=o.wd;p[8]=o.scar;
        p[9]=o.s;p[10]=o.sx;p[11]=o.sz;p[12]=o.wl;p[13]=o.fall;p[14]=o.r;p[15]=o.g;p[16]=o.b;p[17]=o.surfaceBio;p[18]=o.bio;p[19]=inH?1:0;
        for(int y=0;y<=ytop;y++){
            materialExt[y]=(byte)(ext[y]?1:0);
            if(sky[y]){
                materialExt[y]|=2;
                Isles.Isle island=of[y];
                int j=y*7;
                islandLayers[j]=island.bio; islandLayers[j+1]=island.seed; islandLayers[j+2]=island.kind==Isles.CRAG?1:0;
                islandLayers[j+3]=island.y; islandLayers[j+4]=island.brook&&wet<.9?1:0;
                islandLayers[j+5]=up[y];islandLayers[j+6]=deep[y];
            }
        }
        System.arraycopy(ck.T,ci*512,materialT,0,512);System.arraycopy(ck.D,ci*512,materialD,0,512);
        System.arraycopy(ck.map,ci*3,materialMap,0,3);
        try{classifyStage.invokeExact(seed,x,z,yg,ytop,MemorySegment.ofArray(p),MemorySegment.ofArray(raw),MemorySegment.ofArray(materialExt),
            MemorySegment.ofArray(materialT),MemorySegment.ofArray(materialD),MemorySegment.ofArray(materialMap),MemorySegment.ofArray(materialWalls),
            MemorySegment.ofArray(materialColors),MemorySegment.ofArray(materialCount),MemorySegment.ofArray(islandLayers));}
        catch(Throwable t){throw new IllegalStateException(t);}
        if(materialCount[0]<0||materialCount[0]>512)throw new AssertionError("material wall count");
        return true;
    }
    int applyMaterial(Chunk ck,int ci,int[] walls,int first,boolean verify,int actualEnd){
        int base=ci*512, count=Math.min(walls.length-first,materialCount[0]);
        if(verify){
            if(!Arrays.equals(ck.T,base,base+512,materialT,0,512)||!Arrays.equals(ck.D,base,base+512,materialD,0,512)||
                !Arrays.equals(ck.map,ci*3,ci*3+3,materialMap,0,3)||actualEnd!=first+count)
                throw new AssertionError("material stage mismatch at column "+ci);
            for(int i=0;i<count;i++)if(walls[first+i]!=base+materialWalls[i])throw new AssertionError("material wall order mismatch");
        }else{
            System.arraycopy(materialT,0,ck.T,base,512);System.arraycopy(materialD,0,ck.D,base,512);System.arraycopy(materialMap,0,ck.map,ci*3,3);
            for(int i=0;i<count;i++)walls[first+i]=base+materialWalls[i];
        }
        return first+count;
    }
    static final MethodHandle density=bind("density",JAVA_INT,JAVA_INT,JAVA_INT,JAVA_INT,JAVA_INT,JAVA_INT,
        ADDRESS,ADDRESS,JAVA_INT,ADDRESS,ADDRESS,ADDRESS);
    private final double[] params=new double[9];
    private final byte[] outside=new byte[512];
    private final double[] reference=new double[512];
    private double[] holes=new double[3];
    void density(int seed,int x,int z,int ci,int h,int last,double height,double amp,double inv,double rough,
                 boolean open,boolean tight,double heart,double halls,int hold,java.util.List<double[]> chs,double[] raw,boolean[] ext){
        if(ci<0||ci>=1024||h<1||h>130||data.length<4096*h||last<0||last>=512||(last>>2)+1>=h||raw.length<=last||ext.length<=last)throw new AssertionError();
        if(ci==0){
            int size=Math.multiplyExact(chs.size(),3);
            if(holes.length<size)holes=new double[size];
            for(int i=0;i<chs.size();i++)System.arraycopy(chs.get(i),0,holes,i*3,3);
        }
        params[0]=height; params[1]=amp; params[2]=inv; params[3]=rough; params[4]=open?1:0;
        params[5]=tight?1:0; params[6]=heart; params[7]=halls; params[8]=hold;
        if(Live.VERIFY)System.arraycopy(raw,0,reference,0,last+1);
        try{density.invokeExact(seed,x,z,ci,h,last+1,MemorySegment.ofArray(data),MemorySegment.ofArray(params),
             chs.size(),MemorySegment.ofArray(holes),MemorySegment.ofArray(raw),MemorySegment.ofArray(outside));}
        catch(Throwable t){throw new IllegalStateException(t);}
        for(int y=0;y<=last;y++){
            if(Live.VERIFY&&(Double.doubleToLongBits(raw[y])!=Double.doubleToLongBits(reference[y])||ext[y]!=(outside[y]!=0)))
                throw new AssertionError("density "+x+","+y+","+z+" "+raw[y]+" vs "+reference[y]);
            ext[y]=outside[y]!=0;
        }
    }
    void copy(int c,int h,double[][] fields){
        for(int q=0;q<4;q++){
            int base=(4*c+q)*h;
            if(Live.VERIFY && !Arrays.equals(fields[q],0,h,data,base,base+h))
                throw new AssertionError("column "+c+" field "+q);
            System.arraycopy(data,base,fields[q],0,h);
        }
    }
    static {
        System.arraycopy(Blocks.ATT,0,opaque,65536,256);
        System.arraycopy(Blocks.EMW,0,opaque,65536+256,256);
        System.arraycopy(Blocks.EMC,0,opaque,65536+512,256);
    }
    static void light(short[] r,byte[] sky,byte[] warm,byte[] cool,int[] top,int[] low){
        if(r.length!=2097152||sky.length!=r.length||warm.length!=r.length||cool.length!=r.length||top.length!=4096||low.length!=4096)throw new AssertionError();
        try{lighting.invokeExact(MemorySegment.ofArray(r),MemorySegment.ofArray(opaque),MemorySegment.ofArray(sky),
            MemorySegment.ofArray(warm),MemorySegment.ofArray(cool),MemorySegment.ofArray(top),MemorySegment.ofArray(low));}
        catch(Throwable t){throw new IllegalStateException(t);}
    }
    // CP05: base-land arithmetic may differ in final transcendental bits across
    // platforms. Qualification compares the independent original and requires
    // exact biome IDs; normal save sessions keep the original backend for now.
    static final MethodHandle baseLand=bind("base_land",JAVA_INT,JAVA_DOUBLE,JAVA_DOUBLE,JAVA_INT,JAVA_INT,ADDRESS);
    private static final ThreadLocal<double[]> landScratch=ThreadLocal.withInitial(()->new double[14]);
    static void land(int seed,double x,double z,int style,boolean frontier,Gen.Col o,boolean verify){
        if(style<0||style>=5||!Double.isFinite(x)||!Double.isFinite(z)||Math.abs(x)>2147483648.0||Math.abs(z)>2147483648.0)throw new AssertionError("base land input");
        double[] a=landScratch.get();
        try{baseLand.invokeExact(seed,x,z,style,frontier?1:0,MemorySegment.ofArray(a));}
        catch(Throwable t){throw new IllegalStateException(t);}
        for(double v:a)if(!Double.isFinite(v))throw new AssertionError("nonfinite base land output");
        if(verify){
            double[] expected={o.h,o.mm,o.T,o.Hu,o.V,o.bio,o.wd,o.land,o.river,o.r,o.g,o.b,o.tree,o.surfaceBio};
            for(int i=0;i<a.length;i++){
                double tol=(i==5||i==13)?0:1e-9;
                if(Math.abs(expected[i]-a[i])>tol)throw new AssertionError("base land "+seed+" "+x+","+z+" field "+i+" Java "+expected[i]+" Rust "+a[i]);
            }
        }else{
            o.h=a[0];o.mm=a[1];o.T=a[2];o.Hu=a[3];o.V=a[4];o.bio=(int)a[5];o.wd=a[6];o.land=a[7];o.river=a[8];
            o.r=a[9];o.g=a[10];o.b=a[11];o.tree=a[12];o.surfaceBio=(int)a[13];
        }
    }
    static final MethodHandle meshDensity=bind("mesh_density",ADDRESS,ADDRESS,ADDRESS,ADDRESS,JAVA_INT,ADDRESS);
    static final MethodHandle meshLight=bind("mesh_light",ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS);
    static final MethodHandle meshVertices=bind("mesh_vertices",ADDRESS,ADDRESS,ADDRESS,ADDRESS,JAVA_INT,ADDRESS,ADDRESS,ADDRESS);
    private static final byte[] meshKind=new byte[65536],meshFull=new byte[65536];
    static void refreshBlockTables(){
        for(int i=0;i<65536;i++){opaque[i]=(byte)(Blocks.LOP[i]?1:0);meshFull[i]=(byte)(Blocks.FOP[i]?1:0);}
        System.arraycopy(Blocks.KV,0,meshKind,0,65536);
        System.arraycopy(Blocks.ATT,0,opaque,65536,256);
        System.arraycopy(Blocks.EMW,0,opaque,65536+256,256);
        System.arraycopy(Blocks.EMC,0,opaque,65536+512,256);
    }
    static void densityWindow(short[] r,byte[] rd,int ymax,float[] ed){
        if(r.length!=2097152||rd.length!=r.length||ed.length!=34*34*512||ymax<0||ymax>510)throw new AssertionError("mesh density extent");
        try{meshDensity.invokeExact(MemorySegment.ofArray(r),MemorySegment.ofArray(rd),MemorySegment.ofArray(meshKind),MemorySegment.ofArray(meshFull),ymax,MemorySegment.ofArray(ed));}
        catch(Throwable t){throw new IllegalStateException(t);}
    }
    static void packedLight(short[] r,byte[] sky,byte[] warm,byte[] cool,int[] top,short[] out){
        if(r.length!=2097152||sky.length!=r.length||warm.length!=r.length||cool.length!=r.length||top.length!=4096||out.length!=524288)throw new AssertionError("packed light extent");
        try{meshLight.invokeExact(MemorySegment.ofArray(r),MemorySegment.ofArray(opaque),MemorySegment.ofArray(sky),MemorySegment.ofArray(warm),MemorySegment.ofArray(cool),MemorySegment.ofArray(top),MemorySegment.ofArray(out));}
        catch(Throwable t){throw new IllegalStateException(t);}
    }
    private static final MethodHandle cubes=Linker.nativeLinker().downcallHandle(lib.find("mesh_cube").orElseThrow(),
        FunctionDescriptor.of(JAVA_INT,JAVA_INT,JAVA_INT,JAVA_INT,JAVA_INT,JAVA_DOUBLE,JAVA_INT,JAVA_INT,
            ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS),
        Linker.Option.critical(true));
    static int cube(int i,int id,int seed,int col,double em,int flags,int base,int[] layers,byte[] rules,
                    short[] r,byte[] sky,byte[] warm,byte[] cool,int[] vertices,float[] coords,
                    int[] indices,int offset,int[] grass,int patch){
        int x=i/512%64,z=i/512/64;
        if(x<16||x>=48||z<16||z>=48||i%512<1||i%512>510||r.length!=2097152||
           sky.length!=r.length||warm.length!=r.length||cool.length!=r.length||rules.length!=256||
           layers.length<3||((layers[0]|layers[1]|layers[2])&~255)!=0||
           base<0||base>vertices.length/7-24||base>coords.length/6-24||
           offset<0||offset>indices.length-36||patch<0||patch>grass.length-4)throw new AssertionError("cube buffers");
        try{return (int)cubes.invokeExact(i,id,seed,col,em,flags,base,MemorySegment.ofArray(layers),
            MemorySegment.ofArray(rules),MemorySegment.ofArray(r),MemorySegment.ofArray(meshKind),
            MemorySegment.ofArray(meshFull),MemorySegment.ofArray(opaque),MemorySegment.ofArray(sky),
            MemorySegment.ofArray(warm),MemorySegment.ofArray(cool),MemorySegment.ofArray(vertices).asSlice(base*28L),
            MemorySegment.ofArray(coords).asSlice(base*24L),MemorySegment.ofArray(indices).asSlice(offset*4L),
            MemorySegment.ofArray(grass).asSlice(patch*4L));}
        catch(Throwable t){throw new IllegalStateException(t);}
    }
    static final MethodHandle riverShape=bind("river_shape",JAVA_INT,JAVA_DOUBLE,JAVA_DOUBLE,JAVA_DOUBLE,JAVA_DOUBLE,JAVA_DOUBLE,JAVA_INT,ADDRESS,ADDRESS);
    static final class RiverTile {
        Rivers.Seg[] previous;
        float[] packed=new float[0];
        final double[] values=new double[10];
        void sample(int seed,double x,double z,Gen.Col col,Rivers.Seg[] segs){
            if(previous!=segs){
                int length=Math.multiplyExact(segs.length,19);
                if(packed.length<length)packed=new float[length];
                int i=0;
                for(Rivers.Seg s:segs){
                    packed[i++]=s.x0; packed[i++]=s.z0; packed[i++]=s.x1; packed[i++]=s.z1;
                    packed[i++]=s.l0; packed[i++]=s.l1; packed[i++]=s.w; packed[i++]=s.slope;
                    packed[i++]=s.up; packed[i++]=s.depth; packed[i++]=s.dx; packed[i++]=s.dz;
                    packed[i++]=s.side; packed[i++]=s.lake?1:0;
                    Rivers.Seg c=s.cliff;
                    packed[i++]=c==null?0:1;
                    if(c==null)i+=4;
                    else{packed[i++]=c.x0;packed[i++]=c.z0;packed[i++]=c.dx;packed[i++]=c.dz;}
                }
                previous=segs;
            }
            try{riverShape.invokeExact(seed,x,z,col.h,col.mm,col.river,segs.length,MemorySegment.ofArray(packed),MemorySegment.ofArray(values));}
            catch(Throwable t){throw new IllegalStateException(t);}
        }
        void apply(Gen.Col o){
            o.h=values[0];o.river=values[1];o.wl=values[2];o.edge=values[3];o.fall=values[4];
            o.fx=values[5];o.fz=values[6];o.foam=values[7];o.near=values[8];o.ww=values[9];
        }
        void verify(double x,double z,Gen.Col o){
            double[] expected={o.h,o.river,o.wl,o.edge,o.fall,o.fx,o.fz,o.foam,o.near,o.ww};
            for(int i=0;i<10;i++)if(!(Math.abs(expected[i]-values[i])<=1e-10))
                throw new AssertionError("Rivers.shape ("+x+","+z+") field "+i+" Java "+expected[i]+" Rust "+values[i]);
        }
    }
    static final MethodHandle growTree=bind("grow_tree",JAVA_INT,JAVA_INT,JAVA_INT,JAVA_INT,JAVA_INT,ADDRESS,ADDRESS,ADDRESS);
    static final ThreadLocal<Canopy> canopy=ThreadLocal.withInitial(Canopy::new);
    static final MethodHandle plants=bind("plant_stage",JAVA_INT,JAVA_INT,JAVA_INT,JAVA_INT,JAVA_INT,ADDRESS,ADDRESS,ADDRESS);
    private final double[] vegetation=new double[1024*10];
    void plants(int seed,int x,int z,int top,boolean chasm,short[] blocks,Gen.Col[] cols){
        if(blocks.length!=524288||cols.length!=COLS||top<0||top>=512||Blocks.KIND.length!=256)
            throw new AssertionError("Gen.plants extent");
        int i=0;
        for(int dz=1;dz<=32;dz++)for(int dx=1;dx<=32;dx++){
            Gen.Col c=cols[dx+dz*34];
            vegetation[i++]=c.h;vegetation[i++]=c.A;vegetation[i++]=c.T;vegetation[i++]=c.edge;
            vegetation[i++]=c.land;vegetation[i++]=c.bio;vegetation[i++]=c.wl;
            vegetation[i++]=c.fx;vegetation[i++]=c.fz;vegetation[i++]=c.surfaceBio;
        }
        try{plants.invokeExact(seed,x,z,top,chasm?1:0,MemorySegment.ofArray(blocks),MemorySegment.ofArray(Blocks.KIND),MemorySegment.ofArray(vegetation));}
        catch(Throwable t){throw new IllegalStateException(t);}
    }
    static final MethodHandle groveCall=bind("grove",JAVA_INT,JAVA_INT,ADDRESS,ADDRESS,ADDRESS,ADDRESS,JAVA_INT);
    private final int[] groveRecords=new int[64*5];
    private int groveCount;
    void pushTree(int x,int z,short[] blocks,byte[] density,Gen.Tree t){
        int kind=Canopy.kind(t);
        if(kind<0)throw new AssertionError("Unknown tree "+t.t);
        int k=groveCount*5;
        groveRecords[k]=t.x;groveRecords[k+1]=t.y;groveRecords[k+2]=t.z;
        groveRecords[k+3]=kind;groveRecords[k+4]=t.seed;
        if(++groveCount==64)flushTrees(x,z,blocks,density);
    }
    void flushTrees(int x,int z,short[] blocks,byte[] density){
        if(groveCount==0)return;
        if(blocks.length!=524288||density.length!=524288||Blocks.KIND.length!=256||groveCount<0||groveCount>64)
            throw new AssertionError("grove extent");
        try{groveCall.invokeExact(x,z,MemorySegment.ofArray(blocks),MemorySegment.ofArray(density),
            MemorySegment.ofArray(Blocks.KIND),MemorySegment.ofArray(groveRecords),groveCount);}
        catch(Throwable failure){throw new IllegalStateException(failure);}
        groveCount=0;
    }
    static final class Canopy{
        final int[] output=new int[4096*4],count=new int[1];
        final double[] density=new double[4096];
        boolean dense;
        static int kind(Gen.Tree t){
            return switch(t.t){
                case "oak"->0; case "autumn"->1; case "joak"->2; case "birch"->3;
                case "pine"->4; case "cherry"->5; case "acacia"->6; case "jungle"->7;
                case "palm"->8; case "cactus"->9; case "willow"->10; case "giant"->11;
                case "bush_oak"->12; case "bush_autumn"->13; case "bush_cherry"->14;
                case "bush_acacia"->15; case "bush_jungle"->16; case "bush_willow"->17;
                case "rock"->18;case "mossrock"->19;case "redrock"->20;case "shroom"->21;
                default->-1;
            };
        }
        int draw(Gen.Tree t){
            int kind=kind(t);
            if(kind<0)return -1;
            dense=kind>=18;
            try{growTree.invokeExact(kind,t.seed,t.x,t.y+1,t.z,MemorySegment.ofArray(output),MemorySegment.ofArray(count),MemorySegment.ofArray(density));}
            catch(Throwable failure){throw new IllegalStateException(failure);}
            return count[0];
        }
    }
    static final MethodHandle islandColumn=bind("island_column",JAVA_INT,JAVA_DOUBLE,JAVA_DOUBLE,
        JAVA_INT,JAVA_INT,JAVA_INT,ADDRESS,ADDRESS,ADDRESS);
    final IslandScratch island=new IslandScratch();
    static final class IslandScratch{
        Isles.Isle previous;
        double[] fields,lobes;
        final double[] out=new double[2+3*512];
        void prepare(Isles.Isle s){
            fields=new double[]{s.x,s.z,s.y,s.R,s.reach,s.seed,s.tx,s.tz,s.peakH,s.px,s.pz,s.kind==Isles.SPLIT?1:0,
                s.ca,s.sa,s.brook?1:0,s.lx,s.lz,s.dx,s.dz,s.sx,s.sz,s.w,s.sr,s.level};
            lobes=new double[Math.max(1,Math.multiplyExact(7,s.lobes.length))];
            int j=0;
            for(Isles.Lobe l:s.lobes){
                lobes[j++]=l.x;lobes[j++]=l.z;lobes[j++]=l.r;lobes[j++]=l.deep;
                lobes[j++]=l.top;lobes[j++]=l.pow;lobes[j++]=l.loose?1:0;
            }
            previous=s;
        }
        int evaluate(int seed,Isles islands,Isles.Isle s,double x,double z,int lo,int hi){
            if(previous!=s)prepare(s);
            out[3]=islands.topAt;out[4]=islands.deepAt;
            int len=Math.max(0,hi-lo+1);
            if(len>512||fields.length!=24||s.lobes.length>lobes.length/7)throw new AssertionError("island extent");
            try{islandColumn.invokeExact(seed,x,z,lo,len,s.lobes.length,MemorySegment.ofArray(fields),MemorySegment.ofArray(lobes),MemorySegment.ofArray(out));}
            catch(Throwable t){throw new IllegalStateException(t);}
            return (int)out[0];
        }
        void check(int seed,Isles islands,Isles.Isle s,double x,double z,int lo,int hi){
            int n=evaluate(seed,islands,s,x,z,lo,hi);
            if(n!=islands.column(s,x,z,true))throw new AssertionError("island column");
            if(n==0)return;
            if(!(Math.abs(out[1]-islands.wet)<1e-9))throw new AssertionError("island water");
            for(int y=lo;y<=hi;y++){
                int i=2+3*(y-lo);
                double d=islands.at(s,x,y+.5,z,true);
                if(!(Math.abs(d-out[i])<1e-9)||(d>0)!=(out[i]>0)||
                    d>0&&(!(Math.abs(islands.topAt-out[i+1])<1e-9)||!(Math.abs(islands.deepAt-out[i+2])<1e-9)))
                    throw new AssertionError("island sample "+x+","+y+","+z+" "+d+" vs "+out[i]);
            }
        }
    }
    static final class GroundScratch {
        static final int CAPACITY=65536;
        final int[] ids=new int[CAPACITY], count=new int[1];
        final double[] vertices=new double[CAPACITY*6];
        static final MethodHandle emit=bind("mesh_ground",JAVA_INT,
            ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,
            ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS);
        final byte[] colors=new byte[9*3072];
        final float[] materials=new float[256*8];
        final int[] sizes=new int[2];
        GroundScratch(){
            for(int i=0;i<256;i++){
                if(Blocks.KV[i]!=Blocks.K_SMOOTH)continue;
                for(int j=0;j<3;j++)materials[i*8+j]=Blocks.MAT[i][j];
                System.arraycopy(Blocks.SURF[i],0,materials,i*8+3,4);
                materials[i*8+7]=Blocks.GLOW[i];
            }
        }
        void ground(short[] r,byte[] sky,byte[] warm,byte[] cool,byte[][] tints,float[] ed,int[] vi,
                    int[] v,float[] vf,int[] indices,int[] grass){
            int n=count[0];
            if(n<0||n>CAPACITY||r.length!=2097152||sky.length!=r.length||warm.length!=r.length||
               cool.length!=r.length||ed.length!=34*34*512||vi.length!=33*33*512||
               v.length<n*7||vf.length<n*6||indices.length<n*18||grass.length<n*4)throw new AssertionError("ground buffers");
            for(int i=0;i<9;i++)System.arraycopy(tints[i],0,colors,i*3072,3072);
            try{emit.invokeExact(n,MemorySegment.ofArray(r),MemorySegment.ofArray(meshKind),MemorySegment.ofArray(meshFull),
                MemorySegment.ofArray(opaque),MemorySegment.ofArray(sky),MemorySegment.ofArray(warm),MemorySegment.ofArray(cool),
                MemorySegment.ofArray(colors),MemorySegment.ofArray(materials),MemorySegment.ofArray(ed),
                MemorySegment.ofArray(ids),MemorySegment.ofArray(vertices),MemorySegment.ofArray(vi),
                MemorySegment.ofArray(v),MemorySegment.ofArray(vf),MemorySegment.ofArray(indices),
                MemorySegment.ofArray(grass),MemorySegment.ofArray(sizes));}
            catch(Throwable t){throw new IllegalStateException(t);}
        }
        int verified;
        int prepare(short[] r,byte[] rd,float[] ed,int ymax){
            if(r.length!=2097152||rd.length!=r.length||ed.length!=34*34*512||ymax<0||ymax>510)throw new AssertionError("mesh vertex extent");
            try{meshVertices.invokeExact(MemorySegment.ofArray(r),MemorySegment.ofArray(rd),MemorySegment.ofArray(meshKind),MemorySegment.ofArray(ed),ymax,MemorySegment.ofArray(ids),MemorySegment.ofArray(vertices),MemorySegment.ofArray(count));}
            catch(Throwable t){throw new IllegalStateException(t);}
            if(count[0]<-1||count[0]>CAPACITY)throw new AssertionError("mesh vertex count");
            verified=0;
            return count[0];
        }
        void verify(int id,double px,double py,double pz,double nx,double ny,double nz){
            if(count[0]<0)return; // Dense meshes use the full original loop.
            if(verified>=count[0]||ids[verified]!=id)throw new AssertionError("surface vertex order at "+id);
            double[] expect={px,py,pz,nx,ny,nz};
            for(int i=0;i<6;i++)if(Double.doubleToLongBits(vertices[verified*6+i])!=Double.doubleToLongBits(expect[i]))throw new AssertionError("surface vertex "+id+" field "+i+" Java "+expect[i]+" Rust "+vertices[verified*6+i]);
            verified++;
        }
        void finishVerify(){if(count[0]>=0&&verified!=count[0])throw new AssertionError("surface vertex count mismatch");}
    }

    // CP29: final mesh and instance output. The independent Java reference
    // remains in Live, and verification compares every output word.
    static final class Output {
        private static final MethodHandle resolve=bind("resolve_output",
            ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,
            ADDRESS,JAVA_INT,ADDRESS,JAVA_INT,ADDRESS,ADDRESS,ADDRESS);
        private static final MethodHandle instances=bind("instance_output",
            ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,
            ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,JAVA_INT,JAVA_INT,ADDRESS,JAVA_INT,ADDRESS);
        private final byte[] ground=new byte[256],flags=new byte[65536];
        private final float[] tops=new float[256];
        private final int[] turns=new int[4],status=new int[1];
        private int[] buffer=new int[64*6];
        Output(){
            for(int id=0;id<256;id++){ground[id]=(byte)Grounds.of(id);tops[id]=(float)Props.top(id);}
            for(int k=0;k<4;k++)turns[k]=Props.turns(k);
            for(int word=0;word<65536;word++){
                int id=word&255;
                if(!Furniture.OWN[id] || id==Blocks.GLASS&&!Openings.window(word) || id==Blocks.DOOR&&(word>>8&8)!=0)continue;
                flags[word]=(byte)(1|(Props.is(id)?2:0)|(Blocks.KIND[id]==Blocks.K_FIX?4:0)|(id==Props.TABLE?8:0)|(id==Blocks.LANTERN?16:0));
            }
        }
        private static MemorySegment[] area(Chunk[] chunks){
            if(chunks.length!=9)throw new AssertionError("output area extent");
            MemorySegment[] a=new MemorySegment[9];
            for(int k=0;k<9;k++){
                short[] cells=chunks[k].t();
                if(cells.length!=Blocks.VOX)throw new AssertionError("output chunk extent");
                a[k]=MemorySegment.ofArray(cells);
            }
            return a;
        }
        void resolve(Chunk[] chunks,int[] v,int[] l,byte[] mapping){
            if(v.length%7!=0||l.length%5!=0||mapping.length!=144)throw new AssertionError("output mesh extent");
            if(v.length==0&&l.length==0)return;
            MemorySegment[] a=area(chunks);
            try{resolve.invokeExact(a[0],a[1],a[2],a[3],a[4],a[5],a[6],a[7],a[8],
                MemorySegment.ofArray(v),v.length,MemorySegment.ofArray(l),l.length,MemorySegment.ofArray(mapping),MemorySegment.ofArray(ground),MemorySegment.ofArray(status));}
            catch(Throwable t){throw new IllegalStateException(t);}
            if(status[0]!=1)throw new AssertionError("invalid mesh output material or coordinate");
        }
        private int fill(MemorySegment[] a,short[] light,int x,int z){
            try{instances.invokeExact(a[0],a[1],a[2],a[3],a[4],a[5],a[6],a[7],a[8],
                MemorySegment.ofArray(light),MemorySegment.ofArray(flags),MemorySegment.ofArray(meshFull),MemorySegment.ofArray(tops),MemorySegment.ofArray(turns),
                x,z,MemorySegment.ofArray(buffer),buffer.length,MemorySegment.ofArray(status));}
            catch(Throwable t){throw new IllegalStateException(t);}
            if(status[0]<0||status[0]>Blocks.VOX)throw new AssertionError("instance count");
            return status[0]*6;
        }
        int[] instances(Chunk[] chunks,short[] light){
            if(light.length!=Blocks.VOX)throw new AssertionError("instance light extent");
            MemorySegment[] a=area(chunks);
            int x=chunks[4].cx*32,z=chunks[4].cz*32;
            int n=fill(a,light,x,z);
            if(n>buffer.length){buffer=new int[n];if(fill(a,light,x,z)!=n)throw new AssertionError("instance count changed");}
            return Arrays.copyOf(buffer,n);
        }
    }
    // CP32: native detail generation. Exact used extents, never the unused
    // backing-array tails. All output storage remains owned by the mesher.
    static MethodHandle bindInt(String name,MemoryLayout... args){
        return Linker.nativeLinker().downcallHandle(lib.find(name).orElseThrow(),FunctionDescriptor.of(JAVA_INT,args),Linker.Option.critical(true));
    }
    static final MethodHandle grassDetail=bindInt("mesh_grass",JAVA_INT,JAVA_INT,JAVA_INT,ADDRESS,ADDRESS,JAVA_INT,ADDRESS,JAVA_INT,ADDRESS,JAVA_INT);
    static final MethodHandle leafOrder=bindInt("mesh_shuffle_leaves",JAVA_INT,JAVA_INT,ADDRESS,JAVA_INT);
    static final MethodHandle waterDetail=bindInt("mesh_water_tile",JAVA_INT,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS);
    static int grass(int cx,int cz,boolean cubic,int[] packed,int used,float[] coords,int[] patches,int count,int[] out,int offset){
        if(used<0||used>packed.length||used%7!=0||coords.length<used/7*6||count<0||count>patches.length||count%4!=0||offset<0||offset>out.length||packed==out||patches==out)
            throw new AssertionError("grass input extent");
        int cap=Math.multiplyExact(count,14);
        if(cap>out.length-offset)throw new AssertionError("grass output extent");
        if(count==0)return 0;
        int n;
        try{n=(int)grassDetail.invokeExact(cx,cz,cubic?1:0,MemorySegment.ofArray(packed),MemorySegment.ofArray(coords),used/7,MemorySegment.ofArray(patches),count,MemorySegment.ofArray(out).asSlice(offset*4L),cap);}
        catch(Throwable t){throw new IllegalStateException(t);}
        if(n<0||n>cap||n%4!=0)throw new AssertionError("native grass count");
        return n;
    }
    static void shuffleLeaves(int cx,int cz,int[] words,int count){
        if(count<0||count>words.length||count%5!=0)throw new AssertionError("leaf extent");
        if(count==0)return;
        try{if((int)leafOrder.invokeExact(cx,cz,MemorySegment.ofArray(words),count)!=1)throw new AssertionError("native leaf order");}
        catch(Throwable t){throw new IllegalStateException(t);}
    }
    static void waterTile(int k,Chunk c,float[] lv,float[] fx,float[] fz,float[] foam){
        short[] blocks=c.t();
        if(k<0||k>=9||blocks.length!=524288||c.level.length!=1024||c.flowX.length!=1024||c.flowZ.length!=1024||c.foam.length!=1024||lv.length!=4096||fx.length!=4096||fz.length!=4096||foam.length!=4096||lv==fx||lv==fz||lv==foam||fx==fz||fx==foam||fz==foam)
            throw new AssertionError("water tile extent");
        try{if((int)waterDetail.invokeExact(k,MemorySegment.ofArray(blocks),MemorySegment.ofArray(c.level),MemorySegment.ofArray(c.flowX),MemorySegment.ofArray(c.flowZ),MemorySegment.ofArray(c.foam),MemorySegment.ofArray(lv),MemorySegment.ofArray(fx),MemorySegment.ofArray(fz),MemorySegment.ofArray(foam))!=1)throw new AssertionError("native water tile");}
        catch(Throwable t){throw new IllegalStateException(t);}
    }
    static final MethodHandle waterSurfaces=bindInt("mesh_water_surfaces",JAVA_INT,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS);
    static void waterSurfaces(boolean cubic,short[] r,byte[] rd,int[] top,float[] lv,float[] fx,float[] fz,float[] foam,double[] surfaces,byte[] fluid){
        if(r.length!=2097152||rd.length!=r.length||top.length!=4096||lv.length!=4096||fx.length!=4096||fz.length!=4096||foam.length!=4096||surfaces.length!=16384||fluid.length!=512||rd==fluid)
            throw new AssertionError("water surface extent");
        try{if((int)waterSurfaces.invokeExact(cubic?1:0,MemorySegment.ofArray(r),MemorySegment.ofArray(rd),MemorySegment.ofArray(meshKind),MemorySegment.ofArray(top),MemorySegment.ofArray(lv),MemorySegment.ofArray(fx),MemorySegment.ofArray(fz),MemorySegment.ofArray(foam),MemorySegment.ofArray(surfaces),MemorySegment.ofArray(fluid))!=1)throw new AssertionError("native water surfaces");}
        catch(Throwable t){throw new IllegalStateException(t);}
    }

    // CP35: all remaps and final arrays remain caller-owned; no native pointer
    // is retained between the planning and emission calls.
    static final class MeshFinish {
        private static final int MAX_WORDS=16*1024*1024, RETAIN_MAP_WORDS=2*262144;
        private static final MethodHandle plan=bindInt("mesh_finish_plan",JAVA_INT,ADDRESS,JAVA_INT,ADDRESS,JAVA_INT,ADDRESS,JAVA_INT,ADDRESS,JAVA_INT,ADDRESS,ADDRESS);
        private static final MethodHandle emit=bindInt("mesh_finish_emit",JAVA_INT,ADDRESS,JAVA_INT,ADDRESS,JAVA_INT,ADDRESS,JAVA_INT,ADDRESS,JAVA_INT,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS,ADDRESS);
        private int[] retained=new int[0];
        private final int[] counts=new int[4];
        private static void bounds(engine.gfx.MeshWriter.Buf b,int stride){
            if(b.n<0||b.n>b.a.length||b.n>2*MAX_WORDS||b.n%stride!=0)throw new AssertionError("mesh finish source extent");
        }
        private static void heights(engine.gfx.MeshData m){
            int lo=0xffff,hi=0;
            for(int i=0;i<m.v.length;i+=7){int y=m.v[i]>>>16;lo=Math.min(lo,y);hi=Math.max(hi,y);}
            m.y0=lo/120f;m.y1=hi/120f;
        }
        engine.gfx.MeshData finish(boolean shallow,engine.gfx.MeshWriter.Buf v,engine.gfx.MeshWriter.Buf s,engine.gfx.MeshWriter.Buf c,engine.gfx.MeshWriter.Buf w,engine.gfx.MeshWriter.Buf g,engine.gfx.MeshWriter.Buf l){
            bounds(v,7);bounds(s,3);bounds(c,3);bounds(w,3);bounds(g,4);bounds(l,5);
            if(g.n>MAX_WORDS||l.n>MAX_WORDS)throw new AssertionError("mesh instance wire extent");
            int needed=2*(v.n/7);
            int[] maps;
            if(needed<=RETAIN_MAP_WORDS){
                if(retained.length<needed)retained=new int[needed];
                maps=retained;
            }else maps=new int[needed]; // do not retain a pathological mesh
            try{
                if((int)plan.invokeExact(shallow?1:0,MemorySegment.ofArray(v.a),v.n,MemorySegment.ofArray(s.a),s.n,MemorySegment.ofArray(c.a),c.n,MemorySegment.ofArray(w.a),w.n,MemorySegment.ofArray(maps),MemorySegment.ofArray(counts))!=1)throw new AssertionError("native mesh finish plan");
                long dayWords=7L*counts[0],deepWords=7L*counts[2],dayIndices=(long)counts[1]+c.n+w.n;
                if(counts[0]<0||counts[1]<0||counts[2]<0||counts[3]<0||dayWords>MAX_WORDS||deepWords>MAX_WORDS||dayIndices>MAX_WORDS||counts[3]>MAX_WORDS||counts[1]>s.n||counts[3]>s.n||counts[1]+counts[3]>s.n)throw new AssertionError("native mesh finish counts");
                int[] dv=new int[(int)dayWords],di=new int[(int)dayIndices],ev=new int[(int)deepWords],ei=new int[counts[3]];
                if((int)emit.invokeExact(shallow?1:0,MemorySegment.ofArray(v.a),v.n,MemorySegment.ofArray(s.a),s.n,MemorySegment.ofArray(c.a),c.n,MemorySegment.ofArray(w.a),w.n,MemorySegment.ofArray(maps),MemorySegment.ofArray(counts),MemorySegment.ofArray(dv),MemorySegment.ofArray(di),MemorySegment.ofArray(ev),MemorySegment.ofArray(ei))!=1)throw new AssertionError("native mesh finish emit");
                engine.gfx.MeshData m=new engine.gfx.MeshData();m.v=dv;m.i=di;m.nv=counts[0];m.nSolid=counts[1];m.nCut=c.n;m.nWater=w.n;
                m.g=g.out();m.l=l.out();m.ng=g.n/4;m.nl=l.n/5;
                if(ev.length!=0){
                    engine.gfx.MeshData d=new engine.gfx.MeshData();d.dark=true;d.v=ev;d.i=ei;d.nv=counts[2];d.nSolid=counts[3];d.g=d.l=new int[0];heights(d);d.y1+=1;m.deep=d;
                }
                heights(m);for(int i=0;i<l.n;i+=5)m.y1=Math.max(m.y1,(l.a[i]>>>16)/120f+1.5f);m.y0=Math.min(m.y0,m.y1);m.y1+=1;
                return m;
            }catch(Throwable t){throw new IllegalStateException(t);}
        }
        static void verify(engine.gfx.MeshData a,engine.gfx.MeshData b){
            if(a==null||b==null){if(a!=b)throw new AssertionError("mesh deep presence mismatch");return;}
            if(!Arrays.equals(a.v,b.v)||!Arrays.equals(a.i,b.i)||!Arrays.equals(a.g,b.g)||!Arrays.equals(a.l,b.l)||a.nv!=b.nv||a.nSolid!=b.nSolid||a.nCut!=b.nCut||a.nWater!=b.nWater||a.ng!=b.ng||a.nl!=b.nl||a.dark!=b.dark||Float.floatToRawIntBits(a.y0)!=Float.floatToRawIntBits(b.y0)||Float.floatToRawIntBits(a.y1)!=Float.floatToRawIntBits(b.y1))throw new AssertionError("native mesh finish mismatch");
            verify(a.deep,b.deep);
        }
    }
}
