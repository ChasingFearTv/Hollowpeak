#!/usr/bin/env python3
"""Execute extracted original Live/Furniture methods on synthetic chunks.
The full real-table comparison is MeshOutputCheck.java in the Windows gate.
This small local oracle checks the exact inputs used by mesh_output.rs tests.
"""
from pathlib import Path
import subprocess, tempfile, re
root=Path(__file__).resolve().parents[2]
live=(root/'native/Live.java').read_text()
furn=(root/'src/hp/Furniture.java').read_text()
def method(text, signature):
    start=text.index(signature); a=text.index('{',start); depth=1; b=a+1
    while depth:
        depth+=(text[b]=='{')-(text[b]=='}'); b+=1
    return text[start:b]
methods='\n'.join(method(live,s) for s in ('void resolveOriginal(', 'int[] instancesOriginal('))
helpers='\n'.join(method(furn,s) for s in ('static int[] find(', 'private static boolean reed(', 'private static int front(', 'private static boolean free(', 'private static boolean solid('))
java='''import java.util.*;
public class OutputOracle {
 static final int H=512,HB=9,AIR=0,WATER=30,GLASS=81,DOOR=110,BED=111,K_FIX=7,K_CUBE=6,LANTERN=108;
 static final int[] KIND=new int[256]; static final boolean[] FOP=new boolean[65536];
 static class Chunk {int cx,cz;short[] t=new short[32*32*H];Chunk(int x,int z){cx=x;cz=z;}short[] t(){return t;}static int idx(int x,int y,int z){return y+H*(x+32*z);}}
 static class Props {static final int TABLE=131,REEDWALL=196,RUG=149;static boolean is(int id){return id==131||id==132;}static int side(int v){return v>>8&3;}static int turns(int s){return new int[]{1,3,2,0}[s];}static double top(int id){return id==131?.86:0;}}
 static class Openings {static boolean window(int v){return true;}}
 static class Grounds {static int of(int id){return id==3?4:0;}}
 static class MeshData {int[] v,l;}
 static class Furniture {static boolean any=true;static boolean[] OWN=new boolean[256];
 '''+helpers+'''}
 byte[] mapping=new byte[144];
 '''+methods+'''
 public static void main(String[] args){
  OutputOracle o=new OutputOracle();for(int i=0;i<144;i++)o.mapping[i]=(byte)(143-i);
  Chunk[] a=new Chunk[9];for(int i=0;i<9;i++)a[i]=new Chunk(-2+i%3,1+i/3);
  a[3].t[10+H*(31+32*4)]=3;a[4].t[9+H*(4+32*4)]=30;a[4].t[8+H*(4+32*4)]=3;
  MeshData m=new MeshData();m.v=new int[]{10*120<<16|3*1024,8*1024,0,0,0,0,0,10*120<<16|8*1024,7<<16|8*1024|5<<24,0,0,0,0,0};m.l=new int[]{0,0,3<<24|42,0,0};
  o.resolveOriginal(m,a);if((m.v[1]>>>24)!=11||m.v[10]!=2||(m.v[8]>>>24)!=138||m.l[2]!=(140<<24|42))throw new AssertionError();
  for(Chunk c:a)Arrays.fill(c.t,(short)0);
  a[4].t[0]=131;a[4].t[1]=132|3<<8;a[4].t[H]=100;a[3].t[H*31]=3;FOP[3]=true;
  Furniture.OWN[131]=Furniture.OWN[132]=Furniture.OWN[100]=true;
  short[] light=new short[32*32*H];Arrays.fill(light,(short)42);
  int[] out=o.instancesOriginal(a,light);
  if(out.length!=18||out[0]!=131||out[6]!=132||out[12]!=100||out[8]!=Float.floatToIntBits(1f+(.86f-1))||out[10]!=0||out[1]!=Float.floatToIntBits(-31.5f)||out[5]!=42)throw new AssertionError();
  int[] expected={3,1,0,3,3,3,3,3,2,2,2,2,1,1,0,3};
  int[][] dirs={{15,16},{17,16},{16,15},{16,17}};
  for(int mask=0;mask<16;mask++){
    for(int k=0;k<4;k++)a[4].t[10+H*(dirs[k][0]+32*dirs[k][1])]=(short)((mask&(1<<k))!=0?3:0);
    if(Furniture.front(a,16,10,16)!=expected[mask])throw new AssertionError("front "+mask);
  }
  System.out.println("Original Java extracted mesh output: 2 vertices, 1 leaf, 3 ordered furniture instances and 16 facing cases match fixture expectations");
 }
}
'''
with tempfile.TemporaryDirectory() as d:
    p=Path(d)/'OutputOracle.java';p.write_text(java)
    subprocess.run(['javac',str(p)],check=True)
    subprocess.run(['java','-cp',d,'OutputOracle'],check=True)
