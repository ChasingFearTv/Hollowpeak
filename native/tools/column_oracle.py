#!/usr/bin/env python3
"""Generate column-preparation test digests from the unchanged original Gen.java.
Requires Python 3 and a JDK (21+ sufficient for this isolated Java oracle).
This checks the source stage, not the Rust binary or FFM bridge.
"""
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
FIELDS = 'h wl fall edge fx fz foam mm sx sz s A'.split()

def stage():
    lines = (ROOT / 'src/hp/Gen.java').read_text().splitlines()
    start = [i for i, line in enumerate(lines) if line.strip().startswith('boolean[] bank = null;')]
    end = [i for i, line in enumerate(lines) if 'mh = Math.max(Math.max(mh, o.h + o.A)' in line]
    assert len(start) == len(end) == 1 and end[0] - start[0] == 7
    return '\n'.join(lines[start[0]:end[0]+1])

def main():
    # Compile the actual original loop and the actual Java math helpers, not a Python reimplementation.
    noise = (ROOT / 'src/hp/Noise.java').read_text().splitlines()
    helpers = [line for line in noise if line.strip().startswith(('public static double clamp(', 'public static double ss('))]
    assert len(helpers) == 2
    code = '''public final class ColumnOracle {
static final int CS=32, W=34, SEA=114;
static final class Col { double ''' + ','.join(FIELDS) + '''; }
''' + '\n'.join(helpers) + '''
static long mix(long h,long v){return (h^v)*0x100000001b3L;}
static long run(int test, boolean CUBIC){
  Col[] cols=new Col[W*W]; double mh=0;
  for(int i=0;i<cols.length;i++){
    int x=i%W,z=i/W; Col o=cols[i]=new Col();
    boolean wet=(x*7+z*13+test*3)%11<4;
    o.wl=wet?113.+((x+z*3+test)%15)/4.:-1.;
    o.fall=wet&&(x+z+test)%9==0?o.wl+2.:0.;
    o.h=108.+((x*3+z*5+test*7)%93)/4.;
    o.edge=((x+z+test)%23)/2.; o.fx=.25; o.fz=-.5; o.foam=.75;
    o.mm=((x*2+z+test)%9)/8.;
  }
''' + stage() + '''
  long hash=0xcbf29ce484222325L;
  for(Col o:cols)for(double v:new double[]{''' + ','.join('o.'+f for f in FIELDS) + '''})hash=mix(hash,Double.doubleToLongBits(v));
  for(int i=0;i<CS*CS;i++)hash=mix(hash,hold==null?0:hold[i]);
  return mix(hash,Double.doubleToLongBits(mh));
}
public static void main(String[] args){for(int i=0;i<4;i++)for(boolean cubic:new boolean[]{false,true})System.out.printf("%016x%n",run(i,cubic));}
}
'''
    with tempfile.TemporaryDirectory() as d:
        p = Path(d)/'ColumnOracle.java'
        p.write_text(code)
        subprocess.run(['javac', str(p)], check=True)
        result = subprocess.check_output(['java','-cp', d,'ColumnOracle'],text=True).splitlines()
    assert len(result)==8
    print(', '.join('0x'+x+'u64' for x in result))
    rust = (ROOT/'native/src/column_prep.rs').read_text()
    if 'EXPECTED_HASHES' not in rust:
        for value in result:
            assert '0x'+value+'u64' in rust, f'Oracle digest changed: {value}'
        print('8 original Java fixture digests match recorded Rust expectations (Rust not executed).')
if __name__=='__main__': main()
