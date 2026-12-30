"""Neon signs that move: every figure is a few bent glass tubes, every pose has the same tubes with the same number of points.
python3 signs.py [figure ...] -> out/signs.json and look/signs-*.png   (coordinates in metres, x right, y up, 0..w and 0..h)"""
import json, math, os, sys
import numpy as np
HERE = os.environ['NEON_WORK'] + '/cast'
WARM, PINK, ORANGE, CYAN, BLUE, GREEN, RED, LIME = '#ffd9a0', '#ff4a8d', '#ff8426', '#39d7ff', '#6a5cff', '#2effb4', '#ff3a3a', '#d9ff3c'
A = lambda *p: np.array(p, float)
sm = lambda x: (lambda u: u * u * (3 - 2 * u))(np.clip(x, 0, 1))


def resample(P, n):
    u = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(P, axis=0).T))]); v = np.linspace(0, u[-1], n)
    return np.stack([np.interp(v, u, P[:, 0]), np.interp(v, u, P[:, 1])], 1)


def catmull(P, per=24):
    """Centripetal curve through the points: no loops, no overshoot."""
    P = np.asarray(P, float); keep = np.concatenate([[True], np.hypot(*np.diff(P, axis=0).T) > 1e-6]); P = P[keep]
    if len(P) == 2: return np.linspace(P[0], P[1], per + 1)
    P = np.concatenate([[2 * P[0] - P[1]], P, [2 * P[-1] - P[-2]]]); out = []
    for i in range(1, len(P) - 2):
        p = P[i - 1:i + 3]; t = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(p, axis=0).T) ** 0.5)]); x = np.linspace(t[1], t[2], per, endpoint=False)[:, None]
        a = [(t[k + 1] - x) / (t[k + 1] - t[k]) * p[k] + (x - t[k]) / (t[k + 1] - t[k]) * p[k + 1] for k in range(3)]
        b = [(t[k + 2] - x) / (t[k + 2] - t[k]) * a[k] + (x - t[k]) / (t[k + 2] - t[k]) * a[k + 1] for k in range(2)]
        out.append((t[2] - x) / (t[2] - t[1]) * b[0] + (x - t[1]) / (t[2] - t[1]) * b[1])
    return np.concatenate(out + [P[-2][None]])


def glass(pts, n=48, sharp=(), closed=False, soft=0.012):
    """One bent tube through the points; sharp = places where the glass is bent hard (it still keeps a small radius)."""
    P = np.asarray(pts, float); cut = [0, *sorted(sharp), len(P) - 1]; C = []
    if closed: Q = catmull(np.concatenate([P[-3:], P, P[:3]]))[72:-72]; C = [Q]
    else:
        for a, b in zip(cut, cut[1:]):
            if b > a: C.append(catmull(P[a:b + 1])[:-1])
        C.append(P[-1][None])
    Q = resample(np.concatenate(C), 700); L = np.hypot(*np.diff(Q, axis=0).T).sum(); k = int((soft * SIZE / (L / 700)) ** 2 * 0.5) + 1
    for _ in range(min(k, 700)):                                            # the bending radius of the glass
        if closed: q = Q[:-1]; q = (np.roll(q, 1, 0) + 2 * q + np.roll(q, -1, 0)) / 4; Q = np.concatenate([q, q[:1]])
        else: Q[1:-1] = (Q[:-2] + 2 * Q[1:-1] + Q[2:]) / 4
    return resample(Q, n)


SIZE = 1.0


def tube(color, pts, n=48, w=1.0, **kw): return dict(color=color, width=w, P=glass(pts, n, **kw))


FIG = {}
# ------------------------------------------------------------------------------------------------------------------- cat in profile
CAT = json.load(open(os.path.join(HERE, 'signs_cat.json')))


def tail(p0, angles, length=0.31, n=24):
    """Direction in degrees at even places along the tail."""
    a = np.radians(np.interp(np.linspace(0, 1, n), np.linspace(0, 1, len(angles)), angles)); d = np.stack([np.cos(a), np.sin(a)], 1) * length / n; return np.concatenate([[p0], p0 + np.cumsum(d, 0)])[::4]


