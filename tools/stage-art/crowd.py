"""The pit: five fans sharing one skeleton. Three-quarter view facing left, ~900 units tall."""
import numpy as np

import face
from kit import boot, cuff, hand
from paint import CLOTH, INK, LEATHER, METAL, SKIN, Part, brush, ramp, tube

W, H = 1000, 1010
BONE = ramp((58, 42, 40), (112, 88, 74), (170, 146, 118), (212, 192, 160), (240, 228, 202))
HIDE = ramp((26, 9, 15), (54, 18, 24), (90, 32, 36), (130, 56, 52), (188, 108, 84))
HORN = ramp((24, 18, 20), (52, 42, 42), (92, 78, 72), (142, 126, 112), (200, 186, 166))
TAN = ramp((70, 34, 30), (120, 66, 52), (172, 110, 84), (208, 148, 116), (238, 192, 158))
JEANS = ramp((12, 14, 20), (24, 28, 39), (41, 48, 64), (66, 76, 98), (104, 116, 140))
BLACK = ramp((9, 9, 11), (18, 18, 22), (32, 32, 38), (54, 54, 63), (88, 88, 100))
GINGER = ramp((40, 12, 8), (84, 28, 14), (138, 54, 24), (190, 90, 42), (236, 150, 84))
BROWN = ramp((16, 9, 8), (34, 20, 16), (62, 38, 28), (100, 66, 46), (152, 108, 76))
ASH = ramp((14, 12, 14), (30, 26, 29), (54, 48, 52), (92, 84, 88), (150, 142, 144))
CRIMSON = ramp((40, 4, 10), (88, 10, 20), (146, 22, 32), (196, 48, 48), (244, 116, 96))

BONES = [
    ("root", None, (500, 520), (500, 470)), ("chest", "root", (500, 450), (496, 290)), ("neck", "chest", (492, 262), (488, 236)),
    ("head", "neck", (488, 226), (478, 90)), ("jaw", "head", (512, 180), (470, 224)),
    ("uaL", "chest", (404, 300), (306, 356)), ("faL", "uaL", (306, 356), (232, 262)), ("hhL", "faL", (232, 262), (190, 200)), ("hfL", "faL", (232, 262), (200, 220)),
    ("uaR", "chest", (598, 300), (696, 356)), ("faR", "uaR", (696, 356), (770, 262)), ("hhR", "faR", (770, 262), (812, 200)), ("hfR", "faR", (770, 262), (800, 220)),
    ("thL", "root", (454, 530), (404, 722)), ("shL", "thL", (404, 722), (386, 892)), ("ftL", "shL", (386, 892), (330, 955)),
    ("thR", "root", (546, 530), (600, 722)), ("shR", "thR", (600, 722), (622, 892)), ("ftR", "shR", (622, 892), (670, 955)),
    ("hA0", "head", (520, 110), (570, 160)), ("hA1", "hA0", (570, 160), (596, 240)), ("hA2", "hA1", (596, 240), (604, 330)),
    ("hB0", "head", (440, 120), (420, 180)), ("hB1", "hB0", (420, 180), (414, 250)), ("hB2", "hB1", (414, 250), (416, 320)),
]


def skull(k, make, at, jaw_bone="jaw", glow=(255, 150, 40), flip=False):
    """Three-quarter skull in a 400 x 520 frame, lower jaw as its own layer."""
    hx, hy, hs = at
    j = make("jawbone")
    with j.at(hx, hy, hs, 0, flip):
        j.fill([(120, 360), (230, 360), (300, 330), (300, 420), (190, 450), (120, 430)], (20, 6, 8))
        j.shape([(104, 424), (120, 414), (200, 420), (262, 392), (300, 320), (330, 312), (334, 360), (300, 440), (232, 498), (160, 508), (118, 480)], BONE, depth=30, ink=11, warm=0.8)
        for i, x in enumerate((116, 138, 161, 185, 208, 230)):
            j.shape([(x - 10, 396 + i * .5 - max(i - 3, 0) * 7), (x + 9, 396 - max(i - 3, 0) * 9), (x + 9, 428 - max(i - 3, 0) * 9), (x - 9, 430 - max(i - 3, 0) * 6)], BONE, depth=9, ink=5, warm=0, lift=0.15)
        j.line([(130, 456), (170, 470), (210, 462)], 6, (70, 50, 44), 0.7, 2)
    h = make("skull")
    with h.at(hx, hy, hs, 0, flip):
        s = h.shape([(96, 120), (72, 190), (78, 250), (70, 292), (84, 330), (104, 346), (108, 392), (180, 396), (236, 376), (262, 340), (322, 330), (366, 270), (384, 180), (346, 70), (240, 12), (150, 42)],
                    BONE, depth=92, ink=11, warm=0.35, lift=0.05, tex=0.09)
        h.fill([(300, 320), (330, 240), (380, 190), (370, 290), (330, 340)], (70, 46, 42), 0.55, 14, s)
        h.fill([(250, 336), (270, 300), (320, 300), (300, 334)], (60, 38, 34), 0.6, 9, s)
        for pts, c, r in (([(160, 226), (200, 206), (250, 212), (270, 250), (248, 296), (200, 306), (164, 276)], (212, 262), 13),
                          ([(80, 238), (104, 216), (132, 226), (138, 262), (124, 296), (94, 292)], (112, 262), 11)):
            e = h.fill(pts, (18, 7, 9))
            h.line([tuple(p) for p in pts[:4]], 8, INK, 1, 0, None, (.5, 1, .5))
            t = np.linspace(0, 2 * np.pi, 20, endpoint=False)
            for q, a, b in ((r * 2.6, .55, 9), (r, 1, 2), (r * .5, 1, 0)):
                h.fill(np.stack([c[0] + q * np.cos(t), c[1] + q * np.sin(t)], 1), glow if q >= r else (255, 236, 170), a, b, e)
        h.fill([(130, 306), (146, 300), (158, 340), (142, 344), (132, 336), (120, 344), (116, 332)], (18, 7, 9))
        for i, x in enumerate((112, 134, 158, 182, 206, 228)):
            y = 376 - max(i - 3, 0) * 6
            h.shape([(x - 10, y), (x + 10, y - 1), (x + 9, y + 32), (x - 8, y + 33)], BONE, depth=9, ink=5, warm=0, lift=0.18)
        h.line([(300, 90), (282, 130), (300, 160), (286, 190)], 6, (60, 40, 38), 0.85)
        h.line([(150, 196), (190, 180), (240, 186)], 7, (90, 66, 56), 0.7, 3, s)
        h.line([(150, 176), (190, 158), (250, 166)], 12, (250, 240, 214), 0.45, 5, s)
    return [(j, "rigid", [jaw_bone]), (h, "rigid", ["head"])]


