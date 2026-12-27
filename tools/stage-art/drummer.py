"""Skeleton drummer behind a double-bass kit, seen from the front. ~1200 x 960 units."""
import numpy as np

from crowd import ASH, BLACK, BONE, CRIMSON, HORN, bone_limb, pads, skull
from kit import cuff, hand
from paint import CLOTH, INK, LEATHER, METAL, Part, ramp, tube

W, H = 1200, 990
BRASS = ramp((46, 28, 14), (98, 66, 28), (158, 116, 54), (212, 172, 92), (255, 232, 168))
SHELL = ramp((18, 4, 8), (46, 9, 15), (88, 18, 24), (138, 34, 36), (206, 92, 78))
SKINHEAD = ramp((92, 84, 80), (138, 128, 120), (178, 168, 156), (208, 198, 184), (232, 224, 212))

BONES = [
    ("world", None, (580, 952), (580, 900)),
    ("root", None, (580, 560), (580, 500)), ("chest", "root", (580, 540), (580, 390)), ("neck", "chest", (580, 366), (580, 340)),
    ("head", "neck", (580, 330), (592, 190)), ("jaw", "head", (560, 280), (600, 326)),
    ("uaL", "chest", (478, 402), (420, 510)), ("faL", "uaL", (420, 510), (330, 440)), ("haL", "faL", (330, 440), (150, 380)),
    ("uaR", "chest", (682, 402), (740, 510)), ("faR", "uaR", (740, 510), (830, 440)), ("haR", "faR", (830, 440), (1010, 380)),
    ("hA0", "head", (540, 200), (500, 260)), ("hA1", "hA0", (500, 260), (486, 340)), ("hA2", "hA1", (486, 340), (480, 420)),
    ("hB0", "head", (610, 200), (656, 256)), ("hB1", "hB0", (656, 256), (674, 336)), ("hB2", "hB1", (674, 336), (682, 416)),
    ("cyL", "world", (250, 330), (370, 330)), ("cyR", "world", (930, 330), (1050, 330)), ("hat", "world", (104, 470), (180, 470)), ("ride", "world", (1096, 474), (1180, 474)),
    ("tomL", "world", (424, 590), (424, 520)), ("tomR", "world", (736, 590), (736, 520)), ("tomM", "world", (580, 580), (580, 510)),
    ("flL", "world", (176, 760), (176, 660)), ("flR", "world", (996, 760), (996, 660)),
    ("kickL", "world", (420, 786), (420, 640)), ("kickR", "world", (742, 786), (742, 640)),
]
#: Where the sticks land, in the same units (used by the choreography, exported with the rig).
STICK_TIP = 196.0


def ell(x, y, rx, ry, rot=0.0, n=40):
    t = np.linspace(0, 2 * np.pi, n, endpoint=False)
    c, s = np.cos(rot), np.sin(rot)
    return np.stack([x + rx * np.cos(t) * c - ry * np.sin(t) * s, y + rx * np.cos(t) * s + ry * np.sin(t) * c], 1)


def stand(p, x, top, floor=952, spread=70):
    for dx in (-spread, spread * .9, spread * .15):
        p.shape(tube([(x, floor - 110), (x + dx, floor)], [5, 4.5]), METAL * .62, depth=5, ink=3.6, warm=.7)
        p.shape(tube([(x + dx - 6, floor), (x + dx + 6, floor)], 6), BLACK, depth=6, ink=3)
    p.shape(tube([(x, top), (x, floor - 90)], [4.5, 5.5]), METAL * .72, depth=5, ink=3.6, warm=.5)
    p.shape(tube([(x, (top + floor) / 2 - 20), (x, (top + floor) / 2 + 14)], 8), METAL * .5, depth=7, ink=3.2)


