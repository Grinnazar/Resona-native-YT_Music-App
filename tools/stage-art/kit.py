"""Body parts shared by several characters: hands, boots, cuffs."""
import numpy as np

from paint import INK, LEATHER, METAL, SKIN, tube

NAIL = (22, 14, 20)


def finger(p, pts, r, mat, ink=2.6, nail=None, glove=None):
    """A finger from knuckle to tip; `glove` covers the first part of it."""
    p.shape(tube(pts, [r * 1.05, r * 1.02, r * 0.98, r * 0.80]), mat, depth=r * 1.1, ink=ink, warm=0.4, steps=0.2)
    if glove is not None:
        a, b = np.array(pts[0], float), np.array(pts[1], float)
        p.shape(tube([tuple(a), tuple(a + (b - a) * 0.75)], [r * 1.16, r * 1.16]), glove, depth=r, ink=ink * 0.7, warm=0.2)
    if nail is not None:
        a, b = np.array(pts[-2], float), np.array(pts[-1], float)
        d = (b - a) / max(np.linalg.norm(b - a), 1e-6)
        c = b + d * r * 0.15
        p.fill(tube([tuple(c - d * r * 0.5), tuple(c + d * r * 0.45)], [r * 0.42, r * 0.36]), nail)


def hand(p, kind, mat=SKIN, glove=None, nail=None, r=8.5, ink=2.8):
    """Hand in its own frame: wrist at the origin, fingers along +x, thumb towards -y."""
    palm = glove if glove is not None else mat
    warm = 0.45

    def base(pts):
        p.shape(pts, palm, depth=15, ink=ink, warm=warm, gloss=0.35 if glove is not None else 0)
    if kind == "open":
        for i, (a, l) in enumerate([(-0.42, 0.92), (-0.14, 1.06), (0.12, 1.02), (0.40, 0.84)]):
            x0, y0 = 40, -17 + i * 11.5
            c, s = np.cos(a), np.sin(a)
            L = 50 * l
            curl = 0.16 if i > 1 else 0.05
            finger(p, [(x0, y0), (x0 + c * L * .5, y0 + s * L * .5), (x0 + np.cos(a + curl) * L, y0 + np.sin(a + curl) * L)], r * (0.94 if i < 3 else 0.82), mat, ink, nail, glove)
        base([(-8, -15), (12, -20), (36, -26), (50, -20), (54, 2), (48, 22), (26, 24), (4, 17), (-8, 14)])
        finger(p, [(10, -14), (24, -36), (40, -52)], r * 1.05, mat, ink, nail, glove)
        p.line([(12, 6), (28, 2), (44, 6)], 2.2, alpha=0.5)
    elif kind == "fist":
        base([(-8, -15), (10, -21), (34, -26), (52, -22), (58, 0), (54, 24), (32, 27), (6, 19), (-8, 14)])
        for i in range(4):
            y0 = -18 + i * 12.6
            finger(p, [(50, y0 - 1), (60 - i * 1.5, y0), (56 - i * 1.5, y0 + 1.5), (38, y0 + 2)], r * (0.90 if i < 3 else 0.80), mat, ink * 0.85, None, None)
        finger(p, [(12, -10), (30, -2), (44, 4), (50, 14)], r * 1.05, mat, ink, nail, None)
    elif kind == "horns":
        finger(p, [(44, -19), (74, -30), (102, -38)], r * 0.95, mat, ink, nail, glove)
        finger(p, [(42, 20), (66, 28), (88, 36)], r * 0.84, mat, ink, nail, glove)
        base([(-8, -15), (10, -21), (34, -27), (50, -24), (56, 0), (50, 26), (30, 27), (6, 19), (-8, 14)])
        for i in range(2):
            y0 = -5 + i * 13
            finger(p, [(50, y0), (60, y0), (55, y0 + 1), (36, y0 + 1)], r * 0.92, mat, ink * 0.85)
        finger(p, [(12, -12), (28, -6), (40, 2), (45, 12)], r * 1.05, mat, ink, nail)


