"""Builds cast/cat.blend: sculpt -> clean mesh -> bones -> skin -> paint. Then cat_anim.py adds the actions.
b.sh build_cat.py [look]"""
import sys, os, time
WORK = os.environ['NEON_WORK'] + '/cast'; HERE = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [HERE, os.path.join(HERE, 'lib')]
import bpy, numpy as np
import kit, look, cat_shape as S, cat_parts as CP, cat_rig
from kit import step
from sdf import pchip

BODY_TRIS = 9500
LONGEST = 0.0165           # metres: fur length 1.0
rng = np.random.default_rng(11)
t0 = time.time()
bpy.ops.wm.read_factory_settings(use_empty=True)

# ---- skin mesh ---------------------------------------------------------------------------------------------------
P, Q = S.build(0.001)
P, Q, _ = CP.open_eyes(P, Q)
used = np.unique(Q); remap = np.full(len(P), -1); remap[used] = np.arange(len(used)); P, Q = P[used], remap[Q]
Q = Q[:, ::-1]
E = kit.neighbours(len(P), np.concatenate([Q[:, [0, 1, 2]], Q[:, [0, 2, 3]]]))
skin = kit.make('skinmesh', P, Q)
Pf = P * (1, -1, 1)                                             # x, s, z
hd = (Pf - S.H0) / S.HS * 1000                                  # head millimetres
face = step(hd[:, 1], -6, 14) * step(Pf[:, 1], 0.15, 0.17)
eyed = np.minimum(np.linalg.norm(Pf - S.H0 - S.EYE_C, axis=1), np.linalg.norm(Pf - S.H0 - S.EYE_C * (-1, 1, 1), axis=1))
# wished edge length in millimetres per place; the decimator then collapses the shortest edges for their place first
want = np.full(len(P), 9.2)
lim = lambda mm, w: np.minimum(want, 9.2 + (mm - 9.2) * w)
want = lim(5.2, step(-Pf[:, 2], -0.135, -0.105)); want = lim(6.4, step(-Pf[:, 1], 0.180, 0.200))
want = lim(6.0, step(Pf[:, 2], 0.215, 0.232) * step(Pf[:, 1], 0.015, 0.035)); want = lim(3.3, step(-Pf[:, 2], -0.040, -0.024)); want = lim(5.4, step(Pf[:, 1], 0.140, 0.172)); want = lim(3.0, face)
want = lim(1.55, step(-eyed, -0.0185, -0.0142)); want = lim(1.7, step(-np.linalg.norm((hd - (0, 42.5, -2.5)) / (8, 6, 7), axis=1), -1.35, -0.9))
want = lim(2.3, step(-np.linalg.norm((hd - (0, 36, -13)) / (16, 13, 9), axis=1), -1.3, -0.8))
dt, da = S.ARM(Pf); want = lim(4.4, step(-np.abs(da), -0.006, -0.002) * step(Pf[:, 2], 0.100, 0.112) * step(-Pf[:, 2], -0.185, -0.165) * step(Pf[:, 1], 0.01, 0.03))
keep = np.clip(1.5 / want, 0, 1)
high = skin.copy(); high.data = skin.data.copy(); high.name = 'high'
kit.decimate(skin, BODY_TRIS, keep, 60.0)
kit.beautify(skin, high); kit.mend(skin, high)
me = skin.data
print('decimated', kit.count(skin), 'triangles', round(time.time() - t0, 1), 's')

# rims of the eyes: turn the open edge inwards onto the eyeball
import bmesh
bm = bmesh.new(); bm.from_mesh(me)
rim = [e for e in bm.edges if e.is_boundary]
r = bmesh.ops.extrude_edge_only(bm, edges=rim)
for v in (v for v in r['geom'] if isinstance(v, bmesh.types.BMVert)):
    s = 1 if v.co.x > 0 else -1; c = np.array(S.H0 + S.EYE_C) * (s, -1, 1); d = np.array(v.co) - c
    v.co = c + d / np.linalg.norm(d) * S.EYE_R * 0.97
bmesh.ops.triangulate(bm, faces=bm.faces)
bm.to_mesh(me); bm.free(); me.update()
P, N, T = kit.arrays(me); Pf = P * (1, -1, 1); hd = (Pf - S.H0) / S.HS * 1000
print('rim edges', len(rim), 'verts', len(P))