def bone_limb(p, a, b, r=9, knob=1.7):
    """A long bone with knuckle ends."""
    p.shape(tube([a, b], [(0, r * knob), (.10, r * knob * .9), (.24, r), (.5, r * .82), (.76, r), (.90, r * knob * .9), (1, r * knob)]), BONE, depth=r * 1.1, ink=3.6, warm=0.6)


def ribs(k, make, deep=True):
    p = make("ribs")
    p.fill([(420, 280), (590, 280), (596, 400), (560, 452), (440, 452), (410, 400)], (22, 9, 12), 1, 2)
    p.shape(tube([(500, 270), (497, 380), (500, 500)], [13, 11, 14]), BONE, depth=12, ink=3.4, warm=0.2)
    for i in range(6):
        y = 292 + i * 27
        w = [70, 84, 90, 88, 78, 60][i]
        for s in (-1, 1):
            p.shape(tube([(498 + s * 6, y + 4), (498 + s * w * .72, y - 6), (498 + s * w, y + 22), (498 + s * w * .62, y + 40), (498 + s * 12, y + 34)], [6.5, 7.5, 7, 6.5, 6]), BONE, depth=7, ink=3.2, warm=0.5)
    p.shape(tube([(496, 296), (494, 420)], [11, 13, 8]), BONE, depth=10, ink=3.2)
    for s in (-1, 1):
        p.shape(tube([(498 + s * 8, 280), (498 + s * 60, 270), (498 + s * 104, 288)], [7, 6, 8]), BONE, depth=7, ink=3.2)
    return (p, "chain", ["root", "chest"])


def pads(p, x, y, s, r=44, mat=LEATHER, spikes=3):
    """Spiked shoulder pad that hides the joint."""
    for i in range(spikes):
        a = -1.57 + s * (0.15 + i * 0.52)
        c, n = np.array([np.cos(a), np.sin(a)]), np.array([-np.sin(a), np.cos(a)])
        o = np.array([x, y + 4]) + c * r * .74
        p.shape([tuple(o - n * 9) + (0,), tuple(o + c * 38) + (0,), tuple(o + n * 9) + (0,)], METAL, depth=9, ink=3.2, smooth=False, warm=0.4)
    p.shape([(x - r * .95, y + r * .55, 0), (x - r, y - r * .1), (x - r * .55, y - r * .78), (x + r * .1, y - r * .9), (x + r * .72, y - r * .62), (x + r, y), (x + r * .92, y + r * .6, 0), (x, y + r * .30)], mat, depth=24, ink=3.8, gloss=1.0, warm=0.4)
    p.line([(x - r * .9, y + r * .28), (x, y + r * .02), (x + r * .9, y + r * .32)], 2.4, (110, 114, 132), 0.7)


