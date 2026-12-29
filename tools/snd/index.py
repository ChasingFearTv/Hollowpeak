# every sound file gets a lasting number; ogg and wav are read directly, mp3 and flac are converted by Windows
import sys, os, json
root, out = sys.argv[1], sys.argv[2]
old = json.load(open(out + '/index.json')) if os.path.exists(out + '/index.json') else {}; have = set(old.values())
files = []
for d, _, fs in os.walk(root):
    for f in sorted(fs):
        e = f.rsplit('.', 1)[-1].lower(); p = os.path.join(d, f).replace('\\', '/')[len(root):].lstrip('/')
        if e in ('ogg', 'wav', 'mp3', 'flac') and not f.startswith('._') and '__MACOSX' not in d and p not in have: files.append(p)
n = len(old); L = [[] for _ in range(3)]; k = 0
for i, p in enumerate(sorted(files), n):
    old[str(i)] = p
    if p.rsplit('.', 1)[-1].lower() in ('mp3', 'flac'): L[k % 3].append((root + '/' + p).replace('/', '\\') + '|%d.wav' % i); k += 1
json.dump(old, open(out + '/index.json', 'w'), indent=0)
for j in range(3): open(out + '/conv%d.txt' % j, 'w', encoding='utf-8').write('\n'.join(L[j]))
print(len(files), 'new files,', k, 'to convert')
