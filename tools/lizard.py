"""The tails of the lizard folk: gives them joints (tail.py) and lays them straight behind the body; in the pictures they are swung to one side. The heads look straight ahead.
   python -I tools/lizard.py [name ...]    after bind.py; then jaw.py"""
import sys, os, json, struct, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import tail
NAMES = ['Basalt Mason', 'Glowcap Tender', 'Cistern Keeper', 'Ember Potter', 'Echo Elder']
def turn(a, b):
    a, b = a / np.linalg.norm(a), b / np.linalg.norm(b); v = np.cross(a, b); c = a @ b; K = np.array([[0, -v[2], v[1]], [v[2], 0, -v[0]], [-v[1], v[0], 0]]); return np.eye(3) + K + K @ K / (1 + c)
# the eyes as one sees them in the head's own box, in tenths: the left one from the side (forward, up), the right one from the front (left, up)
EYES = {'Glowcap Tender': (7.25, 7.05, 4.55, 4.9), 'Cistern Keeper': (7.0, 7.35, 4.1, 5.4), 'Ember Potter': (8.0, 6.1, 1.55, 4.75), 'Echo Elder': (7.8, 6.6, 1.65, 5.3)}
def level(name, V, on):
    """The turn that lays the line between the eyes level and straight across."""
    if name not in EYES: return np.eye(3), np.zeros(3)
    p = V[on > .55]; lo = p.min(0); s = np.ptp(p, 0); z, y, x2, y2 = EYES[name]; L = np.array([0, lo[1] + y / 10 * s[1], lo[2] + z / 10 * s[2]]); R = np.array([lo[0] + x2 / 10 * s[0], lo[1] + y2 / 10 * s[1], 0])
    k = np.hypot(p[:, 1] - L[1], p[:, 2] - L[2]) < .014; L[0] = p[k][p[k][:, 0] > 0][:, 0].max(); k = np.hypot(p[:, 0] - R[0], p[:, 1] - R[1]) < .014; R[2] = p[k][:, 2].max(); print('%-16s eyes' % name, L.round(3), R.round(3)); return turn(L - R, np.array([1., 0, 0])), (L + R) / 2
def straight(name):
    P = os.path.join(tail.DIR, name + '.skin'); b = open(P, 'rb').read(); i = b.index(b'\n'); h = json.loads(b[:i]); h['joints'] = {}; open(P, 'wb').write(json.dumps(h).encode() + b[i:]); tail.tail(name, True, True)
    b = open(P, 'rb').read(); i = b.index(b'\n'); h = json.loads(b[:i]); S = np.frombuffer(b[i + 1:], 'u1').reshape(-1, 10); N = h['bones']; J = h['joints']; T = [q for q in ('tail1', 'tail2', 'tail3', 'tail4') if q in J]
    if not T: return print(name, 'has no tail')
    at = [np.array(J[q][:3]) for q in T] + [np.array(J[T[-1]][3:])]; to = [at[0]]
    for k in range(len(T)):
        d = at[k + 1] - at[k]; l = np.linalg.norm(d); x = at[0][0] * max(0, 1 - (k + 1) / 2) - to[k][0]; y = np.clip(d[1], -.93 * l, .3 * l); to.append(to[k] + np.array([x, y, -np.sqrt(max(1e-6, l * l - x * x - y * y))]))
    R = {N.index(q): (turn(at[k + 1] - at[k], to[k + 1] - to[k]), at[k], to[k]) for k, q in enumerate(T)}
    G = os.path.join(tail.DIR, name + '.glb'); g = bytearray(open(G, 'rb').read()); l = struct.unpack('<I', g[12:16])[0]; j = json.loads(bytes(g[20:20 + l])); q = j['meshes'][0]['primitives'][0]['attributes']
    def arr(i): a = j['accessors'][i]; v = j['bufferViews'][a['bufferView']]; return np.ndarray((a['count'], 3), '<f4', g, 28 + l + v.get('byteOffset', 0) + a.get('byteOffset', 0), (v.get('byteStride', 12), 4))
    raw, rn = arr(q['POSITION']), arr(q['NORMAL']); V, M = raw.astype(float), rn.astype(float); hb = N.index('head'); on = ((S[:, :4] == hb) * S[:, 4:8].astype(int)).sum(1) / 255.; z = h['size']; neck = np.array([0, z['leg'] + z['torso'] + z['neck'], 0]); r, mid = level(name, V, on); e = neck + r @ (mid - neck); R[hb] = (r, neck, neck - (e[0], 0, 0)); print('%-16s head turned by %.1f, middle %.3f aside' % (name, np.degrees(np.arccos((np.trace(r) - 1) / 2)), e[0]))
    X, Y = np.zeros_like(V), np.zeros_like(M)
    for k in range(4):
        w = S[:, 4 + k] / 255.
        for bone in np.unique(S[w > 0, k]):
            on = (S[:, k] == bone) & (w > 0); r, a, t = R.get(int(bone), (np.eye(3), np.zeros(3), np.zeros(3))); X[on] += ((V[on] - a) @ r.T + t) * w[on, None]; Y[on] += M[on] @ r.T * w[on, None]
    Y /= np.linalg.norm(Y, axis=1)[:, None] + 1e-9; raw[:] = X; rn[:] = Y; a = j['accessors'][q['POSITION']]
    if 'min' in a: a['min'], a['max'] = X.min(0).tolist(), X.max(0).tolist(); s = json.dumps(j).encode(); s += b' ' * (-len(s) % 4); g = g[:12] + struct.pack('<I', len(s)) + g[16:20] + s + g[20 + l:]; g[8:12] = struct.pack('<I', len(g))
    for k, q in enumerate(T): J[q] = [round(float(x), 4) for x in (*to[k], *to[k + 1])]
    open(G, 'wb').write(g); open(P, 'wb').write(json.dumps(h).encode() + b'\n' + S.tobytes()); print('%-16s' % name, 'tail from', to[0].round(2), 'to', to[-1].round(2), 'was at', at[-1].round(2))
if __name__ == '__main__':
    for n in sys.argv[1:] or NAMES: straight(n)