def cat(L, angles, eye=1.0):
    q = {k: np.array(v) for k, v in L.items() if k != 'tail_dir'}; sp, ear, bk = q['spine'], q['ear'], q['back']; T = tail(sp[-1], angles)
    hd = bk[5] - bk[0]; hd /= np.hypot(*hd); fw = A(-hd[1], hd[0]); mid = bk[3:5].mean(0)                               # up and forward of the head
    if fw @ (bk[3] - ear[2]) < 0: fw = -fw
    ear = ear.copy(); ear[1] = ear[1] + 0.010 * (ear[1] - (ear[0] + ear[2]) / 2) / 0.06
    f, h, ff, hf = (q[k].copy() for k in ('front', 'hind', 'front_far', 'hind_far')); out = []
    out.append(tube(WARM, [*bk[[0, 1, 2, 3, 4, 5]], ear[0], ear[1], ear[2], sp[0] * 0.6 + ear[2] * 0.4], 56, sharp=(6, 7, 8)))
    out.append(tube(WARM, [sp[0] + (sp[1] - sp[0]) * 0.12, *sp[1:], *T[1:]], 64, soft=0.050))
    out.append(tube(WARM, [*q['throat'][:4], *f[[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]]], 64, soft=0.016))
    b = q['belly']; out.append(tube(WARM, [f[12] + (b[1] - f[12]) * 0.45, b[1], b[2], b[3], b[3] + (b[4] - b[3]) * 0.8], 32, soft=0.040))
    out.append(tube(WARM, h[[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]], 64))
    out.append(tube(BLUE, ff, 40)); out.append(tube(BLUE, hf, 40))
    fe = q['ear'] + fw * 0.026 + hd * 0.004; out.append(tube(PINK, [fe[0] + (fe[1] - fe[0]) * 0.18, fe[1], fe[1] + (fe[2] - fe[1]) * 0.42], 24, sharp=(1,)))
    e = q['eye']; c = e.mean(0); e = c + (e - c) @ np.diag([1.0, 1.0 * eye]); out.append(tube(GREEN, e, 24, 0.8, closed=True, soft=0.004))
    p = q['pad'].mean(0)
    for up in (0.010, -0.006): out.append(tube(PINK, [p - fw * 0.010 + hd * up * 0.4, p - fw * 0.035 + hd * (up * 1.4 + 0.002), p - fw * 0.066 + hd * (up * 2.2 - 0.004)], 24, 0.7))
    for i, (u, d) in enumerate(((2.55, 0.050), (3.45, 0.062), (4.40, 0.056))):                                             # three stripes over the back
        k = int(u); a = sp[k] + (sp[k + 1] - sp[k]) * (u - k); t = sp[k + 1] - sp[k]; t /= np.hypot(*t); dn = A(t[1], -t[0]); out.append(tube(ORANGE, [a + dn * 0.018, a + dn * (0.018 + d * 0.5) + t * 0.007, a + dn * (0.018 + d) + t * 0.003], 24, 0.8))
    return out


def place(poses, scale, pad=0.10, same=True):
    """To metres and into the frame 0..w, 0..h."""
    allp = np.concatenate([t['P'] for p in poses for t in p]); lo, hi = allp.min(0), allp.max(0)
    for p in poses:
        for t in p: t['P'] = (t['P'] - lo) * scale + pad
    return dict(size=[round(float(v), 3) for v in (hi - lo) * scale + 2 * pad], poses=poses)


def cat_walk():
    out = []
    for i, L in enumerate(CAT['walk']):
        ph = 2 * np.pi * i / 6; k = lambda lag, a: a * math.sin(ph - lag); out.append(cat(L, [8 + k(0, 5), 38 + k(0.6, 7), 74 + k(1.2, 9), 96 + k(1.9, 11), 84 + k(2.6, 13), 44 + k(3.3, 16), 8 + k(4.0, 18)]))
    return place(out, 3.0)


def cat_jump():
    T = [[-24, -16, 4, 30, 58, 74], [-62, -52, -34, -14, 6, 20], [18, 8, 2, 6, 22, 44], [118, 106, 88, 66, 40, 16]]
    return place([cat(L, t) for L, t in zip(CAT['jump'], T)], 2.7)


