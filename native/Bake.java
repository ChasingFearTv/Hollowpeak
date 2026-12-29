package hp;

import static hp.Blocks.*;
import java.io.*;
import java.nio.file.*;
import java.util.*;

/** Offline only. Keep reflection here so Java stays an unmodified reference. */
public final class Bake {
    static byte[] ground(int l) throws Exception{
        var constructor=Grounds.class.getDeclaredConstructor(int.class);
        var paint=Grounds.class.getDeclaredMethod("paint",int.class);
        constructor.setAccessible(true);
        paint.setAccessible(true);
        var t=constructor.newInstance(l);
        paint.invoke(t,l);
        byte[] pixels=new byte[512*512*4];
        for(int c=0;c<4;c++){
            var f=Grounds.class.getDeclaredField("rgbh".substring(c,c+1));
            f.setAccessible(true);
            float[] data=(float[])f.get(t);
            for(int j=0;j<data.length;j++){
                float v=data[j]*(c==3?1f:.5f);
                pixels[j*4+c]=(byte)Math.max(0,Math.min(255,(int)(v*255+.5f)));
            }
        }
        return pixels;
    }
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
        int[][] means=new int[LAYERS][3];
        for(int l=0;l<LAYERS;l++)for(int c=0;c<3;c++)means[l][c]=layers[l][9][c]&255;
        Art.load(means);
        // Keep the original 512px layers and authored 1024px overrides at native resolution.
        byte[][][] logical=Arrays.copyOf(layers,144);
        for(int l=0;l<Art.layers;l++)if(Art.px[l]!=null)
            logical[l]=(byte[][])mips.invoke(null,Art.px[l],11,Art.holes(l));
        for(int l=0;l<Grounds.COUNT;l++){
            byte[] image=Art.land[l];
            logical[128+l]=(byte[][])mips.invoke(null,image==null?ground(l):image,image==null?10:11,false);
        }
        var low=new ArrayList<byte[][]>();var high=new ArrayList<byte[][]>();
        byte[] mapping=new byte[144];
        for(int l=0;l<logical.length;l++){
            var chain=logical[l];
            if(chain==null)continue;
            var bank=chain.length==10?low:high;
            int slot=0;
            while(slot<bank.size()&&!Arrays.deepEquals(bank.get(slot),chain))slot++;
            if(slot==bank.size())bank.add(chain);
            if(slot>=128)throw new IOException("Material bank full");
            mapping[l]=(byte)(slot+(bank==high?128:0));
        }
        if(high.isEmpty())throw new IOException("Missing art/blocks overrides");
        Path file=Path.of("native/target/materials.hp3");
        Files.createDirectories(file.getParent());
        Path tmp=Files.createTempFile(file.getParent(),"materials",".tmp");
        try(var out=new DataOutputStream(new BufferedOutputStream(Files.newOutputStream(tmp)))) {
            out.writeBytes("HPM3");
            out.writeInt(low.size());out.writeInt(high.size());
            out.write(mapping);
            for(int[] face:FACE) for(int j=0;j<4;j++)out.writeInt(face==null?0:face[j]);
            for(boolean turn:Mesher.TURNS)out.writeBoolean(turn);
            for(var bank:List.of(low,high))for(var layer:bank)for(var mip:layer)out.write(mip);
        }
        Files.move(tmp,file,StandardCopyOption.REPLACE_EXISTING);
        System.out.println("Baked "+low.size()+" base and "+high.size()+" high resolution layers");
    }
}