class Fan:
    def __init__(self, k, spec):
        self.k, self.s = k, spec
        self.out = []

    def make(self, name):
        return Part(W, H, self.k, name)

    def add(self, *items):
        self.out += items

    def legs(self):
        s = self.s
        mat, bm = s.get("pants", JEANS), s.get("boots", LEATHER)
        b = s.get("bulk", 1.0)
        for name, sgn in (("R", 1), ("L", -1)):
            p = self.make("leg" + name)
            hip, knee, ank = (500 + sgn * 45, 530), (500 + sgn * (100 if sgn > 0 else 96), 722), (500 + sgn * (122 if sgn > 0 else 114), 892)
            mid = ((hip[0] + knee[0]) / 2 + sgn * 6, 626)
            shin = ((knee[0] + ank[0]) / 2 + sgn * 2, 806)
            out_, in_ = [52 * b, 54 * b, 39 * b, 37 * b, 29 * b], [54 * b, 46 * b, 37 * b, 34 * b, 29 * b]
            c = p.shape(tube([hip, mid, knee, shin, ank], in_ if sgn > 0 else out_, out_ if sgn > 0 else in_), mat, depth=32, ink=4.6, warm=0.8, gloss=0.5 if mat is LEATHER else 0, tex=0.12)
            p.fold([(knee[0] - 34, knee[1] + 12), (knee[0], knee[1] + 22), (knee[0] + 34, knee[1] + 10)], 5.5, c)
            p.fold([(knee[0] - 30, knee[1] - 28), (knee[0], knee[1] - 18), (knee[0] + 30, knee[1] - 30)], 4.6, c, .6, .22)
            p.fold([(hip[0] - sgn * 40, 590), (hip[0], 604), (hip[0] + sgn * 40, 586)], 5, c, .55, .2)
            p.line([(hip[0] + sgn * 20, 560), (knee[0] + sgn * 20, 720), (ank[0] + sgn * 16, 860)], 2.6, clip=c, alpha=0.7, taper=(1, 1, 1))
            flesh = s["flesh"]
            for y, w in ((knee[1] - 14, 22), (knee[1] + 2, 27)) if (sgn < 0) == s.get("rip_left", True) else ((knee[1] - 112, 20),):
                p.shape([(knee[0] - w, y, 0), (knee[0], y - 6), (knee[0] + w, y + 1, 0), (knee[0], y + 6)], flesh, depth=6, ink=2.2, warm=0.2, clip=c)
            t = -1 if sgn < 0 else 1
            boot(p, (shin[0], 812), (ank[0], 898), ank[0] - t * 32, ank[0] + t * 74, 966, (43, 35), bm, laces=5, side=t, ink=4.6, strap=s.get("strap", True))
            self.add((p, "chain", ["th" + name, "sh" + name, "ft" + name]))

    def hips(self):
        mat = self.s.get("pants", JEANS)
        p = self.make("hips")
        c = p.shape([(424, 486), (500, 496), (576, 486), (594, 530), (598, 580), (590, 650), (524, 650), (501, 600), (478, 650), (410, 650), (402, 580), (406, 530)], mat, depth=36, ink=4.6, warm=0.0, tex=0.12)
        p.line([(500, 506), (502, 560), (500, 600)], 3, clip=c)
        for sg in (-1, 1):
            p.fold([(500 + sg * 78, 556), (500 + sg * 44, 566), (500 + sg * 12, 590)], 5, c, .6, .2)
        b = p.shape(tube([(414, 498), (500, 512), (586, 498)], 15, round_ends=(False, False)), LEATHER, depth=12, ink=4, gloss=0.8, warm=0.2)
        for x in (430, 450, 550, 570):
            p.stud(x, 512 - (x - 500) ** 2 / 530, 4.6)
        p.shape([(476, 494, 0), (522, 495, 0), (522, 530, 0), (476, 529, 0)], METAL, depth=7, ink=3.6, warm=0.1)
        p.fill([(485, 503, 0), (513, 503, 0), (513, 521, 0), (485, 521, 0)], (22, 20, 24))
        p.fade(560, 622)
        self.add((p, "rigid", ["root"]))
        if self.s.get("chain"):
            q = self.make("chain")
            q.chain([(560, 512), (576, 588), (612, 600), (614, 520)], 6.5)
            self.add((q, "rigid", ["root"]))

    def torso(self):
        s = self.s
        kind = s["top"]
        b = s.get("bulk", 1.0)
        X = lambda x: 500 + (x - 500) * b
        if kind == "ribs":
            self.add(ribs(self.k, self.make))
        else:
            p = self.make("torso")
            out = [(X(456), 250), (X(404), 278), (X(394), 330), (X(406), 400), (X(418), 460), (X(414), 516), (500, 526), (X(586), 516), (X(582), 460), (X(594), 400), (X(606), 330), (X(596), 278), (X(544), 250), (500, 244)]
            c = p.shape(out, s["flesh"] if kind == "bare" else s.get("tee", BLACK), depth=56, ink=4.6, warm=0.3, tex=0.10)
            if kind == "bare":
                f = [(120, 60, 50), (60, 14, 16)][s["flesh"] is HIDE]
                for sg in (-1, 1):
                    p.line([(500 + sg * 6, 352), (500 + sg * 48, 368), (500 + sg * 84, 346)], 7, f, .8, 2, c)
                    p.fill([(500 + sg * 16, 300), (500 + sg * 60, 288), (500 + sg * 80, 320), (500 + sg * 44, 346), (500 + sg * 12, 338)], tuple(s["flesh"][3] * 255), .45, 9, c)
                    for y in (392, 424, 456):
                        p.line([(500 + sg * 6, y), (500 + sg * 34, y + 4), (500 + sg * 44, y - 12)], 5, f, .65, 1.8, c)
                p.line([(500, 290), (499, 400), (500, 500)], 6, f, .7, 2, c)
            else:
                self.crest(p, 497, 372, c, s.get("print", (178, 60, 40)))
                p.fold([(420, 440), (456, 430), (482, 444)], 5, c, .6, .2)
                p.fold([(584, 432), (548, 444), (516, 436)], 5, c, .6, .2)
                p.fold([(422, 490), (460, 480), (500, 492)], 5, c, .55, .2)
            self.add((p, "chain", ["root", "chest"]))
        if s.get("vest") is not None:
            v = s["vest"]
            p = self.make("vest")
            for sg in (-1, 1):
                f = lambda x: 500 + sg * (x - 500) * b
                c = p.shape([(f(540), 240, 0), (f(576), 254), (f(612), 284), (f(606), 330), (f(604), 390), (f(610), 482, 0), (f(560), 494), (f(538), 490, 0), (f(534), 420), (f(548), 350), (f(552), 296)], v, depth=26, ink=4.6, warm=0.6, gloss=0.5 if v is LEATHER else 0.0, tex=0.12)
                p.shape([(f(538), 236, 0), (f(572), 254), (f(592), 282, 0), (f(566), 306, 0), (f(550), 296)], v, depth=12, ink=3.6, warm=0.1)
                p.line([(f(556), 480), (f(604), 472)], 2.6, clip=c, alpha=.8, taper=(1, 1, 1))
                p.stud(f(545), 446, 4)
                p.stud(f(550), 380, 4)
                # Patches and pins.
                col = [(150, 40, 34), (188, 176, 150)][sg > 0]
                p.fill([(f(566), 344, 0), (f(598), 340, 0), (f(599), 372, 0), (f(567), 376, 0)], INK)
                p.fill([(f(569), 347, 0), (f(595), 343, 0), (f(596), 369, 0), (f(570), 373, 0)], col, .85)
                p.line([(f(574), 366), (f(582), 350), (f(591), 364)], 4, INK, .9)
                p.stud(f(578), 326, 5)
                if v is JEANS:
                    p.line([(f(560), 408), (f(602), 404)], 2, (130, 142, 168), .6, 0, c, (1, 1, 1))
            self.add((p, "chain", ["root", "chest"]))

    def crest(self, p, x, y, clip, col):
        with p.at(x, y, 1.15):
            p.fill([(-30, -14), (-22, -38), (0, -46), (22, -38), (30, -14), (20, 8), (14, 22), (-14, 22), (-20, 8)], (196, 190, 184), .85, .5, clip)
            for s in (-1, 1):
                p.fill([(s * 5, -12), (s * 20, -18), (s * 20, -2), (s * 9, 2)], (18, 16, 20), 1, 0, clip)
                p.line([(s * 34, -30), (s * 56, -44), (s * 60, -66)], 8, col, .95, 0, clip)
            p.fill([(0, -2), (5, 8), (-5, 8)], (18, 16, 20), 1, 0, clip)
            for i in (-8, 0, 8):
                p.line([(i, 11), (i, 22)], 2.4, (18, 16, 20), 1, 0, clip, (1, 1, 1))
            p.line([(-50, 40), (0, 34), (50, 40)], 9, col, .95, 0, clip, (.4, 1, .4))

    def arms(self):
        s = self.s
        b = s.get("bulk", 1.0)
        fl = s["flesh"]
        for name, sg in (("L", -1), ("R", 1)):
            p = self.make("arm" + name)
            sh, el, wr = (500 + sg * 98, 300), (500 + sg * 196, 356), (500 + sg * 270, 262)
            if fl is BONE:
                bone_limb(p, sh, el, 11)
                n = np.array([7.0 * sg, 6.0])
                bone_limb(p, tuple(np.array(el) + n), tuple(np.array(wr) + n), 6.5, 1.5)
                bone_limb(p, tuple(np.array(el) - n * .8), tuple(np.array(wr) - n * .8), 7.5, 1.5)
            else:
                lo = [(0, 34 * b), (.2, 31 * b), (.42, 22 * b), (.52, 21 * b), (.66, 24 * b), (.84, 19 * b), (1, 15 * b)]
                up = [(0, 34 * b), (.18, 33 * b), (.36, 25 * b), (.5, 17 * b), (.64, 21 * b), (.84, 17 * b), (1, 15 * b)]
                c = p.shape(tube([sh, ((sh[0] + el[0]) / 2, 334), el, ((el[0] + wr[0]) / 2 + sg * 5, 314), wr], up if sg > 0 else lo, lo if sg > 0 else up), fl, depth=26, ink=4.6, warm=0.8)
                p.fold([(500 + sg * 128, 306), (500 + sg * 150, 322), (500 + sg * 172, 328)], 4.6, c, .4, .2, 1, tuple(fl[4] * 255))
                p.fold([(500 + sg * 210, 338), (500 + sg * 204, 326), (500 + sg * 194, 320)], 4, c, .45, .15, 1, tuple(fl[4] * 255))
                if s.get("sleeve") is not None:
                    q = p.shape(tube([(500 + sg * 88, 294), (500 + sg * 130, 318), (500 + sg * 158, 336)], [40 * b, 37 * b, 35 * b], round_ends=(True, False)), s["sleeve"], depth=26, ink=4.6, warm=0.4, tex=.1)
                    p.fold([(500 + sg * 120, 296), (500 + sg * 132, 318), (500 + sg * 128, 344)], 4.6, q, .5, .2)
            a, w = np.array(el, float), np.array(wr, float)
            r = (22 if fl is BONE else 21 * b)
            cuff(p, tuple(a + (w - a) * .56), tuple(a + (w - a) * .98), r, r * .86, studs=3, r=4.6, ink=4)
            items = [(p, "chain", ["ua" + name, "fa" + name])]
            for kind, bone in (("horns", "hh"), ("fist", "hf")):
                h = self.make(kind + name)
                ang = np.arctan2(wr[1] - el[1], wr[0] - el[0])
                with h.at(wr[0], wr[1], 1.12 * b ** .5, ang):
                    with h.at(0, 0, 1, 0, False):
                        if sg < 0:
                            h.m = h.m @ np.diag([1.0, -1.0, 1.0])
                        hand(h, kind, fl, s.get("glove"), s.get("nail"), 9.4, 3.8)
                items.append((h, "rigid", [bone + name]))
            self.add(*items)
        if s.get("pads"):
            for name, sg in (("L", -1), ("R", 1)):
                p = self.make("pad" + name)
                pads(p, 500 + sg * 100 * b, 294, sg, 46 * b)
                self.add((p, "blend", ["chest", "ua" + name]))

    def neck(self):
        fl = self.s["flesh"]
        p = self.make("neck")
        if fl is BONE:
            for i in range(4):
                p.shape(tube([(476, 216 + i * 15), (506, 218 + i * 15)], [8, 9, 8]), BONE, depth=8, ink=3.4)
        else:
            b = self.s.get("bulk", 1.0)
            p.shape(tube([(472, 184), (486, 236), (498, 284)], [24 * b, 28 * b, 48 * b], [27 * b, 33 * b, 50 * b], round_ends=(False, False)), fl, depth=28, ink=4.2, warm=0.1, top=(200, 248, .45))
            p.fade(250, 276)
        self.add((p, "chain", ["chest", "neck"]))


