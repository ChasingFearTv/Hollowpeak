package hp;

import java.util.*;

/** Immutable ordered segment-list index. The trace must be finished before
 * publication; its Seg objects are read-only by convention after that point.
 * Groups of consecutive segments retain exact source order and tie behavior. */
final class RiverIndex extends AbstractList<Rivers.Seg> implements RandomAccess {
    private static final int GROUP=32;
    private final Rivers.Seg[] segments;
    private final double[] bounds;
    private final double[] whole={Double.POSITIVE_INFINITY,Double.POSITIVE_INFINITY,Double.NEGATIVE_INFINITY,Double.NEGATIVE_INFINITY};
    RiverIndex(List<Rivers.Seg> source){
        segments=source.toArray(new Rivers.Seg[0]);bounds=new double[4*((segments.length+GROUP-1)/GROUP)];
        for(int i=0;i<bounds.length;i+=4){bounds[i]=bounds[i+1]=Double.POSITIVE_INFINITY;bounds[i+2]=bounds[i+3]=Double.NEGATIVE_INFINITY;}
        for(int i=0;i<segments.length;i++){
            Rivers.Seg s=segments[i];double r=s.w;
            double x0=Math.min(s.x0,s.x1)-r,z0=Math.min(s.z0,s.z1)-r,x1=Math.max(s.x0,s.x1)+r,z1=Math.max(s.z0,s.z1)+r;
            if(!Double.isFinite(x0)||!Double.isFinite(z0)||!Double.isFinite(x1)||!Double.isFinite(z1)||r<0){x0=z0=Double.NEGATIVE_INFINITY;x1=z1=Double.POSITIVE_INFINITY;}
            int p=4*(i/GROUP);expand(bounds,p,x0,z0,x1,z1);expand(whole,0,x0,z0,x1,z1);
        }
    }
    private static void expand(double[] b,int p,double x0,double z0,double x1,double z1){b[p]=Math.min(b[p],x0);b[p+1]=Math.min(b[p+1],z0);b[p+2]=Math.max(b[p+2],x1);b[p+3]=Math.max(b[p+3],z1);}
    private static boolean outside(double[] b,int p,double x0,double z0,double x1,double z1){return b[p+2]<x0||b[p]>x1||b[p+3]<z0||b[p+1]>z1;}
    @Override public Rivers.Seg get(int i){return segments[i];}
    @Override public int size(){return segments.length;}
    static boolean intersects(Rivers.Seg s,double x0,double z0,double x1,double z1){double r=s.w;return !(Math.max(s.x0,s.x1)+r<x0||Math.min(s.x0,s.x1)-r>x1||Math.max(s.z0,s.z1)+r<z0||Math.min(s.z0,s.z1)-r>z1);}
    static int append(List<Rivers.Seg> source,List<Rivers.Seg> out,double x0,double z0,double x1,double z1){
        if(source instanceof RiverIndex index)return index.append(out,x0,z0,x1,z1);
        for(Rivers.Seg s:source)if(intersects(s,x0,z0,x1,z1))out.add(s);
        return source.size();
    }
    private int append(List<Rivers.Seg> out,double x0,double z0,double x1,double z1){
        if(segments.length==0||outside(whole,0,x0,z0,x1,z1))return 0;
        int visits=0;
        for(int p=0;p<bounds.length;p+=4){
            if(outside(bounds,p,x0,z0,x1,z1))continue;
            int start=(p/4)*GROUP,end=Math.min(start+GROUP,segments.length);visits+=end-start;
            for(int i=start;i<end;i++)if(intersects(segments[i],x0,z0,x1,z1))out.add(segments[i]);
        }
        return visits;
    }
}
