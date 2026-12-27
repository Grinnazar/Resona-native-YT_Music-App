"""Cuts finished paintings into puppet parts: masks, underpaint for whatever a part used to hide, and
strips of straightened hair."""
import cv2
import numpy as np


def load(path):
    """Premultiplied float RGB(A) with the specks around a badly removed background cleaned up."""
    bgra = cv2.imread(str(path), cv2.IMREAD_UNCHANGED).astype(np.float32) / 255
    a = bgra[..., 3]
    n, label, stat, _ = cv2.connectedComponentsWithStats((a > 0.03).astype(np.uint8), connectivity=8)
    small = np.isin(label, [i for i in range(1, n) if stat[i, cv2.CC_STAT_AREA] < 60])
    a = np.where(small, 0, a)
    return np.dstack([bgra[..., 2] * a, bgra[..., 1] * a, bgra[..., 0] * a, a]).astype(np.float32)


def curve(pts, closed=True, n=10):
    """Centripetal-looking smooth line through the points; a third value of 0 keeps a corner sharp."""
    p = np.array([q[:2] for q in pts], float)
    sharp = [len(q) > 2 for q in pts]
    out, m = [], len(p)
    for i in range(m if closed else m - 1):
        a, b = p[i], p[(i + 1) % m]
        prev = p[i - 1] if (closed or i) and not sharp[i] else a
        nxt = p[(i + 2) % m] if (closed or i + 2 < m) and not sharp[(i + 1) % m] else b
        ta, tb = (b - prev) * 0.5, (nxt - a) * 0.5
        for t in np.linspace(0, 1, n, endpoint=False):
            h = (2 * t**3 - 3 * t**2 + 1, t**3 - 2 * t**2 + t, -2 * t**3 + 3 * t**2, t**3 - t**2)
            out.append(h[0] * a + h[1] * ta + h[2] * b + h[3] * tb)
    if not closed:
        out.append(p[-1])
    return np.array(out)


def area(shape, pts, feather=0.8, straight=False):
    """Mask of a closed outline, anti-aliased."""
    line = np.array([q[:2] for q in pts], float) if straight else curve(pts)
    big = np.zeros((shape[0] * 2, shape[1] * 2), np.uint8)
    cv2.fillPoly(big, [np.round(line * 2 * 16).astype(np.int32)], 255, cv2.LINE_AA, 4)
    m = cv2.resize(big, (shape[1], shape[0]), interpolation=cv2.INTER_AREA).astype(np.float32) / 255
    return cv2.GaussianBlur(m, (0, 0), feather) if feather else m


def disc(shape, x, y, r):
    m = np.zeros(shape[:2], np.float32)
    cv2.circle(m, (int(x * 16), int(y * 16)), int(r * 16), 1.0, -1, cv2.LINE_AA, 4)
    return m


def spread(img, known):
    """Colour everywhere, continued smoothly from where `known` is 1 (push-pull)."""
    w = known.astype(np.float32)
    c = img[..., :3] / np.maximum(img[..., 3:], 1e-3) * w[..., None]
    levels = [(c, w)]
    while min(levels[-1][1].shape) > 2:
        c, w = levels[-1]
        levels.append((cv2.pyrDown(c), cv2.pyrDown(w)))
    c, w = levels[-1]
    fill = c / np.maximum(w, 1e-4)[..., None]
    for c, w in reversed(levels[:-1]):
        fill = cv2.pyrUp(fill, dstsize=(w.shape[1], w.shape[0]))
        k = np.clip(w * 1.6, 0, 1)[..., None]
        fill = fill * (1 - k) + c / np.maximum(w, 1e-4)[..., None] * k
    return fill


def stroke(shape, pts, width, taper=True):
    """Mask of a pen line that gets thinner towards both ends."""
    line = curve(pts, closed=False, n=16)
    big = np.zeros((shape[0] * 4, shape[1] * 4), np.uint8)
    for i in range(len(line) - 1):
        t = i / (len(line) - 1)
        w = width * ((0.35 + 0.65 * np.sin(np.pi * t)) if taper else 1)
        cv2.line(big, tuple(np.round(line[i] * 64).astype(int)), tuple(np.round(line[i + 1] * 64).astype(int)), 255, max(int(round(w * 4)), 1), cv2.LINE_AA, 4)
    return cv2.resize(big, (shape[1], shape[0]), interpolation=cv2.INTER_AREA).astype(np.float32) / 255


def paint_line(mask, color):
    return np.dstack([np.array(color, np.float32) * mask[..., None], mask]).astype(np.float32)


def take(img, mask):
    return img * mask[..., None]


def over(top, bottom):
    return top + bottom * (1 - top[..., 3:])


def underpaint(img, visible, hidden, known=None, dark=0.0, ink=0.0):
    """The visible part of a layer plus `hidden`, the area another layer covered, in matching paint."""
    known = visible * img[..., 3] if known is None else known
    core = cv2.erode((known > 0.98).astype(np.uint8), np.ones((5, 5), np.uint8)).astype(np.float32)
    col = spread(img, core) * (1 - dark)
    if ink:
        whole = np.clip(visible + hidden, 0, 1)
        # The hidden edge gets the same outline as the rest of the painting.
        edge = np.clip(1 - cv2.distanceTransform((whole > 0.5).astype(np.uint8), cv2.DIST_L2, 5) / ink, 0, 1)
        col = col * (1 - 0.9 * edge[..., None] ** 0.6)
    under = np.dstack([col, np.ones(col.shape[:2], np.float32)]) * hidden[..., None]
    return over(take(img, visible), under.astype(np.float32))


