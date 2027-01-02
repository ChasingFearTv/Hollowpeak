"""Run whole canonical Rivers vs CP45/46 stage adapters with synthetic land.
This is not the full Windows-generated bridge: earlier FFM substitutions are
intentionally omitted. Actual original Noise, priority flood, profile, segment
emission, joins, falls, and column shaping run on both sides.
"""
from pathlib import Path
import re
import subprocess
import tempfile

root=Path(__file__).resolve().parents[2]
native=root/'native'
original=(root/'src/hp/Rivers.java').read_text()
bridge=(native/'bridge.ps1').read_text()
def literal(name):
    return re.search(r'^\$'+name+r"='([^\n]*)'$",bridge,re.M)[1]
def block(name):
    return re.search(r"\$"+name+r"=@'\n(.*?)\n'@",bridge,re.S)[1]
def replace(s,a,b):
    assert s.count(a)==1,a
    return s.replace(a,b)
# Reproduce only the three stage adapter transformations, using the actual
# bridge anchors and here-strings. Keep canonical source unchanged on disk.
s=original
start,end,method,edge=(literal(n) for n in ('pathStart','pathEnd','pathMethod','pathEdge'))
p=s.index(start);q=s.index(end,p)
scalar=s[p:q].replace('continue spring;','return null;').replace('N.hash(','terrain.hash(')
for call in ('px','pz','height','next'):
    scalar=scalar.replace(call+'(','terrain.'+call+'(')
