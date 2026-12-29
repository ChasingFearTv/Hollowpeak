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
        byte[][][] layers=new byte[LAYERS][][];
        java.util.stream.IntStream.range(0,LAYERS).parallel().forEach(layer->{
            try {
                paint.invoke(textures,layer);
                byte[] data=((byte[][])pixels.get(textures))[layer];
                if(data==null) data=new byte[512*512*4];
                else {
                    Patina.apply(layer,data,512);
                    Surfaces.face(layer,data);
                    Finish.block(layer,data,512);
                }
                layers[layer]=(byte[][])mips.invoke(null,data,10,Art.holes(layer));
            } catch(ReflectiveOperationException e){throw new IllegalStateException(e);}
        });
        Path file=Path.of("native/target/materials.hp2");
        Files.createDirectories(file.getParent());
        Path tmp=Files.createTempFile(file.getParent(),"materials",".tmp");
        try(var out=new DataOutputStream(new BufferedOutputStream(Files.newOutputStream(tmp)))) {
            out.writeBytes("HPM2");
            for(var layer:layers) for(var mip:layer) out.write(mip);
        }
        Files.move(tmp,file,StandardCopyOption.REPLACE_EXISTING);
        System.out.println("Baked "+layers.length+" materials");
    }
}
