#!/usr/bin/env python3
"""Execute original Tree edge/price code with source-extracted definition adapters.
Usage: python upgrade_oracle.py MASTER/Source [--write RUST_FRAGMENT]
Without --write, compares the generated fragment with the packaged bag.rs.
Does not compile the full original game or Rust.
"""
import pathlib, re, subprocess, sys, tempfile
src=pathlib.Path(sys.argv[1]); hp=src/'src/hp'
def read(p): return p.read_text(encoding='utf-8')
def clean(s): return re.sub(r'/\*.*?\*/|//[^\n]*','',s,flags=re.S)
items=read(hp/'Items.java'); blocks=read(hp/'Blocks.java'); materials=read(hp/'Materials.java'); tree=read(hp/'Tree.java'); wear=read(hp/'Wear.java'); meat=read(hp/'Meat.java')
# Constant declarations copied verbatim; original numeric values and Meat offsets.
def declaration(s,start): return clean(s[s.index(start):]).split(';',1)[0]+';'
blockdefs=declaration(blocks,'public static final int AIR ='); itemdefs=declaration(items,'public static final int STICK ='); meatdefs=declaration(meat,'public static final int MEAT0 =');
types=re.findall(r'(\w+)\("[^"]+", Weapon.Kind.(\w+), (\d+), [\d.]+\)',items[items.index('public enum Type'):items.index('public final String label;',items.index('public enum Type'))]); assert len(types)==18
weapon=read(src/'src/engine/combat/Weapon.java'); kinds=dict(re.findall(r'(\w+)\(new String\[\]\{[^}]*\},[^\n]*?\b(true|false)\)',weapon[weapon.index('public enum Kind'):].split(';',1)[0])); assert all(k in kinds for _,k,_ in types)
slots=re.findall(r'(\w+)\("[^"]+", [\d.]+, (\d+)\)',wear[wear.index('public enum Slot'):].split(';',1)[0]); assert len(slots)==6
heads=re.findall(r'new Head\((\w+),',materials); guards=re.findall(r'new Guard\((\w+), "[^"]+", [^,]+, (\w+),',materials); assert len(heads)==20 and len(guards)==28
# actual fits implementation (only relevant groups exercised); stub Meat predicates
fits=items[items.index('public static boolean fits('):items.index(' public static String want(')]
body=tree[:tree.index('    /** The same thing, one step further. */')]+'}\n'
with tempfile.TemporaryDirectory() as td:
    p=pathlib.Path(td); (p/'hp').mkdir(); (p/'engine/anim').mkdir(parents=True)
    files={'hp/Tree.java':body,'hp/Blocks.java':'package hp; class Blocks {'+blockdefs+'}', 'hp/Meat.java':'package hp; class Meat {'+meatdefs+' static boolean raw(int i){return i==Items.MEAT || i>=MEAT0 && i<MEAT0+2*KINDS && (i-MEAT0)%2==0;} static boolean roasted(int i){return i==Items.ROAST || i>=MEAT0 && i<MEAT0+2*KINDS && (i-MEAT0)%2==1;} }', 'engine/anim/Sculpt.java':'package engine.anim; public class Sculpt {public static final int CLOTH=1;}', 'hp/Items.java':'package hp; import static hp.Blocks.*; class Items {'+itemdefs+declaration(items,'public static final int ANYPLANK =')+fits+' record Head(int item){} static final Head[] HEADS={'+','.join('new Head('+h+')' for h in heads)+'}; static class Kind { final boolean two; Kind(boolean t){two=t;} } enum Type {'+','.join(f'{t}({n},{kinds[k]},{str(k in ("PISTOL","RIFLE","SHOTGUN")).lower()})' for t,k,n in types)+'; final int heads; final Kind kind; final boolean gun; Type(int n,boolean two,boolean g){heads=n;kind=new Kind(two);gun=g;} boolean gun(){return gun;}} static class Tool {Type type; int head; Tool(Type t,int h){type=t;head=h;}} }', 'hp/Materials.java':'package hp; import static hp.Blocks.*; import static hp.Items.*; class Materials { record Guard(int item,int mat){} static final Guard[] GUARDS={'+','.join('new Guard('+g+','+('1' if m=='WOVEN' else '0')+')' for g,m in guards)+'}; }', 'hp/Wear.java':'package hp; class Wear {enum Slot {'+','.join(f'{s}({n})' for s,n in slots)+'; final int parts; Slot(int n){parts=n;}} Slot slot;int made;Wear(Slot s,int m){slot=s;made=m;}}'}
    files['hp/Check.java']='''package hp; import java.util.*; class Check { static void row(String prefix,int[] a){System.out.print(prefix);for(int i:a)System.out.print(" "+i);System.out.println();} static void price(String prefix,int[][] a){System.out.print(prefix);for(int[] i:a)System.out.print(" "+i[0]+":"+i[1]);System.out.println();} public static void main(String[] args){for(int i=0;!Tree.last(i);i++)row("H "+i,Tree.nextHead(i)); for(int i=0;!Tree.lastGuard(i);i++){row("G "+i,Tree.nextGuard(i));row("S "+i,Tree.next(new Wear(Wear.Slot.SHIELD,i)));} for(Items.Type t:Items.Type.values())for(int i=0;!Tree.last(i);i++)price("T "+t.ordinal()+" "+i,Tree.price(new Items.Tool(t,0),i));for(Wear.Slot s:Wear.Slot.values())for(int i=0;!Tree.lastGuard(i);i++)price("W "+s.ordinal()+" "+i,Tree.price(new Wear(s,0),i));for(int w:new int[]{Items.ANYPLANK,Items.ANYSTONE}){System.out.print("F "+w);for(int i=1;i<1024;i++)if(Items.fits(w,i))System.out.print(" "+i);System.out.println();}}}'''
    # Original Bag has/count/take/own, with no nearby containers or wallet.
    bagjava=read(hp/'Bag.java')
    def method(sig):
        start=bagjava.index(sig); a=bagjava.index('{',start); depth=1
        for i in range(a+1,len(bagjava)):
            depth+=(bagjava[i]=='{')-(bagjava[i]=='}')
            if depth==0: return bagjava[start:i+1]
        raise ValueError(sig)
    files['hp/Items.java']=files['hp/Items.java'][:-1]+" static class Stack {int id,n; Object tool; Stack(int i,int c){id=i;n=c;tool=i>=1024?new Object():null;}} }"
    files['hp/Bag.java']='package hp; import java.util.*; class Bag {Items.Stack[] s=new Items.Stack[36]; int purse,changes; List<Bag> near=List.of(); '+ ' '.join(method(sig) for sig in ('public int count(int want)','public boolean take(int want, int n)','private int own(int want, int n)','public boolean has(int[][] in, int times)'))+'}'
    files['hp/BagCheck.java']="""package hp;
import java.util.*;
class BagCheck {
  static int variant(int want, Random r) {
    if(want==Items.ANYPLANK)return 80+r.nextInt(5);
    if(want==Items.ANYSTONE){int[] a={3,6,8,9,11,118};return a[r.nextInt(a.length)];}
    return want;
  }
  static void print(Bag b){for(Items.Stack s:b.s)System.out.print(s==null?"0:0 ":s.id+":"+s.n+" ");}
  public static void main(String[] args){Random r=new Random(4403);for(int t=0;t<6000;t++){
    int[][] price=t%2==0?Tree.price(new Items.Tool(Items.Type.values()[r.nextInt(18)],0),r.nextInt(17)):Tree.price(new Wear(Wear.Slot.values()[r.nextInt(6)],0),r.nextInt(25));
    Bag b=new Bag();
    for(int i=0;i<36;i++)if(r.nextBoolean()||t%3==0)b.s[i]=new Items.Stack(i%5==0?1024:85,1+r.nextInt(7));
    ArrayList<Integer> positions=new ArrayList<>();for(int i=0;i<36;i++)positions.add(i);Collections.shuffle(positions,r);
    int pos=0, missing=t%4==0?r.nextInt(price.length):-1;
    for(int i=0;i<price.length;i++){
       int want=price[i][0], n=price[i][1]+(i==missing?-1:r.nextInt(3));
       int a=r.nextInt(n+1), c=n-a;
       b.s[positions.get(pos++)]=a==0?null:new Items.Stack(variant(want,r),a);
       b.s[positions.get(pos++)]=c==0?null:new Items.Stack(variant(want,r),c);
    }
    for(int[] q:price)System.out.print(q[0]+":"+q[1]+" ");System.out.print("| ");print(b);System.out.print("| ");
    boolean ok=b.has(price,1); if(ok)for(int[] q:price)if(!b.take(q[0],q[1]))throw new AssertionError();
    System.out.print(ok?"1 | ":"0 | ");print(b);System.out.println();
  }}
}
"""
    for name,s in files.items(): (p/name).write_text(s)
    subprocess.run(['javac','-Xlint:all','-Werror',*files],cwd=p,check=True)
    lines=subprocess.check_output(['java','hp.Check'],cwd=p,text=True).splitlines()
    bag_cases=subprocess.check_output(['java','hp.BagCheck'],cwd=p,text=True).splitlines()
