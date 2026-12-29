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
 static class Choice extends Random{
  int n=1,i;
  public int nextInt(int bound){n=bound;return i;}
 }
 public static void main(String[] args)throws Exception{
  var cast=new Cast(new engine.core.Jobs(5));
  var kinds=new ArrayList<Actor.Kind>();
  for(var k:new Actor.Kind[]{SHEEP,BOAR,DEER,COW,PIG,RABBIT,HORSE,DONKEY,CAMEL,WOLF,BEAR,CAT,GATOR,HEN}){
   var m=cast.all.get(k.model);
   if(m!=null&&m.quad!=null)kinds.add(k);else System.out.println("Other rig "+k);
  }
  try(var o=new DataOutputStream(new BufferedOutputStream(new FileOutputStream("native/target/animals.hp1")))){
   o.writeBytes("HPA1");o.writeInt(kinds.size());
   for(var k:kinds){
    var m=cast.get(k.model);
    System.out.println(k+" "+m.rig.size()+" bones");
    o.writeInt(k.ordinal());o.writeInt(k.name().length());o.writeBytes(k.name());
    for(double v:new double[]{k.hp,k.walk,k.run,k.dmg,k.w,k.h})o.writeFloat((float)v);
    o.writeInt(k.drops.length);for(int v:k.drops)o.writeInt(v);
    var r=new Choice();o.writeInt(Wilds.herd(k,r));o.writeInt(r.n);
    mesh(o,m.near);mesh(o,m.far==null?m.near:m.far);
    o.writeInt(m.rig.size());
    for(double speed:new double[]{0,k.walk,k.run}){
     double leg=m.quad.leg,v=speed/Math.sqrt(leg/.56);
     double cycle=speed==0?Math.PI*2/1.8:Math.max(1/3.6,leg*(1.5+ss(1.6,2.6,v)+2.4*ss(4,5.6,v))*m.quad.stride/speed);
     o.writeFloat((float)cycle);
     for(int frame=0;frame<32;frame++){
      Pose pose=new Pose(m.rig);var s=new Quad.State();s.speed=speed;s.phase=frame/32.;s.time=s.phase*cycle;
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
 static Actor.Kind pick(int b,int mode,Random r){return mode==2?Wilds.hunter(b,r):Wilds.grazer(b,mode==1,r);}
 static double ss(double a,double b,double x){double u=Math.clamp((x-a)/(b-a),0,1);return u*u*(3-2*u);}
}
