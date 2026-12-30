package hp;

import java.util.*;
import static hp.Blocks.SEA;

/** Ordered drainage path discovery and smoothing, independent of Gen and FFM.
 * The terrain provider must return deterministic values for a given cell. */
final class RiverPath {
    interface Terrain {
        double px(int i,int j);
        double pz(int i,int j);
        double height(int i,int j);
        Rivers.Edge next(int i,int j);
        double hash(int i,int j,int salt);
    }
    record Result(ArrayList<double[]> pts,ArrayList<double[]> lakes,ArrayList<Long> ids,
                  ArrayList<Double> level,double[] len,double run) {}

    // Per-generator scratch; never retained by a published trace. The original
    // priority flood bounds a normal edge to at most 420 visited cells.
    private double[] xs=new double[0],zs=new double[0],dist=new double[0];
    private void reserve(int n){
        if(xs.length>=n)return;
        xs=new double[n];zs=new double[n];dist=new double[n];
    }

    Result build(Terrain terrain,int i,int j){
        ArrayList<double[]> pts=new ArrayList<>(),lakes=new ArrayList<>();
        ArrayList<Long> ids=new ArrayList<>();ArrayList<Double> level=new ArrayList<>();
        int ci=i,cj=j;double sx=terrain.px(i,j),sz=terrain.pz(i,j),run=0;
        pts.add(new double[]{sx,sz,0});boolean done=false;
        while(!done){
            double h=terrain.height(ci,cj),lv=h-1.15;int n=ids.size();ids.add(Chunk.key(ci,cj));
            if(h<SEA+1.3){level.add(Rivers.SEALEVEL);break;}
            level.add(Math.max(Rivers.SEALEVEL,lv));Rivers.Edge e=terrain.next(ci,cj);
            if(e.flooded>14||e.end)lakes.add(new double[]{terrain.px(ci,cj),terrain.pz(ci,cj),Math.min(68,9+Math.sqrt(e.flooded+1)*Rivers.STEP*.36),Math.max(Rivers.SEALEVEL,lv),n});
            if(e.end)break;
            double[] p=pts.get(pts.size()-1);double len=0,x0=p[0],z0=p[1];int m=e.cells.length/2;
            reserve(m);
            for(int q=0;q<m;q++){
                int a=e.cells[q*2],b=e.cells[q*2+1];double x1=terrain.px(a,b),z1=terrain.pz(a,b);
                xs[q]=x1;zs[q]=z1;dist[q]=Math.hypot(x1-x0,z1-z0);len+=dist[q];x0=x1;z0=z1;
            }
            double s=0;x0=p[0];z0=p[1];
            for(int q=0;q<m;q++){
                int a=e.cells[q*2],b=e.cells[q*2+1];double x1=xs[q],z1=zs[q],l=dist[q],bend=(terrain.hash(a,b,805)-.5)*.42;
                pts.add(new double[]{(x0+x1)/2-(z1-z0)*bend,(z0+z1)/2+(x1-x0)*bend,n+(s+l*.5)/len});
                s+=l;pts.add(new double[]{x1,z1,n+s/len});x0=x1;z0=z1;
            }
            run+=len;ci=(int)(e.to>>32);cj=(int)e.to;
            double endX=terrain.px(ci,cj),endZ=terrain.pz(ci,cj);
            if(Math.hypot(endX-sx,endZ-sz)>Rivers.REACH-200){
                double l2=Math.max(Rivers.SEALEVEL,terrain.height(ci,cj)-1.15);
                lakes.add(new double[]{endX,endZ,34,l2,n+1});ids.add(e.to);level.add(l2);done=true;
            }
        }
        if(pts.size()<5||run<110)return null;
        // Stream the first Chaikin pass into the second, preserving each
        // intermediate double operation. No first-pass point arrays/list.
        pts=smoothTwice(pts);
        double[] len=new double[level.size()];
        for(int k=0;k+1<pts.size();k++){
            double[] a=pts.get(k),b=pts.get(k+1);
            len[Math.min(len.length-1,(int)((a[2]+b[2])/2))]+=Math.hypot(b[0]-a[0],b[1]-a[1]);
        }
        return new Result(pts,lakes,ids,level,len,run);
    }
    private static ArrayList<double[]> smoothTwice(ArrayList<double[]> pts){
        int intermediate=Math.multiplyExact(pts.size(),2);
        ArrayList<double[]> out=new ArrayList<>(Math.multiplyExact(intermediate,2));
        double[] first=pts.get(0),last=pts.get(pts.size()-1);
        out.add(first);
        double x=first[0],z=first[1],t=first[2];
        for(int k=1;k<intermediate;k++){
            double nx,nz,nt;
            if(k==intermediate-1){nx=last[0];nz=last[1];nt=last[2];}
            else{
                int i=(k-1)/2;double[] a=pts.get(i),b=pts.get(i+1);
                double wa=(k&1)==1?.75:.25,wb=(k&1)==1?.25:.75;
                nx=a[0]*wa+b[0]*wb;nz=a[1]*wa+b[1]*wb;nt=a[2]*wa+b[2]*wb;
            }
            out.add(new double[]{x*.75+nx*.25,z*.75+nz*.25,t*.75+nt*.25});
            out.add(new double[]{x*.25+nx*.75,z*.25+nz*.75,t*.25+nt*.75});
            x=nx;z=nz;t=nt;
        }
        out.add(last);return out;
    }

    static void verify(Result expected,Result actual){
        if(expected==null||actual==null){if(expected!=actual)throw new AssertionError("river path acceptance");return;}
        if(!expected.ids().equals(actual.ids())||expected.level().size()!=actual.level().size())throw new AssertionError("river path nodes");
        equal(expected.run(),actual.run());
        for(int i=0;i<expected.level().size();i++)equal(expected.level().get(i),actual.level().get(i));
        equal(expected.len(),actual.len());equal(expected.pts(),actual.pts());equal(expected.lakes(),actual.lakes());
    }
    private static void equal(double a,double b){if(Double.doubleToRawLongBits(a)!=Double.doubleToRawLongBits(b))throw new AssertionError("river path word: "+a+" != "+b);}
    private static void equal(double[] a,double[] b){if(a.length!=b.length)throw new AssertionError("river path width");for(int i=0;i<a.length;i++)equal(a[i],b[i]);}
    private static void equal(List<double[]> a,List<double[]> b){if(a.size()!=b.size())throw new AssertionError("river path count");for(int i=0;i<a.size();i++)equal(a.get(i),b.get(i));}
}
