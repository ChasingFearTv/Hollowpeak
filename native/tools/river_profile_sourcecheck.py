"""Compile the actual generated waterfall adapter stage against narrow stubs (not JDK25 FFM)."""
from pathlib import Path
import re, subprocess,tempfile
root=Path(__file__).resolve().parents[2]; native=root/'native'; hp=root/'src/hp'; bridge=(native/'bridge.ps1').read_text(); rivers=(hp/'Rivers.java').read_text()
a=rivers.index('            int nodes = level.size();'); b=rivers.index('            double gone = 0; Seg cliff = null;',a)
original=rivers[a:b];decl='int nodes = level.size(); double[] great = new double[nodes], wide = new double[nodes], along = new double[nodes];'
assert original.count(decl)==1
start=re.search(r"\$profileNative=@'\n(.*?)\n'@",bridge,re.S)[1];end=re.search(r"\$profileFinish=@'\n(.*?)\n'@",bridge,re.S)[1]
code='''package hp;
import static hp.Noise.*;
import java.util.*;
final class ProfileAdapterSyntax {
static final int SEA=114;
static final class Live {static boolean NATIVE_LAND,NATIVE_DRAINAGE,VERIFY;}
static final class Gen {final Shared S=new Shared();} static final class Shared {int seed;}
static final class Kernels {static final int RIVER_PROFILE_MAX=16384;static void riverProfile(int seed,long[] ids,double[] len,double[] level,double[] great,double[] wide,double[] along){}}
static void check(Gen gen,Noise N,List<Long> ids,List<Double> level,double[] len){
'''+start+'\n'+original.replace(decl,'')+'\n'+end+'''
    if(great.length!=nodes||wide.length!=nodes||along.length!=nodes)throw new AssertionError();
}}
'''
with tempfile.TemporaryDirectory() as d:
    p=Path(d);(p/'ProfileAdapterSyntax.java').write_text(code)
    subprocess.run(['javac','-encoding','UTF-8','-d',d,str(hp/'Noise.java'),str(p/'ProfileAdapterSyntax.java')],check=True)
    (p/'Kernels.java').write_text('package hp; final class Kernels {static void riverProfile(int seed,long[] ids,double[] len,double[] level,double[] great,double[] wide,double[] along){}}')
    subprocess.run(['javac','-encoding','UTF-8','-d',d,str(p/'Kernels.java'),str(native/'tools/RiverProfileCheck.java')],check=True)
print('PASS generated waterfall stage and FFM test Java syntax against stubs; not real bridge compilation')
