"""Prints the silhouettes of the reference sheets: for a row of the picture, where the figure begins and ends (pixels from the middle of the figure)."""
import sys, numpy as np
from PIL import Image
R = 'art/player_character/refs/'
def mask(path):
    a = np.asarray(Image.open(path).convert('RGB')).astype(int); mx, mn = a.max(2), a.min(2)
    return (mn < 150) | (mx - mn > 28)
def runs(row, least=3, join=3):
    i = np.flatnonzero(row); o = []
    for x in i:
        if o and x - o[-1][1] <= join: o[-1][1] = x
        else: o.append([x, x])
    return [(a, b) for a, b in o if b - a >= least]
if __name__ == '__main__':
    for who in ('male', 'female'):
        m1 = mask(R + who + '/1_orthographic_turnaround.webp'); m2 = mask(R + who + '/2_technical_rigging.webp')
        tx = {'male': 438, 'female': 436}[who]
        print(who, 'row | front (175) | side facing left (x) | T-pose front (%d)' % tx)
        for y in list(range(106, 232, 5)) + list(range(232, 690, 11)):
            f = ' '.join('%d..%d' % (a - 175, b - 175) for a, b in runs(m1[y, 55:296]) for a, b in [(a + 55, b + 55)])
            s = ' '.join('%d..%d' % (a + 610, b + 610) for a, b in runs(m1[y, 610:735]))
            t = ' '.join('%d..%d' % (a + 200 - tx, b + 200 - tx) for a, b in runs(m2[y, 200:600]))
            print(y, '|', f, '|', s, '|', t)
