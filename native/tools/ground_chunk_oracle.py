#!/usr/bin/env python3
"""Generate full terrestrial chunk digests from unchanged original Java Gen/Chunk/Noise.
Only floating-island union is omitted: these fixtures explicitly have no islands.
Run with --write once to record new fixtures; normal use verifies the retained text.
"""
from pathlib import Path
import re, subprocess, tempfile, sys
root=Path(__file__).resolve().parents[2]
gen=(root/'src/hp/Gen.java').read_text()
blocks=(root/'src/hp/Blocks.java').read_text()
chunk=(root/'src/hp/Chunk.java').read_text()
lines=gen.splitlines()
lattice=next(l for l in lines if 'lat[0][b + k] = y > SEA - 24' in l)
a=next(i for i,l in enumerate(lines) if 'double[] raw = new double[H + 2]' in l)
b=next(i for i,l in enumerate(lines) if 'Rng R = new Rng((int) (N.hash(ck.cx, ck.cz, 5)' in l)
loop='\n'.join('                if (sky[y]) throw new AssertionError("island fixture");' if 'if (sky[y])' in l else l for l in lines[a:b] if 'for (Isles.Isle s : isl)' not in l)
methods=gen[gen.index('    double over('):gen.index('    // ------------------------------------------------------------ great chasms')]+gen[gen.index('    double chasmD('):gen.index('    /** How deep in the snow')]+gen[gen.index('    int cover(Col'):gen.index('    // ------------------------------------------------------------ trees')]
map_pix=re.search(r'private static void mapPix\(Chunk ck[^\n]+',gen)[0]
water=re.search(r'void water\(int i, Gen.Col o\)[^\n]+',chunk)[0].replace('Gen.Col','Col')
ids='GRASS DIRT STONE SAND SNOW REDROCK CLAY SLATE MOSS ICE BEDROCK WATER LAVA'.split()
constants=','.join(n+'='+re.search(r'\b'+n+r'\s*=\s*(\d+)',blocks)[1] for n in ids)
colors=[]
for n in ids:
    m=re.search(r'\bface\('+n+r',([^;]+)\);',blocks)
    if m: colors.append('MAT['+n+']=rgb('+m[1].split(',')[-1].strip()+');')
