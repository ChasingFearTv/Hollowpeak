package hp;

import static hp.Blocks.*;
import hp.Gen.Put;
import hp.Gen.Tree;
import hp.Noise.Rng;

/** World-space trees. All random draws are independent of the receiving chunk's clip rectangle. */
final class Grove {
    /** Everything a tree can be, in the order of Kind in ecology.rs. */
    static final java.util.List<String> KINDS=java.util.List.of("oak","birch","autumn","cherry","cactus","acacia","joak","jungle","giant","pine","palm","willow","shroom",
        "rock","mossrock","redrock","bush_oak","bush_autumn","bush_cherry","bush_acacia","bush_jungle","bush_willow");
    static void size(Tree t,int biome,double exposure,Noise n,int slot,boolean wilds) {
        t.slot=slot;
        t.rank=n.hash(t.x,t.z,6810+slot)+(slot<10 ? 1 : 0);
        if(slot>=10) { t.reach=slot<12 ? 10 : 4; return; }
        double age=.61+.66*n.hash(t.x,t.z,6771);
        if(biome==7 || biome==29 || biome==20) age*=.78;
        if(wilds) {
            t.pack=Ecology.pack(biome);
            // stands differ in age, and young trees grow up between the old ones
            age*=n.hash(t.x,t.z,6773)<.2 ? .62 : .93+.13*n.n2(t.x*.011+40,t.z*.011);
        }
        age*=1-.34*exposure;
        int normal=switch(t.t) {
            case "giant" -> 28;
            case "jungle" -> 16;
            case "pine" -> 13;
            case "palm","birch","joak" -> 9;
            case "acacia","cherry" -> 5;
            case "cactus","shroom" -> 0;
            default -> 7;
        };
        if(normal==0) {
            t.reach=t.t.equals("cactus") ? 1 : 11;
            t.crown=t.reach==1 ? 0 : 6;
            return;
        }
        t.height=Math.max(4,(int)Math.round(normal*age));
        t.lean=biome==21 || biome==27 || t.t.equals("palm") ? 2 : n.hash(t.x,t.z,6772)<.37 ? 1 : 0;
        t.crown=switch(t.t) {
            case "giant" -> 8;
            case "jungle" -> 6;
            case "pine" -> wilds ? 2.9 : 2.2;
            case "birch","palm" -> 2.2;
            case "acacia","willow" -> 4.5;
            default -> 3.8;
        } * (.63+.37*age);
        t.reach=Math.min(15,(int)Math.ceil(t.crown)+t.lean+3);
    }

    static int halo(Tree t) {
        // The largest elder crown is 8 * (0.63 + 0.37 * 1.27).
        return Math.min(11,Math.max(5,(int)Math.ceil((t.crown+8.8)*.66)));
    }

    static boolean beats(Tree q,Tree t) {
        if(q.rank<t.rank) return false;
        if(q.rank==t.rank && (q.x>t.x || q.x==t.x && (q.z>t.z || q.z==t.z && q.slot>=t.slot))) return false;
        int x=q.x-t.x,z=q.z-t.z;
        double spacing=Math.min(11,Math.max(3,q.crown*q.pack+t.crown*t.pack));
        if(q.slot>=10 && q.slot<12 || t.slot>=10 && t.slot<12) spacing=Math.max(5,spacing);
        return x*x+z*z<spacing*spacing;
    }

    // Fill every step, including ties on diagonal joints. No separate allocation per segment.
    private static void limb(Put p,int x,int y,int z,int a,int b,int c,int wood) {
        int n=Math.max(Math.abs(b-y),Math.max(Math.abs(a-x),Math.abs(c-z)));
        int ox=x,oy=y,oz=z;
        for(int i=1;i<=n;i++) {
            int nx=ox+Math.round((a-ox)*i/(float)n),ny=oy+Math.round((b-oy)*i/(float)n),nz=oz+Math.round((c-oz)*i/(float)n);
            if(ny!=y) p.put(x,y=ny,z,wood);
            if(nx!=x) p.put(x=nx,y,z,wood);
            if(nz!=z) p.put(x,y,z=nz,wood);
        }
    }