# ---- bones and skin ----------------------------------------------------------------------------------------------
B = cat_rig.bones(); names = [b[0] for b in B]; rg = kit.rig(B)
deform = [n for n in names if n not in ('root', 'belly', 'jaw') and not n.startswith(('eye', 'lid', 'ear', 'haunch'))]
W0 = kit.heat(skin, rg, deform)
W = np.zeros((len(P), len(names)))
for i, n in enumerate(deform): W[:, names.index(n)] = W0[:, i]
W /= np.maximum(W.sum(1, keepdims=True), 1e-9)
ix = names.index
E = kit.neighbours(len(P), T)
bs = lambda u: np.where(np.abs(u) < 0.5, 0.75 - u ** 2, np.where(np.abs(u) < 1.5, 0.5 * (1.5 - np.abs(u)) ** 2, 0))


def rope(joints, order):
    """Spline weights of the bones between the joints, over the nearest place on their middle line."""
    J_ = np.array(joints, float); n = len(J_) - 1
    best = np.full(len(P), 9.0); pos = np.zeros(len(P))
    for i in range(n):
        a, b_ = J_[i], J_[i + 1]; k = ((Pf - a) @ (b_ - a)) / ((b_ - a) @ (b_ - a)); kc = np.clip(k, 0 if i else -2, 1 if i < n - 1 else 2)
        dd = np.linalg.norm(Pf - (a + kc[:, None] * (b_ - a)), axis=1); m = dd < best; best[m] = dd[m]; pos[m] = (i + kc)[m]
    return best, pos


# trunk and neck: smooth from the hips to the head
SP = ['hips', 'spine.01', 'spine.02', 'spine.03', 'chest', 'neck.01', 'neck', 'head']
sj = [(0, -0.155, 0.2150), (0, -0.112, 0.2270), (0, -0.066, 0.2265), (0, -0.020, 0.2235), (0, 0.026, 0.2215), (0, 0.086, 0.2180), (0, 0.126, 0.2380), (0, 0.160, 0.2680), (0, 0.205, 0.2700)]
# below the spine the cross sections stay upright, so the place along it comes from s alone; the neck uses its own direction
_, pn = rope(sj, None)
ps = np.interp(Pf[:, 1], [j[1] for j in sj], np.arange(9.0)) + np.where(Pf[:, 1] < -0.155, (Pf[:, 1] + 0.155) / 0.043, 0)
nk = step(Pf[:, 1] + 0.9 * (Pf[:, 2] - 0.218), 0.060, 0.125)
pos = ps * (1 - nk) + pn * nk
TR = np.stack([bs(pos - i - 0.5) for i in range(len(SP))], 1)
TR[:, 0] += np.stack([bs(pos + i + 0.5) for i in range(0, 5)], 1).sum(1) + (pos < -4); TR /= np.maximum(TR.sum(1, keepdims=True), 1e-9)

