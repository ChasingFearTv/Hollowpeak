package hp;

import java.nio.file.*;
import java.util.*;

/** Actual original Java lake and level finalization as independent oracle. */
public final class RiverTraceCheck {
    private static long originalCalls,optimizedCalls;
    private static int cases,changed;
    private static void check(ArrayList<Rivers.Seg> input,List<double[]> lakes,int id){
        ArrayList<Long> ids=new ArrayList<>();for(int i=0;i<lakes.size()+1;i++)ids.add((long)id<<32|i);
        List<double[]> pts=List.of(new double[]{-12.5,16.5,0});List<Double> level=List.of(88.5);
        ArrayList<Rivers.Seg> expected=RiverTraceFinish.copy(input),actual=RiverTraceFinish.copy(input);
        Rivers.finishTraceScalar(expected,lakes,ids,pts,level,id);
        long work=RiverTraceFinish.finish(actual,lakes,ids,pts,level,id);
        RiverTraceFinish.verify(expected,actual);
        int n=input.size(),nonlake=0,existingLakes=0;
        for(int i=0;i<n;i++){
            Rivers.Seg s=input.get(i);if(s.lake)existingLakes++;else nonlake++;
            if(!Arrays.equals(RiverTileAssembly.words(s),RiverTileAssembly.words(actual.get(i))))changed++;
        }
        long baseline=2L*n*lakes.size()+(long)lakes.size()*(lakes.size()-1)+(long)(existingLakes+lakes.size())*nonlake;
        if(work>baseline)throw new AssertionError("trace candidate count exceeds scalar");
        originalCalls+=baseline;optimizedCalls+=work;cases++;
    }
    private static Rivers.Seg seg(float x,float z,float y,float h){
        Rivers.Seg s=new Rivers.Seg();s.x0=x;s.z0=z;s.x1=x+3;s.z1=z+2;s.l0=y;s.l1=h;s.w=2;s.depth=1;s.slope=.1f;return s;
    }
    private static void edges(){
        ArrayList<Rivers.Seg> a=new ArrayList<>();
        Rivers.Seg x=seg(0,0,60,59);x.up=65;x.cliff=x;a.add(x);
        Rivers.Seg y=seg(3,2,62,61);y.cliff=x;a.add(y);
        Rivers.Seg z=seg(-3,-2,54,53);z.up=54.5f;a.add(z);
        // Overlapping lakes, exactly at and just below the height gate.
        List<double[]> lakes=List.of(new double[]{3,2,12,58,0},new double[]{3,2,8,55,1},new double[]{-3,-2,10,50,2});
        check(a,lakes,7);
        // Axis/radius equality, signed zero, huge and nonfinite coordinates.
        for(float v:new float[]{Math.nextDown(12f),12f,Math.nextUp(12f),-0f,Float.MAX_VALUE,Float.NaN,Float.POSITIVE_INFINITY}){
            ArrayList<Rivers.Seg> b=new ArrayList<>();Rivers.Seg s=seg(0,0,80,79);s.x1=v;s.z1=0;b.add(s);
            b.add(seg(-4,0,79,78));check(b,List.of(new double[]{0,0,12,82,0}),9);
        }
        check(new ArrayList<>(),List.of(),0);
    }
    private static void randomProfiles(){
        Random r=new Random(450021);
        for(int c=0;c<512;c++){
            ArrayList<Rivers.Seg> a=new ArrayList<>();ArrayList<double[]> lakes=new ArrayList<>();
            int n=1+r.nextInt(640);float x=r.nextInt(3000)-1500,z=r.nextInt(3000)-1500,h=350;
            for(int i=0;i<n;i++){
                h-=r.nextFloat()*3;Rivers.Seg s=seg(x,z,h+r.nextFloat()*8,h+r.nextFloat()*3);
                if(i%11==0){s.up=h+r.nextFloat()*24;s.cliff=s;}else if(i>0&&i%7==0)s.cliff=a.get(i-1);
                s.edge=i/5;s.size=i;s.river=c;a.add(s);x+=r.nextFloat()*8-2;z+=r.nextFloat()*8-4;
                if(i%13==0)lakes.add(new double[]{s.x1,s.z1,9+r.nextFloat()*59,s.l1+r.nextFloat()*8-4,lakes.size()});
            }
            check(a,lakes,c);
        }
    }
    private static void originalProfiles() throws Exception{
        int id=0;
        for(String row:Files.readAllLines(Path.of("native/tools/river_segment_fixtures.txt"))){
            String[] w=row.split(" ");int count=Integer.parseInt(w[1]),p=2+15*Integer.parseInt(w[0]);
            ArrayList<Rivers.Seg> a=new ArrayList<>();ArrayList<double[]> lakes=new ArrayList<>();
            for(int i=0;i<count;i++){
                float[] f=new float[14];for(int j=0;j<14;j++)f[j]=Float.intBitsToFloat((int)Long.parseUnsignedLong(w[p++],16));
                int edge=(int)Long.parseUnsignedLong(w[p++],16),cliff=(int)Long.parseUnsignedLong(w[p++],16);
                Rivers.Seg s=seg(f[0],f[1],f[4],f[5]);s.x1=f[2];s.z1=f[3];s.w=f[6];s.slope=f[7];s.up=f[8];s.depth=f[9];s.size=f[10];s.dx=f[11];s.dz=f[12];s.side=f[13];s.edge=edge;s.river=id;s.cliff=cliff<0?null:cliff==i?s:a.get(cliff);a.add(s);
                if(i%17==0)lakes.add(new double[]{s.x1,s.z1,24,s.l1-1,lakes.size()});
            }
            if(p!=w.length)throw new AssertionError("profile extent");check(a,lakes,id++);
        }
        if(id!=96)throw new AssertionError("profile coverage");
    }
    public static void main(String[] args)throws Exception{
        edges();randomProfiles();originalProfiles();
        if(changed==0||optimizedCalls>=originalCalls/2)throw new AssertionError("missing lake or early-rejection coverage");
        System.out.printf("PASS %d exact lake/trace cases; %d changed segment records; %d scalar vs %d optimized hypot evaluations%n",cases,changed,originalCalls,optimizedCalls);
    }
}
