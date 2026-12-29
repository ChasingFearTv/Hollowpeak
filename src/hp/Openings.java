package hp;

import engine.anim.*;
import engine.gfx.Bodies;
import java.util.*;
import static hp.Blocks.*;

/** Hinges are visual transitions. The world voxel or the open inventory owns the actual state. */
final class Openings {
    private record Motion(double start,double from,double to) {
        double at(double now) {
            double t=Math.clamp((now-start)/.32,0,1);
            return from+(to-from)*t*t*(3-2*t);
        }
    }
    private final Map<Long,Motion> swings=new HashMap<>();
    private Long lid;
    void clear() { swings.clear(); lid=null; }
    void change(Game g,int x,int y,int z,boolean open) {
        long key=Game.key(x,y,z);
        Motion before=swings.get(key);
        swings.put(key,new Motion(g.clock,before==null?(open?0:1):before.at(g.clock),open?1:0));
    }
    void container(Game g,int x,int y,int z) {
        close(g); lid=Game.key(x,y,z); change(g,x,y,z,true);
    }
    void close(Game g) {
        if (lid==null) return;
        Motion m=swings.get(lid);
        swings.put(lid,new Motion(g.clock,m==null?1:m.at(g.clock),0));
        lid=null;
    }
    void tick(Game g) {
        if(g.menu.screen!=Menu.CHEST) close(g);
        if(!swings.isEmpty()) swings.values().removeIf(m->g.clock-m.start>1);
    }
    double value(Game g,int x,int y,int z,boolean open) {
        long k=Game.key(x,y,z);
        Motion m=swings.get(k);
        return m!=null?m.at(g.clock):open || lid!=null && lid==k?1:0;
    }
    static boolean secondary(int id) {
        return Home.is(id) && (Home.OF[id].name().equals("Raven Bureau") || Home.OF[id].name().equals("Saint Reliquary"));
    }
    static boolean storage(int v) {
        int id=v&255;
        if (Den.is(id)) return Den.of(v)==Den.CHEST || Den.of(v)==Den.PANTRY || Den.of(v)==Den.BEADS;
        return secondary(id) || Home.as(id)==CHEST || id==Props.CRATE || id==Props.BARREL || id==Props.GOODS ||
            id==Props.COFFIN || id==Props.SACKS;
    }

    static boolean window(int v) { int s=v>>8&127; return (v&255)==GLASS && (s==0 || s==S_PANEL_X || s==S_PANEL_Z || s>=122); }
    static int facing(int s,int fallback) {
        return switch(s) { case S_PANEL_X,122 -> 3; case S_PANEL_Z,123 -> 1; default -> s>=124?s-124:fallback; };
    }
    static void window(Game g, Space.Ray r) {
        int s=r.v>>8&127;
        boolean open=s<122;
        int side=Furniture.side(g,r.x,r.y,r.z);
        g.world.set(r.x,r.y,r.z,(r.v&PLACED)|GLASS|(switch(s){
            case S_PANEL_X -> 122; case S_PANEL_Z -> 123;
            case 122 -> S_PANEL_X; case 123 -> S_PANEL_Z;
            default -> open?124+side:0;
        }<<8),0);
        g.openings.change(g,r.x,r.y,r.z,open);
        g.sound.at(open?"door_open":"door",r.x+.5,r.y+.5,r.z+.5,.45,1.25);
    }

    // Duplicate only shared seam vertices so each triangle moves rigidly with body or lid.
    static final class Lid {
        final Bodies.Mesh mesh;
        final double y,z;
        final boolean drawer;
        final float[] bones=new float[24];
        Lid(Gear.Look l, boolean drawer) {
            this.drawer=drawer;
            int[] src=l.mesh.v, idx=l.mesh.i.clone();
            double lo=1e8,hi=-1e8,minZ=1e8,maxZ=-1e8;
            for(int i=0;i<src.length;i+=9) {
                double y0=Float.intBitsToFloat(src[i+1]),z0=Float.intBitsToFloat(src[i+2]);
                lo=Math.min(y0,lo);hi=Math.max(y0,hi);minZ=Math.min(minZ,z0);maxZ=Math.max(maxZ,z0);
            }
            y=lo+(hi-lo)*.74; z=minZ;
            int[] data=Arrays.copyOf(src,src.length*2), copy=new int[src.length/9];
            int count=src.length/9;
            for(int k=0;k<idx.length;k+=3) {
                double cy=0,cz=0;
                for(int j=0;j<3;j++) {
                    cy+=Float.intBitsToFloat(src[idx[k+j]*9+1])/3;
                    cz+=Float.intBitsToFloat(src[idx[k+j]*9+2])/3;
                }
                if(drawer ? cz<maxZ-(maxZ-minZ)*.22 || cy<lo+.12*(hi-lo) || cy>hi-.10*(hi-lo) : cy<y) continue;
                for(int j=0;j<3;j++) {
                    int i=idx[k+j];
                    if(copy[i]==0) {
                        copy[i]=count++;
                        System.arraycopy(src,9*i,data,copy[i]*9,9);
                        data[copy[i]*9+5]=1;
                    }
                    idx[k+j]=copy[i];
                }
            }
            mesh=new Bodies.Mesh(Arrays.copyOf(data,count*9),idx,2);
        }
        void draw(Game g,double x,double y0,double z0,double[] q,double k,double t) {
            Pose.put(bones,0,q,x,y0,z0,0,0,0,k,k,k);
            double[] at=Q.rot(q,0,y*k,z*k+(drawer?.20*t:0));
            double[] turn=drawer?q:Q.mul(q,Q.axis(1,0,0,-1.05*t));
            Pose.put(bones,12,turn,x+at[0],y0+at[1],z0+at[2],0,y,z,k,k,k);
            g.R.bodies.draw(mesh,bones,-1,0,0,0xffffff,0xffffff,0,0,0,-1);
        }
    }
}
