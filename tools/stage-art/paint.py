"""Tiny comic-style painter: splines in, inked and shaded cut-out parts out.

Every shape is rasterised, "inflated" into a rounded volume, lit by the cool sky from above and the
lava from below, and gets an ink contour. All coordinates are design units, y down.
"""
import cv2
import numpy as np
import skia

INK = (9, 7, 11)
KEY = np.array([-0.42, -0.66, 0.62], np.float32)


def rgb(*c):
    return np.array(c, np.float32) / 255.0


def ramp(*stops):
    return np.array(stops, np.float32) / 255.0


LEATHER = ramp((7, 7, 10), (14, 14, 18), (25, 25, 31), (46, 47, 57), (92, 95, 112))
CLOTH = ramp((13, 13, 16), (25, 25, 30), (42, 42, 49), (66, 66, 76), (98, 98, 110))
SKIN = ramp((84, 42, 38), (142, 82, 66), (196, 132, 105), (229, 172, 142), (248, 208, 180))
METAL = ramp((30, 32, 40), (84, 88, 100), (150, 154, 168), (212, 214, 224), (255, 255, 255))
RAVEN = ramp((5, 5, 9), (10, 10, 17), (20, 21, 34), (42, 45, 70), (118, 126, 172))


def catmull(pts, closed, per=14):
    """Dense smooth polyline. A point given as (x, y, 0) is a hard corner."""
    p = [np.array(q[:2], np.float64) for q in pts]
    hard = [len(q) > 2 for q in pts]
    n = len(p)
    out = []
    for i in range(n if closed else n - 1):
        a, b = p[i], p[(i + 1) % n]
        prev = p[(i - 1) % n] if closed or i > 0 else a
        nxt = p[(i + 2) % n] if closed or i + 2 < n else b
        d = np.linalg.norm(b - a)

        def tangent(u, v, w, corner):
            if corner:
                return b - a
            t = w - u
            m = min(np.linalg.norm(v - u), np.linalg.norm(w - v))
            l = np.linalg.norm(t)
            return t / l * min(m * 1.05, d) if l > 1e-6 else t * 0
        ta, tb = tangent(prev, a, b, hard[i]), tangent(a, b, nxt, hard[(i + 1) % n])
        t = np.linspace(0, 1, per, endpoint=False)[:, None]
        h = (2 * t**3 - 3 * t**2 + 1) * a + (t**3 - 2 * t**2 + t) * ta + (-2 * t**3 + 3 * t**2) * b + (t**3 - t**2) * tb
        out.append(h)
    if not closed:
        out.append(p[-1][None])
    return np.concatenate(out)


def resample(line, n):
    seg = np.r_[0, np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))]
    t = np.linspace(0, seg[-1], n)
    return np.stack([np.interp(t, seg, line[:, k]) for k in (0, 1)], 1)


def normals(line):
    d = np.gradient(line, axis=0)
    d /= np.maximum(np.linalg.norm(d, axis=1, keepdims=True), 1e-6)
    return np.stack([d[:, 1], -d[:, 0]], 1)


def tube(pts, left, right=None, n=60, round_ends=(True, True)):
    """Outline of a limb: centre line plus half-widths on its left and right side (list of values
    spread evenly over the length, or (t, value) pairs)."""
    line = resample(catmull(pts, False), n)
    nor = normals(line)

    def prof(v):
        if np.isscalar(v):
            return np.full(n, float(v))
        v = list(v)
        t, y = zip(*v) if np.ndim(v[0]) else (np.linspace(0, 1, len(v)), v)
        y = np.array(y, float)
        knots = catmull(list(zip(np.array(t) * 1000.0, y)), False, 10)
        return np.interp(np.linspace(0, 1000, n), knots[:, 0], knots[:, 1])
    l, r = prof(left), prof(left if right is None else right)
    a, b = line + nor * l[:, None], line - nor * r[:, None]

    def cap(c, frm, r0, r1, sign):
        ang = np.arctan2(*(frm - c)[::-1])
        th = np.linspace(0, np.pi, 10)[1:-1]
        rad = r0 + (r1 - r0) * th / np.pi
        return np.stack([c[0] + rad * np.cos(ang + sign * th), c[1] + rad * np.sin(ang + sign * th)], 1)
    parts = [a]
    if round_ends[1]:
        parts.append(cap(line[-1], a[-1], l[-1], r[-1], 1))
    parts.append(b[::-1])
    if round_ends[0]:
        parts.append(cap(line[0], b[0], r[0], l[0], 1))
    return np.concatenate(parts)


