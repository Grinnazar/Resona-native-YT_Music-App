"""Clean bodies for the animals made of light: a grid of rings and lines, fins that grow out of the skin edge by edge."""
import numpy as np
from sdf import spline, pchip


class Skin:
    """Collects points and faces. uv counts rings (u) and lines (v): every whole number is a wire, so the engine can draw clean quads."""
    def __init__(s): s.P, s.F, s.C, s.tag, s.t = [], [], [], [], []

    def add(s, P, tag, t):
        a = len(s.P); P = np.asarray(P, float); s.P += list(P); s.tag += [tag] * len(P); s.t += list(np.broadcast_to(t, len(P)).astype(float)); return np.arange(a, a + len(P))

    def face(s, idx, uv): s.F.append(tuple(int(i) for i in idx)); s.C.append(uv)

    def strip(s, a, b, ua, ub, closed=True):
        """Quads between two rows of points."""
        n = len(a)
        for i in range(n if closed else n - 1): j = (i + 1) % n; s.face((a[i], a[j], b[j], b[i]), [(ua, i), (ua, i + 1), (ub, i + 1), (ub, i)])

    def cap(s, ring, centre, tag, t, u0, u1):
        c = s.add([centre], tag, t)[0]; n = len(ring)
        for i in range(n): s.face((ring[i], ring[(i + 1) % n], c), [(u0, i), (u0, i + 1), (u1, i + 0.5)])

    def mesh(s, name='body'):
        """Blender object with corner uv, all faces looking outwards."""
        import bpy, bmesh, kit
        P = np.array(s.P); o = kit.make(name, P * (1, -1, 1), s.F); me = o.data; l = me.uv_layers.new(name='uv'); l.data.foreach_set('uv', np.array([c for f in s.C for c in f], np.float32).reshape(-1))
        bm = bmesh.new(); bm.from_mesh(me); bmesh.ops.recalc_face_normals(bm, faces=bm.faces); print('open edges', sum(e.is_boundary for e in bm.edges), 'odd edges', sum(len(e.link_faces) > 2 for e in bm.edges)); bm.to_mesh(me); bm.free(); me.update()
        return o, P, np.array(s.tag).astype(str), np.array(s.t)


def patch(G, i0, i1, j0, j1):
    """Border of a window in the grid G[ring][line] and the faces to leave out. Starts in the middle of the front edge and runs over j1."""
    jm = (j0 + j1) // 2; f = [G[i0][j] for j in range(jm, j1 + 1)]; a = [G[i][j1] for i in range(i0 + 1, i1)]; b = [G[i1][j] for j in range(j1, j0 - 1, -1)]; c = [G[i][j0] for i in range(i1 - 1, i0, -1)]; d = [G[i0][j] for j in range(j0, jm)]
    return np.array(f + a + b + c + d), {(i, j) for i in range(i0, i1) for j in range(j0, j1)}


def blade(n_front, n_side, le, te, up, thick, power=0.62):
    """Cross section of a fin with 2 * (n_side + n_front) points in the order of `patch`: front edge, one face, back edge, other face."""
    m = n_side + n_front; x = 0.5 - 0.5 * np.cos(np.pi * np.arange(m + 1) / m); y = thick * (2.6 * np.sqrt(np.clip(x, 0, 1)) * (1 - x) ** 1.1 * 0.62)
    low = [le + (te - le) * a - up * b for a, b in zip(x, y)]; high = [le + (te - le) * a + up * b for a, b in zip(x[1:-1][::-1], y[1:-1][::-1])]
    return np.array(low + high)


def bspline(u, n):
    """Smooth weights for n bones in a row; u = 0..n along them."""
    b = lambda x: np.where(np.abs(x) < 0.5, 0.75 - x ** 2, np.where(np.abs(x) < 1.5, 0.5 * (1.5 - np.abs(x)) ** 2, 0)); u = np.asarray(u, float)
    W = np.stack([b(u - i - 0.5) for i in range(n)], 1); W[:, 0] += b(u + 0.5) + (u < -0.9); W[:, -1] += b(u - n - 0.5) + (u > n + 0.9); return W / np.maximum(W.sum(1, keepdims=True), 1e-9)
