package hp;

import java.io.*;
import java.nio.file.*;
import static hp.Blocks.*;

/** Offline snapshot of measure.sh's default forest. Never opens a player save. */
public final class Export {
    static double[] forest(Gen gen) {
        var sp = gen.findSpawn();
        var k = new Gen.Col();
        for (int r=0; r<80; r++) {
            int n = Math.max(1, r*6);
            next: for (int i=0; i<n; i++) {
                double a = i*6.283/n;
                double x = sp[0]+Math.sin(a)*r*45, z = sp[1]+Math.cos(a)*r*45;
                for (int m=0; m<5; m++) {
                    gen.column(x+(m==1?35:m==2?-35:0), z+(m==3?35:m==4?-35:0), k);
                    if (k.bio!=1 || k.h<=SEA+1) continue next;
                }
                return new double[]{x,z};
            }
        }
        throw new IllegalStateException("No forest");
    }

    public static void main(String[] args) throws IOException {
        var gen = new Gen(new Gen.Shared(5));
        var p = forest(gen);
        int radius=3, x0=Math.floorDiv((int)Math.floor(p[0]),CS)-radius,
            z0=Math.floorDiv((int)Math.floor(p[1]),CS)-radius;
        Path file=Path.of("native/target/forest.hp1");
        Files.createDirectories(file.getParent());
        Path tmp=Files.createTempFile(file.getParent(),"forest",".tmp");
        try (var out=new DataOutputStream(new BufferedOutputStream(Files.newOutputStream(tmp)))) {
            out.writeBytes("HPF1");
            out.writeInt(CS); out.writeInt(H); out.writeInt(radius*2+1);
            out.writeFloat((float)(p[0]-x0*CS)); out.writeFloat((float)(p[1]-z0*CS));
            for (int i=0; i<256; i++) {
                int[] c=MAT[i];
                if (c==null) c=new int[]{145,125,95};
                out.writeByte(c[0]); out.writeByte(c[1]); out.writeByte(c[2]);
                out.writeByte((SOLID[i]?1:0) | (KIND[i]==K_LEAF?2:0) | (KIND[i]==K_FLUID?4:0));
            }
            for (int z=0; z<=radius*2; z++) for (int x=0; x<=radius*2; x++) {
                var chunk=new Chunk(x0+x,z0+z);
                gen.generate(chunk);
                out.write(chunk.pack());
            }
        }
        Files.move(tmp,file,StandardCopyOption.REPLACE_EXISTING);
        System.out.printf("Forest %.3f %.3f, %d bytes%n",p[0],p[1],Files.size(file));
    }
}