HEAD = (404, 62, 0.318)


def fan_bones(k):
    f = Fan(k, dict(flesh=BONE, top="ribs", vest=JEANS, pants=BLACK, pads=True, chain=True, boots=LEATHER))
    f.legs(); f.torso(); f.hips(); f.neck(); f.arms()
    back = f.make("mane")
    back.lock([(490, 84), (560, 120), (598, 200), (612, 290), (606, 360)], 36, ASH, 22, 4, 21, ink=4)
    f.out.insert(0, (back, "strand", ["head", "hA0", "hA1", "hA2"]))
    f.add(*skull(k, f.make, HEAD))
    top = f.make("mohawk")
    for i, (x, y, a, l) in enumerate([(440, 92, -2.25, 62), (462, 74, -1.95, 82), (488, 66, -1.62, 92), (514, 70, -1.25, 88), (534, 84, -0.9, 76), (546, 104, -.55, 64)]):
        d = np.array([np.cos(a), np.sin(a)])
        top.lock([(x, y + 6), tuple(np.array([x, y]) + d * l * .5), tuple(np.array([x, y]) + d * l + np.array([10, 0]))], 14, CRIMSON, 9, 2, 40 + i, ink=3.6, root=.8)
    f.add((top, "rigid", ["head"]))
    return f.out