s=s[:p]+block('pathReplacement')+'\n'+s[q:]
s=replace(s,edge,'static final class Edge {')
s=replace(s,method,block('pathDispatch')+'\nstatic RiverPath.Result tracePathScalar(RiverPath.Terrain terrain,int i,int j){\n'+scalar+'\nreturn new RiverPath.Result(pts,lakes,ids,level,len,run);\n}\n'+method)
start,end,method=(literal(n) for n in ('finishStart','finishEnd','finishMethod'))
p=s.index(start);q=s.index(end,p)+len('out.add(s);');scalar=s[p:q]
s=s[:p]+block('finishReplacement')+'\n'+s[q:]
s=replace(s,method,'static void finishTraceScalar(ArrayList<Seg> out,List<double[]> lakes,List<Long> ids,List<double[]> pts,List<Double> level,int id){\n'+scalar+'\n}\n'+method)
start,end,method,decl=(literal(n) for n in ('tileStart','tileEnd','tileMethod','tileDecl'))
p=s.index(start);q=s.index(end,p);scalar=s[p:q]
s=s[:p]+block('tileReplacement')+'\n'+s[q:]
s=replace(s,decl,'ArrayList<Seg> all = new ArrayList<>();')
s=replace(s,method,'static void finishTileScalar(ArrayList<Seg> all){HashMap<Long,Seg> best=new HashMap<>();\n'+scalar+'\n}\n'+method)
# Also test the existing ordered index adapter in the candidate.
s=replace(s,literal('riverTrace'),'D.rivers.computeIfAbsent(key, k -> new RiverIndex(trace(gx, gz)))')
s=replace(s,literal('riverScan'),'RiverIndex.append(river(i,j),all,x0,z0,x1,z1);')
# Exact canonical Col, key, dry, and constants; synthetic land only.
gen=(root/'src/hp/Gen.java').read_text()
col=re.search(r'public static final class Col \{[^\n]*\}',gen)[0]
dry=re.search(r'static void dry\(Col o\) \{[^\n]*\}',gen)[0]
key=re.search(r'public static long key\(int cx, int cz\) \{[^\n]*\}',(root/'src/hp/Chunk.java').read_text())[0]
sea=re.search(r'\bSEA = (\d+)',(root/'src/hp/Blocks.java').read_text())[1]
cs=re.search(r'\bCS = (\d+)',(root/'src/hp/Blocks.java').read_text())[1]
fall=re.search(r'\bFALL = (\d+)',(root/'src/hp/Chunk.java').read_text())[1]
fixture='''package hp;
import java.util.*;
import java.security.MessageDigest;
import java.nio.ByteBuffer;
final class PipelineFixture {
    static final MessageDigest digest;
    static {try{digest=MessageDigest.getInstance("SHA-256");}catch(Exception e){throw new AssertionError(e);}}
    static final ByteBuffer word=ByteBuffer.allocate(8);
    static long count,tiles,wet;
    static void put(long v){word.putLong(0,v);digest.update(word.array());}
    static void put(float v){put(Float.floatToRawIntBits(v));}
    static void put(double v){put(Double.doubleToRawLongBits(v));}
    static void segments(List<Rivers.Seg> segs){
        put(segs.size());count+=segs.size();
        for(Rivers.Seg g:segs){
            put(g.x0);put(g.z0);put(g.x1);put(g.z1);put(g.l0);put(g.l1);put(g.w);put(g.slope);put(g.up);put(g.depth);put(g.size);put(g.dx);put(g.dz);put(g.side);put(g.edge);put(g.river);put(g.lake?1:0);
            if(g.cliff==null)put(0);else{put(1);put(g.cliff.x0);put(g.cliff.z0);put(g.cliff.edge);put(g.cliff.up);put(g.cliff==g?1:0);}
        }
    }
    public static void main(String[] args){
        for(int seed:new int[]{5,-123,2026}){
            Gen gen=new Gen(seed);Rivers r=new Rivers(gen,new Rivers.Data());
            for(List<Rivers.Seg> trace:r.riversNear(0,0,880))segments(trace);
            for(int z=-256;z<=256;z+=128)for(int x=-256;x<=256;x+=128){
                segments(Arrays.asList(r.near(x,z)));tiles++;
                for(float v:r.fallsNear(x,z))put(v);
                for(int j=0;j<4;j++)for(int i=0;i<4;i++){
                    Gen.Col o=gen.land(x+4+32*i,z+4+32*j,new Gen.Col());r.shape(x+4+32*i,z+4+32*j,o);
                    if(o.wl>=0)wet++;
                    put(o.h);put(o.wl);put(o.fall);put(o.edge);put(o.fx);put(o.fz);put(o.foam);put(o.near);put(o.ww);put(o.river);
                }
            }
        }
        if(count==0||wet==0)throw new AssertionError("pipeline fixture coverage");
        System.out.println("segments="+count+" tiles="+tiles+" wet columns="+wet+" sha256="+HexFormat.of().formatHex(digest.digest()));
    }
}
'''
with tempfile.TemporaryDirectory() as d:
    p=Path(d)
    (p/'Blocks.java').write_text('package hp; final class Blocks {static final int SEA='+sea+',CS='+cs+';}')
    (p/'Chunk.java').write_text('package hp; final class Chunk {static final int FALL='+fall+'; '+key+'}')
    (p/'Gen.java').write_text('''package hp; final class Gen {
        '''+col+'\n'+dry+'''
        static final class Style {double wet=1;}
        static final class Shared {Style style=new Style();}
        final Shared S=new Shared();final Noise N;
        Gen(int seed){N=new Noise(seed);}
        Col land(double x,double z,Col o){
            o.h=220-.085*Math.abs(x+z*.12)+12*N.n2(x*.004,z*.004);
            o.mm=.55;o.land=1;o.wd=0;o.bio=0;o.river=0;return o;
        }
    }''')
    (p/'PipelineFixture.java').write_text(fixture)
    (p/'Live.java').write_text('package hp; final class Live {static final boolean VERIFY=Boolean.getBoolean("hp.verify");}')
    common=[str(p/n) for n in ('Blocks.java','Chunk.java','Gen.java','PipelineFixture.java','Live.java')]+[str(root/'src/hp/Noise.java')]
    helper=[str(native/n) for n in ('RiverPath.java','RiverTraceFinish.java','RiverTileAssembly.java','RiverIndex.java')]
    outs=[]
    for name,src,extra in [('canonical',original,[]),('candidate',s,helper)]:
        dest=p/name;dest.mkdir();(p/'Rivers.java').write_text(src)
        subprocess.run(['javac','-Xlint:all','-Werror','-encoding','UTF-8','-d',str(dest),str(p/'Rivers.java'),*common,*extra],check=True)
        modes=[[]] if name=='canonical' else [[],['-Dhp.verify=true'],['-Dhp.scalarRiverFinish=true']]
        for mode in modes:
            out=subprocess.check_output(['java','-Xmx512m',*mode,'-cp',str(dest),'hp.PipelineFixture'],text=True,timeout=120).strip()
            print(name,mode,out,flush=True);outs.append(out)
    assert all(v==outs[0] for v in outs),'whole pipeline mismatch'
print('PASS whole canonical river pipeline equals candidate, verify and scalar fallback on synthetic land')
