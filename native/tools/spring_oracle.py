"""Independent reference: original Gen.land, Noise, Planet and Rivers spring eligibility."""
from pathlib import Path
import re,subprocess,tempfile
root=Path(__file__).resolve().parents[2];hp=root/'src/hp'
gen=(hp/'Gen.java').read_text();rivers=(hp/'Rivers.java').read_text()
arrays='\n'.join(re.search(r'private static final '+typ+r' '+name+r' = \{.*?\};',gen,re.S)[0] for typ,name in [(r'double\[\]\[\]','BIO'),(r'int\[\]','ID'),(r'double\[\]\[\]','SHAPE')]);crest=re.search(r'private static double crest\([^\n]+',gen)[0]
land=gen[gen.index('    Col land(double x, double z, Col o)'):gen.index('    double over(double x, double y, double z)')]
start=rivers.index('        double tx = 0, tz = 0, th = 0;');end=rivers.index('            // resting points and the ways between them',start)
select=rivers[start:end].replace('spring: for','for').replace('gen.land(','land(').replace('gen.S.','S.')
code='''package hp;
import static hp.Noise.*;
import java.util.*;
public final class SpringOracle {
static final int SEA=114,SPRINGS=440;static final double STEP=24;
'''+arrays+'\n'+crest+'''
static final class Col { double h,mm,T,Hu,V,wd,land,river,r,g,b,tree; int bio,surfaceBio; }
static final class Shared {final Planet planet; final Lands style; final boolean frontier; Shared(Noise n,Lands style,boolean frontier){planet=new Planet(n);this.style=style;this.frontier=frontier;} }
final Shared S; final Noise N; final double[] w=new double[BIO.length];final Col hc=new Col();
SpringOracle(int seed,Lands style,boolean frontier){N=new Noise(seed);S=new Shared(N,style,frontier);}
'''+land+'\n'+ '\n'.join(line for line in rivers.splitlines() if 'private double px(' in line or 'private double pz(' in line)+'''
List<Integer> springs(int gx,int gz){ArrayList<Integer> points=new ArrayList<>();
'''+select+'''
            points.add(i);points.add(j);
        }
        return points;
}
public static void main(String[] args){
    for(int seed:new int[]{5,-123,1337,-2147483647})for(int style=0;style<5;style++)for(int mode=0;mode<2;mode++){
        SpringOracle a=new SpringOracle(seed,Lands.of(style),mode==1);Random r=new Random(seed^style^mode);
        for(int k=0;k<24;k++){
            int gx,gz;if(k<16){gx=r.nextInt(21)-10;gz=r.nextInt(21)-10;}
            else if(k<22){gx=r.nextInt(301)-150;gz=r.nextInt(301)-150;}
            else{gx=k==22?Integer.MAX_VALUE:Integer.MIN_VALUE;gz=k==22?Integer.MIN_VALUE:Integer.MAX_VALUE;}
            List<Integer> pts=a.springs(gx,gz);
            System.out.printf("%d %d %d %d %d %d",seed,style,mode,gx,gz,pts.size()/2);
            for(int p:pts)System.out.print(" "+p);System.out.println();
        }
    }
}
}
'''
# Very large spring squares stress Java's coordinate wrapping but exceed the valid world domain
# and Gen.land's coast coordinate assumptions. Use large supported positions instead.
code=code.replace('gx=k==22?Integer.MAX_VALUE:Integer.MIN_VALUE;gz=k==22?Integer.MIN_VALUE:Integer.MAX_VALUE;', 'gx=k==22?100000:-100000;gz=k==22?-100000:100000;')
with tempfile.TemporaryDirectory() as d:
    p=Path(d);(p/'SpringOracle.java').write_text(code);(p/'Chunk.java').write_text('package hp; final class Chunk {static long key(int x,int z){return ((long)x<<32)|(z&0xffffffffL);}}')
    subprocess.run(['javac','-encoding','UTF-8','-d',d,str(hp/'Noise.java'),str(hp/'Lands.java'),str(hp/'Planet.java'),str(p/'Chunk.java'),str(p/'SpringOracle.java')],check=True)
    result=subprocess.check_output(['java','-cp',d,'hp.SpringOracle'],text=True)
rows=[list(map(int,line.split())) for line in result.splitlines()];assert len(rows)==960;assert all(len(row)==6+row[5]*2 and 0<=row[5]<=4 for row in rows)
fixture=root/'native/tools/spring_fixtures.txt'
if fixture.exists():assert fixture.read_text()==result
else:fixture.write_text(result)
counts=[sum(row[5]==n for row in rows) for n in range(5)]
print(f'PASS {len(rows)} original spring squares; ordered candidate count histogram {counts}; {sum(row[5] for row in rows)} candidates')
