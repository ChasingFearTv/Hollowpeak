"""Brings the finished flags, carpets and pictures of the lizard folk into the game: the same shapes, with pictures of a sensible size.
   python -I tools/deepwell.py <folder with Deepwell *.glb>     writes art/models/Deepwell *.glb"""
import sys, os, io, json, glob, struct
from PIL import Image
OUT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'art', 'models')
for f in sorted(glob.glob(os.path.join(sys.argv[1], 'Deepwell *.glb'))):
    a = open(f, 'rb').read(); n = struct.unpack('<I', a[12:16])[0]; j = json.loads(a[20:20 + n]); d = a[28 + n:]; most = 1024 if 'Banner' in f else 768 if 'Painting' in f else 512
    out = bytearray(); pics = {i['bufferView']: i for i in j.get('images', []) if 'bufferView' in i}
    for k, v in enumerate(j['bufferViews']):
        o = v.get('byteOffset', 0); b = d[o:o + v['byteLength']]
        if k in pics:
            p = Image.open(io.BytesIO(b)).convert('RGB'); s = most / max(p.size)
            if s < 1: p = p.resize((round(p.width * s), round(p.height * s)), Image.LANCZOS)
            q = io.BytesIO(); p.save(q, 'JPEG', quality=93); b = q.getvalue(); pics[k]['mimeType'] = 'image/jpeg'
        while len(out) % 4: out.append(0)
        v['byteOffset'] = len(out); v['byteLength'] = len(b); v['buffer'] = 0; out += b
    while len(out) % 4: out.append(0)
    j['buffers'] = [{'byteLength': len(out)}]; t = json.dumps(j).encode(); t += b' ' * (-len(t) % 4)
    g = os.path.join(OUT, os.path.basename(f)); open(g, 'wb').write(struct.pack('<III', 0x46546C67, 2, 28 + len(t) + len(out)) + struct.pack('<II', len(t), 0x4E4F534A) + t + struct.pack('<II', len(out), 0x004E4942) + out); print(os.path.basename(f), len(a) // 1024, '->', os.path.getsize(g) // 1024, 'KB')
