"""Manta ray made of light, 5.2 m from tip to tip.   b.sh build_manta.py"""
import sys, os
WORK = os.environ['NEON_WORK'] + '/cast'; HERE = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [HERE, os.path.join(HERE, 'lib')]
import bpy, numpy as np, kit
from pose import R, bake
from hull import Skin, bspline
from sdf import spline, pchip
V = lambda *p: np.array(p, float); step = kit.step
bpy.ops.wm.read_factory_settings(use_empty=True)
HALF = 18; N = 2 * HALF; TIP = 2.62
xs = np.array([0, .09, .18, .27, .35, .42, .47, .52, .57, .62, .70, .80, .91, 1.03, 1.16, 1.29, 1.42, 1.55, 1.68, 1.81, 1.93, 2.05, 2.16, 2.27, 2.37, 2.46, 2.54, 2.60, TIP]); C = len(xs) - 1; X = np.concatenate([-xs[:0:-1], xs])
lead = lambda x: spline(*zip((0, .98), (.2, .985), (.42, .95), (.62, .86), (.85, .74), (1.2, .48), (1.6, .10), (2.0, -.34), (2.3, -.72), (2.5, -1.04), (2.62, -1.32)), x)
trail = lambda x: spline(*zip((0, -1.20), (.14, -1.25), (.30, -1.20), (.5, -1.03), (.8, -.84), (1.2, -.73), (1.6, -.75), (2.0, -.89), (2.3, -1.06), (2.5, -1.24), (2.62, -1.39)), x)
hi = lambda x: pchip([0, .3, .5, .76, 1.1, 1.6, 2.1, 2.62], [.315, .305, .262, .205, .138, .076, .036, .009], x); lo = lambda x: pchip([0, .3, .5, .76, 1.1, 1.6, 2.1, 2.62], [.250, .240, .205, .150, .092, .046, .020, .005], x)
f = lambda c: c ** 0.55 * (1 - c) ** 0.95; fm = f(np.linspace(0.01, 0.99, 200)).max()
S_ = Skin(); G = []; jj = np.arange(N); frac = np.where(jj <= HALF, 0.5 + 0.5 * np.cos(np.pi * jj / HALF), 0.5 - 0.5 * np.cos(np.pi * (jj - HALF) / HALF))          # 1 = back edge, 0 = front edge
for x in X:
    a = abs(x); le, te = float(lead(a)), float(trail(a)); c = frac.copy(); s = le + (te - le) * c; y = f(np.clip(c, 0, 1)) / fm; z = np.where(jj <= HALF, y * float(hi(a)), -y * float(lo(a)))
    z = z + 0.05 * np.exp(-(a / 0.16) ** 2) * (jj < HALF) * np.exp(-((c - 0.45) / 0.35) ** 2)                                                  # ridge of the back
    if a < 0.42: k = 1 - (a / 0.42) ** 4; s[HALF] -= 0.17 * k; s[HALF - 1] -= 0.045 * k; s[HALF + 1] -= 0.075 * k; z[HALF - 1] += 0.035 * k; z[HALF + 1] -= 0.030 * k                 # the wide mouth
    G.append(S_.add(np.stack([np.full(N, x), s, z], 1), 'body', a))
# window for the horns: stations .42 - .62, two lines above and below the front edge
i0, i1, j0, j1 = C + 5, C + 9, HALF - 2, HALF + 2; jm = HALF
loop = [(i0, j) for j in range(jm, j1 + 1)] + [(i, j1) for i in range(i0 + 1, i1)] + [(i1, j) for j in range(j1, j0 - 1, -1)] + [(i, j0) for i in range(i1 - 1, i0, -1)] + [(i0, j) for j in range(j0, jm)]
skip = {(i, j) for i in range(i0, i1) for j in range(j0, j1)}; skip |= {(2 * C - i - 1, j) for i, j in skip}
for i in range(len(X) - 1):
    for j in range(N):
        if (i, j) not in skip: k = (j + 1) % N; S_.face((G[i][j], G[i][k], G[i + 1][k], G[i + 1][j]), [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)])