# limbs: where they are one with the body their share is a soft anatomical patch, below that the bone heat decides
WL = np.zeros_like(W)
FORE, HIND = ['scapula', 'upperarm', 'forearm', 'hand', 'toes_f'], ['thigh', 'shin', 'foot', 'toes_h']
heat_w = W.copy(); share = np.zeros(len(P))
for e, s in (('.L', 1), ('.R', -1)):
    X = Pf[:, 0] * s
    def along(a, b):
        A, D = np.array(S.J[a]), np.array(S.J[b]); u = (D - A)[1:]; ln = np.linalg.norm(u); u = u / ln; v = Pf[:, 1:] - A[1:]
        return v @ u, np.abs(v @ np.array([-u[1], u[0]])), ln
    # hind leg
    al, pe, ln = along('hip', 'knee')
    free = np.maximum(step(-Pf[:, 2], -0.152, -0.122) * step(X, 0.006, 0.018), step(-Pf[:, 2], -0.116, -0.104) * (X > 0)) * step(-Pf[:, 1], 0.02, 0.05)
    lam = np.maximum(step(al, -0.030, 0.052) * step(-pe, -0.064, -0.018) * step(X, 0.004, 0.030), free)
    H_ = np.stack([heat_w[:, ix(n + e)] for n in HIND], 1); H_[:, 0] += 0.02; H_ /= H_.sum(1, keepdims=True)
    k = step(-Pf[:, 2], -0.170, -0.140); H_[:, 0] = H_[:, 0] * k + (1 - k); H_[:, 1:] *= k[:, None]
    for i, n in enumerate(HIND): WL[:, ix(n + e)] = lam * H_[:, i]
    share = share + lam
    # front leg
    al, pe, ln = along('shoulder', 'elbow')
    dt, da = S.ARM(Pf); own = step(dt - da, -0.0034, 0.0040) * (X > 0.004)                        # on the arm or on the breast behind it
    free = np.maximum(own, step(-Pf[:, 2], -0.114, -0.104) * (X > 0)) * step(Pf[:, 1], 0.0, 0.03)
    patch = step(al, -0.026, 0.050) * step(-pe, -0.036, -0.012) * step(X, 0.012, 0.031)
    up = step(Pf[:, 2], 0.146, 0.182); lam = patch * up + free * (1 - up)
    ring = step(Pf[:, 2], 0.128, 0.142) * step(-Pf[:, 2], -0.205, -0.180) * step(Pf[:, 1], -0.01, 0.01) * step(-Pf[:, 1], -0.13, -0.11) * (X > 0.002)
    for _ in range(22): lam = lam + ring * (kit.smooth(lam, E, 1, 0.5) - lam)                # the fold of the armpit is soft skin
    H_ = np.stack([heat_w[:, ix(n + e)] for n in FORE[1:]], 1); H_[:, 0] += 0.02; H_ /= H_.sum(1, keepdims=True)
    k = step(-Pf[:, 2], -0.160, -0.134); H_[:, 0] = H_[:, 0] * k + (1 - k); H_[:, 1:] *= k[:, None]
    for i, n in enumerate(FORE[1:]): WL[:, ix(n + e)] = lam * H_[:, i]
    A, D = np.array((0.02, 0.060, 0.2430)), np.array(S.J['shoulder']); q = np.clip(((Pf[:, 1:] - A[1:]) @ (D - A)[1:]) / ((D - A)[1:] @ (D - A)[1:]), 0, 1)
    dd = np.linalg.norm(Pf[:, 1:] - (A[1:] + q[:, None] * (D - A)[1:]), axis=1)
    sc = 0.62 * step(-dd, -0.052, -0.012) * step(X, 0.004, 0.026) * (1 - lam); WL[:, ix('scapula' + e)] = sc
    share = share + lam + sc
share = np.clip(share, 0, 1)
W = WL
for i, n in enumerate(SP): W[:, ix(n)] += TR[:, i] * (1 - share)
W /= np.maximum(W.sum(1, keepdims=True), 1e-9)
W = kit.smooth(W, E, 2, 0.5, mask=(Pf[:, 2] > 0.105) & (Pf[:, 1] < 0.17))
# the head is one piece from the jaw angle on
neck_dir = np.array([0, 0.8, 0.6]); along_ = (Pf - np.array([0, 0.1600, 0.2680])) @ neck_dir
hw = step(along_ - 0.25 * (Pf[:, 2] - 0.268), -0.012, 0.012) * step(Pf[:, 1], 0.14, 0.155)
W = W * (1 - hw[:, None]); W[:, ix('head')] += hw
W = kit.smooth(W, E, 4, 0.5, mask=(np.abs(hw - 0.5) < 0.499) & (Pf[:, 1] > 0.12))
# jaw
line = pchip([-5, 8, 21.5, 35, 41.5], [-13.0, -13.0, -15.8, -17.2, -14.9], hd[:, 1])
jw = step(line - hd[:, 2], 0.0, 3.0) * step(hd[:, 1], 2, 20) * (np.abs(hd[:, 0]) < 20) * step(Pf[:, 1], 0.15, 0.17)
W[:, ix('jaw')] = jw; W[:, ix('head')] *= 1 - jw
# breathing: part of what follows the middle of the back
bl = 0.8 * step(0.236 - Pf[:, 2], 0.0, 0.03)
for n, k in (('spine.02', 1.0), ('spine.03', 0.55), ('spine.01', 0.45)):
    w = W[:, ix(n)] * bl * k; W[:, ix('belly')] += w; W[:, ix(n)] -= w
