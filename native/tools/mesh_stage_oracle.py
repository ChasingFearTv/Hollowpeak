#!/usr/bin/env python3
"""Reproduce original Mesher density window, light packing and ordered vertices.
Extracts exact Java loop bodies. Synthetic region and lookup tables intentionally
exercise smooth ground, hard edits, water, cubes, shaped cubes and bounds.
"""
from pathlib import Path
import re, subprocess, tempfile, sys
root=Path(__file__).resolve().parents[2]
mesh=(root/'src/hp/Mesher.java').read_text()
lines=mesh.splitlines()
def one(marker):
    rows=[l.strip() for l in lines if marker in l]
    assert len(rows)==1,marker
    return rows[0]
helpers='\n'.join(one(s) for s in ['float dn(int i)', 'static final int[] EA ='])
# EA and EB share a line, separate tintAt is not included on it.
dtri=mesh[mesh.index('    double dtri('):mesh.index('    /** Height of the smooth ground')]
ed=one('ED[d + y] = KV[t]')
light=one('short[] lt = new short[VOX];')
start=mesh.index('        Arrays.fill(VI, -1); float[] vc')
stop=mesh.index('                double r = 0, gg = 0, b = 0, w0 = 0',start)
vertex=mesh[start:stop]+'''                emit(y+H*(cx+C*cz),px,py,pz,nx,ny,nz);
            }
        }
'''
code='''import java.util.Arrays;
public final class MeshOracle {
static final int H=512,CS=32,RS=64,P=16,RZ=RS*H,W=34,C=33,VOX=CS*CS*H,K_SMOOTH=1;
static final int N=RS*RS*H;
final short[] R=new short[N]; final byte[] RD=new byte[N],sky=new byte[N],warm=new byte[N],cool=new byte[N];
final float[] ED=new float[W*W*H]; final int[] VI=new int[C*C*H],top=new int[RS*RS];
final byte[] KV=new byte[65536]; final boolean[] FOP=new boolean[65536],LOP=new boolean[65536];
static long mix(long h,long n){return (h^n)*0x100000001b3L;}
long hash; int count;
void emit(int id,double px,double py,double pz,double nx,double ny,double nz){count++;hash=mix(hash,id);for(double q:new double[]{px,py,pz,nx,ny,nz})hash=mix(hash,Double.doubleToRawLongBits(q));}
'''+helpers+'\n'+dtri+'''
void fill(int test){
 KV[3]=1;KV[30]=2;KV[81]=KV[0x8003]=KV[0x151]=6;FOP[3]=FOP[81]=FOP[0x8003]=true;LOP[3]=LOP[81]=LOP[0x8003]=true;
 Arrays.fill(top,-1);Arrays.fill(ED,17.25f);
 for(int z=0;z<RS;z++)for(int x=0;x<RS;x++)for(int y=0;y<H;y++){
  int c=x+RS*z,i=c*H+y,h=test==0?52:test==1?70+(x*17+z*11)%44:490+(x*3+z*5)%20;
  int t=0,d=-127;
  if(test==3){if(y<90&&(x+y+z)%2==0){t=3;d=1+(x*3+y*7+z*11)%127;}}
  else if(test!=4){
   if(y<h){t=3;d=Math.min(127,(h-y)*9-4);if(test==1&&y>9&&y<46&&(x*5+y*3+z*7)%23<4){t=0;d=-128;}if(test==2&&y>485&&y<500&&(x+y+z)%7==0){t=0;d=-128;}}
   else {d=Math.max(-127,(h-y)*9-4);if(test==1&&y<98&&y<h+3){t=30;}if(test==1&&y==h&&(x+z)%7==0){t=0x8003;d=70;}if(test==1&&y==h+1&&(x+z)%11==0){t=0x151;d=70;}}
  }
  R[i]=(short)t;RD[i]=(byte)d;if(t!=0)top[c]=y;
  sky[i]=(byte)((x+y+z)&15);warm[i]=(byte)((x*3+y*5+z)&15);cool[i]=(byte)((x+y*7+z*3)&15);
 }
}
void run(int test){fill(test);int yMax=new int[]{80,160,510,90,0}[test];
'''+ed+'\n'+light+'''
 long eh=0xcbf29ce484222325L,lh=eh;for(float q:ED)eh=mix(eh,Float.floatToRawIntBits(q)&0xffffffffL);for(short q:lt)lh=mix(lh,q&65535);
 hash=0xcbf29ce484222325L;count=0;
'''+vertex+'''
 System.out.printf("%d %d %016x %016x %d %016x%n",test,yMax,eh,lh,count,hash);
}
public static void main(String[] args){for(int t=0;t<5;t++)new MeshOracle().run(t);}
}
'''
with tempfile.TemporaryDirectory() as tmp:
 p=Path(tmp);(p/'MeshOracle.java').write_text(code)
 subprocess.run(['javac','-encoding','UTF-8','-d',tmp,str(p/'MeshOracle.java')],check=True)
 result=subprocess.check_output(['java','-cp',tmp,'MeshOracle'],text=True)
fixture=root/'native/tools/mesh_stage_fixtures.txt'
if '--write' in sys.argv: fixture.write_text(result)
else: assert fixture.read_text()==result, 'Original mesh fixture changed'
print(result,end='')
print('PASS: 5 independent original Mesher fixture cases')
