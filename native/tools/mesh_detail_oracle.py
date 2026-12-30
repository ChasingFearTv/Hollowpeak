#!/usr/bin/env python3
"""Extract unmodified Java mesh-detail methods and generate deterministic fixtures.
Run with --write only when intentionally updating the reference; otherwise compare.
Synthetic geometry exercises original packing, rejected tufts, RNG and tile seams.
"""
from pathlib import Path
import subprocess, tempfile, sys
root=Path(__file__).resolve().parents[2]
mesh=(root/'src/hp/Mesher.java').read_text()
writer=(root/'src/engine/gfx/MeshWriter.java').read_text()
noise=(root/'src/hp/Noise.java').read_text()
chunk=(root/'src/hp/Chunk.java').read_text()
def method(text, signature):
    start=text.index(signature); a=text.index('{',start); depth=1; b=a+1
    while depth:
        depth+=(text[b]=='{')-(text[b]=='}'); b+=1
    return text[start:b]
leaf='\n'.join(l.strip() for l in mesh.splitlines() if 'shuffled so distant chunks' in l or 'for (int i = l.n / 5 - 1;' in l)
water=next(l.strip() for l in mesh.splitlines() if 'float lv = LV[d] = ck[k].surface(q)' in l)
java='''import java.util.*;
public class DetailOracle {
 static final int H=512,SEA=114,WATER=30,CS=32,RS=64,TUFTS=14;
 static boolean CUBIC;
 static class Noise {'''+method(noise,'public static final class Rng')+'''}
 static class Chunk {int cx,cz; short[] blocks=new short[32*32*H],level=new short[1024]; byte[] flowX=new byte[1024],flowZ=new byte[1024],foam=new byte[1024]; short[] t(){return blocks;} '''+method(chunk,'float surface(int i)')+'''}
 static class Buf {int[] a=new int[0];int n;void need(int k){if(n+k>a.length)a=Arrays.copyOf(a,n+k);}}
 Buf v=new Buf(),gq=new Buf(),g=new Buf(),l=new Buf(); float[] vf; float scale=1024; static final int YS=120;
 '''+'\n'.join(method(writer,s) for s in ('protected static int s8(', 'protected int pxy(', 'protected int pz('))+ '\n'+method(mesh,'private static int mixc(')+'\n'+method(mesh,'private void grass(')+'''
 void leaves(Chunk me){'''+leaf+'''}
 static long hash(int[] a,int n){long h=0xcbf29ce484222325L;for(int i=0;i<n;i++)h=(h^Integer.toUnsignedLong(a[i]))*0x100000001b3L;return h;}
 void fixture(int cx,int cz,boolean cubic,int count){
  CUBIC=cubic; Chunk me=new Chunk();me.cx=cx;me.cz=cz;
  v.a=new int[count*4*7];vf=new float[count*4*6];gq.a=new int[count*4];gq.n=gq.a.length;g.n=0;l.a=new int[count*5];l.n=l.a.length;
  for(int i=0;i<count*4;i++){int q=i/4,k=i%4;float[] p={q%32+new float[]{0,0,1,1}[k],1+q%480+k/16f,q/32+new float[]{0,1,1,0}[k],(k-2)/4f,q%5==0?.25f:.875f,(2-k)/8f};System.arraycopy(p,0,vf,i*6,6);v.a[i*7+2]=i*0x12345&0xffffff;v.a[i*7+3]=q%7==0?80:200+k;v.a[i*7+4]=i*0x1234567^0xff000000;gq.a[i]=i;}
  for(int i=0;i<l.n;i++)l.a[i]=i;
  grass(me);leaves(me);System.out.printf("%d %d %d %d %d %016x %016x%n",cx,cz,cubic?1:0,count,g.n,hash(g.a,g.n),hash(l.a,l.n));
 }
 void water(){
  Chunk[] ck=new Chunk[9];for(int tile=0;tile<9;tile++){Chunk c=ck[tile]=new Chunk();for(int q=0;q<1024;q++)switch((q+tile)%4){case 0:c.level[q]=(short)(6400+tile*64+q%31);c.flowX[q]=(byte)(-32+tile);c.flowZ[q]=(byte)(16-q%17);c.foam[q]=(byte)(q+tile*19);break;case 1:c.blocks[q*H+SEA-1]=(short)(30|256);break;case 2:c.blocks[q*H+SEA-1]=30;c.blocks[q*H+SEA]=30;break;default:c.level[q]=-1;}}
  float[] LV=new float[4096],FX=LV.clone(),FZ=LV.clone(),FO=LV.clone();
  for(int k=0;k<9;k++){int kx=k%3,kz=k/3,x0=kx==0?16:0,xn=kx==1?32:16,z0=kz==0?16:0,zn=kz==1?32:16,dx=kx==0?0:kx==1?16:48,dz=kz==0?0:kz==1?16:48;
  '''+water+'''}
  int[] words=new int[16384];int i=0;for(float[] a:new float[][]{LV,FX,FZ,FO})for(float x:a)words[i++]=Float.floatToRawIntBits(x);System.out.printf("water %016x%n",hash(words,words.length));
 }
 public static void main(String[] args){DetailOracle o=new DetailOracle();for(int[] p:new int[][]{{0,0},{1,-1},{-7,123},{100000,-200000},{Integer.MAX_VALUE,Integer.MIN_VALUE},{-1234567,7654321}})for(boolean cubic:new boolean[]{false,true})for(int n:new int[]{0,1,8,128,1024})o.fixture(p[0],p[1],cubic,n);o.water();}
}
'''
with tempfile.TemporaryDirectory() as d:
    p=Path(d)/'DetailOracle.java';p.write_text(java)
    subprocess.run(['javac',str(p)],check=True)
    lines=subprocess.check_output(['java','-cp',d,'DetailOracle'],text=True).splitlines()
fixtures='\n'.join(lines[:-1])+'\n'; water_hash=lines[-1].split()[1]+'\n'
for name,data in [('mesh_detail_fixtures.txt',fixtures),('mesh_water_fixture.txt',water_hash)]:
    p=Path(__file__).with_name(name)
    if '--write' in sys.argv: p.write_text(data)
    else: assert p.read_text()==data,name
print(f'Original Java detail fixtures: {len(lines)-1} grass and leaf cases, 4096 water columns / 16384 float words; exact hashes reproduced')
