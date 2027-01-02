"""Check actual bridge helper and generated stage syntax with JDK21 stubs, not FFM."""
from pathlib import Path
import re,subprocess,tempfile
root=Path(__file__).resolve().parents[2];native=root/'native';hp=root/'src/hp';rivers=(hp/'Rivers.java').read_text();bridge=(native/'bridge.ps1').read_text()
a=rivers.index('            double gone = 0; Seg cliff = null;');b=rivers.index('            for (double[] k : lakes)',a)
start=re.search(r"\$segmentNative=@'\n(.*?)\n'@",bridge,re.S)[1];end=re.search(r"\$segmentFinish=@'\n(.*?)\n'@",bridge,re.S)[1]
seg=re.search(r'static final class Seg \{.*?\n    \}',rivers,re.S)[0]
code='''package hp;
import java.util.*;import static hp.Noise.*;
final class Rivers {
'''+seg+'''
final RiverSegments segmentEmitter=new RiverSegments();
void check(Noise N,int id,ArrayList<double[]> pts,ArrayList<Long> ids,ArrayList<Double> level,double[] len,double[] great,double[] wide){
int nodes=ids.size();ArrayList<Seg> out=new ArrayList<>();
'''+start+'\n'+rivers[a:b]+'\n'+end+'''
}}
'''
with tempfile.TemporaryDirectory() as d:
    p=Path(d);(p/'Rivers.java').write_text(code);(p/'Live.java').write_text('package hp; final class Live {static boolean NATIVE_LAND,NATIVE_DRAINAGE,VERIFY;}');(p/'Kernels.java').write_text('package hp; final class Kernels {static final int RIVER_PROFILE_MAX=16384;static boolean riverSegments(int n,int cap,double[] in,int[] out){return false;}}')
    subprocess.run(['javac','-encoding','UTF-8','-d',d,str(hp/'Noise.java'),str(p/'Rivers.java'),str(p/'Live.java'),str(p/'Kernels.java'),str(native/'RiverSegments.java'),str(native/'RiverIndex.java'),str(native/'tools/RiverSegmentCheck.java'),str(native/'tools/RiverIndexCheck.java')],check=True)
    subprocess.run(['java','-cp',d,'hp.RiverIndexCheck'],check=True)
print('PASS actual helper and generated adapter syntax with stubs; FFM not executed')
