"""Jellyfish made of light: bell 1.6 m wide, 8 long tentacles, 4 frilled arms; the threads are simulated in the stream.   b.sh build_jelly.py"""
import sys, os
WORK = os.environ['NEON_WORK'] + '/cast'; HERE = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [HERE, os.path.join(HERE, 'lib')]
import bpy, numpy as np, kit
from pose import R, bake, ease
from hull import Skin, bspline
from sdf import spline, pchip
V = lambda *p: np.array(p, float); step = kit.step
bpy.ops.wm.read_factory_settings(use_empty=True)
M = 48; ph = 2 * np.pi * np.arange(M) / M
OUT = [(.055, .782), (.15, .768), (.25, .742), (.35, .702), (.445, .648), (.53, .582), (.605, .505), (.668, .418), (.718, .325), (.753, .230), (.776, .136), (.788, .048), (.786, -.030), (.770, -.094)]
IN = [(.735, -.062), (.690, .010), (.630, .100), (.555, .190), (.465, .270), (.360, .335), (.245, .378), (.130, .398)]
S_ = Skin(); rows = []
for q, (r, z) in enumerate(OUT + IN):
    outer = q < len(OUT); a = q / (len(OUT) - 1) if outer else 1 - (q - len(OUT) + 1) / (len(IN) + 1)
    fl = step(a, 0.45, 1.0); lap = step(a, 0.80, 1.0); rr = r * (1 + 0.016 * np.cos(16 * ph) * fl) - 0.012 * (1 - np.abs(np.sin(8 * ph))) * lap; zz = z - 0.062 * np.abs(np.sin(8 * ph)) ** 0.7 * lap + 0.018 * lap
    rows.append(S_.add(np.stack([rr * np.sin(ph), rr * np.cos(ph), zz], 1), 'bell' if outer else 'under', a))
for q in range(len(rows) - 1): S_.strip(rows[q], rows[q + 1], q, q + 1)
S_.cap(rows[0], (0, 0, .785), 'bell', 0, 0, -1); S_.cap(rows[-1], (0, 0, .372), 'under', 0, len(rows) - 1, len(rows))


def thread(path, sect, name, ts):
    """Tube along a path that hangs down; sect(u) = points of the cross section (x, y)."""
    prev = None
    for q, u in enumerate(ts):
        X = sect(u); c = path(u); row = S_.add(np.stack([c[0] + X[:, 0], c[1] + X[:, 1], np.full(len(X), c[2])], 1), name, u)
        if prev is None: S_.cap(row, c + V(0, 0, 0.01), name, 0, 0, -1)
        else: S_.strip(prev, row, q - 1, q)
        prev = row
    S_.cap(prev, path(1.0) - V(0, 0, 0.03), name, 1.0, len(ts) - 1, len(ts))


rng = np.random.default_rng(4); TN, AN = 8, 4; TA = np.radians(22.5 + 45 * np.arange(TN)); TLEN = V(4.4, 3.5, 4.0, 3.3, 4.6, 3.6, 4.2, 3.4); TR = 0.758; TZ = -0.045
AA = np.radians(45 + 90 * np.arange(AN)); ALEN = V(2.3, 1.95, 2.2, 2.05); AR, AZ = 0.105, 0.385
for k in range(TN):
    c = V(TR * np.sin(TA[k]), TR * np.cos(TA[k]), TZ); a5 = 2 * np.pi * np.arange(5) / 5
    thread(lambda u: c - V(0, 0, TLEN[k] * u), lambda u: np.stack([np.sin(a5), np.cos(a5)], 1) * (0.026 * (1 - u) ** 0.7 + 0.0045), f't{k}', np.linspace(0, 1, 31))
