"""Extract original Mesher lightAt and surface emission; use unchanged MeshWriter."""
from pathlib import Path
import subprocess,tempfile,sys
root=Path(__file__).resolve().parents[2]
mesh=(root/'src/hp/Mesher.java').read_text()
def method(sig):
    start=mesh.index(sig); a=mesh.index('{',start); depth=1; b=a+1
    while depth:
        depth+=(mesh[b]=='{')-(mesh[b]=='}'); b+=1
    return mesh[start:b]
surface=method('private void surface(int x, int z)')
tail=surface[surface.index('double nx = (h[0]'):]
java='''import engine.gfx.MeshWriter;
public class WaterEmitOracle extends MeshWriter {
 static final int H=512,RS=64,P=16; short[] R=new short[RS*RS*H];boolean[] LOP=new boolean[65536];byte[] sky=new byte[R.length],warm=sky.clone(),cool=sky.clone();
 '''+method('protected void lightAt(double x, double y, double z)')+'''
 void surface(int x,int z,double[] h,double[] u){int[] p=new int[4];'''+tail+'''
 long hash(long h,long v){return (h^v)*0x100000001b3L;}
 void run(){LOP[3]=true;for(int i=0;i<R.length;i++){if(i%7==0)R[i]=3;sky[i]=(byte)(i%16);warm[i]=(byte)((i/2+5)%16);cool[i]=(byte)((i/3+10)%16);}
 for(int n=0;n<12;n++){long hash=0xcbf29ce484222325L;for(int c=0;c<1024;c++){if((c+n)%5==0)continue;double[] h=new double[4],u=new double[12];for(int k=0;k<4;k++){h[k]=(n==3?511.:1.+(c+n*17)%490)+((k+n)%4)/8.;u[k*3]=(k-2)/8.;u[k*3+1]=(c%7)/16.-.25;u[k*3+2]=((c+k)%9)/8.;}begin(1024);surface(c%32,c/32,h,u);if(v.n!=28||wi.n!=6)throw new AssertionError();for(int i=0;i<v.n;i++)hash=hash(hash,Integer.toUnsignedLong(v.a[i]));for(int i=0;i<24;i++)hash=hash(hash,Integer.toUnsignedLong(Float.floatToRawIntBits(vf[i])));for(double q:new double[]{ls,lw,lc})hash=hash(hash,Double.doubleToRawLongBits(q));}System.out.printf("%d %016x%n",n,hash);}}
 public static void main(String[] args){new WaterEmitOracle().run();}
}
'''
with tempfile.TemporaryDirectory() as d:
    p=Path(d)/'WaterEmitOracle.java';p.write_text(java)
    subprocess.run(['javac','-d',d,str(root/'src/engine/gfx/MeshWriter.java'),str(root/'src/engine/gfx/MeshData.java'),str(p)],check=True)
    result=subprocess.check_output(['java','-cp',d,'WaterEmitOracle'],text=True)
p=Path(__file__).with_name('water_emit_fixtures.txt')
if '--write' in sys.argv:p.write_text(result)
else:assert p.read_text()==result
print('Original Java surface vertex/light emission: 12 fixtures reproduced')
