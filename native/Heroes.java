package hp;
import engine.anim.*;
import engine.combat.*;
import engine.gfx.Bodies;
import java.io.*;
import java.util.*;
import java.util.function.Supplier;

/** Player.starter and Figure layers, preserved in hero rig space. */
public class Heroes {
 static Cast.Model await(Supplier<Cast.Model> load)throws Exception{
  for(int i=0;i<12000;i++){var m=load.get();if(m!=null)return m;Thread.sleep(5);}
  throw new IOException("Cast part unavailable");
 }
 static void layer(DataOutputStream out,Cast.Model m,int a,int b,int c,int hide,int dye)throws IOException{
  var src=m.near;
  int[] v=src.v.clone();int[] idx=new int[src.i.length];int n=0;
  for(int i=0;i<src.i.length;i+=3){
   int flags=v[src.i[i]*9+7];
   if((flags>>5&31)!=0||hide!=-1&&(hide>>(flags>>12&15)&1)!=0)continue;
   for(int j=0;j<3;j++)idx[n++]=src.i[i+j];
  }
  for(int i=0;i<v.length;i+=9){
   int tint=v[i+7]>>10&3;
   int material=v[i+7]>>16&255;
   if(material>=21&&material<=24){
    v[i+4]=switch(material){case 21->0xffffff;case 22->0x433326;case 23->0x25191c;default->0x393f8a;};
    tint=material==21?1:0;
   }
   int color=tint==1?a:tint==2?b:tint==3?c:0xffffff;
   int value=tint==1?dye<<24:0;
   if(hide==-1)value|=(v[i+7]>>12&15)<<26;
   for(int j=0;j<3;j++){
    int channel=(v[i+4]>>8*j&255)*(color>>(16-j*8)&255)/255;
    value|=channel<<(8*j);
   }
   v[i+4]=value;
  }
  Animals.mesh(out,new Bodies.Mesh(v,Arrays.copyOf(idx,n),m.rig.size()));
 }
 public static void main(String[] args)throws Exception{
  Cast cast=new Cast(new engine.core.Jobs(5));
  try(var out=new DataOutputStream(new BufferedOutputStream(new FileOutputStream("native/target/hero.hp1")))){
   out.writeBytes("HPH2");
   for(int[] colors:new int[][]{Person.SKINS,Person.HAIRS}){out.writeInt(colors.length);for(int rgb:colors)out.writeInt(rgb);}
   for(boolean female:new boolean[]{true,false}){
    Person p=new Person();p.female=female;
    var m=await(()->cast.part("body",p));
    var under=await(()->cast.part("under",p));
    int[] made={-1,0,1,2,1,-1},dyes={0,0x2f8a94,0x5e4c3e,-1,0xa83a32,-1};
    int hide=0;
    for(int i=1;i<=4;i++){
     Wear w=new Wear(Wear.Slot.values()[i],made[i],i==4?Rarity.UNCOMMON:Rarity.COMMON,Wear.Boon.NONE);
     w.dye=dyes[i];hide|=Dress.hides(w);
     var garment=await(()->cast.wearable(0,w,!female));
     layer(out,garment,w.color(),w.trim(),w.glow(),0,0);
    }
    layer(out,m,0xffffff,p.underColor,p.ink,-1,1);
    layer(out,under,p.underColor,p.underColor,0,-1,0);
    for(int hair=0;hair<15;hair++){
     p.hair=hair;var h=await(()->cast.part("hair",p));
     layer(out,h,0xffffff,p.metal,p.skin,-1,2);
    }
    for(int slot=0;slot<5;slot++)for(int j=0;j<Materials.GUARDS.length&&!Tree.lastGuard(j);j++){
      var wear=new Wear(Wear.Slot.values()[slot],j,Rarity.COMMON,Wear.Boon.NONE);
      var garment=await(()->cast.wearable(0,wear,!female));
      out.writeInt(40000+64*slot+j);
      layer(out,garment,wear.color(),wear.trim(),wear.glow(),0,0);
    }
    out.writeInt(0);
    System.out.println("Hero "+female+" bones "+m.rig.size());
    out.writeInt(m.rig.size());
    var w=new Weapon("Fists",Weapon.Kind.FISTS,3);
    for(int clip=0;clip<5;clip++){
     double speed=clip==1?4.4:clip==2?6.9*1.12:0;
     double cycle=speed==0?2.6:(1.05+2*Motion.ss(.8,6,speed))/speed;
     if(clip==4)cycle=w.style().light[0].clip.length/(w.speed*w.style().speed);
     out.writeFloat((float)cycle);
     for(int i=0;i<32;i++){
      double u=i/32.;Pose pose=new Pose(m.rig);p.into(pose);
      var t=new Motion.Travel();t.forward=speed;t.phase=u;t.time=u*cycle;t.ground=clip!=3;t.steady=true;
      double[] c=Motion.rest();Motion.travel(t,w.style().ready,c);
      if(clip==4){var a=w.style().light[0];a.clip.at(u*a.clip.length,c);}
      Motion.solve(pose,c,0,null,null);pose.solve(0,0,0,Q.id(),m.scale);
      for(float f:pose.matrices(0,0,0,m.scale))out.writeFloat(f);
     }
    }
   }
  }
 }
}