for k in range(AN):
    c = V(AR * np.sin(AA[k]), AR * np.cos(AA[k]), AZ); d, n = V(np.sin(AA[k]), np.cos(AA[k])), V(np.cos(AA[k]), -np.sin(AA[k]))
    def ribbon(u):
        w = np.interp(u, [0, .06, .25, .6, .85, 1], [.045, .10, .20, .15, .075, .02]); tw = 1.3 * u + 0.4 * k; e, g = d * np.cos(tw) + n * np.sin(tw), n * np.cos(tw) - d * np.sin(tw)        # twisted band with ruffled edges
        r1, r2 = (0.42 * w * np.sin(2 * np.pi * (6.5 * u + 0.6 * u * u + o)) * step(u, 0.03, 0.15) for o in (0.0, 0.37)); th = 0.016 * (1 - u) + 0.004
        return np.stack([e * w + g * r1, e * w * 0.45 + g * (th + r1 * 0.3), -e * w * 0.45 + g * (th + r2 * 0.3), -e * w + g * r2, -e * w * 0.45 + g * (-th + r2 * 0.3), e * w * 0.45 + g * (-th + r1 * 0.3)])
    thread(lambda u: c - V(0, 0, ALEN[k] * u), ribbon, f'a{k}', np.linspace(0, 1, 37))
body, P, tag, t = S_.mesh()

Y = lambda p: V(p[0], -p[1], p[2]); bones = [('root', None, (0, 0, 0), (0, -0.5, 0), (0, 0, 1)), ('bell', 'root', (0, 0, 0.10), (0, 0, 0.78), (0, -1, 0)), ('rim', 'bell', (0, 0, 0.10), (0, 0, -0.10), (0, -1, 0))]
for k in range(AN):
    c = V(AR * np.sin(AA[k]), AR * np.cos(AA[k]), AZ)
    for i in range(2): bones.append((f'arm.{k + 1}.{i + 1:02}', 'root' if i == 0 else f'arm.{k + 1}.{i:02}', Y(c - V(0, 0, ALEN[k] * i / 2)), Y(c - V(0, 0, ALEN[k] * (i + 1) / 2)), Y(V(np.sin(AA[k]), np.cos(AA[k]), 0))))
for k in range(TN):
    c = V(TR * np.sin(TA[k]), TR * np.cos(TA[k]), TZ)
    for i in range(6): bones.append((f'tentacle.{k + 1}.{i + 1:02}', 'root' if i == 0 else f'tentacle.{k + 1}.{i:02}', Y(c - V(0, 0, TLEN[k] * i / 6)), Y(c - V(0, 0, TLEN[k] * (i + 1) / 6)), Y(V(np.sin(TA[k]), np.cos(TA[k]), 0))))
rg = kit.rig(bones); names = [b[0] for b in bones]; ix = names.index; W = np.zeros((len(P), len(names))); b = (tag == 'bell') | (tag == 'under'); rw = step(t, 0.18, 0.95); W[b, ix('rim')] = rw[b]; W[b, ix('bell')] = 1 - rw[b]
for k in range(TN):
    m = tag == f't{k}'; w = bspline(t[m] * 6, 6)
    for i in range(6): W[m, ix(f'tentacle.{k + 1}.{i + 1:02}')] = w[:, i]
for k in range(AN):
    m = tag == f'a{k}'; w = bspline(t[m] * 2, 2)
    for i in range(2): W[m, ix(f'arm.{k + 1}.{i + 1:02}')] = w[:, i]
kit.set_weights(body, names, W)

