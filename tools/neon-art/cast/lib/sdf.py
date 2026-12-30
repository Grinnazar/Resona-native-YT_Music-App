"""Sculpting with signed distances: soft unions of anatomical shapes on a half grid (mirrored in x).
Space: x = side, s = forward, z = up (metres). Blender's -Y is forward, so y = -s."""
import numpy as np

F = np.float32


def pchip(xs, ys, x):
    """Monotone cubic through the points: holds stay holds, nothing overshoots."""
    xs, ys = np.asarray(xs, float), np.asarray(ys, float)
    if xs[0] > xs[-1]:
        xs, ys = xs[::-1], ys[::-1]
    h = np.diff(xs); d = np.diff(ys) / h
    m = np.zeros_like(ys)
    if len(xs) > 2:
        w1, w2 = 2 * h[1:] + h[:-1], h[1:] + 2 * h[:-1]
        ok = d[1:] * d[:-1] > 0
        with np.errstate(divide='ignore', invalid='ignore'):
            m[1:-1] = np.where(ok, (w1 + w2) / (w1 / d[:-1] + w2 / d[1:]), 0)
    m[0], m[-1] = d[0], d[-1]
    x = np.clip(x, xs[0], xs[-1])
    i = np.clip(np.searchsorted(xs, x, side='right') - 1, 0, len(xs) - 2)
    t = (x - xs[i]) / h[i]
    return ((2 * t**3 - 3 * t**2 + 1) * ys[i] + (t**3 - 2 * t**2 + t) * h[i] * m[i]
            + (-2 * t**3 + 3 * t**2) * ys[i + 1] + (t**3 - t**2) * h[i] * m[i + 1])


def spline(xs, ys, x):
    """Smooth (natural cubic) curve through the points, for outlines."""
    xs, ys = np.asarray(xs, float), np.asarray(ys, float)
    if xs[0] > xs[-1]:
        xs, ys = xs[::-1], ys[::-1]
    n = len(xs); h = np.diff(xs)
    A = np.eye(n); b = np.zeros(n)
    for i in range(1, n - 1):
        A[i, i - 1], A[i, i], A[i, i + 1] = h[i - 1], 2 * (h[i - 1] + h[i]), h[i]
        b[i] = 6 * ((ys[i + 1] - ys[i]) / h[i] - (ys[i] - ys[i - 1]) / h[i - 1])
    M = np.linalg.solve(A, b)
    x = np.clip(x, xs[0], xs[-1])
    i = np.clip(np.searchsorted(xs, x, side='right') - 1, 0, n - 2)
    a, c = xs[i + 1] - x, x - xs[i]
    return (M[i] * a**3 + M[i + 1] * c**3) / (6 * h[i]) + (ys[i] / h[i] - M[i] * h[i] / 6) * a + (ys[i + 1] / h[i] - M[i + 1] * h[i] / 6) * c


class Cone:
    """Tapered capsule; bulge swells the middle, flat = (axis, factor) squeezes it across."""
    def __init__(s, a, b, ra, rb, bulge=0.0, flat=None, at=0.5):
        s.a, s.b, s.ra, s.rb, s.bulge, s.at = np.array(a, F), np.array(b, F), ra, rb, bulge, at
        s.flat = None
        if flat:
            n = np.array(flat[0], F); s.flat = (n / np.linalg.norm(n), flat[1])

    def bounds(s):
        r = max(s.ra, s.rb) + max(s.bulge, 0)
        if s.flat: r *= max(1, s.flat[1])
        return np.minimum(s.a, s.b) - r, np.maximum(s.a, s.b) + r

    def __call__(s, X, Y, Z):
        ab = s.b - s.a; L = float(ab @ ab) or 1e-12
        px, py, pz = X - s.a[0], Y - s.a[1], Z - s.a[2]
        t = np.clip((px * ab[0] + py * ab[1] + pz * ab[2]) / L, 0, 1)
        dx, dy, dz = px - t * ab[0], py - t * ab[1], pz - t * ab[2]
        k = 1.0
        if s.flat:
            n, f = s.flat
            q = (dx * n[0] + dy * n[1] + dz * n[2]) * (1 / f - 1)
            dx, dy, dz = dx + q * n[0], dy + q * n[1], dz + q * n[2]
            k = min(1.0, (1 + f) / 2)
        r = s.ra + (s.rb - s.ra) * t
        if s.bulge:
            p = s.at; w = np.where(t < p, t / p, (1 - t) / (1 - p)); r = r + s.bulge * w * w * (3 - 2 * w)
        return (np.sqrt(dx * dx + dy * dy + dz * dz) - r) * F(k)


