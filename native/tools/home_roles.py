#!/usr/bin/env python3
"""Derive the supported native roles from the original Home registration order."""
from pathlib import Path
import re,sys
root=Path(__file__).resolve().parents[2]
s=(root/'src/hp/Home.java').read_text()
s=s[s.index('    static {\n'):s.index('    /** An item of the world')]
rows=list(re.finditer(r'(?m)^\s*(a|hold|sit|daily)\("([^"]+)"(?:, How\.(\w+))?',s))
assert len(rows)==54
roles=['other']*256
roles[109]='cook';roles[111]='bed'
for i,m in enumerate(rows):
    role={'COOK':'cook','SLEEP':'bed','LOOKS':'looks'}.get(m[3])
    if role:roles[198+i]=role
out='\n'.join(roles)+'\n'
f=Path(__file__).with_name('home_roles.txt')
if '--generate' in sys.argv:f.write_text(out)
else:assert f.read_text()==out
print('PASS: 54 original Home registrations, seven native furniture role aliases')