def demon_head(f):
    hx, hy, hs = HEAD
    j = f.make("jaw")
    with j.at(hx, hy, hs):
        j.fill([(104, 380), (232, 372), (300, 350), (290, 440), (190, 470), (116, 440)], (24, 4, 6))
        j.shape([(100, 436), (128, 424), (200, 430), (270, 400), (318, 330), (344, 330), (338, 390), (300, 462), (230, 508), (186, 520), (160, 560, 0), (138, 512), (108, 484)], HIDE, depth=40, ink=12, warm=0.9)
        for x, y, h_ in ((126, 432, 34), (158, 434, 22), (190, 434, 22), (224, 424, 38)):
            j.shape([(x - 11, y, 0), (x, y - h_, 0), (x + 11, y, 0)], BONE, depth=8, ink=5, smooth=False, warm=0)
        for i, x in enumerate((140, 160, 182)):
            j.lock([(x, 508), (x - 6, 540), (x - 14 + i * 6, 580)], 11, ASH, 5, 2, 60 + i, ink=5, root=.8)
    h = f.make("head")
    with h.at(hx, hy, hs):
        h.shape([(320, 262), (372, 214), (438, 176, 0), (420, 250), (376, 306), (330, 330)], HIDE, depth=22, ink=11, warm=.4)
        s = h.shape([(110, 110), (72, 176), (60, 226), (84, 262), (74, 312), (62, 346), (84, 372), (98, 408), (160, 404), (232, 392), (286, 372), (326, 330), (348, 262), (346, 160), (296, 70), (196, 40)],
                    HIDE, depth=84, ink=12, warm=.4, tex=.08, lift=.04)
        h.fill([(270, 380), (300, 280), (350, 200), (352, 320), (310, 380)], (40, 6, 12), .5, 16, s)
        for pts, c in (([(150, 262), (188, 238), (250, 232), (272, 246), (236, 276), (186, 284)], (212, 258)), ([(76, 262), (100, 244), (126, 250), (132, 268), (110, 282), (86, 280)], (106, 264))):
            h.fill(pts, (22, 4, 6), .95, 5, s)
            q = [(c[0] + (x - c[0]) * .66, c[1] + (y - c[1]) * .52) for x, y in pts]
            h.fill(q, (255, 120, 20), .8, 7)
            h.fill(q, (255, 206, 84))
        h.line([(140, 256), (190, 214), (252, 196), (306, 214)], 34, tuple(HIDE[1] * 255), 1, 1, s, (.9, 1, .2))
        h.line([(140, 240), (190, 202), (250, 184), (300, 200)], 10, tuple(HIDE[4] * 255), .55, 3, s)
        h.line([(140, 262), (192, 232), (256, 216), (306, 230)], 11, INK, 1, 0, s, (.9, 1, .2))
        h.line([(136, 262), (112, 226), (88, 212), (66, 222)], 24, tuple(HIDE[1] * 255), 1, 1, s, (.9, 1, .4))
        h.line([(136, 266), (112, 238), (90, 228), (68, 236)], 9, INK, 1, 0, s, (.9, 1, .4))
        h.line([(148, 246), (124, 300), (96, 330), (104, 350), (128, 346)], 9, INK, .95, 0, None, (.3, .8, .7))
        h.fill([(124, 340), (142, 330), (156, 344), (140, 352)], (20, 4, 6))
        h.line([(166, 326), (196, 356), (206, 392)], 9, (54, 10, 14), .85, 2, s)
        for x, y, h_ in ((112, 396, 44), (144, 398, 24), (174, 398, 24), (208, 392, 48)):
            h.shape([(x - 12, y - 6, 0), (x + 1, y + h_, 0), (x + 13, y - 7, 0)], BONE, depth=8, ink=5, smooth=False, warm=0, lift=.1)
    horns = f.make("horns")
    with horns.at(hx, hy, hs):
        for pts, w in (([(300, 92), (380, 60), (430, -20), (404, -120)], [40, 38, 26, 2]), ([(128, 84), (64, 40), (34, -34), (66, -118)], [34, 32, 22, 2])):
            c = horns.shape(tube(pts, w, round_ends=(True, False)), HORN, depth=34, ink=12, warm=.3)
            line = np.array(pts, float)
            for t in np.linspace(.10, .82, 8):
                i = t * (len(pts) - 1)
                a = line[int(i)] + (line[int(i) + 1] - line[int(i)]) * (i % 1)
                d = line[int(i) + 1] - line[int(i)]
                n = np.array([-d[1], d[0]]) / np.linalg.norm(d)
                horns.line([tuple(a - n * 44), tuple(a + d * .07), tuple(a + n * 44)], 6, INK, .6, 1, c, (1, 1, 1))
    f.add((j, "rigid", ["jaw"]), (h, "rigid", ["head"]), (horns, "rigid", ["head"]))


