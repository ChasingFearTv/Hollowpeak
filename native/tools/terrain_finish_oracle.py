#!/usr/bin/env python3
"""Independent fixture digests from original Java Gen/Chunk/Noise source."""
from pathlib import Path
import re, subprocess, tempfile
ROOT=Path(__file__).resolve().parents[2]
gen=(ROOT/'src/hp/Gen.java').read_text()
noise=(ROOT/'src/hp/Noise.java').read_text()
blocks=(ROOT/'src/hp/Blocks.java').read_text()
chunk=(ROOT/'src/hp/Chunk.java').read_text()

def between(s,a,b):
    assert s.count(a)==1 and s.count(b)==1,(a,b)
    return s[s.index(a):s.index(b)]
ore=between(gen,'        Rng R = new Rng((int) (N.hash(ck.cx, ck.cz, 5)','        if(S.frontier) Frontier.dress').replace('new Rng((int) (N.hash(ck.cx, ck.cz, 5) * 4294967296.0))','new Rng(seed)')
helpers=between(gen,'    private void ore(short[] T, Rng R,','    private void features(Chunk ck,')
seal=between(gen,'        if (hold != null) for (int z = 0;','        ck.falls = Isles.falls')
rng=between(noise,'    public static final class Rng {','    public Noise(int seed)')
pack=between(chunk,'    byte[] pack() {','    synchronized void cool(')
ids='GRASS DIRT STONE REDROCK SLATE MOSS COAL COPPER IRON GOLD RUBY SAPPHIRE DIAMOND LUMINITE AMBER NIGHTGLASS EMBERITE FROSTSTEEL MOONSILVER STARMETAL PESO_ORE PESO_DEEP'.split()
constants=','.join(n+'='+re.search(r'\b'+n+r'\s*=\s*(\d+)',blocks)[1] for n in ids)
code='''import java.util.*;
public class FinishOracle {
static final int CS=32,H=512,W=34,SEA=114,VOX=CS*CS*H,GLADE=18,PLACED=0x8000,K_AIR=0,K_SMOOTH=1;
static final int '''+constants+''';
static final byte[] KIND=new byte[256];
static {Arrays.fill(KIND,1,30,(byte)1); Arrays.fill(KIND,120,128,(byte)1); KIND[80]=6;}
static final class Col {double wl,fall,wd,T;int bio;}
static final class C {short[] level=new short[1024];}
short[] T=new short[VOX], light; byte[] D=new byte[VOX];
'''+rng+helpers+pack+re.search(r'public static boolean smooth\(int v\) \{[^}]+\}',blocks)[0]+'''
static long mix(long h,long v){return (h^v)*0x100000001b3L;}
long hash(){long h=0xcbf29ce484222325L;for(short v:T)h=mix(h,v&65535);for(byte v:D)h=mix(h,v&255);return h;}
long oreCase(int test){
  int[] materials={STONE,SLATE,REDROCK,MOSS,0,GRASS,0x8003};
  for(int i=0;i<T.length;i++)T[i]=(short)materials[(i/29+i/512+test)%materials.length];
  int wn=test==0?0:test==1?12:test==2?13:test==3?8192:128;
  int[] walls=new int[wn];for(int i=0;i<wn;i++)walls[i]=(i*7919+test*37)%VOX;
  int seed=test%2==0?Integer.MAX_VALUE-test:Integer.MIN_VALUE+test;
  Col[] cols=new Col[W*W];Col m=cols[17+17*W]=new Col();
  m.wd=(test&1)!=0?.4:0;m.T=(test&2)!=0?-.5:0;m.bio=(test&4)!=0?GLADE:0;
  List<Integer> chs=List.of();double mh=(test&8)!=0?350:300;
'''+ore+'''return hash();}
long bankCase(int test){
  C ck=new C();Col[] cols=new Col[W*W];int[] hold=new int[1024];
  for(int i=0;i<cols.length;i++){Col o=cols[i]=new Col();o.wl=(i+test)%4==0?-1:114+(i*7+test)%15/4.;o.fall=(i+test)%7==0?1:0;}
  int[] types={GRASS,STONE,0x8003,80,0,SLATE};
  for(int c=0;c<1024;c++){ck.level[c]=(short)((c+test)%5==0?123:0);int top=110+(c+test)%5;Arrays.fill(T,c*H,c*H+top,(short)types[(c+test)%6]);}
'''+seal+'''return hash();}
long packCase(int test){
  for(int i=0;i<VOX;i++){int k=test==0?0:test==1?i:test==2?i/128:i/16384;T[i]=(short)(k*7919);D[i]=(byte)(k*31);}
  byte[] b=pack();long h=0xcbf29ce484222325L;for(byte v:b)h=mix(h,v&255);return mix(h,b.length);}
public static void main(String[] args){for(int i=0;i<16;i++)System.out.printf("%016x%n",new FinishOracle().oreCase(i));for(int i=0;i<4;i++)System.out.printf("%016x%n",new FinishOracle().bankCase(i));for(int i=0;i<4;i++)System.out.printf("%016x%n",new FinishOracle().packCase(i));}
}
'''
with tempfile.TemporaryDirectory() as d:
    p=Path(d)/'FinishOracle.java';p.write_text(code)
    subprocess.run(['javac',str(p)],check=True)
    result=subprocess.check_output(['java','-cp',d,'FinishOracle'],text=True).splitlines()
assert len(result)==24
for label,values in [('ORES',result[:16]),('BANKS',result[16:20]),('PACK',result[20:])]:
    print(label,', '.join('0x'+v+'u64' for v in values))
    rust=(ROOT/'native/src/terrain_finish.rs').read_text()
    if 'JAVA_ORE_HASHES' in rust:
        assert all('0x'+v+'u64' in rust for v in values),label
