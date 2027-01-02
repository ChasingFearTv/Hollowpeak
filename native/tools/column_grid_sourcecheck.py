#!/usr/bin/env python3
"""Check the CP39 bridge source wiring with JDK21-compatible API stubs.

Does not execute native FFM or stand in for the real Windows validation gate.
"""
from pathlib import Path
import re, subprocess, tempfile
root=Path(__file__).resolve().parents[2]
native=root/'native'; hp=root/'src/hp'
k=(native/'Kernels.java').read_text(); rust=(native/'src/kernels.rs').read_text(); script=(native/'bridge.ps1').read_text()
def args(s):
    depth=0; result=[]; start=0
    for i,c in enumerate(s):
        if c in '([':depth+=1
        elif c in ')]':depth-=1
        elif c==',' and depth==0:result.append(s[start:i].strip());start=i+1
    if s[start:].strip():result.append(s[start:].strip())
    return result
for var,name in [('baseGridStage','base_land_grid'),('drainageStage','drainage_height_block'),('riverGridStage','river_shape_grid')]:
    signature=re.search(r'bind\("'+name+r'",(.*?)\);',k,re.S)[1]
    declaration=re.search(r'fn '+name+r'\((.*?)\)\s*\{',rust,re.S)[1]
    invocation=re.search(r'\b'+var+r'\.invokeExact\((.*?)\);',k,re.S)[1]
    counts=[len(args(x)) for x in (signature,declaration,invocation)]
    assert len(set(counts))==1,(name,counts)
    for layout,parameter in zip(args(signature),args(declaration)):
        assert (layout=='JAVA_INT' and parameter.endswith(':i32')) or (layout=='ADDRESS' and (':*mut ' in parameter or ':*const ' in parameter)),(name,layout,parameter)
    print('PASS FFM source arity/types',name,counts[0])
assert 'kernel_abi() -> i32 { 39 }' in rust and 'actual!=39' in k
assert 'use super::{FIELD, density_field::{crag, ss}, noise::Noise};' in (native/'src/islands.rs').read_text()
assert 'pub(super) fn ss(' in (native/'src/density_field.rs').read_text() and 'pub(super) fn crag(' in (native/'src/density_field.rs').read_text()
# Compile the actual modified Kernels methods and the Rivers adapter generated
# by bridge.ps1. Use the original Gen.land, Col, dry and column definitions in
# a minimal host, not invented field types. FFM itself is only a stub here.
part=k[k.index('    static final MethodHandle baseLand='):k.index('    static final MethodHandle meshDensity=')]
part+=k[k.index('    static final MethodHandle riverShape='):k.index('    static final MethodHandle growTree=')]
original=(hp/'Gen.java').read_text()
arrays='\n'.join(re.search(r'private static final '+typ+r' '+name+r' = \{.*?\};',original,re.S)[0] for typ,name in [(r'double\[\]\[\]','BIO'),(r'int\[\]','ID'),(r'double\[\]\[\]','SHAPE')])
col=re.search(r'public static final class Col \{[^\n]+\}',original)[0]
crest=re.search(r'private static double crest\([^\n]+',original)[0]
land=original[original.index('    Col land(double x, double z, Col o)'):original.index('    double over(double x, double y, double z)')]
dry=re.search(r'static void dry\(Col o\)[^\n]+',original)[0]
column=re.search(r'public Col column\(double x, double z, Col o\)[^\n]+',original)[0]
assert original.count('column(X0 + i - 1 + .5, Z0 + j - 1 + .5, cols[i + j * W]);')==1
assert original.count('public void generate(Chunk ck) {')==1
# Extract the exact new PowerShell-injected sampling hook, then compile it too.
sample=re.search(r"\$gen=\$gen.Replace\(\$sample\[0\],'(.*?)'\+\$sample\[0\]\+'(.*?)'\)",script,re.S)
assert sample
sample_code=sample[1]+next(line for line in original.splitlines() if 'column(X0 + i - 1 + .5, Z0 + j - 1 + .5, cols[i + j * W]);' in line)+sample[2]
minimal='''package hp;
import static hp.Noise.*;
final class Gen {
static final int SEA=114;
'''+arrays+'\n'+col+'\n'+crest+'\n'+dry+'\n'+column+'''
static final class Shared {final Planet planet; final Lands style; final int seed; boolean frontier=true; final Noise n;
Shared(int seed,Lands style){this.seed=seed;this.style=style;n=new Noise(seed);planet=new Planet(n);}}
final Shared S; final Noise N; final Rivers rivers; final double[] w=new double[BIO.length];
Gen(Shared s){S=s;N=s.n;rivers=new Rivers(this,new Rivers.Data());}
'''+land+'''
void sample(int X0,int Z0,int W,Col[] cols,Kernels kernels){
'''+sample_code+'\n}\n}'
rivers=(hp/'Rivers.java').read_text()
loop=re.search(r"\$heightLoop='([^']+)'",script)[1]
replacement=re.search(r"\$rivers=\$rivers.Replace\(\$heightLoop,'(.*?)'\+\$heightLoop\+'(.*?)'\)",script,re.S)
assert replacement and rivers.count(loop)==1 and rivers.count('private float[] lastBlock;')==1
rivers=rivers.replace('private float[] lastBlock;','private float[] lastBlock, verifyHeightBlock;').replace(loop,replacement[1]+loop+replacement[2])
shape=re.search(r"\$shape='([^']+)'",script)[1]
replacement=re.search(r"\$rivers=\$rivers.Replace\(\$shape,'(.*?)'\)",script,re.S)
assert replacement and rivers.count(shape)==1
rivers=rivers.replace(shape,replacement[1])
with tempfile.TemporaryDirectory() as tmp:
    p=Path(tmp)
    (p/'Kernels.java').write_text('''package hp;
import java.lang.invoke.MethodHandle;
final class Kernels {
 static final Object JAVA_INT=new Object(),JAVA_DOUBLE=new Object(),ADDRESS=new Object();
 static MethodHandle bind(String n,Object... args){return null;}
'''+part+'\n}')
    (p/'Gen.java').write_text(minimal);(p/'Rivers.java').write_text(rivers)
    (p/'Support.java').write_text('''package hp;
class MemorySegment {static MemorySegment ofArray(Object o){return new MemorySegment();} MemorySegment asSlice(long a,long b){return this;}}
class Live {static final boolean VERIFY=false,NATIVE_LAND=true,COLUMN_BATCH=true;}
class Chunk {static final int FALL=8; static long key(int x,int z){return ((long)x<<32)|(z&0xffffffffL);}}
class Blocks {static final int SEA=114,CS=32;}
''')
    subprocess.run(['javac','-encoding','UTF-8','-d',tmp,*[str(p/name) for name in ['Kernels.java','Gen.java','Rivers.java','Support.java']],*[str(hp/name) for name in ['Noise.java','Lands.java','Planet.java']],str(native/'GridRows.java'),str(native/'tools/ColumnGridCheck.java')],check=True)
print('PASS CP39 generated Java sampling/river/height hooks, Kernels methods and direct FFM test compile against original source plus FFM stubs (not real FFM)')
