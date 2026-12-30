#!/usr/bin/env python3
"""Execute original Java sort, refill, furnace shift-deposit and recipe make methods
in a minimal adapter and compare independent Python models. No Rust execution.
Synthetic item caps, rarity equal within a gear kind; no wallet or runtime assets.
Original craft may drop overflow or refuse before ingredients free space.
Compare exact layouts when both policies coincide, and model both policies independently.
Usage: python inventory_oracle.py MASTER_EXTRACTED/Source
"""
import random
import subprocess
import sys
import tempfile
from pathlib import Path

root = Path(sys.argv[1]) / 'src/hp'
bag, ease, menu, items = [(root / name).read_text() for name in ('Bag.java','Ease.java','Menu.java','Items.java')]

def method(source, sig):
    start = source.index(sig)
    a = source.index('{', start)
    depth = 1
    for i in range(a+1,len(source)):
        depth += (source[i]=='{') - (source[i]=='}')
        if depth==0: return source[start:i+1]
    raise ValueError(sig)

# Fixture IDs are real; caps are intentionally synthetic to exercise saturation.
CAP = {80:13,81:11,85:9,86:9,256:17,257:17,258:17,259:17,279:99,280:19,289:5,303:3,326:5,1024:90,1120:120,3072:100,40000:169,40001:200}
EMPTY=(0,0)
cap_init=' '.join(f'CAP[{i}]={n};' for i,n in CAP.items())
code='''import java.util.*;
public class InventoryOracle {
 static class Items {
  static final int PESO=279, TONIC=289;
  static final int[] CAP=new int[65536]; static final Object[] FOOD=new Object[65536];
  static { '''+cap_init+''' FOOD[280]=new Object(); FOOD[289]=new Object(); }
  enum Type { PICK, AXE }
  enum Slot { HEAD }
  record Tool(Type type) {} record Wear(Slot slot) {}
  static class Stack {
   int id,n,uses; Tool tool; Wear wear;
   Stack(int id,int n){this(id,n,0);}
   Stack(int id,int n,int uses){this.id=id;this.n=n;this.uses=uses;
    if(id>=40000)wear=new Wear(Slot.HEAD);else if(id>=1024)tool=new Tool(Type.values()[(id-1024)/2048]);}
   Stack copy(int k){return new Stack(id,k,uses);}
   int max(){return tool!=null||wear!=null?1:CAP[id];}
   '''+method(items,'public boolean same(Stack o)')+'''
  }
  static boolean fits(int want,int id){return want==id||want==-1&&(id==80||id==81)||want==-2&&(id==85||id==86);}
  static int fuel(int id){return id==257?8:id==80||id==81||id==256?1:id==85||id==86?2:0;}
  static int smelt(int id){return id==258?261:id==259?262:id==85||id==86?257:0;}
  record Recipe(int out,int n,int[][] in,boolean bench){}
 }
 enum Rarity { COMMON; static Rarity of(Items.Stack q){return COMMON;} }
 static class Spell {static Object of(int i){return i>=303&&i<=316?new Object():null;}}
 static class Brew {static Object of(int i){return i>=326&&i<=337?new Object():null;}}
 static class Bag {
  Items.Stack[] s; int changes,purse; boolean wallet=false; List<Bag> near=List.of();
  Bag(int n){s=new Items.Stack[n];}
 '''+'\n'.join(method(bag,sig) for sig in ('public int add(Items.Stack in)','public void sort(int from)','private static int group(Items.Stack q)','public int count(int want)','public boolean take(int want, int n)','private int own(int want, int n)','public boolean has(int[][] in, int times)','public boolean room(Items.Stack in)'))+'''
 }
 static class Mover {double x,y,z;}
 static class Actor {Mover m=new Mover();}
 static class Growth {static final int FIRST=4; void gain(int n){} void deed(int n){} }
 static class Player {Bag bag; int slot; Growth growth=new Growth(); Actor a=new Actor(); Items.Stack held(){return bag.s[slot];}}
 static class Opt {boolean refill=true;}
 static class Sound {void ui(String s,double a,double b){}}
 enum Key { DROP,ATTACK; boolean hit(Object w){return false;} boolean held(Object w){return false;} }
 static class Blocks {static final int BENCH=108;}
 static class Game {Player player=new Player(); Opt opt=new Opt(); Sound sound=new Sound(); Object win; boolean creative=false; Set<String> done=new HashSet<>(); Random rnd=new Random(1); int dropped;
  void goal(String s){} void drop(Items.Stack q,double x,double y,double z,int a,int b,int c){dropped+=q.n;}}
 Game g=new Game(); int slot=-1,lent=-1,chosen=-1; Items.Stack was; double idle;
 '''+method(ease,'void update(double dt, boolean active)')+'\n'+method(menu,'private void make(Items.Recipe r, int times)')+'''
 static void quick(Bag b, Bag other,int i){Items.Stack q=b.s[i]; if(q==null)return;
 '''+method(menu,'else if (furnace != null && b != other)').split('{',1)[1][:-1]+'''
 }
 static Bag read(Scanner sc,int len){Bag b=new Bag(len);for(int i=0;i<len;i++){
  int id=sc.nextInt(), n=sc.nextInt();if(id!=0)b.s[i]=new Items.Stack(id,id>=1024?1:n,id>=1024?n:0); }return b;}
 static void print(Bag b){for(Items.Stack q:b.s)System.out.print(q==null?" 0 0":" "+q.id+" "+(q.id>=1024?q.uses:q.n));}
 public static void main(String[] args){Scanner sc=new Scanner(System.in);int cases=sc.nextInt();for(int z=0;z<cases;z++){
  int op=sc.nextInt(), arg=sc.nextInt(),prev=sc.nextInt(); Bag b=read(sc,36),c=read(sc,3); InventoryOracle o=new InventoryOracle();o.g.player.bag=b;
  if(op==0)b.sort(arg);
  if(op==1){o.g.player.slot=arg; o.slot=arg; o.was=new Items.Stack(prev,1,1);o.update(.05,true);}
  if(op==2)quick(b,c,arg);
  if(op==3)o.make(new Items.Recipe(80,4,new int[][]{{-2,1}},false),arg);
  System.out.print(o.g.dropped);print(b);print(c);System.out.println();
 }}
}
'''
# original tool and wear are fields, not record accessors; provide matching types.
code=code.replace('record Tool(Type type) {} record Wear(Slot slot) {}','static class Tool {Type type;Tool(Type t){type=t;}} static class Wear {Slot slot;Wear(Slot s){slot=s;}}')

