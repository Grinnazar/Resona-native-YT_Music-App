"""Humpback whale made of light: 13.8 m, body of even rings, throat pleats, long knobbly flippers, flukes.   b.sh build_whale.py [look]"""
import sys, os
WORK = os.environ['NEON_WORK'] + '/cast'; HERE = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [HERE, os.path.join(HERE, 'lib')]
import bpy, numpy as np, kit, look, pose
from pose import R, bake
from hull import Skin, patch, blade, bspline
from sdf import spline, pchip
V = lambda *p: np.array(p, float); step = kit.step
bpy.ops.wm.read_factory_settings(use_empty=True)

# station s, back, belly, half width (metres; forward is s, the middle of the body is the origin)
B = np.array([(6.42, 0.00, -0.16, 0.12), (6.28, 0.12, -0.56, 0.46), (6.02, 0.20, -0.92, 0.76), (5.5, 0.28, -1.24, 1.00), (4.8, 0.40, -1.48, 1.17), (4.0, 0.60, -1.64, 1.30), (3.0, 0.94, -1.74, 1.45), (2.0, 1.25, -1.76, 1.58), (1.0, 1.43, -1.72, 1.65), (0.0, 1.50, -1.58, 1.62),
              (-1.0, 1.47, -1.36, 1.45), (-2.0, 1.37, -1.06, 1.18), (-3.0, 1.18, -0.74, 0.87), (-4.0, 0.94, -0.46, 0.57), (-5.0, 0.70, -0.24, 0.35), (-5.7, 0.54, -0.11, 0.25), (-6.3, 0.40, -0.03, 0.20), (-6.75, 0.27, 0.06, 0.13)])
st = np.concatenate([[6.42, 6.30, 6.10, 5.84], np.arange(5.50, 2.75, -0.335), np.arange(2.62, 1.40, -0.235), np.arange(1.24, -5.4, -0.335), np.linspace(-5.62, -6.75, 7)])
prof = lambda k: (lambda s: spline(B[:, 0], B[:, k], s)); top, bot, wid = prof(1), prof(2), prof(3)
# lines round the half body: 9 over the back and flank, then the pleats of the throat, two lines each
ang = np.concatenate([np.linspace(0, 96, 9), np.linspace(96, 180, 17)[1:]]); HALF = len(ang); N = 2 * HALF - 2
mouth = lambda s: np.interp(s, [2.9, 3.3, 3.8, 4.6, 5.6, 6.4], [-0.62, -0.30, -0.12, -0.10, -0.06, -0.04])       # height of the lip line, droops towards the eye
hump = lambda s: 0.36 * np.exp(-((s + 2.35) / 0.42) ** 2) + 0.10 * np.exp(-((s + 3.2) / 0.8) ** 2)


def ring(s):
    T, Bo, W = float(top(s)), float(bot(s)), float(wid(s)); c = (T + Bo) / 2; h = (T - Bo) / 2; out = []
    head = step(s, 3.0, 4.8); pleat = step(-s, -6.15, -5.5) * step(s, -1.1, 1.2); tail = step(-s, 3.2, 5.6)
    for j, a in enumerate(np.radians(ang)):
        x, z = np.sin(a), np.cos(a); p = 2.0 + 0.25 * step(s, -1, 2) - 0.25 * tail
        k = (abs(x) ** p + abs(z) ** p) ** (-1 / p); x, z = x * k * W, z * k * h + c
        low = step(-z, -float(mouth(s)) - 0.06, -float(mouth(s)) + 0.10)
        x *= 1 - 0.27 * head * (1 - low) + 0.06 * head * low                                    # narrow upper jaw between the lips of the lower one
        if j == 0: z += float(hump(s))
        if j == 1: z += 0.18 * float(hump(s))
        if j > 8 and pleat > 0:
            r = 1 - (0.050 if j % 2 else -0.018) * pleat * min(1, (180 - ang[j]) / 12 + 0.35); x *= r; z = c + (z - c) * r
        if j in (0, 2, 4) and 3.9 < s < 6.2 and int(round((6.42 - s) / 0.335)) % 2 == (j // 2) % 2: x *= 1.045; z += 0.055                  # knobs on the head
        out.append((x, s, z))
    return np.array(out)


S_ = Skin(); G = []; total = st[0] + 7.5
for i, s in enumerate(st):
    r = ring(s); full = np.concatenate([r, (r * (-1, 1, 1))[1:-1][::-1]]); G.append(S_.add(full, 'body', s))
near = lambda s: int(np.argmin(np.abs(st - s)))
skip = {}
# flippers: from the flank behind the head
i0 = near(2.62); i1 = i0 + 5; jf0, jf1 = 8, 11
fins = []
for side in (1, -1):
    a, b = (jf0, jf1) if side > 0 else (N - jf1, N - jf0); loop, faces = patch(G, i0, i1, a, b)
    if side < 0:                                                                                 # same order as on the left: front, lower face, back, upper face
        n1 = b - (a + b) // 2; loop = np.roll(loop[::-1], 1); 
    for f in faces: skip[f] = 1
    fins.append((side, loop, 'fin'))
fl0 = len(st) - 7; fl1 = len(st) - 2; ja, jb = 5, 8
for side in (1, -1):
    a, b = (ja, jb) if side > 0 else (N - jb, N - ja); loop, faces = patch(G, fl0, fl1, a, b)
    if side < 0: loop = np.roll(loop[::-1], 1)
    for f in faces: skip[f] = 1
    fins.append((side, loop, 'fluke'))
for i in range(len(st) - 1):
    for j in range(N):
        if (i, j) not in skip: k = (j + 1) % N; S_.face((G[i][j], G[i][k], G[i + 1][k], G[i + 1][j]), [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)])
