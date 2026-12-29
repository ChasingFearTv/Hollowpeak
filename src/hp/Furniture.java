package hp;

import static hp.Blocks.*;

import engine.anim.*;
import engine.core.*;
import engine.gfx.*;
import java.util.*;

/**
 * Furniture with a model of its own from art/models. Such pieces are left out of the ground's mesh and drawn one by one instead:
 * laid onto the game's shape, turned the way the block looks, finely near the camera and simply far away.
 */
public final class Furniture {
    /** Which blocks have a model. */ static final boolean[] OWN = new boolean[256]; private static boolean any; private static final Gear.Look[] LOOK = new Gear.Look[256]; /** Scale and lowest point of the game's own shape as an item. */ private static final double[] K = new double[256], LOW = new double[256];
    private Furniture() { }
    /** Pieces made for exactly their place in a block: drawn in the size their model has, the middle of the block's floor at its origin. */ static final boolean[] TRUE = new boolean[256];
    /** Pieces a town has thousands of. Far away the ground's mesh shows a simple stand-in for them, which mesh.vert hides up to NEAR metres. */ static final boolean[] MASS = new boolean[256]; static final double NEAR = 48; private static Gear.Look bracket; private static final Gear.Look[] TRADE = new Gear.Look[16];
    private static final int[] TRUES = {DOOR, LADDER, TORCH, Props.CRATE, Props.EASEL, Props.VASES, Props.SIGN, Props.BANNER, Props.FLOWERBOX, Props.RUG, Props.CANDLES, Props.TELESCOPE, Props.DOLLS, Props.SHRUB, Props.STATUE, Props.BELL, Props.WEB, Props.BONEPILE, Props.CHAIN, Props.BARS, Props.SPIKES, Props.HARP, Props.MAPTABLE, Props.BOTTLES, Props.SHUTTERS, Props.WINDOWBOX, Props.BRACE, Props.BRACE_L, Props.BRACE_R, Props.STUD, Props.IVY, Props.CORBEL, Props.RAILING, Props.FINIAL, Props.VANE, Props.CHIMNEYPOT, Props.PENNANT, Props.PALISADE, Props.PALISADE_TOP, Props.REEDWALL, Props.WALL_LAMP};
    /** Whether this is one of them, model or not. */ static boolean exact(int id) { for (int t : TRUES) if (t == id) return true; return false; }
    private static final int[] MANY = {LADDER, Props.BRACE, Props.BRACE_L, Props.BRACE_R, Props.STUD, Props.IVY, Props.PALISADE, Props.PALISADE_TOP, Props.BARS, Props.CHAIN};
    /** The model file of a piece, where it is not called like the piece itself. */ static String file(int id) { return id == Props.SIGN ? "Hanging Sign" : id == Props.BRACE_L ? "BRACE_L" : id == Props.BRACE_R ? "BRACE_R" : Items.DEF[id].name(); }
    /** Whether a piece takes a dye. */ private static boolean dyed(int id) { return id == Props.BANNER || id == Props.PENNANT || id == Props.RUG || id == Props.SHUTTERS || id == Props.WINDOWBOX || id == Props.VASES || id == Props.SHRUB || id == Props.FLOWERBOX; }
    static boolean can(int id) { return id > 0 && id < 256 && Items.DEF[id] != null && (KIND[id] == K_FIX || id == BENCH || id == FURNACE || id == CHEST || id == BED); }
    /** What everything is called that may have a model. */ static java.util.List<String> names() { java.util.TreeSet<String> s = new java.util.TreeSet<>(); for (int i = 1; i < 256; i++) if (can(i)) s.add(Items.DEF[i].name()); return new java.util.ArrayList<>(s); }
    /** Finds the models; once, before the first world is built. */
    static void prepare(Gear g) {
        any = Den.count() > 0; for (int id : TRUES) if (can(id) && Models.has(file(id))) { Gear.Look l = g.kit(file(id)); if (l == null) continue; LOOK[id] = l; TRUE[id] = OWN[id] = any = true; Blocks.open(id); } for (int id : MANY) MASS[id] = TRUE[id]; bracket = Models.has("Sign Bracket") ? g.kit("Sign Bracket") : null;
        for (int id = 1; id < 256; id++) { if (Den.is(id) || TRUE[id]) continue; OWN[id] = false; if (!can(id) || !Models.has(Items.DEF[id].name())) continue; Gear.Look l = g.item(id); if (l == null || l.far == null) continue; LOOK[id] = l; K[id] = id == TORCH ? 1.5 : id == LANTERN ? 1.55 : id == DOOR || id == LADDER ? 1.25 : Props.is(id) ? 1 / Gear.shrink(id) : 1; if (id == BED) K[id] = .98 / l.dx; if (id == Props.LECTERN) K[id] *= 1.25; LOW[id] = Props.is(id) && Props.hangs(id) ? -.5 : l.cy - l.dy / 2; OWN[id] = any = true; Blocks.open(id); }
        for (int i = 1; i < 16; i++) TRADE[i] = LOOK[Props.SHOWN[i]];
        LOOK[Props.WEB]=Gear.web(); LOOK[GLASS]=Gear.window(); OWN[GLASS]=any=true; K[GLASS]=1;
        lids.clear();
        for(int i=1;i<256;i++) if(!Den.is(i) && Openings.storage(i)) lid(LOOK[i],Home.is(i) && Home.OF[i].h()>1.15);
        for(Den d: new Den[]{Den.CHEST, Den.BEADS, Den.PANTRY}) lid(Den.look(d.voxel(3)),d!=Den.CHEST);
        if (any) { int n = 0; for (boolean b : OWN) if (b) n++; Log.info(n + " kinds of furniture have a model"); }
    }
    /** The pieces in a chunk (the middle one of nine) as x, y, z, voxel; null when there are none. Any thread. */
    static int[] find(Chunk[] n) {
        if (!any) return null; short[] t = n[4].t(); int[] a = new int[64]; int c = 0; for (int i = 0; i < t.length; i++) { int v = t[i] & 0xffff, id = v & 255; if (!OWN[id] || id==GLASS && !Openings.window(v) || id == DOOR && (v >> 8 & 8) != 0) continue; int y = i & H - 1, x = i >> HB & 31, z = i >> HB + 5; if (c + 4 > a.length) a = Arrays.copyOf(a, c * 2); a[c] = n[4].cx * 32 + x; a[c + 1] = y; a[c + 2] = n[4].cz * 32 + z; a[c + 3] = v | (Props.is(id) || KIND[id] == K_FIX ? 0 : front(n, x, y, z) << 16); if (id == Props.REEDWALL) a[c + 3] |= (reed(n, x - 1, y, z) ? 1 << 16 : 0) | (reed(n, x + 1, y, z) ? 1 << 17 : 0) | (reed(n, x, y, z - 1) ? 1 << 18 : 0) | (reed(n, x, y, z + 1) ? 1 << 19 : 0); if (id == BED) { int s = a[c + 3] >> 16 & 3; if (free(n, x + (s == 1 ? 1 : s == 0 ? -1 : 0), y, z + (s == 3 ? 1 : s == 2 ? -1 : 0))) a[c + 3] |= 1 << 18; } c += 4; }
        return c == 0 ? null : Arrays.copyOf(a, c);
    }
    /** Whether a reed wall goes on into this block. */ private static boolean reed(Chunk[] n, int x, int y, int z) { int c = 4 + (x < 0 ? -1 : x > 31 ? 1 : 0) + (z < 0 ? -3 : z > 31 ? 3 : 0), v = n[c].t()[y + H * ((x & 31) + 32 * (z & 31))] & 0xffff; return (v & 255) == Props.REEDWALL || KIND[v & 255] == K_CUBE; }
    /** Which way something without a direction looks: into the open, with a wall behind it. */
    private static int front(Chunk[] n, int x, int y, int z) { int best = 3, most = -1; int[][] d = {{-1, 0}, {1, 0}, {0, -1}, {0, 1}}; for (int k = 3; k >= 0; k--) { int s = (solid(n, x + d[k][0], y, z + d[k][1]) ? 0 : 2) + (solid(n, x - d[k][0], y, z - d[k][1]) ? 1 : 0); if (s > most) { most = s; best = k; } } return best; }
    private static boolean free(Chunk[] n, int x, int y, int z) { int c = 4 + (x < 0 ? -1 : x > 31 ? 1 : 0) + (z < 0 ? -3 : z > 31 ? 3 : 0), v = n[c].t()[y + H * ((x & 31) + 32 * (z & 31))] & 255; return v == AIR || v == Props.RUG; }
    private static boolean solid(Chunk[] n, int x, int y, int z) { int c = 4 + (x < 0 ? -1 : x > 31 ? 1 : 0) + (z < 0 ? -3 : z > 31 ? 3 : 0); return FOP[n[c].t()[y + H * ((x & 31) + 32 * (z & 31))] & 0xffff]; }
    private static final double[][] TURN = new double[4][]; static { for (int s = 0; s < 4; s++) TURN[s] = Q.axis(0, 1, 0, -Props.turns(s) * Math.PI / 2); }
    static int side(Game g,int x,int y,int z) {
        Chunk c=g.world.chunk(x>>5,z>>5);
        if(c!=null && c.fixed!=null) for(int i=0;i<c.fixed.length;i+=4)
            if(c.fixed[i]==x && c.fixed[i+1]==y && c.fixed[i+2]==z) return c.fixed[i+3]>>16&3;
        return 3;
    }
    private static boolean rug(World w,int x,int y,int z,int v) {
        return (w.get(x,y,z)&0x7cff)==(v&0x7cff);
    }
    private static boolean row(World w,int x,int y,int z,int v,int width) {
        if(rug(w,x-1,y,z,v) || rug(w,x+width,y,z,v)) return false;
        for(int k=0;k<width;k++) if(!rug(w,x+k,y,z,v)) return false;
        return true;
    }
    /** Matching runs on successive rows form a single sheet, including across chunk borders. */
    static void carpet(Game g,Gear.Look l,int bx,int by,int bz,int v,double x,double y,double z) {
        World w=g.world;
        if(rug(w,bx-1,by,bz,v)) return;
        int width=1,depth=1;
        while(rug(w,bx+width,by,bz,v)) width++;
        if(row(w,bx,by,bz-1,v,width)) return;
        while(row(w,bx,by,bz+depth,v,width)) depth++;
        int dye=v>>10&15, s=v>>8&3;
        double wide=s<2?depth:width,deep=s<2?width:depth;
        g.gear.carpet(l,x+(width-1)*.5,y+.002,z+(depth-1)*.5,TURN[s],wide,deep,dye==0?0xffffff:Props.DYE[dye]);
    }