for i, d in ((0, -1), (len(X) - 1, 1)): S_.cap(G[i], (d * (TIP + 0.02), -1.365, 0), 'body', TIP, i, i + d)
HP = V((.52, .86, .00), (.545, .99, -.004), (.560, 1.12, -.020), (.562, 1.25, -.055), (.545, 1.37, -.110), (.512, 1.47, -.180), (.468, 1.535, -.262))
horn = lambda u: V(*[float(spline(np.linspace(0, 1, 7), HP[:, k], u)) for k in range(3)])
for side in (1, -1):
    ids = [G[i if side > 0 else 2 * C - i][j] for i, j in loop]; prev = np.array(ids); P0 = np.array([S_.P[i] for i in ids]) * (side, 1, 1); m = len(ids); us = [0.10, 0.2, 0.31, 0.43, 0.55, 0.67, 0.78, 0.88, 0.96]
    for q, u in enumerate(us):
        c = horn(u); d = horn(min(u + 0.03, 1)) - horn(u - 0.03); d /= np.linalg.norm(d); tw = np.radians(8 + 62 * u); w = V(np.cos(tw), 0, np.sin(tw)); w = w - d * (w @ d); w /= np.linalg.norm(w); n = np.cross(w, d); n *= np.sign(n[2])
        wd, th = np.interp(u, [0, .3, .6, .85, 1], [.108, .112, .108, .078, .030]), np.interp(u, [0, .3, .7, 1], [.075, .040, .026, .010]); a = 2 * np.pi * np.arange(m) / m; Q = c - np.outer(np.cos(a), w) * wd - np.outer(np.sin(a), n) * th
        b = step(u, 0.0, 0.30); Q = Q * b + (P0 - P0.mean(0) + c) * (1 - b); row = S_.add(Q * (side, 1, 1), 'horn' + 'RL'[side > 0], u); S_.strip(prev, row, q, q + 1); prev = row
    S_.cap(prev, horn(1.0) * (side, 1, 1), 'horn' + 'RL'[side > 0], 1.0, len(us), len(us) + 1)
# whip tail
TL = np.linspace(0, 1, 15); prev = None
for q, u in enumerate(TL):
    r = 0.052 * (1 - u) ** 0.8 + 0.006; a = 2 * np.pi * np.arange(8) / 8; row = S_.add(np.stack([r * np.sin(a), np.full(8, -1.06 - 1.75 * u), 0.012 + r * np.cos(a) + 0.03 * u], 1), 'tail', u)
    if prev is None: S_.cap(row, (0, -1.02, 0.012), 'tail', 0, 0, -1)
    else: S_.strip(prev, row, q - 1, q)
    prev = row
S_.cap(prev, (0, -2.86, 0.043), 'tail', 1, len(TL) - 1, len(TL))
body, P, tag, t = S_.mesh()
eyes = []
for side in (1, -1):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=10, ring_count=7, radius=0.036, location=(side * 0.665, -0.775, 0.030)); e = bpy.context.object; bpy.ops.object.transform_apply(location=True, rotation=True, scale=True); e.data.shade_smooth(); eyes.append(e)

Y = lambda *p: V(p[0], -p[1], p[2]); bones = [('root', None, (0, 0, 0), (0, -0.6, 0), (0, 0, 1)), ('body', 'root', Y(0, -.4, .02), Y(0, .7, .02), (0, 0, 1))]; WX = [.30, .74, 1.20, 1.66, 2.12, 2.62]; WS = [0.02, .0, -.10, -.34, -.80, -1.34]
for side, e in ((1, '.L'), (-1, '.R')):
    for i in range(5): bones.append((f'wing.{i + 1:02}' + e, 'body' if i == 0 else f'wing.{i:02}' + e, Y(side * WX[i], WS[i], 0), Y(side * WX[i + 1], WS[i + 1], 0), (0, 0, 1)))
    for i, (a, b) in enumerate(((0.0, 0.5), (0.5, 1.0))): bones.append((f'horn.{i + 1:02}' + e, 'body' if i == 0 else 'horn.01' + e, Y(*(horn(a) * (side, 1, 1))), Y(*(horn(b) * (side, 1, 1))), (0, 0, 1)))
for i in range(5): bones.append((f'tail.{i + 1:02}', 'body' if i == 0 else f'tail.{i:02}', Y(0, -1.10 - .35 * i, .02), Y(0, -1.10 - .35 * (i + 1), .025), (0, 0, 1)))
rg = kit.rig(bones); names = [b[0] for b in bones]; ix = names.index; W = np.zeros((len(P), len(names))); q = np.char.startswith(tag, 'body') | np.char.startswith(tag, 'horn')
w = bspline(np.interp(np.abs(P[:, 0]), [0] + WX, np.arange(7.0) * 1.0), 6)
for side, e in ((1, '.L'), (-1, '.R')):
    m = q & (P[:, 0] * side >= 0)
    for k in range(6): W[m, ix('body' if k == 0 else f'wing.{k:02}' + e)] = w[m, k]
    m = tag == 'horn' + e[1]; r = step(t[m], 0.0, 0.3); h = step(t[m], 0.32, 0.68); W[m] *= (1 - r)[:, None]; W[m, ix('horn.01' + e)] += r * (1 - h); W[m, ix('horn.02' + e)] += r * h