def cymbal(p, x, y, r, rot=0.0, ry=.20):
    with p.at(x, y, 1, rot):
        c = p.shape(ell(0, 4, r, r * ry), BRASS, depth=r * ry * .8, ink=4, warm=.5, tex=.12, key=np.array([-.2, -.8, .5]))
        for q in (.86, .72, .58, .44):
            p.line([tuple(v) for v in ell(0, 3, r * q, r * ry * q)[::5]] + [(r * q, 3)], 1.6, (70, 42, 18), .55, 0, c, (1, 1, 1))
        for a in (-2.5, -1.9, -.9, .5, 2.2):
            d = np.array([np.cos(a), np.sin(a) * ry])
            p.fill([(0, 2), tuple(d * r * 1.0 + [r * .05, 2]), tuple(d * r * 1.0 + [-r * .07, 4])], (255, 240, 190), .34, 5, c)
        p.shape([(-r * .22, 0), (-r * .12, -r * .10), (0, -r * .13), (r * .12, -r * .10), (r * .22, 0), (0, r * .05)], BRASS, depth=12, ink=3)
        p.shape(tube([(0, -r * .11), (0, -r * .20)], 5), METAL * .7, depth=5, ink=3)


def tom(p, x, y, w, h, tilt=0.0, lugs=5):
    with p.at(x, y, 1, tilt):
        c = p.shape([(-w, -h * .5, 0), (w, -h * .5, 0), (w * .98, h * .42), (w * .5, h * .56), (0, h * .60), (-w * .5, h * .56), (-w * .98, h * .42)], SHELL, depth=w * .8, ink=4.4, warm=.8, gloss=.9, tex=.10)
        for i in range(lugs):
            q = (i + .5) / lugs * 2 - 1
            lx = np.sin(q * 1.25) * w * .98
            p.shape(tube([(lx, -h * .34), (lx, h * .36)], [3.2, 4.4, 3.2]), METAL * .85, depth=4, ink=2.8, warm=.3)
        p.shape(tube([(-w * 1.03, h * .40), (-w * .5, h * .55), (0, h * .60), (w * .5, h * .55), (w * 1.03, h * .40)], 6.5), METAL, depth=6, ink=3.4, warm=.9)
        p.shape(ell(0, -h * .5, w * 1.04, w * .17), METAL, depth=6, ink=3.8, warm=.1)
        p.shape(ell(0, -h * .5 - 1, w * .95, w * .125), SKINHEAD, depth=5, ink=2.4, warm=0)


def kick(p, x, y, r):
    p.shape(ell(x, y, r * 1.03, r * 1.03), SHELL, depth=r * .16, ink=5, warm=1.0, gloss=.8)
    for i in range(10):
        a = i / 10 * 2 * np.pi + .3
        d = np.array([np.cos(a), np.sin(a)])
        p.shape(tube([tuple(np.array([x, y]) + d * r * .93), tuple(np.array([x, y]) + d * r * 1.09)], [6, 7]), METAL * .9, depth=6, ink=3.4, warm=.5)
    p.shape(ell(x, y, r * .90, r * .90), BLACK, depth=r * .12, ink=4, warm=.5, tex=.10)
    f = p.last
    # Flames and a skull on the head.
    rng = np.random.default_rng(int(x))
    for i in range(16):
        a = i / 16 * 2 * np.pi + rng.uniform(-.08, .08)
        d, n = np.array([np.cos(a), np.sin(a)]), np.array([-np.sin(a), np.cos(a)])
        c, l = np.array([x, y]) + d * r * .52, r * rng.uniform(.22, .33)
        p.fill([tuple(c - n * 15), tuple(c + d * l * .5 - n * 7 + n * 8), tuple(c + d * l) + (0,), tuple(c + d * l * .45 + n * 16), tuple(c + n * 15)], (168, 40, 24), .95, .6, f)
        p.fill([tuple(c - n * 8), tuple(c + d * l * .55 + n * 5) + (0,), tuple(c + n * 8)], (232, 128, 46), .95, .6, f)
    p.shape(ell(x, y, r * .56, r * .56), BLACK, depth=8, ink=0, warm=0, clip=f)
    with p.at(x, y + 4, r / 78):
        ink = (206, 198, 186)
        p.fill([(-30, -10), (-24, -32), (0, -42), (24, -32), (30, -10), (21, 8), (15, 24), (-15, 24), (-21, 8)], ink, 1, 0, f)
        p.fill([(10, -36), (24, -32), (30, -10), (21, 8), (15, 24), (6, 24), (14, 0)], (142, 128, 122), .8, 2, f)
        for s in (-1, 1):
            p.fill([(s * 5, -10), (s * 20, -17), (s * 21, -1), (s * 9, 3)], (16, 12, 16), 1, 0, f)
            p.fill(ell(s * 13, -7, 3.2, 3.2), (255, 120, 40), 1, .8, f)
        p.fill([(0, 0), (5, 10), (-5, 10)], (16, 12, 16), 1, 0, f)
        for i in (-9, -3, 3, 9):
            p.line([(i, 13), (i, 25)], 2.2, (16, 12, 16), 1, 0, f, (1, 1, 1))
    p.fill(ell(x - r * .42, y - r * .52, r * .34, r * .13, -.75), (190, 196, 220), .17, r * .07, f)
    for s in (-1, 1):
        p.shape(tube([(x + s * r * .80, y + r * .62), (x + s * r * 1.10, y + r * 1.02)], [5, 4]), METAL * .8, depth=5, ink=3.4, warm=.8)


