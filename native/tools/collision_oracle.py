#!/usr/bin/env python3
"""Independent original Shapes/Blocks box extraction and HPL7 encoder test.
Only ordinary building shape data is extracted. Furniture registration and the
full original Blocks.boxes dispatch are covered by the live Windows bridge gate.
"""
from pathlib import Path
import subprocess, tempfile, sys, shutil, struct

root = Path(__file__).resolve().parents[2]
source = (root / 'src/hp/Blocks.java').read_text()
constants = source[source.index('    public static final int S_CUBE'):source.index('    // kinds')]
boxes = source[source.index('    static final float[][] FULL'):source.index('    /** Collision boxes for a voxel')]
stub = 'package hp; public final class Blocks {\n' + constants + boxes + '}\n'
code = '''package hp;
import java.io.*;
import java.util.*;
import static hp.Blocks.*;
public class CollisionOracle {
    static final float[][] WIDE={{-.75f,0,0,1.75f,2,1}};
    static float[][] get(int v){
        int s=v>>8&127;
        if((v&255)==80)return s<S_COUNT?SHAPES[s]:s<S_END?Shapes.BOX[s]:FULL;
        if((v&255)==130)return WIDE;
        return NONE;
    }
    static long h=0xcbf29ce484222325L;
    static void add(int v){for(int i=0;i<4;i++){h^=(v>>>(8*i))&255;h*=0x100000001b3L;}}
    public static void main(String[] args)throws Exception{
        var data=new ByteArrayOutputStream();
        CollisionTables.write(new DataOutputStream(data),CollisionOracle::get);
        var in=new DataInputStream(new ByteArrayInputStream(data.toByteArray()));
        int n=in.readInt();float[][][] groups=new float[n][][];
        for(int i=0;i<n;i++){
            groups[i]=new float[in.readUnsignedShort()][6];
            for(var b:groups[i])for(int a=0;a<6;a++)b[a]=in.readFloat();
        }
        for(int v=0;v<65536;v++){
            float[][] original=get(v), decoded=groups[in.readUnsignedShort()];
            if(!Arrays.deepEquals(original,decoded))throw new AssertionError(v);
            add(original.length);for(var b:original)for(float f:b)add(Float.floatToRawIntBits(f));
        }
        if(in.read()!=-1)throw new AssertionError("trailing bytes");
        if(SHAPES[S_SLAB][0][4]!=.5f||SHAPES[S_FENCE][0][4]!=1.3f)throw new AssertionError();
        for(int bad=0;bad<3;bad++){
            final int mode=bad;
            float[][] invalid=mode==0?null:mode==1?new float[][]{{0,Float.NaN,0,1,1,1}}:new float[][]{{0,0,0,1,9,1}};
            try{CollisionTables.write(new DataOutputStream(new ByteArrayOutputStream()),v->invalid);throw new AssertionError("accepted bad geometry");}catch(IOException expected){}
        }
        java.nio.file.Files.write(java.nio.file.Path.of(args[0]),data.toByteArray());
        System.out.printf("%016x groups=%d entries=65536 bytes=%d%n",h,n,data.size());
    }
}
'''
with tempfile.TemporaryDirectory() as td:
    p=Path(td)
    (p/'Blocks.java').write_text(stub)
    (p/'CollisionOracle.java').write_text(code)
    shutil.copy(root/'src/hp/Shapes.java',p/'Shapes.java')
    shutil.copy(root/'native/CollisionTables.java',p/'CollisionTables.java')
    subprocess.run(['javac','-encoding','UTF-8','-d',td,*map(str,p.glob('*.java'))],check=True)
    result=subprocess.check_output(['java','-cp',td,'hp.CollisionOracle',str(p/'table.bin')],text=True).strip()
    raw=(p/'table.bin').read_bytes()
    target=Path(__file__).with_name('collision_fixture.hex')
    digest=Path(__file__).with_name('collision_fixture.txt')
    if '--generate' in sys.argv:
        target.write_text(raw.hex()+'\n');digest.write_text(result+'\n')
    else:
        assert raw==bytes.fromhex(target.read_text()),'Java collision wire fixture mismatch'
        assert result==digest.read_text().strip(),'Java collision digest mismatch'
    print(result)