# --------------------------------------------------------------------------------------------------------- cat sitting, from the front
def cat_sit():
    def pose(side, closed, look):
        m = lambda pts: [(-x, y) for x, y in pts]; hx = look * 2.2; H = lambda pts: [(x + hx * (0.6 + 0.4 * (y - 55) / 30), y) for x, y in pts]; o = []
        # head: one line from cheek to cheek over both ears
        L = [(-9.5, 57.2), (-15.6, 62.0), (-18.8, 69.5), (-18.2, 77.5), (-17.4, 96.5), (-7.4, 84.8), (0, 86.0)]; o.append(tube(WARM, H([*L[1:], *m(L[1:-1])[::-1]]), 64, sharp=(3, 4, 6, 7), soft=0.010))
        o.append(tube(WARM, H([(-11.5, 58.4), (-6.0, 55.2), (0, 54.2), (6.0, 55.2), (11.5, 58.4)]), 24))
        o.append(tube(PINK, H([(-15.0, 80.5), (-14.9, 89.5), (-10.4, 83.8)]), 24, 0.8, sharp=(1,))); o.append(tube(PINK, H([(15.0, 80.5), (14.9, 89.5), (10.4, 83.8)]), 24, 0.8, sharp=(1,)))
        for s in (-1, 1):
            c = A(s * 8.2 + hx * 0.5, 70.2); w, up, dn = 4.5, 3.6, 3.1
            if closed: e = [(-w, 0.9), (-w * 0.6, -1.0), (0, -1.9), (w * 0.6, -1.0), (w, 0.9), (w * 0.6, -1.0), (0, -1.9), (-w * 0.6, -1.0)]
            else: e = [(-w, -0.7 * s - 0.2), (-w * 0.55, up * 0.80), (0, up), (w * 0.55, up * 0.80), (w, 0.7 * s - 0.2), (w * 0.55, -dn * 0.84), (0, -dn), (-w * 0.55, -dn * 0.84)]
            e = [c + A(*p) for p in e]; o.append(tube(GREEN, [*e, e[0]], 32, 0.8, soft=0.003))
            p = [(0, 1.1), (0, 0), (0, -1.1)] if closed else [(0, 2.3), (0, 0), (0, -2.1)]; o.append(tube(LIME, [c + A(look * 1.2, -1.9 if closed else 0) + A(*v) * (0.05 if closed else 1) for v in p], 24, 0.6))
        o.append(tube(PINK, H([(-2.2, 64.0), (0, 62.0), (2.2, 64.0), (0, 64.6), (-2.0, 64.1)]), 24, 0.8, soft=0.003))
        o.append(tube(PINK, H([(-4.6, 60.0), (-2.4, 58.8), (0, 61.6), (2.4, 58.8), (4.6, 60.0)]), 24, 0.7, soft=0.005))
        for s in (-1, 1):
            for a in ((0.6, 1.8), (-0.6, -2.4)): o.append(tube(PINK, H([(s * 14.0, 63.5 + a[0]), (s * 20.0, 63.8 + a[0] + a[1] * 0.4), (s * 27.0, 63.0 + a[0] + a[1])]), 24, 0.7))
        # body: a vase, one line on each side from the cheek to the paw
        B = [(-9.6, 53.2), (-14.4, 44.0), (-14.0, 33.0), (-17.4, 24.0), (-23.6, 14.0), (-23.0, 5.0), (-17.5, 1.2), (-11.8, 1.4)]
        o.append(tube(WARM, B, 48)); o.append(tube(WARM, m(B), 48))
        # front legs: one long drop for both, the paws side by side
        o.append(tube(WARM, [(-9.6, 34.0), (-8.6, 20.0), (-7.6, 8.0), (-9.4, 3.4), (-6.0, 0.6), (-1.6, 1.0), (-0.7, 5.0), (-0.9, 16.0), (-1.5, 26.0)], 48)); o.append(tube(WARM, [(9.6, 34.0), (8.6, 20.0), (7.6, 8.0), (9.4, 3.4), (6.0, 0.6), (1.6, 1.0), (0.7, 5.0), (0.9, 16.0), (1.5, 26.0)], 48))
        T = [(20.5, 3.6), (31.0, 2.2), (41.0, 5.0), (47.0, 13.0), (45.0, 23.0), (37.5, 27.0), (31.6, 23.2)] if not closed else [(20.5, 3.0), (30.0, 0.8), (38.0, 1.4), (42.0, 5.6), (38.0, 9.2), (30.0, 8.6), (24.6, 8.4)]
        o.append(tube(WARM, T if side > 0 else m(T), 48))
        for y, w in ((47.0, 5.0), (42.6, 3.8), (38.6, 2.4)): o.append(tube(ORANGE, [(-w, y + 1.4), (0, y - 0.8), (w, y + 1.4)], 24, 0.8))
        return o
    return place([pose(-1, False, -1), pose(1, False, 1), pose(1, True, 0)], 0.0135)


