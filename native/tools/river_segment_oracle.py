"""Execute the original Java segment emission stage and capture raw words."""
from pathlib import Path
import subprocess,tempfile,re
root=Path(__file__).resolve().parents[2]; hp=root/'src/hp'; native=root/'native'
rivers=(hp/'Rivers.java').read_text(); a=rivers.index('            double gone = 0; Seg cliff = null;'); b=rivers.index('            for (double[] k : lakes)',a)
stage=rivers[a:b].replace('out.add(g);','out.add(g);sourceEdges.add(k);')
seg=re.search(r'static final class Seg \{.*?\n    \}',rivers,re.S)[0]
code='''package hp;
import java.util.*;
import static hp.Noise.*;
final class Rivers {
'''+seg+'''
}
public final class RiverSegmentOracle {
static void run(int seed,ArrayList<double[]> pts,ArrayList<Long> ids,ArrayList<Double> level,double[] len,double[] great,double[] wide){
    Noise N=new Noise(seed);int id=seed,nodes=ids.size();ArrayList<Rivers.Seg> out=new ArrayList<>();ArrayList<Integer> sourceEdges=new ArrayList<>();
'''+stage.replace('Seg ','Rivers.Seg ').replace('new Seg()','new Rivers.Seg()')+'''
    System.out.print((pts.size()-1)+" "+out.size());
    for(int k=0;k+1<pts.size();k++){
        double[] a=pts.get(k),b=pts.get(k+1);int st=Math.min(nodes-1,(int)((a[2]+b[2])/2));double la=level.get(st),drop=la-level.get(Math.min(nodes-1,st+1)),L=Math.max(1,len[st]);long ek=ids.get(st);int eh=(int)(ek^ek>>>32)*31+(int)ek;double most=4.5+13*Math.pow(N.hash(eh,0,811),1.6);int falls=great[st]>0?1:drop>2&&drop/L>.16?(int)Math.ceil(drop/most):0;
        double[] e={a[0],a[1],b[0],b[1],a[2]-st,b[2]-st,la,drop,L,Math.hypot(b[0]-a[0],b[1]-a[1]),wide[st],wide[Math.min(nodes-1,st+1)],.5*(N.hash(eh,1,812)-.5),falls,great[st]>0?1:0};
        for(double x:e)System.out.print(" "+Long.toHexString(Double.doubleToRawLongBits(x)));
    }
    IdentityHashMap<Rivers.Seg,Integer> map=new IdentityHashMap<>();for(int k=0;k<out.size();k++)map.put(out.get(k),k);
    for(int k=0;k<out.size();k++){
        Rivers.Seg g=out.get(k);float[] fields={g.x0,g.z0,g.x1,g.z1,g.l0,g.l1,g.w,g.slope,g.up,g.depth,g.size,g.dx,g.dz,g.side};
        for(float x:fields)System.out.print(" "+Integer.toHexString(Float.floatToRawIntBits(x)));
        System.out.print(" "+Integer.toHexString(sourceEdges.get(k))+" "+Integer.toHexString(g.cliff==null?-1:map.get(g.cliff)));
    }System.out.println();
}
public static void main(String[] args){
    Random r=new Random(430021);for(int c=0;c<96;c++){
        int n=2+r.nextInt(16);ArrayList<double[]> pts=new ArrayList<>();ArrayList<Long> ids=new ArrayList<>();ArrayList<Double> level=new ArrayList<>();double[] len=new double[n],great=new double[n],wide=new double[n];double x=r.nextInt(20000)-10000,z=r.nextInt(20000)-10000,h=400+r.nextInt(1000);
        for(int k=0;k<n;k++){ids.add(r.nextLong());level.add(h);h-=c%4==0?r.nextInt(2):r.nextInt(80);wide[k]=r.nextDouble()*8;}
        pts.add(new double[]{x,z,0});
        for(int k=0;k<n-1;k++){
            int steps=2+r.nextInt(5);if(c%9==0)steps=2;
            for(int j=1;j<=steps;j++){double dx=c%11==0&&j==1?0:1+r.nextDouble()*20,dz=c%11==0&&j==1?0:r.nextDouble()*10-5;x+=dx;z+=dz;len[k]+=Math.hypot(dx,dz);pts.add(new double[]{x,z,k+(double)j/steps});}
            if(c%3==0&&k%2==0)great[k]=Math.max(1,level.get(k)-level.get(k+1));
        }
        run(r.nextInt(),pts,ids,level,len,great,wide);
    }
}}
'''
with tempfile.TemporaryDirectory() as d:
    p=Path(d);(p/'RiverSegmentOracle.java').write_text(code)
    subprocess.run(['javac','-encoding','UTF-8','-d',d,str(hp/'Noise.java'),str(p/'RiverSegmentOracle.java')],check=True)
    result=subprocess.check_output(['java','-cp',d,'hp.RiverSegmentOracle'],text=True)
fixture=native/'tools/river_segment_fixtures.txt'
if fixture.exists(): assert fixture.read_text()==result
else: fixture.write_text(result)
rows=[line.split() for line in result.splitlines()];assert len(rows)==96
assert all(len(row)==2+15*int(row[0])+16*int(row[1]) for row in rows)
print('PASS',len(rows),'original Java segment profiles;',sum(int(row[0]) for row in rows),'edges;',sum(int(row[1]) for row in rows),'segments')
# Exercise the actual Java pack/unpack helper with an oracle-backed stand-in
# for the native call. This is not a substitute for the real FFM gate.
helper=code.replace('public final class RiverSegmentOracle {','public final class RiverSegmentOracle {\nstatic final RiverSegments emitter=new RiverSegments();')
helper=helper.replace('    System.out.print((pts.size()-1)+" "+out.size());','    RiverSegments.verify(out,emitter.emit(N,id,pts,ids,level,len,great,wide));\n    System.out.print((pts.size()-1)+" "+out.size());')
stub='''package hp;
import java.nio.file.*;import java.util.*;
final class Kernels {
static final int RIVER_PROFILE_MAX=16384;
static final List<String> rows;
static {try{rows=Files.readAllLines(Path.of("native/tools/river_segment_fixtures.txt"));}catch(Exception e){throw new RuntimeException(e);}}
static int next;
static boolean riverSegments(int n,int cap,double[] in,int[] out){
    String[] w=rows.get(next++).split(" ");int count=Integer.parseInt(w[1]);if(n!=Integer.parseInt(w[0])||cap<count)throw new AssertionError("capacity");int p=2;
    for(int i=0;i<n*RiverSegments.INPUT;i++)if(Double.doubleToRawLongBits(in[i])!=Long.parseUnsignedLong(w[p++],16))throw new AssertionError("input "+i);
    out[0]=count;for(int i=1;i<=count*RiverSegments.OUTPUT;i++)out[i]=(int)Long.parseUnsignedLong(w[p++],16);
    return true;
}}
'''
with tempfile.TemporaryDirectory() as d:
    p=Path(d);(p/'RiverSegmentOracle.java').write_text(helper);(p/'Kernels.java').write_text(stub)
    subprocess.run(['javac','-encoding','UTF-8','-d',d,str(hp/'Noise.java'),str(p/'RiverSegmentOracle.java'),str(p/'Kernels.java'),str(native/'RiverSegments.java')],check=True)
    checked=subprocess.check_output(['java','-cp',d,'hp.RiverSegmentOracle'],cwd=root,text=True)
    assert checked==result
print('PASS actual Java pack/unpack and scratch reuse on 96 profiles with oracle-backed stub')
