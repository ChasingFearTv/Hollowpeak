"""Extract and execute the original waterfall planning stage; no native implementation used."""
from pathlib import Path
import subprocess,tempfile
root=Path(__file__).resolve().parents[2]; hp=root/'src/hp'; rivers=(hp/'Rivers.java').read_text()
a=rivers.index('            int nodes = level.size();'); b=rivers.index('            double gone = 0; Seg cliff = null;',a)
stage=rivers[a:b]
code='''package hp;
import static hp.Noise.*;
import java.util.*;
public final class RiverProfileOracle {
static final int SEA=114;
static void emit(double[] a){for(double x:a)System.out.print(" "+Long.toHexString(Double.doubleToRawLongBits(x)));}
static void run(int seed,long[] keys,double[] len,double[] initial){
    Noise N=new Noise(seed);ArrayList<Long> ids=new ArrayList<>();ArrayList<Double> level=new ArrayList<>();
    for(int k=0;k<keys.length;k++){ids.add(keys[k]);level.add(initial[k]);}
'''+stage+'''
    System.out.print(seed+" "+keys.length);for(long k:keys)System.out.print(" "+k);
    emit(len);emit(initial);emit(level.stream().mapToDouble(Double::doubleValue).toArray());emit(great);emit(wide);emit(along);System.out.println();
}
public static void main(String[] args){
    Random r=new Random(421337);
    for(int c=0;c<192;c++){
        int n=c<3?c+1:4+r.nextInt(120);int seed=r.nextInt();long[] ids=new long[n];double[] len=new double[n],level=new double[n];
        double h=180+r.nextInt(3000);for(int k=0;k<n;k++){
            ids[k]=r.nextLong();len[k]=c%7==0?0:(c%5==0?1:1+r.nextInt(150)+r.nextDouble());
            if(c%4==0)h-=r.nextInt(3);else if(c%4==1)h-=r.nextInt(50);else if(c%4==2)h-=r.nextInt(140);else h-=r.nextInt(20)-3;
            level[k]=Math.max(113.88,h);
        }run(seed,ids,len,level);
    }
}
}
'''
with tempfile.TemporaryDirectory() as d:
    p=Path(d);(p/'RiverProfileOracle.java').write_text(code)
    subprocess.run(['javac','-encoding','UTF-8','-d',d,str(hp/'Noise.java'),str(p/'RiverProfileOracle.java')],check=True)
    result=subprocess.check_output(['java','-cp',d,'hp.RiverProfileOracle'],text=True)
fixture=root/'native/tools/river_profile_fixtures.txt'
if fixture.exists():assert fixture.read_text()==result
else:fixture.write_text(result)
rows=[line.split() for line in result.splitlines()];assert len(rows)==192
assert all(len(row)==2+7*int(row[1]) for row in rows)
print('PASS',len(rows),'original Java waterfall profiles;',sum(int(row[1]) for row in rows),'resting points')
