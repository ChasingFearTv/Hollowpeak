"""Extract original Mesher water selection, blending and fluid mask; JDK21 OK.
The stub V captures original corner inputs rather than packing geometry.
"""
from pathlib import Path
import subprocess, tempfile, sys
root=Path(__file__).resolve().parents[2]
mesh=(root/'src/hp/Mesher.java').read_text()
def method(sig):
    start=mesh.index(sig); a=mesh.index('{',start); depth=1; b=a+1
    while depth:
        depth+=(mesh[b]=='{')-(mesh[b]=='}'); b+=1
    return mesh[start:b]
mask=next(l.strip() for l in mesh.splitlines() if 'byte[] hasW = new byte[H];' in l)
# Instrument only the output boundary. Selection and blend expressions remain original.
surface=method('private void surface(int x, int z)')
anchor='double nx = (h[0] + h[3] - h[1] - h[2]) / 2'
# original h/u are fully populated before normal calculation
assert surface.count(anchor)==1
surface=surface[:surface.index(anchor)]+'''for(int k=0;k<4;k++){int j=(x+z*CS)*16+k*4;prepared[j]=h[k];prepared[j+1]=u[k*3];prepared[j+2]=u[k*3+1];prepared[j+3]=u[k*3+2];}}
'''
java='''import java.util.*;
public class WaterOracle {
 static final int H=512,RS=64,P=16,CS=32,WATER=30,LAVA=31,K_SMOOTH=1;
 boolean CUBIC; short[] R=new short[RS*RS*H];byte[] RD=new byte[R.length],KV=new byte[65536];int[] top=new int[4096];
 float[] LV=new float[4096],FX=LV.clone(),FZ=LV.clone(),FO=LV.clone();double cL,cX,cZ,cO;double[] prepared=new double[16384];
 '''+'\n'.join(method(s) for s in ('float dn(int i)', 'double groundY(int rb, int y)', 'private boolean open(int c, int y)', 'private boolean wet(int c)', 'private void cornerWater(int cx, int cz, double ref)'))+'\n'+surface+'''
 byte[] mask(){'''+mask+'''return hasW;}
 void fixture(int n,boolean cubic){
 CUBIC=cubic;Arrays.fill(R,(short)0);Arrays.fill(RD,(byte)-128);Arrays.fill(prepared,0);KV[3]=1;
 for(int c=0;c<4096;c++){int x=c%64,z=c/64,y=n==15?511:40+(x+z+n)%5,b=c*H;boolean wet=n==0?false:n==12||n==14||n==15?true:n==13?c==16+16*RS:(x*3+z*5+n)%7<3;
 LV[c]=wet?y+.25f+(n%3)*.125f:0;FX[c]=(x%9-4)/8f;FZ[c]=(z%7-3)/8f;FO[c]=(x+z)%11/16f;
 if(wet)R[b+y]=(short)(n==14?0:c%13==0?WATER|256:WATER);else if(c%3==0){R[b+y]=3;RD[b+y]=70;}else{R[b+y-1]=3;RD[b+y-1]=90;RD[b+y]=-20;}
 if(c%17==0)R[b+12]=LAVA;if(c%19==0)R[b+20]=WATER;top[c]=Math.min(y+1,H-1);}
 for(int z=0;z<32;z++)for(int x=0;x<32;x++)surface(x,z);
 long h=0xcbf29ce484222325L;for(double d:prepared)h=(h^Double.doubleToRawLongBits(d))*0x100000001b3L;for(byte b:mask())h=(h^(b&255))*0x100000001b3L;
 System.out.printf("%d %d %016x%n",n,cubic?1:0,h);
 }
 public static void main(String[] args){WaterOracle o=new WaterOracle();for(int i=0;i<16;i++)for(boolean c:new boolean[]{false,true})o.fixture(i,c);}
}
'''
with tempfile.TemporaryDirectory() as d:
    p=Path(d)/'WaterOracle.java';p.write_text(java)
    subprocess.run(['javac',str(p)],check=True)
    result=subprocess.check_output(['java','-cp',d,'WaterOracle'],text=True)
p=Path(__file__).with_name('water_surface_fixtures.txt')
if '--write' in sys.argv:p.write_text(result)
else:assert p.read_text()==result
print('Original Java water surface and fluid mask: 32 fixtures, 32768 center columns, exact hashes reproduced')
