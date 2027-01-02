"""Run the actual CPU exporter against extracted original Paint.paint pixels.
No OpenGL or native GPU required. Generated packs remain temporary.
"""
from pathlib import Path
import tempfile, subprocess, hashlib
ROOT=Path(__file__).resolve().parents[2];NATIVE=ROOT/'native'
source=(ROOT/'src/engine/gfx/Paint.java').read_text()
start=source.index('public final class Paint'); end=source.index('    /** r soft clouds')
base=source[start:end]
loop=source[source.index('        int N = 512; ByteBuffer'):source.index('        int t = Gpu.tex(GL_RGBA8')]
reference='''package engine.gfx;
import java.nio.*; import java.util.stream.IntStream; import java.nio.file.*;
'''+base+'''public static void main(String[] args) throws Exception {
'''+loop+'''byte[] out=new byte[N*N*4];d.get(out);Files.write(Path.of("reference.rgba"),out);
}}
'''
with tempfile.TemporaryDirectory() as tmp:
    p=Path(tmp);(p/'Paint.java').write_text(reference)
    (p/'native/target').mkdir(parents=True)
    subprocess.run(['javac','-d',tmp,str(p/'Paint.java'),str(NATIVE/'WaterPaint.java'),str(NATIVE/'WeatherMaps.java'),str(ROOT/'src/hp/Noise.java')],check=True)
    for cls in ['engine.gfx.Paint','hp.WaterPaint','hp.WeatherMaps']:
        subprocess.run(['java','-cp',tmp,cls],cwd=tmp,check=True,stdout=subprocess.DEVNULL)
    paint=(p/'native/target/paint.hp1').read_bytes();red=(p/'native/target/clouds.hp1').read_bytes();ref=(p/'reference.rgba').read_bytes()
    assert paint[:4]==b'HPP1' and paint[4:4+512*512*4]==ref
    print('PASS actual exporter matches all',len(ref),'original Paint.paint base RGBA bytes')
    off=4;n=512;prev=ref;count=0
    while n:
        length=n*n*4;assert paint[off:off+length]==prev
        off+=length;count+=n*n
        if n==1:break
        m=n//2;next_=bytearray(m*m*4)
        for y in range(m):
            for x in range(m):
                for c in range(4):
                    q=(2*x+2*y*n)*4+c
                    next_[(x+y*m)*4+c]=(prev[q]+prev[q+4]+prev[q+n*4]+prev[q+n*4+4]+2)//4
        prev=next_;n=m
    assert off==len(paint) and paint[4::4]==red[:count]
    print('PASS',count,'mip texels, all',count*4,'RGBA bytes, red chain identical to actual WeatherMaps exporter')
    assert len(set(paint[5::4]))>10 and len(set(paint[6::4]))>10
    print('HPP1 SHA256',hashlib.sha256(paint).hexdigest())