code='''import hp.Noise;
import static hp.Noise.*;
import java.util.*;
public class GroundChunkOracle {
static final int CS=32,H=512,SEA=114,LN=9,LY=130,MARSH=14,MOOR=15,ELDER=16,BADLANDS=17,GLADE=18;
static final int '''+constants+''';
static final int[][] MAT=new int[256][];
static int[] rgb(int v){return new int[]{v>>16&255,v>>8&255,v&255};}
static {'''+''.join(colors)+'''}
static final class Col {double h,A,T,edge,foam,mm,land,wd,scar,s,sx,sz,wl,fall,r,g,b,fx,fz;int surfaceBio,bio;}
static final class Chunk {byte[] map=new byte[3072],tint=new byte[3072],bio=new byte[1024],flowX=new byte[1024],flowZ=new byte[1024],foam=new byte[1024];short[] level=new short[1024];'''+water+'''}
Noise N;
'''+methods+map_pix+'''
static long mix(long h,long v){return (h^v)*0x100000001b3L;}
void run(int caseId){
 int X0=caseId%2==0?caseId*64-256:1024+caseId*96,Z0=384-caseId*160,W=34;
 int[] tops={115,146,210,315,506,175,190,130}; int yG=tops[caseId],yTop=yG,ny=Math.min(LY,(yG>>2)+3);
 N=new Noise(caseId%2==0?1234567+caseId:-987654-caseId);
 double[][] lat=new double[4][LN*LN*LY]; Col[] cols=new Col[W*W];
 short[] T=new short[CS*CS*H];byte[] D=new byte[T.length];Arrays.fill(D,(byte)-127);
 Chunk ck=new Chunk();Arrays.fill(ck.flowX,(byte)17);Arrays.fill(ck.flowZ,(byte)-19);Arrays.fill(ck.foam,(byte)83);
 int[] hold=caseId%2==0?new int[1024]:null;
 List<double[]> chs=new ArrayList<>(); if(caseId%3!=0)chs.add(new double[]{X0+18.25,Z0+13.5,9.5,130});if(caseId%3==2)chs.add(new double[]{X0-52,Z0+4,11.25,180});
 int[] bios={0,4,7,8,14,15,16,17,18,25,29,30};
 for(int ci=0;ci<1024;ci++){
   int x=ci%32,z=ci/32;Col o=new Col();cols[x+1+(z+1)*W]=o;
   o.h=98+(ci*7+caseId*11)%Math.max(1,yG-102);o.A=(ci%11)*.5;o.T=(ci%9-4)*.25;
   o.edge=(ci%17)*1.25;o.foam=(ci%7)*.2;o.mm=(ci%9)*.125;o.land=ci%5==0?.4:ci%3==0?.8:1.;o.wd=(ci%8)*.1;
   o.scar=ci%11==0?1:0;o.s=(ci%13)*.2;o.sx=(ci%5-2)*.25;o.sz=(ci%7-3)*.125;
   o.wl=ci%4==0?121.25:-1;o.fall=ci%8==0?125:0;o.r=70+ci%150;o.g=150-ci%40;o.b=91+ci%27;
   o.bio=o.surfaceBio=bios[(ci+caseId)%bios.length];o.fx=(ci%13-6)*.75;o.fz=(ci%15-7)*.625;
   if(hold!=null)hold[ci]=ci%4==0?122:0;
 }
'''+lattice+'\n'+loop+'''
 long hash=0xcbf29ce484222325L;
 for(short v:T)hash=mix(hash,v&65535);for(byte v:D)hash=mix(hash,v&255);
 for(byte[] a:new byte[][]{ck.map,ck.tint,ck.bio})for(byte v:a)hash=mix(hash,v&255);
 for(short v:ck.level)hash=mix(hash,v&65535);
 for(byte[] a:new byte[][]{ck.flowX,ck.flowZ,ck.foam})for(byte v:a)hash=mix(hash,v&255);
 hash=mix(hash,wn);for(int i=0;i<wn;i++)hash=mix(hash,walls[i]);
 System.out.printf("%d %d %016x%n",caseId,wn,hash);
}
public static void main(String[] args){for(int i=0;i<8;i++)new GroundChunkOracle().run(i);}
}
'''
with tempfile.TemporaryDirectory() as d:
    p=Path(d)/'GroundChunkOracle.java';p.write_text(code)
    subprocess.run(['javac','-d',d,str(root/'src/hp/Noise.java'),str(p)],check=True)
    results=subprocess.check_output(['java','-cp',d,'GroundChunkOracle'],text=True)
    # Model only the changed storage layout with original Java arithmetic. The
    # density/material loops remain unchanged and provide a second exact check.
    interpolation=next(l for l in lines if 'double[] A = lat[q], f = F[q]' in l)
    compact=lattice+"\n double[][] compact=new double[LN*LN*ny][4]; for(int q=0;q<4;q++)for(int node=0;node<LN*LN;node++)for(int k=0;k<ny;k++)compact[node*ny+k][q]=lat[q][node*LY+k];"
    copy="""            for(int q=0;q<4;q++)for(int k=0;k<ny;k++){
                int baseNode=((x>>2)+(z>>2)*LN)*ny;
                F[q][k]=compact[baseNode+k][q]*w0+compact[baseNode+ny+k][q]*w1+compact[baseNode+LN*ny+k][q]*w2+compact[baseNode+(LN+1)*ny+k][q]*w3;
                double original=lat[q][b0+k]*w0+lat[q][b1+k]*w1+lat[q][b2+k]*w2+lat[q][b3+k]*w3;
                if(Double.doubleToLongBits(F[q][k])!=Double.doubleToLongBits(original))throw new AssertionError("compact field mismatch");
            }"""
    assert code.count(lattice)==1 and code.count(interpolation)==1
    model=code.replace(lattice,compact).replace(interpolation,copy)
    p.write_text(model)
    subprocess.run(['javac','-d',d,str(root/'src/hp/Noise.java'),str(p)],check=True)
    assert subprocess.check_output(['java','-cp',d,'GroundChunkOracle'],text=True)==results,'Compact lattice model output changed'
fixture=root/'native/tools/ground_chunk_fixtures.txt'
if '--write' in sys.argv: fixture.write_text(results)
else: assert fixture.read_text()==results, 'Original ground chunk digests changed'
print(results,end='')
print('PASS: 8 complete terrestrial chunks, 8192 columns, 4194304 cell and density pairs; maps, water, tint, biome and ordered cave walls')
print('PASS: compact lattice Java model, exact original interpolation and complete output digests')
