package hp;
import static hp.Blocks.*;
import java.util.Random;

/** Seeded roadside landmarks. Work on natural soil before authored sites are stamped. */
final class Frontier {
    static Town.Site next(Gen g,double x,double z) {
        int i=(int)Math.floor(x/g.spacing()), j=(int)Math.floor(z/g.spacing());
        double best=Double.MAX_VALUE; Town.Site end=null;
        for(int dx=-2;dx<=2;dx++) for(int dz=-2;dz<=2;dz++) {
            Town.Site site=g.site(i+dx,j+dz);
            if(site==null) continue;
            double d=Math.hypot(site.x-x,site.z-z);
            if(d>100 && d<best) {best=d; end=site;}
        }
        return end;
    }
    static void dress(Gen g,Chunk c,int X,int Z,Gen.Col[] cols) {
        int step=g.spacing(),a=Math.floorDiv(X,step),b=Math.floorDiv(Z,step);
        for(int i=a-1;i<=a+1;i++) for(int j=b-1;j<=b+1;j++) {
            Town.Site from=g.site(i,j);
            if(from==null) continue;
            for(int d=0;d<3;d++) {
                Town.Site to=d==2?null:g.site(i+(d==0?1:0),j+(d==1?1:0));
                if(d<2 && to==null) continue;
                double angle=from.seed*.013;
                int x=to==null?from.x+(int)(Math.sin(angle)*245):to.x;
                int z=to==null?from.z+(int)(Math.cos(angle)*245):to.z;
                trail(c,cols,X,Z,from.x,from.z,x,z,from.seed+d);
            }
        }
        Random r=new Random((long)c.cx*71316553L^(long)c.cz*9721769L^g.S.seed);
        for(int i=0;i<4;i++) {
            int x=6+16*(i%2)+r.nextInt(4),z=6+16*(i/2)+r.nextInt(4),bio=c.bio[x+CS*z];
            if(bio<20 || r.nextDouble()>(bio==20?.88:bio==23?.26:.42)) continue;
            int y=ground(c,cols,x,z);
            if(y<0) continue;
            boolean free=true;
            for(int u=-5;u<=5;u++) for(int v=-5;v<=5;v++) {
                int h=ground(c,cols,x+u,z+v);
                if(Math.abs(h-y)>3 || c.T[h+H*(x+u+CS*(z+v))]==PATH) free=false;
            }
            if(free) landmark(c,cols,x,z,y,bio,r);
        }
    }
    private static int ground(Chunk c,Gen.Col[] cols,int x,int z) {
        int column=x+z*CS;
        Gen.Col o=cols[x+1+(z+1)*(CS+2)];
        if(o.h<SEA+1 || o.h>H-22 || o.edge<2 || o.mm>.38) return -1;
        for(int y=(int)o.h+6;y>=o.h-5;y--) {
            int i=y+column*H;
            if(c.T[i]==AIR) continue;
            int id=c.T[i]&255;
            return c.T[i+1]==AIR && (id==GRASS || id==MOSS || id==DIRT || id==SAND || id==REDROCK || id==SNOW || id==STONE || id==PATH)?y:-1;
        }
        return -1;
    }
    private static void trail(Chunk c,Gen.Col[] cols,int X,int Z,int x0,int z0,int x1,int z1,int seed) {
        double dx=x1-x0,dz=z1-z0,len=Math.hypot(dx,dz);
        if(len<1) return;
        double ux=dx/len,uz=dz/len;
        if(Math.abs((X+16-x0)*uz-(Z+16-z0)*ux)>49) return;
        for(int x=0;x<CS;x++) for(int z=0;z<CS;z++) {
            double u=X+x-x0,v=Z+z-z0,t=u*ux+v*uz;
            if(t<0 || t>len) continue;
            double bend=(16*Math.sin(t*.026+seed)+5*Math.sin(t*.069+seed))*Math.sin(t*Math.PI/len);
            if(Math.abs(u*uz-v*ux-bend)>1.5+.35*Math.sin(t*.12)) continue;
            int h=ground(c,cols,x,z);
            if(h>0) c.T[h+H*(x+z*CS)]=PATH;
        }
    }
    private static void landmark(Chunk c,Gen.Col[] cols,int x,int z,int floor,int bio,Random r) {
        int height=5+r.nextInt(5),turn=r.nextInt(4);
        for(int u=-5;u<=5;u++) for(int v=-5;v<=5;v++) {
            int X=x+switch(turn){case 0->u; case 1->v; case 2->-u; default->-v;};
            int Z=z+switch(turn){case 0->v; case 1->-u; case 2->-v; default->u;};
            int y=ground(c,cols,X,Z),a=Math.abs(u),b=Math.abs(v),d=Math.max(a,b);
            int h=0,mat=BR_STONE,cap=0;
            switch(bio) {
                case 20 -> { // broken cloisters
                    if(a==4 && (b==4 || b==0)) {h=2+r.nextInt(height); cap=MARBLE;}
                    else if(d==4 && (v>0 || a>1)) h=r.nextInt(4);
                    else if(r.nextInt(10)==0) h=1;
                    mat=r.nextBoolean()?BR_MOSSY:COBBLE;
                }
                case 21 -> {if(a==0 && b==0) {h=height;cap=RUNESTONE;} else if(a==3 && b%3==0) h=2; mat=BR_SLATE;}
                case 22 -> {if((a==3 && b==3)||d==0) {h=d==0?3:height;cap=CRYSTAL_PINK;} else if(d==3 && a+b>3) h=1;mat=MARBLE;}
                case 23 -> {if(d==3 && !(v==-3 && a<2)) h=height+((a+b)%2==0?1:0);mat=b==3 && a==3?LOG_OAK:BR_STONE;}
                case 24 -> {if(d<=2 && r.nextInt(3)==0) {h=1+r.nextInt(height-2*d+1);cap=CRYSTAL_CYAN;} mat=BR_SLATE;}
                case 25 -> {if(d==0 || d==3 && r.nextBoolean()) h=1+r.nextInt(d==0?height:3);mat=BR_CLAY;}
                case 26 -> {if(b==0 && a==2){h=height;cap=CRYSTAL_CYAN;} else if(b==0 && a<2) h=1;mat=MARBLE;}
                case 27 -> {if(d==2 && (a+b)%2==0){h=2+r.nextInt(4);cap=L_ELDER;} mat=LOG_OAK;}
                case 28 -> {if(b==0 && a==4) h=height; else if(b==0 && a==3) h=2;mat=MARBLE;}
                case 29 -> {if(b<=2 && a<=3) {h=4-a;cap=ICE;} mat=BR_SLATE;}
                case 30 -> {if(a==3 && b==2) h=5;else if(v==1 && a<=3) h=1; mat=LOG_PALM;}
            }
            int base=H*(X+Z*CS);
            if(h>0) for(int k=Math.min(floor,y);k<=Math.max(y+1,floor+h);k++) {c.T[base+k]=(short)mat;c.D[base+k]=127;}
            if(cap!=0) c.T[base+Math.max(y+1,floor+h)+1]=(short)cap;
            if(bio==28 && b==0 && a<4) c.T[base+floor+height]=MARBLE;
            if(bio==30 && a<=3 && b<=2) c.T[base+floor+5]=(short)(a%2==0?ROOF_RED:THATCH);
        }
    }
}