# --------------------------------------------------------------------------------------------------------------------- koi from above
def koi():
    out = []; U = np.linspace(0, 1, 101)
    for i in range(4):
        ph = 2 * np.pi * i / 4; amp = 0.05 + 0.62 * np.clip((U - 0.15) / 0.85, 0, 1) ** 1.5
        th = np.radians(152) + 0.9 * (U - 0.35) + amp * np.sin(2 * np.pi * 0.95 * U - ph); d = -np.stack([np.cos(th), np.sin(th)], 1) / 100; C = np.cumsum(d, 0); C -= C[34]; N = np.stack([d[:, 1], -d[:, 0]], 1) * 100
        W = np.interp(U, *(lambda r: (np.linspace(0, 1, 201), np.interp(np.linspace(0, 1, 201), r[0], r[1])))(A([0, .02, .06, .12, .20, .30, .42, .54, .66, .76, .80, 1], [.004, .028, .050, .072, .086, .090, .082, .064, .042, .026, .022, .02])))
        at = lambda u, o: C[int(np.clip(round(u * 100), 0, 100))] + N[int(np.clip(round(u * 100), 0, 100))] * o
        w = lambda u: float(np.interp(u, U, W)); lag = lambda k: math.sin(ph - k); T = []
        for s in (1, -1):                                                    # flank and tail fin in one line
            sw = 0.030 * lag(5.4); T.append(tube(ORANGE, [at(0.004, s * 0.012), at(.03, s * w(.03)), at(.09, s * w(.09)), at(.18, s * w(.18)), at(.30, s * w(.30)), at(.44, s * w(.44)), at(.58, s * w(.58)), at(.70, s * w(.70)), at(.79, s * w(.79)), at(.86, s * .046 + sw * .5), at(.94, s * .100 + sw), at(1.0, s * .118 + 1.5 * sw)], 64))
        sw = 0.030 * lag(5.4); T.append(tube(ORANGE, [at(1.0, .118 + 1.5 * sw), at(.955, .060 + 1.2 * sw), at(.905, sw * .7), at(.955, -.060 + 1.2 * sw), at(1.0, -.118 + 1.5 * sw)], 32, sharp=(2,)))
        for s in (1, -1):                                                    # breast fins row, one a little after the other
            b = 0.5 + 0.5 * math.sin(ph + (0 if s > 0 else 2.2)); T.append(tube(WARM, [at(.215, s * w(.215)), at(.25 + .02 * b, s * (.150 + .02 * b)), at(.33 + .07 * b, s * (.222 - .030 * b)), at(.40 + .06 * b, s * (.196 - .040 * b)), at(.36 + .03 * b, s * (.128 - .010 * b)), at(.315, s * w(.315))], 40))
            T.append(tube(WARM, [at(.545, s * w(.545)), at(.60 + .01 * b, s * .104), at(.655 + .02 * b, s * (.122 - .014 * b)), at(.640, s * .078), at(.625, s * w(.625))], 24, 0.8))
        T.append(tube(WARM, [at(.33, 0), at(.40, .010 * lag(1)), at(.50, .012 * lag(2)), at(.60, .010 * lag(3)), at(.665, .020 * lag(4))], 32, 0.8))
        c = at(.130, 0); t = np.linspace(0, 2 * np.pi, 9)[:-1]; ax = C[13] - C[14]; ax = ax / np.hypot(*ax); nx = A(-ax[1], ax[0]); T.append(tube(RED, [c + ax * .040 * math.cos(q) + nx * .034 * math.sin(q) for q in t], 32, closed=True))
        for s in (1, -1): T.append(tube(WARM, [at(.012, s * .020), at(-.02, s * .046) + ax * .018, at(0, s * .060) + ax * .046], 24, 0.6))
        out.append(T)
    return place(out, 1.55)


# -------------------------------------------------------------------------------------------------------------------- crane in flight
def crane():
    """Wings as real planes in space, seen from the side and a little from the front."""
    out = []; az, el = np.radians(27), np.radians(27)
    def view(p): x, s, z = np.asarray(p, float).T; r = s * math.cos(az) - x * math.sin(az); dep = s * math.sin(az) + x * math.cos(az); return np.stack([r, z * math.cos(el) - dep * math.sin(el)], 1)
    #        inner  outer  hand sweeps back, body height
    for a1, a2, back, rise in ((56, 74, 10, -5), (3, 1, -6, 0), (-32, -14, -6, 6), (26, -22, 22, 1)):
        a1, a2 = np.radians(a1), np.radians(a2); T = []
        def wing(l, f, s):
            i = np.clip(l, 0, 44); o = max(l - 44, 0); m = (a1 + a2) / 2; k = np.clip(o / 14, 0, 1); q = min(o, 14); r = o - q
            x = 4 + i * math.cos(a1) + q * math.cos(m) + r * math.cos(a2); z = 5 + i * math.sin(a1) + q * math.sin(m) + r * math.sin(a2); return (s * x, f - back * (o / 64) ** 1.2, z + rise)
        body = lambda pts: view([(0, s, z + rise) for s, z in pts])
        T.append(tube(WARM, body([(76, 12.5), (66, 16.6), (59, 17.6), (52, 15.2), (43, 10.4), (32, 8.0), (20, 8.8), (8, 9.6), (-6, 8.4), (-18, 4.8), (-30, 1.0)]), 56))
        T.append(tube(WARM, body([(76, 11.6), (65, 13.0), (58, 12.0), (50, 8.0), (41, 2.6), (30, -1.6), (18, -4.6), (4, -5.6), (-10, -3.8), (-22, -0.6), (-31, 0.2)]), 56))
        T.append(tube(RED, body([(65.5, 18.6), (61.0, 20.0), (56.5, 19.2)]), 24, 0.9))
        for z, e in ((-4.6, 0), (-7.4, 1.6)): T.append(tube(PINK, body([(-12, z), (-34, z - 1.5 + 0.2 * rise), (-56, z - 0.5 + 0.45 * rise), (-70, z + 2.0 + e + 0.7 * rise)]), 32, 0.8))
        for s, col in ((-1, BLUE), (1, WARM)):                                                     # far wing first
            lead = [(3, 13), (16, 19), (32, 22.5), (46, 21), (62, 15), (80, 5), (98, -8), (108, -19)]; T.append(tube(col, view([wing(l, f, s) for l, f in lead]), 56))
            trail = [(108, -19), (98, -23), (86, -26), (72, -27.5), (56, -27), (40, -25), (24, -22), (8, -17)]; T.append(tube(col, view([wing(l, f, s) for l, f in trail]), 48))
        for r, t in (((56, 14), (104, -14.0)), ((52, 10), (94, -18.5)), ((47, 6), (82, -21)), ((41, 3), (68, -21.5))):          # the black quills of the near hand
            T.append(tube(CYAN, view([wing(r[0] + (t[0] - r[0]) * u, r[1] + (t[1] - r[1]) * u + 3.0 * math.sin(math.pi * u), 1) for u in (0.15, 0.4, 0.65, 0.9)]), 24, 0.8))
        out.append(T)
    return place(out, 0.0115)