# both sides exactly alike: the left side is the master
def mirror_weights(W, names, Pf, Nf):
    from mathutils.kdtree import KDTree
    L_ = np.nonzero(Pf[:, 0] >= -0.0005)[0]; other = [names.index(n[:-1] + ('R' if n[-1] == 'L' else 'L')) if n.endswith(('.L', '.R')) else i for i, n in enumerate(names)]
    for i, n in enumerate(names):
        if n.endswith('.R'): W[Pf[:, 0] > 0.010, i] = 0
    W = W / np.maximum(W.sum(1, keepdims=True), 1e-9)
    kd = KDTree(len(L_))
    for k in L_: kd.insert(Pf[k], int(k))
    kd.balance(); out = W.copy()
    for k in np.nonzero(Pf[:, 0] < -0.0005)[0]:
        near = kd.find_n((-Pf[k, 0], Pf[k, 1], Pf[k, 2]), 12); n_ = Nf[k] * (-1, 1, 1); q = np.array([1 / (d + 0.0004) ** 2 * max(0.01, float(Nf[j] @ n_)) ** 4 for _, j, d in near]); q /= q.sum()
        out[k] = sum(a * W[j][other] for a, (_, j, _) in zip(q, near))
    mid = np.abs(Pf[:, 0]) < 0.006; sym = (out + out[:, other]) / 2; out[mid] = sym[mid]
    return out
W = mirror_weights(W, names, Pf, N * (1, -1, 1))
# the tail bends like a rope: spline weights along its middle line
tp = np.array([(0, a, b) for a, b in S.TAIL]); tp[0] = (0, -0.180, 0.2270)
best = np.full(len(P), 9.0); tpos = np.zeros(len(P))
for i in range(8):
    a, b_ = tp[i], tp[i + 1]; k = ((Pf - a) @ (b_ - a)) / ((b_ - a) @ (b_ - a)); kc = np.clip(k, 0 if i else -2, 1 if i < 7 else 2)
    dd = np.linalg.norm(Pf - (a + kc[:, None] * (b_ - a)), axis=1); m = dd < best; best[m] = dd[m]; tpos[m] = (i + kc)[m]
is_tail = step(-Pf[:, 1], 0.186, 0.206) * (best < 0.022)
TW = np.stack([bs(tpos - i - 0.5) for i in range(-2, 10)], 1); TW[:, 2] += 0.0; tw = TW[:, 2:10].copy(); tw[:, 7] += TW[:, 10:].sum(1); hipw = TW[:, :2].sum(1)
W *= (1 - is_tail)[:, None]; W[:, ix('hips')] += is_tail * hipw
for i in range(8): W[:, ix(f'tail.{i + 1:02}')] += is_tail * tw[:, i]
for e in ('.L', '.R'):                                          # muscle that keeps its volume when the leg folds
    w = W[:, ix('thigh' + e)] * 0.72; W[:, ix('haunch' + e)] += w; W[:, ix('thigh' + e)] -= w
W = np.clip(W, 0, None); W /= W.sum(1, keepdims=True)
# ---- paint -------------------------------------------------------------------------------------------------------
dist = lambda a, b: np.linalg.norm(Pf - (np.clip(((Pf - a) @ (b - a)) / ((b - a) @ (b - a)), 0, 1)[:, None] * (b - a) + a), axis=1)
wb = {n: W[:, ix(n)] for n in names}
wb['thigh.L'] = wb['thigh.L'] + wb['haunch.L']; wb['thigh.R'] = wb['thigh.R'] + wb['haunch.R']; wb['haunch.L'] = wb['haunch.R'] = 0 * wb['head']
limb = lambda n: wb[n + '.L'] + wb[n + '.R']
tailw = sum(wb[f'tail.{i:02}'] for i in range(1, 9))
L = np.full(len(P), 0.50)
L += 0.14 * step(0.185 - Pf[:, 2], 0, 0.05) * step(Pf[:, 2], 0.10, 0.14)                 # belly, breast
L = np.where(tailw > 0, L * (1 - tailw) + tailw * 0.86, L)
for n, v in (('scapula', 0.50), ('upperarm', 0.46), ('forearm', 0.30), ('hand', 0.17), ('toes_f', 0.10), ('thigh', 0.60), ('shin', 0.40), ('foot', 0.20), ('toes_h', 0.10)):
    w = limb(n); L = L * (1 - w) + w * v