class Ell:
    """Ellipsoid; rot = 3x3 with the axes as columns."""
    def __init__(s, c, r, rot=None):
        s.c, s.r = np.array(c, F), np.array(r, F)
        s.rot = None if rot is None else np.array(rot, F)

    def bounds(s):
        r = s.r if s.rot is None else np.sqrt(((s.rot * s.r) ** 2).sum(1))
        return s.c - r, s.c + r

    def __call__(s, X, Y, Z):
        p = [X - s.c[0], Y - s.c[1], Z - s.c[2]]
        if s.rot is not None:
            R = s.rot; p = [p[0] * R[0, i] + p[1] * R[1, i] + p[2] * R[2, i] for i in range(3)]
        a = (p[0] / s.r[0]) ** 2 + (p[1] / s.r[1]) ** 2 + (p[2] / s.r[2]) ** 2
        b = (p[0] / s.r[0] ** 2) ** 2 + (p[1] / s.r[1] ** 2) ** 2 + (p[2] / s.r[2] ** 2) ** 2
        k0, k1 = np.sqrt(a), np.sqrt(b)
        return k0 * (k0 - 1) / np.maximum(k1, 1e-6)


class Trunk:
    """Body along s drawn by three lines: back, belly, half width; egg > 0 puts the width higher up."""
    def __init__(s, rows, egg=0.0, power=2.0):
        r = np.array(sorted(rows), float); s.st, s.top, s.bot, s.wid = r.T; s.egg = egg; s.p = power

    def bounds(s):
        return np.array([-s.wid.max(), s.st[0], s.bot.min()], F), np.array([s.wid.max(), s.st[-1], s.top.max()], F)

    def __call__(s, X, Y, Z):
        y = Y.reshape(-1).astype(float)
        out = (y < s.st[0]) | (y > s.st[-1])
        beyond = np.maximum(s.st[0] - y, y - s.st[-1]).clip(0)
        top, bot, w = (spline(s.st, v, y) for v in (s.top, s.bot, s.wid))
        sh = Y.shape
        zc, h, w = ((top + bot) / 2).astype(F).reshape(sh), np.maximum((top - bot) / 2, 1e-3).astype(F).reshape(sh), np.maximum(w, 1e-3).astype(F).reshape(sh)
        dz = Z - zc
        w2 = w * (1 + s.egg * np.clip(dz / h, -1, 1))
        a, b = np.abs(X) / w2, np.abs(dz) / h
        k0 = (a ** s.p + b ** s.p) ** (1 / s.p)
        k1 = np.sqrt((a / w2) ** 2 + (b / h) ** 2)
        d = k0 * (k0 - 1) / np.maximum(k1, 1e-6)
        return d + beyond.astype(F).reshape(sh)


def ramp(x, a, b):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


class Column:
    """Upright body over z (rows: z, front, back, half width) with flat ends; fold(X, Y, Z) pushes the cloth outwards."""
    def __init__(s, rows, power=2.3, fold=None, pad=0.03, hem=None):
        r = np.array(sorted(rows), float); s.z, s.f, s.b, s.w = r.T; s.p, s.fold, s.pad, s.hem = power, fold, pad, hem

    def bounds(s):
        return np.array([-s.w.max() - s.pad, s.b.min() - s.pad, s.z[0]], F), np.array([s.w.max() + s.pad, s.f.max() + s.pad, s.z[-1]], F)

    def lines(s, z):
        return tuple(spline(s.z, v, z) for v in (s.f, s.b, s.w))

    def __call__(s, X, Y, Z):
        z = Z.reshape(-1).astype(float); f, b, w = (v.astype(F).reshape(Z.shape) for v in s.lines(z))
        c, h = (f + b) / 2, (f - b) / 2; a, q = np.abs(X) / w, np.abs(Y - c) / h
        k0 = (a ** s.p + q ** s.p) ** (1 / s.p); k1 = np.sqrt((a / w) ** 2 + (q / h) ** 2)
        d = k0 * (k0 - 1) / np.maximum(k1, 1e-6)
        if s.fold: d = d - s.fold(X, Y - c, Z).astype(F)
        lo = s.z[0] if s.hem is None else s.hem(X, Y - c).astype(F)
        return np.maximum(d, np.maximum(lo - Z, Z - F(s.z[-1])))

    def front(s, x, z, back=False):
        """Forward coordinate of the surface at (x, z)."""
        f, b, w = (float(v) for v in s.lines(np.array([z]))); c, h = (f + b) / 2, (f - b) / 2
        return c + (-1 if back else 1) * h * max(1 - (abs(x) / w) ** s.p, 0) ** (1 / s.p)