# ------------------------------------------------------------------------------------------------------------------------- butterfly
def butterfly():
    out = []
    for a in (8, 47, 76):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a)); T = []
        def view(x, y): z = abs(x) * s; X = x * c; return A(X * 0.94 + 0.20 * y + 0.26 * z, y * 0.92 - 0.10 * X + 0.42 * z)
        F = [(1.2, 4.0), (9, 17), (21, 28.5), (31.5, 32.0), (34.0, 27.0), (30.6, 17.0), (24.5, 8.0), (13, 2.6), (1.4, 1.2)]; H = [(1.4, 0.4), (13, 1.2), (24, -3.0), (28.4, -11.5), (24.4, -19.5), (18.0, -23.0), (15.6, -30.0), (12.0, -22.0), (6.6, -12.0), (1.2, -3.6)]
        f = [(9.5, 11.0), (17, 19.8), (25.0, 24.4), (25.4, 18.8), (19.0, 11.0), (11.4, 7.6)]; h = [(8.0, -3.6), (16.4, -4.8), (20.4, -10.2), (16.8, -15.2), (10.2, -9.8)]
        for m, c1, c2 in ((-1, BLUE, CYAN), (1, PINK, ORANGE)):
            T.append(tube(c1, [view(m * x, y) for x, y in F], 48)); T.append(tube(c1, [view(m * x, y) for x, y in H], 48, sharp=(6,)))
            T.append(tube(c2, [view(m * x, y) for x, y in f], 32, 0.8, closed=True)); T.append(tube(c2, [view(m * x, y) for x, y in h], 32, 0.8, closed=True))
        T.append(tube(WARM, [view(0, 8.0), view(0.5, 2), view(0, -6), view(-0.6, -13)], 24, 1.1))
        for m in (-1, 1): T.append(tube(WARM, [view(m * 0.4, 8.6), view(m * 2.8, 15.0), view(m * 7.2, 20.4), view(m * 9.6, 20.0), view(m * 9.0, 17.6)], 24, 0.7))
        out.append(T)
    return place(out, 0.0125)