nw = wb['neck.01'] + wb['neck']; L = L * (1 - nw) + nw * (0.55 + 0.25 * step(0.235 - Pf[:, 2], 0, 0.03))
fw = wb['head'] + wb['jaw']
Lh = 0.12 + 0.32 * step(-hd[:, 1], -24, 2) + 0.42 * step(np.abs(hd[:, 0]), 15, 26) * step(-hd[:, 2], -4, 10) * step(-hd[:, 1], -18, 0)
Lh *= 1 - 0.75 * step(-eyed.min() * 0 - np.minimum(np.linalg.norm(Pf - S.H0 - S.EYE_C, axis=1), np.linalg.norm(Pf - S.H0 - S.EYE_C * (-1, 1, 1), axis=1)), -0.020, -0.0135)
L = L * (1 - fw) + fw * Lh
eyed = np.minimum(np.linalg.norm(Pf - S.H0 - S.EYE_C, axis=1), np.linalg.norm(Pf - S.H0 - S.EYE_C * (-1, 1, 1), axis=1))
L = np.where(eyed < S.EYE_R + 0.0016, np.minimum(L, 0.03), L)
nose = step(-np.linalg.norm((hd - (0, 43.4, -2.2)) / (6.6, 4.6, 4.8), axis=1), -1.12, -0.94)
pads = step(-Pf[:, 2], -0.0040, -0.0020) * step(-N[:, 2], 0.2, 0.7)
L = L * (1 - np.maximum(nose, pads))
L = kit.smooth(L, E, 2, 0.4); L[(nose > 0.5) | (pads > 0.5)] = 0

# hair lies along: back over the trunk, down the limbs, away from the nose, along the tail
flow = np.zeros((len(P), 3))
d = lambda n: (lambda b: (b[3] - b[2]) * (1, -1, 1) / np.linalg.norm(b[3] - b[2]))(B[ix(n)])
for n in names:
    if n in ('root',) or n.startswith(('eye', 'lid', 'ear')): continue
    if n in ('hips', 'spine.01', 'spine.02', 'spine.03', 'chest', 'belly'): v = np.array([0, -1, -0.22])
    elif n.startswith('neck'): v = np.array([0, -0.75, -0.65])
    elif n in ('head', 'jaw'): v = (Pf - (S.H0 + np.array([0, 0.046, -0.002]))); v = v / np.linalg.norm(v, axis=1, keepdims=True)
    elif n.startswith('scapula'): v = np.array([0, -0.75, -0.65])
    elif n.startswith('upperarm'): v = np.array([0, -0.62, -0.78])
    elif n.startswith('thigh'): v = np.array([0, -0.72, -0.70])
    else: v = d(n)
    flow += wb[n][:, None] * v
flow = kit.smooth(flow, E, 6, 0.5)
Nf = N * (1, -1, 1)
flow -= Nf * (flow * Nf).sum(1, keepdims=True); flow /= np.linalg.norm(flow, axis=1, keepdims=True) + 1e-9
lay = 0.74 - 0.22 * tailw - 0.06 * limb('thigh') + 0.08 * fw
comb = flow * lay[:, None] * (1, -1, 1)

noise = kit.smooth(rng.normal(0, 1, len(P)), E, 6, 0.6); noise /= noise.std()
base = np.array([0.098, 0.088, 0.112])
C = np.tile(base, (len(P), 1)) * (1 + 0.10 * noise[:, None])
warm = step(0.17 - Pf[:, 2], 0, 0.06) * (1 - tailw)                                     # black cats turn brownish below
C = C * (1 - 0.35 * warm[:, None]) + np.array([0.125, 0.092, 0.092]) * 0.35 * warm[:, None]
locket = step(-np.linalg.norm((Pf - (0.004, 0.131, 0.196)) / (0.011, 0.02, 0.017), axis=1) + 0.22 * noise, -1.0, -0.55)     # a few white hairs on the breast
C = C * (1 - locket[:, None]) + np.array([0.62, 0.58, 0.64]) * locket[:, None]
muz = fw * step(-np.linalg.norm((hd - (0, 36, -13)) / (15, 12, 9), axis=1), -1.1, -0.6)
C = C * (1 - 0.3 * muz[:, None]) + np.array([0.20, 0.17, 0.20]) * 0.3 * muz[:, None]
C = C * (1 - nose[:, None]) + np.array([0.235, 0.130, 0.160]) * nose[:, None]
C = C * (1 - pads[:, None]) + np.array([0.105, 0.075, 0.085]) * pads[:, None]
rimv = eyed < S.EYE_R * 0.995 + 0.0004
C[rimv] = (0.030, 0.024, 0.034)
mouth = fw * step(-np.abs(hd[:, 2] - line), -1.6, -0.5) * step(hd[:, 1], 18, 26) * (Nf[:, 1] > -0.3); C *= 1 - 0.55 * mouth[:, None]
nostril = step(-np.minimum(np.linalg.norm(hd - (3.4, 44.6, -3.0), axis=1), np.linalg.norm(hd - (-3.4, 44.6, -3.0), axis=1)), -1.9, -0.9); C *= 1 - 0.75 * nostril[:, None]
rough = 0.52 - 0.20 * nose + 0.10 * pads

