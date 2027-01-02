#!/usr/bin/env python3
"""Independent model of original MeshWriter finish. Not Rust/FFM execution."""
from pathlib import Path
MASK = (1 << 32) - 1
MASK64 = (1 << 64) - 1

def fixture(case):
    count = {0: 0, 64: 160001, 65: 160003, 66: 280001}.get(case, 1 + case * 37 % 307)
    state = 0x7a9331e5 ^ case
    def rng():
        nonlocal state
        state ^= (state << 13) & MASK
        state ^= state >> 17
        state ^= (state << 5) & MASK
        return state
    v = []
    for i in range(count):
        row = [rng() for _ in range(7)]
        lit = False if case == 65 else i % 3 == 0 if case == 66 else case % 7 == 1 or (case % 7 != 2 and i % 3 == 0)
        row[4] = (row[4] & ~255) | int(lit)
        v.append(row)
    groups = []
    for g in range(3):
        n = 0 if not count else count // (g+1) if case >= 64 else 0 if (case % 7 == 3 and g == 0) or (case % 7 == 4 and g != 0) else (case*(g+7)+11)%181
        groups.append([rng()%count for _ in range(3*n)])
    return v, groups

def model(v, groups, shallow):
    solids, cut, water = groups
    # The model intentionally uses a dictionary and sorted set rather than the
    # production two-map implementation. Compare exact array order, not sets.
    lit, dark = [], []
    for o in range(0, len(solids), 3):
        tri = solids[o:o+3]
        if any(v[i][4] & 255 for i in tri):
            lit.extend(tri)
        elif not shallow:
            dark.extend(tri)
    source = lit + cut + water
    day_ids = sorted(set(source))
    deep_ids = list(dict.fromkeys(dark))
    day_map = {i:n for n,i in enumerate(day_ids)}
    deep_map = {i:n for n,i in enumerate(deep_ids)}
    dv = [w for i in day_ids for w in v[i]]
    di = [day_map[i] for i in source]
    ev = [w for i in deep_ids for w in v[i]]
    ei = [deep_map[i] for i in dark]
    assert all(0 <= i < len(day_ids) for i in di)
    assert all(0 <= i < len(deep_ids) for i in ei)
    # Client's existing merge rotates only deep indices ahead of water.
    # CP35 records the original dry daylight count before this operation.
    shadow_end = len(lit)+len(cut)
    combined = di[:shadow_end] + [i+len(day_ids) for i in ei] + di[shadow_end:]
    assert combined[:shadow_end] == di[:shadow_end]
    assert combined[shadow_end:shadow_end+len(ei)] == [i+len(day_ids) for i in ei]
    assert combined[shadow_end+len(ei):] == di[shadow_end:]
    counts = [len(day_ids),len(lit),len(cut),len(water),len(deep_ids),len(dark)]
    h=0xcbf29ce484222325
    for a in (dv,di,ev,ei):
        h=((h^len(a))*0x100000001b3)&MASK64
        for w in a:
            h=((h^w)*0x100000001b3)&MASK64
    for n in counts:
        h=((h^n)*0x100000001b3)&MASK64
    return h,sum(map(len,(dv,di,ev,ei)))

if __name__ == '__main__':
    path=Path(__file__).with_name('mesh_finish_fixtures.txt')
    cases=vertices=indices=words=0
    for line in path.read_text().splitlines():
        c,s,h=line.split(); v,g=fixture(int(c)); actual,n=model(v,g,s=='1')
        assert actual==int(h,16),(c,s,f'{actual:016x}',h)
        cases+=1; vertices+=len(v); indices+=sum(map(len,g)); words+=n
    print(f'PASS: {cases} independent original MeshWriter digests, {vertices:,} input vertices, {indices:,} input indices, {words:,} emitted words; daylight/deep/water range checks. Python model, not Rust or GPU execution.')