m = tag == 'tail'; wt = bspline(t[m] * 5, 5); W[m, ix('body')] = 1 - step(t[m], 0, 0.08)
for k in range(5): W[m, ix(f'tail.{k + 1:02}')] = wt[:, k] * step(t[m], 0, 0.08)
kit.set_weights(body, names, W); [kit.rigid(e, 'body') for e in eyes]

n = kit.arrays(body.data)[1]; up = step(n[:, 2], -0.25, 0.25); ax = np.abs(P[:, 0]); chord = (lead(ax) - P[:, 1]) / np.maximum(lead(ax) - trail(ax), 1e-3)
top = V(0.34, 0.16, 0.98); pale = V(1.0, 0.66, 0.94); patch_ = step(-np.abs(chord - 0.20 - 0.10 * ax), -0.13, -0.05) * step(ax, 0.22, 0.42) * step(-ax, -1.45, -1.0) * up      # the bright shoulders
col = top * up[:, None] + pale * (1 - up)[:, None]; col = col * (1 - patch_[:, None]) + V(1.0, 0.80, 1.0) * patch_[:, None]; edge = np.maximum(step(-chord, -0.05, 0.0), step(chord, 0.95, 1.0)) * (tag == 'body')
glow = 0.26 + 0.16 * (1 - up) + 0.45 * patch_ + 0.40 * edge + 0.25 * step(ax, 1.7, 2.6); hn = np.char.startswith(tag, 'horn'); col[hn] = V(1.0, 0.42, 0.86); glow[hn] = 0.45 + 0.45 * t[hn]; tl = tag == 'tail'; col[tl] = V(0.62, 0.36, 1.0); glow[tl] = 0.55 + 0.4 * t[tl]
for i, x in enumerate(X):                                                        # gills: five bright strokes on each side of the breast
    if 0.15 < abs(x) < 0.45:
        for j in range(HALF + 7, HALF + 12): glow[G[i][j]] = 1.0; col[G[i][j]] = V(1.0, 0.55, 0.80)
ao = kit.occlusion(P * (1, -1, 1), n, kit.tree(body), 0.7, 24, eps=0.006); kit.paint(body, np.concatenate([col, ao[:, None]], 1), np.stack([np.full(len(P), .35), np.zeros(len(P)), np.clip(glow, 0, 1), np.zeros(len(P))], 1)); body.data.materials.append(kit.surface('wire'))
for e in eyes: kit.paint(e, (1.0, 0.95, 0.85, 1), (0.1, 0, 1.0, 0)); e.data.materials.append(kit.surface('glow')); kit.uv_from(e)
body = kit.join([body, *eyes]); kit.bind(body, rg); print('manta:', kit.count(body), 'triangles', len(rg.data.bones), 'bones', np.round(P.max(0) - P.min(0), 2))

T_, FPS = 4.0, 30; TAU = 2 * np.pi; AMP, REST, TW = (9, 11, 12, 13, 14), (3.0, 3.5, 2.5, 0.5, -2.5), (1.5, 3.0, 4.5, 6.0, 8.0)


def swim(r, t, f):
    w = TAU * t / T_; w = w + 0.30 * np.sin(w + 0.9)                                   # the stroke down is quicker than the way up
    G = R(3.2 * np.cos(w - 0.5), 1.0 * np.sin(w), 1.6 * np.sin(w + 1.1)); r.place('root', np.eye(3)); r.place('body', G, r.at('body') + V(0.03 * np.sin(w + 1), 0.05 * np.sin(w + 0.4), -0.135 * np.sin(w - 0.25)))
    for s, e in ((1, '.L'), (-1, '.R')):
        k, d = (1.0, 0.0) if s > 0 else (0.93, 0.10)
        for i in range(5): ph = w - 0.44 * i - d; r.turn(f'wing.{i + 1:02}' + e, R(TW[i] * np.cos(ph - 0.25), s * 1.0 * i * np.cos(ph), -s * (REST[i] + k * AMP[i] * np.sin(ph))))
        r.turn('horn.01' + e, R(-3 + 3 * np.sin(w - 0.8 - 2 * d), s * (2 + 2.5 * np.sin(w - 0.3 - d)), 0)); r.turn('horn.02' + e, R(-4 + 6 * np.sin(w - 1.6 - 2 * d), s * 4 * np.sin(w - 1.1 - d), 0))
    for i in range(5): r.turn(f'tail.{i + 1:02}', R(-3.4 * np.cos(w - 0.9 - 0.62 * i) + (2 if i == 0 else 0), 2.4 * np.sin(w - 0.55 * i + 0.5), 0))


bake(rg, 'swim', int(T_ * FPS), FPS, swim); bpy.ops.wm.save_as_mainfile(filepath=os.path.join(WORK, 'manta.blend'), compress=True)