def insert(slots, stack):
    i,n=stack
    if i>=1024:
        if EMPTY in slots:slots[slots.index(EMPTY)]=stack;return 0
        return n
    for want in (i,0):
        for j,(a,b) in enumerate(slots):
            if a==want:
                k=min(n,CAP[i]-b)
                if k:slots[j]=(i,b+k);n-=k
                if not n:return 0
    return n

def key(s):
    i,n=s
    g,k=(1,(i-40000)//64) if i>=40000 else (0,(i-1024)//2048) if i>=1024 else (2,i) if i==279 else (3,i) if 303<=i<=316 else (4,i) if i==289 or 326<=i<=337 else (5,i) if i==280 else (6,i) if i>=256 else (7,i)
    return g,k,-(1 if i>=1024 else n)

def sort(b,start):
    a=[EMPTY]*(len(b)-start)
    for s in b[start:]:
        if s[0]:assert insert(a,s)==0
    vals=sorted((s for s in a if s[0]),key=key)
    b[start:]=vals+[EMPTY]*(len(a)-len(vals))

def refill(b,i,prev):
    if b[i]!=EMPTY:return
    for j in range(9,36):
        a,n=b[j]
        if (1024<=a<40000 and 1024<=prev<40000 and (a-1024)//2048==(prev-1024)//2048) or (prev<1024 and a==prev):
            b[i],b[j]=b[j],b[i];return

def quick(b,c,i):
    a,n=b[i]
    if not a:return
    fuel=a in (80,81,85,86,256,257);smelt=a in (85,86,258,259)
    k=1 if fuel and (not smelt or c[0][0] not in (0,a)) else 0 if smelt else -1
    if k<0:return
    trial=[c[k]];left=insert(trial,b[i]);c[k]=trial[0];b[i]=(a,left) if left else EMPTY

def craft(b,limit):
    done=0
    for _ in range(limit):
        t=b[:]
        for j in reversed(range(36)):
            i,n=t[j]
            if i in (85,86):t[j]=(i,n-1) if n>1 else EMPTY;break
        else:break
        if insert(t,(80,4)):break
        b[:]=t;done+=1
    return done

def java_craft(b,limit):
    drops=0
    for _ in range(limit):
        if not any(i==0 or i==80 and n<CAP[80] for i,n in b):break
        for j in reversed(range(36)):
            i,n=b[j]
            if i in (85,86):b[j]=(i,n-1) if n>1 else EMPTY;break
        else:break
        drops+=insert(b,(80,4))
    return drops

def total(b):
    plain={i:0 for i in CAP if i<1024};gear=[]
    for i,n in b:
        if i>=1024:gear.append((i,n))
        elif i:plain[i]+=n
    return plain,sorted(gear)

rng=random.Random(4402)
def random_bag(n,density,ids=None):
    ids=ids or list(CAP)
    return [(i:=rng.choice(ids),rng.randint(1,CAP[i])) if rng.random()<density else EMPTY for _ in range(n)]

def pack(a):return ' '.join(str(v) for s in a for v in s)
cases=[]
for op in range(4):
    for t in range(1400):
        b=random_bag(36,rng.random());c=[EMPTY]*3;arg=0;prev=0
        if op==0:arg=rng.choice([0,9])
        if op==1:arg=rng.randrange(9);prev=rng.choice([i for i in CAP if i<40000]);b[arg]=EMPTY
        if op==2:
            arg=rng.randrange(36);c=random_bag(3,rng.random(),[85,86,257,258,259]);c[2]=EMPTY
        if op==3:
            arg=rng.choice([1,99]);b=random_bag(36,rng.choice([.1,.5,.9,1]),[80,81,85,86,256,1024]);
        cases.append((op,arg,prev,b,c))
with tempfile.TemporaryDirectory() as d:
    p=Path(d)/'InventoryOracle.java';p.write_text(code)
    subprocess.run(['javac',str(p)],check=True,capture_output=False)
    data=str(len(cases))+'\n'+'\n'.join(f'{op} {arg} {prev} {pack(b)} {pack(c)}' for op,arg,prev,b,c in cases)+'\n'
    out=subprocess.run(['java','-cp',d,'InventoryOracle'],input=data,text=True,capture_output=True,check=True).stdout.splitlines()
assert len(out)==len(cases)
matched=[0]*4;overflow=0;free_slot=0
for (op,arg,prev,orig,c0),line in zip(cases,out):
    b,c=orig[:],c0[:];before=total(b+c)
    if op==0:
        sort(b,arg);assert b[:arg]==orig[:arg];again=b[:];sort(again,arg);assert again==b
    if op==1:refill(b,arg,prev)
    if op==2:quick(b,c,arg)
    if op==3:made=craft(b,arg)
    vals=list(map(int,line.split()));dropped=vals[0];java=[tuple(vals[i:i+2]) for i in range(1,len(vals),2)]
    if op==3:
        after=total(b+c);assert after[1]==before[1];assert after[0][80]-before[0][80]==4*made
        assert before[0][85]+before[0][86]-after[0][85]-after[0][86]==made
        assert all(after[0][i]==before[0][i] for i in CAP if i<1024 and i not in (80,85,86))
        assert 0<=made<=arg
        reference=orig[:];assert java_craft(reference,arg)==dropped
        assert reference+c0==java
        if dropped:overflow+=1;continue
        if b+c!=java:
            assert sum(n for i,n in b if i==80)>sum(n for i,n in reference if i==80)
            free_slot+=1;continue
    else:assert total(b+c)==before
    assert b+c==java,(op,arg,prev,orig,c0,b,c,java)
    matched[op]+=1
print('Actual Java reference comparisons:',dict(zip(('sort','refill','furnace quick store','craft without drops'),matched)))
print('Overflow-divergence cases (native atomic stop, original drops):',overflow)
print('Pre-consumption room divergence (native can free an ingredient slot):',free_slot)
print('All',len(cases),'reference/model cases passed; not Rust execution.')