n = kit.arrays(body.data)[1]; ang = np.arctan2(P[:, 0], P[:, 1]); rad = np.hypot(P[:, 0], P[:, 1]); col = np.zeros((len(P), 3)); glow = np.full(len(P), .3); q = tag == 'bell'
col[q] = V(0.62, 0.22, 1.0) * (1 - t[q])[:, None] + V(1.0, 0.36, 0.78) * t[q][:, None]; glow[q] = 0.22 + 0.30 * step(np.cos(16 * ang[q]), 0.2, 1.0) * step(t[q], 0.25, 0.6) + 0.45 * step(t[q], 0.86, 1.0)
q = tag == 'under'; clover = step(-np.abs(rad[q] - (0.27 + 0.16 * np.abs(np.cos(2 * ang[q])))), -0.085, -0.03); col[q] = V(0.95, 0.40, 0.90) * (1 - clover)[:, None] + V(1.0, 0.80, 0.55) * clover[:, None]; glow[q] = 0.16 + 0.80 * clover          # four-leaf clover inside the bell
q = np.char.startswith(tag, 't'); col[q] = V(0.95, 0.40, 0.95) * (1 - t[q])[:, None] ** 1.5 + V(0.25, 0.85, 1.0) * (1 - (1 - t[q])[:, None] ** 1.5); glow[q] = 0.45 + 0.5 * t[q]; q = np.char.startswith(tag, 'a'); col[q] = V(1.0, 0.78, 0.86); glow[q] = 0.34 + 0.2 * t[q]
ao = np.where(tag == 'under', 0.75, 1.0); kit.paint(body, np.concatenate([col, ao[:, None]], 1), np.stack([np.full(len(P), .3), np.zeros(len(P)), np.clip(glow, 0, 1), np.zeros(len(P))], 1)); body.data.materials.append(kit.surface('wire')); body.data.shade_smooth()
kit.bind(body, rg); print('jelly:', kit.count(body), 'triangles', len(rg.data.bones), 'bones', np.round(P.max(0) - P.min(0), 2))

# ---- one pulse in four seconds: closes fast, pushes off, opens slowly and glides
T_, FPS = 4.0, 30; NF = int(T_ * FPS); SUB = 6; dt = 1 / FPS / SUB; TAU = 2 * np.pi
pulse = lambda t: (lambda x: ease(x, 0.0, 0.85) * (1 - ease(x, 0.95, 3.35)))(t % T_)
rimk = lambda t: 1 - 0.30 * pulse(t - 0.10) + 0.035 * np.sin(TAU * t / T_ + 2.4)
tt = np.arange(NF * SUB) * dt; p = np.array([pulse(x) for x in tt]); push = np.maximum(np.gradient(p, dt), 0); v = np.zeros(len(tt)); s = 0.0
for _ in range(5):
    for i in range(len(tt)): s += dt * (1.55 * push[i] - 1.05 * s); v[i] = s
vm = v.mean(); zpos = np.cumsum(v - vm) * dt; zpos -= zpos.mean(); print('rises and sinks by', round(np.ptp(zpos), 2), 'm, swims with', round(vm, 2), 'm/s')


def body_at(t):
    w = TAU * t / T_; G = R(3.6 * np.sin(w + 0.6), 0, 4.2 * np.sin(w - 0.9)); return G, V(0.05 * np.sin(w - 0.4), -0.04 * np.cos(w), float(np.interp(t % T_, tt, zpos)))


roots = np.array([Y(V(TR * np.sin(a), TR * np.cos(a), TZ)) for a in TA] + [Y(V(AR * np.sin(a), AR * np.cos(a), AZ)) for a in AA]); SEG = [6] * TN + [2] * AN; LEN = np.concatenate([TLEN, ALEN]); D = 12        # fine chains: 12 links each
link = LEN / D; X = np.stack([roots - V(0, 0, 1) * (l * LEN)[:, None] for l in np.linspace(0, 1, D + 1)], 1); Vv = np.zeros_like(X); off = rng.uniform(0, TAU, (TN + AN, 1)); keep = np.empty((NF, TN + AN, D + 1, 3))


def root_now(t):
    G, h = body_at(t); k = rimk(t); q = roots.copy(); q[:TN, :2] *= k; q[:TN, 2] -= 0.05 * (1 - k); return q @ G.T + h, G


