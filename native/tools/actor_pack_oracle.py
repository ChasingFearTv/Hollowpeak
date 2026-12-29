#!/usr/bin/env python3
"""Extract exact existing Animals.mesh / Heroes.layer exporters into a synthetic fixture.
Real prepared HPA2/HPH2 assets still need the owner-side gate; no original art is required.
"""
from pathlib import Path
import struct, subprocess, tempfile, hashlib, sys
native=Path(__file__).resolve().parents[1]
animals=(native/'Animals.java').read_text()
heroes=(native/'Heroes.java').read_text()
mesh=animals[animals.index(' static void mesh('):animals.index(' static Bodies.Mesh armed(')]
layer=heroes[heroes.index(' static void layer('):heroes.index(' public static void main(')]
code='''import java.io.*;
import java.util.*;
public class ActorPackOracle {
 static class Bodies { static class Mesh { int[] v,i; Mesh(int[] v,int[] i,int b){this.v=v;this.i=i;} } }
 static class Cast { static class Model { Bodies.Mesh near; List<Integer> rig=List.of(0); Model(Bodies.Mesh m){near=m;} } }
 static class Animals {'''+mesh+'''}
 static class Heroes {'''+layer+'''}
 static Cast.Model model(){
  int[] v=new int[27];
  for(int j=0;j<3;j++){
   int p=9*j; v[p]=Float.floatToRawIntBits(j-1.25f); v[p+1]=Float.floatToRawIntBits(0.5f); v[p+2]=Float.floatToRawIntBits(-0.125f);
   v[p+3]=0x01020304; v[p+4]=0x004080c0; v[p+5]=0; v[p+6]=255;
   v[p+7]=1<<10; v[p+8]=0xdeadbeef;
  }
  return new Cast.Model(new Bodies.Mesh(v,new int[]{0,1,2},1));
 }
 static void clips(DataOutputStream o,int n)throws Exception{
  for(int i=0;i<n;i++){o.writeFloat(0.5f+i*0.25f); for(int j=0;j<384;j++)o.writeFloat(j*0.125f-8f);}
 }
 public static void main(String[] args)throws Exception{
  var m=model();
  try(var o=new DataOutputStream(new FileOutputStream(args[0]))){
   o.writeBytes("HPA2");o.writeInt(1);o.writeInt(2);o.writeInt(5);o.writeBytes("SHEEP");
   for(float x:new float[]{10,.8f,4.2f,1,.36f,.95f})o.writeFloat(x);
   for(int x:new int[]{4,1,1,3,100,1,2})o.writeInt(x);
   Animals.mesh(o,m.near);Animals.mesh(o,m.near);o.writeInt(1);
   for(float x:new float[]{0,0,1})o.writeFloat(x);
   clips(o,10);
   for(int i=0;i<768;i++){if(i==0)o.writeInt(0);else{o.writeInt(1);o.writeInt(i==1?-1:0);}}
  }
  try(var o=new DataOutputStream(new FileOutputStream(args[1]))){
   o.writeBytes("HPH2");for(int i=0;i<2;i++){o.writeInt(1);o.writeInt(0xffffff);}
   for(int b=0;b<2;b++){
    for(int i=0;i<21;i++)Heroes.layer(o,m,0xffffff,0xffffff,0xffffff,-1,1);
    o.writeInt(40001);Heroes.layer(o,m,0xffffff,0xffffff,0xffffff,0,0);o.writeInt(0);o.writeInt(1);clips(o,5);
   }
  }
 }
}'''
with tempfile.TemporaryDirectory() as t:
    p=Path(t);(p/'ActorPackOracle.java').write_text(code)
    subprocess.run(['javac',str(p/'ActorPackOracle.java')],check=True)
    subprocess.run(['java','-cp',str(p),'ActorPackOracle',str(p/'actor_animals.bin'),str(p/'actor_hero.bin')],check=True)
    a=(p/'actor_animals.bin').read_bytes();h=(p/'actor_hero.bin').read_bytes()
    # Independently pin exporter word order, vertex/index count, discarded attributes and dye flag.
    offset=4+4+4+4+5+6*4+7*4
    assert struct.unpack_from('>II',a,offset)==(3,3)
    assert struct.unpack_from('>fffIIII',a,offset+8)==(-1.25,.5,-.125,0x01020304,0x004080c0,0,255)
    assert struct.unpack_from('>III',a,offset+8+3*28)==(0,1,2)
    assert struct.unpack_from('>II',h,20)==(3,3)
    assert struct.unpack_from('>I',h,20+8+16)[0]==0x014080c0
    for name,data in [('actor_animals.bin',a),('actor_hero.bin',h)]:
        out=native/'tools'/name
        if '--write' in sys.argv: out.write_bytes(data)
        else: assert out.read_bytes()==data, name
        print(name,len(data),hashlib.sha256(data).hexdigest())
print('PASS: extracted original actor mesh and hero layer exporter fixtures (synthetic geometry)')