def patch(img, mask, radius=4):
    """Paints thin things out of an opaque area."""
    a = np.maximum(img[..., 3:], 1e-3)
    rgb = (np.clip(img[..., :3] / a, 0, 1) * 255).astype(np.uint8)
    fixed = cv2.inpaint(rgb, (mask > 0.2).astype(np.uint8), radius, cv2.INPAINT_TELEA).astype(np.float32) / 255
    k = np.clip(cv2.GaussianBlur((mask > 0.2).astype(np.float32), (0, 0), 0.8) * 1.4, 0, 1)[..., None]
    return np.dstack([(img[..., :3] / a * (1 - k) + fixed * k) * img[..., 3:], img[..., 3]]).astype(np.float32)


class Cut:
    """One finished part, `res` pixels per design unit."""

    def __init__(self, name, img, res=1.0):
        self.name, self.img, self.res = name, img, res

    def out(self, k):
        s = k / self.res
        h, w = self.img.shape[:2]
        size = (int(round(w * s)), int(round(h * s)))
        return np.clip(cv2.resize(self.img, size, interpolation=cv2.INTER_AREA if s < 1 else cv2.INTER_CUBIC), 0, 1)


def resample(pts, n):
    line = curve(pts, closed=False, n=24)
    d = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))])
    at = np.linspace(0, d[-1], n)
    return np.stack([np.interp(at, d, line[:, 0]), np.interp(at, d, line[:, 1])], 1), d[-1]


def strip(img, pts, width, k, seed=0, root=0.10):
    """Straightens one lock of painted hair. Returns the strip (`k` px per unit, root on top)."""
    line, length = resample(pts, 512)
    h, w = int(np.ceil(length * k)), int(np.ceil(width * k))
    s = np.linspace(0, 1, h)
    cx, cy = np.interp(s, np.linspace(0, 1, 512), line[:, 0]), np.interp(s, np.linspace(0, 1, 512), line[:, 1])
    tx, ty = np.gradient(cx), np.gradient(cy)
    soft = lambda v: cv2.GaussianBlur(v[:, None], (1, 37), sigmaX=1, sigmaY=6)[:, 0]
    tx, ty = soft(tx), soft(ty)
    l = np.maximum(np.hypot(tx, ty), 1e-6)
    side = (np.arange(w) + 0.5) / w * width - width / 2
    mx = cx[:, None] - (ty / l)[:, None] * side
    my = cy[:, None] + (tx / l)[:, None] * side
    out = cv2.remap(img, mx.astype(np.float32), my.astype(np.float32), cv2.INTER_CUBIC, borderMode=cv2.BORDER_CONSTANT)
    # Hair parts along strands: the cut edge wanders and frays instead of being a ruler line.
    rng = np.random.default_rng(seed)
    fray = cv2.GaussianBlur(rng.normal(size=(h, w)).astype(np.float32), (0, 0), sigmaX=0.9 * k, sigmaY=26 * k)
    fray /= max(np.abs(fray).max(), 1e-6)
    u = np.abs(side) / (width / 2)
    # Towards the tip only the middle survives, which also drops scraps of neighbouring locks.
    thin = np.clip((s - 0.80) / 0.20, 0, 1)[:, None] ** 1.5
    edge = 1 - np.clip((u[None] - 0.70 * (1 - 0.75 * thin) + 0.26 * fray * (1 - 0.6 * thin)) / 0.16, 0, 1)
    fade = np.clip(s / root, 0, 1)[:, None] if root else 1.0
    return np.clip(out, 0, 1) * (edge * fade)[..., None].astype(np.float32)


def wisp(lock, seed, width, k, count=4):
    """A few loose strands in the colours of a straightened `lock`, `width` units wide."""
    h, w = lock.shape[0], int(np.ceil(width * k))
    big = 4
    rng = np.random.default_rng(seed)
    s = np.linspace(0, 1, h)[:, None]
    x = (np.arange(w * big) + 0.5)[None] / (w * big)
    solid = lock[..., 3:] > 0.6
    tones = np.sort(lock[..., :3][solid[..., 0]].reshape(-1, 3).mean(1))
    pick = lock[..., :3][solid[..., 0]]
    out = np.zeros((h, w, 4), np.float32)
    for i in range(count):
        # Each strand wanders on its own and ends somewhere else.
        mid = (i + 0.5) / count + 0.10 * np.sin(s * rng.uniform(3, 8) + rng.uniform(0, 6)) + 0.05 * np.sin(s * rng.uniform(12, 20) + rng.uniform(0, 6))
        thick = rng.uniform(0.50, 0.85) / width * (1 - 0.6 * s)
        a = np.clip(1.5 - np.abs(x - mid) / thick, 0, 1) * np.clip(s / 0.12, 0, 1) * np.clip((rng.uniform(0.72, 1.0) - s) / 0.25, 0, 1)
        a = a.reshape(h, w, big).mean(-1)[..., None].astype(np.float32)
        tone = np.quantile(tones, rng.uniform(0.45, 0.98))
        col = pick[np.abs(pick.mean(1) - tone) < 0.03].mean(0)
        out = out * (1 - a) + np.concatenate([a * col, a], -1)
    return out