def cuff(p, a, b, ra, rb, mat=LEATHER, studs=3, ink=3.2, r=3.6, straps=0):
    """Leather cuff around a limb between two points."""
    a, b = np.array(a, float), np.array(b, float)
    d = b - a
    n = np.array([d[1], -d[0]]) / np.linalg.norm(d)
    pts = [tuple(a + n * ra) + (0,), tuple((a + b) / 2 + n * (ra + rb) * 0.52), tuple(b + n * rb) + (0,), tuple(b - n * rb) + (0,), tuple((a + b) / 2 - n * (ra + rb) * 0.52), tuple(a - n * ra) + (0,)]
    p.shape(pts, mat, depth=min(ra, rb) * 0.9, ink=ink, gloss=0.55, warm=0.7)
    for i in range(straps):
        t = (i + 0.7) / (straps + 0.4)
        c, w = a + d * t, ra + (rb - ra) * t
        p.line([tuple(c + n * w), tuple(c + d * 0.05), tuple(c - n * w)], 3.0, alpha=0.9, taper=(1, 1, 1))
        p.line([tuple(c + n * w * 0.8 + d * 0.06), tuple(c + d * 0.10), tuple(c - n * w * 0.8 + d * 0.06)], 1.6, (120, 124, 142), alpha=0.6)
    rows = 1 if np.linalg.norm(d) < 26 else 2
    for j in range(rows):
        c = a + d * ((j + 0.5) / rows)
        for i in range(studs):
            t = (i + 0.5) / studs * 2 - 1
            q = c + n * t * (ra + rb) * 0.5 * 0.82
            p.stud(q[0], q[1], r)


