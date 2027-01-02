#!/usr/bin/env python3
"""Reproduce original drainage-block float digests and check the row schedule.

Extracts Gen.land unchanged, uses original Noise/Planet/Lands, and executes
Rivers.shape with its original body; only the tile lookup is supplied by the
synthetic fixture. This is not a test of the Rust implementation or FFM ABI.
"""
from pathlib import Path
import re, subprocess, tempfile, sys
root=Path(__file__).resolve().parents[2]
hp=root/'src/hp'; gen=(hp/'Gen.java').read_text(); rivers=(hp/'Rivers.java').read_text()
arrays='\n'.join(re.search(r'private static final '+typ+r' '+name+r' = \{.*?\};',gen,re.S)[0] for typ,name in [(r'double\[\]\[\]','BIO'),(r'int\[\]','ID'),(r'double\[\]\[\]','SHAPE')])
crest=re.search(r'private static double crest\([^\n]+',gen)[0]
land=gen[gen.index('    Col land(double x, double z, Col o)'):gen.index('    double over(double x, double y, double z)')]
col=re.search(r'public static final class Col \{[^\n]+\}',gen)[0]
dry=re.search(r'static void dry\(Col o\)[^\n]+',gen)[0]
column=re.search(r'public Col column\(double x, double z, Col o\)[^\n]+',gen)[0]
minimal='''package hp;
import static hp.Noise.*;
public final class Gen {
static final int SEA=114;
'''+arrays+'\n'+crest+'\n'+col+'\n'+dry+'\n'+column+'''
static final class Shared {final Planet planet; final Lands style; final boolean frontier; Shared(Noise n,Lands style,boolean frontier){planet=new Planet(n);this.style=style;this.frontier=frontier;}}
final Shared S; final Noise N; final Rivers rivers; final double[] w=new double[BIO.length];
Gen(int seed,Lands style,boolean frontier){N=new Noise(seed);S=new Shared(N,style,frontier);rivers=new Rivers(this,new Rivers.Data());}
'''+land+'\n}'
# Keep original procedural river discovery available and expose the original
# shaping body for an independent deterministic tile fixture.
anchor='Gen.dry(o); Seg[] t = near(x, z); if (t.length == 0) return;'
assert rivers.count(anchor)==1
rivers=rivers.replace(anchor,'''shapeTile(x,z,o,near(x,z));
    }
    void shapeTile(double x,double z,Gen.Col o,Seg[] t){
        Gen.dry(o); if(t.length==0)return;''')
