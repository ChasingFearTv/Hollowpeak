package hp;
import java.io.*;
import java.util.*;
import engine.anim.*;
import engine.gfx.Bodies;
import static hp.Actor.Kind.*;

// Export the original sculpted meshes and sample the Java gait solver in phase space.
public class Animals {
 static void mesh(DataOutputStream o,Bodies.Mesh m)throws IOException{
  o.writeInt(m.v.length/9);o.writeInt(m.i.length);
  for(int i=0;i<m.v.length;i+=9)for(int j=0;j<7;j++)o.writeInt(m.v[i+j]);
  for(int x:m.i)o.writeInt(x);
 }
 static Bodies.Mesh armed(Bodies.Mesh body,Bodies.Mesh weapon,int bone){
  if(weapon==null)return body;
  int[] v=Arrays.copyOf(body.v,body.v.length+weapon.v.length);
  int[] indices=Arrays.copyOf(body.i,body.i.length+weapon.i.length);
  System.arraycopy(weapon.v,0,v,body.v.length,weapon.v.length);
  for(int i=body.v.length;i<v.length;i+=9){v[i+5]=bone;v[i+6]=255;}
  for(int i=0;i<weapon.i.length;i++)indices[body.i.length+i]=body.v.length/9+weapon.i[i];
  return new Bodies.Mesh(v,indices,bone+1);
 }
 static class Choice extends Random{
  int n=1,i;
  public int nextInt(int bound){n=bound;return i;}
 }
 public static void main(String[] args)throws Exception{
  var cast=new Cast(new engine.core.Jobs(5));
  var kinds=new ArrayList<Actor.Kind>();
  for(var k:new Actor.Kind[]{SHEEP,BOAR,DEER,COW,PIG,RABBIT,HORSE,DONKEY,CAMEL,WOLF,BEAR,CAT,GATOR,HEN,GRUK,BONELING,GLOB}){
   var m=cast.all.get(k.model);
   if(m!=null)kinds.add(k);else System.out.println("Other rig "+k);
  }
  try(var o=new DataOutputStream(new BufferedOutputStream(new FileOutputStream("native/target/animals.hp1")))){
   o.writeBytes("HPA2");o.writeInt(kinds.size());
   for(var k:kinds){
    var m=cast.get(k.model);
    System.out.println(k+" "+m.rig.size()+" bones");
    o.writeInt(k.ordinal());o.writeInt(k.name().length());o.writeBytes(k.name());
    for(double v:new double[]{k.hp,k.walk,k.run,k.dmg,k.w,k.h})o.writeFloat((float)v);
    o.writeInt(k.drops.length);for(int v:k.drops)o.writeInt(v);
    var r=new Choice();o.writeInt(Wilds.herd(k,r));o.writeInt(r.n);
    var tool=k==GRUK?new Items.Tool(Items.Type.AXE,1,0,0):k==BONELING?new Items.Tool(Items.Type.SWORD,1,0,0):null;
    var held=tool==null?null:Gear.weapon(tool).mesh;
    mesh(o,armed(m.near,held,m.rig.size()));mesh(o,armed(m.far==null?m.near:m.far,held,m.rig.size()));
    o.writeInt(m.rig.size()+(held==null?0:1));
    var weapon=tool==null?null:tool.weapon;
    var attack=weapon==null?null:weapon.style().light[0];
    double tempo=weapon==null?1:weapon.speed*weapon.style().speed;
    o.writeFloat((float)(attack==null?0:attack.from/tempo));
    o.writeFloat((float)(attack==null?0:attack.cancel/tempo));
    o.writeFloat((float)(attack==null?1:attack.damage));
    for(int clip=0;clip<10;clip++){
     double speed=clip==1?k.walk:clip==2?k.run:0;
     if(m.quad==null){special(o,m,k,clip,speed,weapon);continue;}
     double leg=m.quad.leg,v=speed/Math.sqrt(leg/.56);
     double cycle=speed==0?Math.PI*2/1.8:Math.max(1/3.6,leg*(1.5+ss(1.6,2.6,v)+2.4*ss(4,5.6,v))*m.quad.stride/speed);
     if(clip>=4)cycle=1;
     o.writeFloat((float)cycle);
     for(int frame=0;frame<32;frame++){
      Pose pose=new Pose(m.rig);var s=new Quad.State();s.speed=speed;s.phase=frame/32.;s.time=s.phase*cycle;
      var gait=Wild.gait(k);
      s.low=gait.low();s.bob=gait.bob();s.sway=gait.sway();s.wind=gait.wind();s.carry=gait.carry();s.paw=1;
      if(clip==3)s.graze=1;
      if(clip>=4){s.kind=clip-4;s.attack=s.time;}
      m.quad.pose(pose,s,0);pose.solve(0,0,0,Q.id(),m.scale);
      for(float f:pose.matrices(0,0,0,m.scale))o.writeFloat(f);
     }
    }
   }
   for(int b=0;b<256;b++)for(int mode=0;mode<3;mode++){
    Choice r=new Choice();pick(b,mode,r);o.writeInt(r.n);
    for(int i=0;i<r.n;i++){r.i=i;o.writeInt(kinds.indexOf(pick(b,mode,r)));}
   }
  }
 }
 static void special(DataOutputStream o,Cast.Model m,Actor.Kind kind,int clip,double speed,engine.combat.Weapon w)throws IOException{
  double cycle=speed==0?Math.PI*2/2.6:(1.05+2*Motion.ss(.8,6,speed))/speed;
  if(kind==HEN&&speed>0)cycle=2*Math.PI/(speed*5.2*1.7);
  if(clip>=4)cycle=1;
  o.writeFloat((float)cycle);
  for(int i=0;i<32;i++){
   double u=i/32.,t=u*cycle;Pose p=new Pose(m.rig);
   if(w!=null){
    var travel=new Motion.Travel();travel.forward=speed;travel.phase=u;travel.time=t;travel.ground=true;travel.full=true;
    var style=w.style();double[] c=Motion.rest();
    Motion.travel(travel,style.ready,c);
    if(clip>=4){var a=style.light[0];a.clip.at(Math.min(t*w.speed*style.speed,a.clip.length),c);}
    Motion.solve(p,c,w.kind.grip,null,null);
   }else if(kind==HEN){
    double wave=Math.sin(u*Math.PI*2),on=Math.min(1,speed*2),peck=clip==3?1:0;
    p.root[1]=Math.abs(wave)*.012*on-peck*.02;
    p.set("hips",peck*.55+.05*on,0,wave*.1*on);
    double bob=Math.sin(u*4*Math.PI)*.16*on;
    p.set("neck",bob+peck*(.9+Math.sin(t*16)*.18),Math.sin(t*1.3)*.5*(1-on)*(1-peck),0);
    p.set("head",-bob*.8,Math.signum(Math.sin(t*2.1))*.4*(1-peck),0);
    p.set("legL",wave*.75*on,0,0);p.set("legR",-wave*.75*on,0,0);
    double fl=speed>2.4?.8+Math.sin(t*34)*.7:0;p.set("wingL",0,0,fl);p.set("wingR",0,0,-fl);
   }else{
    double wob=Math.sin(t*3.1)*.05;p.set("mid",0,0,wob);p.set("top",Math.sin(t*2.3)*.08,0,wob*2);
   }
   p.solve(0,0,0,Q.id(),m.scale);
   if(kind==GLOB){
    double squash=1+Math.sin(t*2.6)*.05,wd=1/Math.sqrt(squash);
    p.stretch=new double[p.q.length][3];for(int j=0;j<p.q.length;j++){p.stretch[j]=new double[]{wd,squash,wd};p.wp[j][1]*=squash;}
   }
   for(float f:p.matrices(0,0,0,m.scale))o.writeFloat(f);
   if(w!=null){
    double[] grip=p.grip(0,m.scale);
    float[] mat=new float[12];
    Pose.put(mat,0,p.held(0),grip[0],grip[1],grip[2],0,0,0,1,1,1);
    for(float f:mat)o.writeFloat(f);
   }
  }
 }
 static Actor.Kind pick(int b,int mode,Random r){return mode==2?Wilds.hunter(b,r):Wilds.grazer(b,mode==1,r);}
 static double ss(double a,double b,double x){double u=Math.clamp((x-a)/(b-a),0,1);return u*u*(3-2*u);}
}
