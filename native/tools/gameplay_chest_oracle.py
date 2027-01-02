#!/usr/bin/env python3
"""Run actual extracted Java Bag.add and Ease.all/stow; compare a Python model
of the proposed Rust algorithms. No claim of Rust execution. Java item objects
are minimal stand-ins: ordinary caps are synthetic, gear counts are one with
remaining durability encoded as an independent value. Wallet disabled because
native has no purse. Usage: python chest_oracle.py MASTER_EXTRACTED/Source
"""
import random
import subprocess
import sys
import tempfile
from pathlib import Path

root = Path(sys.argv[1])
bag = (root / 'src/hp/Bag.java').read_text()
ease = (root / 'src/hp/Ease.java').read_text()
items = (root / 'src/hp/Items.java').read_text()

def method(source, signature):
    start = source.index(signature)
    opening = source.index('{', start)
    depth = 1
    for i in range(opening + 1, len(source)):
        depth += (source[i] == '{') - (source[i] == '}')
        if depth == 0:
            return source[start:i+1]
    raise ValueError(signature)

# The exact original same() is suitable for the minimal stack adapter.
same = method(items, 'public boolean same(Stack o)')
code = '''import java.util.*;
public class ChestOracle {
 static class Items {
  static final int PESO=279;
  static class Stack {
   int id,n,uses; Object tool,wear;
   Stack(int id,int n,int uses) {this.id=id;this.n=n;this.uses=uses;
    if(id==1024 || id==3072)tool=new Object(); if(id==40000)wear=new Object();}
   Stack copy(int k) {return new Stack(id,k,uses);}
   int max(){return tool!=null||wear!=null?1:id==80?99:id==81?9:20;}
   ''' + same + '''
  }
 }
 static class Bag {
  Items.Stack[] s; int changes,purse; boolean wallet=false;
  Bag(int n){s=new Items.Stack[n];}
  ''' + method(bag, 'public int add(Items.Stack in)') + '''
 }
 ''' + method(ease, 'static int stow(Bag from, List<Bag> to)') + '\n' + method(ease, 'static int all(Bag from, Bag to)') + '''
 static Bag read(Scanner sc,int len){Bag b=new Bag(len);for(int i=0;i<len;i++){
  int id=sc.nextInt(), n=sc.nextInt(); if(id!=0)b.s[i]=new Items.Stack(id,id>=1024?1:n,id>=1024?n:0);
 }return b;}
 static void print(Bag b){for(Items.Stack q:b.s)System.out.print(q==null?" 0 0":" "+q.id+" "+(q.id>=1024?q.uses:q.n));}
 public static void main(String[] args){Scanner sc=new Scanner(System.in);int cases=sc.nextInt();
  for(int i=0;i<cases;i++){int op=sc.nextInt();Bag bag=read(sc,36),chest=read(sc,27);
   int moved=op==0?all(chest,bag):stow(bag,List.of(chest));
   System.out.print(moved);print(bag);print(chest);System.out.println();}
 }
}
'''
CAP = {80:99,81:9,256:20,1024:90,3072:100,40000:169}
EMPTY = (0,0)

def insert(slots, stack, atomic=False):
    item, n = stack
    if not n:
        return 0
    if item >= 1024:
        if EMPTY in slots:
            slots[slots.index(EMPTY)] = stack
            return 0
        return n
    cap = CAP[item]
    if atomic and sum(cap-count if i==item else cap if i==0 else 0 for i,count in slots) < n:
        return n
    for want in (item,0):
        for j,(i,count) in enumerate(slots):
            if i == want:
                take = min(n,cap-count)
                if take:
                    slots[j] = (item,count+take)
                    n -= take
                    if not n:
                        return 0
    return n

def move(src, j, dst):
    item, n = src[j]
    if not item:
        return 0
    left = insert(dst, src[j])
    src[j] = (item,left) if left else EMPTY
    return int(not left) if item>=1024 else n-left

def totals(bag, chest):
    plain = {i:0 for i in CAP if i<1024}
    gear = []
    for i,n in bag+chest:
        if i>=1024: gear.append((i,n))
        elif i: plain[i]+=n
    return plain, sorted(gear)

def model(op, bag, chest):
    before = totals(bag,chest)
    hotbar = bag[:9]
    if op==0:
        moved = sum(move(chest,j,bag) for j in range(27))
    else:
        moved = sum(move(bag,j,chest) for j in range(9,36)
                    if 0<bag[j][0]<1024 and any(q[0]==bag[j][0] for q in chest))
        assert bag[:9] == hotbar
    assert totals(bag,chest)==before
    assert all((i==0 and n==0) or (i in CAP and 0<n<=CAP[i]) for i,n in bag+chest)
    return [moved]+[v for stack in bag+chest for v in stack]

rng = random.Random(4401)
def inventory(n, density):
    result=[]
    for _ in range(n):
        if rng.random()>density: result.append(EMPTY)
        else:
            i=rng.choice(list(CAP)); result.append((i,rng.choice([1,CAP[i],rng.randint(1,CAP[i])])))
    return result

cases=[]
for j in range(2400):
    cases.append((j%2,inventory(36,rng.choice([0.,.3,.7,.95,1.])),inventory(27,rng.choice([0.,.3,.7,.95,1.]))))
# Saturated partial merge, no gear merge, hotbar preservation and unmatched types.
cases += [(0,[(80,97)]+[(81,9)]*35,[(80,5),(1024,33)]+[EMPTY]*25),
          (1,[(80,10)]*9+[(80,5),(81,2),(1024,33),(40000,44)]+[EMPTY]*23,[(80,97)]+[(256,20)]*26)]
lines=[str(len(cases))]
expected=[]
for op,b,c in cases:
    lines.append(' '.join(map(str,[op]+[v for s in b+c for v in s])))
    expected.append(model(op,b.copy(),c.copy()))
with tempfile.TemporaryDirectory() as d:
    file=Path(d)/'ChestOracle.java'; file.write_text(code)
    subprocess.run(['javac','-d',d,str(file)],check=True)
    actual=subprocess.check_output(['java','-cp',d,'ChestOracle'],input='\n'.join(lines)+'\n',text=True)
actual=[list(map(int,line.split())) for line in actual.splitlines()]
assert len(actual)==len(expected)
for i,(a,e) in enumerate(zip(actual,expected)):
    assert a==e, (i,a,e)
print(f'PASS: {len(cases)} original Java Ease.all/stow cases; moved counts and all 63 slot pairs matched model; conservation and valid stack bounds checked')
# Verify atomic insertion never leaves a partial change, and agrees with
# partial insertion when all input fits. Include oversized aggregate rewards.
for i in range(10000):
    start=inventory(36,rng.choice([0.,.5,.9,1.])); a=start.copy(); p=start.copy()
    item=rng.choice(list(CAP)); n=rng.randint(1,CAP[item]*(3 if item<1024 else 1))
    left=insert(p,(item,n)); al=insert(a,(item,n),atomic=True)
    assert (al==0 and a==p) if left==0 else (al==n and a==start)
print('PASS: 10000 model atomic-add checks (no partial craft/harvest/loot mutation)')