class Tube:
    """Cloth around a bent line. radii: (length, radius); folds: (at, width, height, tilt, side in degrees, how much all round)."""
    def __init__(s, pts, radii, folds=(), ref=(0, 1, 0), n=10, squash=None, round_start=False, flutes=()):
        s.round_start, s.flutes = round_start, flutes      # flutes: (side in degrees, width in degrees, height, from, to, drift in degrees per metre)
        P = np.array(pts, float); u = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]); v = np.linspace(0, u[-1], n + 1)
        s.P = np.stack([spline(u, P[:, i], v) for i in range(3)], 1); s.u = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(s.P, axis=0), axis=1))])
        s.rt, s.rr = np.array(sorted(radii), float).T; s.folds, s.ref, s.squash = folds, np.array(ref, float), squash

    def bounds(s):
        r = s.rr.max() + 0.03
        return (s.P.min(0) - r).astype(F), (s.P.max(0) + r).astype(F)

    def place(s, X, Y, Z):
        """Distance to the line, length along it, angle around it."""
        best = None
        for i in range(len(s.P) - 1):
            a, b = s.P[i], s.P[i + 1]; ab = b - a; L = float(ab @ ab); p = [X - F(a[0]), Y - F(a[1]), Z - F(a[2])]
            t = (p[0] * ab[0] + p[1] * ab[1] + p[2] * ab[2]) / L; tc = np.clip(t, 0, 1); far = t if i == 0 else tc
            if i == len(s.P) - 2: far = np.where(t > 1, t, far)
            q = [p[k] - tc * F(ab[k]) for k in range(3)]; tn = ab / np.sqrt(L); e = s.ref - tn * (s.ref @ tn); e /= np.linalg.norm(e); g = np.cross(tn, e)
            if s.squash:
                n_, f_ = s.squash; n_ = np.array(n_, float); w = (q[0] * n_[0] + q[1] * n_[1] + q[2] * n_[2]) * (1 / f_ - 1); q = [q[k] + w * F(n_[k]) for k in range(3)]
            d = np.sqrt(q[0] ** 2 + q[1] ** 2 + q[2] ** 2); ph = np.arctan2(q[0] * g[0] + q[1] * g[1] + q[2] * g[2], q[0] * e[0] + q[1] * e[1] + q[2] * e[2]); l = s.u[i] + far * np.sqrt(L)
            if best is None: best = [d, l, ph]
            else:
                m = d < best[0]; best = [np.where(m, d, best[0]), np.where(m, l, best[1]), np.where(m, ph, best[2])]
        return best

    def __call__(s, X, Y, Z):
        d, l, ph = s.place(X, Y, Z); r = np.interp(l, *(lambda v: (v, pchip(s.rt, s.rr, v)))(np.linspace(s.rt[0], s.rt[-1], 80)))
        for at, w, h, tilt, side, all_ in s.folds:
            c = np.cos(ph - np.radians(side)); r = r + h * np.exp(-((l - at - tilt * c) / w) ** 2) * (all_ + (1 - all_) * 0.5 * (1 + c))
        for side, w, h, a, b, dr in s.flutes:
            q = (np.degrees(ph) - side - dr * (l - a) + 180) % 360 - 180; r = r + h * np.exp(-(q / np.where(q < 0, w * 0.55, w * 1.35)) ** 2) * ramp(l, a, a + 0.12) * ramp(-l, -b, -b + 0.12)
        return np.maximum(d - r, (l - s.u[-1]) if s.round_start else np.maximum(-l, l - s.u[-1])).astype(F)


