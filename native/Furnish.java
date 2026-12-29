package hp;
import static hp.Blocks.*;
import engine.anim.Models;
import engine.gfx.Bodies;
import java.nio.*;
import java.nio.file.*;
import java.io.*;
import java.util.*;

/** Share Models.fit and Furniture.prepare's scale, origin and LODs with Vulkan. */
public final class Furnish {
    static final int[] IDS={BENCH,FURNACE,CHEST,LANTERN,Props.ANVIL,Props.BARREL,Props.TABLE,Props.CHAIR,Props.CAULDRON,Props.LECTERN};
    static Object field(String name)throws Exception{
        var f=Furniture.class.getDeclaredField(name);f.setAccessible(true);return f.get(null);
    }
    static void mesh(DataOutputStream out,Bodies.Mesh m,double scale,double low)throws IOException{
        out.writeInt(m.v.length/9);out.writeInt(m.i.length);
        for(int i=0;i<m.v.length;i+=9){
            for(int j=0;j<3;j++)out.writeFloat((float)((Float.intBitsToFloat(m.v[i+j])-(j==1?low:0))*scale));
            out.writeInt(m.v[i+3]);out.writeInt(m.v[i+8]);out.writeInt(m.v[i+7]>>>24);
        }
        for(int idx:m.i)out.writeInt(idx);
    }
    public static void main(String[] args)throws Exception{
        Path target=Path.of("native/target"),dir=target.resolve("furniture-glb");
        Files.createDirectories(dir);
        for(int id:IDS){
            String name=Furniture.file(id)+".glb";
            Files.copy(Path.of("art/models",name),dir.resolve(name),StandardCopyOption.REPLACE_EXISTING);
        }
        var sheets=Models.load(dir,0);
        new Gear(null);
        var looks=(Gear.Look[])field("LOOK");
        double[] scale=(double[])field("K"),low=(double[])field("LOW");
        var tmp=Files.createTempFile(target,"furnish",".tmp");
        try(var out=new DataOutputStream(new BufferedOutputStream(Files.newOutputStream(tmp)))){
            out.writeBytes("HPO1");out.writeInt(IDS.length);out.writeInt(sheets.size()/2);
            for(int id:IDS){
                var l=looks[id];if(l==null||l.far==null)throw new IOException("No model for "+Furniture.file(id));
                out.writeInt(id);
                mesh(out,l.mesh,scale[id],low[id]);
                mesh(out,l.far,scale[id],low[id]);
            }
            byte[] b=new byte[65536];
            for(ByteBuffer sheet:sheets)while(sheet.hasRemaining()){
                int n=Math.min(b.length,sheet.remaining());sheet.get(b,0,n);out.write(b,0,n);
            }
        }
        Files.move(tmp,target.resolve("furniture.hp1"),StandardCopyOption.REPLACE_EXISTING);
    }
}