mats = [kit.surface(n) for n in ('fur', 'skin', 'eye')]
for m in mats: me.materials.append(m)
fm = np.zeros(len(me.polygons), np.int32); tv = T
fm[(nose[tv].mean(1) > 0.5) | (pads[tv].min(1) > 0.5) | (rimv[tv].sum(1) >= 1)] = 1
me.polygons.foreach_set('material_index', fm)
kit.uv_from(skin)

# ---- the other parts ---------------------------------------------------------------------------------------------
parts = [skin]
M = kit.set_weights(skin, names, W)
info = {skin.name: dict(C=C, L=L, comb=comb, rough=rough)}


def part(name, PP, FF, side, mat, bone, uv=None):
    o = kit.make(name, np.array(PP) * (side, -1, 1), [f if side < 0 else f[::-1] for f in np.asarray(FF).tolist()] if not isinstance(FF, list) else [tuple(f) if side < 0 else tuple(f)[::-1] for f in FF])
    for m in (mat if isinstance(mat, list) else [mat]): o.data.materials.append(kit.surface(m))
    if bone: kit.rigid(o, bone)
    kit.uv_from(o, uv)
    parts.append(o); return o


for side, e in ((1, '.L'), (-1, '.R')):
    # ear: short hair behind, bare skin inside with tufts on the inner edge
    EP, EF, ins, vv, uu = CP.ear()
    if side < 0:                                                                   # an old fight: a nick in the right ear
        k = np.exp(-((vv - 0.60) / 0.055) ** 2) * np.clip((uu - 0.35) / 0.65, 0, 1)
        E_ = S.EAR; a = E_['up'] / np.linalg.norm(E_['up']); o_ = E_['open'] - a * (E_['open'] @ a); l = np.cross(o_, a); l = l * np.sign(l[0]) / np.linalg.norm(l)
        EP = EP - l * (k * 0.0062)[:, None]
    o = part('ear' + e, EP, EF.tolist(), side, ['fur', 'skin'], None)
    g, h_ = o.vertex_groups.new(name='ear' + e), o.vertex_groups.new(name='head')
    for i, v in enumerate(vv):
        w = float(step(v, 0.06, 0.34)); g.add([i], w, 'REPLACE'); h_.add([i], 1 - w, 'REPLACE')
    nn = len(vv); tuft = ins * step(-uu, 0.30, 0.85) * step(-vv, -0.62, -0.25)
    col = np.where(ins[:, None] > 0, np.array([0.235, 0.120, 0.165]) * (0.45 + 0.75 * step(vv, 0.05, 0.6))[:, None], np.array([0.092, 0.082, 0.105]))
    col = np.where((np.abs(uu) > 0.97)[:, None] | (vv > 0.97)[:, None], np.array([0.10, 0.08, 0.10]), col)
    a = S.EAR['up'] / np.linalg.norm(S.EAR['up'])
    cb = np.tile(a * (side, -1, 1) * 0.66, (nn, 1))
    info[o.name] = dict(C=col, L=np.where(ins > 0, 0.42 * tuft, 0.15 + 0.16 * step(-vv, -0.35, 0)), comb=cb, rough=np.where(ins > 0, 0.55, 0.6))
    ef = np.array([list(p.vertices) for p in o.data.polygons]); inner = ins[ef].min(1) > 0
    o.data.polygons.foreach_set('material_index', (inner & (tuft[ef].max(1) < 0.2)).astype(np.int32))
    # eye and lid
    XP, XF, XU = CP.eyeball(); o = part('eye' + e, XP, XF, side, 'eye', 'eye' + e, XU if side > 0 else XU * (-1, 1) + (1, 0))
    info[o.name] = dict(C=np.tile([0.62, 0.80, 0.12], (len(XP), 1)), L=np.zeros(len(XP)), comb=np.zeros((len(XP), 3)), rough=np.full(len(XP), 0.05), glow=0.35)
    LP, LF = CP.lid(); o = part('lid' + e, LP, LF, side, 'skin', 'lid' + e)
    edge = np.arange(len(LP)) < 26
    info[o.name] = dict(C=np.where(edge[:, None], np.array([0.030, 0.024, 0.034]), np.array([0.085, 0.075, 0.095])), L=np.zeros(len(LP)), comb=np.zeros((len(LP), 3)), rough=np.where(edge, 0.25, 0.6))
    for i, (HP, HF) in enumerate(CP.whiskers(5 if side > 0 else 8)):
        o = part(f'hair{i}' + e, HP, HF, side, 'skin', 'head')
        info[o.name] = dict(C=np.tile([0.74, 0.72, 0.80], (len(HP), 1)) * (1 if i % 5 else 0.45), L=np.zeros(len(HP)), comb=np.zeros((len(HP), 3)), rough=np.full(len(HP), 0.35))

