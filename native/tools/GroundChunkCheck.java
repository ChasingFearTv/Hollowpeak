package hp;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/** Calls the actual native batch with independent original-Java fixture digests.
 * Run with hp.verify=false so all outputs are written directly to the Chunk. */
public final class GroundChunkCheck {
    private static long mix(long h,long v){return (h^v)*0x100000001b3L;}
    private static long digest(Chunk ck,int[] walls,int count){
        long h=0xcbf29ce484222325L;
        for(short v:ck.T)h=mix(h,v&65535);
        for(byte v:ck.D)h=mix(h,v&255);
        for(byte[] a:new byte[][]{ck.map,ck.tint,ck.bio})for(byte v:a)h=mix(h,v&255);
        for(short v:ck.level)h=mix(h,v&65535);
        for(byte[] a:new byte[][]{ck.flowX,ck.flowZ,ck.foam})for(byte v:a)h=mix(h,v&255);
        h=mix(h,count);for(int i=0;i<count;i++)h=mix(h,walls[i]);
        return h;
    }
    public static void main(String[] args)throws Exception{
        if(Live.VERIFY)throw new AssertionError("Production FFM fixture must write the real chunk");
        Kernels kernels=new Kernels();
        int[] tops={115,146,210,315,506,175,190,130};
        int[] bios={0,4,7,8,14,15,16,17,18,25,29,30};
        List<String> lines=Files.readAllLines(Path.of("native/tools/ground_chunk_fixtures.txt"));
        if(lines.size()!=tops.length)throw new AssertionError("fixture count");
        for(String line:lines){
            String[] fields=line.trim().split("\\s+");
            int c=Integer.parseInt(fields[0]);
            int expectedCount=Integer.parseInt(fields[1]);
            long expectedDigest=Long.parseUnsignedLong(fields[2],16);
            int x0=c%2==0?c*64-256:1024+c*96,z0=384-c*160;
            int yg=tops[c],ny=Math.min(130,(yg>>2)+3),seed=c%2==0?1234567+c:-987654-c;
            Gen.Col[] cols=new Gen.Col[34*34];
            Chunk ck=new Chunk(x0>>5,z0>>5);
            Arrays.fill(ck.D,(byte)-127);Arrays.fill(ck.flowX,(byte)17);
            Arrays.fill(ck.flowZ,(byte)-19);Arrays.fill(ck.foam,(byte)83);
            int[] hold=c%2==0?new int[1024]:null,walls=new int[8192];
            List<double[]> chs=new ArrayList<>();
            if(c%3!=0)chs.add(new double[]{x0+18.25,z0+13.5,9.5,130});
            if(c%3==2)chs.add(new double[]{x0-52,z0+4,11.25,180});
            for(int ci=0;ci<1024;ci++){
                int x=ci%32,z=ci/32;
                Gen.Col o=new Gen.Col();cols[x+1+(z+1)*34]=o;
                o.h=98+(ci*7+c*11)%Math.max(1,yg-102);o.A=(ci%11)*.5;o.T=(ci%9-4)*.25;
                o.edge=(ci%17)*1.25;o.foam=(ci%7)*.2;o.mm=(ci%9)*.125;o.land=ci%5==0?.4:ci%3==0?.8:1.;o.wd=(ci%8)*.1;
                o.scar=ci%11==0?1:0;o.s=(ci%13)*.2;o.sx=(ci%5-2)*.25;o.sz=(ci%7-3)*.125;
                o.wl=ci%4==0?121.25:-1;o.fall=ci%8==0?125:0;o.r=70+ci%150;o.g=150-ci%40;o.b=91+ci%27;
                o.bio=o.surfaceBio=bios[(ci+c)%bios.length];o.fx=(ci%13-6)*.75;o.fz=(ci%15-7)*.625;
                if(hold!=null)hold[ci]=ci%4==0?122:0;
            }
            int wn=kernels.groundChunk(seed,x0,z0,yg,ny,cols,hold,chs,ck,walls);
            long actual=digest(ck,walls,wn);
            if(wn!=expectedCount||actual!=expectedDigest)
                throw new AssertionError(String.format("ground batch %d walls %d/%d digest %016x/%016x",c,wn,expectedCount,actual,expectedDigest));
            System.out.printf("PASS ground batch %d %d %016x%n",c,wn,actual);
        }
        System.out.println("8 complete production FFM chunks, including height 506, full wall buffer, and scratch reuse across seeds and heights");
    }
}