    private static void hinge(Game g,Gear.Look l,int bx,int by,int bz,int v,double x,double y,double z,boolean near) {
        boolean door=(v&255)==DOOR;
        int live=g.world.get(bx,by,bz), meta=live>>8&127;
        int s=door?meta&3:Openings.facing(meta,v>>16&3);
        double t=g.openings.value(g,bx,by,bz,door?(meta&4)!=0:meta>=122);
        double[] closed=TURN[s];
        if (!door) {
            double[] q=Q.mul(closed,Q.axis(0,1,0,-t*Math.PI*.48));
            double[] a=Q.rot(closed,-.475,0,0), b=Q.rot(q,-.475,0,0);
            g.gear.stand(l,x+a[0]-b[0],y,z+a[2]-b[2],q,1,near);
            return;
        }
        // Rotate around the meeting corner of the two collision boxes.
        double[] a=Q.rot(closed,0,0,.41), b=Q.rot(TURN[s^2],0,0,.41);
        double turn=Math.copySign(Math.PI*.5,b[2]*a[0]-b[0]*a[2]);
        double[] q=Q.mul(Q.axis(0,1,0,turn*t),closed);
        double[] offset=Q.rot(Q.mul(q,Q.inv(closed)),-b[0],0,-b[2]);
        g.gear.stand(l,x+a[0]+b[0]+offset[0],y,z+a[2]+b[2]+offset[2],q,1,near);
    }
    private static final Map<Gear.Look,Openings.Lid> lids=new IdentityHashMap<>();
    private static void lid(Gear.Look l,boolean drawer) {
        if(l!=null && l.mesh.v!=null) lids.put(l,new Openings.Lid(l,drawer));
    }
    static void draw(Game g) {
        g.openings.tick(g);
        if (!any) return; Camera c = g.cam; double fx = c.fx(), fy = c.fy(), fz = c.fz(); int X = (int) Math.floor(c.x) >> 5, Z = (int) Math.floor(c.z) >> 5; for (int cz = Z - 4; cz <= Z + 4; cz++) for (int cx = X - 4; cx <= X + 4; cx++) { Chunk h = g.world.chunk(cx, cz); int[] f = h == null ? null : h.fixed; if (f == null) continue;
            for (int i = 0; i < f.length; i += 4) { double x = f[i] + .5 - c.x, y = f[i + 1] - c.y, z = f[i + 2] + .5 - c.z, d = x * x + y * y + z * z; int v = f[i + 3], id = v & 255; if (id!=Props.RUG && (d > 110 * 110 || x * fx + y * fy + z * fz < -3.5)) continue; boolean den = Den.is(id); Gear.Look l = den ? Den.look(v) : LOOK[id]; if (l == null || id!=Props.RUG && !den && l.dy * K[id] < .5 && d > 60 * 60) continue; if(id==Props.RUG) { carpet(g,l,f[i],f[i+1],f[i+2],v,x,y,z); continue; }
                if(id==DOOR || id==GLASS) { hinge(g,l,f[i],f[i+1],f[i+2],v,x,y,z,d<225); continue; }
                if(d<18*18 && lids.containsKey(l)) {
                    double t=g.openings.value(g,f[i],f[i+1],f[i+2],false);
                    if(t>0) {
                        double k=den||TRUE[id]?1:K[id];
                        int side=den||Props.is(id)?v>>8&3:v>>16&3;
                        double offset=Props.is(id)?lift(g,f[i],f[i+1],f[i+2],id):0;
                        lids.get(l).draw(g,x,y+offset-LOW[id]*k,z,TURN[side],k,t);
                        continue;
                    }
                }
                if (den) { g.gear.stand(l, x, y, z, TURN[v >> 8 & 3], 1, d < 18 * 18); continue; } if (TRUE[id]) { exact(g, l, f[i], f[i + 1], f[i + 2], v, x, y, z, d); continue; } int m = v >> 8 & 127, s = v >> 16 & 3; if (id == DOOR || id == LADDER) { s = (m & 4) != 0 && id == DOOR ? m & 3 ^ 2 : m & 3; double e = id == DOOR ? .42 : .44; if (s == 0) x -= e; else if (s == 1) x += e; else if (s == 2) z -= e; else z += e; } else if (Props.is(id)) s = m & 3; else if (id == TORCH || id == LANTERN) s = 3;
                double[] q = TURN[s]; double k = K[id]; if (id == BED) { /* a whole bed reaches into the next block, where there is room */ if ((v >> 18 & 1) == 0) k = .98 / l.dz; else { double o = (l.dz * k - .98) / 2; if (s == 0) x -= o; else if (s == 1) x += o; else if (s == 2) z -= o; else z += o; } } double lift = Props.is(id) && !Props.hangs(id) || id == TORCH || id == LANTERN ? lift(g, f[i], f[i + 1], f[i + 2], id) : 0; g.gear.stand(l, x, y + lift - LOW[id] * k, z, q, k, d < 15 * 15); if (id == Props.BRAZIER && d < 45 * 45) fire(g, f[i] + .5, f[i + 1] + lift + l.dy * k - .06, f[i + 2] + .5); } }
    }
    /** One of the pieces that fit their block exactly. */
    private static void exact(Game g, Gear.Look l, int bx, int by, int bz, int v, double x, double y, double z, double d) {
        int id = v & 255, m = v >> 8 & 127, s = m & 3; if (MASS[id] && d > (NEAR + 1) * (NEAR + 1)) return; boolean near = d < 14 * 14; if (id == TORCH) s = 3;
        if (id == DOOR || id == LADDER) { if (id == DOOR && (m & 4) != 0) s ^= 2; double e = id == DOOR ? .41 : .43; if (s == 0) x -= e; else if (s == 1) x += e; else if (s == 2) z -= e; else z += e; }
        else if (id == Props.REEDWALL) { int k = v >> 16 & 15; if ((k & 12) == 0 || (k & 3) != 0 && (k & 12) != 0) { if ((k & 12) == 0) g.gear.stand(l, x, y, z, TURN[3], 1, near); else for (int e = 0; e < 4; e++) if ((k >> e & 1) != 0) { double o = e % 2 == 0 ? -.25 : .25; g.gear.stand(l, x + (e < 2 ? o : 0), y, z + (e < 2 ? 0 : o), TURN[e < 2 ? 3 : 1], .5, 1, near, 0xffffff); } } else g.gear.stand(l, x, y, z, TURN[1], 1, near); return; }
        else if (id == Props.SIGN && (m >> 2 & 15) > 0) { /* the thing a trade is known for hangs from the bracket, to be seen from both ends of the street */ int k = m >> 2 & 15; Gear.Look t = TRADE[k]; if (bracket == null || t == null) return; g.gear.stand(bracket, x, y, z, TURN[s], 1, near); double q = .56 / Math.max(t.dy, Math.max(t.dx, t.dz) * .8), o = .05; if (s == 0) x -= o; else if (s == 1) x += o; else if (s == 2) z -= o; else z += o; g.gear.stand(t, x, y + .66 - (t.cy + t.dy / 2) * q, z, TURN[(s + 2) % 4], q, near); return; }
        double lift = Props.is(id) && !Props.hangs(id) || id == TORCH ? lift(g, bx, by, bz, id) : 0; g.gear.stand(l, x, y + lift, z, TURN[s], 1, 1, near, dyed(id) && (m >> 2 & 15) > 0 ? Props.DYE[m >> 2 & 15] : 0xffffff);
    }
    /** The fire in a bowl whose model has none. */ private static void fire(Game g, double x, double y, double z) { java.util.concurrent.ThreadLocalRandom r = java.util.concurrent.ThreadLocalRandom.current(); if (r.nextDouble() > 60 * g.frame) return; double a = r.nextDouble() * 6.28, d = Math.sqrt(r.nextDouble()) * .20; g.fx.add(engine.gfx.Fx.PUFF, x + Math.sin(a) * d, y, z + Math.cos(a) * d, -Math.sin(a) * d * .8, .7 + r.nextDouble() * .6, -Math.cos(a) * d * .8, .17 - d * .3, .42 + r.nextDouble() * .25, r.nextInt(3) == 0 ? 0xc0ffc050 : 0xc0ff7a22, 5, -.6, .4); if (r.nextInt(14) == 0) g.fx.add(engine.gfx.Fx.SPARK, x, y + .2, z, r.nextGaussian() * .3, 1.4, r.nextGaussian() * .3, .04, .9, 0xffffa040, 5, -1, .6); }
    /** Things stand on tables, not above them. */ private static double lift(Game g, int x, int y, int z, int id) { double t = Props.top(g.world.get(x, y - 1, z) & 255); return t > 0 && id != Props.TABLE ? t - 1 : 0; }
}
