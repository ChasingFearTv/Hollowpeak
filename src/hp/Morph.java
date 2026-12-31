package hp;

import engine.combat.*;
import engine.anim.*;
import engine.gfx.Fx;
import java.util.*;
import static hp.Actor.Kind.*;

/** A visual body with no AI. Keep saves, equipment and health on the hero. */
public final class Morph {
    private static final Actor.Kind[] forms;
    static {
        Set<Actor.Kind> all=new LinkedHashSet<>(List.of(DRAGON,QUEEN,GOLEM,LICH,WRAITH,BARROW,GARGOYLE,GRUK,GLOB,BONELING,WOLF,MIMIC,WEAVER,HOUND));
        for(Actor.Kind kind:Actor.Kind.values()) if(Fiend.is(kind)) all.add(kind);
        for(Place.Type place:Place.Type.values()) if(place.lord!=null) all.add(place.lord);
        forms=all.toArray(Actor.Kind[]::new);
    }
    private final Player p;
    Mob body;
    private int index;
    private double time,recover,cool;
    private boolean first;
    Morph(Player p) { this.p=p; }
    public boolean active(){return body!=null;}
    public int count(){return forms.length;}
    void start(){
        first=p.first; time=24; cool=recover=0;
        change(0);
    }
    public void change(int step) {
        if(time<=0)return;
        clearMove();
        index=Math.floorMod(index+step,forms.length);
        Actor a=p.a;
        body=Mob.of(p.g,forms[index],a.m.x(),a.m.y(),a.m.z());
        // Shrink dungeon giants to a size that fits the camera.
        double fit=Math.min(1,2.7/body.m.h());
        if(body instanceof Fiend f){f.asleep=false; f.stone=false;}
        body.scale(body.scale() * fit); body.size(body.size() * fit); body.lord(true);
        body.m.h(body.m.h() * fit); body.m.w(body.m.w() * fit);
        p.first=false; p.drawTime=0; sync(.016);
        p.g.fx.burst(engine.gfx.Fx.STAR,18,a.m.x(),a.m.y()+1,a.m.z(),.5,2,.1,.5,0xff8cf8ef,3,0);
    }
    void end(){if(body!=null)p.first=first; clearMove(); body=null; time=0;}
    private void sync(double dt) {
        Actor a=p.a;
        body.yaw(Math.PI-p.yaw);
        body.m.x(a.m.x()); body.m.y(a.m.y()); body.m.z(a.m.z());
        body.m.vx(a.m.vx()); body.m.vz(a.m.vz()); body.m.vy(a.m.vy());
        body.m.ground(a.m.ground());
        if(body.c!=null && body.c.attack>=0 && (body.c.attack+=dt)>.95) body.c.attack=-1;
        if(body instanceof Fiend f)f.morphTick(dt);
        body.animate(dt);
    }
    void tick(double dt){
        if(!active())return;
        if((time-=dt)<=0 || p.a.dead() || !p.perks.has(Perk.MORPH) || p.riding.mounted()) {end();return;}
        recover-=dt; cool-=dt; p.first=false;
        sync(dt);
        if(breathTime>0 && body instanceof Fiend f) {
            if(p.a.stun()<=0 && p.a.frozen()<=0) {
                // In third person the crosshair can pass above a shorter foe
                // between the dragon's feet and its head.
                List<Mob> close=targets(4,.85,false);
                f.breatheAsHero(dt,close.isEmpty() || Math.abs(p.pitch)>.42?p.aimPoint(20):close.getFirst().mid());
            }
            if((breathTime-=dt)<=0)f.closeJaws();
        }
        allies(dt);
    }
    private enum Move {
        BREATH("Breath"), BROOD("Hatch brood"), QUAKE("Quake"), RAISE("Raise dead"),
        SAP("Drain magic"), CHARGE("Tusk rush"), DIVE("Stone dive"), BUTT("Headbutt"),
        BOUNCE("Slime burst"), SHOVE("Shield bash"), POUNCE("Pack leap"),
        TRAP("Snap shut"), WEB("Spit silk"), SHAKE("Bone shake"),
        OGRE("Hammer slam"), REGEN("Regrow"), HORNS("Horn charge"), RAZOR("Razor silk"),
        STONE("Stone gaze"), TONGUE("Tongue lash"), ROOTS("Root shock"),
        BELL("Death knell"), HYDRA("Triple bite"), STING("Scorpion dive"),
        WINGS("Wing buffet"), BRIAR("Briar snare"), HOOK("Anchor hook"),
        FROST("Frost pounce"), DUST("Sleep dust"), GRAVE("Grave snare"),
        LUNGE("Cutpurse lunge"), FIRE("Wax eruption"), SKITTER("Barbed leap");
        final String title;
        Move(String name){title=name;}
    }
    private Move skill(){
        return switch(body.kind){
            case DRAGON -> Move.BREATH; case QUEEN -> Move.BROOD;
            case GOLEM -> Move.QUAKE; case LICH -> Move.RAISE; case WRAITH -> Move.SAP;
            case BARROW -> Move.CHARGE; case GARGOYLE -> Move.DIVE; case GRUK -> Move.BUTT;
            case GLOB -> Move.BOUNCE; case BONELING -> Move.SHOVE; case WOLF -> Move.POUNCE;
            case MIMIC -> Move.TRAP; case WEAVER -> Move.WEB; case HOUND -> Move.SHAKE;
            case OGRE -> Move.OGRE; case TROLL -> Move.REGEN; case BULL -> Move.HORNS;
            case WIDOW -> Move.RAZOR; case BASILISK -> Move.STONE; case TOAD -> Move.TONGUE;
            case COLOSSUS -> Move.ROOTS; case TOLLKEEPER -> Move.BELL; case HYDRA -> Move.HYDRA;
            case MANTICORE -> Move.STING; case DRAKE -> Move.WINGS; case HAG -> Move.BRIAR;
            case SALT -> Move.HOOK; case LYNX -> Move.FROST; case MOON -> Move.DUST;
            case SEXTON -> Move.GRAVE; case GUTTER -> Move.LUNGE; case WAX -> Move.FIRE;
            case SKITTER -> Move.SKITTER;
            default -> throw new IllegalArgumentException("No form for "+body.kind);
        };
    }
    String powerName(){
        return body.kind==DRAGON?((Fiend)body).breath.name().toLowerCase(Locale.ROOT)+" breath":skill().title;
    }
    private double breathTime;
    private final List<Mob> spirits=new ArrayList<>();
    private double summonTime;
    boolean dragon(){return body!=null && body.kind==DRAGON;}
    void draw(){
        body.draw(false);
        for(Mob spirit:spirits) spirit.draw(false);
    }
    private void clearMove(){
        spirits.clear(); breathTime=0;
    }
    void control(){
        Game g=p.g;
        p.prompt=Epitaph.called(body)+"  "+(int)Math.ceil(time)+"s   Scroll to change   Attack   Use "+powerName()+(cool>0?" "+(int)Math.ceil(cool)+"s":"");
        if(Key.USE.hit(g.win)) attack(true,false);
        else if(Key.HEAVY.hit(g.win)) attack(false,true);
        else if(Key.ATTACK.held(g.win))attack(false,false);
    }
    // Delayed impacts must belong to the same living player and form.
    private void after(double delay,Runnable action){
        Mob owner=body;
        p.g.later(delay,()->{if(body==owner && !p.a.dead() && p.a.stun()<=0 && p.a.frozen()<=0)action.run();});
    }
    private void pose(String clip,int kind,boolean heavy){
        if(body.q!=null){body.q.kind=kind;body.q.attack=0;}
        if(body.c!=null){body.c.kind=clip.equals("web")?1:0;body.c.attack=0;}
        if(body.f!=null){
            if(clip.equals("weapon")) body.f.press(heavy?2:1);
            else body.f.play("morph",clip.equals("cast")?Style.CASTUP:Wild.way(clip),Motion.ALL,1.15);
        }
    }
    private boolean valid(Mob o){
        return o.foe() && !o.dead() && o.emerging()<=0 && !Tame.own(o) && p.g.mobs.contains(o);
    }
    private boolean clear(Mob o){
        double[] a=p.a.mid(),b=o.mid();
        double x=b[0]-a[0],y=b[1]-a[1],z=b[2]-a[2],d=Math.sqrt(x*x+y*y+z*z);
        return d<.01 || p.g.space.ray(a[0],a[1],a[2],x/d,y/d,z/d,d,false)==null;
    }
    private List<Mob> targets(double reach,double cosine,boolean ranged){
        List<Mob> hit=new ArrayList<>();
        for(Mob o:p.g.mobs){
            double x=o.m.x()-p.a.m.x(),z=o.m.z()-p.a.m.z(),d=Math.hypot(x,z);
            if(d>reach+o.m.w() || x*Math.sin(p.yaw)-z*Math.cos(p.yaw)<cosine*d
                || !valid(o) || (ranged?Math.abs(o.m.y()-p.a.m.y())>reach || !clear(o):!o.reachableFrom(p.a))) continue;
            hit.add(o);
        }
        hit.sort(Comparator.comparingDouble(o->o.dist(p.a)));
        return hit;
    }
    private void strike(Mob o,double damage,double push,boolean magic){
        Actor a=p.a; Game g=p.g;
        double x=o.m.x()-a.m.x(),z=o.m.z()-a.m.z(),d=Math.hypot(x,z)+1e-6;
        Actor.Blow b=new Actor.Blow();
        b.by=a; b.magic=magic; b.damage=damage; b.push=push; b.dx=x/d; b.dz=z/d;
        b.heavy=push>=6; b.fists=!magic;
        o.take(b);
        g.hud.target=o;g.hud.targetT=3;g.hud.hit(false);
        g.fx.burst(Fx.SPARK,7,o.m.x(),o.m.y()+.55*o.m.h(),o.m.z(),.16,2,.09,.25,magic?0xffadf3ee:0xffffcf86,2,0);
    }
    private void contact(Mob o){
        Actor a=p.a;
        switch(body.kind){
            case HAG,TOAD,HYDRA,WEAVER -> o.venom(a,4);
            case SEXTON -> a.hp(Math.min(a.max(),a.hp()+2));
            case SALT,LYNX -> o.frozen(Math.max(o.frozen(),.9));
            case WIDOW -> o.bleeding(Math.max(o.bleeding(),4));
            case WAX,DRAKE -> o.burning(Math.max(o.burning(),2));
            case MIMIC -> o.webbed(Math.max(o.webbed(),.8));
            case MANTICORE -> {if(body.q!=null && body.q.kind==Wild.TAIL)o.venom(a,7);}
            default -> {}
        }
    }
    private void melee(boolean heavy){
        if(body.kind==LICH){
            pose("cast",0,heavy);p.g.magic.cast(heavy?Spell.CHAIN:Spell.BOLT,p.a,p.aimPoint(40),1.12);return;
        }
        int kind=body.q==null?0:heavy && (body.kind==DRAGON || body.kind==HYDRA || body.kind==MANTICORE || body.kind==BASILISK)?Wild.TAIL:Wild.blow(body,1);
        pose(body.kind==TROLL || body.kind==HAG?"rake":"weapon",kind,heavy);
        after(body.q==null?(heavy?.39:.23):Wild.lands(kind),()->{
            for(Mob o:targets(2+body.m.w(),kind==Wild.TAIL?-1:heavy?.12:.50,false)){
                strike(o,(5+body.kind.dmg*.65)*(heavy?1.45:1),heavy?7:3,false);
                contact(o);
                if(!heavy)break;
            }
        });
    }
    void attack(boolean power,boolean heavy){
        Actor a=p.a;Game g=p.g;
        if(a.stun()>0 || a.frozen()>0 || recover>0 || power && cool>0)return;
        recover=power?.87:heavy?1.02:.65;
        g.sound.at(power?"spell_earth":"slice",a.m.x(),a.m.y()+1,a.m.z(),.75,power?.85:1);
        if(!power){melee(heavy);return;}
        cool=4.5;
        Move move=skill();
        switch(move){
            case BREATH -> {
                breathTime=1.8; recover=1.8;
                g.sound.at("breath",a.m.x(),a.m.y()+1,a.m.z(),1,1);
            }
            case WEB,RAZOR -> {
                pose("web",0,false);
                after(.32,()->{
                    List<Mob> close=targets(5,.92,true);
                    double[] origin=a.mid(),to=close.isEmpty() || Math.abs(p.pitch)>.42?p.aimPoint(25):close.getFirst().mid();
                    double x=to[0]-origin[0],y=to[1]-origin[1],z=to[2]-origin[2],t=Math.max(.05,Math.sqrt(x*x+y*y+z*z)/19);
                    g.web(a,origin[0],origin[1],origin[2],x/t,y/t+4.9*t,z/t,move==Move.RAZOR);
                });
            }
            case RAISE,BROOD,BELL -> {
                pose("cast",Wild.CALL,true);
                if(move==Move.BELL){g.sound.at("bell",a.m.x(),a.m.y()+1,a.m.z(),1,.7);impact(move);}
                after(.4,()->summon(move==Move.BROOD?SKITTER:BONELING,move==Move.RAISE?4:3));
            }
            case REGEN -> {
                pose("roar",Wild.CALL,true);
                for(int i=1;i<=5;i++)after(i*.48,()->{
                    if(a.burning()<=0){a.hp(Math.min(a.max(),a.hp()+1.4));g.fx.burst(Fx.STAR,8,a.m.x(),a.m.y()+1,a.m.z(),.5,1,.14,.45,0xff86f087,3,0);}
                });
            }
            case BRIAR,GRAVE -> {
                pose("cast",0,true);
                for(Mob o:targets(move==Move.GRAVE?10:13,.72,true)){
                    double x=o.m.x(),y=o.m.y(),z=o.m.z();
                    g.fx.floor("Magic Circle",x,y+.08,z,1.4,0,.68,move==Move.GRAVE?0xffa695dd:0xff73ae52,3);
                    after(.63,()->{
                        if(!valid(o) || !clear(o) || Math.hypot(o.m.x()-x,o.m.z()-z)>1.5 || Math.abs(o.m.y()-y)>1)return;
                        strike(o,13,0,true);o.webbed(2.8);contact(o);
                        g.fx.burst(Fx.CHUNK,24,x,y+.2,z,.65,4,.13,.64,0xff776941,0,6);
                    });
                }
            }
            case HYDRA -> {
                pose("weapon",Wild.BITE,true);
                for(int i=0;i<3;i++){
                    int head=i;
                    after(.16+.23*i,()->{
                        if(head<2)((Fiend)body).snap[head]=.5;
                        for(Mob o:targets(3.7,.24,false)){strike(o,7,1,false);contact(o);break;}
                    });
                }
            }
            case TONGUE,HOOK -> {
                pose("whip",Wild.BITE,true);
                after(.28,()->{
                    List<Mob> near=targets(move==Move.HOOK?10:8,.94,false);
                    Mob o=near.isEmpty()?null:near.getFirst();
                    ((Fiend)body).morphPull(o);
                    if(o!=null){strike(o,11,0,false);contact(o);o.webbed(1.3);}
                });
            }
            default -> {
                boolean rush=switch(move){case CHARGE,HORNS,DIVE,STING,LUNGE,POUNCE,FROST,BOUNCE,SKITTER -> true;default -> false;};
                String clip=switch(move){case WINGS -> "buffet"; case BUTT,HORNS,SHOVE -> "butt";case SAP -> "cast";default -> rush?"lunge":"slam";};
                pose(clip,rush?Wild.RAM:move==Move.SHAKE?Wild.SHAKE:Wild.STOMP,true);
                if(rush){
                    double speed=move==Move.LUNGE?10:16;
                    a.m.vx(Math.sin(p.yaw)*speed);a.m.vz(-Math.cos(p.yaw)*speed);
                    if(move!=Move.HORNS && move!=Move.CHARGE && move!=Move.LUNGE)a.m.vy(move==Move.DIVE || move==Move.STING?5:3);
                }
                after(rush?.25:.39,()->impact(move));
            }
        }
    }
    private void impact(Move move){
        Actor a=p.a;Game g=p.g;
        boolean ranged=move==Move.STONE || move==Move.DUST || move==Move.SAP || move==Move.BELL;
        boolean ring=switch(move){case ROOTS,OGRE,QUAKE,FIRE,BOUNCE,BELL,DUST -> true;default -> false;};
        int color=switch(move){
            case FIRE -> 0xffff7c24; case STONE -> 0xff9cffe4; case DUST -> 0xffd4ed85;
            case SAP -> 0xffb187fd; case FROST -> 0xff85ddff; case ROOTS -> 0xff8cba56;
            default -> 0xffffc782;
        };
        double range=move==Move.STONE?13:ranged?8:ring?4.5:move==Move.WINGS?6:3.3;
        if(ring)g.fx.floor("Magic Circle",a.m.x(),a.m.y()+.08,a.m.z(),range,p.yaw,.48,color,3);
        g.fx.burst(move==Move.FIRE?g.fx.or("Fire",Fx.SPARK):Fx.PUFF,24,a.m.x(),a.m.y()+.35,a.m.z(),.7,4,.18,.46,color,2,0);
        for(Mob o:targets(range,ring?-1:move==Move.STONE?.8:.18,ranged)){
            strike(o,move==Move.BELL?6:12+body.kind.dmg*.7,move==Move.WINGS?12:ring?7:ranged?0:4,ranged);
            switch(move){
                case SAP -> {p.mana=Math.min(p.maxMana(),p.mana+7);o.stun(1.2);}
                case STONE -> {o.frozen(3.2);g.fx.burst(Fx.STAR,18,o.m.x(),o.m.y()+1,o.m.z(),.3,2,.14,.8,color,4,0);}
                case STING -> o.venom(a,7);
                case DUST -> {o.stun(2.7);o.webbed(2.7);}
                case FROST -> {o.frozen(2);g.magic.snow(o.m.x(),o.m.y()+.4,o.m.z(),1,15);}
                case FIRE -> o.burning(4);
                case TRAP -> {o.webbed(3);o.bleeding(2);}
                case SHAKE -> {o.bleeding(3);o.stun(1);}
                case LUNGE -> {int n=Math.min(2,o.purse());if(n>0 && !o.dead()){o.purse-=n;p.bag.add(new Items.Stack(Items.PESO,n));}}
                case ROOTS -> {o.webbed(2.4);o.m.vy(5);}
                case BOUNCE -> {o.webbed(1.4);o.m.vy(6);}
                case CHARGE,HORNS -> {o.m.vy(4);o.stun(1.6);}
                case WINGS -> o.m.vy(5);
                case SKITTER -> o.bleeding(2);
                case DIVE,QUAKE,OGRE -> {o.stun(1.4);o.m.vy(6);}
                default -> o.stun(1);
            }
        }
    }
    // Short-lived spectral allies have no loot, save entries or independent AI.
    private void summon(Actor.Kind kind,int number){
        spirits.clear();summonTime=2.8;
        Actor a=p.a;
        for(int i=0;i<number;i++){
            double angle=p.yaw+Math.PI*2*i/number;
            double x=a.m.x()+Math.sin(angle)*1.3,z=a.m.z()-Math.cos(angle)*1.3;
            if(p.g.world.solidAt(x,a.m.y()+.6,z)){x=a.m.x();z=a.m.z();}
            Mob s=Mob.of(p.g,kind,x,a.m.y(),z);
            s.ghost=2;s.vis(.8);s.scale(s.scale() * .75);s.cool(0);spirits.add(s);
            s.animate(.016);
        }
    }
    private void allies(double dt){
        if(spirits.isEmpty())return;
        if((summonTime-=dt)<=0){spirits.clear();return;}
        int i=0;
        List<Mob> near=targets(10,-1,false);
        for(Mob s:spirits){
            if(!near.isEmpty()){
                Mob o=near.get(i++%near.size());
                double x=o.m.x()-s.m.x(),z=o.m.z()-s.m.z(),d=Math.hypot(x,z)+1e-6;
                s.yaw(Math.atan2(x,z));
                if(d>1.1){
                    double step=Math.min(dt*7,d-1);
                    if(p.g.space.ray(s.m.x(),s.m.y()+.6,s.m.z(),x/d,0,z/d,step+.1,false)==null){
                        s.m.x(s.m.x() + step*x/d);s.m.z(s.m.z() + step*z/d);
                    }
                }else if(s.cool()<=0 && valid(o) && o.reachableFrom(s)){
                    if(s.f!=null)s.f.press(1);
                    if(s.c!=null)s.c.attack=0;
                    strike(o,6,1,true);
                    s.cool(.8);
                }
            }
            s.cool(Math.max(0,s.cool()-dt));s.animate(dt);
        }
    }
}