# ---------------------------------------------------------------------------------------------------------------------------- rabbit
def rabbit():
    out = []
    #  head middle, head turn; shoulder; hip; hind heel, toe; front paw near / far; ears: directions near root and at the tip; back height
    P = [dict(h=(27, 28), a=4, sh=(14, 18), hip=(-12, 13), heel=(-10, 1.2), toe=(12, 1.2), fp=(23, 1.0), ff=(28, 1.0), e=(118, 96), arch=6.5),
         dict(h=(39, 49), a=26, sh=(24, 37), hip=(-6, 21), heel=(-25, 7.0), toe=(-35, 0.8), fp=(40, 27), ff=(44, 31), e=(158, 176), arch=5.0),
         dict(h=(58, 56), a=4, sh=(41, 49), hip=(9, 48), heel=(-13, 45), toe=(-29, 38), fp=(66, 37), ff=(71, 41), e=(168, 184), arch=5.0),
         dict(h=(82, 30), a=-14, sh=(67, 23), hip=(43, 33), heel=(48, 14), toe=(68, 7.0), fp=(80, 0.8), ff=(86, 0.8), e=(140, 118), arch=8.0)]
    for p in P:
        a = math.radians(p['a']); R = np.array([[math.cos(a), -math.sin(a)], [math.sin(a), math.cos(a)]]); hd = lambda x, y: A(*p['h']) + R @ A(x, y); S, H = A(*p['sh']), A(*p['hip']); ax = (S - H) / np.hypot(*(S - H)); up = A(-ax[1], ax[0]); T = []
        rump = H - ax * 13.5 - up * 2.0
        T.append(tube(WARM, [hd(2.0, -6.6), hd(8.0, -4.4), hd(9.8, -0.6), hd(7.2, 3.4), hd(2.4, 6.4), hd(-2.6, 7.0)], 32))                                                                                # chin, nose, forehead
        nape = hd(-7.4, 2.4); T.append(tube(WARM, [nape, (nape + S + up * 10) / 2 + up * 0.4, S * 0.72 + H * 0.28 + up * (9.4 + 0.4 * p['arch']), (S + H) / 2 + up * (8.6 + p['arch']), H * 0.88 + S * 0.12 + up * (9.4 + 0.6 * p['arch']), H - ax * 8.0 + up * 8.4, rump], 56))
        for k, (off, col) in enumerate((((-4.6, 6.6), WARM), ((-0.6, 7.2), PINK))):                                                                                                                      # ears: long loops
            d0, d1 = (math.radians(v + (0 if k == 0 else -11)) for v in p['e']); r = hd(*off); L = 25.0 if k == 0 else 23.0; m = r + L * 0.5 * A(math.cos(d0), math.sin(d0)); t = m + L * 0.5 * A(math.cos(d1), math.sin(d1)); n0, n1 = A(-math.sin(d0), math.cos(d0)), A(-math.sin(d1), math.cos(d1))
            T.append(tube(col, [r - n0 * 1.7, m - n0 * 3.4, t - n1 * 1.6, t + A(math.cos(d1), math.sin(d1)) * 1.6, t + n1 * 1.6, m + n0 * 3.0, r + n0 * 1.9], 40))
        fp, ff, he, to = (A(*p[k]) for k in ('fp', 'ff', 'heel', 'toe')); chest = hd(-1.5, -7.6); v = fp - S; vn = A(v[1], -v[0]) / np.hypot(*v)
        T.append(tube(WARM, [chest, S + ax * 8.4 - up * 1.0, S + v * 0.42 - vn * -3.4, S + v * 0.78 - vn * -2.3, fp + A(3.6, 0.9), fp + A(1.0, -0.6), fp - A(2.4, 0) + v * -0.04, S + v * 0.60 + vn * -2.6, S + v * 0.26 - vn * 4.2], 56))
        T.append(tube(BLUE, [S + (ff - S) * 0.52 + A(1.6, 0), ff + A(3.2, 1.4), ff + A(1.2, -0.4), S + (ff - S) * 0.62 - A(2.6, 0)], 24))
        belly = [S - up * 8.4 - ax * 3.0, (S + H) / 2 - up * 7.6, H + ax * 8.5 - up * 7.0]; T.append(tube(WARM, belly, 24))
        w = to - he; wl = np.hypot(*w); w = w / wl; wn = A(-w[1], w[0]) * (1 if (H - he) @ A(-w[1], w[0]) > 0 else -1); knee = H + ax * 9.5 - up * 5.2 if p['fp'][1] < 5 else H + ax * 6.0 - up * 7.4
        T.append(tube(WARM, [H - ax * 5.0 + up * 5.6, H + ax * 1.6 + up * 6.6, H + ax * 7.8 + up * 2.8, knee, (knee + he) / 2 + w * 2.6 + wn * 1.0, he + w * wl * 0.34 + wn * 3.6, to + wn * 2.5 - w * 1.0, to + w * 1.4 + wn * 0.6, to - wn * 0.9 - w * 1.5, he - wn * 0.7, he - w * 2.8 + wn * 2.6, H - ax * 9.6 - up * 6.0], 64, soft=0.020))
        c = rump - ax * 3.6 + up * 1.6; T.append(tube(WARM, [c + 4.0 * A(math.cos(q), math.sin(q)) * (1 + 0.12 * math.cos(3 * q)) for q in np.linspace(0, 2 * np.pi, 8)[:-1]], 24, closed=True))
        c = hd(3.2, 1.2); T.append(tube(CYAN, [c + 1.35 * A(math.cos(q), math.sin(q)) for q in np.linspace(0, 2 * np.pi, 8)[:-1]], 24, 0.8, closed=True, soft=0.002))
        for y in (0.4, -2.0): T.append(tube(PINK, [hd(4.6, -2.0 + y * 0.4), hd(0.6, -2.4 + y * 1.0), hd(-4.0, -3.4 + y * 1.6)], 24, 0.6))
        out.append(T)
    return place(out, 0.0165)


# ------------------------------------------------------------------------------------------------------------------- moon and flowers
def one(tubes, scale): return place([tubes], scale)


def moon():
    q = np.radians(np.linspace(68, 338, 14)); o = np.stack([np.cos(q), np.sin(q)], 1) * 40; c = A(13.5, 6.5); e0, e1 = o[0] - c, o[-1] - c; a0, a1 = math.atan2(e0[1], e0[0]), math.atan2(e1[1], e1[0]) + 2 * math.pi
    r = np.linspace(np.hypot(*e1), np.hypot(*e0), 12); q = np.linspace(a1, a0, 12); i = c + np.stack([np.cos(q) * r * (1 - 0.0), np.sin(q) * r], 1); T = [tube(WARM, [*o, *i[1:]], 64, sharp=(13,))]
    for x, y, s in ((26, 22, 7), (38, 2, 4.2)): T += [tube(CYAN, [(x - s * 0.7, y), (x + s * 0.7, y)], 24, 0.8), tube(CYAN, [(x, y - s), (x, y + s)], 24, 0.8)]
    return one(T, 0.013)