S_.cap(G[0], (0, st[0] + 0.05, -0.08), 'body', st[0], 0, -1); S_.cap(G[-1], (0, st[-1] - 0.05, 0.17), 'body', st[-1], len(st) - 1, len(st))

FIN_ROOT = V(1.40, 2.04, -0.95); FIN_DIR = V(0.80, -0.50, -0.42); FIN_DIR /= np.linalg.norm(FIN_DIR); FIN_L = 4.45
FWD = V(0, 1, 0); fc = FWD - FIN_DIR * (FWD @ FIN_DIR); fc /= np.linalg.norm(fc); FIN_UP = np.cross(fc, FIN_DIR); FIN_UP *= np.sign(FIN_UP[2])
fin_mid = lambda u: FIN_ROOT + FIN_DIR * FIN_L * u + fc * (0.20 * np.sin(np.pi * min(u * 1.1, 1)) - 0.62 * u ** 2.2) + V(0, 0, 1) * (-0.10 * np.sin(np.pi * u))
FLUKE_ROOT = V(0.16, -6.22, 0.20)
for side, loop, kind in fins:
    m = len(loop); nf, ns = (3, 4) if False else (None, None); half = m // 2; m3 = V(side, 1, 1)
    if kind == 'fin': us = [0.075, 0.13, 0.19, 0.255, 0.325, 0.40, 0.475, 0.55, 0.625, 0.70, 0.775, 0.845, 0.905, 0.955, 0.988]
    else: us = [0.09, 0.18, 0.28, 0.38, 0.49, 0.60, 0.71, 0.81, 0.90, 0.965]
    prev = loop; P0 = np.array([S_.P[i] for i in loop])
    for q, u in enumerate(us):
        if kind == 'fin':
            c = np.interp(u, [0, .10, .22, .40, .60, .78, .90, .97, 1], [1.06, 0.98, 1.04, 1.02, 0.86, 0.66, 0.46, 0.27, 0.10]); knob = 0.052 * (1 if q % 2 else -0.4) * step(u, 0.12, 0.25)
            o = fin_mid(u); le, te = o + fc * (c * 0.46 + knob), o - fc * c * 0.54; X = blade(0, half, le, te, FIN_UP, 0.17 * c + 0.05 * (1 - u))
        else:
            x = 0.16 + 2.25 * u; sl = np.interp(x, [0.16, 0.6, 1.1, 1.6, 2.05, 2.41], [-5.88, -6.02, -6.26, -6.60, -7.00, -7.48]); stt = np.interp(x, [0.16, 0.45, 0.9, 1.4, 1.9, 2.2, 2.41], [-6.72, -7.02, -7.14, -7.22, -7.36, -7.50, -7.60])
            z = 0.20 - 0.03 * u + 0.09 * u ** 2; X = blade(0, half, V(x, sl, z), V(x, stt, z), V(0, 0, 1), 0.105 * (sl - stt) + 0.02 * (1 - u))
        X = X * m3; blend = step(u, 0.0, 0.33 if kind == 'fin' else 0.26)
        if blend < 1: X = X * blend + (P0 - P0.mean(0) + X.mean(0)) * (1 - blend)
        row = S_.add(X, kind + ('L' if side > 0 else 'R'), u)
        S_.strip(prev, row, q, q + 1); prev = row
    tip = X.mean(0) + (X.mean(0) - np.array([S_.P[i] for i in range(prev[0] - m, prev[0])]).mean(0)) * 0.5
    S_.cap(prev, tip, kind + ('L' if side > 0 else 'R'), 1.0, len(us), len(us) + 1)

body, P, tag, t = S_.mesh()