def boot(p, knee, ankle, heel, toe, sole_y=None, shaft=(40, 34), mat=LEATHER, laces=7, side=1, ink=3.8, strap=True):
    """Combat boot. `side` is the direction of the toes (-1 left, 1 right)."""
    kx, ky = knee
    ax, ay = ankle
    sy = sole_y
    w0, w1 = shaft
    f = side
    hx, tx = heel, toe
    # Chunky sole first.
    p.shape([(hx - f * 6, sy - 16, 0), (hx - f * 7, sy, 0), (hx + f * 26, sy, 0), (hx + f * 30, sy - 5, 0), (hx + f * 40, sy - 5, 0), (hx + f * 44, sy, 0),
             (tx - f * 12, sy, 0), (tx + f * 3, sy - 6), (tx + f * 5, sy - 18), (tx - f * 10, sy - 22), (ax, sy - 22)], LEATHER, depth=10, ink=ink, warm=0.9)
    n = 7
    for i in range(n):
        x = hx + (tx - hx) * (i + 0.7) / (n + 0.4)
        if abs(x - (hx + f * 35)) > 8:
            p.line([(x, sy - 12), (x, sy - 2)], 2.6, taper=(1, 1, 1))
    dx, dy = ax - kx, ay - ky
    body = [(kx - f * w0, ky, 0), (kx, ky + 5), (kx + f * w0, ky - 2, 0), (kx + f * (w0 - 3) + dx * .45, ky + dy * .5), (ax + f * (w1 + 6), ay - 6),
            (ax + f * (w1 + (abs(tx - ax) - w1) * .42), ay + (sy - ay) * .30), (tx - f * 8, ay + (sy - ay) * .42), (tx + f * 2, sy - 28), (tx - f * 2, sy - 13, 0),
            (hx, sy - 13, 0), (hx - f * 2, sy - 34), (ax - f * (w1 + 3), ay - 2), (kx - f * (w0 + 1) + dx * .5, ky + dy * .5)]
    c = p.shape(body, mat, depth=26, ink=ink, gloss=0.95, warm=0.9, tex=0.07)
    # Toe cap, tongue, laces, seams.
    p.line([(ax + f * (w1 + (abs(tx - ax) - w1) * .46), ay + (sy - ay) * .30), (ax + f * (w1 + (abs(tx - ax) - w1) * .36), sy - 30), (ax + f * (w1 + (abs(tx - ax) - w1) * .42), sy - 14)], 2.6, clip=c)
    p.fill([(tx - f * 24, sy - 38), (tx - f * 10, sy - 32), (tx - f * 14, sy - 27), (tx - f * 30, sy - 32)], (190, 196, 214), 0.7, 2.0, c)
    fx = lambda t: kx + dx * t + f * (w0 - 13) * (1 - t) + f * (w1 - 9) * t
    p.line([(fx(-.02) + f * 2, ky), (fx(.5) + f * 2, ky + dy * .5), (fx(1) + f * 4, ay), (ax + f * (w1 + (abs(tx - ax) - w1) * .40), ay + (sy - ay) * .34)], 13, (15, 15, 19), 1, 0, c, (1, 1, .6))
    for i in range(laces):
        t = (i + 0.35) / laces * 1.12
        y = ky + dy * t
        x = fx(min(t, 1)) + f * (max(t - 1, 0) * 130 + 2)
        p.line([(x - f * 9, y - 3), (x + f * 10, y + 4)], 3.4, INK, 1, 0, c, (1, 1, 1))
        p.line([(x - f * 9, y - 4.4), (x + f * 10, y + 2.6)], 1.8, (140, 142, 156), 0.95, 0, c, (.8, 1, .8))
    p.line([(kx - f * (w0 - 12), ky + 4), (kx - f * (w0 - 12) + dx * .5, ky + dy * .5), (ax - f * (w1 - 12), ay), (ax - f * (w1 - 6), sy - 20)], 1.8, clip=c, alpha=0.8, taper=(1, 1, 1))
    p.fold([(ax - f * w1 * .9, ay - 14), (ax, ay - 6), (ax + f * w1 * .8, ay - 16)], 4.2, c)
    p.fold([(ax - f * w1 * .7, ay - 30), (ax - f * 2, ay - 25), (ax + f * w1 * .4, ay - 31)], 3.0, c, 0.6, 0.2)
    if strap:
        p.shape(tube([(ax - f * (w1 + 4), ay + 6), (ax, ay + 12), (ax + f * (w1 + 8), ay + 4)], 6.5, round_ends=(False, False)), LEATHER, depth=6, ink=2.4, gloss=0.8, warm=0.3)
        p.stud(ax - f * 6, ay + 12, 4.4)
        p.stud(ax - f * 22, ay + 9.5, 3.2)
    p.line([(kx - f * w0, ky + 6), (kx, ky + 11), (kx + f * w0, ky + 5)], 2.0, (110, 114, 132), 0.7, 0.4, c)
    return c


def microphone(p, r=11, length=100, flip=False):
    """Microphone along +x, centre of the grip at the origin, head at +x."""
    g = length * 0.55
    p.shape(tube([(-g, 0), (g * 0.55, 0)], [r * .60, r * .74, r * .98]), METAL * 0.42, depth=r, ink=2.8, gloss=1.2, warm=0.5)
    p.shape(tube([(g * .50, 0), (g * .66, 0)], [r * 1.12, r * 1.2], round_ends=(False, False)), METAL * 0.8, depth=r * .8, ink=2.4, warm=0.3)
    h = p.shape(tube([(g * .78, 0), (g * 1.02, 0)], [r * 1.42, r * 1.55, r * 1.42]), METAL * 0.62, depth=r * 1.3, ink=3.0, warm=0.4, gloss=0.5)
    for i in range(-3, 9):
        x = g * .60 + i * 4.6
        p.line([(x, -20), (x + 16, 20)], 1.1, INK, 0.55, 0, h, (1, 1, 1))
        p.line([(x + 16, -20), (x, 20)], 1.1, INK, 0.55, 0, h, (1, 1, 1))
    p.line([(g * .86, -19), (g * .90, 0), (g * .86, 19)], 3.0, (176, 180, 194), 0.9, 0, h, (1, 1, 1))
    p.shape(tube([(-g - 12, 0), (-g + 2, 0)], [r * .50, r * .58]), METAL * 0.3, depth=5, ink=2.4)
    return h
