#!/usr/bin/env python3
"""Generate/reproduce independent Gen.land and Planet.coast reference fixtures.
Uses the actual Noise, Lands, Planet classes; only unused Chunk.key and Gen
construction are isolated from the full game. No art or runtime dependencies.
"""
from pathlib import Path
import re, subprocess, tempfile, sys
root=Path(__file__).resolve().parents[2]
hp=root/'src/hp'; gen=(hp/'Gen.java').read_text()
arrays='\n'.join(re.search(r'private static final '+typ+r' '+name+r' = \{.*?\};',gen,re.S)[0] for typ,name in [(r'double\[\]\[\]','BIO'),(r'int\[\]','ID'),(r'double\[\]\[\]','SHAPE')])
crest=re.search(r'private static double crest\([^\n]+',gen)[0]
land=gen[gen.index('    Col land(double x, double z, Col o)'):gen.index('    double over(double x, double y, double z)')]
code='''package hp;
import static hp.Noise.*;
public final class BaseOracle {
static final int SEA=114;
'''+arrays+'''\n'''+crest+'''
static final class Col { double h,mm,T,Hu,V,wd,land,river,r,g,b,tree; int bio,surfaceBio; }
static final class Shared {final Planet planet; final Lands style; final boolean frontier; Shared(Noise n,Lands style,boolean frontier){planet=new Planet(n);this.style=style;this.frontier=frontier;} }
final Shared S; final Noise N; final double[] w=new double[BIO.length];
BaseOracle(int seed,Lands style,boolean frontier){N=new Noise(seed);S=new Shared(N,style,frontier);}
'''+land+'''
static void emit(int seed,int style,boolean frontier,double x,double z,Col o){
 System.out.print(seed+" "+style+" "+(frontier?1:0)+" "+x+" "+z);
 for(double v:new double[]{o.h,o.mm,o.T,o.Hu,o.V,o.bio,o.wd,o.land,o.river,o.r,o.g,o.b,o.tree,o.surfaceBio}) System.out.print(" "+v);
 System.out.println();
}
public static void main(String[] args){
 for(int seed:new int[]{5,-123,1337,-2147483647})for(int style=0;style<5;style++)for(int mode=0;mode<2;mode++){
  boolean frontier=mode!=0; BaseOracle a=new BaseOracle(seed,Lands.of(style),frontier); Col o=new Col(); Noise.Rng rng=new Noise.Rng(seed^0x3355cc);
  for(int k=0;k<128;k++){
   double x,z;
   if(k<16){x=(k%4-2)*0.5;z=(k/4-2)*0.5;}
   else if(k<48){x=(rng.next()*2-1)*6500;z=(rng.next()*2-1)*6500;}
   else if(k<80){x=(rng.next()*2-1)*60000;z=(rng.next()*2-1)*60000;}
   else if(k<104){x=(k%6-3)*2600+(k%2==0?-.5:.5);z=(k/6-15)*2600+(k%2==0?.5:-.5);}
   else if(k<120){x=(k%4-2)*15000+7500+(k%2==0?-.5:.5);z=(k/4-28)*15000+7500+(k%2==0?.5:-.5);}
   else {x=(rng.next()*2-1)*1000000;z=(rng.next()*2-1)*1000000;}
   emit(seed,style,frontier,x,z,a.land(x,z,o));
  }
 }
}
}
'''
with tempfile.TemporaryDirectory() as tmp:
 p=Path(tmp); (p/'BaseOracle.java').write_text(code); (p/'Chunk.java').write_text('package hp; final class Chunk {static long key(int x,int z){return ((long)x<<32)|(z&0xffffffffL);}}')
 subprocess.run(['javac','-encoding','UTF-8','-d',tmp,str(hp/'Noise.java'),str(hp/'Lands.java'),str(hp/'Planet.java'),str(p/'Chunk.java'),str(p/'BaseOracle.java')],check=True)
 result=subprocess.check_output(['java','-cp',tmp,'hp.BaseOracle'],text=True)
assert len(result.splitlines())==5120
assert all(len(line.split())==19 for line in result.splitlines())
fixture=root/'native/tools/terrain_base_fixtures.txt'
if '--write' in sys.argv: fixture.write_text(result)
else: assert fixture.read_text()==result, 'Original Java fixture changed (check source/JDK)'
print('PASS: 5120 original Gen.land / Planet.coast rows, 5 styles, 2 frontier settings, 4 seeds')