# ---- eyes: a small ball behind the corner of the mouth
eyes = []
for side in (1, -1):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=10, ring_count=7, radius=0.085, location=(side * 1.33, -3.02, -0.36)); e = bpy.context.object; bpy.ops.object.transform_apply(location=True, rotation=True, scale=True); e.name = 'eye' + str(side); e.data.shade_smooth(); eyes.append(e)

# ---- bones
SP = [1.0, -0.3, -1.55, -2.70, -3.70, -4.55, -5.30, -5.95]; zc = lambda s: float((top(s) + bot(s)) / 2); Y = lambda p: V(p[0], -p[1], p[2]); mid = lambda s: Y((0, s, zc(s)))
bones = [('root', None, (0, 0, 0), (0, -1, 0), (0, 0, 1)), ('chest', 'root', mid(1.0), mid(2.9), (0, 0, 1)), ('head', 'chest', mid(2.9), mid(6.3), (0, 0, 1))]
for i in range(7): bones.append((f'spine.{i + 1:02}', 'root' if i == 0 else f'spine.{i:02}', mid(SP[i]), mid(SP[i + 1]), (0, 0, 1)))
bones.append(('fluke', 'spine.07', mid(SP[7]), Y((0, -6.9, 0.17)), (0, 0, 1)))
FU = [0.02, 0.27, 0.52, 0.77, 1.0]
for side, e in ((1, '.L'), (-1, '.R')):
    m = V(side, 1, 1)
    for i in range(4): bones.append((f'fin.{i + 1:02}{e}', 'chest' if i == 0 else f'fin.{i:02}{e}', Y(fin_mid(FU[i]) * m), Y(fin_mid(FU[i + 1]) * m), Y(fc)))
    bones.append((f'fluke.01{e}', 'fluke', Y(V(0.20, -6.35, 0.20) * m), Y(V(1.20, -6.75, 0.20) * m), (0, 0, 1))); bones.append((f'fluke.02{e}', f'fluke.01{e}', Y(V(1.20, -6.75, 0.20) * m), Y(V(2.36, -7.5, 0.26) * m), (0, 0, 1)))
rg = kit.rig(bones); names = [b[0] for b in bones]; ix = names.index; W = np.zeros((len(P), len(names)))
chain = ['head', 'chest'] + [f'spine.{i + 1:02}' for i in range(7)] + ['fluke']; joints = [6.3, 2.9, 1.0] + SP[1:] + [-6.9]
Wb = bspline(np.interp(-P[:, 1], -np.array(joints), np.arange(len(joints), dtype=float)), len(chain)); isb = tag == 'body'
for k, n in enumerate(chain): W[isb, ix(n)] = Wb[isb, k]
for side, e in ((1, 'L'), (-1, 'R')):
    q = tag == 'fin' + e; w = bspline(np.interp(t[q], FU, np.arange(5.0)), 4); r = step(t[q], 0.02, 0.22)[:, None]
    for k in range(4): W[q, ix(f'fin.{k + 1:02}.{e}')] = (w[:, k:k + 1] * r)[:, 0]
    for k, n in enumerate(chain): W[q, ix(n)] += Wb[q, k] * (1 - r[:, 0])
    q = tag == 'fluke' + e; u = t[q]; r = step(u, 0.0, 0.22); m2 = step(u, 0.30, 0.62); W[q, ix('fluke')] = 1 - r; W[q, ix('fluke.01.' + e)] = r * (1 - m2); W[q, ix('fluke.02.' + e)] = r * m2
kit.set_weights(body, names, W)
for e in eyes: kit.rigid(e, 'head')

# ---- light: dark back, bright belly, pleats, edges and knobs
N_ = kit.arrays(body.data)[1]; up = N_[:, 2]; belly = step(-P[:, 2], -0.1, 1.2) * isb; col = V(0.10, 0.42, 0.95) * (1 - belly[:, None]) + V(0.62, 0.90, 1.0) * belly[:, None]
isf = np.char.startswith(tag, 'fin'); isk = np.char.startswith(tag, 'fluke'); col[isf] = V(0.55, 0.86, 1.0) * (0.55 + 0.45 * step(-up[isf], -0.4, 0.4))[:, None]; col[isk] = V(0.30, 0.66, 1.0); glow = 0.28 + 0.34 * belly
jl = np.zeros(len(P)); 
for i in range(len(st)):
    for j in range(N): jl[G[i][j]] = min(j, N - j)