def brush(pts, widths, n=50):
    """Tapered ink stroke as an outline."""
    return tube(pts, widths, n=n, round_ends=(False, False))


def noise(h, w, cell, seed):
    g = np.random.default_rng(seed).random((int(h / cell) + 3, int(w / cell) + 3)).astype(np.float32)
    return cv2.resize(g, (int(g.shape[1] * cell), int(g.shape[0] * cell)), interpolation=cv2.INTER_CUBIC)[:h, :w]


class Part:
    """One cut-out layer. `k` is pixels per design unit while painting."""

    def __init__(self, w, h, k, name=""):
        self.k, self.name = k, name
        self.W, self.H = int(w * k), int(h * k)
        self.img = np.zeros((self.H, self.W, 4), np.float32)
        self.m = np.eye(3)
        self.stack = []
        self.last = None
        self.seed = 1

    # ── transforms ──
    def at(self, x, y, s=1.0, rot=0.0, flip=False):
        c, n = np.cos(rot), np.sin(rot)
        self.stack.append(self.m)
        f = -1.0 if flip else 1.0
        self.m = self.m @ np.array([[c * s * f, -n * s, x], [n * s * f, c * s, y], [0, 0, 1.0]])
        return self

    def __enter__(self):
        return self

    def __exit__(self, *a):
        self.m = self.stack.pop()

    @property
    def unit(self):
        return np.sqrt(abs(np.linalg.det(self.m[:2, :2]))) * self.k

    def _poly(self, pts, smooth=True, closed=True):
        if isinstance(pts, np.ndarray):
            line = pts
        else:
            line = catmull(pts, closed) if smooth else np.array([p[:2] for p in pts], float)
        q = np.c_[line, np.ones(len(line))] @ self.m.T
        return q[:, :2] * self.k

    # ── rasterising ──
    def _raster(self, polys, stroke=0.0, shift=(0, 0), pad=8, box=None):
        path = skia.Path()
        for q in polys:
            path.addPoly([skia.Point(float(x), float(y)) for x, y in q], True)
        if box is None:
            a = np.concatenate(polys)
            lo = np.floor(a.min(0) - pad).astype(int)
            hi = np.ceil(a.max(0) + pad).astype(int)
            x0, y0 = max(lo[0], 0), max(lo[1], 0)
            x1, y1 = min(hi[0], self.W), min(hi[1], self.H)
            box = (x0, y0, max(x1, x0 + 1), max(y1, y0 + 1))
        x0, y0, x1, y1 = box
        surf = skia.Surface(x1 - x0, y1 - y0)
        c = surf.getCanvas()
        c.clear(0)
        c.translate(-x0 + shift[0], -y0 + shift[1])
        p = skia.Paint(AntiAlias=True, Color=skia.ColorWHITE)
        c.drawPath(path, p)
        if stroke > 0:
            p.setStyle(skia.Paint.kStroke_Style)
            p.setStrokeWidth(stroke * 2)
            p.setStrokeJoin(skia.Paint.kRound_Join)
            c.drawPath(path, p)
        return surf.toarray()[..., 3].astype(np.float32) / 255.0, box

    def _over(self, col, a, box):
        x0, y0, x1, y1 = box
        d = self.img[y0:y1, x0:x1]
        a = a[..., None]
        d[..., :3] = col * a + d[..., :3] * (1 - a)
        d[..., 3:] = a + d[..., 3:] * (1 - a)

    def _clip(self, a, box, clip):
        if clip is None:
            return a
        cm, (cx0, cy0, cx1, cy1) = clip
        full = np.zeros_like(a)
        x0, y0, x1, y1 = box
        ix0, iy0, ix1, iy1 = max(x0, cx0), max(y0, cy0), min(x1, cx1), min(y1, cy1)
        if ix1 > ix0 and iy1 > iy0:
            full[iy0 - y0:iy1 - y0, ix0 - x0:ix1 - x0] = cm[iy0 - cy0:iy1 - cy0, ix0 - cx0:ix1 - cx0]
        return a * full

    # ── painting ──
    def shape(self, pts, mat, depth=24, ink=3.6, gloss=0.0, warm=0.5, lift=0.0, tex=0.05, steps=0.35,
              clip=None, smooth=True, flat=0.0, key=KEY, top=None):
        """Inked, volumetrically shaded shape. `warm` is lava light from below, `lift` shifts the
        exposure, `gloss` adds leather/latex style speculars, `top` = (y0, y1, amount) darkens
        downwards from y0 (occlusion by whatever hangs above)."""
        poly = self._poly(pts, smooth)
        u = self.unit
        pad = int(ink * u * 1.6 + 6)
        m, box = self._raster([poly], pad=pad)
        if ink > 0:
            o, _ = self._raster([poly], stroke=ink * u, shift=(0.22 * ink * u, 0.30 * ink * u), box=box)
            self._over(rgb(*INK), self._clip(np.maximum(o, m), box, clip), box)
        a = self._clip(m, box, clip)
        solid = (m > 0.5).astype(np.uint8)
        d = cv2.distanceTransform(cv2.copyMakeBorder(solid, 1, 1, 1, 1, cv2.BORDER_CONSTANT), cv2.DIST_L2, 5)[1:-1, 1:-1]
        r = max(depth * u, 1.0)
        t = np.clip(d / r, 0, 1)
        hgt = (np.sqrt(np.clip(1 - (1 - t) ** 2, 0, 1)) * r).astype(np.float32)
        hgt = cv2.GaussianBlur(hgt, (0, 0), max(r * 0.16, 0.7))
        gx, gy = cv2.Sobel(hgt, cv2.CV_32F, 1, 0, ksize=3) / 8, cv2.Sobel(hgt, cv2.CV_32F, 0, 1, ksize=3) / 8
        self.seed += 1
        inv = 1 / np.sqrt(gx * gx + gy * gy + 1)
        nx, ny, nz = -gx * inv, -gy * inv, inv
        lam = nx * key[0] + ny * key[1] + nz * key[2]
        lum = 0.46 + 0.50 * lam * (1 - flat) + 0.12 * flat + lift
        h, w = lum.shape
        x0, y0 = box[:2]
        if tex:
            lum += tex * (noise(h, w, max(7 * u, 2), self.seed) - 0.5) + tex * 0.6 * (noise(h, w, max(2.4 * u, 1.5), self.seed + 77) - 0.5)
        if top is not None:
            yy = (np.arange(h) + y0)[:, None] / self.k
            lum -= top[2] * np.clip(1 - (yy - top[0]) / max(top[1] - top[0], 1e-3), 0, 1) ** 1.4
        lum = np.clip(lum, 0, 1)
        n = 5.0
        st = lum * n
        f = st - np.floor(st)
        lum = lum * (1 - steps) + steps * (np.floor(st) + np.clip((f - 0.25) / 0.5, 0, 1)) / n
        xs = np.linspace(0, 1, len(mat))
        col = np.stack([np.interp(lum, xs, mat[:, c]) for c in range(3)], -1).astype(np.float32)
        if gloss:
            half = np.array([-0.30, -0.52, 0.80])
            s = np.clip(nx * half[0] + ny * half[1] + nz * half[2], 0, 1)
            streak = 0.55 + 0.9 * noise(h, w, max(16 * u, 3), self.seed + 5)
            col += (np.clip((s - 0.90) / 0.10, 0, 1) ** 2.2 * gloss * streak)[..., None] * rgb(150, 156, 182)
        if warm:
            under = np.clip(ny * 0.85 - nx * 0.42 - 0.38, 0, 1) * (1 - nz * 0.6)
            col += (under * warm * 1.25)[..., None] * rgb(255, 118, 42)
        self._over(np.clip(col, 0, 1), a, box)
        self.last = (a, box)
        return self.last

    def fill(self, pts, color, alpha=1.0, blur=0.0, clip=None, smooth=True, mode="over"):
        poly = self._poly(pts, smooth)
        b = blur * self.unit
        a, box = self._raster([poly], pad=int(b * 3 + 4))
        if b > 0.3:
            a = cv2.GaussianBlur(a, (0, 0), b)
        a = self._clip(a * alpha, box, clip)
        if mode == "add":
            x0, y0, x1, y1 = box
            d = self.img[y0:y1, x0:x1]
            d[..., :3] = np.minimum(d[..., :3] + rgb(*color) * a[..., None] * d[..., 3:], d[..., 3:])
        else:
            if clip is not None and mode == "over":
                pass
            self._over(rgb(*color), a, box)
        return a, box

    def line(self, pts, w=2.5, color=INK, alpha=1.0, blur=0.0, clip=None, taper=(0.15, 1.0, 0.2), mode="over"):
        return self.fill(brush(pts, [w * t * 0.5 for t in taper]), color, alpha, blur, clip, mode=mode)

    def fold(self, pts, w=5, clip=None, dark=0.75, light=0.30, side=1, tint=(150, 155, 175)):
        """Crease: dark valley with a lit ridge next to it."""
        clip = clip or self.last
        self.line(pts, w, INK, dark, w * 0.12, clip, taper=(0.1, 1, 0.15))
        n = normals(np.array([p[:2] for p in pts], float)) if len(pts) > 1 else np.zeros((1, 2))
        moved = [(p[0] + n[i][0] * w * 0.95 * side, p[1] + n[i][1] * w * 0.95 * side) for i, p in enumerate(pts)]
        self.line(moved, w * 1.1, tint, light, w * 0.30, clip, taper=(0.1, 1, 0.1), mode="add")

    def stud(self, x, y, r=4.0):
        t = np.linspace(0, 2 * np.pi, 16, endpoint=False)
        c = lambda q, dx=0, dy=0: np.stack([x + dx + q * np.cos(t), y + dy + q * np.sin(t)], 1)
        self.fill(c(r * 1.35, 0.2 * r, 0.3 * r), INK, 1)
        self.fill(c(r), (150, 153, 166), 1)
        self.fill(c(r * 0.55, -0.25 * r, -0.3 * r), (250, 250, 255), 1)

    def chain(self, pts, r=5.0, link=1.0):
        line = catmull(pts, False)
        seg = np.linalg.norm(np.diff(line, axis=0), axis=1).sum()
        n = max(int(seg / (r * 1.55 * link)), 2)
        q = resample(line, n)
        nor = normals(q)
        for i, (p, v) in enumerate(zip(q, nor)):
            tan = np.array([-v[1], v[0]])
            t = np.linspace(0, 2 * np.pi, 18, endpoint=False)[:, None]
            wide = 0.62 if i % 2 == 0 else 0.26
            ell = lambda s, off=(0, 0): p + np.array(off) + s * (np.cos(t) * tan * r + np.sin(t) * v * r * wide)
            self.fill(ell(1.32, (0.15 * r, 0.25 * r)), INK, 1)
            self.fill(ell(1.0), (166, 169, 182), 1)
            if i % 2 == 0:
                self.fill(ell(0.50), INK, 1)
            self.fill(ell(0.45, (-0.2 * r, -0.42 * r * wide)), (244, 245, 250), 0.85)

    def lock(self, pts, width, mat, strands=9, tips=4, seed=0, ink=3.2, shine=0.55, spread=1.0, root=0.55):
        """A lock of hair with forked tips; `pts` runs from root to tip."""
        rng = np.random.default_rng(seed)
        line = resample(catmull(pts, False), 60)
        nor = normals(line)
        length = np.linalg.norm(np.diff(line, axis=0), axis=1).sum()
        t = np.linspace(0, 1, 60)
        sub = []
        fine = max(tips - 1, 1) * 2
        for i in range(tips + fine):
            wisp = i >= tips
            lat = rng.uniform(-1.05, 1.05) if wisp else (0.0 if tips == 1 else i / (tips - 1) * 2 - 1)
            end = min(1.0 - 0.24 * abs(lat) ** 1.3 - rng.uniform(-0.04, 0.16), 1.0)
            n = max(int(60 * end), 12)
            u = np.linspace(0, 1, n)
            wave = rng.uniform(0.05, 0.16) * np.sin(u * rng.uniform(3.5, 6.5) + rng.random() * 6) * u
            fan = lat * width * (0.30 + 0.75 * u ** 1.5 * spread) + wave * width * 1.6
            c = line[:n] + nor[:n] * fan[:, None]
            thick = width * (0.62 / max(tips * 0.55, 1)) * (0.42 if wisp else 1.0)
            half = thick * np.interp(u, [0, 0.10, 0.35, 0.60, 0.82, 1], [root, 0.95, 1.0, 0.72, 0.32, 0.0])
            sub.append((c, half, lat * (1.4 if wisp else 1.0)))
        polys = [np.concatenate([c + normals(c) * h[:, None], (c - normals(c) * h[:, None])[::-1]]) for c, h, _ in sub]
        # A body that fills the gaps between the forks near the root.
        core = np.interp(t, [0, 0.12, 0.35, 0.7], [root, 0.95, 0.90, 0.0]) * width * 0.80
        k = int(60 * 0.7)
        polys.append(np.concatenate([line[:k] + nor[:k] * core[:k, None], (line[:k] - nor[:k] * core[:k, None])[::-1]]))
        px = [self._poly(p) for p in polys]
        # The contour thins out towards the tips, otherwise they turn into sausages.
        rim = []
        for c, h, _ in sub:
            g = h + ink * np.interp(np.linspace(0, 1, len(c)), [0, 0.55, 1], [1, 0.8, 0.12])
            v = normals(c)
            rim.append(np.concatenate([c + v * g[:, None], (c - v * g[:, None])[::-1]]))
        g = core[:k] + ink
        rim.append(np.concatenate([line[:k] + nor[:k] * g[:, None], (line[:k] - nor[:k] * g[:, None])[::-1]]))
        o, box = self._raster([self._poly(p) for p in rim])
        self._over(rgb(*INK), o, box)
        order = sorted(range(len(sub)), key=lambda i: -abs(sub[i][2]))
        clip, _ = self._raster(px, box=box)
        self.last = (clip, box)
        base = self._poly(polys[-1])
        self._shade_hair([base] + [px[i] for i in order], mat, box)
        for _ in range(strands):
            c, h, lat = sub[rng.integers(len(sub))]
            n = len(c)
            a, b = sorted(rng.random(2) * 0.95)
            b = max(b, a + 0.3)
            i0, i1 = int(a * n * 0.8), min(int(b * n), n)
            if i1 - i0 < 6:
                continue
            off = rng.uniform(-0.8, 0.8)
            s = c[i0:i1] + normals(c)[i0:i1] * (h[i0:i1] * off)[:, None]
            tone = rng.random()
            col = mat[1] * 255 if tone < 0.45 else mat[3] * 255
            w = width * rng.uniform(0.035, 0.085)
            self.line([tuple(p) for p in s[:: max(len(s) // 6, 1)]], w, tuple(col), 0.9 if tone < 0.45 else 0.55, 0, self.last)
        # Shine band across the upper third.
        for _ in range(int(strands * shine)):
            c, h, lat = sub[rng.integers(len(sub))]
            n = len(c)
            i0 = int(n * rng.uniform(0.12, 0.26))
            i1 = i0 + int(n * rng.uniform(0.14, 0.26))
            s = c[i0:i1] + normals(c)[i0:i1] * (h[i0:i1] * rng.uniform(-0.7, 0.9))[:, None]
            if len(s) > 5:
                self.line([tuple(p) for p in s[:: max(len(s) // 4, 1)]], width * 0.07, tuple(mat[4] * 255), 0.50, width * 0.012, self.last)
        return length

    def _shade_hair(self, polys, mat, box):
        keep, m = self.last, self.m
        self.m = np.eye(3)
        for i, q in enumerate(polys):
            self.shape(q / self.k, mat, depth=max(np.ptp(q, 0).min() / self.k * 0.25, 4), ink=0 if i == 0 else 0.9, warm=0.35, tex=0.10, clip=keep, steps=0.2)
        self.m, self.last = m, keep

    def fade(self, y0, y1, x0=None, x1=None):
        """Lets the part melt away between two heights (or two x positions)."""
        if x0 is None:
            t = np.clip((np.arange(self.H) / self.k - y0) / (y1 - y0), 0, 1)[:, None]
        else:
            t = np.clip((np.arange(self.W) / self.k - x0) / (x1 - x0), 0, 1)[None, :]
        self.img *= (1 - t * t * (3 - 2 * t))[..., None].astype(np.float32)

    def out(self, scale):
        """Downsampled premultiplied RGBA float image, `scale` px per design unit."""
        w, h = int(round(self.W * scale / self.k)), int(round(self.H * scale / self.k))
        return cv2.resize(self.img, (w, h), interpolation=cv2.INTER_AREA)


def compose(parts, bg=(108, 98, 116), scale=1.0):
    imgs = [p.out(scale) for p in parts]
    h, w = imgs[0].shape[:2]
    out = np.empty((h, w, 3), np.float32)
    out[:] = rgb(*bg)
    for i in imgs:
        out = i[..., :3] + out * (1 - i[..., 3:])
    return (np.clip(out, 0, 1) * 255 + 0.5).astype(np.uint8)


def save(path, img):
    cv2.imwrite(path, img[..., ::-1])
