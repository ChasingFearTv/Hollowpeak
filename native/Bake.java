package hp;

import static hp.Blocks.*;
import java.io.*;
import java.nio.file.*;
import java.util.*;

/** Offline only. Keep reflection here so Java stays an unmodified reference. */
public final class Bake {
    public static void main(String[] args) throws Exception {
        var textures=new Textures();
        var paint=Textures.class.getDeclaredMethod("one",int.class);
        var pixels=Textures.class.getDeclaredField("px");
        var mips=Textures.class.getDeclaredMethod("mips",byte[].class,int.class,boolean.class);
        paint.setAccessible(true);
        pixels.setAccessible(true);
        mips.setAccessible(true);
        var layers=List.of(X_NONE,X_TURF_TOP,X_TURF_SIDE,X_DIRT,X_STONE,X_SAND,X_SNOW,
            X_BARK_OAK,X_BARK_BIRCH,X_BARK_PINE,X_LOGTOP,X_P_OAK,X_LEAFB,X_NEEDLEB,X_BLOSSOMB,X_MOSS);
        Path file=Path.of("native/target/materials.hp1");
        Files.createDirectories(file.getParent());
        Path tmp=Files.createTempFile(file.getParent(),"materials",".tmp");
        try(var out=new DataOutputStream(new BufferedOutputStream(Files.newOutputStream(tmp)))) {
            out.writeBytes("HPM1");
            for(int id=0;id<256;id++) for(int face=0;face<3;face++){
                int l=KIND[id]==K_LEAF ? (id==L_PINE?X_NEEDLEB:id==L_CHERRY?X_BLOSSOMB:X_LEAFB)
                    : FACE[id]==null?X_NONE:FACE[id][face];
                out.writeByte(Math.max(0,layers.indexOf(l)));
            }
            for(int layer:layers){
                paint.invoke(textures,layer);
                byte[] data=((byte[][])pixels.get(textures))[layer];
                Patina.apply(layer,data,512);
                Surfaces.face(layer,data);
                Finish.block(layer,data,512);
                for(byte[] mip:(byte[][])mips.invoke(null,data,10,Art.holes(layer))) out.write(mip);
            }
        }
        Files.move(tmp,file,StandardCopyOption.REPLACE_EXISTING);
        System.out.println("Baked "+layers.size()+" materials");
    }
}