# occlusion with everything in place
bvh = kit.tree(high)
for o in parts:
    d_ = info[o.name]; PP, NN, _ = kit.arrays(o.data)
    if o.name.startswith('hair'): ao = np.ones(len(PP))
    elif o.name.startswith('eye'):
        ao = np.ones(len(PP))
    elif o.name.startswith('ear'):
        ao = np.where(np.concatenate([np.zeros(len(PP) // 2), np.ones(len(PP) // 2)]) > 0, 0.30 + 0.70 * step(np.tile(np.repeat(np.linspace(0, 1, 9), 11), 2), 0.0, 0.55), 1.0)
    else:
        ao = kit.occlusion(PP, NN, bvh, 0.07, 40, eps=0.0022)
        if o is skin: ao = kit.smooth(ao, E, 1, 0.5)
    n = len(PP); L_ = d_['L']
    mat = np.stack([d_['rough'], np.zeros(n), np.full(n, d_.get('glow', 0.0)), L_], 1)
    kit.paint(o, np.concatenate([np.clip(d_['C'], 0, 1), np.clip(ao, 0, 1)[:, None]], 1), mat, np.concatenate([d_['comb'], np.ones((n, 1))], 1))
bpy.data.objects.remove(high)
body = kit.join(parts); kit.bind(body, rg)
body['fur_length'] = LONGEST; body.data['fur_length'] = LONGEST
print('cat:', kit.count(body), 'triangles', len(body.data.vertices), 'vertices', len(rg.data.bones), 'bones', [(m.name, sum(1 for p in body.data.polygons if p.material_index == i)) for i, m in enumerate(body.data.materials)], round(time.time() - t0, 1), 's')
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(WORK, 'cat_model.blend'), compress=True)

if 'clay' in sys.argv:
    fc = (0, -0.200, 0.283)
    for m, c in zip(body.data.materials, ((0.5, 0.5, 0.52, 1), (0.75, 0.45, 0.42, 1), (0.5, 0.8, 0.2, 1))): m.diffuse_color = c
    look.shots('cat-mesh-face', [(None, fc, a, e, 1, 0.125) for a, e in ((0, 0), (35, 5), (80, 0))], 3, 620, 620, color='MATERIAL')
if 'wire' in sys.argv:
    look.wire(body, 'cat-wire', [(None, (0, 0.05, 0.16), 90, 0, 2, 0.60), (None, (0, 0.05, 0.16), 35, 15, 2, 0.60), (None, (0, -0.2, 0.283), 20, 5, 1, 0.13)], 3)
if 'look' in sys.argv:
    import fur, beauty
    for k in ('fur', 'skin', 'eye'): beauty.shader(k)
    fur.grow(body, LONGEST, 150000)
    beauty.studio((0, 0, 0.15), 0.34, key=1.8)
    if 'wide' in sys.argv:
        beauty.render('cat-fur-34', (0, 0.0, 0.165), 35, 8, 1.45, 1000, 760, 40)
        beauty.render('cat-fur-side', (0, 0.06, 0.16), 88, 4, 1.9, 1000, 620, 32)
    beauty.sheet('cat-face', [((0, -0.205, 0.283), az, el, 0.50, None) for az, el in ((0, 0), (32, 6), (88, 0))])
print('done', round(time.time() - t0, 1), 's')
