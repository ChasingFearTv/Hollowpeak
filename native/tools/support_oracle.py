#!/usr/bin/env python3
"""Execute the original Harvest.above and Props.hangs in a minimal Java world.
Registration ranges are read from Blocks/Props/Home/Den source, not from Rust.
This is an extracted reference test, not a full Java game integration test.
"""
from pathlib import Path
import re, subprocess, tempfile, sys
root=Path(__file__).resolve().parents[2]
h=(root/'src/hp/Harvest.java').read_text()
p=(root/'src/hp/Props.java').read_text()
b=(root/'src/hp/Blocks.java').read_text()
home=(root/'src/hp/Home.java').read_text()
den=(root/'src/hp/Den.java').read_text()
above=next(x.strip() for x in h.splitlines() if x.strip().startswith('private void above('))
hangs=next(x.strip() for x in p.splitlines() if x.strip().startswith('public static boolean hangs('))
isprop=next(x.strip() for x in p.splitlines() if x.strip().startswith('public static boolean is('))
const=lambda text,name:int(re.search(r'\b'+name+r'\s*=\s*(\d+)\b',text).group(1))
props={k:const(p,k) for k in ('FIRST','LAST','FIRST2','LAST2','WHEAT','GRAPES','SIGN','BANNER','CHAIN','WEB','SHUTTERS','CORBEL','WALL_LAMP')}
# CROPS aliases GRAPES rather than a literal.

props['CROPS']=props['GRAPES']
registered=set(range(props['FIRST'],props['LAST']+1))|set(range(props['FIRST2'],props['LAST2']+1))
body=home[home.index('    static {\n'):home.index('    /** An item of the world')]
count=len(re.findall(r'(?m)^\s*(?:a|hold|sit|daily)\(',body))
assert count==54 and 'IDS[i] = 198 + i' in home
registered.update(range(198,198+count))
registered.update(const(den,k) for k in ('PLAIN','BRIGHT','CLOTH','MORE'))
assert 'range(50, 74, K_PLANT' in b and 'range(Props.WHEAT, Props.CROPS, K_PLANT' in b
consts={k:const(b,k) for k in ('STALAC','GLOWFRUIT','PALMTOP','TORCH','LANTERN','K_PLANT')}
code='''public class SupportOracle {
 static final int[] KIND=new int[256];
 static class Props {
 static final Object[] ALL=new Object[256];
 '''+''.join(f'static final int {k}={v};\n' for k,v in props.items())+hangs+isprop+'}'+''.join(f'static final int {k}={v};\n' for k,v in consts.items())+'''
 static class World {int[] words=new int[512]; int get(int x,int y,int z){return y<512?words[y]:0;}}
 static class Game {World world=new World();}
 Game g=new Game(); int removed;
 void remove(int x,int y,int z,int v){g.world.words[y]=0;removed++;}
 void give(int v,int x,int y,int z,int luck,boolean smelt){}
 '''+above+'''
 public static void main(String[] args){
 '''+''.join(f'Props.ALL[{i}]=new Object();' for i in sorted(registered))+'''
 for(int i=50;i<=74;i++)KIND[i]=K_PLANT;
 for(int i=Props.WHEAT;i<=Props.CROPS;i++)KIND[i]=K_PLANT;
 for(int id=0;id<256;id++){
  SupportOracle a=new SupportOracle();a.g.world.words[101]=id;a.above(0,100,0);
  System.out.println(a.removed);
 }
 }
 }
 '''
with tempfile.TemporaryDirectory() as d:
    f=Path(d)/'SupportOracle.java';f.write_text(code)
    subprocess.run(['javac','-d',d,str(f)],check=True)
    result=subprocess.check_output(['java','-cp',d,'SupportOracle'],text=True)
fixture=Path(__file__).with_name('support_fixtures.txt')
if '--generate' in sys.argv:fixture.write_text(result)
else:assert fixture.read_text()==result
assert len(result.splitlines())==256
print('PASS: 256 original support classification cases')
