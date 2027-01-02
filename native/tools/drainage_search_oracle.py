"""Extract the unmodified original Rivers.next and reproduce synthetic fixtures.
Also compare against an independent Python heap/parent model. Requires JDK21+.
"""
from pathlib import Path
import heapq, subprocess, tempfile
ROOT=Path(__file__).resolve().parents[2]
source=(ROOT/'src/hp/Rivers.java').read_text()
start=source.index('    private Edge next(int i, int j) {')
end=source.index('    // ------------------------------------------------------------ one river',start)
method=source[start:end]
java='''import java.util.*;
public class DrainageOracle {
    static class Chunk { static long key(int x,int z){return ((long)x<<32)|(z&0xffffffffL);} }
    private static final class Edge { long to; int[] cells; int flooded; boolean end; }
    static class Data { final Map<Long,Edge> edges=new HashMap<>(); }
    final Data D=new Data();
    int mode,seed,sx,sz;
    double height(int px,int pz){
        int x=px-sx,z=pz-sz,h=px*0x9e3779b9^pz*0x85ebca6b^seed;
        h^=h>>>16;h*=0x7feb352d;h^=h>>>15;
        return switch(mode){
            case 0 -> 120f;
            case 1 -> x==0&&z==0?120f:132f;
            case 2 -> 120f+x*.125f+z*.0625f;
            case 3 -> 120f+Integer.remainderUnsigned(h,33)*.25f;
            case 4 -> x==8&&z==-5?119f:120f+Math.max(Math.abs(x),Math.abs(z))%3*.25f;
            case 5 -> x==-9&&z==6?119f:120f+(Math.abs(x)+Math.abs(z))*.125f;
            case 6 -> x==1&&z==1?119.96875f:x==2&&z==2?119.9375f:120f;
            default -> (h&1)==0?0f:-0f;
        };
    }
'''+method+'''
    public static void main(String[] args){
        DrainageOracle a=new DrainageOracle();
        Random r=new Random(0x483430);
        for(int mode=0;mode<8;mode++)for(int k=0;k<32;k++){
            a.mode=mode;a.seed=r.nextInt();a.sx=k==0?Integer.MIN_VALUE:k==1?Integer.MAX_VALUE:r.nextInt(100000)-50000;
            a.sz=k==0?Integer.MAX_VALUE:k==1?Integer.MIN_VALUE:r.nextInt(100000)-50000;
            a.D.edges.clear(); Edge e=a.next(a.sx,a.sz);
            int n=e.cells==null?0:e.cells.length/2;
            System.out.printf("%d %d %d %d %d %d %d %d",mode,a.seed,a.sx,a.sz,e.flooded,(int)(e.to>>32),(int)e.to,n);
            if(e.cells!=null)for(int c:e.cells)System.out.print(" "+c);
            System.out.println();
        }
    }
}
'''
def i32(v): return ((v+2**31)%2**32)-2**31
def height(mode,seed,p,start):
    x,z=(i32(p[i]-start[i]) for i in (0,1)); h=((p[0]*0x9e3779b9)^(p[1]*0x85ebca6b)^seed)&0xffffffff
    h^=h>>16;h=h*0x7feb352d&0xffffffff;h^=h>>15
    if mode==0:return 120.
    if mode==1:return 120. if (x,z)==(0,0) else 132.
    if mode==2:return 120+x*.125+z*.0625
    if mode==3:return 120+(h%33)*.25
    if mode==4:return 119. if (x,z)==(8,-5) else 120+max(abs(x),abs(z))%3*.25
    if mode==5:return 119. if (x,z)==(-9,6) else 120+(abs(x)+abs(z))*.125
    if mode==6:return 119.96875 if (x,z)==(1,1) else 119.9375 if (x,z)==(2,2) else 120.
    return 0. if h&1==0 else -0.
def model(mode,seed,start):
    h0=height(mode,seed,start,start); visited={start:start}; queue=[(h0,*start)]; popped=0;goal=start
    while queue and popped<420:
        h,x,z=heapq.heappop(queue); p=(x,z)
        if h<h0-.04:goal=p;break
        if h>h0+11:break
        popped+=1
        for dz in (-1,0,1):
            for dx in (-1,0,1):
                if not(dx or dz):continue
                q=(i32(x+dx),i32(z+dz))
                if q not in visited:
                    visited[q]=p;heapq.heappush(queue,(height(mode,seed,q,start),*q))
    path=[];p=goal
    while p!=start:path.append(p);p=visited[p]
    return [popped-1,*goal,len(path),*(n for p in reversed(path) for n in p)],len(visited)
with tempfile.TemporaryDirectory() as d:
    p=Path(d)/'DrainageOracle.java';p.write_text(java)
    subprocess.run(['javac',str(p)],check=True)
    result=subprocess.check_output(['java','-cp',d,'DrainageOracle'],text=True)
fixture=ROOT/'native/tools/drainage_search_fixtures.txt'
if fixture.exists(): assert fixture.read_text()==result,'Original Java oracle changed'
else: fixture.write_text(result)
count=visited=steps=ends=cap=0
for row in result.splitlines():
    mode,seed,x,z,*want=map(int,row.split());got,n=model(mode,seed,(x,z));assert got==want,(row,got)
    count+=1;visited+=n;steps+=want[3];ends+=want[3]==0;cap+=want[0]==419
assert count==256
print(f'PASS {count} original Java searches, {visited} discovered points, {steps} ordered path steps, {ends} closed basins, {cap} pop-cap cases')
