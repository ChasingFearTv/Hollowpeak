package hp;
import java.util.*;
import static hp.Blocks.*;
import engine.anim.Models;

public class UpdateCheck {
    public static boolean styles() {
        Set<String> seen=new HashSet<>();
        for(Items.Type type:Items.Type.values()){
            var w=new Items.Tool(type,3,0,0).weapon;
            var style=w.style();
            if(!seen.add(style.name) || style.heavy.length==0 || style.light.length==0) return false;
            for(var attacks:List.of(style.light,style.heavy)) for(var a:attacks) if(a.from>=a.clip.length) return false;
        }
        Random rnd=new Random(15);
        int n=0;
        for(int i=0;i<200000;i++) if(Rarity.roll(rnd,0)==Rarity.LEGENDARY) n++;
        System.out.println("Legendary drops per 200000 base rolls "+n);
        return n>50 && n<155;
    }
    public static boolean identity() {
        Person p=new Person();
        if(!p.copy().identity.isEmpty()) return false;
        p.pronouns="they/them";p.identity="Queer";
        Person q=p.copy();
        return q.pronouns.equals(p.pronouns) && q.identity.equals(p.identity) && q.skin==p.skin;
    }
    public static boolean floors() {
        try {
            var field=Models.class.getDeclaredField("ALL");field.setAccessible(true);
            var names=Models.class.getDeclaredField("FLOOR");names.setAccessible(true);
            Map<?,?> models=(Map<?,?>)field.get(null);
            int count=0; double worst=0,bed=1;
            for(Object key:(Set<?>)names.get(null)){
                Object raw=models.get(key);if(raw==null) continue;
                var points=raw.getClass().getDeclaredField("v");points.setAccessible(true);
                float[] v=(float[])points.get(raw);
                double x=1e5,z=x,X=-x,Z=-x;
                for(int i=0;i<v.length;i+=8){x=Math.min(x,v[i]);X=Math.max(X,v[i]);z=Math.min(z,v[i+2]);Z=Math.max(Z,v[i+2]);}
                double[] low={1e5,1e5,1e5,1e5};
                for(int i=0;i<v.length;i+=8){
                    int j=(2*v[i]<x+X?0:1)+(2*v[i+2]<z+Z?0:2);
                    low[j]=Math.min(low[j],v[i+1]);
                }
                Arrays.sort(low);double gap=(low[3]-low[0])/Math.max(X-x,Z-z);
                if(key.toString().equalsIgnoreCase("bed")) bed=gap;
                if(gap>.015) System.out.println("Base "+key+" "+gap);
                worst=Math.max(worst,gap);count++;
            }
            System.out.println("Measured "+count+" floor models, greatest base gap "+worst+", bed "+bed);
            return count>10 && bed<.003;
        } catch(Exception e){throw new RuntimeException(e);}
    }
    public static boolean wheel(Game g) {return g.player.radial.open();}
    public static void equip(Game g){var p=g.player.perks;p.slots.add(Perk.STAG); p.slots.add(Perk.VEILED);p.pick(Perk.STAG);}
    public static boolean spirit(Game g){return g.player.perks.guardian==Perk.VEILED;}
    public static boolean storage(Game g,int x,int y,int z){
        for(int id:new int[]{Props.CRATE,Props.BARREL,Props.GOODS,Props.COFFIN,Props.SACKS,CHEST}) if(!Openings.storage(id)) return false;
        g.world.set(x,y,z,Props.BARREL|PLACED,0);
        Bag bag=g.chest(x,y,z);
        for(var s:bag.s) if(s!=null) return false;
        bag.s[0]=new Items.Stack(Items.APPLE,2);
        return g.chest(x,y,z).s[0].n==2;
    }
    public static boolean window(Game g,int x,int y,int z) {
        Space.Ray r=new Space.Ray();r.x=x;r.y=y;r.z=z;r.v=GLASS|PLACED;
        g.world.set(x,y,z,r.v,0); Openings.window(g,r); r.v=g.world.get(x,y,z);
        if((r.v>>8&127)<124 || !Openings.window(r.v)) return false;
        Openings.window(g,r);return g.world.get(x,y,z)==(GLASS|PLACED);
    }
    public static boolean sleep(Game g,int x,int y,int z) {
        g.time=.02;
        g.world.set(x,y,z,BED,0);g.world.set(x+3,y,z,DOOR|1024,0);
        Mob m=Folk.appear(g,new int[]{x,y,z,0,-1,0,3,Job.VILLAGER.ordinal(),125},0,null,null,2345);
        if(m==null) return false;
        g.mobs.add(m);m.life.step(.02);m.animate(.02);
        return m.life.reclining() && (g.world.get(x+3,y,z)&1024)==0;
    }
    public static void barrel(Game g,int x,int y,int z) {g.menu.chest(x,y,z);}
    public static double lid(Game g,int x,int y,int z){return g.openings.value(g,x,y,z,false);}
    public static boolean bumps(Game g) {
        Actor a=g.player.a;Mob m=Mob.of(g,Actor.Kind.HORSE,a.x(),a.y(),a.z());g.mobs.add(m);
        Separation.resolve(g);
        boolean changed=m.dist(a)>.05;
        m.target(a);m.provoked(a);
        g.mobs.remove(m);
        return changed && m.target()==null;
    }
    public static boolean king(Game g,int x,int y,int z) {
        Place.Site s=new Place.Site();s.x=x;s.y=y-1;s.z=z;s.seed=32;s.key=987654;
        s.state=g.world.gen().S.planet.state(x,z,null);s.type=Place.Type.MOUND;s.name="Barrow of King Bell";
        Place p=new Place(g.world.gen(),s,new Gen.Feature());
        g.peaceful=false;
        g.places.held(p,true);
        int n=g.mobs.size();
        g.mobs.removeIf(m->m.place==p && m.lord());
        if(g.mobs.size()!=n-1 || n<2) return false;
        g.places.held(p,true);g.places.held(p,true);
        return g.mobs.size()==n && g.mobs.stream().filter(m->m.lord() && m.kind==Actor.Kind.WRAITH && m.name.equals("King Bell")).count()==1;
    }
}