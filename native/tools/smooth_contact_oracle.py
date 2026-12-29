#!/usr/bin/env python3
"""Compile the unmodified original Mover.java against deterministic synthetic density fields.
The fixture exercises its real depth method, not a second translation of it.
"""
from pathlib import Path
import tempfile, subprocess, shutil, sys
root = Path(__file__).resolve().parents[2]
runner = r'''import engine.phys.Mover;
public class ContactOracle {
 static class S implements Mover.Space {
  final int mode; S(int m){mode=m;}
  public int boxes(double x,double y,double z,double X,double Y,double Z,double[] b){return 0;}
  public int medium(double x,double y,double z){return 0;}
  public boolean ready(double x,double z){return true;}
  public double density(double x,double y,double z){return switch(mode){
   case 0->10-y; case 1->10+x*.4-z*.2-y; case 2->y-10;
   case 3->2-Math.sqrt(x*x+(y-10)*(y-10)+z*z);case 4->-1;default->x-1;};}
  public double[] normal(double x,double y,double z){double e=.35,a=density(x-e,y,z)-density(x+e,y,z),b=density(x,y-e,z)-density(x,y+e,z),c=density(x,y,z-e)-density(x,y,z+e),l=Math.sqrt(a*a+b*b+c*c);return l<1e-6?new double[]{0,1,0}:new double[]{a/l,b/l,c/l};}
 }
 public static void main(String[] args){
  for(int mode=0;mode<6;mode++){
   Mover m=new Mover(new S(mode));
   for(double x:new double[]{-1.7,.4,1.5})for(double y:new double[]{8.2,9.8,10.2,12.4})for(double r:new double[]{.15,.29,.7}){
    double z=.37; double[] g=m.depth(x,y,z,r);
    System.out.print(mode+" "+x+" "+y+" "+z+" "+r);
    if(g==null)System.out.println(" none");else System.out.printf(java.util.Locale.ROOT," %.15f %.15f %.15f %.15f%n",g[0],g[1],g[2],g[3]);
   }
  }
 }
}'''
with tempfile.TemporaryDirectory() as d:
    p=Path(d)
    shutil.copy(root/'src/engine/phys/Mover.java',p/'Mover.java')
    (p/'ContactOracle.java').write_text(runner)
    subprocess.run(['javac','-encoding','UTF-8','-d',d,str(p/'Mover.java'),str(p/'ContactOracle.java')],check=True)
    result=subprocess.check_output(['java','-cp',d,'ContactOracle'],text=True)
assert len(result.splitlines())==216
fixture=Path(__file__).with_name('smooth_contact_fixtures.txt')
if '--generate' in sys.argv: fixture.write_text(result)
else: assert fixture.read_text()==result,'Original Mover.depth reference changed'
print('Original Mover.depth oracle: 216 cases, 6 density fields, 3 radii')
