"""Independent CP41 cache model; no claim of Rust execution or elapsed speedup.
Uses retained Java search fixtures and the independent original search model.
"""
from pathlib import Path
import runpy
import random
from collections import OrderedDict

root = Path(__file__).resolve().parent
ns = runpy.run_path(str(root / 'drainage_search_oracle.py'))
model = ns['model']
original_height = model.__globals__['height']
eager = demand = 0
for line in (root / 'drainage_search_fixtures.txt').read_text().splitlines():
    mode, seed, x, z, *expected = map(int, line.split())
    seen = set()
    def observed(mode, seed, p, start):
        seen.add(p)
        return original_height(mode, seed, p, start)
    model.__globals__['height'] = observed
    got, count = model(mode, seed, (x, z))
    assert got == expected and count == len(seen)
    eager += 4096 * len({(a//64, b//64) for a,b in seen})
    demand += len(seen)
model.__globals__['height'] = original_height
print(f'Cold-cache cost model: {eager} eager height evaluations vs {demand} demanded across 256 independent searches')

# Exercise mixed point and block consumers, world invalidation, recency and
# eviction. Synthetic integer heights are deliberately independent of query order.
rng = random.Random(0x483431)
slots = OrderedDict()
world = None
calls = 0

def i32(x): return ((x + 2**31) % 2**32) - 2**31

def value(w, key, i):
    x,z = i32(key[0]*64+i%64),i32(key[1]*64+i//64)
    return (x*31+z*17+w[0]*13+w[1]*3+w[2]) % 65521

def get(w,key,indices):
    global world,calls
    if world != w:
        slots.clear();world=w
    slot = slots.pop(key, {})
    slots[key]=slot
    if len(slots)>64:slots.popitem(last=False)
    for i in indices:
        if i not in slot:
            slot[i]=value(w,key,i);calls+=1
        assert slot[i]==value(w,key,i)
    return slot

for j in range(12000):
    w=(j//4000, j//1000%5, j//2000%2)
    key=(rng.randrange(-5,6),rng.randrange(-5,6))
    i=rng.randrange(4096)
    get(w,key,[i,i])
    if j%199==0:
        before=calls;slot=get(w,key,range(4096));assert len(slot)==4096
        after=calls;get(w,key,range(4096));assert calls==after
        assert 0<=after-before<=4096
    assert len(slots)<=64
print(f'PASS 12000 mixed point/cache operations; 61 dense completions and warm reuses; {calls} synthetic evaluations')
