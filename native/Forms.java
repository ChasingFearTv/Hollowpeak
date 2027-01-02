package hp;
import java.io.*;
import java.nio.file.*;
import java.nio.charset.StandardCharsets;

// Compile the discrete cases of Shapes.form. No per-click Java calls.
public class Forms {
    public static void main(String[] args)throws Exception{
        try(var out=new DataOutputStream(new BufferedOutputStream(Files.newOutputStream(Path.of("native/target/forms.hp1"))))){
            out.writeBytes("HPB1");
            byte[] names=String.join("\n",Shapes.NAMES).getBytes(StandardCharsets.UTF_8);
            out.writeInt(names.length);out.write(names);
            for(int id=0;id<256;id++){
                out.writeBoolean(Build.building(id));
                for(int d=0;d<4;d++)out.writeShort(Build.voxel(id,0,d,false));
            }
            for(int k=0;k<Shapes.NAMES.length;k++)for(int sector=0;sector<8;sector++){
                double yaw=(sector+.5)*Math.PI/4;
                int dir=Math.abs(Math.sin(yaw))>Math.abs(Math.cos(yaw))?(Math.sin(yaw)>0?0:1):Math.cos(yaw)>0?3:2;
                for(int face=0;face<6;face++)for(int bits=0;bits<16;bits++){
                    double[] n=new double[3];n[face/2]=face%2==0?1:-1;
                    double x=(bits&4)!=0?.4:.2,z=.6-x;
                    double[] p={.5+((bits&1)!=0?x:-x),.5,.5+((bits&2)!=0?z:-z)};
                    out.writeByte(Shapes.form(k,dir,yaw,(bits&8)!=0,p,n));
                }
            }
        }
    }
}
