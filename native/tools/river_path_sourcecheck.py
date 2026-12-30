"""Compile the actual CP46 helper against extracted canonical path statements.
Local reduced class; full Windows bridge/worker validation is separate.
"""
from pathlib import Path
import re
import subprocess
import tempfile

root=Path(__file__).resolve().parents[2]
native=root/'native'
rivers=(root/'src/hp/Rivers.java').read_text()
bridge=(native/'bridge.ps1').read_text()
def literal(name):
    return re.search(r'^\$'+name+r"='([^\n]*)'$",bridge,re.M)[1]
def block(name):
    return re.search(r"\$"+name+r"=@'\n(.*?)\n'@",bridge,re.S)[1]
start,end,method,edge=(literal(n) for n in ('pathStart','pathEnd','pathMethod','pathEdge'))
for anchor in (start,end,method,edge):
    assert rivers.count(anchor)==1,anchor
p=rivers.index(start);q=rivers.index(end,p)
original=rivers[p:q].replace('continue spring;','return null;').replace('N.hash(','terrain.hash(')
for call in ('px','pz','height','next'):
    original=original.replace(call+'(','terrain.'+call+'(')
edge_decl=re.search(r'private static final class Edge \{[^\n]*\}',rivers)[0].replace('private static','static',1)
constants='\n'.join(re.search(r'(?:public )?static final '+typ+' '+name+r' = [^;]+;',rivers)[0] for typ,name in [('double','STEP'),('int','REACH'),('double','SEALEVEL')])
sea=re.search(r'\bSEA = (\d+)',(root/'src/hp/Blocks.java').read_text())[1]
key=re.search(r'public static long key\(int cx, int cz\) \{[^\n]*\}',(root/'src/hp/Chunk.java').read_text())[0]
code='''package hp;
import java.util.*;
import static hp.Blocks.SEA;
final class Rivers {
'''+constants+'\n'+edge_decl+'''
private final RiverPath.Terrain provider;
private final Noise N=new Noise(0);
Rivers(RiverPath.Terrain provider){this.provider=provider;}
private double px(int i,int j){return provider.px(i,j);}
private double pz(int i,int j){return provider.pz(i,j);}
private double height(int i,int j){return provider.height(i,j);}
private Edge next(int i,int j){return provider.next(i,j);}
'''+block('pathDispatch')+'''
static RiverPath.Result tracePathScalar(RiverPath.Terrain terrain,int i,int j){
'''+original+'''
return new RiverPath.Result(pts,lakes,ids,level,len,run);
}
// Compile the actual replacement and check that all downstream inputs remain available.
private RiverPath.Result dispatch(int i,int j){
    spring: for(int t=0;t<1;t++){
'''+block('pathReplacement')+'''
        return new RiverPath.Result(pts,lakes,ids,level,len,path.run());
    }
    return null;
}
public static void main(String[] args){
    RiverPath.Terrain t=new RiverPath.Terrain(){
        public double px(int i,int j){return i*STEP;}
        public double pz(int i,int j){return j*STEP;}
        public double height(int i,int j){return i==6?114:200;}
        public Edge next(int i,int j){Edge e=new Edge();e.cells=new int[]{1,0,2,0,3,0,4,0,5,0,6,0};e.to=Chunk.key(6,0);return e;}
        public double hash(int i,int j,int salt){return new Noise(0).hash(i,j,salt);}
    };
    Rivers r=new Rivers(t);RiverPath.Result expected=tracePathScalar(t,0,0);
    for(boolean verify:new boolean[]{true,false}){Live.VERIFY=verify;RiverPath.verify(expected,r.dispatch(0,0));}
    System.out.println("PASS generated path adapter: scalar="+RiverTileAssembly.SCALAR);
}
}
'''
with tempfile.TemporaryDirectory() as d:
    p=Path(d)
    (p/'Rivers.java').write_text(code)
    (p/'Blocks.java').write_text('package hp; final class Blocks { static final int SEA='+sea+'; }')
    (p/'Chunk.java').write_text('package hp; final class Chunk { '+key+' }')
    (p/'Live.java').write_text('package hp; final class Live { static boolean VERIFY=true; }')
    # Only the diagnostic flag is needed here; CP45 has its own real helper suite.
    (p/'RiverTileAssembly.java').write_text('package hp; final class RiverTileAssembly { static final boolean SCALAR=Boolean.getBoolean("hp.scalarRiverFinish"); }')
    subprocess.run(['javac','-Xlint:all','-Werror','-encoding','UTF-8','-d',d,*map(str,p.glob('*.java')),str(root/'src/hp/Noise.java'),str(native/'RiverPath.java'),str(native/'tools/RiverPathCheck.java')],check=True)
    for cmd in (['hp.RiverPathCheck'],['hp.Rivers']):
        subprocess.run(['java','-cp',d,*cmd],cwd=root,check=True)
    subprocess.run(['java','-Dhp.scalarRiverFinish=true','-cp',d,'hp.Rivers'],cwd=root,check=True)
print('PASS actual CP46 helper, canonical path, Noise, diagnostic dispatch and strict javac')
