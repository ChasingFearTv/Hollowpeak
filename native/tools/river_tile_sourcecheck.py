"""Compile/run actual CP45 stage against original Java owner/join code.
Reduced Rivers class, not a full JDK25 FFM or Windows build.
"""
from pathlib import Path
import re
import subprocess
import tempfile

root=Path(__file__).resolve().parents[2]
native=root/'native'
rivers=(root/'src/hp/Rivers.java').read_text()
bridge=(native/'bridge.ps1').read_text()
# Read actual PowerShell anchor strings, not duplicate approximations.
def literal(name):
    return re.search(r'^\$'+name+r"='([^\n]*)'$",bridge,re.M)[1]
seg=re.search(r'static final class Seg \{.*?\n    \}',rivers,re.S)[0]
decl,start,end,method=(literal(n) for n in ('tileDecl','tileStart','tileEnd','tileMethod'))
for anchor in (decl,start,end,method):
    assert rivers.count(anchor)==1,anchor
fstart,fend,fmethod=(literal(n) for n in ('finishStart','finishEnd','finishMethod'))
for anchor in (fstart,fend,fmethod):
    assert rivers.count(anchor)==1,anchor
fp=rivers.index(fstart);fq=rivers.index(fend,fp)+len('out.add(s);')
finish=rivers[fp:fq]
finish_replacement=re.search(r"\$finishReplacement=@'\n(.*?)\n'@",bridge,re.S)[1]
p=rivers.index(start);q=rivers.index(end,p)
original=rivers[p:q]
joins=rivers[rivers.index('    private static void joins('):rivers.index('    float[] fallsNear(')]
replacement=re.search(r"\$tileReplacement=@'\n(.*?)\n'@",bridge,re.S)[1]
# Verify generated selection code including scalar and verify dispatch syntax.
code='''package hp;
import java.util.*;
final class Rivers {
'''+seg+'''
static final class Live {static boolean VERIFY=true;}
static Seg[] dispatch(ArrayList<Seg> all){ Seg[] t;
'''+replacement+'\n'+end+'''
return t;
}
static void dispatchTrace(ArrayList<Seg> out,List<double[]> lakes,List<Long> ids,List<double[]> pts,List<Double> level,int id){
'''+finish_replacement+'''
}
static void finishTraceScalar(ArrayList<Seg> out,List<double[]> lakes,List<Long> ids,List<double[]> pts,List<Double> level,int id){
'''+finish+'''
}
static void finishTileScalar(ArrayList<Seg> all){HashMap<Long,Seg> best=new HashMap<>();
'''+original+'\n}\n'+joins+'''
public static void main(String[] args){
    for(boolean verify:new boolean[]{true,false}){
        Live.VERIFY=verify;
        ArrayList<Seg> input=new ArrayList<>();
        Seg a=new Seg();a.x0=3;a.x1=4;a.z0=5;a.z1=6;a.l0=70;a.l1=69;a.edge=1;a.river=1;a.size=1;a.w=2;a.cliff=a;input.add(a);
        Seg b=new Seg();b.x0=4;b.x1=6;b.z0=6;b.z1=7;b.l0=50;b.l1=49;b.edge=2;b.river=2;b.size=1;b.w=2;input.add(b);
        ArrayList<Seg> expected=new ArrayList<>(input);finishTileScalar(expected);
        RiverTileAssembly.verify(input,expected,Arrays.asList(dispatch(new ArrayList<>(input))));
        List<double[]> lakes=List.of(new double[]{4,6,12,68,0});List<Long> ids=List.of(1L);List<double[]> pts=List.of(new double[]{3,5,0});List<Double> level=List.of(70.0);
        ArrayList<Seg> e=RiverTraceFinish.copy(input),o=RiverTraceFinish.copy(input);
        finishTraceScalar(e,lakes,ids,pts,level,1);dispatchTrace(o,lakes,ids,pts,level,1);RiverTraceFinish.verify(e,o);
    }
    System.out.println("PASS generated dispatch verify and production paths; scalar="+RiverTileAssembly.SCALAR);
}
}
'''
with tempfile.TemporaryDirectory() as d:
    p=Path(d);(p/'Rivers.java').write_text(code)
    subprocess.run(['javac','-Xlint:all','-Werror','-encoding','UTF-8','-d',d,str(p/'Rivers.java'),str(native/'RiverTileAssembly.java'),str(native/'RiverTraceFinish.java'),str(native/'tools/RiverTileCheck.java'),str(native/'tools/RiverTraceCheck.java')],check=True)
    for cls in ('hp.RiverTileCheck','hp.RiverTraceCheck','hp.Rivers'):
        subprocess.run(['java','-cp',d,cls],cwd=root,check=True)
    subprocess.run(['java','-Dhp.scalarRiverFinish=true','-cp',d,'hp.Rivers'],cwd=root,check=True)
print('PASS original tile statements and generated dispatch compiled with actual CP45 Java helper and tests')