def layers(k=1.0):
    make = lambda n: Part(W, H, k, n)
    out = []
    back = make("stands")
    for x, top in ((250, 336), (930, 336), (104, 480), (1096, 480)):
        stand(back, x, top)
    out.append((back, "rigid", ["world"]))
    for n, a in (("cyL", (250, 330, 132, -.10)), ("cyR", (930, 330, 132, .10)), ("ride", (1096, 474, 100, .16, .22))):
        p = make(n)
        cymbal(p, *a)
        out.append((p, "rigid", [n]))
    low, top = make("hatLow"), make("hatTop")
    with low.at(104, 486, 1, 3.14159):
        low.shape(ell(0, 0, 84, 15), BRASS * .8, depth=12, ink=4)
    cymbal(top, 104, 470, 84, -.04)
    out += [(low, "rigid", ["world"]), (top, "rigid", ["hat"])]

    mane = [make("maneL"), make("maneR")]
    mane[0].lock([(566, 176), (516, 220), (490, 300), (482, 372), (470, 450)], 40, ASH, 28, 5, 81, ink=4.4)
    mane[1].lock([(590, 176), (648, 220), (672, 300), (680, 372), (694, 450)], 40, ASH, 28, 5, 82, ink=4.4)
    out += [(mane[0], "strand", ["head", "hA0", "hA1", "hA2"]), (mane[1], "strand", ["head", "hB0", "hB1", "hB2"])]
    t = make("torso")
    t.fill([(500, 384), (660, 384), (664, 520), (640, 640), (520, 640), (496, 520)], (22, 9, 12), 1, 2)
    t.shape(tube([(580, 340), (580, 480), (580, 640)], [13, 12, 14]), BONE, depth=12, ink=4)
    for i in range(6):
        y, w = 402 + i * 28, [74, 88, 94, 92, 82, 64][i]
        for s in (-1, 1):
            t.shape(tube([(580 + s * 6, y + 4), (580 + s * w * .72, y - 6), (580 + s * w, y + 22), (580 + s * w * .62, y + 40), (580 + s * 12, y + 34)], [7, 8, 7.5, 7, 6]), BONE, depth=7, ink=3.8, warm=.5)
    t.shape(tube([(580, 404), (580, 540)], [12, 14, 9]), BONE, depth=10, ink=3.8)
    for i in range(3):
        t.shape(tube([(566, 344 + i * 15), (594, 344 + i * 15)], [8, 9, 8]), BONE, depth=8, ink=3.8)
    for s in (-1, 1):
        t.shape(tube([(580 + s * 10, 392), (580 + s * 60, 380), (580 + s * 108, 398)], [7, 7, 9]), BONE, depth=7, ink=3.8)
        x = lambda v: 580 + s * v
        c = t.shape([(x(44), 352, 0), (x(84), 368), (x(118), 396), (x(110), 450), (x(112), 640, 0), (x(48), 650, 0), (x(44), 560), (x(58), 470), (x(60), 410)], LEATHER, depth=26, ink=5, gloss=.6, warm=.4)
        t.shape([(x(42), 348, 0), (x(78), 368), (x(98), 398, 0), (x(72), 424, 0), (x(56), 410)], LEATHER, depth=12, ink=4, warm=.1)
        for y in (450, 500, 550):
            t.stud(x(60), y, 5)
    out.append((t, "chain", ["root", "chest"]))
    out += skull(k, make, (672, 172, .315), glow=(120, 220, 255), flip=True)
    helm = make("helm")
    for pts, w in (([(536, 190), (476, 186), (440, 140), (446, 78)], [20, 18, 12, 1.5]), ([(640, 190), (700, 186), (736, 140), (730, 78)], [20, 18, 12, 1.5])):
        c = helm.shape(tube(pts, w, round_ends=(True, False)), BONE * .92, depth=16, ink=4.6, warm=.4)
        for q in np.linspace(.1, .7, 6):
            i = q * 3
            a, d = np.array(pts[int(i)], float), np.array(pts[int(i) + 1], float) - pts[int(i)]
            a = a + d * (i % 1)
            n = np.array([-d[1], d[0]]) / np.linalg.norm(d)
            helm.line([tuple(a - n * 20), tuple(a + n * 20)], 2.6, INK, .55, .4, c, (1, 1, 1))
    h = helm.shape([(530, 226, 0), (528, 190), (548, 160), (588, 146), (630, 160), (650, 190), (648, 226, 0), (590, 216)], METAL * .55, depth=30, ink=5, gloss=1.1, warm=.3)
    helm.shape(tube([(526, 224), (588, 214), (652, 224)], 9.5), METAL * .72, depth=8, ink=4)
    helm.shape(tube([(588, 148), (588, 216)], [6, 9]), METAL * .72, depth=7, ink=4)
    for x in (542, 564, 612, 634):
        helm.stud(x, 219, 4.4)
    out.append((helm, "rigid", ["head"]))
    for name, s in (("L", -1), ("R", 1)):
        p = make("arm" + name)
        sh, el, wr = (580 + s * 102, 402), (580 + s * 160, 510), (580 + s * 250, 440)
        bone_limb(p, sh, el, 11.5)
        n = np.array([4.0 * s, 8.0])
        bone_limb(p, tuple(np.array(el) + n), tuple(np.array(wr) + n), 6.8, 1.5)
        bone_limb(p, tuple(np.array(el) - n * .8), tuple(np.array(wr) - n * .8), 8, 1.5)
        a, w = np.array(el, float), np.array(wr, float)
        cuff(p, tuple(a + (w - a) * .54), tuple(a + (w - a) * .97), 23, 20, studs=3, r=5, ink=4.4)
        q = make("stick" + name)
        ang = np.arctan2(wr[1] - el[1], wr[0] - el[0])
        # The stick leaves the fist straight ahead: tip at STICK_TIP units along the hand.
        with q.at(wr[0], wr[1], 1.0, ang):
            if s < 0:
                q.m = q.m @ np.diag([1.0, -1.0, 1.0])
            wood = ramp((70, 40, 20), (122, 78, 42), (178, 126, 74), (222, 178, 118), (250, 222, 170))
            q.shape(tube([(-26, 6), (60, 2), (178, 0)], [7, 7, 4.6]), wood, depth=6, ink=3.8, warm=.4)
            q.shape(ell(186, 0, 12, 7.5), wood, depth=6, ink=3.4)
            hand(q, "fist", BONE, None, None, 9.5, 4)
        out += [(p, "chain", ["ua" + name, "fa" + name]), (q, "rigid", ["ha" + name])]
        g = make("pad" + name)
        pads(g, 580 + s * 104, 396, s, 46)
        out.append((g, "blend", ["chest", "ua" + name]))
    for n, a in (("tomM", (580, 572, 72, 104)), ("tomL", (424, 588, 78, 116, -.07)), ("tomR", (736, 588, 78, 116, .07))):
        p = make(n)
        tom(p, *a)
        out.append((p, "rigid", [n]))
    for n, x in (("flL", 176), ("flR", 996)):
        p = make(n)
        for dx in (-78, 0, 78):
            p.shape(tube([(x + dx, 700), (x + dx, 950)], 5), METAL * .7, depth=5, ink=3.6, warm=.8)
        tom(p, x, 768, 104, 232, 0, 5)
        out.append((p, "rigid", [n]))
    for n, x in (("kickL", 420), ("kickR", 742)):
        p = make(n)
        kick(p, x, 792, 152)
        out.append((p, "rigid", [n]))
    return out


if __name__ == "__main__":
    import sys

    from paint import compose, save
    save(sys.argv[1], compose([l[0] for l in layers()], scale=1.0))