class Field:
    def __init__(s, lo, hi, h, full=False):
        """full = both sides are sculpted, nothing is mirrored."""
        s.h = h; s.full = full
        s.i0 = np.floor(np.array(lo) / h).astype(int); n = np.ceil(np.array(hi) / h).astype(int) - s.i0 + 1
        if not full: s.i0[0] = -2; n[0] = int(np.ceil(hi[0] / h)) + 3
        s.n = n
        s.ax = [((s.i0[i] + np.arange(n[i])) * h).astype(F) for i in range(3)]
        s.d = np.full(n, 0.05, F)

    def sub(s, prim, pad):
        lo, hi = prim.bounds()
        sl = []
        for i in range(3):
            a = int(np.floor((lo[i] - pad) / s.h)) - s.i0[i]; b = int(np.ceil((hi[i] + pad) / s.h)) - s.i0[i] + 1
            sl.append(slice(max(a, 0), max(min(b, s.n[i]), 0)))
        X, Y, Z = (s.ax[i][sl[i]] for i in range(3))
        return tuple(sl), X[:, None, None], Y[None, :, None], Z[None, None, :]

    def add(s, prim, k=0.004):
        sl, X, Y, Z = s.sub(prim, k + 3 * s.h)
        b = np.broadcast_to(prim(X, Y, Z), s.d[sl].shape); a = s.d[sl]
        h = np.maximum(k - np.abs(a - b), 0) / k
        s.d[sl] = np.minimum(a, b) - h * h * k * F(0.25)
        return s

    def both(s, prim, k=0.004):
        """The same shape on x and -x where it reaches over the middle."""
        s.add(prim, k)
        m = lambda v: np.array([-v[0], v[1], v[2]], F)
        import copy
        q = copy.copy(prim)
        if isinstance(prim, Cone):
            q.a, q.b = m(prim.a), m(prim.b)
            if q.flat: q.flat = (m(q.flat[0]), q.flat[1])
        elif isinstance(prim, Ell):
            q.c = m(prim.c)
            if q.rot is not None: q.rot = np.diag([-1, 1, 1]).astype(F) @ q.rot
        s.add(q, k)
        return s

    def cut(s, prim, k=0.002):
        sl, X, Y, Z = s.sub(prim, k + 3 * s.h)
        b = -np.broadcast_to(prim(X, Y, Z), s.d[sl].shape); a = s.d[sl]
        h = np.maximum(k - np.abs(a - b), 0) / k
        s.d[sl] = np.maximum(a, b) + h * h * k * F(0.25)
        return s

    def twin(s):
        """An empty field on the same grid."""
        import copy
        q = copy.copy(s); q.d = np.full(s.n, 0.05, F); return q

    def merge(s, o, k, gap):
        """Joins field o with softness k(z); where gap(z) > 0 the old shape first steps back from the new one. Returns a sampler."""
        z = s.ax[2].astype(float); k = np.maximum(np.asarray(k(z), F), 1e-4)[None, None, :]; g = np.asarray(gap(z), F)[None, None, :]
        b = o.d; c = g - b; kk = F(0.0024)
        h = np.maximum(kk - np.abs(s.d - c), 0) / kk; a = np.maximum(s.d, c) + h * h * kk * F(0.25)
        h = np.maximum(k - np.abs(a - b), 0) / k; s.d = np.minimum(a, b) - h * h * k * F(0.25)
        return lambda P: (s.sample(a, P), s.sample(b, P))

    def sample(s, d, P):
        """Values of grid d at points (|x|, s, z)."""
        q = np.stack([P[:, 0] if s.full else np.abs(P[:, 0]), P[:, 1], P[:, 2]], 1) / s.h - s.i0
        i = np.clip(np.floor(q).astype(int), 0, np.array(d.shape) - 2); f = np.clip(q - i, 0, 1); out = 0
        for a in (0, 1):
            for b in (0, 1):
                for c in (0, 1):
                    w = (f[:, 0] if a else 1 - f[:, 0]) * (f[:, 1] if b else 1 - f[:, 1]) * (f[:, 2] if c else 1 - f[:, 2])
                    out = out + w * d[i[:, 0] + a, i[:, 1] + b, i[:, 2] + c]
        return out

    def mesh(s):
        """Points and quads of the zero surface (openvdb), mirrored to both sides, in x, y=-s, z."""
        import openvdb as vdb
        half = s.d if s.full else s.d[2:]
        full = half if s.full else np.concatenate([half[:0:-1], half], 0)
        band = 3 * s.h
        full = np.clip(full, -band, band)
        g = vdb.FloatGrid(band)
        g.copyFromArray(full, tolerance=0.0)
        g.transform = vdb.createLinearTransform(voxelSize=1.0)
        pts, quads = g.convertToQuads(isovalue=0.0)
        pts = np.asarray(pts, float)
        pts[:, 0] = (pts[:, 0] + s.i0[0] if s.full else pts[:, 0] - (half.shape[0] - 1)) * s.h
        pts[:, 1] = (pts[:, 1] + s.i0[1]) * s.h
        pts[:, 2] = (pts[:, 2] + s.i0[2]) * s.h
        pts[:, 1] *= -1
        return pts, np.asarray(quads, int)


def rot(axis, deg):
    a = np.array(axis, float); a /= np.linalg.norm(a); t = np.radians(deg)
    K = np.array([[0, -a[2], a[1]], [a[2], 0, -a[0]], [-a[1], a[0], 0]])
    return np.eye(3) + np.sin(t) * K + (1 - np.cos(t)) * K @ K


def frame(fwd, up):
    """Columns side, forward, up: right-handed in (x, s, z)."""
    f = np.array(fwd, float); f /= np.linalg.norm(f)
    u = np.array(up, float); u = u - f * (u @ f); u /= np.linalg.norm(u)
    return np.stack([np.cross(f, u), f, u], 1)