def tulip(): return one([tube(PINK, [(0, 40), (-8, 43), (-11.5, 52), (-10.5, 64), (-4.8, 57.5), (0, 67), (4.8, 57.5), (10.5, 64), (11.5, 52), (8, 43), (0, 40)], 64, sharp=(3, 4, 5, 6, 7)), tube(GREEN, [(0.4, 38), (1.4, 24), (-0.6, 10), (0, 0)], 32),
                          tube(GREEN, [(0, 3), (-8, 10), (-14.5, 22), (-15.5, 33), (-9, 25), (-2.4, 14), (-0.3, 7)], 40, sharp=(3,)), tube(GREEN, [(0.2, 6), (6, 12), (12, 21), (17.5, 25), (13.6, 14), (7, 6), (1.6, 2.4)], 40, sharp=(3,))], 0.011)


def daisy():
    c = A(0, 52); r = []
    for k in range(6):
        a = math.radians(90 + 60 * k); d, n = A(math.cos(a), math.sin(a)), A(-math.sin(a), math.cos(a)); r += [c + d * 7.0 - n * 4.0, c + d * 15 - n * 6.6, c + d * 19.5, c + d * 15 + n * 6.6]
    return one([tube(BLUE, r, 64, closed=True), tube(LIME, [c + 4.2 * A(math.cos(q), math.sin(q)) for q in np.linspace(0, 2 * np.pi, 9)[:-1]], 24, closed=True), tube(GREEN, [(1.0, 31), (2.6, 20), (0.6, 9), (0, 0)], 32), tube(GREEN, [(1.9, 14), (8, 20), (15.5, 21.5), (11.5, 14.6), (4.4, 11.0)], 32, sharp=(2,))], 0.011)


def sprig():
    T = [tube(GREEN, [(0, 0), (1.8, 12), (1.0, 25), (4.6, 38)], 32)]
    for (x, y), a, L in (((1.6, 9), 148, 13), ((1.7, 14), 34, 14), ((1.2, 22), 142, 12), ((1.6, 27), 40, 12), ((4.8, 38), 74, 12)):
        d = A(math.cos(math.radians(a)), math.sin(math.radians(a))); n = A(-d[1], d[0]); o = A(x, y); T.append(tube(GREEN, [o + d * 1.2, o + d * L * 0.45 + n * 3.4, o + d * L, o + d * L * 0.55 - n * 3.4, o + d * 1.6 - n * 0.4], 28, 0.9, sharp=(2,)))
    return one(T, 0.012)


def sprout(): return one([tube(CYAN, [(0, 22), (-9, 26), (-13, 34), (-9.5, 40.5), (-3.4, 39.5), (0, 33.5), (3.4, 39.5), (9.5, 40.5), (13, 34), (9, 26), (0, 22)], 56, sharp=(5,)), tube(CYAN, [(0, 21), (1.2, 12), (0, 0)], 24)], 0.012)


def grass(): return one([tube(c, [(x, 0), (x + b * 0.25, h * 0.45), (x + b, h)], 24) for x, b, h, c in ((-22, -7, 15, GREEN), (-14, -4, 25, CYAN), (-7, -1, 18, GREEN), (0, 3, 31, GREEN), (7, 1.5, 21, CYAN), (14, 6, 26, GREEN), (22, 8, 14, GREEN))], 0.012)


def lotus():
    T = [tube(PINK, [(0, 6), (-7.6, 15), (-7.4, 27), (0, 38), (7.4, 27), (7.6, 15), (0, 6)], 48, sharp=(3,))]
    for m in (-1, 1): T.append(tube(PINK, [(m * 8.6, 13.4), (m * 11.0, 24), (m * 19.0, 32.5), (m * 21.4, 21), (m * 16.4, 10.4), (m * 4.4, 4.0)], 48, sharp=(2,))); T.append(tube(PINK, [(m * 21.6, 17.4), (m * 34.0, 21.0), (m * 29.0, 10.0), (m * 17.0, 3.0), (m * 5.0, 1.2)], 48, sharp=(1,)))
    T.append(tube(GREEN, [(-38, -3.4), (-20, -6.6), (0, -7.4), (20, -6.6), (38, -3.4)], 40)); return one(T, 0.012)


def sparkle(): return one([tube(LIME, [(0, -8), (0, -2.6)], 24), tube(LIME, [(0, 2.6), (0, 8)], 24), tube(LIME, [(-8, 0), (-2.6, 0)], 24), tube(LIME, [(2.6, 0), (8, 0)], 24)], 0.012)


ALL = dict(cat_walk=(cat_walk, 0.022), cat_sit=(cat_sit, 0.018), cat_jump=(cat_jump, 0.025), koi=(koi, 0.020), crane=(crane, 0.019), butterfly=(butterfly, 0.013), rabbit=(rabbit, 0.022), moon=(moon, 0.018),
           tulip=(tulip, 0.011), daisy=(daisy, 0.011), sprig=(sprig, 0.010), sprout=(sprout, 0.011), grass=(grass, 0.011), lotus=(lotus, 0.013), sparkle=(sparkle, 0.010))
