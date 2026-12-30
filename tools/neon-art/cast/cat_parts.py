"""Separate, cleanly built parts of the cat: ears, eyeballs, eyelids, whiskers. All as (points, faces, info) in x, s, z."""
import numpy as np
import cat_shape as S
from sdf import frame, rot, pchip


def grid_faces(nu, nv, flip=False):
    f = []
    for j in range(nv - 1):
        for i in range(nu - 1):
            a = j * nu + i
            q = (a, a + 1, a + nu + 1, a + nu)
            f.append(q[::-1] if flip else q)
    return f


def ear(nu=11, nv=9):
    """Closed shell of one (left) ear: back, inside and the rim between them. Returns points, faces, inside flag, height 0..1, across -1..1."""
    E = S.EAR
    a = E['up'] / np.linalg.norm(E['up']); o = E['open'] - a * (E['open'] @ a); o /= np.linalg.norm(o); l = np.cross(o, a)   # l points outwards
    if l[0] < 0: l = -l
    V = np.linspace(0, 1, nv) ** 0.92; U = np.linspace(-1, 1, nu)
    wid = pchip([0, .12, .3, .5, .7, .86, .95, 1], [.98, 1.0, .955, .79, .535, .305, .165, .045], V) * E['width']
    H, D = E['height'], E['depth']
    mid = np.zeros((nv, nu, 3))
    for j, v in enumerate(V):
        for i, u in enumerate(U):
            drop = (0.0100 * max(u, 0) ** 1.4 + 0.0010 * max(-u, 0)) * (1 - v) ** 1.3
            lean = 0.0035 * v ** 1.6                                       # tip leans a little outwards
            bulge = 0.0022 * np.sin(np.pi * min(v * 1.25, 1)) * (u > 0) * u  # outer edge is the rounder one
            depth = D * (1 - v) ** 0.72 * (1 - abs(u) ** 2.3) + 0.0016 * np.sin(np.pi * v)
            roll = 0.0016 * max(abs(u) - 0.72, 0) / 0.28 * (1 - v)
            mid[j, i] = E['base'] + a * (H * v - drop) + l * (u * wid[j] + bulge + lean) - o * (depth - roll)
    du = np.gradient(mid, axis=1); dv = np.gradient(mid, axis=0)
    n = np.cross(du, dv); n /= np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-9)
    n *= np.sign((n * -o).sum(2, keepdims=True).mean())                       # n looks to the back
    th = 0.0013 * (1 - 0.45 * V)[:, None, None] * np.ones((1, nu, 1))
    th[:, [0, -1]] *= 0.35; th[-1] *= 0.4
    back, inn = mid + n * th * 0.5, mid - n * th * 0.5
    P = np.concatenate([back.reshape(-1, 3), inn.reshape(-1, 3)]) + S.H0
    N = nu * nv
    fb = np.array(grid_faces(nu, nv)); fi = np.array(grid_faces(nu, nv, True)) + N
    # orientation of the back side
    q = fb[len(fb) // 2]; fn = np.cross(P[q[1]] - P[q[0]], P[q[2]] - P[q[0]])
    if fn @ n[nv // 2, nu // 2] < 0:
        fb, fi = fb[:, ::-1], fi[:, ::-1]
    rim = [j * nu for j in range(nv)] + [(nv - 1) * nu + i for i in range(1, nu)] + [j * nu + nu - 1 for j in range(nv - 2, -1, -1)]
    fr = []
    for p, q in zip(rim[:-1], rim[1:]):
        fr.append((p, q, q + N, p + N))
    fr = np.array(fr)
    c = P[fr].mean(1); q = fr[len(fr) // 4]; fn = np.cross(P[q[1]] - P[q[0]], P[q[2]] - P[q[0]])
    outw = P[q].mean(0) - (mid[nv // 2, nu // 2] + S.H0)
    if fn @ outw < 0: fr = fr[:, ::-1]
    F = np.concatenate([fb, fi, fr])
    inside = np.concatenate([np.zeros(N), np.ones(N)])
    vv = np.tile(np.repeat(V, nu), 2); uu = np.tile(np.tile(U, nv), 2)
    return P, F, inside, vv, uu


def eyeball(seg=20, rings=8, span=105):
    """Pole looks along the eye's axis. uv is written the way the engine wants it."""
    R = S.eye_frame(False); c = S.H0 + S.EYE_C
    P, UV = [c + R[:, 1] * S.EYE_R], [(0.5, 0.5)]
    for r in range(1, rings + 1):
        t = np.radians(span * r / rings)
        for i in range(seg):
            a = 2 * np.pi * i / seg
            d = R[:, 1] * np.cos(t) + (R[:, 0] * np.cos(a) + R[:, 2] * np.sin(a)) * np.sin(t)
            P.append(c + d * S.EYE_R); k = 0.5 * np.degrees(t) / 90
            UV.append((0.5 + np.cos(a) * k, 0.5 + np.sin(a) * k))
    F = [(0, 1 + i, 1 + (i + 1) % seg) for i in range(seg)]
    for r in range(rings - 1):
        for i in range(seg):
            a, b = 1 + r * seg + i, 1 + r * seg + (i + 1) % seg
            F.append((a, a + seg, b + seg, b))
    P = np.array(P)
    q = F[0]; n = np.cross(P[q[1]] - P[q[0]], P[q[2]] - P[q[0]])
    if n @ R[:, 1] < 0: F = [f[::-1] for f in F]
    return P, F, np.array(UV)


def lid_line(lat):
    """Opening between the lids in degrees above and below the eye's axis, over the angle along the lids (- = nose side)."""
    t = np.clip(lat / np.where(lat < 0, 63.0, 60.0), -1, 1)
    up = 37.0 * np.maximum(1 - np.abs(t + 0.10) ** 2.1, 0) ** 0.86
    lo = -37.0 * np.maximum(1 - np.abs(t - 0.10) ** 2.0, 0) ** 0.80
    end = np.abs(t) >= 1
    return np.where(end, 0, up), np.where(end, 0, lo)


def on_eye(lat, lon, r):
    """Point on the sphere; lat along the hinge (outwards), lon turns about the hinge (up)."""
    R = S.eye_frame(); la, lo = np.radians(lat), np.radians(lon)
    d = R[:, 0] * np.sin(la)[..., None] + (R[:, 1] * np.cos(lo)[..., None] + R[:, 2] * np.sin(lo)[..., None]) * np.cos(la)[..., None]
    return S.H0 + S.EYE_C + d * r


def lid(nu=13, nv=6, rest=6.0):
    """Upper lid: a stiff shell just outside the eyeball that turns down about the hinge (bone `lid`)."""
    lat = np.linspace(-74, 72, nu); up, lo = lid_line(lat)
    edge = up - rest
    P = [on_eye(lat, edge + (105 - edge * 0) * t, S.EYE_R + 0.00055) for t in np.linspace(0, 1, nv) ** 1.3]
    P.insert(0, on_eye(lat, edge + 1.0, S.EYE_R * 0.985))               # thickness of the edge
    P = np.array(P).reshape(-1, 3); F = np.array(grid_faces(nu, nv + 1))
    q = F[len(F) // 2]; n = np.cross(P[q[1]] - P[q[0]], P[q[2]] - P[q[0]])
    if n @ (P[q].mean(0) - S.H0 - S.EYE_C) < 0: F = F[:, ::-1]
    return P, F


def whiskers(seed=5):
    """Curved, tapering three-sided hairs of the left side."""
    rng = np.random.default_rng(seed); out = []
    def hair(root, d, length, droop, r0, n=5):
        d = np.array(d, float); d /= np.linalg.norm(d); p = S.h(*root); pts = [p - d * 0.002]
        for i in range(1, n + 1):
            d = d + np.array([0, -0.05, -droop]) / n; d /= np.linalg.norm(d)
            pts.append(pts[-1] + d * length / n)
        pts = np.array(pts); P, F = [], []
        for i, p in enumerate(pts):
            t = pts[min(i + 1, n)] - pts[max(i - 1, 0)]; t /= np.linalg.norm(t)
            a = np.cross(t, (0, 0, 1)); a /= np.linalg.norm(a); b = np.cross(t, a); r = r0 * (1 - i / n) ** 0.8 + 0.00006
            P += [p + (a * np.cos(k * 2.0944) + b * np.sin(k * 2.0944)) * r for k in range(3)]
        for i in range(n):
            for k in range(3):
                u, v = i * 3 + k, i * 3 + (k + 1) % 3
                F.append((u, u + 3, v + 3, v))
        return np.array(P), F
    for row, (z, n) in enumerate(((-7.0, 2), (-9.6, 3), (-12.4, 3))):
        for i in range(n):
            j = rng.normal(0, 1, 4)
            f = 39.0 - 4.2 * i - 0.8 * row
            x = 9.6 + 2.9 * i + 0.4 * row
            d = (1.0, 0.28 - 0.34 * i + 0.05 * j[0], 0.24 - 0.22 * row + 0.05 * j[1])
            out.append(hair((x, f, z + 0.4 * j[2]), d, (0.040, 0.058, 0.066)[i] * (1 + 0.10 * j[3]), 0.42 + 0.10 * j[1], 0.00036))
    for i, (x, f, u) in enumerate(((12.5, 21.5, 19.5), (15.5, 19.5, 20.0))):
        out.append(hair((x, f, u), (0.45 + 0.15 * i, 0.25, 1.0), 0.030 - 0.004 * i, 0.7, 0.00026, 4))
    return out


def open_eyes(P, Q):
    """Cuts the almond opening of both eyes into the head skin, snaps the edge to the exact line and turns it inwards."""
    P = np.array(P, float); Q = np.array(Q, int)
    back = P * (1, -1, 1)                                                   # to x, s, z
    R = S.eye_frame(); c = S.H0 + S.EYE_C
    lat = np.linspace(-63, 60, 400); up, lo = lid_line(lat)
    rims = []
    for side in (1, -1):
        q = (back * (side, 1, 1) - c) @ R; r = np.linalg.norm(q, axis=1)
        near = (r < S.EYE_R * 1.45) & (q[:, 1] > 0)
        la = np.degrees(np.arcsin(np.clip(q[:, 0] / np.maximum(r, 1e-9), -1, 1))); lo_ = np.degrees(np.arctan2(q[:, 2], q[:, 1]))
        u, l = lid_line(la)
        ins = near & (lo_ < u) & (lo_ > l) & (la > -63) & (la < 60)
        cnt = ins[Q].sum(1); n = Q.shape[1]
        cut = cnt * 2 > n
        gone, Q = Q[cut], Q[~cut]
        edge = np.intersect1d(np.unique(gone), np.unique(Q))
        # nearest point of the opening's line, measured in degrees
        line = np.concatenate([np.stack([lat, up], 1), np.stack([lat, lo], 1)])
        k = ((la[edge, None] - line[:, 0]) ** 2 + (lo_[edge, None] - line[:, 1]) ** 2).argmin(1)
        new = on_eye(line[k, 0], line[k, 1], S.EYE_R + 0.0013)
        back[edge] = new * (side, 1, 1)
        rims.append((side, edge))
    return back * (1, -1, 1), Q, rims


def preview_parts():
    import bpy
    obs = []
    def add(name, P, F, mirror=True):
        for m in ((1, -1) if mirror else (1,)):
            me = bpy.data.meshes.new(name); Q = np.array(P) * (m, -1, 1)
            me.from_pydata(Q, [], [tuple(int(i) for i in (f if m < 0 else f[::-1])) for f in F]); me.shade_smooth(); me.update()
            obs.append(bpy.data.objects.new(name, me))
    P, F, *_ = ear(); add('ear', P, F)
    P, F, _ = eyeball(); add('eye', P, F)
    P, F = lid(); add('lid', P, F)
    for P, F in whiskers(): add('hair', P, F)
    return obs