    static void grow(Tree t,Put p) {
        Rng r=new Rng(t.seed*7919+13);
        int wood=switch(t.t) {
            case "pine" -> T_PINE;
            case "birch" -> T_BIRCH;
            case "cherry" -> T_CHERRY;
            case "giant","jungle" -> T_JUNGLE;
            case "palm" -> T_PALM;
            default -> T_OAK;
        };
        int leaf=Ecology.leaf(t.t), x=t.x,y=t.y+1,z=t.z,h=t.height;
        double a=r.next()*6.283;
        int dx=(int)Math.round(StrictMath.cos(a)*t.lean),dz=(int)Math.round(StrictMath.sin(a)*t.lean);
        int fork=h/2;
        for(int i=-1;i<=fork;i++) p.put(x,y+i,z,wood);
        limb(p,x,y+fork,z,x+dx,y+h,z+dz,wood);

        boolean elder=t.t.equals("giant");
        if(elder || h>=7 && wood!=T_BIRCH && wood!=T_PALM) {
            int offset=r.next(4);
            for(int k=0;k<(elder?4:2+r.next(2));k++) {
                int u=(k+offset)%2==0 ? 0 : (k+offset)%4==1 ? 1 : -1;
                int v=(k+offset)%2!=0 ? 0 : (k+offset)%4==0 ? 1 : -1;
                for(int j=1;j<=(elder?3:1);j++)
                    for(int i=-2;i<=(elder ? 4-j : 0);i++) p.put(x+j*u,y+i,z+j*v,wood);
                if(elder) for(int i=4;i<=fork;i++) p.put(x+u,y+i,z+v,wood);
            }
        }
        if(wood==T_PALM) { p.put(x+dx,y+h+1,z+dz,PALMTOP); return; }
        if(wood==T_PINE) {
            for(int i=Math.max(2,h/5);i<=h;i++) {
                double f=i/(double)h;
                int u=x+Math.round(dx*Math.max(0,i-fork)/(float)(h-fork));
                int v=z+Math.round(dz*Math.max(0,i-fork)/(float)(h-fork));
                double width=.78+t.crown*(1-f)*(.69+Math.floorMod(h-i,3)*.45);
                if(i%3==1 && width>1.65) {
                    a+=2.4;
                    limb(p,u,y+i,v,u+(int)Math.round(StrictMath.cos(a)),y+i,v+(int)Math.round(StrictMath.sin(a)),wood);
                }
                Gen.blob(p,r,u,y+i,v,width,1.04,leaf);
            }
            p.put(x+dx,y+h+1,z+dz,leaf);
            return;
        }
        boolean flat=t.t.equals("acacia"), hanging=t.t.equals("willow"), slim=wood==T_BIRCH;
        double width=t.crown*(flat ? .72 : .61);
        Gen.blob(p,r,x+dx,y+h+1,z+dz,width,slim?2.6:flat?1.12:width*.56+.66,leaf);
        int count=elder?8:slim?3:flat?3:4+r.next(2);
        for(int j=0;j<count;j++) {
            a+=2.39996+.36*r.next();
            double distance=t.crown*(.44+.32*r.next());
            int start=fork+(int)((h-fork-1)*j/(double)count);
            int u=x+Math.round(dx*(start-fork)/(float)(h-fork));
            int v=z+Math.round(dz*(start-fork)/(float)(h-fork));
            int end=flat ? h+1-j%2 : Math.min(h+1,start+1+(int)(distance*.72));
            int ex=u+(int)Math.round(StrictMath.cos(a)*distance), ez=v+(int)Math.round(StrictMath.sin(a)*distance);
            limb(p,u,y+start,v,ex,y+end,ez,wood);
            Gen.blob(p,r,ex,y+end+1,ez,width*(.72+.22*r.next()),flat?1.06:slim?1.85:1.28+width*.18,leaf);
            if(hanging) for(int k=-1;k<=1;k++) {
                int sx=ex+(int)Math.round(StrictMath.cos(a+k)), sz=ez+(int)Math.round(StrictMath.sin(a+k));
                int low=Math.max(1,end-2-r.next(3));
                for(int l=end+1;l>=low;l--) p.put(sx,y+l,sz,leaf);
            }
        }
    }
}
