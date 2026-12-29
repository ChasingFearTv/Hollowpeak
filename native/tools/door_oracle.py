#!/usr/bin/env python3
"""Run original Harvest.door and Player's direction/reach expressions in isolation.
The stub supplies a two-cell world; it does not replace full live bridge tests.
"""
from pathlib import Path
import re, subprocess, sys, tempfile
root = Path(__file__).resolve().parents[2]
harvest = (root/'src/hp/Harvest.java').read_text()
player = (root/'src/hp/Player.java').read_text()
blocks = (root/'src/hp/Blocks.java').read_text()
method = next(line.strip() for line in harvest.splitlines() if line.strip().startswith('void door(int '))
assert re.search(r'\bDOOR = 77\b', blocks)
direction = re.search(r'int dir = (Math\.abs\(Math\.sin\(yaw\)\).*?), v = Build\.building',player).group(1)
reach = re.search(r'reach = (g\.creative \? 8 : 5\.2);',player).group(1)
code = '''import java.util.Random;
public class DoorOracle {
    static final int DOOR=77;
    static class World {
        int[] v={77,77|2048};
        int writes=0, depth=0;
        int get(int x,int y,int z){return v[y];}
        int id(int x,int y,int z){return get(x,y,z)&255;}
        void begin(){depth++;} void end(){depth--;}
        void set(int x,int y,int z,int word,int density){if(depth!=1)throw new AssertionError();v[y]=word;writes++;}
    }
    static class Openings {void change(G g,int x,int y,int z,boolean open){if(y!=0)throw new AssertionError();}}
    static class Sound {void at(String key,double x,double y,double z,double gain,double pitch) {}}
    static class G { World world=new World(); Openings openings=new Openings(); Sound sound=new Sound(); Random rnd=new Random(5); boolean creative; }
    G g=new G();
    '''+method+'''
    int direction(double yaw){return '''+direction+''';}
    double reach(){return '''+reach+''';}
    public static void main(String[] args) {
        DoorOracle a=new DoorOracle();
        for(double yaw:new double[]{Math.PI/2,-Math.PI/2,Math.PI,0}) {
            int dir=a.direction(yaw);
            for(int open=0;open<2;open++)for(int upper=0;upper<2;upper++) {
                int low=DOOR|dir<<8|open<<10, high=low|2048;
                a.g.world=new World();a.g.world.v=new int[]{low,high};
                a.door(0,upper,0);
                if(a.g.world.depth!=0||a.g.world.writes!=2)throw new AssertionError();
                System.out.printf("%d %d %d %d %d%n",low,high,upper,a.g.world.v[0],a.g.world.v[1]);
            }
        }
        a.g.creative=false;if(a.reach()!=5.2)throw new AssertionError();
        a.g.creative=true;if(a.reach()!=8)throw new AssertionError();
    }
}
'''
with tempfile.TemporaryDirectory() as tmp:
    file=Path(tmp)/'DoorOracle.java';file.write_text(code)
    subprocess.run(['javac','-encoding','UTF-8','-d',tmp,str(file)],check=True)
    result=subprocess.check_output(['java','-cp',tmp,'DoorOracle'],text=True)
    fixture=Path(__file__).with_name('door_fixtures.txt')
    if '--generate' in sys.argv: fixture.write_text(result)
    else: assert fixture.read_text()==result, 'Original door fixtures changed'
    assert len(result.splitlines())==16
    print('PASS: 16 original two-cell door actions and both original interaction reach values')
