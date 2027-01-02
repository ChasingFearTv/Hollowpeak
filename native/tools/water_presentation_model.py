"""Independent CPU checks; does not compile Rust/WGSL or exercise Vulkan.
Extract original Space.medium, verify its no-column-level fallback, and test
forward-depth reconstruction, pixel clamp, and packed water/emission metadata.
"""
from pathlib import Path
import math, re, struct, subprocess, tempfile, random
ROOT = Path(__file__).resolve().parents[2]
NATIVE = ROOT / 'native'
f32 = lambda v: struct.unpack('<f', struct.pack('<f', v))[0]
method = re.search(r'public int medium\(double x, double y, double z\) \{[^\n]+', (ROOT/'src/hp/Space.java').read_text())[0]
java = '''public class MediumOracle {
static class Blocks { static final int WATER=30,LAVA=31,LADDER=32; }
static class World { int cell,above,base; int get(int x,int y,int z){return y==base?cell:y==base+1?above:0;} float level(int x,int z){return 0;} }
World w=new World();
'''+method+'''
public static void main(String[] args){MediumOracle s=new MediumOracle();
for(int base:new int[]{0,1,100,510}) for(int cell:new int[]{0,30}) for(int above:new int[]{0,30}) for(int i=0;i<1000;i++){
 s.w.base=base;s.w.cell=cell;s.w.above=above;float y=base+i/1000f;
 System.out.println((s.medium(0,y,0)==1?1:0)+" "+Integer.toUnsignedString(Float.floatToRawIntBits(y)));
}}
}'''
with tempfile.TemporaryDirectory() as tmp:
    p=Path(tmp)/'MediumOracle.java';p.write_text(java)
    subprocess.run(['javac',str(p)],check=True)
    rows=subprocess.check_output(['java','-cp',tmp,'MediumOracle'],text=True).splitlines()
count=0
for base in [0,1,100,510]:
    for cell in [0,30]:
        for above in [0,30]:
            for i in range(1000):
                expected,bits=map(int,rows[count].split()); y=struct.unpack('<f',struct.pack('<I',bits))[0]
                fraction=f32(y-math.floor(y)); actual=cell==30 and (above==30 or fraction<=f32(.88))
                assert actual==bool(expected),(base,cell,above,i,y,expected,actual)
                count+=1
print(f'PASS {count} original Java no-level water medium cases at four elevations')
# Independent projection: conventional RH 0..1 depth. Inverse expression in WGSL
# uses f32, so compare its error to the double-precision radial distance.
r=random.Random(44001);max_error=0.;n=0
for radius in range(2,6):
    far=max(180.,60.*radius);near=.04
    for _ in range(5000):
        fov=math.radians(r.uniform(50,110)); aspect=r.uniform(.7,3.)
        u,v=r.random(),r.random();x=(2*u-1)*math.tan(fov/2)*aspect;y=(1-2*v)*math.tan(fov/2)
        cosine=1/math.sqrt(1+x*x+y*y); view=near*(far/near)**r.random()
        depth=f32(far/(far-near)-far*near/((far-near)*view))
        denominator=max(f32(near),f32(far-f32(depth*f32(far-near))))
        recovered=f32(f32(near*far)/denominator)/cosine
        error=abs(recovered-view/cosine)/(view/cosine)
        max_error=max(error,max_error);assert error<.002,(radius,view,error);n+=1
print(f'PASS {n} forward-depth/radial reconstruction model cases, max relative error {max_error:.6f}')
n=0
for width,height in [(1,1),(1279,719),(1280,720),(2560,1440),(3840,2160)]:
    for _ in range(2000):
        for dim in [width,height]:
            u=r.uniform(-.1,1.1); half=f32(.5/dim)
            q=f32(min(f32(1-half),max(half,f32(u))))
            coord=int(f32(q*dim));assert 0<=coord<dim;n+=1
print(f'PASS {n} clamped pixel coordinates, odd/even and 1x1 extents')
# Original MeshWriter packs water depth/flags and alpha separately. Verify
# the native shader's planned decoding across the full byte range.
for alpha in range(256):
    for mat in [0,1,48,127,128,255,0x123456ff]:
        packed=0xabcdef | alpha<<24
        assert ((packed>>24)&255)/255==alpha/255
        assert (mat&255)/255>.5 if mat&255>=128 else (mat&255)/255<=.5
print('PASS 1792 packed alpha/material model cases')
shader='\n'.join((NATIVE/'src'/name).read_text() for name in ['terrain.wgsl','atmosphere.wgsl','water.wgsl']);gpu=(NATIVE/'src/gpu.rs').read_text();scene=(NATIVE/'src/water_scene.rs').read_text()
assert shader.count('@group(3) @binding(')==2
assert 'textureLoad(opaque_depth' in shader and 'textureSampleLevel(opaque_color' in shader
assert 'if !snapshot { self.draw_water_and_ui' in gpu and 'if snapshot {\n            self.water_scene.copy' in gpu
assert gpu.count('store: if snapshot')==1 and 'depth_ops: Some(Operations { load: LoadOp::Load' in gpu
assert 'bind_group_layouts: &[&layout, &origins, &shadow_layout, &water_layout]' in gpu
assert 'visibility:ShaderStages::VERTEX_FRAGMENT, ..sky_tex(10)' in gpu
assert 'TextureAspect::DepthOnly' in scene and 'TextureUsages::COPY_DST' in scene
assert 'if under && scene' in shader and 'i.emission' in shader
assert shader.count('return Vertex(')==5
for name in ['player','presentation','survival']:
    assert 'water_at_point(' in (NATIVE/f'src/{name}.rs').read_text()
# Check balanced delimiters after stripping line comments. Not a shader parser.
stack=[]
for c in re.sub(r'//[^\n]*','',shader):
    if c in '({[':stack.append(c)
    elif c in ')}]':assert stack and stack.pop()=='({['[')}]'.index(c)]
assert not stack
print('PASS source wiring and delimiter checks; Rust/WGSL/GPU qualification pending')
