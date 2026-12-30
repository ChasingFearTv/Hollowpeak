package hp;
import engine.gfx.MeshData;
import java.util.Arrays;
import static hp.Blocks.*;

/** Exercise the real Java tables and original Live postprocessing against Rust.
 * Includes dense furniture, negative chunks, halo boundaries, deep water,
 * all registered model IDs and all orientation bits. No GPU needed. */
public final class MeshOutputCheck {
    public static void main(String[] args) throws Exception {
        Live live=new Live(5);
        live.furniture(); Kernels.refreshBlockTables(); live.materials();
        Kernels.Output output=new Kernels.Output();
        Chunk[] area=new Chunk[9];
        for(int k=0;k<9;k++)area[k]=new Chunk(-7+k%3-1,13+k/3-1);
        short[] light=new short[VOX];
        for(int i=0;i<light.length;i++)light[i]=(short)(i*7919);
        int n=0;
        for(int z=0;z<32;z++)for(int x=0;x<32;x++){
            int at=Chunk.idx(x,10,z),id=Furnish.IDS[n%Furnish.IDS.length];
            area[4].t()[at]=(short)(id|((n/10)&3)<<8);
            area[4].t()[at-1]=(short)(n%3==0?Props.TABLE:STONE);
            n++;
        }
        for(int k=0;k<9;k++)for(int z=0;z<32;z++)for(int x=0;x<32;x++){
            short[] t=area[k].t(); int at=Chunk.idx(x,100,z);
            t[at-3]=(short)(1+(x+z+k)%29); t[at-2]=WATER; t[at-1]=WATER;
        }
        int[] expected=live.instancesOriginal(area,light),actual=output.instances(area,light);
        if(expected.length<1024*6||!Arrays.equals(expected,actual))throw new AssertionError("dense instances mismatch");
        // Exercise empty output after the reusable buffer has grown.
        for(int z=0;z<32;z++)for(int x=0;x<32;x++)area[4].t()[Chunk.idx(x,10,z)]=0;
        // Tables used as supports are also model instances, so compare instead of assuming empty.
        if(!Arrays.equals(live.instancesOriginal(area,light),output.instances(area,light)))throw new AssertionError("reused instance buffer mismatch");
        Arrays.fill(area[4].t(),(short)0);
        if(output.instances(area,light).length!=0)throw new AssertionError("empty instance output");
        // Include halo positions -4..35 and top-of-world water depth clamping.
        MeshData m=new MeshData(); m.v=new int[40*40*3*7]; m.l=new int[144*5];
        int i=0;
        for(int z=-4;z<36;z++)for(int x=-4;x<36;x++)for(int kind:new int[]{0,7,6}){
            int y=kind==7&&(x+z)%2==0?511:100;
            m.v[i]=y*120<<16|(x+4)*1024;
            m.v[i+1]=(z+4)*1024|kind<<16|((x+z+8)%128)<<24;
            m.v[i+3]=12345;i+=7;
        }
        for(int k=0;k<144;k++)m.l[k*5+2]=k<<24|0x123456;
        int[] v=m.v.clone(),l=m.l.clone();
        output.resolve(area,v,l,live.mapping);live.resolveOriginal(m,area);
        if(!Arrays.equals(v,m.v)||!Arrays.equals(l,m.l))throw new AssertionError("mesh output mismatch");
        System.err.println("CP29: 4800 packed vertices, 144 leaf cards and dense/reused/empty instance output matched original Java");
    }
}