rows={k:[] for k in 'HGSTWF'}
for line in lines:
    k,*parts=line.split(); rows[k].append(parts)
assert [len(rows[k]) for k in 'HGSTWF']==[17,25,25,306,150,2]
# Store only representable nonterminal edges; shield filters exactly as original.
out=['// BEGIN GENERATED UPGRADE DATA (Evidence/upgrade_oracle.py)','// Tree.java prices and edges; negative Java group IDs mapped to reserved sentinels.','const UPGRADE_PLANK: u16 = 65535;','const UPGRADE_STONE: u16 = 65533;']
for k,name,cap in [('H','HEAD_NEXT',17),('G','GUARD_NEXT',25),('S','SHIELD_NEXT',25)]:
    out.append(f'static {name}: [&[u16]; {cap}] = [')
    for i,*v in rows[k]: out.append('    &['+', '.join(x for x in v if int(x)<cap)+'],')
    out.append('];')
# deduplicate exact rows into a table of slices, indexed by type and destination.
prices=[]
for k,name,cols,dim in [('T','HEAD_PRICE',17,18),('W','GUARD_PRICE',25,6)]:
    matrix=[[] for _ in range(dim)]
    for kind,to,*pairs in rows[k]:
        row=tuple((int(a)%65536,int(b)) for a,b in (x.split(':') for x in pairs)); assert len(row)<=5
        if row not in prices: prices.append(row)
        assert len(matrix[int(kind)])==int(to); matrix[int(kind)].append(prices.index(row))
    out.append(f'static {name}: [[usize; {cols}]; {dim}] = [')
    out.extend('    ['+', '.join(map(str,r))+'],' for r in matrix); out.append('];')
