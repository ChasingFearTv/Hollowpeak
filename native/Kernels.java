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
}
