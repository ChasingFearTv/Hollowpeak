#!/usr/bin/env python3
"""Independent original Gen material-stage oracle; no game assets required.
The extracted loop is unchanged except its island branch is excluded (CP03 deliberately falls back).
Generates reference hashes for deterministic non-island columns and checks recorded Rust expectations.
"""
from pathlib import Path
import re, subprocess, tempfile
root=Path(__file__).resolve().parents[2]
gen=(root/'src/hp/Gen.java').read_text()
blocks=(root/'src/hp/Blocks.java').read_text()
lines=gen.splitlines()
a=next(i for i,l in enumerate(lines) if 'int depth = 99, cv = STONE;' in l)
b=next(i for i,l in enumerate(lines) if 'Rng R = new Rng((int) (N.hash(ck.cx, ck.cz, 5)' in l)-2
assert b-a==19
loop='\n'.join(l if 'if (sky[y])' not in l else 'if (sky[y]) throw new AssertionError("island fixture");' for l in lines[a:b+1])
cover=gen[gen.index('    int cover(Col'):gen.index('    // ------------------------------------------------------------ trees')]
map_pix=re.search(r'private static void mapPix\(Chunk ck[^\n]+',gen)[0]
ids='GRASS DIRT STONE SAND SNOW REDROCK CLAY SLATE MOSS ICE BEDROCK WATER LAVA'.split()
constants=','.join(n+'='+re.search(r'\b'+n+r'\s*=\s*(\d+)',blocks)[1] for n in ids)
# Extract palette from original face() definitions, not invented fixture colors.
colors=[]
for n in ids:
    m=re.search(r'\bface\('+n+r',([^;]+)\);',blocks)
    if m: colors.append('MAT['+n+']=rgb('+m[1].split(',')[-1].strip()+');')
code='''import hp.Noise;
import static hp.Noise.*;
import java.util.*;
public class MaterialOracle {
static final int H=512,SEA=114,MARSH=14,MOOR=15,ELDER=16,BADLANDS=17,GLADE=18;
static final int '''+constants+''';
static final int[][] MAT=new int[256][];
static int[] rgb(int v){return new int[]{v>>16&255,v>>8&255,v&255};}
static {'''+''.join(colors)+'''}
static final class Col {double h,A,T,edge,foam,mm,land,wd,scar,s,sx,sz,wl,fall,r,g,b;int surfaceBio,bio;}
static final class Chunk {byte[] map=new byte[3];}
Noise N;
'''+cover+map_pix+'''
static long mix(long h,long v){return (h^v)*0x100000001b3L;}
long run(int test){
  long hash=0xcbf29ce484222325L; N=new Noise(test%2==0?1234567+test:-987654-test);
  for(int c=0;c<64;c++){
    Col o=new Col();int wx=c*17-511+test*3,wz=307-c*13-test*5;
    int[] bios={0,4,7,8,14,15,16,17,18,25,29,30};
    o.bio=o.surfaceBio=bios[(test+c)%bios.length];o.h=98+(test*11+c*7)%271;o.A=c%6*.5;
    o.T=(c%9-4)*.25;o.edge=c%5*.4;o.foam=c%3*.4;o.mm=c%7*.1;o.land=c%3==0?.8:1.;o.wd=c%8*.1;
    o.scar=c%11==0?1:0;o.s=c%7*.2;o.sx=(c%5-2)*.25;o.sz=(c%7-3)*.125;
    o.wl=c%4==0?121.25:-1;o.fall=c%8==0?125:0;o.r=70;o.g=150;o.b=91;
    int wet=o.wl<0?0:(int)Math.ceil(Math.max(o.wl,o.fall-.3)); boolean inH=c%3==0;
    int ci=0,base=0,yG=Math.min(506,(int)o.h+8),yTop=yG+3;
    double[] raw=new double[514];boolean[] ext=new boolean[514],sky=new boolean[514];
    short[] T=new short[512];byte[] D=new byte[512];Arrays.fill(D,(byte)-127);
    Chunk ck=new Chunk();int[] walls=new int[512];int wn=0;
    for(int y=0;y<514;y++){
       raw[y]=(o.h-y-.5)*(.25+(c%5)*.125);ext[y]=raw[y]<=0;
       if(y>2&&y<o.h-4&&((y+c*3)%31<6||y<12&&c%2==0)){raw[y]=-2.25;ext[y]=false;}
       if(y>yG){raw[y]=-5;ext[y]=true;}
    }
'''+loop+'''
    for(short v:T)hash=mix(hash,v&65535);for(byte v:D)hash=mix(hash,v&255);
    for(byte v:ck.map)hash=mix(hash,v&255);hash=mix(hash,wn);for(int i=0;i<wn;i++)hash=mix(hash,walls[i]);
  }return hash;
}
public static void main(String[] args)throws Exception {
 for(int i=0;i<12;i++)System.out.printf("%016x%n",new MaterialOracle().run(i));
 Noise n=new Noise(0);for(String name:new String[]{"gx","gy"}){var f=Noise.class.getDeclaredField(name);f.setAccessible(true);for(double v:(double[])f.get(n))System.out.printf("%016x%n",Double.doubleToRawLongBits(v));}
}
}
'''
with tempfile.TemporaryDirectory() as d:
    p=Path(d)/'MaterialOracle.java';p.write_text(code)
    subprocess.run(['javac','-d',d,str(root/'src/hp/Noise.java'),str(p)],check=True)
    results=subprocess.check_output(['java','-cp',d,'MaterialOracle'],text=True).splitlines()
assert len(results)==524
print(', '.join('0x'+v for v in results[:12]))
actual=re.findall(r'0x([0-9a-f]{16})',(root/'native/src/noise_gradients.in').read_text())
assert actual==results[12:], 'Original gradient table mismatch'
rust=(root/'native/src/material_test.rs')
if rust.exists():
    for v in results[:12]: assert '0x'+v in rust.read_text(), 'Material oracle digest changed: '+v
    print('12 Java material fixture digests (768 columns) and 512 gradient bit patterns match recorded values.')