for cyc in range(7):
    for i in range(NF * SUB):
        t0 = (i + 1) * dt; now, G = root_now(t0); w = TAU * t0 / T_; depth = np.arange(D + 1)[None, :] / D; az_ = np.arctan2(roots[:, 0], roots[:, 1])[:, None]
        flow = np.zeros_like(X); flow[..., 2] = -vm - 0.16; g_ = 0.35 + 0.65 * depth; flow[..., 0] = g_ * (0.50 * np.sin(w - 4.6 * depth + 0.35 * off) + 0.22 * np.sin(2 * w - 7.5 * depth + off)); flow[..., 1] = g_ * (0.42 * np.cos(w - 4.1 * depth + 0.5 * off) + 0.20 * np.cos(2 * w - 6.8 * depth + 1.7 * off))
        k = rimk(t0); squeeze = (rimk(t0) - rimk(t0 - 0.05)) / 0.05; near = np.exp(-depth * 5); flow[..., 0] += np.sin(az_) * near * squeeze * 0.35; flow[..., 1] += -np.cos(az_) * near * squeeze * 0.35; flow[..., 2] += -near * np.maximum(-squeeze, 0) * 0.9
        Vv += (flow - Vv) * (1 - np.exp(-dt * 3.4)); old = X.copy(); X = X + Vv * dt; X[:, 0] = now
        for _ in range(3):                                                     # links keep their length, the root pulls the rest
            for j in range(D): e = X[:, j + 1] - X[:, j]; l = np.linalg.norm(e, axis=1, keepdims=True); X[:, j + 1] = X[:, j] + e / l * link[:, None]
        bend = X[:, 2:] - 2 * X[:, 1:-1] + X[:, :-2]; X[:, 1:-1] += 0.004 * bend; Vv = 0.5 * Vv + 0.5 * (X - old) / dt; Vv = np.clip(Vv, -3, 3)
        if cyc == 6 and (i + 1) % SUB == 0: keep[(i // SUB + 1) % NF] = X
# slow waves run down the threads, every one with its own rhythm
for i in range(NF):
    w = TAU * i / NF; d = np.arange(D + 1)[None, :] / D; o = off; big = np.concatenate([np.full(TN, 1.0), np.full(AN, 0.32)])[:, None]; kk = np.concatenate([np.full(TN, 1.0), np.full(AN, 0.5)])[:, None]; a = big * d ** 0.85 * (1 + 0.25 * np.sin(3 * o))
    K = keep[i]; K[..., 0] += a * (0.30 * np.sin(w - 8.8 * kk * d + o) + 0.08 * np.sin(2 * w - 15 * kk * d + 2 * o)); K[..., 1] += a * (0.27 * np.cos(w - 8.0 * kk * d + 1.6 * o) + 0.07 * np.sin(2 * w - 14 * kk * d + o)); K[..., 0] -= a * 0 
    for j in range(D): e = K[:, j + 1] - K[:, j]; K[:, j + 1:] += (e / np.linalg.norm(e, axis=1, keepdims=True) * link[:, None] - e)[:, None]
print('loop gap', round(float(np.abs(keep[0] - keep[-1]).max()), 3), 'm')


def swim(r, t, f):
    G, h = body_at(t); p_ = pulse(t); r.place('root', np.eye(3), h); r.place('bell', G, h + G @ V(0, 0, 0.10)); r.S['bell'] = (1 - 0.05 * p_, 1 + 0.11 * p_, 1 - 0.05 * p_); k = rimk(t); r.place('rim', G, h + G @ V(0, 0, 0.10)); r.S['rim'] = (k, 1 + 0.55 * (1 - k), k)
    K = keep[f]
    for c in range(TN + AN):
        n_ = SEG[c]; st_ = D // n_; nm = f'tentacle.{c + 1}.' if c < TN else f'arm.{c - TN + 1}.'; r.H[nm + '01'] = K[c, 0].copy()
        for i in range(n_): r.aim(nm + f'{i + 1:02}', K[c, (i + 1) * st_], base=r.dt(nm + f'{i:02}') if i else G)


bake(rg, 'swim', NF, FPS, swim); bpy.ops.wm.save_as_mainfile(filepath=os.path.join(WORK, 'jelly.blend'), compress=True)
