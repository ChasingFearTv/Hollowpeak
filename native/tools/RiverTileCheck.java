package hp;

import java.nio.file.*;
import java.util.*;

/** The scalar oracle is extracted from the unmodified original Rivers.java
 * by bridge.ps1; no duplicated test implementation of the join rules. */
public final class RiverTileCheck {
    private static long scalarVisits,indexedVisits;
    private static int cases,falls;
    private static Rivers.Seg seg(long edge,int river,float x,float z,float ex,float ez,float h,float size){
        Rivers.Seg s=new Rivers.Seg();s.edge=edge;s.river=river;s.x0=x;s.z0=z;s.x1=ex;s.z1=ez;
        s.l0=h;s.l1=h;s.size=size;s.w=2;s.depth=1;s.dx=1;s.side=.4f;return s;
    }
    private static long check(ArrayList<Rivers.Seg> input){
        ArrayList<Rivers.Seg> expected=new ArrayList<>(input),actual=new ArrayList<>(input);
        Rivers.finishTileScalar(expected);
        long work=RiverTileAssembly.finish(actual);
        RiverTileAssembly.verify(input,expected,actual);
        Set<Rivers.Seg> old=Collections.newSetFromMap(new IdentityHashMap<>());old.addAll(input);
        Map<Integer,Integer> counts=new HashMap<>();int total=0;
        for(Rivers.Seg s:expected){if(!old.contains(s)){falls++;continue;}if(!s.lake){counts.merge(s.river,1,Integer::sum);total++;}}
        long scalar=(long)total*counts.size()-total;
        if(work>scalar)throw new AssertionError("candidate count exceeds scalar");
        scalarVisits+=scalar;indexedVisits+=work;cases++;return work;
    }
    private static void adversarial(){
        ArrayList<Rivers.Seg> a=new ArrayList<>();
        // First tie in sorted order is in the later grid bucket. Its height is
        // distinct; selecting the other equally close segment changes the fall.
        Rivers.Seg from=seg(10,1,-24,-1,-16,-1,45,2);
        Rivers.Seg right=seg(1,2,-15,-1,-14,-1,20,1);
        Rivers.Seg left=seg(2,3,-17,-1,-18,-1,30,1);
        a.add(from);a.add(left);a.add(right);
        // Shared bed: all pieces of the winning river must survive.
        a.add(seg(44,7,40,40,42,40,15,2));a.add(seg(44,8,40,40,42,40,16,2));
        a.add(seg(44,8,42,40,43,40,16,1));
        Rivers.Seg lake=seg(55,9,-16,-1,-16,-1,10,100);lake.lake=true;a.add(lake);
        Rivers.Seg cliff=seg(56,10,100,100,101,100,20,1);cliff.cliff=cliff;a.add(cliff);
        // External cliff identity (not in this tile).
        right.cliff=seg(123,2,200,200,201,200,45,0);
        for(int i=0;i<256;i++)a.add(seg(1000+i,100+i,1000+i*32,1024,1001+i*32,1024,10,1));
        check(a);
        ArrayList<Rivers.Seg> got=new ArrayList<>(a);RiverTileAssembly.finish(got);
        if(got.stream().noneMatch(s->s.river==1&&s.edge==(10^0x77)&&s.l0==20&&s.cliff==s))throw new AssertionError("first tie or self cliff not covered");
        if(got.stream().filter(s->s.edge==44).count()!=2||got.stream().anyMatch(s->s.edge==44&&s.river!=8))throw new AssertionError("shared edge ownership");
        for(float d:new float[]{Math.nextDown(12f),12f,Math.nextUp(12f)}){
            ArrayList<Rivers.Seg> b=new ArrayList<>();b.add(seg(1,1,0,0,0,0,20,1));b.add(seg(2,2,d,0,d+1,0,10,1));
            check(b);ArrayList<Rivers.Seg> c=new ArrayList<>(b);RiverTileAssembly.finish(c);
            if(c.stream().anyMatch(s->s.edge==(1^0x77)&&s.river==1)!=(d<12))throw new AssertionError("strict distance boundary");
        }
        for(float x:new float[]{Float.NaN,Float.POSITIVE_INFINITY,Float.MAX_VALUE,-Float.MAX_VALUE,0f,-0f}){
            ArrayList<Rivers.Seg> b=new ArrayList<>(a);b.add(seg(9000,900,x,0,x,0,10,1));check(b);
        }
        check(new ArrayList<>());
    }
    private static void randomTiles(){
        Random r=new Random(450017);
        for(int c=0;c<512;c++){
            ArrayList<Rivers.Seg> a=new ArrayList<>();int n=c<16?c:128+r.nextInt(1024);
            int nr=2+r.nextInt(64);float origin=c%4==0?-16777216:c%4==1?16777216:-128;
            for(int i=0;i<n;i++){
                float x=origin+r.nextInt(256)+r.nextFloat(),z=-128+r.nextInt(256)+r.nextFloat();
                Rivers.Seg s=seg(r.nextInt(n/2+1)-n/4,r.nextInt(nr)-nr/2,x,z,x+r.nextInt(12)-6,z+r.nextInt(12)-6,r.nextInt(160),r.nextInt(40));
                s.l1-=r.nextInt(4);s.lake=i%29==0;s.side=r.nextFloat();s.w=r.nextFloat()*12;
                if(i%31==0)s.cliff=s;else if(i%37==0&&!a.isEmpty())s.cliff=a.get(a.size()-1);
                a.add(s);
            }
            Collections.shuffle(a,r);check(a);
        }
    }
    private static void originalProfiles() throws Exception {
        List<String> rows=Files.readAllLines(Path.of("native/tools/river_segment_fixtures.txt"));
        ArrayList<Rivers.Seg> combined=new ArrayList<>();int river=0;
        for(String row:rows){
            String[] w=row.split(" ");int n=Integer.parseInt(w[0]),count=Integer.parseInt(w[1]),p=2+n*15;
            ArrayList<Rivers.Seg> a=new ArrayList<>();
            for(int k=0;k<count;k++){
                float[] f=new float[14];for(int j=0;j<f.length;j++)f[j]=Float.intBitsToFloat((int)Long.parseUnsignedLong(w[p++],16));
                int edge=(int)Long.parseUnsignedLong(w[p++],16),cliff=(int)Long.parseUnsignedLong(w[p++],16);
                Rivers.Seg s=seg(((long)river<<32)|edge,river,f[0],f[1],f[2],f[3],f[4],f[10]);
                s.l1=f[5];s.w=f[6];s.slope=f[7];s.up=f[8];s.depth=f[9];s.dx=f[11];s.dz=f[12];s.side=f[13];
                s.cliff=cliff<0?null:cliff==k?s:a.get(cliff);a.add(s);
            }
            if(p!=w.length)throw new AssertionError("profile record extent");
            check(a);combined.addAll(a);river++;
        }
        check(combined);
        if(river!=96)throw new AssertionError("original profile coverage");
    }
    public static void main(String[] args) throws Exception {
        adversarial();randomTiles();originalProfiles();
        if(falls==0||indexedVisits>=scalarVisits/2)throw new AssertionError("missing fall or index coverage");
        System.out.printf("PASS %d exact ordered river tile cases; %d appended falls; %d scalar vs %d indexed distance evaluations%n",cases,falls,scalarVisits,indexedVisits);
    }
}
