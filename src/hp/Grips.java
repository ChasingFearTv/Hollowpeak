package hp;

import engine.anim.Sculpt;
import engine.gfx.Bodies;
import engine.gfx.Pictures;
import static java.lang.Math.*;

/** Fit in metres, once per model, before either mesh leaves for the GPU. */
final class Grips {
    static final double TARGET = .0145;
    // The palm occupies about 80 mm. These are the ends of the continuous shaft,
    // not the ends of the fist. Fade into the fittings beyond them.
    private record Shaft(double seat, double back, double front, double blend, double rearBlend) {
        Shaft(double seat, double back, double front, double blend) {
            this(seat,back,front,blend,blend);
        }
    }
    private static Shaft shaft(String key) {
        return switch (key) {
            case "pickaxe" -> new Shaft(.025, .10, .46, .10);
            case "axe" -> new Shaft(.025, .10, .36, .15);
            case "battleaxe" -> new Shaft(0, .29, .64, .115);
            case "greathammer" -> new Shaft(0, .26, .39, .135);
            case "shovel" -> new Shaft(0, .20, .34, .095);
            case "sword" -> new Shaft(-.042, .059, .061, .037);
            case "greatsword" -> new Shaft(-.060, .20, .083, .056);
            case "twindaggers" -> new Shaft(.018, .05, .054, .037);
            case "rapier" -> new Shaft(.005, .049, .045, .026);
            case "mace" -> new Shaft(.024, .09, .475, .105);
            case "spear" -> new Shaft(0, .55, 1.02, .155);
            case "halberd" -> new Shaft(0, .62, .72, .135);
            case "scythe" -> new Shaft(-.135, .44, .68, .25);
            case "staff" -> new Shaft(-.20, .38, .36, .135);
            // The grip of a firearm is behind the trigger. Leave the receiver alone.
            case "pistol" -> new Shaft(-.021, .025, .006, .042);
            case "rifle" -> new Shaft(-.052, .018, .010, .064, .155);
            case "scattergun" -> new Shaft(-.036, .018, .010, .066, .155);
            default -> null;
        };
    }

    // Some tools share an attack style but have very different working ends.
    static double support(Items.Tool t) {
        return switch(t.type) {
            case SHOVEL -> .235;
            case STAFF, SCYTHE -> .24;
            case GREATSWORD, HAMMER -> -.16;
            case GREATAXE -> -.205;
            case HALBERD -> .375;
            default -> t.weapon.kind.grip;
        };
    }

    record Section(double x, double y, double rx, double ry) {
        double radius() { return (rx+ry)*.5; }
    }

    // Intersect edges rather than sampling vertices. Long, low-poly shafts may
    // have no vertices in the hand at all. Ignore the basket of the rapier.
    static Section section(Bodies.Mesh mesh, double plane, double limit) {
        double x0=9, x1=-9, y0=9, y1=-9;
        int[] v=mesh.v, tri=mesh.i;
        for (int i=0; i<tri.length; i+=3) for (int e=0; e<3; e++) {
            int a=tri[i+e]*Bodies.VERT, b=tri[i+(e+1)%3]*Bodies.VERT;
            double p=Float.intBitsToFloat(v[a+2])-plane, q=Float.intBitsToFloat(v[b+2])-plane;
            if ((p>0)==(q>0)) continue;
            double t=p/(p-q);
            double x=Float.intBitsToFloat(v[a])*(1-t)+Float.intBitsToFloat(v[b])*t;
            double y=Float.intBitsToFloat(v[a+1])*(1-t)+Float.intBitsToFloat(v[b+1])*t;
            if (x*x+y*y>limit*limit) continue;
            x0=min(x0,x); x1=max(x1,x); y0=min(y0,y); y1=max(y1,y);
        }
        return x1<x0 ? null : new Section((x1+x0)/2,(y1+y0)/2,(x1-x0)/2,(y1-y0)/2);
    }

    static void fit(Gear.Look l, Items.Type type) {
        String key=l.own ? Pictures.key(l.modelName) : "";
        Shaft s=shaft(key);
        if (s==null) {
            // New shapes default to a long, even taper, with no name-based opt-out.
            double span=switch(type) {
                case SWORD, RAPIER, DAGGERS -> .05;
                case STAFF, SCYTHE, SPEAR, HALBERD -> .31;
                case HAMMER, GREATAXE -> .26;
                case GREATSWORD -> .165;
                default -> type.gun() ? .018 : .115;
            };
            s=new Shaft(0,span,span,type.gun()?.045:span+.035);
        }
        boolean basket=key.equals("rapier");
        Section grip=section(l.mesh,s.seat,basket?.037:.13);
        if (grip==null || grip.radius()<.001) return;
        double scale=min(1,TARGET/grip.radius());
        reshape(l.mesh,s,grip,scale,basket);
        if (l.far!=null && l.far!=l.mesh) reshape(l.far,s,grip,scale,basket);
        // Long edges may bridge a transition. Pose the fingers from the final cut.
        Section finished=section(l.mesh,0,basket?.032:.13);
        l.radius=finished==null ? grip.radius()*scale : finished.radius();
        bounds(l);
        if(type.gun()) {
            double end=l.cz+l.dz*.5, lo=9, hi=-9;
            int[] v=l.mesh.v;
            for(int i=0;i<v.length;i+=Bodies.VERT) if(Float.intBitsToFloat(v[i+2])>end-.018) {
                double y=Float.intBitsToFloat(v[i+1]); lo=min(lo,y); hi=max(hi,y);
            }
            l.muzzleZ=end; l.muzzleY=(lo+hi)/2;
        }
    }

    private static double smooth(double t) {
        t=clamp(t,0,1);
        return t*t*(3-2*t);
    }

    private static void reshape(Bodies.Mesh mesh, Shaft s, Section grip, double scale, boolean basket) {
        int[] v=mesh.v;
        for(int i=0;i<v.length;i+=Bodies.VERT) {
            double x=Float.intBitsToFloat(v[i])-grip.x, y=Float.intBitsToFloat(v[i+1])-grip.y;
            double z=Float.intBitsToFloat(v[i+2])-s.seat;
            double blend=z<0 ? s.rearBlend : s.blend;
            double t=clamp(max(z-s.front,-z-s.back)/blend,0,1);
            double fade=smooth(t);
            double slope=(1-scale)*6*t*(1-t)*signum(z)/blend;
            if (basket) {
                double guard=smooth((hypot(x,y)-.032)/.017);
                if(guard>fade) { fade=guard; slope=0; }
            }
            double k=scale+(1-scale)*fade;
            if(k<1) v[i+3]=Sculpt.taperNormal(v[i+3],x,y,k,slope);
            v[i]=Float.floatToIntBits((float)(x*k));
            v[i+1]=Float.floatToIntBits((float)(y*k));
            v[i+2]=Float.floatToIntBits((float)z);
        }
    }

    private static void bounds(Gear.Look l) {
        int[] v=l.mesh.v;
        float[] b={9,9,9,-9,-9,-9};
        for(int i=0;i<v.length;i+=Bodies.VERT) for(int j=0;j<3;j++) {
            float c=Float.intBitsToFloat(v[i+j]);
            b[j]=min(b[j],c); b[j+3]=max(b[j+3],c);
        }
        l.cx=(b[0]+b[3])/2; l.cy=(b[1]+b[4])/2; l.cz=(b[2]+b[5])/2;
        l.dx=b[3]-b[0]; l.dy=b[4]-b[1]; l.dz=b[5]-b[2];
        l.size=(float)max(l.dx,max(l.dy,l.dz));
    }
}