out.append(f'static UPGRADE_PRICES: [&[(u16, u16)]; {len(prices)}] = [')
out.extend('    &['+', '.join(f'({a}, {b})' for a,b in r)+'],' for r in prices); out.append('];')
for (w,*ids),name in zip(rows['F'],['UPGRADE_PLANK_IDS','UPGRADE_STONE_IDS']): out.append(f'const {name}: &[u16] = &['+', '.join(ids)+'];')
out.append('// END GENERATED UPGRADE DATA'); fragment='\n'.join(out)+'\n'
if len(sys.argv)>2:
    assert sys.argv[2]=='--write'; pathlib.Path(sys.argv[3]).write_text(fragment)
else:
    rust=read(pathlib.Path(__file__).resolve().parent.parent/'Changes/native/src/bag.rs'); assert fragment in rust, 'generated tables differ'
print(f'Original Tree executed: 67 edge lists, 456 price rows, {len(prices)} unique costs, 2 ingredient-group expansions. Exact generated fragment verified.')

# Compare exact layouts of Java Bag.has/take against an independent model of
# the Rust scratch-copy transaction. Group alternatives are source-derived.
def pairs(s): return [tuple(map(int,x.split(':'))) for x in s.split()]
groups={int(w):set(map(int,ids)) for w,*ids in rows['F']}
def fits(w,i): return 0<i<1024 and (i in groups[w] if w in groups else w==i)
def plan(b,price):
    next=b[:]
    for want,count in price:
        left=count
        for i in range(35,-1,-1):
            item,n=next[i]
            if not fits(want,item): continue
            k=min(n,left);left-=k;n-=k;next[i]=(item,n) if n else (0,0)
            if not left: break
        if left:return False,b
    return True,next
ok_count=0
for case in bag_cases:
    price,b,ok,after=case.split('|'); price=pairs(price); b=pairs(b); after=pairs(after)
    ok_model,result=plan(b,price)
    assert (ok_model,result)==(bool(int(ok)),after)
    ok_count+=ok_model
assert len(bag_cases)==6000 and 0<ok_count<6000
print(f'6,000 original Java Bag.has/take vs model: {ok_count:,} successful, {6000-ok_count:,} atomic refusals, all exact slot layouts.')
