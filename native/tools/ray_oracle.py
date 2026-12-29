#!/usr/bin/env python3
"""Extract the original Space.ray and World density/normal methods verbatim.
Synthetic loaded chunks and a subset of the original Blocks shape definitions
allow the Java reference to run without assets or the JDK25 runtime bridge.
"""
from pathlib import Path
import subprocess, tempfile, shutil, sys
root = Path(__file__).resolve().parents[2]
blocks = (root / 'src/hp/Blocks.java').read_text()
space = (root / 'src/hp/Space.java').read_text()
world = (root / 'src/hp/World.java').read_text()
shape_constants = blocks[blocks.index('    public static final int S_CUBE'):blocks.index('    // kinds')]
shape_defs = blocks[blocks.index('    static final float[][] FULL'):blocks.index('    /** Collision boxes for a voxel')]
# Use exact original shape definitions. The fixture dispatch below only needs
# ordinary planks, natural ground, leaves, water, plants and one fixture.
block_code = '''package hp;
class Blocks {
static final int H=512,K_SMOOTH=1,K_LEAF=4,K_PLANT=5,TALLGRASS=50,BERRY=57,TORCH=75,LANTERN=76,LADDER=78;
static boolean CUBIC;
static final byte[] KIND=new byte[256],KV=new byte[65536];
static {KIND[1]=1;KIND[30]=2;KIND[40]=4;KIND[50]=KIND[51]=5;KIND[75]=7;KIND[80]=6;for(int v=0;v<KV.length;v++)KV[v]=(byte)(KIND[v&255]==1&&(v&0x8000)!=0?6:KIND[v&255]);}
static boolean smooth(int v){return KIND[v&255]==1&&(v&0x8000)==0;}
'''+shape_constants+shape_defs+'''
static float[][] boxes(int v){int id=v&255,s=v>>8&127;if(id==80)return s<S_COUNT?SHAPES[s]:Shapes.BOX[s];if(id==1&&(CUBIC||!smooth(v)))return FULL;return NONE;}
}
class Props {static final int WHEAT=176,CROPS=180;static boolean is(int v){return false;}}
'''
space_code='package hp; public class Space { public final World w; public Space(World w){this.w=w;}\n'+space[space.index('    /** What a ray meets first:'):]
density=world[world.index('    private float den('):world.index('    /** Is this point inside')]
world_code='''package hp;
import static hp.Blocks.*;
class Chunk {
final short[] T=new short[32*32*512];final byte[] D=new byte[T.length];
Chunk(){java.util.Arrays.fill(D,(byte)-127);}
static int idx(int x,int y,int z){return ((z*32+x)*512+y);}short[] t(){return T;}byte[] d(){return D;}
}
class World {
final Chunk[] chunks={new Chunk(),new Chunk()};
static class Main {final Noise N=new Noise(-123);}
final Main main=new Main();
Chunk at(int x,int z){return z>=0&&z<32&&x>=-32&&x<32?chunks[(x>>5)+1]:null;}
int get(int x,int y,int z){if(y<0||y>=512)return 0;Chunk c=at(x,z);return c==null?0:c.T[Chunk.idx(x&31,y,z&31)]&65535;}
void put(int x,int y,int z,int v,int d){Chunk c=at(x,z);int i=Chunk.idx(x&31,y,z&31);c.T[i]=(short)v;c.D[i]=(byte)d;}
World(){
put(2,10,5,80|256,-127);put(4,10,5,80,-127);
put(2,10,7,30,-127);put(4,10,7,80,-127);
put(2,10,9,80|(12<<8),-127);put(4,10,9,80,-127);
put(2,10,11,50,-127);put(4,10,11,80,-127);
put(2,10,13,51,-127);put(4,10,13,80,-127);
put(2,10,15,40,-127);put(4,10,15,80,-127);
put(2,10,17,75,-127);put(4,10,17,80,-127);
put(-1,10,19,80|256,-127);put(1,10,19,80,-127);
for(int x=4;x<=8;x++)for(int z=21;z<=25;z++)for(int y=8;y<=10;y++)put(x,y,z,1,y==10?30+(x-4)*8:100);
put(9,10,23,0x8001,70);
}
'''+density+'}\n'
runner='''package hp;
public class RayOracle {
 public static void main(String[] args){
  var w=new World();var s=new Space(w);
  double[][] rays={
    {.5,10.25,5.5,1,0,0},{.5,10.75,5.5,1,0,0},{2.5,12.5,5.5,0,-1,0},
    {.5,10.5,7.5,1,0,0},{.5,10.5,9.1,1,0,0},{.5,10.5,9.5,1,0,0},
    {.5,10.5,11.5,1,0,0},{.5,10.5,11.1,1,0,0},{.5,10.9,11.5,1,0,0},
    {.5,10.4,13.2,1,0,0},{.5,10.4,13.5,1,0,0},{.5,10.4,13.8,1,0,0},
    {.5,10.5,15.1,1,0,0},{.5,10.5,17.5,1,0,0},{.5,10.9,17.5,1,0,0},
    {-2.5,10.25,19.5,1,0,0},{-2.5,10.75,19.5,1,0,0},
    {5.5,13.5,23.5,0,-1,0},{7.7,13.5,23.5,0,-1,0},{2.5,10.4,23.5,1,0,0},
    {9.5,13.5,23.5,0,-1,0},{12.5,10.4,23.5,-1,0,0},
    {.5,13.5,5.5,1,0,0},{2.5,10.25,5.5,1,0,0}};
  for(int mode=0;mode<2;mode++){
   Blocks.CUBIC=mode==1;
   for(double[] a:rays){
    var hit=s.ray(a[0],a[1],a[2],a[3],a[4],a[5],7,true);
    System.out.print(mode);for(double v:a)System.out.print(" "+v);
    if(hit==null)System.out.println(" none");else System.out.printf(java.util.Locale.ROOT," %d %d %d %d %d %d %.15f%n",hit.x,hit.y,hit.z,hit.nx,hit.ny,hit.nz,hit.t);
   }
  }
 }
}
'''
with tempfile.TemporaryDirectory() as d:
    p=Path(d)
    for n,s in [('Blocks.java',block_code),('World.java',world_code),('Space.java',space_code),('RayOracle.java',runner)]:
        (p/n).write_text(s)
    for name in ('Noise.java','Shapes.java'):
        shutil.copy(root/'src/hp'/name,p/name)
    subprocess.run(['javac','-encoding','UTF-8','-d',d,*map(str,p.glob('*.java'))],check=True)
    result=subprocess.check_output(['java','-cp',d,'hp.RayOracle'],text=True)
assert len(result.splitlines())==48
fixture=Path(__file__).with_name('ray_fixtures.txt')
if '--generate' in sys.argv: fixture.write_text(result)
else: assert fixture.read_text()==result,'Original Java ray oracle changed'
print(f'Original Java ray/density oracle: {len(result.splitlines())} cases (smooth/cubic)')