pl = isb & (jl > 8) & (P[:, 1] > -0.6) & (P[:, 1] < 5.9); glow[pl & (jl % 2 == 0)] = 0.85; glow[pl & (jl % 2 == 1)] = 0.18
glow[isb & (jl == 0)] = 0.62; glow[isf] = 0.45 + 0.35 * t[isf]; glow[isk] = 0.45 + 0.45 * t[isk]
bvh = kit.tree(body); ao = kit.occlusion(P * (1, -1, 1), N_, bvh, 1.6, 24, eps=0.02)
kit.paint(body, np.concatenate([col, ao[:, None]], 1), np.stack([np.full(len(P), 0.35), np.zeros(len(P)), glow, np.zeros(len(P))], 1)); body.data.materials.append(kit.surface('wire'))
for e in eyes: kit.paint(e, (1.0, 0.95, 0.85, 1), (0.1, 0, 1.0, 0)); e.data.materials.append(kit.surface('glow')); kit.uv_from(e)
body = kit.join([body, *eyes]); kit.bind(body, rg); print('whale:', kit.count(body), 'triangles', len(rg.data.bones), 'bones', 'size', np.round(P.max(0) - P.min(0), 2))

# ---- swimming: a slow wave runs from the chest to the flukes, the tail answers with a mighty stroke
LOOP, FPS = 6.0, 30; TAU = 2 * np.pi
SA, AA = [6.4, 4.5, 2.6, 1.0, -0.5, -2.0, -3.5, -5.0, -6.2, -7.4], [0.34, 0.20, 0.06, 0.05, 0.14, 0.36, 0.74, 1.26, 1.72, 2.05]


def wave(s, t, d=0.0):
    ph = TAU * t / LOOP; ph = ph + 0.32 * np.sin(ph + 0.6); return float(pchip(SA[::-1], AA[::-1], np.array([s]))[0]) * np.sin(ph + 0.335 * (s - 1.0) - d)


def slope(s, t, d=0.0): return np.degrees(np.arctan2(wave(s + 0.25, t, d) - wave(s - 0.25, t, d), 0.5))


def swim(r, t, f):
    w = TAU * t / LOOP; roll = 5.0 * np.sin(w - 0.7); yaw = 2.2 * np.sin(w + 0.9); heave = 0.16 * np.sin(w + 2.4)
    G = R(0, yaw, roll); r.place('root', G, V(0.10 * np.sin(w + 0.3), 0, heave))
    r.place('chest', G @ R(slope(2.0, t)), r.at('root') + G @ (V(0, -1.0, zc(1.0)) + V(0, 0, wave(1.0, t)))); r.place('head', G @ R(slope(4.6, t) + 1.5 * np.sin(w - 0.4), 1.6 * np.sin(w + 1.4)))
    r.place('spine.01', G @ R(slope(0.35, t)), r.at('chest'))
    for i in range(1, 7): r.place(f'spine.{i + 1:02}', G @ R(slope((SP[i] + SP[i + 1]) / 2, t), -1.2 * i * np.sin(w + 0.9 - 0.25 * i) * 0.5))
    a = slope(-6.6, t); vel = (wave(-6.6, t + 0.05) - wave(-6.6, t - 0.05)) / 0.1
    r.place('fluke', G @ R(a * 0.92 + 9.0 * vel / 2.0))                                                       # leans into the water it pushes away
    for s, e in ((1, '.L'), (-1, '.R')):
        lag = lambda d: (wave(-6.6, t + 0.05 - d) - wave(-6.6, t - 0.05 - d)) / 0.1 / 2.0
        r.turn('fluke.01' + e, R(0, 0, s * 10.0 * lag(0.10))); r.turn('fluke.02' + e, R(3.0 * lag(0.25), 0, s * 17.0 * lag(0.28)))
        d = 0.0 if s > 0 else 0.55; k = 1.0 if s > 0 else 0.72                                             # the flippers steer, never quite together
        lift = -9 * np.sin(w - 0.5 - d) - 4 * np.sin(2 * w - d); tw = 9 * np.cos(w - 0.4 - d)
        r.turn('fin.01' + e, R(tw * k, -s * (5 + 5 * np.sin(w + 0.4 - d)), s * lift * k))
        for i, g in ((2, 0.75), (3, 0.95), (4, 1.1)): r.turn(f'fin.{i:02}' + e, R(0.35 * tw * k * np.cos(0), -s * 1.5 * np.sin(w - 0.6 * i), s * (-8.5 * g * k * np.sin(w - 0.5 - d - 0.62 * (i - 1)) - 2.0)))


bake(rg, 'swim', int(LOOP * FPS), FPS, swim)
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(WORK, 'whale.blend'), compress=True)
if 'look' in sys.argv:
    for m, c in zip(body.data.materials, ((0.42, 0.55, 0.72, 1), (1, 0.9, 0.7, 1))): m.diffuse_color = c
    rg.animation_data.action = None; [setattr(b, 'matrix_basis', __import__('mathutils').Matrix()) for b in rg.pose.bones]
    look.shots('whale-shape', [(None, (0, 0.5, -0.2), a, e, 30, 15.5) for a, e in ((90, 0), (35, 8), (0, 0), (90, -55), (0, 89), (140, 20))], 3, 360, 220, color='MATERIAL')