def fan_demon(k):
    f = Fan(k, dict(flesh=HIDE, top="bare", vest=LEATHER, pants=LEATHER, bulk=1.10, chain=True, nail=(20, 14, 16), rip_left=False))
    f.legs(); f.torso(); f.hips(); f.neck(); f.arms()
    demon_head(f)
    return f.out


def fan_viking(k):
    f = Fan(k, dict(flesh=TAN, top="tee", tee=BLACK, sleeve=BLACK, vest=LEATHER, pants=JEANS, bulk=1.08, print=(170, 150, 60), boots=ramp((14, 9, 8), (28, 18, 15), (46, 31, 25), (76, 54, 42), (124, 96, 76))))
    f.legs(); f.torso(); f.hips(); f.neck(); f.arms()
    back = f.make("mane")
    back.lock([(500, 84), (560, 130), (592, 210), (600, 290), (590, 372)], 40, GINGER, 26, 5, 31, ink=4)
    f.out.insert(0, (back, "strand", ["head", "hA0", "hA1", "hA2"]))
    hx, hy, hs = HEAD
    h = f.make("head")
    with h.at(hx, hy, hs):
        s = h.shape([(98, 110), (78, 196), (88, 246), (74, 300), (88, 366), (120, 440), (200, 480), (280, 440), (330, 372), (348, 280), (346, 180), (300, 80), (190, 50)], TAN, depth=90, ink=12, warm=.3, lift=.05)
        h.fill([(300, 240), (270, 340), (250, 420), (350, 380), (356, 230)], (110, 52, 44), .45, 18, s)
        for pts, c in (([(176, 264), (204, 250), (250, 250), (276, 266), (240, 282), (200, 282)], (222, 266)), ([(90, 264), (108, 252), (130, 254), (138, 268), (118, 280), (98, 278)], (110, 266))):
            h.fill([(c[0] + (x - c[0]) * 1.3, c[1] + (y - c[1]) * 1.7) for x, y in pts], (70, 32, 30), .6, 9, s)
            h.fill(pts, (232, 222, 212))
            t = np.linspace(0, 2 * np.pi, 16, endpoint=False)
            h.fill(np.stack([c[0] + 13 * np.cos(t), c[1] + 13 * np.sin(t)], 1), (22, 16, 18))
            h.line([pts[0], pts[1], pts[2], pts[3]], 9, INK, 1)
        h.line([(166, 244), (206, 218), (252, 214), (302, 236)], 26, tuple(GINGER[1] * 255), 1, 0, None, (.8, 1, .3))
        h.line([(136, 244), (112, 222), (92, 218), (78, 234)], 22, tuple(GINGER[1] * 255), 1, 0, None, (.8, 1, .3))
        h.shape([(140, 240), (122, 296), (94, 336), (104, 360), (138, 362), (168, 354), (174, 326), (164, 290), (164, 246)], TAN, depth=26, ink=0, warm=.2, lift=.08)
        h.line([(140, 240), (120, 296), (94, 332), (102, 356), (124, 360)], 9, INK, .95, 0, None, (.3, .8, .7))
        h.line([(140, 358), (156, 348), (172, 354)], 9, INK, .9)
        cap = h.shape([(70, 196), (72, 120), (120, 48), (210, 4), (310, 26), (384, 110), (400, 220), (372, 330), (346, 320), (344, 236), (300, 170), (200, 150)], GINGER, depth=40, ink=12, warm=.1, tex=.1)
        for i in range(16):
            t = i / 15
            h.line([(190 + t * 40, 20), (120 + t * 180, 80 + t * 20), (84 + t * 300, 150 + t * 120)], 7, tuple(GINGER[1 if i % 2 else 3] * 255), .8, 0, cap)
        band = h.shape(tube([(72, 196), (190, 142), (320, 168), (394, 226)], 21, round_ends=(False, False)), CRIMSON * .8, depth=18, ink=9)
        for x, y in ((110, 178), (160, 156), (216, 148), (272, 154), (326, 172)):
            h.stud(x, y, 9)
    f.add((h, "rigid", ["head"]))
    m = f.make("mouth")
    with m.at(hx, hy, hs):
        m.fill([(96, 392), (150, 378), (214, 392), (206, 450), (150, 466), (108, 444)], (26, 5, 8))
        m.fill([(104, 396), (150, 386), (206, 396), (200, 412), (150, 406), (110, 412)], (232, 224, 212))
    f.add((m, "rigid", ["head"]))
    b = f.make("beard")
    with b.at(hx, hy, hs):
        b.lock([(150, 440), (146, 540), (150, 640), (140, 740)], 78, GINGER, 26, 5, 33, ink=11, root=.9, spread=.35)
        b.lock([(262, 400), (240, 500), (214, 590), (190, 680)], 48, GINGER, 14, 3, 35, ink=11, root=.8, spread=.3)
        b.lock([(104, 420), (104, 500), (112, 580)], 30, GINGER, 9, 2, 36, ink=11, root=.8, spread=.3)
    mu = f.make("moustache")
    with mu.at(hx, hy, hs):
        mu.lock([(140, 368), (190, 372), (234, 410), (250, 470)], 24, GINGER, 9, 2, 37, ink=9, root=.7)
        mu.lock([(144, 368), (108, 376), (90, 412), (88, 466)], 20, GINGER, 9, 2, 38, ink=9, root=.7)
    f.add((b, "rigid", ["jaw"]), (mu, "rigid", ["head"]))
    return f.out