SOFT = dict(cat_walk=0.70, cat_sit=100, cat_jump=0.70, koi=0.8, crane=120, butterfly=60, rabbit=60, moon=90, tulip=50, daisy=50, sprig=30, sprout=35, grass=30, lotus=50, sparkle=20)


def picture(d, w, h, ss=2):
    """Glowing glass in front of a dark tiled wall with wire grid."""
    from PIL import Image, ImageDraw, ImageFilter, ImageChops
    W, H = w * ss, h * ss; s = min(W * 0.92 / d['size'][0], H * 0.92 / d['size'][1]); ox, oy = (W - d['size'][0] * s) / 2, (H - d['size'][1] * s) / 2; pics = []
    for p in d['poses']:
        core, glow = Image.new('RGB', (W, H), (12, 9, 14)), Image.new('RGB', (W, H)); g = ImageDraw.Draw(core); q = ImageDraw.Draw(glow); step = 0.10 * s
        for i in range(int(W / step) + 2): g.line([(ox % step + i * step - step, 0), (ox % step + i * step - step, H)], fill=(24, 21, 27), width=ss)
        for i in range(int(H / step) + 2): g.line([(0, oy % step + i * step - step), (W, oy % step + i * step - step)], fill=(24, 21, 27), width=ss)
        def stroke(dr, t, k, c):
            L = [(ox + x * s, H - oy - y * s) for x, y in t['points']]; r = max(t['width'] * s * k, 1.2) / 2; dr.line(L, fill=c, width=max(int(round(r * 2)), 1), joint='curve')
            for x, y in L[::len(L) - 1]: dr.ellipse([x - r, y - r, x + r, y + r], fill=c)
        rgb = lambda c: tuple(int(c[i:i + 2], 16) for i in (1, 3, 5))
        for t in p['tubes']: stroke(q, t, 1.5, rgb(t['color']))
        a = glow.filter(ImageFilter.GaussianBlur(0.030 * s)); b = glow.filter(ImageFilter.GaussianBlur(0.110 * s)); im = ImageChops.add(core, ImageChops.add(a.point(lambda v: int(v * 0.8)), b.point(lambda v: int(min(v * 0.9, 255)))))
        dr = ImageDraw.Draw(im)
        for t in p['tubes']: stroke(dr, t, 1.0, rgb(t['color']))
        for t in p['tubes']: stroke(dr, t, 0.42, tuple(int(v + (255 - v) * 0.72) for v in rgb(t['color'])))
        pics.append(im.resize((w, h), Image.LANCZOS))
    return pics


if __name__ == '__main__':
    from PIL import Image
    data = {}; report = []
    for k, (f, w) in ALL.items():
        SIZE = SOFT[k]; d = f(); d['poses'] = [dict(tubes=[dict(color=t['color'], width=round(w * t['width'], 4), points=[[round(float(x), 4), round(float(y), 4)] for x, y in t['P']]) for t in p]) for p in d['poses']]
        n = {tuple(len(t['points']) for t in p['tubes']) for p in d['poses']}; assert len(n) == 1, k; data[k] = d; report.append(f"{k}: {len(d['poses'])} poses, {len(d['poses'][0]['tubes'])} tubes, {d['size'][0]} x {d['size'][1]} m")
    os.makedirs(os.path.join(HERE, 'out'), exist_ok=True); json.dump(data, open(os.path.join(HERE, 'out', 'signs.json'), 'w'), separators=(',', ':')); print('\n'.join(report))
    def sheet(name, names, cols, w, h):
        P = [p for k in names for p in picture(data[k], w, h)]; S = Image.new('RGB', (cols * (w + 3), -(-len(P) // cols) * (h + 3)), (60, 60, 66)); [S.paste(p, ((i % cols) * (w + 3), (i // cols) * (h + 3))) for i, p in enumerate(P)]; S.save(os.path.join(HERE, 'look', name + '.png')); print('LOOK', name, S.size)
    a = sys.argv[1:] or ['1', '2', '3']
    if '5' in a: sheet('signs-crane', ['crane'], 4, 200, 170)
    if '4' in a: sheet('signs-rest', ['crane', 'rabbit', 'tulip', 'daisy', 'sprig', 'sprout', 'grass', 'lotus', 'sparkle'], 4, 270, 200)
    if '1' in a: sheet('signs-cat', ['cat_walk', 'cat_sit', 'cat_jump'], 4, 270, 190)
    if '2' in a: sheet('signs-animals', ['koi', 'crane', 'rabbit', 'butterfly', 'moon'], 4, 270, 200)
    if '3' in a: sheet('signs-plants', ['tulip', 'daisy', 'sprig', 'sprout', 'grass', 'lotus', 'sparkle'], 7, 154, 170)
