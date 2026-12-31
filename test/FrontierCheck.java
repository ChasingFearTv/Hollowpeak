package hp;
import java.io.*;
import static hp.Blocks.*;
public class FrontierCheck {
    public static boolean night(Game g){
        var value=g.sky.day;
        try{
            g.sky.day=1;
            if(g.canRise(Actor.Kind.BONELING)||!g.canRise(Actor.Kind.GRUK))return false;
            g.sky.day=0;
            return g.canRise(Actor.Kind.BONELING);
        }finally{g.sky.day=value;}
    }
    public static void startSlam(Player p){
        p.morph.end();p.morph.start();
        while(p.morph.body.kind!=Actor.Kind.GOLEM)p.morph.change(1);
        p.morph.attack(true,false);
        p.morph.change(1);
    }
    public static boolean incoming(Game g,Mob m) {
        Actor a=g.player.a;
        double was=a.hp(); double poison=a.poison();
        m.m.y(a.m.y());
        for(int i=0;i<3;i++){
            if(i==0)m.vis(0);
            if(i==1){m.vis(1);m.emerging(.6);}
            if(i==2){m.emerging(0);g.mobs.remove(m);}
            for(int k=0;k<3;k++){
                Actor.Blow b=new Actor.Blow();
                b.by=m;b.magic=k==1;b.bullet=k==2;b.damage=4;
                a.take(b);a.venom(m,6);
                if(a.hp()!=was || a.poison()!=poison || g.hostile(m,a))return false;
            }
        }
        g.mobs.add(m);
        return m.canAttackHero();
    }
    public static String runPower(Player p){
        Morph form=p.morph;
        form.end();form.start();
        String name=form.body.kind+" "+form.powerName();
        form.attack(true,false);
        return name;
    }
    public static boolean panels(Game g,int x,int y,int z) {
        for(int i=0;i<128;i++) Hud.shapeLabel(GLASS|(i<<8));
        for(int shape:new int[]{S_PANEL_Z,S_PANEL_X}) {
            Space.Ray r=new Space.Ray();r.x=x;r.y=y;r.z=z;r.v=GLASS|(shape<<8);
            g.world.set(x,y,z,r.v,0);
            if(!Openings.window(r.v)) return false;
            Openings.window(g,r);r.v=g.world.get(x,y,z);
            if((r.v>>8&127)<122 || !Openings.window(r.v)) return false;
            Openings.window(g,r);
            if(g.world.get(x,y,z)!=(GLASS|(shape<<8)))return false;
        }
        return true;
    }
    public static boolean objects(Game g) {
        int count=0;
        java.util.HashSet<Integer> meshes=new java.util.HashSet<>();
        for(int i=256;i<Items.COUNT;i++) {
            if(i==Items.WEAR || i==Items.TOOL || Items.DEF[i]==null) continue;
            Gear.Look look=g.gear.of(new Items.Stack(i,1));
            if(look==null || look.mesh==null || look.size<=0 || !Float.isFinite(look.size)) throw new AssertionError("Item "+i);
            if(!meshes.add(java.util.Arrays.hashCode(look.mesh.v)))throw new AssertionError("Duplicate item mesh "+i);
            count++;
        }
        System.out.println("3D inventory models checked "+count);
        return count>100;
    }
    public static boolean surfaced(Mob m){return m.emerging()==0;}
    public static void undead(Mob m){m.risen();m.emerging(1);}
    public static boolean expandedCatalog(Game g, Runnable frame) {
        int blocks=0;
        for(int id=1;id<256;id++)if(Items.placeable(id)){
            Gear.Look l=g.gear.of(new Items.Stack(id,1));
            if(l==null || l.mesh==null || !(l.size>0))throw new AssertionError("Block "+id);
            blocks++;
        }
        for(Items.Type type:Items.Type.values()){
            Gear.Look l=g.gear.of(new Items.Stack(new Items.Tool(type,2,0,0)));
            if(l==null || l.mesh==null || !(l.size>0))throw new AssertionError(type);
        }
        for(Wear.Slot slot:Wear.Slot.values()){
            Items.Stack item=new Items.Stack(new Wear(slot,1,Rarity.COMMON,Wear.Boon.NONE));
            Gear.Look l=g.gear.of(item);
            for(int i=0;l==null && i<120;i++){frame.run();l=g.gear.of(item);}
            if(l==null || l.mesh==null || !(l.size>0))throw new AssertionError(slot);
        }
        System.out.println("Blocks "+blocks+", tool families "+Items.Type.values().length+", equipment slots "+Wear.Slot.values().length);
        return true;
    }
    public static boolean wallet() {
        try {
            Bag old=new Bag(36);old.add(new Items.Stack(Items.PESO,243));
            for(int i=0;i<2;i++){
                ByteArrayOutputStream b=new ByteArrayOutputStream();
                old.write(new DataOutputStream(b)); Bag fresh=new Bag(36,true);
                fresh.readInto(new DataInputStream(new ByteArrayInputStream(b.toByteArray())));
                if(fresh.s[0]!=null || fresh.count(Items.PESO)!=243)return false;
                old=fresh;
            }
            return old.take(Items.PESO,240) && !old.take(Items.PESO,4) && old.count(Items.PESO)==3;
        } catch(IOException e){throw new RuntimeException(e);}
    }
    public static boolean health(Player p){
        p.limits();double max=p.a.max();p.grown[0]++;p.limits();
        boolean ok=max==20 && p.a.max()==21;p.grown[0]--;p.limits();return ok;
    }
    public static void main(String[] args){
        Gen g=new Gen(new Gen.Shared(54321));
        Gen old=new Gen(new Gen.Shared(54321,Lands.WILD,Gen.Generation.CLASSIC));
        int[] n=new int[31]; int towns=0,was=0;
        Gen.Col c=new Gen.Col();
        for(int i=-100;i<100;i++) for(int j=-100;j<100;j++) {
            g.land(i*77,j*77,c);
            if(c.h>SEA+1 && c.mm<.38)n[c.bio]++;
        }
        System.out.println(java.util.Arrays.toString(n));
        for(int i=20;i<31;i++)if(n[i]==0) throw new AssertionError(i);
        for(int i=-5;i<5;i++)for(int j=-5;j<5;j++) {
            if(g.site(i,j)!=null)towns++;
            if(old.site(i,j)!=null)was++;
        }
        System.out.println("Town sites per 100 grid cells (new/old) "+towns+"/"+was);
        if(towns*2.49<=was)throw new AssertionError();
        int seen=0;
        for(int biome=20;biome<31;biome++){
            boolean found=false;
            for(int i=0;i<(biome==24?400:8) && !found;i++){ // crystal ribs only stand at the rims of pools
                Chunk ck=new Chunk(i,biome);
                java.util.Arrays.fill(ck.bio,(byte)biome);
                Gen.Col[] cols=new Gen.Col[(CS+2)*(CS+2)];
                c.h=SEA+8; c.edge=20; c.mm=0; c.bio=biome;
                java.util.Arrays.fill(cols,c);
                for(int k=0;k<CS*CS;k++)ck.T[H*k+SEA+8]=GRASS;
                Frontier.dress(g,ck,ck.cx*CS,ck.cz*CS,cols);
                for(int k=0;k<CS*CS;k++){
                    if(ck.T[H*k+SEA+8]==PATH)seen++;
                    if(ck.T[H*k+SEA+9]!=AIR)found=true;
                }
            }
            if(!found) throw new AssertionError("missing landmark "+biome);
        }
        System.out.println("11 landmark variants generated. Trail cells "+seen);
        if(seen==0)throw new AssertionError("No paths");
    }
}