def fan_punk(k):
    f = Fan(k, dict(flesh=SKIN, top="tee", tee=BLACK, vest=JEANS, pants=LEATHER, bulk=.86, nail=(120, 16, 30), print=(200, 50, 70), chain=True, glove=LEATHER))
    f.legs(); f.torso(); f.hips(); f.neck(); f.arms()
    save = face.HX, face.HY, face.HS, face.W, face.H
    face.HX, face.HY, face.HS, face.W, face.H = HEAD[0] + 6, HEAD[1] + 4, .302, W, H
    parts = face.head(k)
    face.HX, face.HY, face.HS, face.W, face.H = save
    keep = {"head": "chain", "nose": "rigid", "eyesOpen": "rigid", "brows": "rigid", "mouthOpen": "rigid"}
    back = f.make("tail")
    back.lock([(520, 90), (580, 104), (622, 160), (640, 240), (626, 320)], 34, CRIMSON, 24, 5, 51, ink=4)
    f.out.insert(0, (back, "strand", ["head", "hA0", "hA1", "hA2"]))
    for p, kind, _ in parts:
        if p.name in keep:
            f.add((p, "chain", ["head", "jaw"]) if p.name == "head" else (p, "rigid", ["head" if p.name != "mouthOpen" else "jaw"]))
    hx, hy, hs = HEAD
    c = f.make("cap")
    with c.at(hx, hy, hs):
        # Shaved sides, long red top.
        s = c.shape([(236, 60), (300, 110), (330, 200), (344, 300), (372, 330), (404, 270), (404, 170), (366, 70), (300, 26)], BLACK * .9, depth=34, ink=11, warm=.1, tex=.2)
        c.lock([(300, 40), (210, -10), (120, 20), (68, 110), (56, 226)], 40, CRIMSON, 20, 4, 53, ink=10, root=.8, spread=.7)
        c.lock([(250, 34), (300, -8), (370, 30), (420, 110)], 40, CRIMSON, 16, 4, 54, ink=10, root=.9, spread=.6)
    f.add((c, "rigid", ["head"]))
    return f.out