# Preserve original drainage coordinate and narrowing expressions, extracted
# directly from the checked-in source instead of retyping the hash arithmetic.
px=re.search(r'private double px\(int i, int j\)[^\n]+',rivers)[0]
pz=re.search(r'private double pz\(int i, int j\)[^\n]+',rivers)[0]
assert 'for (int q = 0; q < b.length; q++) { int x = bi * BLOCK + q % BLOCK, z = bj * BLOCK + q / BLOCK; gen.land(px(x, z), pz(x, z), hc); b[q] = (float) hc.h; }' in rivers
code='''package hp;
import java.util.*;
public final class GridOracle {
static final double STEP=24; static final int BLOCK=64;
final Noise N;
GridOracle(Noise n){N=n;}
'''+px+'\n'+pz+'''
static double[] fields(Gen.Col o){return new double[]{o.h,o.mm,o.T,o.Hu,o.V,o.bio,o.wd,o.land,o.river,o.r,o.g,o.b,o.tree,o.surfaceBio,o.wl,o.edge,o.fall,o.fx,o.fz,o.foam,o.near,o.ww,o.scar};}
static void same(Gen.Col a,Gen.Col b){if(!Arrays.equals(fields(a),fields(b)))throw new AssertionError("row order mismatch");}
static Rivers.Seg segment(float x,float z,float ex,float ez,float h,float w,boolean lake,float up){
    Rivers.Seg s=new Rivers.Seg(); s.x0=x;s.z0=z;s.x1=ex;s.z1=ez;s.l0=h;s.l1=h;s.w=w;s.lake=lake;s.up=up;s.slope=.09f;s.depth=2;s.dx=.8f;s.dz=.6f;return s;
}
static Rivers.Seg[] tile(double x,double z){
    int bx=(int)Math.floor(x/128)*128,bz=(int)Math.floor(z/128)*128;
    Rivers.Seg a=segment(bx+8,bz+5,bx+128,bz+112,120,9,false,127);
    Rivers.Seg b=segment(bx+30,bz+30,bx+30,bz+30,121,19,true,0);
    a.cliff=a;
    return new Rivers.Seg[]{a,b};
}
static Gen.Col fresh(Gen gen,double x,double z,int k){Gen.Col o=gen.land(x,z,new Gen.Col());o.h=124+(k%31)*.18;o.mm=.36;o.land=k%5==0?.02:.9;return o;}
static void scalar(Gen gen,double x,double z,Gen.Col o){if(o.land>.02)gen.rivers.shapeTile(x,z,o,tile(x,z));else Gen.dry(o);}
public static void main(String[] args){
    for(int style=0;style<5;style++)for(int mode=0;mode<2;mode++){
        int seed=mode==0?-123:5,bi=style-2,bj=mode==0?-3:3;
        Gen gen=new Gen(seed,Lands.of(style),mode!=0);GridOracle oracle=new GridOracle(gen.N);Gen.Col hc=new Gen.Col();float[] b=new float[4096];
        for(int q=0;q<b.length;q++){int x=bi*BLOCK+q%BLOCK,z=bj*BLOCK+q/BLOCK;gen.land(oracle.px(x,z),oracle.pz(x,z),hc);b[q]=(float)hc.h;}
        long h=0xcbf29ce484222325L;for(float v:b)h=(h^(Float.floatToRawIntBits(v)&0xffffffffL))*0x100000001b3L;
        System.out.printf("%d %d %d %d %d %016x%n",seed,style,mode,bi,bj,h);
    }
    int checked=0,wet=0,bank=0,dry=0,falls=0,lakes=0;
    Gen gen=new Gen(5,Lands.WILD,true);
    for(int[] origin:new int[][]{{0,0},{-128,-128},{96,96},{224,-32},{-32,224},{128,128},{64,-64},{-160,96}}){
        Gen.Col[] a=new Gen.Col[1156],b=new Gen.Col[1156];
        for(int k=0;k<a.length;k++){
            double x=GridRows.coordinate(origin[0],k%34),z=GridRows.coordinate(origin[1],k/34);
            a[k]=fresh(gen,x,z,k);b[k]=fresh(gen,x,z,k);scalar(gen,x,z,a[k]);Gen.dry(b[k]);
        }
        for(int j=0;j<34;j++)for(int i=0;i<34;){
            int end=GridRows.end(origin[0],i,128),active=i;
            while(active<end&&b[active+j*34].land<=.02)active++;
            if(active<end){
                Rivers.Seg[] t=tile(GridRows.coordinate(origin[0],active),GridRows.coordinate(origin[1],j));
                for(int k=i;k<end;k++)if(b[k+j*34].land>.02)gen.rivers.shapeTile(GridRows.coordinate(origin[0],k),GridRows.coordinate(origin[1],j),b[k+j*34],t);
            }
            i=end;
        }
        for(int k=0;k<a.length;k++){
            same(a[k],b[k]);checked++;
            if(a[k].wl>=0)wet++;else if(a[k].edge<10)bank++;else dry++;
            if(a[k].fall>0)falls++;if(a[k].wl>=0&&a[k].ww==99)lakes++;
        }
    }
    if(wet==0||bank==0||dry==0||lakes==0)throw new AssertionError("missing shape coverage");
    System.err.printf("PASS synthetic ordered tile shape model: %d original Java columns (%d wet, %d bank, %d dry, %d falls, %d lake)%n",checked,wet,bank,dry,falls,lakes);
}
}
'''
with tempfile.TemporaryDirectory() as tmp:
    p=Path(tmp)
    (p/'Gen.java').write_text(minimal);(p/'Rivers.java').write_text(rivers);(p/'GridOracle.java').write_text(code)
    (p/'Chunk.java').write_text('package hp; final class Chunk {static final int FALL=8; static long key(int x,int z){return ((long)x<<32)|(z&0xffffffffL);}}')
    (p/'Blocks.java').write_text('package hp; final class Blocks {static final int SEA=114,CS=32;}')
    subprocess.run(['javac','-encoding','UTF-8','-d',tmp,*[str(hp/name) for name in ['Noise.java','Lands.java','Planet.java']],*[str(p/name) for name in ['Gen.java','Rivers.java','GridOracle.java','Chunk.java','Blocks.java']],str(root/'native/GridRows.java')],check=True)
    result=subprocess.check_output(['java','-cp',tmp,'hp.GridOracle'],text=True)
assert len(result.splitlines())==10
fixture=root/'native/tools/drainage_height_fixtures.txt'
if '--write' in sys.argv:fixture.write_text(result)
else:assert fixture.read_text()==result,'Original Java drainage fixture changed'
print('PASS: 10 original Java drainage cache blocks, 40960 float words, five styles and two frontier settings')
