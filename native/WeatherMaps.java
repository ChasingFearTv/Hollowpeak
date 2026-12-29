package hp;
import engine.gfx.Paint;
import java.io.*;
import java.util.stream.IntStream;
import static engine.gfx.Paint.*;
// Exactly the two channels used by cloudlib.glsl and Paint.paint red mips.
public class WeatherMaps{
 static byte b(float v){return (byte)(v<=0?0:v>=1?255:(int)(v*255));}
 public static void main(String[] args)throws Exception{
  try(var o=new DataOutputStream(new BufferedOutputStream(new FileOutputStream("native/target/clouds.hp1")))){
   byte[] map=new byte[512*512];
   IntStream.range(0,512).parallel().forEach(y->{for(int x=0;x<512;x++)
    map[y*512+x]=b(.5f+Paint.fbm2(x/512f,y/512f,4,4,5,1)*1.15f);});
   o.write(map);byte[] prev=map;
   for(int n=256;n>0;n/=2){
    byte[] next=new byte[n*n];for(int i=0;i<next.length;i++){
     int p=2*(i%n)+4*n*(i/n);next[i]=(byte)(((prev[p]&255)+(prev[p+1]&255)+(prev[p+2*n]&255)+(prev[p+2*n+1]&255)+2)/4);
    }o.write(next);prev=next;
   }
   int N=64;byte[] data=new byte[N*N*N*2];
   IntStream.range(0,N).parallel().forEach(z->{for(int y=0;y<N;y++)for(int x=0;x<N;x++){
    float u=x/(float)N,v=y/(float)N,w=z/(float)N,a=1-worley(u*5,v*5,w*5,5,3,true)[0],c=1-worley(u*10,v*10,w*10,10,9,true)[0],e=1-worley(u*20,v*20,w*20,20,15,true)[0],q=.5f+perlin(u*4,v*4,w*4,4,4,4,5)*.8f;
    int i=(x+N*(y+N*z))*2;data[i]=b(a*.55f+c*.25f+q*.3f);data[i+1]=b(c*.6f+e*.4f);
   }});o.write(data);
  }
  for(int seed:new int[]{5,1337,-37})System.out.println(new Noise(seed).n2(.32*2.3,17.3));
 }
}