def fan_mane(k):
    """Seen from behind: vest with a back patch and a lot of hair."""
    f = Fan(k, dict(flesh=TAN, top="tee", tee=BLACK, sleeve=BLACK, pants=JEANS, bulk=1.0, glove=None))
    f.legs(); f.hips()
    p = f.make("back")
    c = p.shape([(446, 244), (398, 270), (388, 330), (396, 420), (392, 506, 0), (500, 522), (608, 506, 0), (604, 420), (612, 330), (602, 270), (554, 244), (500, 238)], LEATHER, depth=48, ink=4.6, warm=.4, gloss=.45, tex=.1)
    p.line([(398, 312), (500, 320), (602, 312)], 3, clip=c, taper=(1, 1, 1))
    p.line([(404, 480), (500, 492), (596, 480)], 3, clip=c, taper=(1, 1, 1))
    p.fold([(400, 440), (440, 430), (470, 446)], 5, c, .6, .2)
    f.crest(p, 500, 410, c, (186, 44, 36))
    for x in range(412, 600, 22):
        p.stud(x, 502 + 8 * (1 - ((x - 500) / 100) ** 2), 3.6)
    f.add((p, "chain", ["root", "chest"]))
    f.neck()
    f.arms()
    hx, hy, hs = HEAD
    h = f.make("head")
    with h.at(hx, hy, hs):
        h.shape([(150, 40), (90, 110), (70, 220), (100, 340), (170, 430), (260, 440), (340, 350), (366, 220), (336, 90), (240, 24)], BROWN, depth=70, ink=12, warm=.2, tex=.1)
    f.add((h, "rigid", ["head"]))
    cap = f.make("crown")
    dome = cap.shape([(448, 118), (456, 78), (490, 58), (528, 74), (542, 118), (498, 140)], BROWN, depth=26, ink=4, warm=0, tex=.1)
    for i in range(11):
        t = i / 10
        cap.line([(496, 62), (470 + 54 * t, 80), (446 + 100 * t, 122)], 3.4, tuple(BROWN[1 if i % 2 else 3] * 255), .75, 0, dome)
    cap.lock([(496, 78), (500, 130), (496, 205), (498, 300)], 40, BROWN, 30, 5, 73, ink=1.5, root=.5, spread=.5)
    l, r = f.make("locksL"), f.make("locksR")
    r.lock([(500, 72), (546, 112), (562, 210), (556, 310), (540, 400)], 42, BROWN, 34, 6, 71, ink=4, root=.7)
    l.lock([(494, 72), (448, 112), (434, 200), (442, 300), (452, 390)], 42, BROWN, 34, 6, 72, ink=4, root=.7)
    f.add((r, "strand", ["head", "hA0", "hA1", "hA2"]), (l, "strand", ["head", "hB0", "hB1", "hB2"]), (cap, "rigid", ["head"]))
    return f.out


FANS = {"bones": fan_bones, "demon": fan_demon, "viking": fan_viking, "punk": fan_punk, "mane": fan_mane}

if __name__ == "__main__":
    import sys
    from concurrent.futures import ProcessPoolExecutor

    from paint import compose, save
    with ProcessPoolExecutor() as ex:
        jobs = [ex.submit(f, 1.0) for f in FANS.values()]
        imgs = [compose([l[0] for l in j.result() if not l[0].name.startswith("fist")], scale=.62) for j in jobs]
    save(sys.argv[1], np.concatenate(imgs, 1))
